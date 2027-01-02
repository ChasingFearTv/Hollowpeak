//! End-of-benchmark counters. No process scans or per-frame polling.
//! OS working sets include shared pages, and the peaks need not coincide.
#[cfg(windows)]
pub(crate) fn report(worker: &std::process::Child) {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak: usize,
        current: usize,
        // Paged/nonpaged pool peaks and usage, pagefile usage and peak.
        remaining: [usize; 6],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn K32GetProcessMemoryInfo(handle: *mut c_void, counters: *mut Counters, size: u32) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
    }
    // SAFETY: the pseudo-handle needs no release. The owned child stays alive
    // for the duration of the query. Neither handle is retained or closed here.
    let current = unsafe { GetCurrentProcess() };
    for (label, handle) in [("client", current), ("worker", worker.as_raw_handle())] {
        let size = size_of::<Counters>() as u32;
        let mut data = Counters {
            size,
            ..Default::default()
        };
        // SAFETY: Counters has PROCESS_MEMORY_COUNTERS layout and native pointer width.
        if unsafe { K32GetProcessMemoryInfo(handle, &mut data, size) } == 0 {
            eprintln!(
                "Working set unavailable for {label}: {}",
                std::io::Error::last_os_error()
            );
        } else {
            println!(
                "{label} working set {:.1} MiB, peak {:.1} MiB",
                data.current as f64 / 1048576.,
                data.peak as f64 / 1048576.
            );
        }
    }
}
#[cfg(not(windows))]
pub(crate) fn report(_: &std::process::Child) {}
