//! Screen layout: whether a remembered window position is still on a monitor.

/// Whether a logical window position still lies on a monitor.
///
/// Windows reports monitor rectangles in physical pixels, so each rectangle is
/// converted with its own scale factor. Other platforms cannot tell before the
/// window exists, so the position is trusted there and clipping is left to the
/// window manager.
#[cfg(windows)]
pub fn position_on_screen(x: f32, y: f32) -> bool {
    use std::mem::{size_of, zeroed};

    use windows_sys::Win32::Foundation::{LPARAM, RECT, TRUE};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    struct Lookup {
        x: f64,
        y: f64,
        found: bool,
    }

    unsafe extern "system" fn visit(
        monitor: HMONITOR,
        _dc: HDC,
        _rect: *mut RECT,
        data: LPARAM,
    ) -> windows_sys::core::BOOL {
        // SAFETY: `data` points to the `Lookup` owned by `position_on_screen`.
        let lookup = unsafe { &mut *(data as *mut Lookup) };
        let mut info: MONITORINFO = unsafe { zeroed() };
        info.cbSize = size_of::<MONITORINFO>() as u32;

        if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            return TRUE;
        }

        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        let dpi = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
        let scale = if dpi == 0 && dpi_x > 0 {
            f64::from(dpi_x) / 96.0
        } else {
            1.0
        };

        // Rectangles are physical; the remembered position is logical.
        let rect = info.rcMonitor;
        let left = f64::from(rect.left) / scale;
        let top = f64::from(rect.top) / scale;
        let right = f64::from(rect.right) / scale;
        let bottom = f64::from(rect.bottom) / scale;

        if lookup.x >= left && lookup.x < right && lookup.y >= top && lookup.y < bottom {
            lookup.found = true;
            return 0;
        }

        TRUE
    }

    let mut lookup = Lookup {
        x: f64::from(x),
        y: f64::from(y),
        found: false,
    };

    // SAFETY: the callback only touches `lookup`, which outlives the call.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(visit),
            &mut lookup as *mut Lookup as LPARAM,
        );
    }

    lookup.found
}

#[cfg(not(windows))]
pub fn position_on_screen(_x: f32, _y: f32) -> bool {
    true
}
