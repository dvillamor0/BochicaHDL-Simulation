//! Material Kerr no lineal para la región activa: D = ε0[εr + χ⁽³⁾|E|²]E,
//! equivalente a n = n0 + n2·I con pérdidas/absorción.
//!
//! Decisión de implementación (documentada, no oculta): el update de E
//! se hace directamente en la forma εr(E) = n0² + χ⁽³⁾E² (con el CAMPO
//! INSTANTÁNEO real, no una envolvente compleja ni una intensidad
//! promediada en ciclo) -- es la forma más directa de modificar el
//! esquema FDTD ya validado sin introducir una ambigüedad de convención
//! extra. `n2` (el parámetro que pediste como primario, barrible) se
//! ofrece como la API de cara al usuario y se convierte interna y
//! explícitamente a χ⁽³⁾ mediante:
//!
//!   Δn = n2·I,  con I = intensidad promediada en ciclo = ½n0ε0c·E0²
//!   Δn = χ⁽³⁾E²/(2n0),  evaluado en el pico E0 (misma Δn física)
//!   => χ⁽³⁾ = n2 · n0² · ε0 · c
//!
//! Con esta conversión, un CW estable produce -- promediado en muchos
//! ciclos ópticos -- exactamente el corrimiento de índice n0+n2·I_prom
//! esperado de la literatura; instante a instante, el índice oscila
//! alrededor de ese promedio seg n E(t)² (respuesta electrónica Kerr,
//! con tiempo de respuesta femtosegundo, más rápida que un ciclo
//! óptico -- consistente con la física real, no una aproximación
//! adicional).
//!
//! Esquema numérico: explícito/"lagged" -- εr y sigma se recalculan en
//! cada celda Kerr-activa a partir del campo E del paso ANTERIOR, antes
//! de aplicar el mismo update lineal ya validado. Es el esquema estándar
//! más simple para Kerr-FDTD (usado en la mayoría de implementaciones
//! introductorias); tiene limitaciones conocidas de estabilidad/precisión
//! para no linealidad muy fuerte o rejillas muy gruesas -- documentado,
//! no oculto.

use crate::model::simulation::FDTDGrid;
use crate::kernel::fdtd_cpu;

#[derive(Debug, Clone, Copy)]
pub struct KerrParams {
    /// Índice de refracción lineal de fondo de la región activa.
    pub n0: f32,
    /// Coeficiente Kerr (m²/W). Puede ser negativo (self-defocusing,
    /// como en el PbS citado) o positivo (self-focusing).
    pub n2: f32,
    /// Coeficiente de extinción lineal (parte imaginaria de n) -- da
    /// absorción lineal vía la conductividad ya existente en el motor.
    pub k: f32,
    /// Coeficiente de absorción de dos fotones (m/W). Da una pérdida
    /// ADICIONAL, dependiente de la intensidad (no lineal).
    pub beta_tpa: f32,
    /// Longitud de onda de diseño (m) -- para convertir k a sigma.
    pub wavelength: f32,
}

pub const C: f32 = 299_792_458.0;
pub const EPS0: f32 = 8.854_187_817e-12;

impl KerrParams {
    /// Parámetros reales citados: PbS en guía Si3N4 a 1550nm, n2 medido
    /// para producir Δφ=π en un MZI (Zvyagin et al., ver
    /// docs/PATCH_NOTES para la referencia completa). k y beta_tpa son
    /// valores representativos del orden de magnitud típico de PbS en
    /// película (no medidos en esa misma referencia exacta) -- marcados
    /// explícitamente como tal, no presentados con la misma certeza que n2.
    pub fn pbs_cqd_1550nm() -> Self {
        Self {
            n0: 2.0,             // representativo, película de PbS-CQD (rango típico 1.8-2.5)
            n2: -3.5e-15,        // CITADO: Zvyagin et al., PbS/Si3N4 MZI, 1550nm
            k: 1e-4,             // representativo (ventana de baja pérdida fuera del pico excitónico)
            beta_tpa: 2.9e-9,    // orden de magnitud de PbS-CQD medido por Z-scan (otra longitud de onda, ver nota)
            wavelength: 1550e-9,
        }
    }

    /// χ⁽³⁾ equivalente a este n2, según la conversión documentada arriba.
    pub fn chi3(&self) -> f32 {
        self.n2 * self.n0 * self.n0 * EPS0 * C
    }

    /// Conductividad eléctrica lineal equivalente a k, a la frecuencia
    /// de diseño -- reutiliza el mecanismo de pérdida YA VALIDADO
    /// (sigma) del motor, no uno nuevo.
    pub fn sigma_linear(&self) -> f32 {
        let omega = 2.0 * std::f32::consts::PI * C / self.wavelength;
        2.0 * EPS0 * omega * self.n0 * self.k
    }
}

/// Región del grid donde el material Kerr está activo.
pub struct KerrRegion {
    pub mask: Vec<bool>, // mismo largo que epsilon/sigma del FDTDGrid
    pub params: KerrParams,
}

/// Intensidad instantánea local en una celda, según la convención
/// documentada arriba (I = n0·ε0·c·E²).
#[inline]
pub fn instantaneous_intensity(e: [f32; 3], n0: f32) -> f32 {
    let e2 = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
    n0 * EPS0 * C * e2
}

