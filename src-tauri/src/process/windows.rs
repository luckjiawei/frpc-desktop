//! Prefer a kill-on-close job, but allow tunnels in restrictive Windows sessions.
//! Neither stop path needs to launch a helper during shutdown.

use super::RuntimeManager;
use std::io;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;
use tokio::process::{Child, Command};
use tokio::sync::watch;
use tokio::time::{sleep, timeout_at, Instant};
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
            JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
            TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
        Threading::{TerminateProcess, WaitForSingleObject, CREATE_NO_WINDOW},
    },
};

const STOP_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct Process {
    pid: u32,
    supervisor: Arc<Supervisor>,
    pub(super) stopping: Option<StopRequest>,
}

impl Process {
    pub(super) fn new(pid: u32, supervisor: Arc<Supervisor>) -> Self {
        Self {
            pid,
            supervisor,
            stopping: None,
        }
    }
}

pub(super) struct StopRequest {
    deadline: Instant,
    done: watch::Sender<bool>,
}

impl StopRequest {
    pub(super) fn complete(self) {
        self.done.send_replace(true);
    }
}

pub(super) enum Supervisor {
    Job(OwnedHandle),
    Direct(OwnedHandle),
}

// Prepare the job before spawn to minimize the gap before assignment, without
// requiring suspended startup or access to the child's threads.
pub(super) fn prepare_job(command: &mut Command) -> io::Result<OwnedHandle> {
    command.creation_flags(CREATE_NO_WINDOW).kill_on_drop(true);
    // SAFETY: the unnamed job is non-inheritable. We take ownership of the
    // handle exactly once and pass the API a correctly sized limits buffer.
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
        {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }
}

impl Supervisor {
    pub(super) fn attach(child: &Child, job: io::Result<OwnedHandle>) -> io::Result<Arc<Self>> {
        let raw = child.raw_handle().ok_or(io::ErrorKind::NotFound)?;
        let supervisor = match job.and_then(|job| {
            // SAFETY: child and job own the handles for this call.
            if unsafe { AssignProcessToJobObject(job.as_raw_handle(), raw) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }) {
            Ok(job) => Self::Job(job),
            Err(err) => {
                // A parent job can prohibit nesting. Keep the original child
                // running; this fallback supervises only the root process.
                log::warn!(
                    "Windows job unavailable; supervising tunnel process directly: {}",
                    err
                );
                // SAFETY: child still owns raw. Duplicate it for the stop path
                // rather than opening a potentially recycled PID later.
                Self::Direct(unsafe { BorrowedHandle::borrow_raw(raw) }.try_clone_to_owned()?)
            }
        };
        Ok(Arc::new(supervisor))
    }

    fn active_processes(&self) -> io::Result<u32> {
        let job = match self {
            Self::Job(job) => job,
            Self::Direct(process) => {
                // SAFETY: self retains the process handle for this nonblocking query.
                return match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
                    WAIT_OBJECT_0 => Ok(0),
                    WAIT_TIMEOUT => Ok(1),
                    _ => Err(io::Error::last_os_error()),
                };
            }
        };
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: the accounting buffer matches the information class and
        // remains writable until the query returns.
        if unsafe {
            QueryInformationJobObject(
                job.as_raw_handle(),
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
        // SAFETY: each variant owns a handle of the corresponding type.
        let result = unsafe {
            match self {
                Self::Job(job) => TerminateJobObject(job.as_raw_handle(), 1),
                Self::Direct(process) => TerminateProcess(process.as_raw_handle(), 1),
            }
        };
        if result == 0 {
            let err = io::Error::last_os_error();
            // TerminateProcess can race a natural exit.
            if !matches!(self.active_processes(), Ok(0)) {
                return Err(err);
            }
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
                log::warn!("Cannot confirm tunnel process cleanup: {}", err);
            }
            sleep(delay).await;
            delay = (delay * 2).min(Duration::from_secs(5));
        }
    }
}

impl RuntimeManager {
    pub async fn stop(&self, _app: &AppHandle, tunnel_id: &str) -> io::Result<()> {
        self.stop_windows(Some(tunnel_id), Instant::now() + STOP_TIMEOUT)
            .await
    }

    pub async fn stop_all(&self, _app: &AppHandle) -> io::Result<()> {
        self.stop_windows(None, Instant::now() + STOP_TIMEOUT).await
    }

    async fn stop_windows(&self, tunnel_id: Option<&str>, deadline: Instant) -> io::Result<()> {
        let mut pending = Vec::new();
        let mut failure = None;
        {
            let mut instances = self.instances.lock().await;
            for (id, state) in instances.iter_mut() {
                if tunnel_id.is_some_and(|target| id != target) {
                    continue;
                }
                let Some(process) = state.process.as_mut() else {
                    if tunnel_id.is_some() {
                        state.mark_stopped();
                    }
                    continue;
                };
                if process.stopping.is_none() {
                    log::info!("tunnel {} stopping, pid {}", id, process.pid);
                    if let Err(err) = process.supervisor.terminate() {
                        log::warn!("Failed to stop tunnel {}: {}", id, err);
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
        // Signal every tunnel before waiting, using a single shutdown budget.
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
    use crate::process::{InstanceState, LaunchSpec, LogSignal};
    use std::process::Stdio;
    use tokio::io::AsyncWriteExt;
    use tokio::time::timeout;

    fn idle_child(deny_job: bool) -> (Child, Arc<Supervisor>) {
        let mut cmd = Command::new("cmd.exe");
        cmd.args(["/D", "/Q"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let job = prepare_job(&mut cmd);
        let child = cmd.spawn().unwrap();
        let job = if deny_job {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            job
        };
        let supervisor = Supervisor::attach(&child, job).unwrap();
        (child, supervisor)
    }

    #[tokio::test]
    async fn denied_job_still_allows_start_and_direct_stop() {
        let (mut child, supervisor) = idle_child(true);
        assert!(matches!(&*supervisor, Supervisor::Direct(_)));
        assert!(child.try_wait().unwrap().is_none());
        let _stdin = child.stdin.take();
        supervisor.terminate().unwrap();
        timeout(STOP_TIMEOUT, child.wait()).await.unwrap().unwrap();
        assert_eq!(supervisor.active_processes().unwrap(), 0);
        // A concurrent natural exit must not turn stop into a failure.
        supervisor.terminate().unwrap();
    }

    #[tokio::test]
    async fn root_exit_drains_job_descendants_but_not_other_tunnels() {
        let (mut first, job) = idle_child(false);
        let (mut second, other) = idle_child(false);
        assert!(matches!(&*job, Supervisor::Job(_)));
        assert!(matches!(&*other, Supervisor::Job(_)));
        // Job membership only covers children created after assignment.
        let mut stdin = first.stdin.take().unwrap();
        stdin.write_all(b"cmd.exe /D /Q\r\n").await.unwrap();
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
    async fn stop_all_signals_both_modes_even_with_an_expired_deadline() {
        let runtime = RuntimeManager::new();
        let mut children = Vec::new();
        for (id, deny_job) in [("a", false), ("b", true)] {
            let (child, supervisor) = idle_child(deny_job);
            runtime.instances.lock().await.insert(
                id.into(),
                InstanceState {
                    provider: "frpc".into(),
                    process: Some(Process::new(child.id().unwrap(), supervisor)),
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
