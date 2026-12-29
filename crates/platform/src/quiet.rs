//! "Do not disturb" of Windows. While it is on, notifications arrive without a banner, so only ours shows.
//! (The switch for the banners of a single program is no use: Windows looks at it only now and then.)
use std::path::Path;
use windows::core::*;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;

const SETTINGS: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
const OFF: &str = "Microsoft.QuietHoursProfile.Unrestricted";
const ON: &str = "Microsoft.QuietHoursProfile.PriorityOnly";

/// Not in the documentation; the settings of Windows use it.
#[interface("6bff4732-81ec-4ffb-ae67-b6c1bc29631f")]
unsafe trait IQuietHours: IUnknown {
    fn get(&self, profile: *mut PWSTR) -> HRESULT;
    fn put(&self, profile: PCWSTR) -> HRESULT;
}

/// It answers from another process, so it is asked on a thread of its own.
fn ask<T: Send>(f: impl FnOnce(&IQuietHours) -> Result<T> + Send) -> Option<T> {
    std::thread::scope(|s| {
        s.spawn(|| unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
            let out = CoCreateInstance::<_, IQuietHours>(&SETTINGS, None, CLSCTX_LOCAL_SERVER).and_then(|q| f(&q)).ok();
            CoUninitialize();
            out
        })
        .join()
        .ok()
        .flatten()
    })
}
fn profile() -> Option<String> {
    ask(|q| unsafe {
        let mut p = PWSTR::null();
        q.get(&mut p).ok()?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        Ok(s)
    })
}
fn put(p: &str) -> bool {
    let p = HSTRING::from(p);
    ask(|q| unsafe { q.put(PCWSTR(p.as_ptr())).ok() }).is_some()
}

/// One copy of the program may still be cleaning up while the next one starts. Only one of them at a time.
fn alone<T>(f: impl FnOnce() -> T) -> T {
    unsafe {
        let lock = CreateMutexW(None, false, w!("Local\\ATDesktop-quiet")).ok();
        if let Some(l) = lock {
            WaitForSingleObject(l, 5000);
        }
        let out = f();
        if let Some(l) = lock {
            let _ = ReleaseMutex(l);
            let _ = CloseHandle(l);
        }
        out
    }
}

/// Switch it on. `mark` is a file that says it was us, for whoever has to clean up. Somebody who had it on
/// anyway keeps it.
pub fn hold(mark: &Path) -> bool {
    alone(|| match profile() {
        Some(p) if p == OFF => std::fs::write(mark, OFF).is_ok() && put(ON),
        Some(_) => true,
        None => false,
    })
}
/// Off again, if it was us and nobody has changed it since. `needed`: another copy has taken over and wants
/// it on.
pub fn release(mark: &Path, needed: impl Fn() -> bool) {
    alone(|| if mark.exists() && !needed() { off(mark) })
}
fn off(mark: &Path) {
    let done = match profile() {
        Some(p) if p == ON => put(OFF),
        Some(_) => true,
        None => false,
    };
    if done {
        let _ = std::fs::remove_file(mark);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "switches Do not disturb of Windows on and off again"]
    fn it_is_put_back_as_it_was() {
        let mark = std::env::temp_dir().join("atdesktop-quiet-test");
        let before = profile().unwrap();
        assert!(hold(&mark));
        assert_ne!(profile().unwrap(), OFF);
        release(&mark, || true);
        assert_ne!(profile().unwrap(), OFF, "another copy still wants it");
        release(&mark, || false);
        assert_eq!((profile().unwrap(), mark.exists()), (before, false));
        // Nothing to do without the file.
        release(&mark, || false);
    }
}
