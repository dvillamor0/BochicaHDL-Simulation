// update_e.wgsl (v2 - vectores nativos + memoria compartida)
// Ver la cabecera extensa de update_h_optimized.wgsl -- misma
// justificación de diseño (vec4 nativo, tiling de memoria compartida,
// misma advertencia honesta de no poder compilar/ejecutar esto sin GPU
// en el entorno donde se escribió). Diferencias hacia ATRÁS de H (no
// hacia adelante, ver la nota del bug de escalonamiento de Yee en
// fdtd_cpu.rs) -- el tile de H aquí necesita halo hacia "atrás"
// (índices x-1,y-1,z-1), no hacia adelante como el tile de E en
// update_h_optimized.wgsl.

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

const TX: u32 = 8u;
const TY: u32 = 8u;
const TZ: u32 = 4u;
const SX: u32 = TX + 2u;
const SY: u32 = TY + 2u;
const SZ: u32 = TZ + 2u;

@group(0) @binding(0) var<uniform> grid: GridParams;
@group(0) @binding(1) var<storage, read_write> e_field: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read>       h_field: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read>       epsilon: array<f32>;
@group(0) @binding(4) var<storage, read>       sigma: array<f32>;

var<workgroup> tile_h: array<vec4<f32>, 600>;

fn cell_index(x: u32, y: u32, z: u32) -> u32 {
    return z * grid.nx * grid.ny + y * grid.nx + x;
}
fn tile_index(lx: u32, ly: u32, lz: u32) -> u32 {
    return lz * SX * SY + ly * SX + lx;
}
fn e_loss_factors(sigma_val: f32, eps_inv: f32) -> vec2<f32> {
    let loss = sigma_val * eps_inv * grid.dt * 0.5;
    let ef = (1.0 - loss) / (1.0 + loss);
    let hf = grid.dt * eps_inv / (1.0 + loss);
    return vec2<f32>(ef, hf);
}

@compute @workgroup_size(8, 8, 4)
fn update_e(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wgid: vec3<u32>,
) {
    // Origen del tile SIN offset -halo (a diferencia de update_h: aquí
    // el halo se necesita hacia ATRÁS, así que el tile cubre
    // [origin, origin+SX) con origin = wgid*T (no wgid*T - 1) y el
    // hilo local accede a su propia celda en índice local+1, dejando
    // el índice 0 del tile para el vecino "de atrás" (x-1,y-1,z-1) y
    // los índices hasta SX-1 disponibles para cubrir el borde +halo
    // superior también, por si algún hilo del borde necesita ambos
    // lados en una revision futura -- con el esquema actual (solo
    // backward diffs) solo se usa el lado bajo, pero se deja el tile
    // simétrico por claridad y para no tener dos layouts de tile
    // distintos entre los dos shaders.
    let origin = vec3<i32>(
        i32(wgid.x * TX) - 1,
        i32(wgid.y * TY) - 1,
        i32(wgid.z * TZ) - 1,
    );

    let local_count = SX * SY * SZ;
    let thread_count = TX * TY * TZ;
    var i = lid.z * TX * TY + lid.y * TX + lid.x;
    loop {
        if (i >= local_count) { break; }
        let lz = i / (SX * SY);
        let rem = i % (SX * SY);
        let ly = rem / SX;
        let lx = rem % SX;

        let gx = origin.x + i32(lx);
        let gy = origin.y + i32(ly);
        let gz = origin.z + i32(lz);

        var value = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        if (gx >= 0 && gy >= 0 && gz >= 0 &&
            u32(gx) < grid.nx && u32(gy) < grid.ny && u32(gz) < grid.nz) {
            value = h_field[cell_index(u32(gx), u32(gy), u32(gz))];
        }
        tile_h[tile_index(lx, ly, lz)] = value;
        i += thread_count;
    }
    workgroupBarrier();

    let x = gid.x;
    let y = gid.y;
    let z = gid.z;
    if (x >= grid.nx || y >= grid.ny || z >= grid.nz) {
        return;
    }

    let lx = lid.x + 1u;
    let ly = lid.y + 1u;
    let lz = lid.z + 1u;

    let h_c = tile_h[tile_index(lx, ly, lz)];

    let idx = cell_index(x, y, z);
    let eps_inv = 1.0 / epsilon[idx];
    let lf = e_loss_factors(sigma[idx], eps_inv);
    let ef = lf.x;
    let hf = lf.y;

    var e_out = e_field[idx];

    // Ex: válida si z>=1, y>=1, 1<=x<=nx-2
    if (z >= 1u && y >= 1u && x >= 1u && x < grid.nx - 1u) {
        let h_ym = tile_h[tile_index(lx, ly - 1u, lz)];
        let h_zm = tile_h[tile_index(lx, ly, lz - 1u)];
        let d_hz_dy = (h_c.z - h_ym.z) / grid.dy;
        let d_hy_dz = (h_c.y - h_zm.y) / grid.dz;
        e_out.x = ef * e_out.x + hf * (d_hz_dy - d_hy_dz);
    }
    // Ey: válida si z>=1, 1<=y<=ny-2, x>=1
    if (z >= 1u && y >= 1u && y < grid.ny - 1u && x >= 1u) {
        let h_xm = tile_h[tile_index(lx - 1u, ly, lz)];
        let h_zm = tile_h[tile_index(lx, ly, lz - 1u)];
        let d_hx_dz = (h_c.x - h_zm.x) / grid.dz;
        let d_hz_dx = (h_c.z - h_xm.z) / grid.dx;
        e_out.y = ef * e_out.y + hf * (d_hx_dz - d_hz_dx);
    }
    // Ez: válida si 1<=z<=nz-2, y>=1, x>=1
    if (z >= 1u && z < grid.nz - 1u && y >= 1u && x >= 1u) {
        let h_xm = tile_h[tile_index(lx - 1u, ly, lz)];
        let h_ym = tile_h[tile_index(lx, ly - 1u, lz)];
        let d_hy_dx = (h_c.y - h_xm.y) / grid.dx;
        let d_hx_dy = (h_c.x - h_ym.x) / grid.dy;
        e_out.z = ef * e_out.z + hf * (d_hy_dx - d_hx_dy);
    }

    e_field[idx] = e_out;
}
