//! One kill-on-close job per tunnel. Never launch a helper during Windows shutdown.

use super::RuntimeManager;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::sync::watch;
use tokio::time::{sleep, timeout_at, Instant};
use windows_sys::Win32::{
    Foundation::INVALID_HANDLE_VALUE,
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
        },
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
            JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
            TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
        Threading::{
            GetProcessIdOfThread, OpenThread, ResumeThread, CREATE_NO_WINDOW, CREATE_SUSPENDED,
            THREAD_QUERY_LIMITED_INFORMATION, THREAD_SUSPEND_RESUME,
        },
    },
};

pub(super) const STOP_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct StopRequest {
    deadline: Instant,
    done: watch::Sender<bool>,
}

impl StopRequest {
    pub(super) fn complete(self) {
        self.done.send_replace(true);
    }
}

pub(super) struct Job(OwnedHandle);

impl Job {
    fn new() -> io::Result<Self> {
        // SAFETY: the unnamed job is non-inheritable. We take ownership of the
        // handle exactly once and pass the API a correctly sized limits buffer.
        unsafe {
            let raw = CreateJobObjectW(ptr::null(), ptr::null());
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = Self(OwnedHandle::from_raw_handle(raw));
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                raw,
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&limits).cast(),
                size_of_val(&limits) as u32,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }
    }

    pub(super) fn spawn(command: &mut Command) -> io::Result<(Child, Arc<Self>)> {
        let job = Arc::new(Self::new()?);
        // The child must not run (and potentially spawn helpers) until it
        // belongs to the job. On any setup error kill_on_drop stops it.
        let child = command
            .creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED)
            .kill_on_drop(true)
            .spawn()?;
        let handle = child.raw_handle().ok_or(io::ErrorKind::NotFound)?;
        // SAFETY: job and child own the handles for the duration of this call.
        if unsafe { AssignProcessToJobObject(job.0.as_raw_handle(), handle) } == 0 {
            let err = io::Error::last_os_error();
            return Err(io::Error::new(
                err.kind(),
                format!("Cannot assign tunnel to a Windows job: {err}"),
            ));
        }
        resume_main_thread(child.id().ok_or(io::ErrorKind::NotFound)?)?;
        Ok((child, job))
    }

    fn active_processes(&self) -> io::Result<u32> {
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: the accounting buffer matches the information class and
        // remains writable until the query returns.
        if unsafe {
            QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                ptr::from_mut(&mut info).cast(),
                size_of_val(&info) as u32,
                ptr::null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(info.ActiveProcesses)
    }

    fn terminate(&self) -> io::Result<()> {
        // SAFETY: keep the job open so we can observe the whole tree draining.
        if unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    // Only the child waiter finalizes the runtime entry. A caller timing out
    // must not cancel cleanup or allow a replacement to race a surviving helper.
    pub(super) async fn drain(&self) {
        let mut terminated = false;
        let mut delay = Duration::from_millis(10);
        loop {
            let result = match self.active_processes() {
                Ok(0) => return,
                // A natural exit of the root may leave descendants behind.
                Ok(_) if !terminated => self.terminate().map(|()| terminated = true),
                Ok(_) => Ok(()),
                Err(err) => Err(err),
            };
            if let Err(err) = result {
                log::warn!("Cannot confirm tunnel job cleanup: {err}");
            }
            sleep(delay).await;
            delay = (delay * 2).min(Duration::from_secs(5));
        }
    }
}

fn resume_main_thread(pid: u32) -> io::Result<()> {
    // Tokio exposes the process handle but not the primary thread handle.
    // A newly created, suspended child has not run any user code yet.
    // SAFETY: own both handles, check each failure sentinel and recheck the
    // thread owner after opening it to avoid acting on a recycled thread ID.
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut found = Thread32First(snapshot.as_raw_handle(), &mut entry);
        while found != 0 {
            if entry.th32OwnerProcessID == pid {
                let raw = OpenThread(
                    THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
                    0,
                    entry.th32ThreadID,
                );
                if raw.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let thread = OwnedHandle::from_raw_handle(raw);
                if GetProcessIdOfThread(thread.as_raw_handle()) != pid {
                    return Err(io::ErrorKind::NotFound.into());
                }
                return match ResumeThread(thread.as_raw_handle()) {
                    1 => Ok(()),
                    u32::MAX => Err(io::Error::last_os_error()),
                    _ => Err(io::Error::other("Unexpected tunnel thread suspend count")),
                };
            }
            found = Thread32Next(snapshot.as_raw_handle(), &mut entry);
        }
        Err(io::Error::last_os_error())
    }
}

