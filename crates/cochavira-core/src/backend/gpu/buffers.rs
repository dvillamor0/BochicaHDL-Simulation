//! Buffers de GPU para el compute pipeline FDTD.
//!
//! ADVERTENCIA HONESTA: este archivo se escribió sin acceso a una GPU ni
//! a un `rustc` compatible con la versión de `wgpu` que usa este
//! workspace (ver docs/PATCH_NOTES) -- no se pudo compilar ni ejecutar
//! aquí. Se siguió con cuidado el patrón de API real ya presente en
//! `backend/gpu/context.rs` (mismo `wgpu` 29). El ALGORITMO de update
//! que ejecutan los shaders sí se validó exhaustivamente -- ver
//! `kernel/gpu_tiling_emulation.rs`, que reproduce en CPU la MISMA
//! lógica de tiling por workgroup y coincide bit a bit con el motor de
//! referencia en los tres escenarios probados (vacío con dimensiones no
//! múltiplo de tile, guía de onda real, PML activo). Lo que sigue sin
//! verificar aquí es la traducción Rust->wgpu-API en sí (creación de
//! buffers, bind groups, dispatch): validar en una máquina con GPU real
//! antes de producción.
//!
//! Layout: E y H se empaquetan como `[f32;4]` (xyz=campo, w=0) para que
//! el shader pueda usar `vec4<f32>` nativo (ver la nota extensa en
//! update_h_optimized.wgsl sobre por qué: alineación de WGSL en storage
//! buffers y carga/guardado vectorial de una sola transacción). El lado
//! CPU de `FDTDGrid` sigue usando `[f32;3]` sin relleno (no se cambia
//! esa estructura, ya validada) -- el empaquetado/desempaquetado a vec4
//! ocurre aquí, en la frontera Rust<->GPU, explícitamente.

use wgpu::util::DeviceExt;
use crate::model::simulation::FDTDGrid;

/// Espejo exacto (mismo layout de memoria) de `struct GridParams` en los
/// shaders WGSL -- 8 campos de 4 bytes = 32 bytes, múltiplo de 16 como
/// exige la alineación de uniform buffers en WGSL.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GridParamsGpu {
    pub nx: u32,
    pub ny: u32,
    pub nz: u32,
    pub _pad0: u32,
    pub dt: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
}

impl GridParamsGpu {
    pub fn from_grid(grid: &FDTDGrid) -> Self {
        Self {
            nx: grid.dims.0 as u32,
            ny: grid.dims.1 as u32,
            nz: grid.dims.2 as u32,
            _pad0: 0,
            dt: grid.dt as f32,
            dx: grid.cell_size.0,
            dy: grid.cell_size.1,
            dz: grid.cell_size.2,
        }
    }
}

/// Todos los buffers GPU que necesita un paso de simulación completo
/// (H luego E). Se crean una vez por tamaño de grid y se reutilizan
/// entre pasos -- recrearlos cada paso sería un desperdicio de ancho de
/// banda PCIe innecesario.
pub struct FdtdGpuBuffers {
    pub params: wgpu::Buffer,
    pub e: wgpu::Buffer,
    pub h: wgpu::Buffer,
    pub epsilon: wgpu::Buffer,
    pub mu: wgpu::Buffer,
    pub sigma: wgpu::Buffer,
    pub sigma_m: wgpu::Buffer,
    /// Buffers de staging para leer resultados de vuelta a la CPU (los
    /// buffers de `storage` no son directamente legibles por el host en
    /// wgpu; hace falta copiar a un buffer MAP_READ aparte).
    pub staging_e: wgpu::Buffer,
    pub staging_h: wgpu::Buffer,
    pub cell_count: usize,
    pub dims: (usize, usize, usize),
}

fn pack_vec3_to_vec4(src: &[[f32; 3]]) -> Vec<[f32; 4]> {
    src.iter().map(|v| [v[0], v[1], v[2], 0.0]).collect()
}

fn unpack_vec4_to_vec3(src: &[[f32; 4]], dst: &mut [[f32; 3]]) {
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d = [s[0], s[1], s[2]];
    }
}

