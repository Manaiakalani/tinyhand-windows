use std::{io, os::windows::ffi::OsStrExt, path::Path, ptr::null_mut};
use windows_sys::{
    Win32::{Foundation::*, System::Registry::*},
    core::w,
};

#[cfg(not(test))]
const KEY: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
#[cfg(test)]
const KEY: *const u16 = w!("Software\\TinyHand.Tests.Startup");
const NAME: *const u16 = w!("TinyHand.Windows");

fn command(path: &Path) -> Vec<u16> {
    std::iter::once(b'"' as u16)
        .chain(path.as_os_str().encode_wide())
        .chain("\" --startup\0".encode_utf16())
        .collect()
}

pub fn enabled() -> io::Result<bool> {
    let mut bytes = 0;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut bytes,
        )
    };
    match status {
        ERROR_SUCCESS => Ok(true),
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(false),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

pub fn set(on: bool) -> io::Result<()> {
    let status = if on {
        let data = command(&std::env::current_exe()?);
        if data.len() > 260 {
            return Err(io::Error::other(
                "Move TinyHand to a shorter folder path before enabling startup.",
            ));
        }
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                NAME,
                REG_SZ,
                data.as_ptr().cast(),
                std::mem::size_of_val(data.as_slice()) as u32,
            )
        }
    } else {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) }
    };
    if status == ERROR_SUCCESS || (!on && status == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoted_command() {
        assert_eq!(
            String::from_utf16(&command(Path::new("C:\\My Apps\\Hand.exe"))).unwrap(),
            "\"C:\\My Apps\\Hand.exe\" --startup\0"
        );
    }
    #[test]
    #[ignore = "uses a private non-startup registry key"]
    fn registry_roundtrip() {
        assert!(!enabled().unwrap());
        set(true).unwrap();
        assert!(enabled().unwrap());
        set(false).unwrap();
        assert!(!enabled().unwrap());
        unsafe {
            RegDeleteKeyW(HKEY_CURRENT_USER, KEY);
        }
    }
}
