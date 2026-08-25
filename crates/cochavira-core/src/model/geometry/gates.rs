//! Biblioteca de compuertas: la mitad "de salida" de la generación de
//! geometría por reglas -- toma la compuerta detectada (`logic_pattern.rs`)
//! y produce la geometría MZI concreta.
//!
//! Diseño de la compuerta AND/NOT como interruptor óptico de un MZI (no
//! como interferencia directa a&b): un MZI de 2 brazos, con un control
//! que fija el sesgo de fase de un brazo en 0 (estado "bar", transmite)
//! o en π (estado "cross"/bloqueo, interferencia destructiva).
//!
//! LIMITACIÓN REAL Y HONESTA (encontrada en la ronda de la prueba de
//! aceptación, no oculta): `control_is_one` aquí se trata como un
//! parámetro FIJO de la geometría generada -- es decir, esta función
//! genera "el dispositivo ya fabricado con ese sesgo", no un
//! dispositivo que cambie de estado en tiempo real según una señal
//! óptica de control. Un interruptor dinámico de verdad necesitaría que
//! el brazo de control fuera un segmento de material Kerr (ver
//! `model::physics::kerr`, validado como mecanismo pero NUNCA conectado
//! a esta geometría) modulado por la potencia óptica real inyectada en
//! cada paso de tiempo -- eso es trabajo pendiente, documentado en
//! docs/PATCH_NOTES, no resuelto en este parche. Lo que SÍ se valida
//! aquí es "cuasi-estático": para cada combinación de entrada lógica,
//! se genera y simula el dispositivo YA SESGADO para esa combinación, y
//! se comprueba que el sesgo correcto da la física correcta -- una
//! validación real de la física de cada estado, no todavía de la
//! conmutación dinámica entre estados.
//!
//! BUG REAL ENCONTRADO Y CORREGIDO (misma ronda): NOT usaba la MISMA
//! fórmula de ΔL que AND (`control_is_one -> ΔL=0`), lo que en realidad
//! implementa un BUFFER (salida=entrada), no una negación -- lo dice
//! mal hasta el comentario anterior de este archivo ("control=1
//! bloquea"), pero el código hacía lo contrario. Corregido: NOT invierte
//! el mapeo (control_is_one -> estado de bloqueo).

use crate::hdl::lower::logic_pattern::LogicOp;
use super::stl::Triangle;
use super::generators::mzi_splitter_arms_mesh;

#[derive(Debug, Clone, Copy)]
pub struct GateGeometryParams {
    pub l_in: f32,
    pub l_arm: f32,
    pub gap: f32,
    pub width: f32,
    pub height: f32,
    /// Índice efectivo medido de la sección transversal de guía usada
    /// (ver mzi_physics.rs). No es una constante de manual.
    pub n_eff: f32,
    pub wavelength: f32,
}

impl Default for GateGeometryParams {
    fn default() -> Self {
        // Valores consistentes con las guías Si/SiO2 usadas en el resto
        // del proyecto (ver waveguide_defects.rs, mzi_physics.rs).
        Self {
            l_in: 2e-6, l_arm: 4e-6, gap: 0.8e-6,
            width: 0.5e-6, height: 0.22e-6,
            n_eff: 2.8, // orden de magnitud del n_eff medido en mzi_physics.rs; sustituir por el valor real medido para la sección exacta en uso
            wavelength: 1550e-9,
        }
    }
}

/// ΔL que produce Δφ=π (bloqueo) para el n_eff/λ de diseño dados.
fn pi_phase_delta_l(params: &GateGeometryParams) -> f32 {
    params.wavelength / (2.0 * params.n_eff)
}

/// Genera la geometría de un interruptor MZI YA SESGADO para una
/// combinación de entrada concreta (ver limitación cuasi-estática en la
/// cabecera del módulo). `control_is_one` es el valor de la entrada de
/// control (`a` en AND, el único operando en NOT) para el que se
/// fabrica/genera este dispositivo.
pub fn logic_gate_mesh(op: LogicOp, control_is_one: bool, params: &GateGeometryParams) -> Vec<Triangle> {
    let delta_l = match op {
        // AND: control=1 -> bar (ΔL=0, pasa el dato) -> salida=dato;
        // control=0 -> cross (bloqueo) -> salida=0. salida=control&dato.
        LogicOp::And => if control_is_one { 0.0 } else { pi_phase_delta_l(params) },
        // NOT: el "dato" es una referencia siempre-1. Para que
        // salida=¬entrada, el mapeo debe ser el INVERSO de AND:
        // entrada=1 -> cross (bloquea la referencia) -> salida=0;
        // entrada=0 -> bar (pasa la referencia) -> salida=1.
        LogicOp::Not => if control_is_one { pi_phase_delta_l(params) } else { 0.0 },
        LogicOp::Or | LogicOp::Xor => {
            // OR y XOR no se generan como un único MZI aquí -- se
            // construyen como circuitos de varias compuertas AND/NOT
            // (ver model::circuit) vía las identidades de De Morgan /
            // la fórmula estándar de XOR, reutilizando estas mismas
            // primitivas ya validadas en vez de inventar una topología
            // óptica nueva sin probar.
            if control_is_one { 0.0 } else { pi_phase_delta_l(params) }
        }
    };
    mzi_splitter_arms_mesh(params.l_in, params.l_arm, params.gap, delta_l, params.width, params.height)
}
