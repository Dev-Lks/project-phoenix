use std::path::PathBuf;

use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, SetCurrentProcessExplicitAppUserModelID, ShellLink};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::core::{HSTRING, Interface};

pub const AUMID: &str = "RoxasYTB.DiscordPhoenix";
const SHORTCUT_NAME: &str = "Discord Phoenix.lnk";

fn shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs").join(SHORTCUT_NAME))
}

pub fn apply_at_startup() {
    // SAFETY: called once on the main thread before any window or toast exists.
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID)) };
    std::thread::spawn(|| {
        if let Err(e) = ensure_shortcut() {
            tracing::warn!("could not create the Start menu shortcut: {e}");
        }
    });
}

fn ensure_shortcut() -> windows::core::Result<()> {
    let (Some(lnk), Ok(exe)) = (shortcut_path(), std::env::current_exe()) else {
        return Ok(());
    };
    // SAFETY: COM is initialised on this dedicated thread and released before it returns.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let r = write_shortcut(&lnk, &exe);
        CoUninitialize();
        r
    }
}

unsafe fn write_shortcut(lnk: &std::path::Path, exe: &std::path::Path) -> windows::core::Result<()> {
    // SAFETY: plain COM calls on interfaces created here, on an initialised apartment.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let file: IPersistFile = link.cast()?;
        if lnk.exists() && file.Load(&HSTRING::from(lnk.as_os_str()), windows::Win32::System::Com::STGM(0)).is_ok() {
            let store: IPropertyStore = link.cast()?;
            let current = store.GetValue(&PKEY_AppUserModel_ID).map(|v| v.to_string()).unwrap_or_default();
            let mut target = [0u16; 32768];
            let _ = link.GetPath(&mut target, std::ptr::null_mut(), 0);
            let len = target.iter().position(|&c| c == 0).unwrap_or(0);
            if current == AUMID && String::from_utf16_lossy(&target[..len]) == exe.to_string_lossy() {
                return Ok(());
            }
        }
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        link.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;
        link.SetDescription(&HSTRING::from("Discord Phoenix"))?;
        let store: IPropertyStore = link.cast()?;
        store.SetValue(&PKEY_AppUserModel_ID, &PROPVARIANT::from(AUMID))?;
        store.Commit()?;
        let file: IPersistFile = link.cast()?;
        if let Some(dir) = lnk.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        file.Save(&HSTRING::from(lnk.as_os_str()), true)
    }
}
