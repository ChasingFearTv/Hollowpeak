//! Transitional Java worker transport. Owns child, pipe threads and bounded
//! request/response channels; no world, journal, GPU or scheduler state.
use crate::chunk_wire::{Packet, WorkerHello, handshake, receive_reply};
use std::{io::{self, BufReader, BufWriter, ErrorKind::InvalidData, Write}, process::{Child, Command, Stdio}, sync::mpsc::{self, Receiver, SyncSender}, thread::JoinHandle, time::{Duration, Instant}};

// Keep process ownership in JavaWorker, not the blocking pipe reader thread.
// Dropping a JavaWorker kills/reaps its disposable generation worker, including
// when a request is still outstanding or the startup handshake fails.
// The worker owns its process, pipe threads and only request sender. Close the
// request channel before terminating the child, then join both pipe threads.
// This also covers startup failures after the thread was spawned.
struct WorkerChild {
    child: Child,
    tx: Option<SyncSender<(u32, Vec<u8>)>>,
    threads: Vec<JoinHandle<()>>,
}
impl Drop for WorkerChild {
    fn drop(&mut self) {
        self.tx.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        for thread in self.threads.drain(..) {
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
    spare: Receiver<Vec<u8>>,
}
impl JavaWorker {
    pub(crate) fn start(seed: i32, bench: bool, verify: bool, native_base: bool, smooth: bool, profiling: bool, lanes: usize) -> io::Result<(Self, WorkerHello)> {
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
                &format!("-Dhp.lanes={lanes}"),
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
            .spawn()?, tx: None, threads: Vec::new() };
        let mut r = BufReader::new(child.child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
        let mut w = BufWriter::new(child.child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?);
        // The scheduler never has more than one request per lane outstanding, so
        // neither channel can fill up. The extra reply slot is for a failure.
        let (tx, requests) = mpsc::sync_channel::<(u32, Vec<u8>)>(lanes);
        child.tx = Some(tx);
        let (results, rx) = mpsc::sync_channel(lanes + 1);
        let (recycled, spare) = mpsc::sync_channel(lanes);
        let (ready, ready_rx) = mpsc::sync_channel(1);
        // Requests and replies use a thread each: a lane may finish, and must be
        // read, while a long edit snapshot is still being written.
        child.threads.push(std::thread::Builder::new().name("hollowpeak-requests".into()).spawn(move || {
            for (id, request) in requests {
                // A broken pipe also ends the reply stream, which reports it.
                if w.write_all(&id.to_be_bytes()).and_then(|_| w.write_all(&request)).and_then(|_| w.flush()).is_err() { break; }
                let _ = recycled.try_send(recycle_request(request));
            }
        })?);
        child.threads.push(std::thread::Builder::new().name("hollowpeak-replies".into()).spawn(move || {
            let initial = handshake(&mut r, seed);
            let ok = initial.is_ok();
            if ready.send(initial).is_err() || !ok { return; }
            let mut scratch = Vec::new();
            loop {
                let reply = receive_reply(&mut r, &mut scratch).map(|mut packet| {
                    if profiling { packet.received = Some(Instant::now()); }
                    packet
                });
                let failed = reply.is_err();
                if results.try_send(reply).is_err() || failed { break; }
            }
        })?);
        let hello = wait_worker(&ready_rx, WORKER_TIMEOUT).map_err(|e| {
            io::Error::new(e.kind(), format!("Generator HPL9 startup seed={seed} reference={bench} verify={verify} native_base={native_base} smooth={smooth}: {e}"))
        })?;
        if hello.ray_rules.cubic_mode()==smooth {
            return Err(io::Error::new(InvalidData,"Generator returned the wrong terrain mode"));
        }
        Ok((Self { child, rx, spare }, hello))
    }
    /// A written request's storage, or a new one.
    pub(crate) fn buffer(&self) -> Vec<u8> { self.spare.try_recv().unwrap_or_default() }
    pub(crate) fn send(&self, id: u32, msg: Vec<u8>) -> io::Result<()> {
        let tx = self.child.tx.as_ref().ok_or(io::ErrorKind::BrokenPipe)?;
        tx.try_send((id, msg)).map_err(|e| match e {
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