impl FdtdGpuBuffers {
    /// Crea todos los buffers para un grid de este tamaño, subiendo el
    /// estado inicial (campos, materiales) tal como está en `grid` en
    /// este momento.
    pub fn new(device: &wgpu::Device, grid: &FDTDGrid) -> Self {
        let cell_count = grid.e.len();
        let params_data = GridParamsGpu::from_grid(grid);

        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_grid_params"),
            contents: bytemuck::bytes_of(&params_data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let e_packed = pack_vec3_to_vec4(&grid.e);
        let h_packed = pack_vec3_to_vec4(&grid.h);

        let storage_rw = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        let storage_ro = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;

        let e = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_e_field"),
            contents: bytemuck::cast_slice(&e_packed),
            usage: storage_rw,
        });
        let h = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_h_field"),
            contents: bytemuck::cast_slice(&h_packed),
            usage: storage_rw,
        });
        let epsilon = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_epsilon"),
            contents: bytemuck::cast_slice(&grid.epsilon),
            usage: storage_ro,
        });
        let mu = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_mu"),
            contents: bytemuck::cast_slice(&grid.mu),
            usage: storage_ro,
        });
        let sigma = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_sigma"),
            contents: bytemuck::cast_slice(&grid.sigma),
            usage: storage_ro,
        });
        let sigma_m = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fdtd_sigma_m"),
            contents: bytemuck::cast_slice(&grid.sigma_m),
            usage: storage_ro,
        });

        let vec4_bytes = (cell_count * std::mem::size_of::<[f32; 4]>()) as u64;
        let staging_e = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fdtd_staging_e"),
            size: vec4_bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let staging_h = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fdtd_staging_h"),
            size: vec4_bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        Self { params, e, h, epsilon, mu, sigma, sigma_m, staging_e, staging_h, cell_count, dims: grid.dims }
    }

    /// ¿Sigue sirviendo este set de buffers para `grid`, o hace falta
    /// recrearlos (cambió el tamaño del grid)?
    pub fn matches(&self, grid: &FDTDGrid) -> bool {
        self.dims == grid.dims
    }

    /// Sube epsilon/mu/sigma/sigma_m actuales -- necesario cuando la
    /// geometría del grid cambió desde la última vez (estampado de un
    /// nuevo componente, capa PML reaplicada, material Kerr recalculado
    /// en CPU antes de subir, etc.). Subir esto en CADA paso cuando la
    /// geometría NO cambió es ancho de banda desperdiciado -- quien
    /// llame a esto debe saber si hace falta o no (ver nota en backend.rs).
    pub fn upload_materials(&self, queue: &wgpu::Queue, grid: &FDTDGrid) {
        queue.write_buffer(&self.epsilon, 0, bytemuck::cast_slice(&grid.epsilon));
        queue.write_buffer(&self.mu, 0, bytemuck::cast_slice(&grid.mu));
        queue.write_buffer(&self.sigma, 0, bytemuck::cast_slice(&grid.sigma));
        queue.write_buffer(&self.sigma_m, 0, bytemuck::cast_slice(&grid.sigma_m));
    }

    /// Sube los campos E/H actuales -- necesario en la convención de
    /// llamada actual de `Kernel::step`, que pasa por CPU una vez por
    /// paso (ver nota de rendimiento extensa en backend.rs: mantener los
    /// buffers residentes en GPU durante N pasos sin subir/bajar cada
    /// vez sería más rápido, pero exige cambiar esa convención de
    /// llamada, fuera de alcance de este parche).
    pub fn upload_fields(&self, queue: &wgpu::Queue, grid: &FDTDGrid) {
        let e_packed = pack_vec3_to_vec4(&grid.e);
        let h_packed = pack_vec3_to_vec4(&grid.h);
        queue.write_buffer(&self.e, 0, bytemuck::cast_slice(&e_packed));
        queue.write_buffer(&self.h, 0, bytemuck::cast_slice(&h_packed));
    }

    /// Copia E/H de los buffers de storage a los de staging (léase con
    /// `download_fields` tras esperar a que el `Queue` termine).
    pub fn enqueue_readback(&self, encoder: &mut wgpu::CommandEncoder) {
        let bytes = (self.cell_count * std::mem::size_of::<[f32; 4]>()) as u64;
        encoder.copy_buffer_to_buffer(&self.e, 0, &self.staging_e, 0, bytes);
        encoder.copy_buffer_to_buffer(&self.h, 0, &self.staging_h, 0, bytes);
    }

    /// Lee de vuelta los buffers de staging (ya copiados vía
    /// `enqueue_readback`, con el `Queue` ya vaciado) hacia el
    /// `FDTDGrid` de la CPU.
    ///
    /// NOTA DE VERSIÓN (encontrada al verificar, no asumida): en wgpu 29
    /// `Device::poll` ya NO toma `wgpu::Maintain` -- ese tipo se
    /// renombró a `wgpu::PollType`, y el método ahora devuelve
    /// `Result<PollStatus, PollError>` en vez de un bool/Maintain. El
    /// código de abajo usa la firma real (`PollType::Wait { .. }` +
    /// `.expect(..)` sobre el Result) verificada contra la
    /// documentación pública de wgpu 29 -- no la firma más antigua
    /// (`Maintain::Wait`) que habría usado de memoria sin comprobar.
    pub fn download_fields(&self, device: &wgpu::Device, grid: &mut FDTDGrid) {
        let read_buffer = |buf: &wgpu::Buffer| -> Vec<[f32; 4]> {
            let slice = buf.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |res| {
                let _ = tx.send(res);
            });
            device
                .poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
                .expect("poll no debe fallar esperando un buffer de staging recién copiado");
            rx.recv().expect("el canal de map_async no debe cerrarse antes de responder")
                .expect("map_async no debe fallar en un buffer de staging recién copiado");
            let data = slice.get_mapped_range();
            let out: &[[f32; 4]] = bytemuck::cast_slice(&data);
            let out = out.to_vec();
            drop(data);
            buf.unmap();
            out
        };

        let e_packed = read_buffer(&self.staging_e);
        let h_packed = read_buffer(&self.staging_h);
        unpack_vec4_to_vec3(&e_packed, &mut grid.e);
        unpack_vec4_to_vec3(&h_packed, &mut grid.h);
    }
}
