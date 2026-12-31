//! `stylesheet` - display-wide `CssProvider` installation for
//! app-level stylesheets.

use gtk4::CssProvider;
use gtk4::gdk::Display;
use tracing::warn;

/// Installs `css` on the default display at `APPLICATION` priority -
/// the app's global stylesheet, so `USER`-priority providers (e.g.
/// `smearor-theme`'s `ThemeControl`) still override it.
///
/// No-op with a warning when no default display exists (headless
/// sessions).
pub fn install_stylesheet(css: &str) {
    let provider = CssProvider::new();
    provider.load_from_string(css);
    if let Some(display) = Display::default() {
        gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
    } else {
        warn!("no default display - stylesheet not installed");
    }
}
