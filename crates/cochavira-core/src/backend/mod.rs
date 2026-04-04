pub(crate) mod gpu;
pub(crate) mod cpu;

pub(crate) enum Backend {
    Gpu(gpu::backend::GpuBackend),
    Cpu(cpu::CpuBackend),
}
