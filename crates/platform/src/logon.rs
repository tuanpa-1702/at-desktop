//! Starting when the user signs in, through the Task Scheduler. Windows opens what is under its
//! `Run` key one program after the other and waits for each, up to half a minute. Whoever stands
//! last there can come minutes late, and a taskbar must not.
use crate::util::text;
use std::path::Path;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Variant::VARIANT;

/// What the program is started with.
pub const FLAG: &str = "--logon";

fn sid() -> Result<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t)?;
        // Aligned for the structure in front; the longest identifier is far smaller.
        let (mut b, mut n) = ([0u64; 32], 0);
        let got = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr() as _), size_of_val(&b) as u32, &mut n);
        let _ = CloseHandle(t);
        got?;
        let mut p = PWSTR::null();
        ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut p)?;
        let s = text(p.as_wide());
        let _ = LocalFree(Some(HLOCAL(p.0 as _)));
        Ok(s)
    }
}

fn plain(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
/// Without the settings here it would not start on battery, end after three days, and run at a low priority.
fn task(sid: &str, exe: &str, folder: &str) -> String {
    let (exe, folder) = (plain(exe), plain(folder));
    format!(
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{sid}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="User"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
<Actions Context="User"><Exec><Command>{exe}</Command><Arguments>{FLAG}</Arguments><WorkingDirectory>{folder}</WorkingDirectory></Exec></Actions>
</Task>"#
    )
}

/// All users of a computer share one folder of tasks, so the name says whose it is.
fn with<T: Send>(name: &str, f: impl FnOnce(&ITaskFolder, &BSTR, &str) -> Result<T> + Send) -> Result<T> {
    // On a thread of its own: the caller may have set up COM in another way, or not at all.
    std::thread::scope(|s| {
        let work = s.spawn(|| unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let r = (|| {
                let sid = sid()?;
                let to: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
                let none = VARIANT::default();
                to.Connect(&none, &none, &none, &none)?;
                f(&to.GetFolder(&BSTR::from("\\"))?, &BSTR::from(format!("{name} {sid}")), &sid)
            })();
            CoUninitialize();
            r
        });
        work.join().unwrap_or_else(|_| Err(E_FAIL.into()))
    })
}

pub fn set(name: &str, exe: &Path) -> Result<()> {
    let folder = std::env::var("USERPROFILE").unwrap_or_default();
    with(name, |to, name, sid| unsafe {
        let none = VARIANT::default();
        let xml = BSTR::from(task(sid, &exe.to_string_lossy(), &folder));
        to.RegisterTask(name, &xml, TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none).map(|_| ())
    })
}
/// Whether it is there and switched on.
pub fn on(name: &str) -> bool {
    with(name, |to, name, _| unsafe { Ok(to.GetTask(name)?.Enabled()?.as_bool()) }).unwrap_or(false)
}
/// Fine if there was none.
pub fn remove(name: &str) -> Result<()> {
    with(name, |to, name, _| unsafe {
        if to.GetTask(name).is_err() {
            return Ok(());
        }
        to.DeleteTask(name, 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_cannot_break_the_task() {
        let t = task("S-1-5-21-1", r"C:\R&D\<x>\ATDesktop.exe", r"C:\Users\a");
        assert!(t.contains(r"<Command>C:\R&amp;D\&lt;x&gt;\ATDesktop.exe</Command>"));
        assert!(t.contains("<Arguments>--logon</Arguments>"));
    }
    #[test]
    #[ignore = "adds a task to the Task Scheduler for a moment"]
    fn comes_and_goes() {
        let name = "AT Desktop test";
        // Ends at once, should somebody sign in just now.
        let exe = Path::new(r"C:\Windows\System32\where.exe");
        assert!(!on(name));
        set(name, exe).unwrap();
        set(name, exe).unwrap();
        assert!(on(name));
        remove(name).unwrap();
        assert!(!on(name));
        remove(name).unwrap();
    }
}