impl RuntimeManager {
    pub(super) async fn stop_windows(&self, id: Option<&str>, deadline: Instant) -> io::Result<()> {
        let mut pending = Vec::new();
        let mut failure = None;
        {
            let mut instances = self.instances.lock().await;
            for (key, state) in instances.iter_mut() {
                if id.is_some_and(|id| key != id) {
                    continue;
                }
                let Some(process) = state.process.as_mut() else {
                    if id.is_some() {
                        state.mark_stopped();
                    }
                    continue;
                };
                if process.stopping.is_none() {
                    log::info!("tunnel {} stopping, pid {}", key, process.pid);
                    if let Err(err) = process.job.terminate() {
                        log::warn!("Failed to stop tunnel {}: {}", key, err);
                        failure = Some(err);
                        continue;
                    }
                    process.stopping = Some(StopRequest {
                        deadline,
                        done: watch::Sender::new(false),
                    });
                }
                if let Some(stopping) = &process.stopping {
                    // Quit, ExitRequested and Exit can all request cleanup.
                    // A second request must not start a new two-second wait.
                    pending.push((deadline.min(stopping.deadline), stopping.done.subscribe()));
                }
            }
        }
        // Signal every job before waiting, using a single shutdown budget.
        for (deadline, mut receiver) in pending {
            timeout_at(deadline, receiver.wait_for(|done| *done))
                .await
                .map_err(|_| io::ErrorKind::TimedOut)?
                .map_err(|_| io::ErrorKind::BrokenPipe)?;
        }
        failure.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::{InstanceState, LaunchSpec, LogSignal, ProcessTree};
    use std::process::Stdio;
    use tokio::time::timeout;

    fn idle_child(with_helper: bool) -> (Child, Arc<Job>) {
        let mut cmd = Command::new("cmd.exe");
        cmd.args(["/D", "/Q"]);
        if with_helper {
            // The first thing the root does is launch another cmd that
            // waits on the inherited stdin pipe.
            cmd.args(["/C", "cmd.exe", "/D", "/Q"]);
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Job::spawn(&mut cmd).unwrap()
    }

    #[tokio::test]
    async fn root_exit_drains_immediate_descendants_but_not_other_tunnels() {
        let (mut first, job) = idle_child(true);
        let (mut second, other) = idle_child(false);
        let _stdin = first.stdin.take();
        let _other_stdin = second.stdin.take();
        timeout(Duration::from_secs(5), async {
            while job.active_processes().unwrap() < 2 {
                sleep(Duration::from_millis(10)).await;
            }
            // Only kill the root. The waiter's drain must reap its helper.
            first.kill().await.unwrap();
            job.drain().await;
        })
        .await
        .unwrap();
        assert_eq!(job.active_processes().unwrap(), 0);
        assert!(second.try_wait().unwrap().is_none());
        drop(other);
        timeout(STOP_TIMEOUT, second.wait()).await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn stop_all_signals_every_job_even_with_an_expired_deadline() {
        let runtime = RuntimeManager::new();
        let mut children = Vec::new();
        for id in ["a", "b"] {
            let (child, job) = idle_child(false);
            runtime.instances.lock().await.insert(
                id.into(),
                InstanceState {
                    provider: "frpc".into(),
                    process: Some(ProcessTree {
                        pid: child.id().unwrap(),
                        job,
                        stopping: None,
                    }),
                    running: true,
                    last_start_time: 1,
                    connection_error: None,
                    generation: 1,
                },
            );
            children.push(child);
        }
        // Deliberately omit the waiters: no completion can be confirmed.
        let error = runtime
            .stop_windows(None, Instant::now())
            .await
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        for mut child in children {
            let _stdin = child.stdin.take();
            timeout(STOP_TIMEOUT, child.wait()).await.unwrap().unwrap();
        }
        assert!(runtime.is_running("a").await && runtime.is_running("b").await);
        let app = tauri::test::mock_app();
        // A restart must reuse the existing state rather than spawning again.
        let status = runtime
            .start(
                app.handle().clone(),
                "a",
                "frpc",
                LaunchSpec {
                    binary: "must-not-be-launched.exe".into(),
                    args: vec![],
                    envs: vec![],
                    log_path: Default::default(),
                },
                |_| LogSignal::None,
            )
            .await
            .unwrap();
        assert_eq!(status.last_start_time, Some(1));
    }

    #[tokio::test]
    async fn successful_stop_waits_for_the_runtime_to_clear_the_job() {
        let app = tauri::test::mock_app();
        let runtime = RuntimeManager::new();
        runtime
            .start(
                app.handle().clone(),
                "a",
                "frpc",
                LaunchSpec {
                    binary: "ping.exe".into(),
                    args: ["-n", "30", "127.0.0.1"].map(Into::into).into(),
                    envs: vec![],
                    log_path: Default::default(),
                },
                |_| LogSignal::None,
            )
            .await
            .unwrap();
        runtime
            .stop_windows(Some("a"), Instant::now() + STOP_TIMEOUT)
            .await
            .unwrap();
        let instances = runtime.instances.lock().await;
        let state = &instances["a"];
        assert!(!state.running);
        assert!(state.process.is_none());
        assert!(state.connection_error.is_none());
    }
}
