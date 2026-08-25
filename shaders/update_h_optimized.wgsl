// update_h.wgsl (v2 - vectores nativos + memoria compartida)
//
// Misma física exacta que la versión validada contra el CPU (ver
// update_h_ref.wgsl para la variante de referencia, más simple, en
// array<f32> plano) -- este archivo es la variante OPTIMIZADA:
//
//  1) "no pierdas el uso de vectores que ya trae Yee": E y H se
//     almacenan como array<vec4<f32>> (xyz=campo, w=0 sin usar), no como
//     array<f32> con stride manual. Motivo doble: (a) es la
//     representación físicamente natural -- E y H SON vectores; (b) en
//     WGSL vec3<f32> en un storage buffer YA se alinea a 16 bytes de
//     todas formas (peculiaridad del lenguaje), así que usar vec4
//     explícito no cuesta memoria extra frente a "ahorrar" con vec3, y
//     sí permite que la GPU cargue/guarde el vector completo en una
//     sola transacción de 128 bits alineada, en vez de 3 cargas
//     escalares con stride no potencia de 2.
//
//  2) Memoria compartida por workgroup (tiling): cada celda necesita
//     leer campos de celdas vecinas -- sin memoria compartida, cada
//     vecino se relee desde memoria global una vez por cada hilo que lo
//     necesita. Este shader carga el tile del workgroup (+ halo de 1
//     celda) a `var<workgroup>` UNA vez, sincroniza con
//     workgroupBarrier(), y de ahí en adelante todos los accesos a
//     vecinos usan memoria compartida (mucho más rápida que memoria
//     global en casi todas las GPUs).
//
// ADVERTENCIA HONESTA: no hay GPU disponible en el entorno donde se
// escribió esto, así que este shader NO se compiló ni ejecutó de
// verdad -- se revisó a mano con mucho cuidado, pero la variante con
// memoria compartida tiene más superficie para un error de indexado
// que no puedo descartar sin probarlo. Por eso también existe
// update_h_ref.wgsl (memoria global simple, cambio mínimo respecto a
// la versión ya validada): validar esta versión CONTRA esa en hardware
// real antes de confiar en ella en producción (ver H3.3 del plan de
// arquitectura: comparar resultado CPU vs GPU sobre la misma condición
// inicial -- aplica aquí también, GPU-simple vs GPU-optimizado).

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
// Tile con halo de 1 celda en cada lado: (TX+2)*(TY+2)*(TZ+2)
const SX: u32 = TX + 2u;
const SY: u32 = TY + 2u;
const SZ: u32 = TZ + 2u;

@group(0) @binding(0) var<uniform> grid: GridParams;
@group(0) @binding(1) var<storage, read>       e_field: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> h_field: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read>       mu: array<f32>;
@group(0) @binding(4) var<storage, read>       sigma_m: array<f32>;

// Tile compartido de E (con halo) -- lo único que hace falta cachear:
// H solo se lee/escribe en la celda propia de cada hilo, nunca la de un
// vecino, así que no necesita tile compartido.
var<workgroup> tile_e: array<vec4<f32>, 600>; // SX*SY*SZ = 10*10*6 = 600, exacto

fn cell_index(x: u32, y: u32, z: u32) -> u32 {
    return z * grid.nx * grid.ny + y * grid.nx + x;
}

fn tile_index(lx: u32, ly: u32, lz: u32) -> u32 {
    return lz * SX * SY + ly * SX + lx;
}

fn h_loss_factors(sigma_m_val: f32, mu_inv: f32) -> vec2<f32> {
    let loss = sigma_m_val * mu_inv * grid.dt * 0.5;
    let hf = (1.0 - loss) / (1.0 + loss);
    let uf = grid.dt * mu_inv / (1.0 + loss);
    return vec2<f32>(hf, uf);
}

@compute @workgroup_size(8, 8, 4)
fn update_h(
    @builtin(global_invocation_id) gid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wgid: vec3<u32>,
) {
    // Origen global del tile (esquina -halo del workgroup actual).
    let origin = vec3<i32>(
        i32(wgid.x * TX) - 1,
        i32(wgid.y * TY) - 1,
        i32(wgid.z * TZ) - 1,
    );

    // Carga cooperativa del tile con halo: cada hilo carga 1..N celdas
    // (varios hilos cargan más de una celda del tile porque el tile,
    // 10x10x6=600, es más grande que el workgroup, 8x8x4=256).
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
            value = e_field[cell_index(u32(gx), u32(gy), u32(gz))];
        }
        tile_e[tile_index(lx, ly, lz)] = value;
        i += thread_count;
    }
    workgroupBarrier();

    let x = gid.x;
    let y = gid.y;
    let z = gid.z;
    if (x >= grid.nx || y >= grid.ny || z >= grid.nz) {
        return;
    }

    // Coordenadas locales dentro del tile (+1 por el halo).
    let lx = lid.x + 1u;
    let ly = lid.y + 1u;
    let lz = lid.z + 1u;

    let e_c = tile_e[tile_index(lx, ly, lz)];

    let idx = cell_index(x, y, z);
    let mu_inv = 1.0 / mu[idx];
    let lf = h_loss_factors(sigma_m[idx], mu_inv);
    let hf = lf.x;
    let uf = lf.y;

    var h_out = h_field[idx];

    if (z < grid.nz - 1u && y < grid.ny - 1u) {
        let e_y = tile_e[tile_index(lx, ly + 1u, lz)];
        let e_z = tile_e[tile_index(lx, ly, lz + 1u)];
        let d_ez_dy = (e_y.z - e_c.z) / grid.dy;
        let d_ey_dz = (e_z.y - e_c.y) / grid.dz;
        h_out.x = hf * h_out.x - uf * (d_ez_dy - d_ey_dz);
    }
    if (z < grid.nz - 1u && x < grid.nx - 1u) {
        let e_x = tile_e[tile_index(lx + 1u, ly, lz)];
        let e_z = tile_e[tile_index(lx, ly, lz + 1u)];
        let d_ex_dz = (e_z.x - e_c.x) / grid.dz;
        let d_ez_dx = (e_x.z - e_c.z) / grid.dx;
        h_out.y = hf * h_out.y - uf * (d_ex_dz - d_ez_dx);
    }
    if (y < grid.ny - 1u && x < grid.nx - 1u) {
        let e_x = tile_e[tile_index(lx + 1u, ly, lz)];
        let e_y = tile_e[tile_index(lx, ly + 1u, lz)];
        let d_ey_dx = (e_x.y - e_c.y) / grid.dx;
        let d_ex_dy = (e_y.x - e_c.x) / grid.dy;
        h_out.z = hf * h_out.z - uf * (d_ey_dx - d_ex_dy);
    }

    h_field[idx] = h_out;
}
