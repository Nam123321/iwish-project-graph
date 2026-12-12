use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[cfg(unix)]
extern "C" {
    fn getppid() -> i32;
}

/// Returns the current parent PID on Unix platforms, or `None` on non-Unix targets.
pub fn current_ppid() -> Option<u32> {
    #[cfg(unix)]
    {
        // SAFETY: `getppid` is an async-signal-safe POSIX getter taking no pointers.
        let pid = unsafe { getppid() };
        if pid >= 0 {
            Some(pid as u32)
        } else {
            None
        }
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// Returns `true` if the parent process has exited (`ppid == 1` on Unix or changed from `initial_ppid`).
pub fn is_parent_orphaned(initial_ppid: Option<u32>, observed_ppid: Option<u32>) -> bool {
    match (initial_ppid, observed_ppid) {
        (Some(init), Some(cur)) => cur <= 1 || cur != init,
        _ => false,
    }
}

/// Signal handle that stops the parent-exit watchdog cleanly on normal EOF shutdown.
pub struct WatchdogGuard {
    state: Arc<(Mutex<bool>, Condvar)>,
    handle: Option<JoinHandle<()>>,
}

impl WatchdogGuard {
    /// Spawns a background parent-exit watchdog checking every `interval_ms`.
    pub fn spawn<F>(interval_ms: u64, on_orphan: F) -> Option<Self>
    where
        F: FnOnce() + Send + 'static,
    {
        if interval_ms == 0 {
            return None;
        }
        let initial_ppid = current_ppid()?;
        let state = Arc::new((Mutex::new(false), Condvar::new()));
        let thread_state = Arc::clone(&state);
        let poll_dur = Duration::from_millis(interval_ms.max(10));

        let handle = thread::Builder::new()
            .name("pg-mcp-watchdog".to_string())
            .spawn(move || {
                let (lock, cvar) = &*thread_state;
                let mut stopped = match lock.lock() {
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(),
                };
                while !*stopped {
                    let (guard, _) = match cvar.wait_timeout(stopped, poll_dur) {
                        Ok(res) => res,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    stopped = guard;
                    if *stopped {
                        break;
                    }
                    if is_parent_orphaned(Some(initial_ppid), current_ppid()) {
                        on_orphan();
                        break;
                    }
                }
            })
            .ok()?;

        Some(Self {
            state,
            handle: Some(handle),
        })
    }

    pub fn stop(&mut self) {
        let (lock, cvar) = &*self.state;
        if let Ok(mut stopped) = lock.lock() {
            *stopped = true;
            cvar.notify_all();
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for WatchdogGuard {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orphan_detection_flags_ppid_1_or_changed_parent() {
        assert!(!is_parent_orphaned(Some(4242), Some(4242)));
        assert!(is_parent_orphaned(Some(4242), Some(1)));
        assert!(is_parent_orphaned(Some(4242), Some(9999)));
        assert!(!is_parent_orphaned(None, Some(1)));
    }

    #[test]
    fn watchdog_guard_stops_cleanly() {
        let mut guard = WatchdogGuard::spawn(50, || {});
        if let Some(ref mut g) = guard {
            g.stop();
        }
    }
}
