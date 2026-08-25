//! Pipelines de compute para los shaders de actualización FDTD.
//!
//! Misma advertencia que buffers.rs: no compilado/ejecutado sin GPU en
//! este entorno. El bind group layout aquí debe coincidir EXACTAMENTE
//! (mismo orden, mismo binding number) con las declaraciones
//! `@group(0) @binding(N)` de cada shader -- ver update_h_*.wgsl /
//! update_e_*.wgsl. Se usan dos variantes por campo (ref vs optimized,
//! ver la nota en los .wgsl) para poder cross-validar en hardware real
//! antes de confiar en la optimizada en producción.

use std::borrow::Cow;

const SHADER_UPDATE_H_REF: &str = include_str!("../../../../../shaders/update_h_ref.wgsl");
const SHADER_UPDATE_E_REF: &str = include_str!("../../../../../shaders/update_e_ref.wgsl");
const SHADER_UPDATE_H_OPT: &str = include_str!("../../../../../shaders/update_h_optimized.wgsl");
const SHADER_UPDATE_E_OPT: &str = include_str!("../../../../../shaders/update_e_optimized.wgsl");

pub struct FdtdPipelines {
    pub update_h: wgpu::ComputePipeline,
    pub update_e: wgpu::ComputePipeline,
    pub bind_group_layout_h: wgpu::BindGroupLayout,
    pub bind_group_layout_e: wgpu::BindGroupLayout,
}

fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Layout para update_h: binding 0=params(uniform), 1=e_field(read),
/// 2=h_field(read_write), 3=mu(read), 4=sigma_m(read) -- debe coincidir
/// con @group(0)@binding(N) en update_h_*.wgsl.
fn bind_group_layout_h(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fdtd_update_h_layout"),
        entries: &[
            uniform_entry(0),
            storage_entry(1, true),
            storage_entry(2, false),
            storage_entry(3, true),
            storage_entry(4, true),
        ],
    })
}

/// Layout para update_e: 0=params, 1=e_field(read_write), 2=h_field(read),
/// 3=epsilon(read), 4=sigma(read).
fn bind_group_layout_e(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fdtd_update_e_layout"),
        entries: &[
            uniform_entry(0),
            storage_entry(1, false),
            storage_entry(2, true),
            storage_entry(3, true),
            storage_entry(4, true),
        ],
    })
}

fn build_pipeline(
    device: &wgpu::Device,
    label: &str,
    shader_src: &str,
    entry_point: &str,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(shader_src)),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[layout],
        push_constant_ranges: &[],
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some(entry_point),
        compilation_options: Default::default(),
        cache: None,
    })
}

impl FdtdPipelines {
    /// `use_optimized`: variante con memoria compartida (más rápida,
    /// validada en CPU vía kernel::gpu_tiling_emulation pero NO en GPU
    /// real todavía) vs la de referencia (memoria global directa, más
    /// simple, más confianza sin haber podido probarla en hardware).
    /// Empezar con `use_optimized=false` en la primera corrida en una
    /// máquina real, comparar contra `true`, y solo confiar en la
    /// optimizada si ambas coinciden -- ver nota en los .wgsl.
    pub fn new(device: &wgpu::Device, use_optimized: bool) -> Self {
        let layout_h = bind_group_layout_h(device);
        let layout_e = bind_group_layout_e(device);

        let (src_h, src_e) = if use_optimized {
            (SHADER_UPDATE_H_OPT, SHADER_UPDATE_E_OPT)
        } else {
            (SHADER_UPDATE_H_REF, SHADER_UPDATE_E_REF)
        };

        let update_h = build_pipeline(device, "fdtd_update_h", src_h, "update_h", &layout_h);
        let update_e = build_pipeline(device, "fdtd_update_e", src_e, "update_e", &layout_e);

        Self { update_h, update_e, bind_group_layout_h: layout_h, bind_group_layout_e: layout_e }
    }
}
