use super::*;
use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
pub(crate) const INK: u32 = 0x261e35;
pub(crate) const MUTED: u32 = 0x726b80;
pub(crate) const VIOLET: u32 = 0x7144ce;
pub(crate) const LINE: u32 = 0xe5e1ec;
pub(crate) const WHITE: u32 = 0xffffff;
pub(crate) fn scale(hwnd: HWND) -> f32 {
    unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd).max(96) as f32 / 96. }
}
pub(crate) fn rgb(hex: u32) -> u32 {
    hex.swap_bytes() >> 8
}
pub(crate) fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub(crate) fn fill(dc: HDC, r: RECT, color: u32) {
    unsafe {
        SetDCBrushColor(dc, rgb(color));
        FillRect(dc, &r, GetStockObject(DC_BRUSH));
    }
}
pub(crate) fn rounded(dc: HDC, r: RECT, radius: i32, bg: u32, border: u32) {
    unsafe {
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SelectObject(dc, GetStockObject(DC_PEN));
        SetDCBrushColor(dc, rgb(bg));
        SetDCPenColor(dc, rgb(border));
        RoundRect(dc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
    }
}
pub(crate) fn label(dc: HDC, r: RECT, value: &str, px: i32, bold: bool, fg: u32, center: bool) {
    text(
        dc,
        r,
        value,
        px,
        bold,
        fg,
        if center { DT_CENTER } else { DT_LEFT },
    )
}
pub(crate) fn text(dc: HDC, r: RECT, value: &str, px: i32, bold: bool, fg: u32, align: u32) {
    unsafe {
        let font = CreateFontW(
            -px,
            0,
            0,
            0,
            if bold { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            if value.starts_with(|c: char| (0xe000..=0xf8ff).contains(&(c as u32))) {
                w!("Segoe MDL2 Assets")
            } else {
                w!("Segoe UI")
            },
        );
        let previous = SelectObject(dc, font);
        SetTextColor(dc, rgb(fg));
        SetBkMode(dc, TRANSPARENT as i32);
        let flags = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | align;
        let mut box_rect = r;
        DrawTextW(dc, wide(value).as_ptr(), -1, &mut box_rect, flags);
        SelectObject(dc, previous);
        DeleteObject(font);
    }
}
pub(crate) fn bitmap(dc: HDC, x: i32, y: i32, pix: &Pixmap) {
    draw_pixmap(dc, x, y, pix, pix.width() as i32, pix.height() as i32)
}
pub(crate) fn draw_pixmap(dc: HDC, x: i32, y: i32, pix: &Pixmap, out_w: i32, out_h: i32) {
    let (w, h) = (pix.width() as i32, pix.height() as i32);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        StretchDIBits(
            dc,
            x,
            y,
            out_w,
            out_h,
            0,
            0,
            w,
            h,
            pix.data().as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}
pub(crate) fn logo(dc: HDC, d: i32, x: i32, y: i32) {
    if let (Some(mut pix), Ok(mut logo)) = (
        Pixmap::new(d as u32, d as u32),
        Pixmap::decode_png(include_bytes!("../../.github/logo.png")),
    ) {
        for p in logo.data_mut().as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        pix.fill(Color::WHITE);
        let s = d as f32 / logo.width() as f32;
        pix.draw_pixmap(
            0,
            0,
            logo.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_scale(s, s),
            None,
        );
        bitmap(dc, x, y, &pix);
    }
}
