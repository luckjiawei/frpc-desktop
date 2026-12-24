//! Windows may already be tearing down the session when the app exits.
//! Keep native handles so stopping a tunnel never needs to start taskkill.exe.

use std::io;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use tokio::process::Child;
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
        Threading::{TerminateProcess, WaitForSingleObject},
    },
};

pub(super) struct ProcessHandles {
    process: OwnedHandle,
    job: Option<OwnedHandle>,
}

impl ProcessHandles {
    pub(super) fn attach(child: &Child) -> io::Result<Self> {
        let process = duplicate_process_handle(child)?;
        let job = match create_job(&process) {
            Ok(job) => Some(job),
            Err(err) => {
                // A restrictive parent job can prohibit nested jobs.
                log::warn!(
                    "Cannot assign tunnel to a job; using direct process termination: {err}"
                );
                None
            }
        };
        Ok(Self { process, job })
    }

    pub(super) fn terminate(self) -> io::Result<()> {
        let process = self.process.as_raw_handle();
        if let Some(job) = self.job {
            // Closing the sole job handle terminates this tunnel and its descendants.
            drop(job);
        } else {
            // SAFETY: self.process owns the duplicated handle through the wait below.
            if unsafe { TerminateProcess(process, 1) } == 0 {
                let err = io::Error::last_os_error();
                if unsafe { WaitForSingleObject(process, 0) } != WAIT_OBJECT_0 {
                    return Err(err);
                }
            }
        }
        // Termination is asynchronous. Allow a restart to reuse the listening port,
        // but bound the wait during shutdown.
        match unsafe { WaitForSingleObject(process, 2000) } {
            WAIT_OBJECT_0 => Ok(()),
            WAIT_TIMEOUT => Err(io::ErrorKind::TimedOut.into()),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

fn duplicate_process_handle(child: &Child) -> io::Result<OwnedHandle> {
    // The wait task takes the Child, so keep our own handle, never reopen by PID.
    let raw = child.raw_handle().ok_or(io::ErrorKind::NotFound)?;
    // SAFETY: child owns this handle for the duration of the duplication.
    unsafe { BorrowedHandle::borrow_raw(raw) }.try_clone_to_owned()
}

fn create_job(process: &OwnedHandle) -> io::Result<OwnedHandle> {
    // SAFETY: create an unnamed, non-inheritable job. The returned handle is
    // owned exactly once and both handles stay alive throughout the API calls.
    unsafe {
        let raw = CreateJobObjectW(ptr::null(), ptr::null());
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = OwnedHandle::from_raw_handle(raw);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(raw, process.as_raw_handle()) == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;
    use tokio::process::Command;

    // Keep cmd waiting for input without depending on a downloaded tunnel binary.
    fn idle_child() -> Child {
        Command::new("cmd.exe")
            .args(["/D", "/Q"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap()
    }

    #[tokio::test]
    async fn closing_one_job_only_stops_its_tunnel() {
        let mut first = idle_child();
        let mut second = idle_child();
        let first_handles = ProcessHandles::attach(&first).unwrap();
        let second_handles = ProcessHandles::attach(&second).unwrap();
        assert!(first_handles.job.is_some() && second_handles.job.is_some());

        first_handles.terminate().unwrap();
        assert!(first.try_wait().unwrap().is_some());
        assert!(second.try_wait().unwrap().is_none());

        // Simulate teardown without an explicit stop. Keep stdin open so
        // Child::wait cannot end the process by sending EOF.
        let _stdin = second.stdin.take();
        drop(second_handles);
        tokio::time::timeout(std::time::Duration::from_secs(5), second.wait())
            .await
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn direct_handle_stops_a_child_without_a_job() {
        let mut child = idle_child();
        let process = duplicate_process_handle(&child).unwrap();
        ProcessHandles { process, job: None }.terminate().unwrap();
        assert!(child.try_wait().unwrap().is_some());
    }
}