/// Recalcula epsilon/sigma en las celdas Kerr-activas a partir del campo
/// E del paso anterior (esquema explícito/lagged, ver nota del módulo).
/// Debe llamarse ANTES de `update_e_fields` en cada paso.
pub fn apply_kerr_region(grid: &mut FDTDGrid, region: &KerrRegion) {
    let chi3 = region.params.chi3();
    let sigma_lin = region.params.sigma_linear();
    let n0 = region.params.n0;

    for (idx, &active) in region.mask.iter().enumerate() {
        if !active {
            continue;
        }
        let e = grid.e[idx];
        let e2 = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];

        let eps_r = n0 * n0 + chi3 * e2; // εr(E) = n0² + χ⁽³⁾E² -- directo, sin dividir por EPS0 otra vez (χ⁽³⁾ ya tiene unidades m²/V², ver derivación en el docstring del módulo)
        grid.epsilon[idx] = (eps_r.max(0.1)) * EPS0; // piso >0 por robustez numerica ante no linealidad fuerte

        let intensity = instantaneous_intensity(e, n0);
        let sigma_tpa = region.params.beta_tpa * intensity / n0.max(1e-6);
        grid.sigma[idx] = sigma_lin + sigma_tpa;
    }
}

/// Transmisión de un MZI de referencia lineal + brazo Kerr, en función
/// del desfase acumulado: T(Δφ) = cos²(Δφ/2). Fórmula estándar de
/// interferometría de dos haces coherentes de igual amplitud.
pub fn transmission(delta_phi: f32) -> f32 {
    (delta_phi / 2.0).cos().powi(2)
}

/// Desfase no lineal analítico (SPM) para un brazo de longitud `length_m`
/// con material Kerr uniforme: Δφ = (2π/λ)·n2·I·L. Fórmula estándar de
/// óptica no lineal (Boyd, "Nonlinear Optics"), NO una aproximación
/// nueva -- se usa aquí para la búsqueda barrida (rápida, sin FDTD) y
/// se validó (con las limitaciones documentadas) contra una corrida
/// FDTD real en kerr_fdtd_validation.rs.
pub fn analytic_nonlinear_phase(n2: f32, intensity: f32, length_m: f32, wavelength_m: f32) -> f32 {
    2.0 * std::f32::consts::PI * n2 * intensity * length_m / wavelength_m
}

/// T(I) y Δφ(I) analíticos para un barrido de intensidades -- la curva
/// que pediste, calculada con la misma fórmula ya validada
/// (`analytic_nonlinear_phase`), no una nueva.
pub fn sweep_transmission_vs_intensity(
    n2: f32,
    length_m: f32,
    wavelength_m: f32,
    intensities: &[f32],
) -> Vec<(f32, f32, f32)> {
    intensities.iter().map(|&i| {
        let phi = analytic_nonlinear_phase(n2, i, length_m, wavelength_m);
        (i, phi, transmission(phi))
    }).collect()
}

/// Sensibilidad de Δφ y T a variaciones de fabricación en la longitud
/// del brazo (dL) y en n2 (variación de lote de material, dn2) --
/// derivadas analíticas directas de Δφ=(2π/λ)n2·I·L:
///   ∂Δφ/∂L = (2π/λ)n2·I         ∂Δφ/∂n2 = (2π/λ)I·L
pub struct FabricationSensitivity {
    pub dphi_dl: f32,   // rad/m
    pub dphi_dn2: f32,  // rad/(m²/W)
}

pub fn fabrication_sensitivity(n2: f32, intensity: f32, length_m: f32, wavelength_m: f32) -> FabricationSensitivity {
    let k = 2.0 * std::f32::consts::PI / wavelength_m;
    FabricationSensitivity {
        dphi_dl: k * n2 * intensity,
        dphi_dn2: k * intensity * length_m,
    }
}

/// Combinación de dos haces coherentes de la MISMA frecuencia,
/// co-propagando en el MISMO brazo no lineal (superposición lineal de
/// campos -- física real, no una regla lógica artificial): I_total ∝
/// (E_a+E_b)². Con a=b=amplitud unitaria "en fase", esto da 4x la
/// intensidad de un solo haz -- el factor de realce por interferencia
/// constructiva que hace que "ambos presentes" sea cualitativamente
/// distinto de "uno solo", sin codificar ninguna regla booleana a mano.
pub fn combined_intensity_two_beams(e_a: f32, e_b: f32, n0: f32) -> f32 {
    let e_total = e_a + e_b;
    n0 * EPS0 * C * e_total * e_total
}

/// Intensidad necesaria para producir Δφ objetivo (por defecto, π) dado
/// n2, longitud de brazo y longitud de onda -- resuelve la fórmula de
/// arriba para I. Puede dar negativo si n2 y el signo de Δφ objetivo no
/// coinciden (self-defocusing vs self-focusing); se deja tal cual, el
/// signo importa físicamente y no se oculta con un valor absoluto.
pub fn intensity_for_target_phase(n2: f32, target_phase: f32, length_m: f32, wavelength_m: f32) -> f32 {
    target_phase * wavelength_m / (2.0 * std::f32::consts::PI * n2 * length_m)
}

/// Paso de FDTD con material Kerr: igual que `step_fdtd_cpu`, pero
/// recalculando epsilon/sigma en la región no lineal (con el campo del
/// paso anterior, esquema explícito) antes del update de E. Deja
/// `step_fdtd_cpu` sin tocar -- este es un paso adicional, no un
/// reemplazo, para no afectar ningún test/uso lineal ya validado.
pub fn step_fdtd_cpu_with_kerr(grid: &mut FDTDGrid, region: &KerrRegion) {
    let dt = grid.dt;
    fdtd_cpu::update_h_fields(grid, dt);
    apply_kerr_region(grid, region);
    fdtd_cpu::update_e_fields(grid, dt);
}
