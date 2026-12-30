use std::{io, ptr::null};
use windows_sys::{
    Win32::{Foundation::*, System::Threading::*},
    core::w,
};

// Serialize FindWindow + CreateWindow so two launchers cannot both become owners.
pub struct StartupLock(HANDLE);
impl StartupLock {
    pub fn acquire() -> io::Result<Self> {
        unsafe {
            let handle = CreateMutexW(null(), 0, w!("Local\\TinyHand.Rust.Startup"));
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            match WaitForSingleObject(handle, 5000) {
                WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Self(handle)),
                result => {
                    let err = if result == WAIT_TIMEOUT {
                        io::Error::new(io::ErrorKind::TimedOut, "TinyHand startup timed out")
                    } else {
                        io::Error::last_os_error()
                    };
                    CloseHandle(handle);
                    Err(err)
                }
            }
        }
    }
}
impl Drop for StartupLock {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}
