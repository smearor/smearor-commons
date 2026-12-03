//! `EffectRegistry` - maps effect names to factories.

use crate::gl::Effect;
use crate::gl::GlError;
use std::collections::HashMap;

/// A boxed effect constructor.
pub type EffectFactory = Box<dyn Fn() -> Box<dyn Effect> + Send + Sync>;

/// The name-to-factory table for `Effect` items (the consumer's
/// `effect = "water"` config key).
///
/// [`EffectRegistry::stock`] registers the shipped lineup
/// (`water`, `blobs`, `matrix`, `space`); embedders can
/// [`register`](EffectRegistry::register) custom effects on an
/// empty registry.
pub struct EffectRegistry {
    /// Name -> factory.
    factories: HashMap<String, EffectFactory>,
}

impl EffectRegistry {
    /// An empty registry - add factories via [`Self::register`].
    pub fn new() -> Self {
        Self { factories: HashMap::new() }
    }

    /// The shipped lineup: `water`, `blobs`, `matrix`, `space`.
    pub fn stock() -> Self {
        let mut registry = Self::new();
        registry.register("water", || Box::new(crate::gl::Water::default()));
        registry.register("blobs", || Box::new(crate::gl::Blobs::default()));
        registry.register("matrix", || Box::new(crate::gl::Matrix::default()));
        registry.register("space", || Box::new(crate::gl::Space::default()));
        registry
    }

    /// Registers `factory` under `name` (replaces an existing one).
    pub fn register(&mut self, name: &str, factory: impl Fn() -> Box<dyn Effect> + Send + Sync + 'static) {
        self.factories.insert(name.to_owned(), Box::new(factory));
    }

    /// All registered effect names, sorted.
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.factories.keys().map(String::as_str).collect();
        names.sort();
        names
    }

    /// Creates the effect registered under `name`.
    pub fn create(&self, name: &str) -> Result<Box<dyn Effect>, GlError> {
        self.factories
            .get(name)
            .map(|factory| factory())
            .ok_or_else(|| GlError::UnknownEffect(name.to_owned()))
    }
}

impl Default for EffectRegistry {
    /// The stock registry - same as [`EffectRegistry::stock`].
    fn default() -> Self {
        Self::stock()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_registry_knows_the_lineup() {
        let registry = EffectRegistry::stock();
        let names = registry.names();
        for expected in ["water", "blobs", "matrix", "space"] {
            assert!(names.contains(&expected), "missing {expected}");
        }
        assert!(registry.create("ghost").is_err());
    }

    #[test]
    fn empty_registry_rejects_stock_names() {
        let registry = EffectRegistry::new();
        assert!(registry.create("water").is_err());
    }
}
