//! Probe definitions for field monitoring
//!
//! Probes measure electromagnetic fields at specific points or regions
//! during FDTD simulation.

use serde::{Deserialize, Serialize};

/// Type of field measurement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProbeType {
    /// Electric field (E)
    Electric,
    /// Magnetic field (H)
    Magnetic,
    /// Power flux (Poynting vector)
    Power,
    /// Energy density
    EnergyDensity,
}

/// Probe for monitoring simulation fields
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Probe {
    /// Probe identifier
    pub name: String,

    /// Measurement type
    pub probe_type: ProbeType,

    /// Position in grid coordinates (x, y, z)
    pub position: (usize, usize, usize),

    /// Time series data (populated during simulation)
    #[serde(skip)]
    pub time_series: Vec<f32>,

    /// Maximum record length (to prevent memory overflow)
    pub max_samples: usize,
}

impl Probe {
    /// Create a new electric field probe
    pub fn electric(name: &str, position: (usize, usize, usize)) -> Self {
        Self {
            name: name.to_string(),
            probe_type: ProbeType::Electric,
            position,
            time_series: Vec::new(),
            max_samples: 10000,
        }
    }

    /// Create a new magnetic field probe
    pub fn magnetic(name: &str, position: (usize, usize, usize)) -> Self {
        Self {
            name: name.to_string(),
            probe_type: ProbeType::Magnetic,
            position,
            time_series: Vec::new(),
            max_samples: 10000,
        }
    }

    /// Record a measurement value
    pub fn record(&mut self, value: f32) {
        if self.time_series.len() < self.max_samples {
            self.time_series.push(value);
        }
    }

    /// Get time series data
    pub fn get_data(&self) -> &[f32] {
        &self.time_series
    }

    /// Clear recorded data
    pub fn clear(&mut self) {
        self.time_series.clear();
    }

    /// Get maximum recorded value
    pub fn max_value(&self) -> Option<f32> {
        self.time_series.iter().cloned().fold(None, |max, x| {
            Some(match max {
                None => x,
                Some(m) => m.max(x),
            })
        })
    }

    /// Get RMS value of recorded data
    pub fn rms_value(&self) -> Option<f32> {
        if self.time_series.is_empty() {
            return None;
        }
        let sum_sq: f32 = self.time_series.iter().map(|x| x * x).sum();
        Some((sum_sq / self.time_series.len() as f32).sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_probe_recording() {
        let mut probe = Probe::electric("probe1", (5, 5, 5));
        probe.record(1.0);
        probe.record(2.0);
        probe.record(3.0);

        assert_eq!(probe.get_data().len(), 3);
        assert_eq!(probe.max_value(), Some(3.0));
    }

    #[test]
    fn test_rms_calculation() {
        let mut probe = Probe::electric("probe1", (5, 5, 5));
        probe.record(1.0);
        probe.record(2.0);
        probe.record(3.0);

        let rms = probe.rms_value().unwrap();
        let expected = ((1.0f32.powi(2) + 2.0f32.powi(2) + 3.0f32.powi(2)) / 3.0).sqrt();
        assert!((rms - expected).abs() < 1e-5);
    }

    #[test]
    fn test_max_samples_limit() {
        let mut probe = Probe {
            name: "probe1".to_string(),
            probe_type: ProbeType::Electric,
            position: (0, 0, 0),
            time_series: Vec::new(),
            max_samples: 5,
        };

        for i in 0..10 {
            probe.record(i as f32);
        }

        assert_eq!(probe.get_data().len(), 5);
    }
}
