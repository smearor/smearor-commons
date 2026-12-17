use tracing::warn;
use xmrs::core::module::Module;

/// Decodes `bytes` into a module - a `Box::leak` gives it a
/// `'static` address so any number of
/// [`crate::ModSource`]s can borrow it without self-reference
/// games. `None` (plus a warning) when the bytes don't parse.
pub fn decode_module(bytes: &'static [u8]) -> Option<&'static Module> {
    Module::load(bytes)
        .map(|module| Box::leak(Box::new(module)) as &'static Module)
        .map_err(|error| warn!(%error, "music module undecodable - track stays silent"))
        .ok()
}
