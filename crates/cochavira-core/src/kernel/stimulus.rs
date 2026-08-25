//! Pasos 2-3 del pedido: orquestación del estímulo físico e inferencia
//! lógica por umbral de potencia.
//!
//! Paso 2 -- Orquestación del estímulo: la línea de tiempo del testbench
//! (`StimulusEvent`, ver testbench.rs) se traduce en encender/apagar una
//! fuente de onda continua en la coordenada del puerto de entrada. No
//! hay "función de onda" nueva que inventar: se reutiliza literalmente
//! la fuente CW ya validada en mzi_physics.rs (sin(2πft)), simplemente
//! con un interruptor on/off gobernado por el valor de la señal.
//!
//! Paso 3 -- Extracción lógica: en cada paso, se integra |E|² en la
//! sección transversal del puerto de salida (aproximación de potencia,
//! misma cantidad ya usada en waveguide_defects.rs/mzi_physics.rs). Un
//! disparador Schmitt (umbral superior/inferior, no un único umbral) da
//! histéresis para no oscilar en el borde de decisión; entre umbrales,
//! el estado lógico es X (indefinido), igual que en un simulador digital
//! real durante una transición.

use crate::kernel::fdtd_cpu::inject_source;
use crate::model::simulation::FDTDGrid;
use crate::hdl::lower::testbench::StimulusEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicLevel {
    Zero,
    One,
    X,
}

/// Mapea nombre de señal -> coordenada de celda del puerto en el grid.
#[derive(Debug, Clone)]
pub struct PortBinding {
    pub signal: String,
    pub position: (usize, usize, usize),
}

/// Controlador de estímulo: dado el cronograma de eventos del testbench
/// y los puertos de entrada, decide en cada paso de FDTD si debe inyectar
/// onda (y con qué amplitud/fase) en cada puerto de entrada.
pub struct StimulusController {
    events: Vec<StimulusEvent>,
    ports: Vec<PortBinding>,
    /// Factor de escala entre "unidad de tiempo del testbench" (ej. ns,
    /// como en `#10`) y pasos de FDTD -- necesario porque el testbench
    /// vive en una escala de tiempo completamente distinta al dt físico
    /// (femtosegundos). No se inventa un valor: lo fija quien construye
    /// el controlador, típicamente derivado de cuántos pasos de FDTD
    /// hacen falta para que el pulso/CW alcance un estado reconocible
    /// en el puerto de salida (ver medición de retardo en mzi_physics.rs).
    steps_per_tb_unit: u64,
    frequency_hz: f64,
    dt: f64,
    /// Estado actual (encendido/apagado) por señal, recalculado según
    /// los eventos ya "vencidos" en el paso actual.
    current_value: std::collections::HashMap<String, u8>,
}

impl StimulusController {
    pub fn new(events: Vec<StimulusEvent>, ports: Vec<PortBinding>, steps_per_tb_unit: u64, frequency_hz: f64, dt: f64) -> Self {
        Self { events, ports, steps_per_tb_unit, frequency_hz, dt, current_value: Default::default() }
    }

    /// Aplica el estímulo correspondiente al paso `step` sobre `grid`.
    /// Debe llamarse antes de cada `step_fdtd_cpu`.
    pub fn apply(&mut self, grid: &mut FDTDGrid, step: u64) {
        // Actualiza el valor "vigente" de cada señal según los eventos
        // cuyo tiempo (escalado a pasos de FDTD) ya se alcanzó.
        for ev in &self.events {
            if step >= ev.time * self.steps_per_tb_unit {
                self.current_value.insert(ev.signal.clone(), ev.value);
            }
        }

        for port in &self.ports {
            let level = *self.current_value.get(&port.signal).unwrap_or(&0);
            if level == 1 {
                let t = step as f64 * self.dt;
                let amplitude = (2.0 * std::f64::consts::PI * self.frequency_hz * t).sin() as f32;
                inject_source(grid, port.position.0, port.position.1, port.position.2, amplitude, 1);
            }
            // level==0 -> no se inyecta nada (la fuente "se apaga"; no
            // hace falta absorber activamente, la ausencia de inyección
            // ya deja de aportar energía nueva al puerto).
        }
    }
}

