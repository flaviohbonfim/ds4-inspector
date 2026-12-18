use std::collections::VecDeque;

use ds4_core::{ChargeEta, ChargeEtaEstimator, ConnectionStatus, ControllerState, DeviceInfo, OutputState};

use crate::i18n::Language;
use crate::settings::AppSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTab {
    #[default]
    Overview,
    Sensors,
    Tests,
    Device,
    Settings,
}

pub struct UiState {
    pub settings: AppSettings,
    pub appearance_dirty: bool,
    pub active_tab: ActiveTab,

    pub status: ConnectionStatus,
    pub device_info: Option<DeviceInfo>,
    pub controller: ControllerState,
    pub has_input: bool,

    pub packet_rate_hz: f32,
    pub total_packets: u64,
    pub crc_errors: u64,
    pub charge_eta_estimator: ChargeEtaEstimator,
    pub charge_eta: Option<ChargeEta>,
    /// Tracks whether a 100%-charge notification was already sent in the current charge cycle.
    pub notified_full_charge: bool,
    pub notification_feedback: Option<(bool, String)>,

    // LED & Rumble test controls (f32 for smooth CPUI sliders)
    pub led_r: f32,
    pub led_g: f32,
    pub led_b: f32,
    pub flash_on: f32,
    pub flash_off: f32,
    pub rumble_heavy: f32,
    pub rumble_light: f32,
    pub last_output_feedback: Option<(bool, String)>,

    pub logs: VecDeque<String>,
}

impl Default for UiState {
    fn default() -> Self {
        let def = OutputState::default();
        let settings = AppSettings::load();
        Self {
            settings,
            appearance_dirty: false,
            active_tab: ActiveTab::Overview,
            status: ConnectionStatus::Searching,
            device_info: None,
            controller: ControllerState::default(),
            has_input: false,
            packet_rate_hz: 0.0,
            total_packets: 0,
            crc_errors: 0,
            charge_eta_estimator: ChargeEtaEstimator::default(),
            charge_eta: None,
            notified_full_charge: false,
            notification_feedback: None,
            led_r: f32::from(def.led_red),
            led_g: f32::from(def.led_green),
            led_b: f32::from(def.led_blue),
            flash_on: 0.0,
            flash_off: 0.0,
            rumble_heavy: 0.0,
            rumble_light: 0.0,
            last_output_feedback: None,
            logs: VecDeque::with_capacity(40),
        }
    }
}

impl UiState {
    pub fn lang(&self) -> Language {
        self.settings.language
    }

    pub fn push_log(&mut self, msg: String) {
        if self.logs.len() >= 40 {
            self.logs.pop_front();
        }
        self.logs.push_back(msg);
    }

    pub fn current_output(&self) -> OutputState {
        OutputState {
            rumble_heavy: self.rumble_heavy.round().clamp(0.0, 255.0) as u8,
            rumble_light: self.rumble_light.round().clamp(0.0, 255.0) as u8,
            led_red: self.led_r.round().clamp(0.0, 255.0) as u8,
            led_green: self.led_g.round().clamp(0.0, 255.0) as u8,
            led_blue: self.led_b.round().clamp(0.0, 255.0) as u8,
            flash_on: self.flash_on.round().clamp(0.0, 255.0) as u8,
            flash_off: self.flash_off.round().clamp(0.0, 255.0) as u8,
        }
    }
}
