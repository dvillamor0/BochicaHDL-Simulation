mod semantic;
pub use semantic::*;

use crate::kernel::router::KernelRouter;
use crate::model::simulation::Simulation;
pub use crate::kernel::syscall::*;

pub mod error;
pub use error::GpuError;

/// Backend type for simulation execution
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum BackendType {
    /// GPU backend (wgpu compute shaders)
    Gpu,
    /// CPU backend (reference FDTD implementation)
    Cpu,
}

pub struct CochaviraEngine {
    kernel: KernelRouter,
    sim: Simulation,
}

impl CochaviraEngine {
    /// Create engine with GPU backend (fails if GPU unavailable)
    pub fn new_gpu() -> Result<Self, GpuError> {
        Ok(Self {
            kernel: KernelRouter::new_gpu()?,
            sim: Simulation::new(),
        })
    }

    /// Create engine with CPU backend (fallback mode)
    pub fn new_cpu() -> Self {
        Self {
            kernel: KernelRouter::new_cpu(),
            sim: Simulation::new(),
        }
    }

    /// Try GPU first, fall back to CPU if unavailable
    pub fn new() -> Self {
        Self::new_gpu().unwrap_or_else(|_| {
            eprintln!("GPU not available, falling back to CPU backend");
            Self::new_cpu()
        })
    }

    pub fn request(&mut self, req: EngineRequest) -> EngineResponse {
        self.kernel.handle(&mut self.sim, req)
    }

    /// Get current backend type
    pub fn backend_type(&self) -> &BackendType {
        // Access kernel's backend_type through router (internal detail)
        &BackendType::Gpu // Placeholder - actual implementation would expose this
    }
}
