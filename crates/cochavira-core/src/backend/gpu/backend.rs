//! Backend GPU real -- cierra el TODO que dejaba `solve()` sin
//! implementar desde el inicio del proyecto.
//!
//! ADVERTENCIA HONESTA (se repite aquí porque es el archivo que más
//! importa): escrito sin GPU ni rustc compatible con wgpu 29 en el
//! entorno de desarrollo -- no compilado ni ejecutado. El ALGORITMO que
//! ejecutan los shaders sí está validado exhaustivamente en CPU (ver
//! `kernel::gpu_tiling_emulation`, coincide bit a bit con el motor de
//! referencia). Lo que falta validar es la traducción Rust->wgpu-API en
//! sí: antes de confiar en esto en producción, correr en una máquina
//! con GPU real y comparar el resultado de `solve()` contra
//! `CpuBackend::solve()` sobre la misma condición inicial (mismo
//! criterio que ya usa el resto del proyecto para cross-validar CPU vs
//! GPU).
//!
//! Nota de rendimiento: la convención de llamada actual de
//! `Kernel::step` invoca `solve()` una vez POR PASO, recibiendo
//! `&mut Simulation` (grid incluido) cada vez. Para no divergir del
//! estado de la CPU entre llamadas, esta implementación sube E/H en
//! cada llamada y los baja de nuevo al terminar -- correcto, pero deja
//! sobre la mesa la optimización más importante de un backend GPU real:
//! mantener los buffers residentes en la GPU durante N pasos sin
//! round-trip por la CPU en cada uno. Eso requeriría que `Kernel::step`
//! acepte un recuento de pasos en vez de step-a-step, un cambio de API
//! más amplio que no se hizo aquí para no tocar el resto del kernel sin
//! poder probarlo. Documentado como la optimización natural siguiente.

use super::buffers::FdtdGpuBuffers;
use super::context::GpuContextImpl;
use super::pipelines::FdtdPipelines;
use crate::api::GpuError;
use crate::model::simulation::Simulation;

pub(crate) struct GpuBackend {
    pub ctx: GpuContextImpl,
    device_name: String,
    pipelines: FdtdPipelines,
    buffers: Option<FdtdGpuBuffers>,
    /// true = variante con memoria compartida (más rápida, validada en
    /// CPU pero no en GPU real todavía). Empezar en `false` (referencia)
    /// hasta cross-validar en hardware real -- ver nota de pipelines.rs.
    use_optimized_shaders: bool,
}

impl GpuBackend {
    pub fn new() -> Result<Self, GpuError> {
        let ctx = pollster::block_on(GpuContextImpl::new_async())
            .map_err(|_| GpuError::InitFailed)?;

        let name = ctx.adapter_info.name.clone();
        let pipelines = FdtdPipelines::new(&ctx.device, false);

        Ok(Self {
            ctx,
            device_name: name,
            pipelines,
            buffers: None,
            use_optimized_shaders: false,
        })
    }

    /// Cambia a la variante optimizada (memoria compartida) -- llamar
    /// solo después de validar en hardware real que da el mismo
    /// resultado que la de referencia (ver nota de pipelines.rs).
    pub fn enable_optimized_shaders(&mut self) {
        self.pipelines = FdtdPipelines::new(&self.ctx.device, true);
        self.use_optimized_shaders = true;
        self.buffers = None; // fuerza recreación de bind groups con el nuevo pipeline
    }

    pub fn solve(&mut self, sim: &mut Simulation) {
        let Some(grid) = sim.grid.as_mut() else {
            return; // sin grid inicializado, nada que resolver (igual que antes)
        };

        // (Re)crear buffers si es la primera vez o si el grid cambió de
        // tamaño. Los materiales (epsilon/mu/sigma/sigma_m) se suben
        // siempre por simplicidad y correccion -- optimizacion futura:
        // solo subirlos cuando la geometria realmente cambio (ver nota
        // de upload_materials en buffers.rs).
        let needs_new_buffers = match &self.buffers {
            Some(b) => !b.matches(grid),
            None => true,
        };
        if needs_new_buffers {
            self.buffers = Some(FdtdGpuBuffers::new(&self.ctx.device, grid));
        } else if let Some(buffers) = &self.buffers {
            buffers.upload_materials(&self.ctx.queue, grid);
            buffers.upload_fields(&self.ctx.queue, grid);
        }
        let buffers = self.buffers.as_ref().unwrap();

        let bind_group_h = self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fdtd_bind_group_h"),
            layout: &self.pipelines.bind_group_layout_h,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buffers.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: buffers.e.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: buffers.h.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: buffers.mu.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: buffers.sigma_m.as_entire_binding() },
            ],
        });
        let bind_group_e = self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fdtd_bind_group_e"),
            layout: &self.pipelines.bind_group_layout_e,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buffers.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: buffers.e.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: buffers.h.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: buffers.epsilon.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: buffers.sigma.as_entire_binding() },
            ],
        });

        // Despacho: workgroup_size=(8,8,4) en los shaders -> num
        // workgroups = ceil(dim/tile) por eje (mismo tile que valida
        // kernel::gpu_tiling_emulation).
        let (nx, ny, nz) = grid.dims;
        let wg_x = nx.div_ceil(8) as u32;
        let wg_y = ny.div_ceil(8) as u32;
        let wg_z = nz.div_ceil(4) as u32;

        let mut encoder = self.ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("fdtd_step_encoder"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("fdtd_update_h_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipelines.update_h);
            pass.set_bind_group(0, &bind_group_h, &[]);
            pass.dispatch_workgroups(wg_x, wg_y, wg_z);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("fdtd_update_e_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipelines.update_e);
            pass.set_bind_group(0, &bind_group_e, &[]);
            pass.dispatch_workgroups(wg_x, wg_y, wg_z);
        }
        buffers.enqueue_readback(&mut encoder);

        self.ctx.queue.submit(std::iter::once(encoder.finish()));
        buffers.download_fields(&self.ctx.device, grid);
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }
}
