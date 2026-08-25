//! Generadores procedurales de geometría — la parte de "generarlo con
//! determinadas reglas" que pediste. Cada función produce triángulos
//! reales (`Vec<Triangle>`), no una aproximación de caja: se envuelven en
//! un `STLMesh` con `STLMesh::from_triangles` y de ahí en adelante pasan
//! por el MISMO pipeline de voxelización que un STL importado — el
//! sistema no distingue "vino de archivo" de "se generó con una regla".
//!
//! Ubicación real sugerida: crates/cochavira-core/src/model/geometry/generators.rs

use super::stl::Triangle;

fn tri(v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> Triangle {
    let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
    let e2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];
    let n = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    Triangle { v0, v1, v2, normal: n }
}

/// Caja rectangular centrada en el origen, tamaño `size` en cada eje.
/// Es lo que `GeometrySource::Box` necesita para pasar por el mismo
/// pipeline de mesh que todo lo demás (antes solo existía la variante
/// de datos, sin generador real detrás).
pub fn box_mesh(size: (f32, f32, f32)) -> Vec<Triangle> {
    let (hx, hy, hz) = (size.0 / 2.0, size.1 / 2.0, size.2 / 2.0);
    let p = [
        [-hx, -hy, -hz], [hx, -hy, -hz], [hx, hy, -hz], [-hx, hy, -hz],
        [-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz],
    ];
    let quads: [[usize; 4]; 6] = [
        [0, 1, 2, 3], // -z
        [4, 7, 6, 5], // +z
        [0, 4, 5, 1], // -y
        [1, 5, 6, 2], // +x
        [2, 6, 7, 3], // +y
        [3, 7, 4, 0], // -x
    ];
    let mut out = Vec::with_capacity(12);
    for q in quads {
        out.push(tri(p[q[0]], p[q[1]], p[q[2]]));
        out.push(tri(p[q[0]], p[q[2]], p[q[3]]));
    }
    out
}

/// Cilindro con eje a lo largo de Z, centrado en el origen. Implementa
/// lo que `GeometrySource::Cylinder` ya declaraba en el schema pero no
/// tenía generador real detrás.
pub fn cylinder_mesh(radius: f32, height: f32, segments: usize) -> Vec<Triangle> {
    let segments = segments.max(8);
    let h = height / 2.0;
    let mut out = Vec::with_capacity(segments * 4);
    let ang = |i: usize| (i as f32 / segments as f32) * std::f32::consts::TAU;

    for i in 0..segments {
        let (a0, a1) = (ang(i), ang(i + 1));
        let (x0, y0) = (radius * a0.cos(), radius * a0.sin());
        let (x1, y1) = (radius * a1.cos(), radius * a1.sin());

        // pared lateral
        out.push(tri([x0, y0, -h], [x1, y1, -h], [x1, y1, h]));
        out.push(tri([x0, y0, -h], [x1, y1, h], [x0, y0, h]));
        // tapas
        out.push(tri([0.0, 0.0, -h], [x1, y1, -h], [x0, y0, -h]));
        out.push(tri([0.0, 0.0, h], [x0, y0, h], [x1, y1, h]));
    }
    out
}

/// Resonador de anillo: un toroide de sección rectangular (ancho ×
/// altura) barrida alrededor de un círculo de radio `center_radius`.
/// Esta es la microestructura real que un MZI/resonador necesita — no
/// una caja que aproxima el bounding box del anillo.
pub fn ring_resonator_mesh(
    center_radius: f32,
    cross_section_width: f32,
    cross_section_height: f32,
    segments: usize,
) -> Vec<Triangle> {
    let segments = segments.max(16);
    let hw = cross_section_width / 2.0;
    let hh = cross_section_height / 2.0;
    let ang = |i: usize| (i as f32 / segments as f32) * std::f32::consts::TAU;

    // 4 esquinas de la sección transversal, en el plano radial-z, antes
    // de barrer: (radio_local, z_local) relativas al centro del tubo.
    let corners: [(f32, f32); 4] = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];

    let vertex = |seg_angle: f32, corner: (f32, f32)| -> [f32; 3] {
        let r = center_radius + corner.0;
        [r * seg_angle.cos(), r * seg_angle.sin(), corner.1]
    };

    let mut out = Vec::with_capacity(segments * 8);
    for i in 0..segments {
        let (a0, a1) = (ang(i), ang(i + 1));
        for c in 0..4 {
            let c_next = (c + 1) % 4;
            let v00 = vertex(a0, corners[c]);
            let v01 = vertex(a0, corners[c_next]);
            let v10 = vertex(a1, corners[c]);
            let v11 = vertex(a1, corners[c_next]);
            out.push(tri(v00, v10, v11));
            out.push(tri(v00, v11, v01));
        }
    }
    out
}

