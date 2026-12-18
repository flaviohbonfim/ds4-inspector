use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::models::StickState;

/// Computes smoothed packet rate in Hz over a rolling 1-second window.
pub struct RateMeter {
    samples: VecDeque<Instant>,
    window: Duration,
}

impl Default for RateMeter {
    fn default() -> Self {
        Self::new(Duration::from_secs(1))
    }
}

impl RateMeter {
    pub fn new(window: Duration) -> Self {
        Self {
            samples: VecDeque::with_capacity(300),
            window,
        }
    }

    pub fn record(&mut self, now: Instant) -> f32 {
        self.samples.push_back(now);
        while let Some(&front) = self.samples.front() {
            if now.duration_since(front) > self.window {
                self.samples.pop_front();
            } else {
                break;
            }
        }
        if self.samples.len() < 2 {
            return 0.0;
        }
        let span = now
            .duration_since(*self.samples.front().unwrap())
            .as_secs_f32();
        if span <= f32::EPSILON {
            0.0
        } else {
            (self.samples.len() - 1) as f32 / span
        }
    }

    pub fn reset(&mut self) {
        self.samples.clear();
    }
}

/// Simple analog stick drift classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftStatus {
    Ok,
    Noticeable,
    High,
}

impl DriftStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Noticeable => "Leve desvio",
            Self::High => "Possível drift",
        }
    }
}

/// Evaluates deviation from ideal center `(127.5, 127.5)` as a percentage.
pub fn stick_deviation_pct(stick: StickState) -> f32 {
    (stick.magnitude() * 100.0).min(100.0)
}

pub fn classify_drift(stick: StickState) -> DriftStatus {
    let pct = stick_deviation_pct(stick);
    if pct < 5.0 {
        DriftStatus::Ok
    } else if pct < 12.0 {
        DriftStatus::Noticeable
    } else {
        DriftStatus::High
    }
}

/// Human-readable battery guidance note explaining raw DS4 levels (`hid-playstation.c`).
pub fn battery_scale_note(level: u8, cable_connected: bool) -> String {
    match (cable_connected, level) {
        (true, 0..=9) => format!("Nível bruto {level}/10 (faixa {}–{}%, carregando)", level * 10, level * 10 + 9),
        (true, 10) => "Nível bruto 10 (100%, finalizando carga)".to_string(),
        (true, 11) => "Nível bruto 11 (carga completa)".to_string(),
        (true, 14 | 15) => format!("Nível bruto {level} (erro de tensão/temperatura)"),
        (true, _) => format!("Nível bruto {level} (estado desconhecido)"),
        (false, 0..=9) => format!("Nível bruto {level}/10 (faixa {}–{}%)", level * 10, level * 10 + 9),
        (false, _) => format!("Nível bruto {level}/10 (100%)"),
    }
}

/// Source used to compute the charging ETA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtaSource {
    Baseline,
    Measured,
}

/// Charging time-remaining estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeEta {
    Remaining { secs: u64, source: EtaSource },
    Full,
}

impl ChargeEta {
    pub fn label(self) -> String {
        match self {
            Self::Full => "Carga completa".to_string(),
            Self::Remaining { secs, source } => {
                let dur = format_eta_duration(secs);
                let src = match source {
                    EtaSource::Baseline => "base típica",
                    EtaSource::Measured => "taxa medida",
                };
                format!("Previsão: {dur} restantes ({src})")
            }
        }
    }
}

pub fn format_eta_duration(secs: u64) -> String {
    if secs < 60 {
        return "< 1 min".to_string();
    }
    let total_mins = (secs + 30) / 60;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    if hours == 0 {
        format!("~{mins} min")
    } else if mins == 0 {
        format!("~{hours}h")
    } else {
        format!("~{hours}h {mins:02}min")
    }
}

/// Tracks DS4 charging transitions to refine ETA over the baseline (~12 min per 10% step).
pub struct ChargeEtaEstimator {
    /// Typical seconds per 10% step for a 1000 mAh DS4 battery over standard 500 mA USB.
    baseline_step_secs: f32,
    charging: bool,
    last_level: Option<u8>,
    level_started_at: Option<Instant>,
    measured_step_secs: VecDeque<f32>,
}

impl Default for ChargeEtaEstimator {
    fn default() -> Self {
        Self {
            baseline_step_secs: 12.0 * 60.0,
            charging: false,
            last_level: None,
            level_started_at: None,
            measured_step_secs: VecDeque::with_capacity(4),
        }
    }
}

impl ChargeEtaEstimator {
    pub fn reset(&mut self) {
        self.charging = false;
        self.last_level = None;
        self.level_started_at = None;
        self.measured_step_secs.clear();
    }

