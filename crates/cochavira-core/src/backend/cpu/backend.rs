use crate::model::simulation::FDTDGrid;
use crate::kernel::fdtd_cpu::step_fdtd_cpu;

pub struct CpuBackend;

impl CpuBackend {
    pub fn new() -> Self {
        Self
    }

    pub fn solve(&self, grid: &mut FDTDGrid) {
        step_fdtd_cpu(grid);
    }
}
