// update_e_ref.wgsl -- variante de REFERENCIA (ver cabecera de
// update_h_ref.wgsl). vec4 nativo, memoria global directa, sin tiling.

struct GridParams {
    nx: u32,
    ny: u32,
    nz: u32,
    _pad0: u32,
    dt: f32,
    dx: f32,
    dy: f32,
    dz: f32,
}

@group(0) @binding(0) var<uniform> grid: GridParams;
@group(0) @binding(1) var<storage, read_write> e_field: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read>       h_field: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read>       epsilon: array<f32>;
@group(0) @binding(4) var<storage, read>       sigma: array<f32>;

fn cell_index(x: u32, y: u32, z: u32) -> u32 {
    return z * grid.nx * grid.ny + y * grid.nx + x;
}

fn e_loss_factors(sigma_val: f32, eps_inv: f32) -> vec2<f32> {
    let loss = sigma_val * eps_inv * grid.dt * 0.5;
    let ef = (1.0 - loss) / (1.0 + loss);
    let hf = grid.dt * eps_inv / (1.0 + loss);
    return vec2<f32>(ef, hf);
}

@compute @workgroup_size(8, 8, 4)
fn update_e(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let z = gid.z;
    if (x >= grid.nx || y >= grid.ny || z >= grid.nz) {
        return;
    }

    let idx = cell_index(x, y, z);
    let h_c = h_field[idx];
    let eps_inv = 1.0 / epsilon[idx];
    let lf = e_loss_factors(sigma[idx], eps_inv);
    let ef = lf.x;
    let hf = lf.y;

    var e_out = e_field[idx];

    if (z >= 1u && y >= 1u && x >= 1u && x < grid.nx - 1u) {
        let h_ym = h_field[cell_index(x, y - 1u, z)];
        let h_zm = h_field[cell_index(x, y, z - 1u)];
        let d_hz_dy = (h_c.z - h_ym.z) / grid.dy;
        let d_hy_dz = (h_c.y - h_zm.y) / grid.dz;
        e_out.x = ef * e_out.x + hf * (d_hz_dy - d_hy_dz);
    }
    if (z >= 1u && y >= 1u && y < grid.ny - 1u && x >= 1u) {
        let h_xm = h_field[cell_index(x - 1u, y, z)];
        let h_zm = h_field[cell_index(x, y, z - 1u)];
        let d_hx_dz = (h_c.x - h_zm.x) / grid.dz;
        let d_hz_dx = (h_c.z - h_xm.z) / grid.dx;
        e_out.y = ef * e_out.y + hf * (d_hx_dz - d_hz_dx);
    }
    if (z >= 1u && z < grid.nz - 1u && y >= 1u && x >= 1u) {
        let h_xm = h_field[cell_index(x - 1u, y, z)];
        let h_ym = h_field[cell_index(x, y - 1u, z)];
        let d_hy_dx = (h_c.y - h_xm.y) / grid.dx;
        let d_hx_dy = (h_c.x - h_ym.x) / grid.dy;
        e_out.z = ef * e_out.z + hf * (d_hy_dx - d_hx_dy);
    }

    e_field[idx] = e_out;
}
