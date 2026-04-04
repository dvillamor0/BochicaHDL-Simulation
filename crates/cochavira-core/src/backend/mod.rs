pub(crate) mod gpu;
// TODO pub(crate) mod cpu;

pub(crate) enum Backend {
    Gpu(gpu::backend::GpuBackend),
    Cpu,
    //TODO CpuBackend(cpu::backend::CpuBackend),
}
