//! Registry of installed CSP format modules.

use crate::format::{FormatDescriptor, FormatModule, FunctionDescriptor};

/// Holds all format modules registered in the current platform session.
#[derive(Default)]
pub struct FormatRegistry {
    modules: Vec<Box<dyn FormatModule + Send + Sync>>,
}

impl FormatRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a format module.
    pub fn register<M: FormatModule + 'static>(&mut self, module: M) {
        self.modules.push(Box::new(module));
    }

    /// Returns descriptors for all registered format modules in registration order.
    pub fn descriptors(&self) -> Vec<FormatDescriptor> {
        self.modules.iter().map(|m| m.descriptor()).collect()
    }

    /// Returns each registered module descriptor paired with its exported functions.
    pub fn modules_with_functions(&self) -> Vec<(FormatDescriptor, &'static [FunctionDescriptor])> {
        self.modules
            .iter()
            .map(|m| (m.descriptor(), m.functions()))
            .collect()
    }
}
