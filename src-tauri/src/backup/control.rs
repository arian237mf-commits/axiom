use super::*;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
#[derive(Clone, Default)]
pub struct BackupControl(Arc<Mutex<Option<State>>>);
struct State {
    id: String,
    phase: &'static str,
    done: u64,
    total: u64,
    cancel: bool,
}
pub(super) struct Job<'a> {
    control: &'a BackupControl,
    deadline: Instant,
}
impl BackupControl {
    pub fn status(&self) -> R<V> {
        let state = self.0.lock().map_err(|_| err("BUSY"))?;
        Ok(match state.as_ref() {
            Some(v) => {
                json!({"id":v.id,"phase":v.phase,"done":v.done,"total":v.total,"cancellable":v.phase!="finalizing"&&!v.cancel})
            }
            None => V::Null,
        })
    }
    pub fn cancel(&self, id: &str) -> R<()> {
        let mut state = self.0.lock().map_err(|_| err("BUSY"))?;
        let v = state.as_mut().ok_or(err("STALE"))?;
        check(id == v.id && v.phase != "finalizing", "STALE")?;
        v.cancel = true;
        Ok(())
    }
    pub(super) fn begin(&self) -> R<Job<'_>> {
        let mut state = self.0.lock().map_err(|_| err("BUSY"))?;
        check(state.is_none(), "BUSY")?;
        *state = Some(State {
            id: uid(),
            phase: "snapshot",
            done: 0,
            total: 0,
            cancel: false,
        });
        Ok(Job {
            control: self,
            deadline: Instant::now() + Duration::from_secs(300),
        })
    }
}
impl Drop for Job<'_> {
    fn drop(&mut self) {
        if let Ok(mut p) = self.control.0.lock() {
            *p = None;
        }
    }
}
impl Job<'_> {
    pub(super) fn update(&self, phase: &'static str, done: u64, total: u64) -> R<()> {
        check(Instant::now() < self.deadline, "TIMEOUT")?;
        let mut state = self.control.0.lock().map_err(|_| err("BUSY"))?;
        let p = state.as_mut().ok_or(err("STALE"))?;
        check(!p.cancel, "CANCELLED")?;
        p.phase = phase;
        p.done = done;
        p.total = total;
        Ok(())
    }
    pub(super) fn snapshot(&self, db: &Db, to: &Path) -> R<()> {
        let mut dst = Db::open(to)?;
        let copy = rusqlite::backup::Backup::new(db, &mut dst)?;
        let limit = Instant::now() + Duration::from_secs(5);
        loop {
            use rusqlite::backup::StepResult;
            let step = copy.step(128)?;
            let p = copy.progress();
            self.update(
                "snapshot",
                (p.pagecount - p.remaining).max(0) as u64,
                p.pagecount.max(0) as u64,
            )?;
            match step {
                StepResult::Done => return Ok(()),
                StepResult::Busy | StepResult::Locked => {
                    check(Instant::now() < limit, "BUSY")?;
                    std::thread::sleep(Duration::from_millis(20));
                }
                _ => {}
            }
        }
    }
}
impl App {
    pub fn backup_control(&self) -> BackupControl {
        self.control.clone()
    }
}
#[cfg(unix)]
fn free(path: &Path) -> R<u64> {
    let stat = rustix::fs::statvfs(path).map_err(|_| err("IO"))?;
    Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
}
#[cfg(windows)]
fn free(path: &Path) -> R<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0;
    // SAFETY: the path is NUL terminated, available is writable for this call;
    // the two optional output parameters are unused.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    check(ok != 0, "IO")?;
    Ok(available)
}
pub(super) fn space(path: &Path, needed: u64) -> R<()> {
    check(free(path)? >= needed.saturating_add(1 << 20), "SPACE")
}

#[cfg(test)]
#[test]
fn qa71_e_insufficient_storage() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(space(dir.path(), u64::MAX).unwrap_err().code, "SPACE");
}