/// Guía de onda extruida a lo largo de un camino 2D arbitrario (lista de
/// puntos XY en el plano de la oblea, extruido con `width`×`height`).
/// Esta es la regla general: con esto se puede construir un brazo recto,
/// una curva en S, un brazo de MZI, o el trazado de cualquier guía de
/// onda con geometría arbitraria — no solo las formas con nombre propio.
pub fn waveguide_path_mesh(path: &[(f32, f32)], width: f32, height: f32) -> Vec<Triangle> {
    if path.len() < 2 {
        return Vec::new();
    }
    let hw = width / 2.0;
    let (hz0, hz1) = (0.0, height);

    // Para cada segmento del camino, calcular la normal 2D perpendicular
    // y extruir un prisma rectangular entre los dos puntos, con un
    // "cuadrado" simple en cada unión (suficiente para caminos de
    // ángulos moderados; para curvas suaves, pasar el camino ya
    // teselado con muchos puntos intermedios).
    let mut out = Vec::with_capacity(path.len() * 12);
    for w in path.windows(2) {
        let (p0, p1) = (w[0], w[1]);
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-9 { continue; }
        let (nx, ny) = (-dy / len * hw, dx / len * hw);

        let a = [p0.0 + nx, p0.1 + ny, hz0];
        let b = [p1.0 + nx, p1.1 + ny, hz0];
        let c = [p1.0 - nx, p1.1 - ny, hz0];
        let d = [p0.0 - nx, p0.1 - ny, hz0];
        let a2 = [a[0], a[1], hz1];
        let b2 = [b[0], b[1], hz1];
        let c2 = [c[0], c[1], hz1];
        let d2 = [d[0], d[1], hz1];

        // fondo, tapa, y 4 paredes del prisma del segmento
        out.push(tri(a, b, c)); out.push(tri(a, c, d));
        out.push(tri(a2, c2, b2)); out.push(tri(a2, d2, c2));
        out.push(tri(a, a2, b2)); out.push(tri(a, b2, b));
        out.push(tri(b, b2, c2)); out.push(tri(b, c2, c));
        out.push(tri(c, c2, d2)); out.push(tri(c, d2, d));
        out.push(tri(d, d2, a2)); out.push(tri(d, a2, a));
    }
    out
}

/// Esfera UV — no es una forma fotónica típica, se incluye como
/// benchmark geométrico independiente para validar el voxelizador
/// contra una fórmula analítica de volumen distinta a caja/cilindro.
/// Splitter en Y + dos brazos de un MZI. Reutiliza `waveguide_path_mesh`
/// (ya validado) tres veces -- entrada, brazo 1, brazo 2 -- en vez de
/// escribir matemática de mallas nueva. `arm2_extra_length` es el
/// desvío añadido al brazo 2 para codificar una diferencia de camino
/// ΔL respecto al brazo 1.
///
/// Límite honesto: los dos brazos terminan en posiciones x distintas
/// (no hay combinador físico en Y todavía) -- la recombinación se
/// modela numéricamente sumando las series temporales de cada sonda,
/// igual que se validó en tests de física del MZI. Ver también la nota
/// de `waveguide_path_mesh` (segmentos rectos, sin curvas suaves).
pub fn mzi_splitter_arms_mesh(
    l_in: f32,
    l_arm: f32,
    gap: f32,
    arm2_extra_length: f32,
    width: f32,
    height: f32,
) -> Vec<Triangle> {
    let mut tris = Vec::new();
    tris.extend(waveguide_path_mesh(&[(0.0, 0.0), (l_in, 0.0)], width, height));
    tris.extend(waveguide_path_mesh(
        &[(l_in, 0.0), (l_in + l_arm * 0.3, gap), (l_in + l_arm, gap)],
        width, height,
    ));
    tris.extend(waveguide_path_mesh(
        &[(l_in, 0.0), (l_in + l_arm * 0.3, -gap), (l_in + l_arm + arm2_extra_length, -gap)],
        width, height,
    ));
    tris
}

