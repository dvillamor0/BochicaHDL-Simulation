//! Port definitions for FDTD simulation
//!
//! Ports define where electromagnetic energy enters or exits the simulation domain.

use serde::{Deserialize, Serialize};

/// Port type for excitation or monitoring
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PortType {
    /// Input port (source excitation)
    Input,
    /// Output port (monitoring)
    Output,
    /// Bidirectional port
    Bidirectional,
}

/// Excitation waveform type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ExcitationType {
    /// Gaussian pulse (broadband)
    Gaussian {
        center_frequency: f32, // Hz
        bandwidth: f32,        // Hz
    },
    /// Continuous wave (single frequency)
    ContinuousWave {
        frequency: f32, // Hz
        phase: f32,     // radians
    },
    /// Modulated pulse
    Modulated {
        carrier_frequency: f32,
        modulation_frequency: f32,
    },
}

/// Port definition for FDTD simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Port {
    /// Port identifier
    pub name: String,

    /// Port type (input/output)
    pub port_type: PortType,

    /// Position in grid coordinates (x, y, z)
    pub position: (usize, usize, usize),

    /// Orientation of the port (which face)
    /// 0=X-normal, 1=Y-normal, 2=Z-normal
    pub orientation: u8,

    /// Cross-section size (width, height) in grid cells
    pub cross_section: (usize, usize),

    /// Excitation type (for input ports)
    pub excitation: Option<ExcitationType>,

    /// Reference impedance (Ohms)
    pub impedance: f32,
}

impl Port {
    /// Create a new input port with Gaussian excitation
    pub fn input_gaussian(
        name: &str,
        position: (usize, usize, usize),
        orientation: u8,
        cross_section: (usize, usize),
        center_frequency: f32,
        bandwidth: f32,
    ) -> Self {
        Self {
            name: name.to_string(),
            port_type: PortType::Input,
            position,
            orientation,
            cross_section,
            excitation: Some(ExcitationType::Gaussian {
                center_frequency,
                bandwidth,
            }),
            impedance: 50.0, // Default 50 Ohm
        }
    }

    /// Create a new output monitoring port
    pub fn output(
        name: &str,
        position: (usize, usize, usize),
        orientation: u8,
        cross_section: (usize, usize),
    ) -> Self {
        Self {
            name: name.to_string(),
            port_type: PortType::Output,
            position,
            orientation,
            cross_section,
            excitation: None,
            impedance: 50.0,
        }
    }

    /// Get excitation field amplitude at time t
    pub fn excitation_amplitude(&self, time: f64) -> f32 {
        match &self.excitation {
            Some(ExcitationType::Gaussian {
                center_frequency,
                bandwidth,
            }) => {
                // Gaussian pulse: exp(-((t-t0)/tau)^2) * sin(2*pi*f0*t)
                let f0 = *center_frequency;
                let tau = 1.0 / bandwidth;
                let t0 = 6.0 * tau; // Peak at 6*tau
                let envelope = (-(((time - t0 as f64) / tau as f64).powi(2))).exp() as f32;
                let carrier = (2.0 * std::f64::consts::PI * f0 as f64 * time).sin() as f32;
                envelope * carrier
            }
            Some(ExcitationType::ContinuousWave { frequency, phase }) => {
                (2.0 * std::f64::consts::PI * *frequency as f64 * time + *phase as f64).sin()
                    as f32
            }
            Some(ExcitationType::Modulated {
                carrier_frequency,
                modulation_frequency,
            }) => {
                let carrier =
                    (2.0 * std::f64::consts::PI * *carrier_frequency as f64 * time).sin() as f32;
                let modulation =
                    (2.0 * std::f64::consts::PI * *modulation_frequency as f64 * time).sin()
                        as f32
                        * 0.5
                        + 0.5;
                carrier * modulation
            }
            None => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gaussian_excitation() {
        let port = Port::input_gaussian(
            "port1",
            (0, 0, 0),
            0,
            (10, 10),
            193.0e12, // 1550nm
            10.0e12,
        );

        // At t=0, should be near zero
        let amp_0 = port.excitation_amplitude(0.0);
        // At peak time, should be non-zero
        let amp_peak = port.excitation_amplitude(6.0 / 10.0e12);

        assert!(amp_peak.abs() > amp_0.abs());
    }
}
