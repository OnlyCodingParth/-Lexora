#[cfg(target_os = "windows")]
pub fn workstation_is_locked() -> bool {
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CloseDesktop, OpenInputDesktopW, DESKTOP_SWITCHDESKTOP,
    };

    unsafe {
        let desktop = OpenInputDesktopW(0, 0, DESKTOP_SWITCHDESKTOP);
        if desktop.is_null() {
            true
        } else {
            CloseDesktop(desktop);
            false
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn workstation_is_locked() -> bool {
    false
}
