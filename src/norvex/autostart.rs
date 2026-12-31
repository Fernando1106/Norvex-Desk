//! "Start with Windows", in Settings. When it is off, it is the program that starts the service when it is opened, instead of
//! Windows, and the service stops shortly after it is closed. As it is still the service who answers, the ID, the password and the
//! control of the windows that ask for permission are the same as with it on.
//!
//! The choice is the start type of the service, not an option of ours: there is nothing that could contradict it.

use hbb_common::{bail, log, sysinfo::System, tokio, ResultType};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_service::{
    service::{ServiceAccess, ServiceStartType},
    service_manager::{ServiceManager, ServiceManagerAccess},
    Error,
};

/// The permissions Windows gives a service.
const ACCESS: &str = "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)";
/// The same, and that whoever is at the computer (`IU`) can start it (`RP`), but not stop or change it.
const ACCESS_TO_START: &str = "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWRPLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)";

const START_TIMEOUT: Duration = Duration::from_secs(8);
const CHECK_INTERVAL: Duration = Duration::from_secs(3);
/// Closed for less than this may be the program opening again, after an update for example.
const CLOSED_TIMEOUT: Duration = Duration::from_secs(10);

static TRAY_IS_OVER: AtomicBool = AtomicBool::new(false);

fn start_type() -> Option<ServiceStartType> {
    let service = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .and_then(|manager| {
            manager.open_service(crate::get_app_name(), ServiceAccess::QUERY_CONFIG)
        })
        .ok()?;
    Some(service.query_config().ok()?.start_type)
}

/// Whether it is off.
pub fn is_on_demand() -> bool {
    start_type() == Some(ServiceStartType::OnDemand)
}

/// For Settings: `Y`, `N`, or nothing where there is no service to choose for.
pub fn state() -> String {
    if !crate::platform::is_cur_exe_the_installed() {
        return String::new();
    }
    match start_type() {
        Some(ServiceStartType::AutoStart) => "Y",
        Some(ServiceStartType::OnDemand) => "N",
        _ => "",
    }
    .to_owned()
}

fn commands(on: bool) -> String {
    let app_name = crate::get_app_name();
    let (start, access) = if on {
        ("auto", ACCESS)
    } else {
        ("demand", ACCESS_TO_START)
    };
    format!(
        "
sc sdset {app_name} \"{access}\"
if not \"%errorlevel%\"==\"0\" exit /b %errorlevel%
sc config {app_name} start= {start}
if not \"%errorlevel%\"==\"0\" exit /b %errorlevel%
"
    )
}

/// Asks for administrator permission.
pub fn set(on: bool) -> ResultType<()> {
    if state().is_empty() {
        bail!("there is no service of this copy");
    }
    crate::platform::windows::run_elevated(format!("\nchcp 65001{}", commands(on)), "autostart")
}

/// To be added to the commands of an installation, which creates the service again: it stays off if it was.
pub fn commands_to_keep() -> String {
    if is_on_demand() {
        commands(false)
    } else {
        String::new()
    }
}

/// When the program is opened, before anything looks for the service.
pub fn start_service() {
    if is_on_demand() && crate::platform::is_cur_exe_the_installed() {
        if let Err(err) = start_and_wait() {
            log::error!("Failed to start the service: {err}");
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn start_and_wait() -> ResultType<()> {
    const ERROR_ACCESS_DENIED: i32 = 5;
    let service = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?
        .open_service(crate::get_app_name(), ServiceAccess::START)?;
    let started = Instant::now();
    while started.elapsed() < START_TIMEOUT {
        if !crate::platform::is_self_service_running() {
            match service.start::<&str>(&[]) {
                Err(Error::Winapi(err)) if err.raw_os_error() == Some(ERROR_ACCESS_DENIED) => {
                    return Err(err.into());
                }
                // Already starting, or still stopping: it is tried again
                _ => {}
            }
        } else if crate::ipc::connect(1000, "").await.is_ok() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    bail!("it did not answer")
}

/// For the service: whether it has to stop, as the program has been closed.
pub struct ProgramWatch {
    checked: Instant,
    closed: Option<Instant>,
}

impl ProgramWatch {
    pub fn new() -> Self {
        Self {
            checked: Instant::now(),
            closed: None,
        }
    }

    pub fn is_over(&mut self) -> bool {
        if self.checked.elapsed() < CHECK_INTERVAL {
            return false;
        }
        self.checked = Instant::now();
        if !is_on_demand() || is_program_open() {
            self.closed = None;
            return false;
        }
        let over = self.closed.get_or_insert(self.checked).elapsed() >= CLOSED_TIMEOUT;
        if over {
            log::info!("The program is closed: the service stops");
        }
        over
    }
}

/// A window of any user, also the one that shows who is connected to this computer: nobody is cut off.
fn is_program_open() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return true;
    };
    let exe = exe.to_string_lossy().to_lowercase();
    let mut system = System::new();
    system.refresh_processes();
    let open = system.processes().values().any(|process| {
        process.exe().to_string_lossy().to_lowercase() == exe && is_window(process.cmd())
    });
    open
}

fn is_window(command_line: &[String]) -> bool {
    !matches!(
        command_line.get(1).map(String::as_str),
        Some("--service" | "--server" | "--tray")
    )
}

/// Whether the icon by the clock, which Windows always opens, has nothing to show.
pub fn is_tray_unneeded() -> bool {
    is_on_demand() && !crate::platform::is_self_service_running()
}

pub fn watch_tray() {
    std::thread::spawn(|| {
        let mut unneeded = 0;
        while unneeded < 2 {
            std::thread::sleep(CHECK_INTERVAL);
            unneeded = if is_tray_unneeded() { unneeded + 1 } else { 0 };
        }
        TRAY_IS_OVER.store(true, Ordering::Relaxed);
    });
}

pub fn is_tray_over() -> bool {
    TRAY_IS_OVER.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_user_opens_keeps_the_service() {
        let is_window = |args: &[&str]| {
            let command_line: Vec<_> = std::iter::once("NorvexDesk.exe")
                .chain(args.iter().copied())
                .map(str::to_owned)
                .collect();
            super::is_window(&command_line)
        };
        for background in ["--service", "--server", "--tray"] {
            assert!(!is_window(&[background]));
        }
        assert!(is_window(&[]));
        assert!(is_window(&["--cm"]));
        assert!(is_window(&["--connect", "123456789"]));
    }

    #[test]
    fn being_off_only_adds_starting_it() {
        assert_eq!(ACCESS_TO_START.replace("CCLCSWRPLO", "CCLCSWLO"), ACCESS);
        assert!(commands(false).contains("start= demand"));
        assert!(commands(true).contains(ACCESS));
    }
}