pub fn sphere_mesh(radius: f32, lat_segments: usize, lon_segments: usize) -> Vec<Triangle> {
    let lat_segments = lat_segments.max(6);
    let lon_segments = lon_segments.max(6);
    let mut pts = vec![vec![[0.0f32; 3]; lon_segments + 1]; lat_segments + 1];
    for i in 0..=lat_segments {
        let theta = std::f32::consts::PI * i as f32 / lat_segments as f32;
        for j in 0..=lon_segments {
            let phi = std::f32::consts::TAU * j as f32 / lon_segments as f32;
            pts[i][j] = [
                radius * theta.sin() * phi.cos(),
                radius * theta.sin() * phi.sin(),
                radius * theta.cos(),
            ];
        }
    }
    let mut out = Vec::new();
    for i in 0..lat_segments {
        for j in 0..lon_segments {
            out.push(tri(pts[i][j], pts[i + 1][j], pts[i + 1][j + 1]));
            out.push(tri(pts[i][j], pts[i + 1][j + 1], pts[i][j + 1]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::stl::{voxelize_mesh, STLMesh};

    fn voxel_volume_um3(mesh: &STLMesh, cell_um: f32) -> f64 {
        let bbox = mesh.bbox();
        let cs = (cell_um, cell_um, cell_um);
        let dims = (
            (((bbox.max[0] - bbox.min[0]) / cell_um).ceil() as usize).max(1),
            (((bbox.max[1] - bbox.min[1]) / cell_um).ceil() as usize).max(1),
            (((bbox.max[2] - bbox.min[2]) / cell_um).ceil() as usize).max(1),
        );
        let grid = voxelize_mesh(mesh, dims, cs, bbox.min);
        let occupied = grid.occupancy.iter().filter(|&&o| o).count();
        occupied as f64 * (cell_um as f64).powi(3)
    }

    #[test]
    fn caja_generada_voxeliza_sin_error_cuando_encaja_en_la_celda() {
        let mesh = STLMesh::from_triangles(box_mesh((10.0, 4.0, 2.0)), "box").unwrap();
        let analytic = 10.0 * 4.0 * 2.0;
        let vol = voxel_volume_um3(&mesh, 1.0);
        assert!(((vol - analytic) / analytic).abs() < 1e-6);
    }

    #[test]
    fn cilindro_generado_converge_al_volumen_analitico() {
        let (radius, height) = (5.0_f32, 8.0_f32);
        let mesh = STLMesh::from_triangles(cylinder_mesh(radius, height, 48), "cyl").unwrap();
        let analytic = std::f64::consts::PI * (radius as f64).powi(2) * height as f64;
        let vol = voxel_volume_um3(&mesh, 0.2);
        assert!(((vol - analytic) / analytic).abs() < 0.05);
    }

    #[test]
    fn esfera_generada_converge_al_volumen_analitico() {
        let radius = 4.0_f32;
        let mesh = STLMesh::from_triangles(sphere_mesh(radius, 24, 24), "sphere").unwrap();
        let analytic = (4.0 / 3.0) * std::f64::consts::PI * (radius as f64).powi(3);
        let vol = voxel_volume_um3(&mesh, 0.25);
        assert!(((vol - analytic) / analytic).abs() < 0.08);
    }

    #[test]
    fn anillo_resonador_tiene_hueco_central_y_material_en_radio_nominal() {
        let mesh = STLMesh::from_triangles(ring_resonator_mesh(10.0, 0.5, 0.22, 64), "ring").unwrap();
        assert!(!mesh.point_inside([0.0, 0.0, 0.0]), "el centro del anillo debe estar vacío");
        assert!(mesh.point_inside([10.0, 0.0, 0.0]), "el radio nominal debe caer dentro del núcleo");
        assert!(!mesh.point_inside([100.0, 100.0, 100.0]), "lejos del anillo debe estar vacío");
    }

    #[test]
    fn guia_en_l_ocupa_ambos_tramos_y_no_el_hueco_de_la_esquina() {
        let path = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0)];
        let mesh = STLMesh::from_triangles(waveguide_path_mesh(&path, 0.5, 0.22), "l_bend").unwrap();
        assert!(mesh.point_inside([10.0, 0.0, 0.1]));
        assert!(mesh.point_inside([20.0, 10.0, 0.1]));
        assert!(!mesh.point_inside([5.0, 15.0, 0.1]), "el hueco interior de la L no debe tener material");
    }
}
