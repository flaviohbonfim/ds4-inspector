use std::collections::HashMap;
use std::sync::OnceLock;

use ds4_core::{BackendKind, BatteryState, ChargeEta, ConnectionType, DPadDirection, DriftStatus, EtaSource};
use serde::{Deserialize, Serialize};

/// Supported UI languages (English is the default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "es")]
    Es,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português (BR)",
            Self::Es => "Español",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
            Self::Es => "es",
        }
    }
}

struct Bundle {
    en: HashMap<String, String>,
    pt_br: HashMap<String, String>,
    es: HashMap<String, String>,
}

fn bundle() -> &'static Bundle {
    static BUNDLE: OnceLock<Bundle> = OnceLock::new();
    BUNDLE.get_or_init(|| Bundle {
        en: serde_json::from_str(include_str!("../locales/en.json")).expect("valid en.json"),
        pt_br: serde_json::from_str(include_str!("../locales/pt-BR.json"))
            .expect("valid pt-BR.json"),
        es: serde_json::from_str(include_str!("../locales/es.json")).expect("valid es.json"),
    })
}

/// Returns a localized string for `key`, falling back to English if missing.
pub fn tr(lang: Language, key: &str) -> &'static str {
    let b = bundle();
    let table = match lang {
        Language::En => &b.en,
        Language::PtBr => &b.pt_br,
        Language::Es => &b.es,
    };
    table
        .get(key)
        .or_else(|| b.en.get(key))
        .map(String::as_str)
        .unwrap_or("?")
}

pub fn tr_fmt(lang: Language, key: &str, vars: &[(&str, String)]) -> String {
    let mut out = tr(lang, key).to_string();
    for (name, val) in vars {
        out = out.replace(&format!("{{{name}}}"), val);
    }
    out
}

pub fn conn_label(lang: Language, conn: ConnectionType) -> &'static str {
    match conn {
        ConnectionType::Usb => tr(lang, "conn_usb"),
        ConnectionType::Bluetooth => tr(lang, "conn_bluetooth"),
        ConnectionType::Unknown => tr(lang, "conn_unknown"),
    }
}

pub fn backend_short_label(lang: Language, backend: BackendKind) -> &'static str {
    match backend {
        BackendKind::NativeHid => tr(lang, "backend_native_short"),
        BackendKind::Ds4Tool => tr(lang, "backend_tool_short"),
    }
}

pub fn backend_long_label(lang: Language, backend: BackendKind) -> &'static str {
    match backend {
        BackendKind::NativeHid => tr(lang, "backend_native_long"),
        BackendKind::Ds4Tool => tr(lang, "backend_tool_long"),
    }
}

pub fn battery_status_label(lang: Language, bat: BatteryState) -> &'static str {
    if bat.is_charge_error() {
        tr(lang, "battery_charge_error")
    } else if bat.cable_connected {
        if bat.is_full() {
            tr(lang, "battery_full")
        } else {
            tr(lang, "battery_charging")
        }
    } else if bat.is_low() {
        tr(lang, "battery_low")
    } else {
        tr(lang, "battery_on_battery")
    }
}

pub fn battery_scale_label(lang: Language, level: u8, cable_connected: bool) -> String {
    match (cable_connected, level) {
        (true, 0..=9) => tr_fmt(
            lang,
            "battery_scale_charging_bucket",
            &[
                ("level", level.to_string()),
                ("lo", (level * 10).to_string()),
                ("hi", (level * 10 + 9).to_string()),
            ],
        ),
        (true, 10) => tr(lang, "battery_scale_charging_10").to_string(),
        (true, 11) => tr(lang, "battery_scale_charging_11").to_string(),
        (true, 14 | 15) => tr_fmt(lang, "battery_scale_error", &[("level", level.to_string())]),
        (true, _) => tr_fmt(
            lang,
            "battery_scale_unknown",
            &[("level", level.to_string())],
        ),
        (false, 0..=9) => tr_fmt(
            lang,
            "battery_scale_battery_bucket",
            &[
                ("level", level.to_string()),
                ("lo", (level * 10).to_string()),
                ("hi", (level * 10 + 9).to_string()),
            ],
        ),
        (false, _) => tr_fmt(
            lang,
            "battery_scale_battery_full",
            &[("level", level.to_string())],
        ),
    }
}

pub fn eta_label(lang: Language, eta: ChargeEta) -> String {
    match eta {
        ChargeEta::Full => tr(lang, "eta_full").to_string(),
        ChargeEta::Remaining { secs, source } => {
            let dur = if secs < 60 {
                tr(lang, "eta_less_than_min").to_string()
            } else {
                let total_mins = (secs + 30) / 60;
                let hours = total_mins / 60;
                let mins = total_mins % 60;
                if hours == 0 {
                    tr_fmt(lang, "eta_min", &[("m", mins.to_string())])
                } else if mins == 0 {
                    tr_fmt(lang, "eta_h", &[("h", hours.to_string())])
                } else {
                    tr_fmt(
                        lang,
                        "eta_hm",
                        &[("h", hours.to_string()), ("m", format!("{mins:02}"))],
                    )
                }
            };
            let src = match source {
                EtaSource::Baseline => tr(lang, "eta_src_baseline"),
                EtaSource::Measured => tr(lang, "eta_src_measured"),
            };
            tr_fmt(
                lang,
                "eta_remaining",
                &[("dur", dur), ("src", src.to_string())],
            )
        }
    }
}

pub fn drift_label(lang: Language, drift: DriftStatus) -> &'static str {
    match drift {
        DriftStatus::Ok => tr(lang, "drift_ok"),
        DriftStatus::Noticeable => tr(lang, "drift_noticeable"),
        DriftStatus::High => tr(lang, "drift_high"),
    }
}

pub fn dpad_label(lang: Language, dir: DPadDirection) -> &'static str {
    match dir {
        DPadDirection::North => tr(lang, "dpad_n"),
        DPadDirection::NorthEast => tr(lang, "dpad_ne"),
        DPadDirection::East => tr(lang, "dpad_e"),
        DPadDirection::SouthEast => tr(lang, "dpad_se"),
        DPadDirection::South => tr(lang, "dpad_s"),
        DPadDirection::SouthWest => tr(lang, "dpad_sw"),
        DPadDirection::West => tr(lang, "dpad_w"),
        DPadDirection::NorthWest => tr(lang, "dpad_nw"),
        DPadDirection::Neutral => tr(lang, "dpad_center"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_locales_parse_and_match_english_keys() {
        let b = bundle();
        assert!(!b.en.is_empty());
        for key in b.en.keys() {
            assert!(b.pt_br.contains_key(key), "missing key in pt-BR.json: {key}");
            assert!(b.es.contains_key(key), "missing key in es.json: {key}");
        }
    }

    #[test]
    fn default_language_is_english() {
        assert_eq!(Language::default(), Language::En);
        assert_eq!(tr(Language::En, "tab_settings"), "Settings");
        assert_eq!(tr(Language::PtBr, "tab_settings"), "Configurações");
        assert_eq!(tr(Language::Es, "tab_settings"), "Ajustes");
    }
}
