use crate::{
    actions::{Action, SIZES, TIMES},
    catalog::*,
    render::*,
};
use std::{
    mem::size_of,
    ptr::{null, null_mut},
};
use tiny_skia::{PixmapMut, Point};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

mod audio;
mod instance;
pub mod settings;
mod tray;
mod window;
pub use audio::play;
pub use instance::StartupLock;
pub use tray::*;
pub use window::*;

pub mod startup;

mod paint;
mod popup;