    pub fn update(&mut self, level: u8, cable_connected: bool, now: Instant) -> Option<ChargeEta> {
        if !cable_connected {
            if self.charging {
                self.reset();
            }
            return None;
        }

        // Ignore DS4 charging error states (14/15).
        if matches!(level, 14 | 15) {
            return None;
        }

        if level == 11 {
            self.charging = true;
            self.last_level = Some(11);
            return Some(ChargeEta::Full);
        }

        if !self.charging {
            self.charging = true;
            self.last_level = Some(level);
            self.level_started_at = Some(now);
        } else if let Some(prev) = self.last_level {
            if level > prev {
                if let Some(started) = self.level_started_at
                    && prev < 10
                {
                    let delta_steps = (level.min(10) - prev) as f32;
                    let elapsed = now.duration_since(started).as_secs_f32();
                    let per_step = elapsed / delta_steps;
                    // Filter out spurious bounces (<30s) or stale pauses (>60min).
                    if (30.0..=3600.0).contains(&per_step) {
                        if self.measured_step_secs.len() >= 4 {
                            self.measured_step_secs.pop_front();
                        }
                        self.measured_step_secs.push_back(per_step);
                    }
                }
                self.last_level = Some(level);
                self.level_started_at = Some(now);
            } else if level < prev {
                self.last_level = Some(level);
                self.level_started_at = Some(now);
            }
        }

        let (step_secs, source) = if !self.measured_step_secs.is_empty() {
            let avg = self.measured_step_secs.iter().sum::<f32>()
                / self.measured_step_secs.len() as f32;
            (avg, EtaSource::Measured)
        } else {
            (self.baseline_step_secs, EtaSource::Baseline)
        };

        // Remaining steps up to full (level 11): main steps 0..=10 plus shorter CV top-off (10→11).
        let remaining_steps = if level <= 9 {
            // Current bucket is midpoint (~0.5 step left in current bucket? Wait: we subtract elapsed below),
            // so count full steps from `level` to `10` plus 0.6 for final CV taper to 11.
            (10 - level) as f32 + 0.6
        } else {
            0.6
        };

        let elapsed_in_step = self
            .level_started_at
            .map(|s| now.duration_since(s).as_secs_f32())
            .unwrap_or(0.0)
            .min(step_secs * 0.9);

        let remaining_secs = (remaining_steps * step_secs - elapsed_in_step).max(60.0) as u64;
        Some(ChargeEta::Remaining {
            secs: remaining_secs,
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_classification_thresholds() {
        assert_eq!(classify_drift(StickState { x: 128, y: 128 }), DriftStatus::Ok);
        assert_eq!(classify_drift(StickState { x: 125, y: 126 }), DriftStatus::Ok);
        assert_eq!(
            classify_drift(StickState { x: 138, y: 128 }),
            DriftStatus::Noticeable
        );
        assert_eq!(
            classify_drift(StickState { x: 160, y: 128 }),
            DriftStatus::High
        );
    }

    #[test]
    fn rate_meter_estimates_hz() {
        let mut meter = RateMeter::new(Duration::from_secs(1));
        let start = Instant::now();
        let mut last = 0.0;
        for i in 0..=10 {
            last = meter.record(start + Duration::from_millis(i * 100));
        }
        assert!((last - 10.0).abs() < 0.2, "got {last}");
    }

    #[test]
    fn charge_eta_uses_baseline_then_measured_rate() {
        let mut est = ChargeEtaEstimator::default();
        let t0 = Instant::now();

        assert_eq!(est.update(7, false, t0), None);

        // Baseline at level 8 -> 2.6 * 12min = 31.2min
        match est.update(8, true, t0) {
            Some(ChargeEta::Remaining { secs, source }) => {
                assert_eq!(source, EtaSource::Baseline);
                assert!((secs as i64 - 1872).abs() <= 5, "got {secs}");
            }
            other => panic!("unexpected {other:?}"),
        }

        // After 10 min it steps 8 -> 9: measured rate = 600s/step, remaining = 1.6 * 600 = 960s.
        match est.update(9, true, t0 + Duration::from_secs(600)) {
            Some(ChargeEta::Remaining { secs, source }) => {
                assert_eq!(source, EtaSource::Measured);
                assert!((secs as i64 - 960).abs() <= 5, "got {secs}");
            }
            other => panic!("unexpected {other:?}"),
        }

        assert_eq!(est.update(11, true, t0 + Duration::from_secs(1500)), Some(ChargeEta::Full));
        assert_eq!(est.update(14, true, t0 + Duration::from_secs(1600)), None);
        assert_eq!(est.update(8, false, t0 + Duration::from_secs(1700)), None);
    }

    #[test]
    fn formats_eta_duration_in_portuguese() {
        assert_eq!(format_eta_duration(30), "< 1 min");
        assert_eq!(format_eta_duration(1200), "~20 min");
        assert_eq!(format_eta_duration(3600), "~1h");
        assert_eq!(format_eta_duration(4500), "~1h 15min");
    }
}
