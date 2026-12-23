//! The main window, created here rather than in tauri.conf.json so its WebView2 profile lives in
//! the app's data folder instead of %LOCALAPPDATA%. Frameless; shown by the frontend once the
//! first frame is rendered.

use std::path::Path;

use tauri::window::Color;
use tauri::{AppHandle, LogicalSize, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::error::Result;

pub const LABEL: &str = "main";
/// The smallest page the layout is drawn for.
const MIN_PAGE: (f64, f64) = (1100.0, 700.0);

pub fn create(app: &AppHandle, webview_data: &Path) -> Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("LoL Diff")
        .inner_size(1360.0, 860.0)
        .min_inner_size(MIN_PAGE.0, MIN_PAGE.1)
        .decorations(false)
        .shadow(native_frame())
        .visible(false)
        .center()
        .background_color(Color(11, 10, 28, 255))
        .data_directory(webview_data.to_path_buf())
        .build()?;
    keep_minimum_page(&window)
}

/// With the window shadow, the invisible frame is taken out of the page but left out of the
/// minimum size, so the edges could be dragged until the page is smaller than MIN_PAGE. The frame
/// is added back once the window exists and can be measured (it is zero without the shadow).
fn keep_minimum_page(window: &WebviewWindow) -> Result<()> {
    let min = with_frame(MIN_PAGE, window.outer_size()?, window.inner_size()?, window.scale_factor()?);
    window.set_min_size(Some(min))?;
    Ok(())
}

/// `page` (logical) grown by what the window has around its page (`outer` minus `inner`, physical).
fn with_frame(page: (f64, f64), outer: PhysicalSize<u32>, inner: PhysicalSize<u32>, scale: f64) -> LogicalSize<f64> {
    let frame = |outer: u32, inner: u32| f64::from(outer.saturating_sub(inner)) / scale;
    LogicalSize::new(page.0 + frame(outer.width, inner.width), page.1 + frame(outer.height, inner.height))
}

/// Windows 11 gives the frameless window its border, shadow and rounded corners through Tauri's
/// window shadow. On Windows 10 that frame has no top edge, so it stays off and the page draws a
/// 1px border on all four sides instead (src/shared/ui/titlebar).
#[cfg(windows)]
fn native_frame() -> bool {
    windows_version::OsVersion::current().build >= 22000
}

#[cfg(not(windows))]
fn native_frame() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minimum_grows_by_the_frame_in_logical_pixels() {
        let size = |w, h| PhysicalSize::new(w, h);
        assert_eq!(with_frame(MIN_PAGE, size(1376, 869), size(1360, 860), 1.0), LogicalSize::new(1116.0, 709.0));
        assert_eq!(with_frame(MIN_PAGE, size(2064, 1304), size(2040, 1290), 1.5), LogicalSize::new(1116.0, 700.0 + 14.0 / 1.5));
        // No window shadow (Windows 10): nothing around the page.
        assert_eq!(with_frame(MIN_PAGE, size(1360, 860), size(1360, 860), 1.0), LogicalSize::new(1100.0, 700.0));
    }
}
