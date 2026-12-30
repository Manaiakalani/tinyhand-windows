use super::*;
use windows_sys::Win32::Media::Audio::*;
pub fn play(index: usize) {
    unsafe {
        PlaySoundW(
            SOUNDS[index].1.as_ptr().cast(),
            null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
