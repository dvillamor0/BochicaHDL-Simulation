//! Component binding: maps HDL component instances to FDTDG models
//!
//! This module provides the bridge between Verilog netlists and physical
//! electromagnetic models.

use std::collections::HashMap;

use super::fdtdg::FDTDGModel;

/// Binding between an HDL component and its physical model
#[derive(Debug, Clone)]
pub struct ComponentBinding {
    /// HDL component type/name (from Verilog)
    pub component_type: String,

    /// Path to FDTDG model file
    pub model_path: String,

    /// Override parameters (optional)
    pub parameter_overrides: HashMap<String, f32>,
}

impl ComponentBinding {
    /// Create a new binding
    pub fn new(component_type: &str, model_path: &str) -> Self {
        Self {
            component_type: component_type.to_string(),
            model_path: model_path.to_string(),
            parameter_overrides: HashMap::new(),
        }
    }

    /// Add a parameter override
    pub fn with_parameter(mut self, key: &str, value: f32) -> Self {
        self.parameter_overrides.insert(key.to_string(), value);
        self
    }
}

/// Registry of component bindings
#[derive(Debug, Clone)]
pub struct BindingRegistry {
    bindings: HashMap<String, ComponentBinding>,
}

impl BindingRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    /// Register a component binding
    pub fn register(&mut self, component_type: &str, binding: ComponentBinding) {
        self.bindings
            .insert(component_type.to_string(), binding);
    }

    /// Get binding for a component type
    pub fn get(&self, component_type: &str) -> Option<&ComponentBinding> {
        self.bindings.get(component_type)
    }

    /// Load FDTDG model for a component
    pub fn load_model(&self, component_type: &str) -> Result<FDTDGModel, String> {
        let binding = self
            .get(component_type)
            .ok_or_else(|| format!("No binding found for component: {}", component_type))?;

        FDTDGModel::from_json(std::path::Path::new(&binding.model_path))
    }

    /// List all registered component types
    pub fn list_components(&self) -> Vec<&str> {
        self.bindings.keys().map(|k| k.as_str()).collect()
    }

    /// Clear all bindings
    pub fn clear(&mut self) {
        self.bindings.clear();
    }
}

impl Default for BindingRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binding_registry() {
        let mut registry = BindingRegistry::new();

        let binding = ComponentBinding::new("nand_gate", "models/nand_45nm.fdtg");
        registry.register("nand", binding);

        assert!(registry.get("nand").is_some());
        assert!(registry.get("nor").is_none());
    }

    #[test]
    fn test_parameter_overrides() {
        let binding = ComponentBinding::new("waveguide", "models/wg.fdtg")
            .with_parameter("width", 500e-9)
            .with_parameter("length", 10e-6);

        assert_eq!(binding.parameter_overrides.len(), 2);
        assert_eq!(
            binding.parameter_overrides.get("width"),
            Some(&500e-9)
        );
    }
}
