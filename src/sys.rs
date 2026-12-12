//! System resources: threads for long jobs (kept below the window so it
//! stays responsive), free memory and disk space.

use std::sync::OnceLock;

pub use crate::stacker::{available_disk, available_memory};

/// A helper program run without a console window of its own (on Windows
/// every console program otherwise opens one: the empty blue PowerShell window
/// behind a file dialog, a black one for a RAW decoder). Elsewhere nothing changes.
pub fn no_console(c: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Total memory (bytes): the machine's, or a limit below it (see `stacker::memory_limit`).
pub fn total_memory() -> f64 {
    use sysinfo::{MemoryRefreshKind, RefreshKind, System};
    let t = System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::everything())).total_memory() as f64;
    t.min(crate::stacker::memory_limit().0)
}

/// Share of the CPU cores and of the memory long jobs may use: the rest stays
/// for the system and other programs, so the PC keeps responding.
pub const MAX_SHARE: f64 = 0.85;

/// Free memory to leave to the system and the window (bytes): 15 % of the
/// memory, at least 1 GB.
pub fn memory_reserve() -> f64 {
    1e9_f64.max((1.0 - MAX_SHARE) * total_memory())
}

/// Threads for long jobs: 85 % of the CPU cores (at least one).
pub fn work_threads() -> usize {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    ((n as f64 * MAX_SHARE).floor() as usize).max(1)
}

/// Memory held by the jobs let through `gate` and not finished yet (bytes).
static GATE: (std::sync::Mutex<f64>, std::sync::Condvar) = (std::sync::Mutex::new(0.0), std::sync::Condvar::new());

/// Memory taken by a job until it is dropped (see `gate`).
pub struct MemGate(f64);

impl Drop for MemGate {
    fn drop(&mut self) {
        let mut held = GATE.0.lock().unwrap_or_else(|e| e.into_inner());
        *held = (*held - self.0).max(0.0);
        GATE.1.notify_all();
    }
}

/// Waits until a job needing `need` bytes fits in the free memory beside the
/// jobs already let through, then lets it run (the memory counts as taken
/// until the returned guard is dropped). One job always runs, however large.
/// For parallel loops whose jobs differ in size or come one by one (loading
/// photos): the parallelism follows the free memory, so a PC with little of it
/// loads fewer at a time instead of running out.
pub fn gate(need: f64) -> MemGate {
    let mut held = GATE.0.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if *held <= 0.0 || available_memory() - memory_reserve() - *held >= need {
            *held += need;
            return MemGate(need);
        }
        held = GATE.1.wait_timeout(held, std::time::Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// `f` on every item, in parallel as far as the free memory allows: an item
/// starts once `need(item)` bytes fit beside the items running (see `gate`).
/// The results in the order of the items. Runs on threads of its own, not the
/// rayon pool: a rayon worker waiting at the gate could be holding memory a
/// job it stole has to wait for (`f` may use rayon inside).
pub fn map_in_memory<T: Sync, R: Send>(items: &[T], need: impl Fn(&T) -> f64 + Sync, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<R>>> = items.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..work_threads().min(items.len()) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(it) = items.get(k) else { break };
                let _g = gate(need(it));
                let r = f(it);
                *out[k].lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().unwrap_or_else(|e| e.into_inner()).expect("every item done")).collect()
}

/// How many jobs needing `per_job` bytes each can run at once: as many as the
/// free memory allows without going past the reserve, at most `work_threads()`
/// and at least one. `committed` is memory about to be taken by other means.
pub fn jobs_for_memory(per_job: f64, committed: f64) -> usize {
    let budget = available_memory() - memory_reserve() - committed;
    ((budget / per_job.max(1.0)).floor().max(1.0) as usize).min(work_threads())
}

pub fn gb(bytes: f64) -> String {
    if bytes < 1e6 {
        format!("{:.0} kB", (bytes / 1e3).max(1.0))
    } else if bytes < 1e9 {
        format!("{:.0} MB", bytes / 1e6)
    } else {
        format!("{:.1} GB", bytes / 1e9)
    }
}

/// Lower the priority of the calling thread (below the window's).
pub fn lower_this_thread() {
    #[cfg(target_os = "linux")]
    unsafe {
        // On Linux the nice value is per thread.
        let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, tid, 10);
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
    #[cfg(target_os = "macos")]
    unsafe {
        // Quality of service "utility": long-running work the user waits for, below the window.
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0);
    }
}

/// A thread pool of `n` low-priority threads (0 = `work_threads()`).
pub fn low_priority_pool(n: usize) -> Result<rayon::ThreadPool, String> {
    let n = if n == 0 { work_threads() } else { n };
    rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("work-{i}")).start_handler(|_| lower_this_thread()).build().map_err(|e| e.to_string())
}

/// The pool long jobs of the window run in. It is separate from rayon's global
/// pool, which the window thread itself uses for small things (showing an
/// image): if they shared one pool, the window would wait behind a long job
/// and the system would report it as not responding.
pub fn work_pool() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| low_priority_pool(0).expect("cannot start worker threads"))
}

/// Run `f` in the background: on its own (low-priority) thread, with parallel
/// work inside it going to the work pool.
pub fn background(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        lower_this_thread();
        work_pool().install(f)
    });
}

/// Free memory and free disk space in `dir`, refreshed at most every 3 s
/// (cheap enough to call while drawing the window).
pub fn free_cached(dir: &std::path::Path) -> (f64, Option<u64>) {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    type Cache = (Option<(Instant, f64)>, HashMap<std::path::PathBuf, (Instant, Option<u64>)>);
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let ttl = Duration::from_secs(3);
    let mut c = CACHE.get_or_init(|| Mutex::new((None, HashMap::new()))).lock().unwrap_or_else(|e| e.into_inner());
    let mem = match c.0 {
        Some((t, m)) if t.elapsed() < ttl => m,
        _ => {
            let m = available_memory();
            c.0 = Some((Instant::now(), m));
            m
        }
    };
    let disk = match c.1.get(dir) {
        Some((t, d)) if t.elapsed() < ttl => *d,
        _ => {
            let d = available_disk(dir);
            c.1.insert(dir.to_path_buf(), (Instant::now(), d));
            d
        }
    };
    (mem, disk)
}

/// Whether `file` can be written: its folder exists and accepts new files.
/// Checked before long jobs, so they do not fail only at the very end.
pub fn check_writable(file: &str) -> Result<(), String> {
    let p = std::path::Path::new(file);
    let dir = p.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    if !dir.is_dir() {
        return Err(format!("The folder {} does not exist: choose another place to save.", dir.display()));
    }
    tempfile::NamedTempFile::new_in(dir).map(|_| ()).map_err(|e| format!("Cannot save into {}: {e}. Choose another folder.", dir.display()))?;
    if p.is_dir() {
        return Err(format!("{file} is a folder: add a file name."));
    }
    Ok(())
}

/// Path of `p` relative to the folder `dir` (for project files).
pub fn relpath(p: &std::path::Path, dir: &std::path::Path) -> String {
    let a: Vec<_> = p.components().collect();
    let b: Vec<_> = dir.components().collect();
    let k = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut out = std::path::PathBuf::new();
    for _ in k..b.len() {
        out.push("..");
    }
    for c in &a[k..] {
        out.push(c);
    }
    out.to_string_lossy().to_string()
}