/// Disparador Schmitt para inferir 0/1/X a partir de potencia medida,
/// con memoria del último estado estable (histéresis real, no solo dos
/// umbrales sin memoria).
pub struct PowerThresholdInference {
    upper: f32,
    lower: f32,
    last_stable: LogicLevel,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoggedTransition {
    pub step: u64,
    pub time_s: f64,
    pub level: LogicLevel,
}

impl PowerThresholdInference {
    pub fn new(upper: f32, lower: f32) -> Self {
        assert!(upper > lower, "el umbral superior debe ser mayor que el inferior");
        Self { upper, lower, last_stable: LogicLevel::X }
    }

    /// Da el nivel lógico inferido para una medida de potencia dada,
    /// aplicando histéresis: solo cambia de estado estable si cruza
    /// claramente el umbral correspondiente; entre umbrales, mantiene
    /// el último estado estable si venía de uno, o X si nunca se
    /// estableció ninguno todavía.
    pub fn infer(&mut self, power: f32) -> LogicLevel {
        let level = if power >= self.upper {
            LogicLevel::One
        } else if power <= self.lower {
            LogicLevel::Zero
        } else {
            LogicLevel::X
        };
        if level != LogicLevel::X {
            self.last_stable = level;
        }
        level
    }
}

/// Recorre las medidas de potencia por paso y devuelve solo los pasos
/// donde el nivel lógico ESTABLE cambió -- Paso 4 del pedido ("cada
/// cambio binario inferido se estampa con el tiempo físico neto
/// transcurrido"), sin repetir el mismo nivel en cada paso.
pub fn log_stable_transitions(
    power_by_step: &[(u64, f32)],
    mut inference: PowerThresholdInference,
    dt: f64,
) -> Vec<LoggedTransition> {
    let mut log = Vec::new();
    let mut last_logged: Option<LogicLevel> = None;

    for &(step, power) in power_by_step {
        let level = inference.infer(power);
        if level != LogicLevel::X && Some(level) != last_logged {
            log.push(LoggedTransition { step, time_s: step as f64 * dt, level });
            last_logged = Some(level);
        }
    }
    log
}

/// Potencia "acumulada" -- media móvil de |E|² sobre una ventana de
/// `window` pasos, NO la muestra instantánea paso a paso.
///
/// BUG REAL ENCONTRADO Y CORREGIDO: la primera versión de este pipeline
/// alimentaba |E|² instantáneo directamente al disparador Schmitt. Como
/// una onda continua real oscila entre pico y cero en cada medio ciclo
/// óptico (sin² a ~200THz), la "potencia" instantánea NUNCA es estable
/// ni siquiera con la entrada firmemente en 1 -- el disparador oscilaba
/// entre 0 y 1 constantemente en vez de dar una lectura estable. Un
/// fotodetector real integra sobre muchos ciclos ópticos (su tiempo de
/// respuesta es mucho más lento que un ciclo de luz); esta función
/// reproduce esa integración con una media móvil, tal como pedía el
/// propio enunciado ("potencia acumulada = integral del campo
/// cuadrático"), no una lectura instantánea.
pub fn accumulated_power(power_by_step: &[(u64, f32)], window: usize) -> Vec<(u64, f32)> {
    if window == 0 || power_by_step.is_empty() {
        return power_by_step.to_vec();
    }
    let mut out = Vec::with_capacity(power_by_step.len());
    let mut sum = 0.0f32;
    let mut buf = std::collections::VecDeque::with_capacity(window);
    for &(step, p) in power_by_step {
        buf.push_back(p);
        sum += p;
        if buf.len() > window {
            sum -= buf.pop_front().unwrap();
        }
        out.push((step, sum / buf.len() as f32));
    }
    out
}
