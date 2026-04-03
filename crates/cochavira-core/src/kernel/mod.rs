use crate::backend::Backend;
use crate::model::simulation::Simulation;
pub(crate) mod router;
pub(crate) mod semantics;
pub(crate) mod syscall;
pub(crate) mod scheduler;
pub(crate) mod topology;
pub(crate) mod fdtd_cpu;


pub(crate) struct Kernel {
    backend: Backend,
}

impl Kernel {
    pub fn new_gpu() -> Result<Self, crate::api::GpuError> {
        let gpu = crate::backend::gpu::backend::GpuBackend::new()?;
        Ok(Self {
            backend: Backend::Gpu(gpu),
        })
    }

    pub fn new_cpu() -> Self {
        Self {
            backend: Backend::Cpu,
        }
    }

    pub fn step(&mut self, sim: &mut Simulation) {
        match &mut self.backend {
            Backend::Gpu(b) => b.solve(sim),
            Backend::Cpu => {
                if let Some(ref mut grid) = sim.grid {
                    fdtd_cpu::step_fdtd_cpu(grid);
                }
            }
        }
    }

    pub fn device_name(&self) -> &str {
        match &self.backend {
            Backend::Gpu(b) => b.device_name(),
            Backend::Cpu => "CPU (fallback)",
        }
    }
}
