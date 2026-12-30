//! Transitional Java worker transport. Owns child, pipe thread and bounded
//! request/response channels; no world, journal, GPU or scheduler state.
use crate::chunk_wire::{Packet, WorkerHello, handshake, receive};
use std::{io::{self, BufReader, BufWriter, ErrorKind::InvalidData, Write}, process::{Child, Command, Stdio}, sync::mpsc::{self, Receiver, SyncSender}, thread::JoinHandle, time::{Duration, Instant}};

// Keep process ownership in JavaWorker, not the blocking pipe reader thread.
// Dropping a JavaWorker kills/reaps its disposable generation worker, including
// when a request is still outstanding or the startup handshake fails.
// The worker owns its process, pipe thread and only request sender. Close the
// request channel before terminating the child, then join the pipe thread.
// This also covers startup failures after the thread was spawned.
struct WorkerChild {
    child: Child,
    tx: Option<SyncSender<Vec<u8>>>,
    thread: Option<JoinHandle<()>>,
}
impl Drop for WorkerChild {
    fn drop(&mut self) {
        self.tx.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
// Retain ordinary edit requests, but do not pin the largest historical
// neighborhood after a large construction or terrain edit.
pub(crate) const REQUEST_RETAIN_BYTES: usize = 512 * 1024;
pub(crate) fn recycle_request(mut buffer: Vec<u8>) -> Vec<u8> {
    if buffer.capacity() > REQUEST_RETAIN_BYTES {
        return Vec::new();
    }
    buffer.clear();
    buffer
}
// A generous watchdog bounds a hung child, not the per-frame processing budget.
// Normal streaming remains nonblocking. The worker is reaped on failure/drop.
pub(crate) const WORKER_TIMEOUT: Duration = Duration::from_secs(180);
pub(crate) fn wait_worker<T>(rx: &Receiver<io::Result<T>>, timeout: Duration) -> io::Result<T> {
    match rx.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(io::ErrorKind::TimedOut, "Generator deadline exceeded")),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::new(io::ErrorKind::BrokenPipe, "Generator stopped")),
    }
}

/// Concrete backend for now. A native producer can implement the same owned
/// request/result contract without changing world residency or GPU publication.
pub(crate) struct JavaWorker {
    child: WorkerChild,
    rx: Receiver<io::Result<Packet>>,
}
impl JavaWorker {
    pub(crate) fn start(seed: i32, bench: bool, verify: bool, native_base: bool, smooth: bool, profiling: bool) -> io::Result<(Self, WorkerHello)> {
        let root = crate::paths::root().parent().unwrap();
        let mut child = WorkerChild { child: Command::new("java")
            .current_dir(root)
            .args([
                "-Xmx2g",
                "--enable-native-access=ALL-UNNAMED",
                if verify {
                    "-Dhp.verify=true"
                } else {
                    "-Dhp.verify=false"
                },
                if native_base { "-Dhp.nativeLand=true" } else { "-Dhp.nativeLand=false" },
                if smooth { "-Dcubic=false" } else { "-Dcubic=true" },
                "-Dhp.made=test-home/made",
                "-cp",
                if cfg!(windows) {
                    "native/target/bridge;out;out-test;lib/*"
                } else {
                    "native/target/bridge:out:out-test:lib/*"
                },
                "hp.Live",
                &seed.to_string(),
                &bench.to_string(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?, tx: None, thread: None };
        let mut r = BufReader::new(child.child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
        let mut w = BufWriter::new(child.child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?);
        let (tx, requests) = mpsc::sync_channel::<Vec<u8>>(1);
        child.tx = Some(tx);
        let (results, rx) = mpsc::sync_channel(1);
        let (ready, ready_rx) = mpsc::sync_channel(1);
        // Exactly one outstanding chunk. Re-evaluate priority after every reply.
        child.thread = Some(std::thread::Builder::new().name("hollowpeak-generator".into()).spawn(move || {
            let initial = handshake(&mut r, seed);
            let ok = initial.is_ok();
            if ready.send(initial).is_err() || !ok { return; }
            let mut scratch = Vec::new();
            for request in requests {
                let reply = w
                    .write_all(&request)
                    .and_then(|_| w.flush())
                    .and_then(|_| receive(&mut r, &mut scratch))
                    .map(|mut packet| {
                        if profiling { packet.received = Some(Instant::now()); }
                        packet.request_buffer = recycle_request(request);
                        packet
                    });
                let failed = reply.is_err();
                if results.try_send(reply).is_err() || failed {
                    break;
                }
            }
            drop(w);
            drop(r);
        })?);
        let hello = wait_worker(&ready_rx, WORKER_TIMEOUT).map_err(|e| {
            io::Error::new(e.kind(), format!("Generator HPL8 startup seed={seed} reference={bench} verify={verify} native_base={native_base} smooth={smooth}: {e}"))
        })?;
        if hello.ray_rules.cubic_mode()==smooth {
            return Err(io::Error::new(InvalidData,"Generator returned the wrong terrain mode"));
        }
        Ok((Self { child, rx }, hello))
    }
    pub(crate) fn send(&self, msg: Vec<u8>) -> io::Result<()> {
        let tx = self.child.tx.as_ref().ok_or(io::ErrorKind::BrokenPipe)?;
        tx.try_send(msg).map_err(|e| match e {
            mpsc::TrySendError::Full(_) => io::Error::other("Generator request queue unexpectedly full"),
            mpsc::TrySendError::Disconnected(_) => io::ErrorKind::BrokenPipe.into(),
        })
    }
    pub(crate) fn wait(&self, timeout: Duration) -> io::Result<Packet> { wait_worker(&self.rx, timeout) }
    pub(crate) fn poll(&self) -> io::Result<Option<Packet>> {
        match self.rx.try_recv() {
            Ok(result) => result.map(Some),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
    pub(crate) fn report_working_set(&self) { crate::working_set::report(&self.child.child); }
}
