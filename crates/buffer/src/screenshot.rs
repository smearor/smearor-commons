//! `screenshot` feature: F12-style widget-tree captures to PNG.
//!
//! [`take`] renders a widget offscreen through
//! [`WidgetPixelBufferExt::capture`], then encodes and writes the PNG
//! on a worker thread so a capture never stalls a frame. Files land
//! under `~/Pictures/<app>` — the config dir where the platform
//! reports no pictures directory — named `<app>-<date>_<time>.png`.

use crate::PixelBuffer;
use crate::Rgba;
use crate::WidgetPixelBufferExt;
use gtk4::Widget;
use gtk4::glib::DateTime;
use smearor_commons_xdg::AppDirs;
use smearor_commons_xdg::AppName;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use tracing::warn;

/// `YYYY-MM-DD_HH-MM-SS` in local time for the file name - UTC
/// when the platform cannot tell its offset, epoch seconds as the
/// last resort.
fn stamp() -> String {
    let format = |now: DateTime| now.format("%Y-%m-%d_%H-%M-%S").map(|stamp| stamp.to_string()).ok();
    DateTime::now_local()
        .ok()
        .and_then(format)
        .or_else(|| DateTime::now_utc().ok().and_then(format))
        .unwrap_or_else(epoch_stamp)
}

/// Epoch seconds as the file name fallback when the clock refuses
/// to format.
fn epoch_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_default()
}

impl PixelBuffer<Rgba> {
    /// Writes the buffer as `<app>-<date>_<time>.png` under
    /// `dirs.pictures_dir_or_default()` - the written path on
    /// success, `None` on failure.
    pub fn save_screenshot(&self, dirs: &AppDirs) -> Option<PathBuf> {
        let app = dirs.app();
        let stamp = stamp();
        let directory = dirs.pictures_dir_or_default();
        // Two captures inside the same second both deserve a file -
        // bump the suffix until a free name shows up.
        let mut path = directory.join(format!("{app}-{stamp}.png"));
        for number in 1..100 {
            if !path.exists() {
                break;
            }
            path = directory.join(format!("{app}-{stamp}-{number}.png"));
        }
        if std::fs::create_dir_all(&directory).is_err() || self.save_png(&path).is_err() {
            warn!(path = %path.display(), "screenshot write failed");
            return None;
        }
        Some(path)
    }
}

/// Renders `widget` offscreen and saves it as `<app>-<stamp>.png`
/// on a worker thread - the written path on success, `None` on
/// failure.
pub async fn take(widget: &Widget, app_name: impl Into<AppName>) -> Option<PathBuf> {
    let buffer = match widget.capture() {
        Ok(buffer) => buffer,
        Err(error) => {
            warn!(%error, "screenshot capture failed");
            return None;
        }
    };
    let dirs = AppDirs::new(app_name.into());
    let (sender, receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = sender.send_blocking(buffer.save_screenshot(&dirs));
    });
    receiver.recv().await.ok()?
}
