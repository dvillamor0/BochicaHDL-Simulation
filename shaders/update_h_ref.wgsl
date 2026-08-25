// update_h_ref.wgsl -- variante de REFERENCIA: memoria global directa,
// sin tiling. Traducción más simple y directa posible de
// update_h_fields() del CPU (ya validado con los bugs de escalonamiento
// y escala corregidos), con vec4 nativo (no array<f32> plano) para
// mantener el carácter vectorial del esquema de Yee.
//
// Existe a propósito junto a update_h_optimized.wgsl: la versión con
// memoria compartida es más rápida pero más compleja (más superficie
// para un bug de indexado que no pude probar sin GPU) -- esta versión
// de referencia, mucho más simple, es la que con más confianza puedo
// afirmar que es correcta con solo revisión manual. Validar ambas entre
// sí en hardware real antes de usar la optimizada en producción.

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
@group(0) @binding(1) var<storage, read>       e_field: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> h_field: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read>       mu: array<f32>;
@group(0) @binding(4) var<storage, read>       sigma_m: array<f32>;

fn cell_index(x: u32, y: u32, z: u32) -> u32 {
    return z * grid.nx * grid.ny + y * grid.nx + x;
}

fn h_loss_factors(sigma_m_val: f32, mu_inv: f32) -> vec2<f32> {
    let loss = sigma_m_val * mu_inv * grid.dt * 0.5;
    let hf = (1.0 - loss) / (1.0 + loss);
    let uf = grid.dt * mu_inv / (1.0 + loss);
    return vec2<f32>(hf, uf);
}

@compute @workgroup_size(8, 8, 4)
fn update_h(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let z = gid.z;
    if (x >= grid.nx || y >= grid.ny || z >= grid.nz) {
        return;
    }

    let idx = cell_index(x, y, z);
    let e_c = e_field[idx];
    let mu_inv = 1.0 / mu[idx];
    let lf = h_loss_factors(sigma_m[idx], mu_inv);
    let hf = lf.x;
    let uf = lf.y;

    var h_out = h_field[idx];

    if (z < grid.nz - 1u && y < grid.ny - 1u) {
        let e_y = e_field[cell_index(x, y + 1u, z)];
        let e_z = e_field[cell_index(x, y, z + 1u)];
        let d_ez_dy = (e_y.z - e_c.z) / grid.dy;
        let d_ey_dz = (e_z.y - e_c.y) / grid.dz;
        h_out.x = hf * h_out.x - uf * (d_ez_dy - d_ey_dz);
    }
    if (z < grid.nz - 1u && x < grid.nx - 1u) {
        let e_x = e_field[cell_index(x + 1u, y, z)];
        let e_z = e_field[cell_index(x, y, z + 1u)];
        let d_ex_dz = (e_z.x - e_c.x) / grid.dz;
        let d_ez_dx = (e_x.z - e_c.z) / grid.dx;
        h_out.y = hf * h_out.y - uf * (d_ex_dz - d_ez_dx);
    }
    if (y < grid.ny - 1u && x < grid.nx - 1u) {
        let e_x = e_field[cell_index(x + 1u, y, z)];
        let e_y = e_field[cell_index(x, y + 1u, z)];
        let d_ey_dx = (e_x.y - e_c.y) / grid.dx;
        let d_ex_dy = (e_y.x - e_c.x) / grid.dy;
        h_out.z = hf * h_out.z - uf * (d_ey_dx - d_ex_dy);
    }

    h_field[idx] = h_out;
}
