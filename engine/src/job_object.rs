//! A Windows Job Object with kill-on-close. Every sd-server child is started suspended, assigned to
//! it and only then resumed (`spawn`), so if the engine dies for any reason (even `taskkill /F`),
//! Windows closes the handle and kills the child, with no moment in which it runs outside the job.

use std::io;
use std::os::windows::io::RawHandle;

use tokio::process::{Child, Command};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

pub struct JobObject(HANDLE);

// The handle is only used through thread-safe Win32 calls.
unsafe impl Send for JobObject {}
unsafe impl Sync for JobObject {}

impl JobObject {
    pub fn kill_on_close() -> io::Result<Self> {
        unsafe {
            // Null security attributes: the handle is not inheritable, so children can't keep it alive.
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = Self(h);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }
    }

    /// Starts `cmd` (no console window) inside this job: created suspended, assigned, then resumed.
    /// If it can't be assigned it still runs, with a warning: the engine stops it on a normal exit.
    pub fn spawn(&self, cmd: &mut Command) -> io::Result<Child> {
        let mut child = self.spawn_suspended(cmd)?;
        let resumed = child.id().ok_or_else(|| io::Error::other("it exited at once")).and_then(resume);
        if let Err(e) = resumed {
            let _ = child.start_kill(); // never leave a frozen process behind
            return Err(e);
        }
        Ok(child)
    }

    fn spawn_suspended(&self, cmd: &mut Command) -> io::Result<Child> {
        let child = cmd.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED).spawn()?;
        if let Some(Err(e)) = child.raw_handle().map(|h| self.assign(h)) {
            eprintln!("[engine] warning: couldn't add sd-server to the Job Object ({e})");
        }
        Ok(child)
    }

    fn assign(&self, process: RawHandle) -> io::Result<()> {
        if unsafe { AssignProcessToJobObject(self.0, process as HANDLE) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for JobObject {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// Resumes a process created suspended. The standard library keeps the main thread's handle to
/// itself, so its thread is found by process id (a suspended process has only that one).
fn resume(pid: u32) -> io::Result<()> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let mut entry: THREADENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut result = Err(io::Error::other("its main thread wasn't found"));
        let mut more = Thread32First(snap, &mut entry);
        while more != 0 {
            if entry.th32OwnerProcessID == pid {
                result = resume_thread(entry.th32ThreadID);
                if result.is_err() {
                    break;
                }
            }
            more = Thread32Next(snap, &mut entry);
        }
        CloseHandle(snap);
        result
    }
}

fn resume_thread(id: u32) -> io::Result<()> {
    unsafe {
        let h = OpenThread(THREAD_SUSPEND_RESUME, 0, id);
        if h.is_null() {
            return Err(io::Error::last_os_error());
        }
        let r = if ResumeThread(h) == u32::MAX { Err(io::Error::last_os_error()) } else { Ok(()) };
        CloseHandle(h);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use windows_sys::Win32::System::JobObjects::IsProcessInJob;

    /// Writes `ran.txt` in `dir`, then stays alive for a minute.
    fn command(dir: &std::path::Path) -> Command {
        let mut c = Command::new("cmd");
        c.args(["/c", "echo ran> ran.txt & ping -n 60 127.0.0.1 > nul"]).current_dir(dir).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        c
    }

    fn in_job(job: &JobObject, child: &Child) -> bool {
        let mut yes = 0;
        assert_ne!(unsafe { IsProcessInJob(child.raw_handle().unwrap() as HANDLE, job.0, &mut yes) }, 0);
        yes != 0
    }

    #[tokio::test]
    async fn the_child_is_in_the_job_before_it_runs_and_dies_with_it() {
        let dir = std::env::temp_dir().join(format!("job-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let ran = dir.join("ran.txt");

        // The old gap: the engine dies after the spawn and before the child runs. It's in the job
        // already and hasn't run a single instruction, and closing the job (what Windows does when
        // the engine dies) kills it.
        let job = JobObject::kill_on_close().unwrap();
        let mut child = job.spawn_suspended(&mut command(&dir)).unwrap();
        assert!(in_job(&job, &child));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!ran.exists(), "suspended: nothing ran yet");
        assert!(child.try_wait().unwrap().is_none());
        drop(job);
        tokio::time::timeout(Duration::from_secs(10), child.wait()).await.expect("killed with the job").unwrap();
        assert!(!ran.exists());

        // The normal path: in the job, running, and killed with it.
        let job = JobObject::kill_on_close().unwrap();
        let mut child = job.spawn(&mut command(&dir)).unwrap();
        assert!(in_job(&job, &child));
        for _ in 0..100 {
            if ran.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(ran.exists(), "resumed: it runs");
        assert!(child.try_wait().unwrap().is_none());
        drop(job);
        tokio::time::timeout(Duration::from_secs(10), child.wait()).await.expect("killed with the job").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
