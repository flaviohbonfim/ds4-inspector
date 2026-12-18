use thiserror::Error;

use crate::models::{
    BatteryState, ButtonsState, ControllerState, DPadDirection, ImuState, OutputState, StickState,
    TouchFinger, TouchpadState,
};

pub const SONY_VENDOR_ID: u16 = 0x054C;
pub const DS4_V1_PRODUCT_ID: u16 = 0x05C4;
pub const DS4_V2_PRODUCT_ID: u16 = 0x09CC;
pub const DS4_DONGLE_PRODUCT_ID: u16 = 0x0BA0;

pub const REPORT_ID_USB_INPUT: u8 = 0x01;
pub const REPORT_ID_BT_INPUT: u8 = 0x11;
pub const REPORT_ID_BT_INPUT_REDUCED: u8 = 0x01;
pub const REPORT_ID_USB_OUTPUT: u8 = 0x05;
pub const REPORT_ID_BT_OUTPUT: u8 = 0x11;
pub const REPORT_ID_CALIBRATION_USB: u8 = 0x02;

pub const SIZE_USB_INPUT: usize = 64;
pub const SIZE_BT_INPUT: usize = 78;
pub const SIZE_USB_OUTPUT: usize = 32;
pub const SIZE_BT_OUTPUT: usize = 78;
pub const SIZE_CALIBRATION: usize = 37;

pub const TOUCHPAD_WIDTH: f32 = 1920.0;
pub const TOUCHPAD_HEIGHT: f32 = 942.0;

const FEATURE_STANDARD: u8 = 0x07;
const CRC_PREFIX_INPUT: u8 = 0xA1;
const CRC_PREFIX_OUTPUT: u8 = 0xA2;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ParseError {
    #[error("Tamanho de report inválido: esperado {expected}, recebido {got}")]
    InvalidLength { expected: usize, got: usize },
    #[error("Report ID inesperado: esperado 0x{expected:02X}, recebido 0x{got:02X}")]
    InvalidReportId { expected: u8, got: u8 },
    #[error("CRC-32 inválido no pacote Bluetooth")]
    CrcMismatch,
    #[error("Report Bluetooth reduzido (10 bytes)")]
    ReducedBluetoothReport,
}

pub fn is_supported_ds4_pid(product_id: u16) -> bool {
    matches!(
        product_id,
        DS4_V1_PRODUCT_ID | DS4_V2_PRODUCT_ID | DS4_DONGLE_PRODUCT_ID
    )
}

pub fn model_name_for_pid(product_id: u16) -> &'static str {
    match product_id {
        DS4_V1_PRODUCT_ID => "DualShock 4 V1",
        DS4_V2_PRODUCT_ID => "DualShock 4 V2",
        DS4_DONGLE_PRODUCT_ID => "DualShock 4 (Adaptador Wireless)",
        _ => "DualShock 4",
    }
}

/// Computes standard reflected CRC-32 (polynomial `0xEDB88320`) over `prefix` + `data`.
pub fn crc32_with_prefix(prefix: u8, data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in std::iter::once(&prefix).chain(data.iter()) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

pub fn validate_bt_input_crc(report: &[u8]) -> bool {
    if report.len() < SIZE_BT_INPUT {
        return false;
    }
    let computed = crc32_with_prefix(CRC_PREFIX_INPUT, &report[..74]);
    let stored = u32::from_le_bytes([report[74], report[75], report[76], report[77]]);
    computed == stored
}

pub fn parse_report(data: &[u8]) -> Result<ControllerState, ParseError> {
    let Some(&report_id) = data.first() else {
        return Err(ParseError::InvalidLength {
            expected: SIZE_USB_INPUT,
            got: 0,
        });
    };

    if report_id == REPORT_ID_BT_INPUT {
        return parse_bluetooth(data, true);
    }

    if report_id == REPORT_ID_USB_INPUT {
        if data.len() < SIZE_USB_INPUT {
            return Err(ParseError::ReducedBluetoothReport);
        }
        return parse_usb(data);
    }

    Err(ParseError::InvalidReportId {
        expected: REPORT_ID_USB_INPUT,
        got: report_id,
    })
}

pub fn parse_usb(data: &[u8]) -> Result<ControllerState, ParseError> {
    if data.len() < SIZE_USB_INPUT {
        return Err(ParseError::InvalidLength {
            expected: SIZE_USB_INPUT,
            got: data.len(),
        });
    }
    if data[0] != REPORT_ID_USB_INPUT {
        return Err(ParseError::InvalidReportId {
            expected: REPORT_ID_USB_INPUT,
            got: data[0],
        });
    }
    Ok(parse_controller_state(data, 1))
}

pub fn parse_bluetooth(data: &[u8], validate_crc: bool) -> Result<ControllerState, ParseError> {
    if data.len() < SIZE_BT_INPUT {
        return Err(ParseError::InvalidLength {
            expected: SIZE_BT_INPUT,
            got: data.len(),
        });
    }
    if data[0] != REPORT_ID_BT_INPUT {
        return Err(ParseError::InvalidReportId {
            expected: REPORT_ID_BT_INPUT,
            got: data[0],
        });
    }
    if validate_crc && !validate_bt_input_crc(data) {
        return Err(ParseError::CrcMismatch);
    }
    Ok(parse_controller_state(data, 3))
}

fn parse_controller_state(buf: &[u8], o: usize) -> ControllerState {
    let left_stick = StickState {
        x: buf[o],
        y: buf[o + 1],
    };
    let right_stick = StickState {
        x: buf[o + 2],
        y: buf[o + 3],
    };

    let b0 = buf[o + 4];
    let dpad = DPadDirection::from_raw(b0 & 0x0F);
    let square = (b0 & 0x10) != 0;
    let cross = (b0 & 0x20) != 0;
    let circle = (b0 & 0x40) != 0;
    let triangle = (b0 & 0x80) != 0;

    let b1 = buf[o + 5];
    let l1 = (b1 & 0x01) != 0;
    let r1 = (b1 & 0x02) != 0;
    let l2 = (b1 & 0x04) != 0;
    let r2 = (b1 & 0x08) != 0;
    let share = (b1 & 0x10) != 0;
    let options = (b1 & 0x20) != 0;
    let l3 = (b1 & 0x40) != 0;
    let r3 = (b1 & 0x80) != 0;

    let b2 = buf[o + 6];
    let ps = (b2 & 0x01) != 0;
    let touchpad_click = (b2 & 0x02) != 0;
    let frame_counter = (b2 & 0xFC) >> 2;

    let l2_trigger = buf[o + 7];
    let r2_trigger = buf[o + 8];
    let timestamp = u16::from_le_bytes([buf[o + 9], buf[o + 10]]);

    let gyro_pitch = i16::from_le_bytes([buf[o + 12], buf[o + 13]]);
    let gyro_yaw = i16::from_le_bytes([buf[o + 14], buf[o + 15]]);
    let gyro_roll = i16::from_le_bytes([buf[o + 16], buf[o + 17]]);

    let accel_x = i16::from_le_bytes([buf[o + 18], buf[o + 19]]);
    let accel_y = i16::from_le_bytes([buf[o + 20], buf[o + 21]]);
    let accel_z = i16::from_le_bytes([buf[o + 22], buf[o + 23]]);

    let battery_byte = buf[o + 29];
    let battery = BatteryState {
        level: battery_byte & 0x0F,
        cable_connected: (battery_byte & 0x10) != 0,
        headphones: (battery_byte & 0x20) != 0,
        microphone: (battery_byte & 0x40) != 0,
    };

    let packet_count = buf[o + 32];
    let packet_counter = buf[o + 33];
    let touch0 = parse_touch_finger(buf, o + 34);
    let touch1 = parse_touch_finger(buf, o + 38);

    ControllerState {
        left_stick,
        right_stick,
        dpad,
        buttons: ButtonsState {
            square,
            cross,
            circle,
            triangle,
            l1,
            r1,
            l2,
            r2,
            share,
            options,
            l3,
            r3,
            ps,
            touchpad_click,
        },
        l2_trigger,
        r2_trigger,
        touchpad: TouchpadState {
            touch0,
            touch1,
            packet_count,
            packet_counter,
        },
        imu: ImuState {
            gyro_pitch,
            gyro_yaw,
            gyro_roll,
            accel_x,
            accel_y,
            accel_z,
        },
        battery,
        timestamp,
        frame_counter,
    }
}

fn parse_touch_finger(buf: &[u8], o: usize) -> TouchFinger {
    let active = (buf[o] & 0x80) == 0;
    let tracking_id = buf[o] & 0x7F;
    let x = u16::from(buf[o + 1]) | (u16::from(buf[o + 2] & 0x0F) << 8);
    let y = u16::from(buf[o + 2] >> 4) | (u16::from(buf[o + 3]) << 4);
    TouchFinger {
        active,
        tracking_id,
        x,
        y,
    }
}

pub fn build_usb_output(state: OutputState) -> [u8; SIZE_USB_OUTPUT] {
    let mut report = [0u8; SIZE_USB_OUTPUT];
    report[0] = REPORT_ID_USB_OUTPUT;
    report[1] = FEATURE_STANDARD;
    report[2] = 0x04;
    report[4] = state.rumble_light;
    report[5] = state.rumble_heavy;
    report[6] = state.led_red;
    report[7] = state.led_green;
    report[8] = state.led_blue;
    report[9] = state.flash_on;
    report[10] = state.flash_off;
    report
}

pub fn build_bluetooth_output(state: OutputState) -> [u8; SIZE_BT_OUTPUT] {
    let mut report = [0u8; SIZE_BT_OUTPUT];
    report[0] = REPORT_ID_BT_OUTPUT;
    report[1] = 0xC0; // EnableHID + EnableCRC
    report[2] = 0x00;
    report[3] = FEATURE_STANDARD;
    report[4] = 0x04;
    report[6] = state.rumble_light;
    report[7] = state.rumble_heavy;
    report[8] = state.led_red;
    report[9] = state.led_green;
    report[10] = state.led_blue;
    report[11] = state.flash_on;
    report[12] = state.flash_off;
    let crc = crc32_with_prefix(CRC_PREFIX_OUTPUT, &report[..74]);
    report[74..78].copy_from_slice(&crc.to_le_bytes());
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usb_report_fields() {
        let mut buf = [0u8; SIZE_USB_INPUT];
        buf[0] = REPORT_ID_USB_INPUT;
        buf[1] = 125; // LX
        buf[2] = 126; // LY
        buf[3] = 130; // RX
        buf[4] = 129; // RY
        buf[5] = 0x20 | 0x02; // Cross + East
        buf[6] = 0x01 | 0x20; // L1 + Options
        buf[7] = (47 << 2) | 0x01; // PS + frame 47
        buf[8] = 200; // L2
        buf[9] = 42; // R2
        buf[10..12].copy_from_slice(&61029u16.to_le_bytes());
        buf[13..15].copy_from_slice(&(-16i16).to_le_bytes());
        buf[15..17].copy_from_slice(&13i16.to_le_bytes());
        buf[17..19].copy_from_slice(&0i16.to_le_bytes());
        buf[19..21].copy_from_slice(&(-47i16).to_le_bytes());
        buf[21..23].copy_from_slice(&7959i16.to_le_bytes());
        buf[23..25].copy_from_slice(&1723i16.to_le_bytes());
        buf[30] = 0x17; // level 7 + cable connected
        // Touch 0 active, tracking 10, x=1676 (0x68C), y=505 (0x1F9)
        buf[35] = 10;
        buf[36] = 0x8C;
        buf[37] = 0x06 | (0x09 << 4);
        buf[38] = 0x1F;
        // Touch 1 inactive
        buf[39] = 0x80;

        let state = parse_report(&buf).expect("valid usb report");
        assert_eq!(state.left_stick, StickState { x: 125, y: 126 });
        assert_eq!(state.right_stick, StickState { x: 130, y: 129 });
        assert_eq!(state.dpad, DPadDirection::East);
        assert!(state.buttons.cross);
        assert!(state.buttons.l1);
        assert!(state.buttons.options);
        assert!(state.buttons.ps);
        assert!(!state.buttons.square);
        assert_eq!(state.frame_counter, 47);
        assert_eq!(state.l2_trigger, 200);
        assert_eq!(state.r2_trigger, 42);
        assert_eq!(state.timestamp, 61029);
        assert_eq!(state.imu.gyro_pitch, -16);
        assert_eq!(state.imu.gyro_yaw, 13);
        assert_eq!(state.imu.accel_y, 7959);
        assert_eq!(state.battery.level, 7);
        assert!(state.battery.cable_connected);
        assert_eq!(state.battery.percentage(), 75);
        assert!(state.touchpad.touch0.active);
        assert_eq!(state.touchpad.touch0.tracking_id, 10);
        assert_eq!(state.touchpad.touch0.x, 1676);
        assert_eq!(state.touchpad.touch0.y, 505);
        assert!(!state.touchpad.touch1.active);
    }

    #[test]
    fn parses_bluetooth_report_and_validates_crc() {
        let mut buf = [0u8; SIZE_BT_INPUT];
        buf[0] = REPORT_ID_BT_INPUT;
        buf[3] = 128;
        buf[4] = 128;
        buf[5] = 128;
        buf[6] = 128;
        buf[7] = 0x08; // D-pad neutral
        buf[32] = 0x07; // level 7, on battery
        let crc = crc32_with_prefix(CRC_PREFIX_INPUT, &buf[..74]);
        buf[74..78].copy_from_slice(&crc.to_le_bytes());

        let state = parse_report(&buf).expect("valid bt report");
        assert_eq!(state.battery.level, 7);
        assert!(!state.battery.cable_connected);
        assert_eq!(state.battery.percentage(), 75);

        buf[7] ^= 0xFF;
        assert_eq!(parse_report(&buf), Err(ParseError::CrcMismatch));
    }

    #[test]
    fn detects_reduced_bluetooth_report() {
        let reduced = [REPORT_ID_BT_INPUT_REDUCED; 10];
        assert_eq!(parse_report(&reduced), Err(ParseError::ReducedBluetoothReport));
    }

    #[test]
    fn maps_battery_levels_like_hid_playstation() {
        assert_eq!(
            BatteryState { level: 0, cable_connected: false, headphones: false, microphone: false }.percentage(),
            5
        );
        assert_eq!(
            BatteryState { level: 7, cable_connected: false, headphones: false, microphone: false }.percentage(),
            75
        );
        assert_eq!(
            BatteryState { level: 8, cable_connected: true, headphones: false, microphone: false }.percentage(),
            85
        );
        assert_eq!(
            BatteryState { level: 10, cable_connected: false, headphones: false, microphone: false }.percentage(),
            100
        );
        assert_eq!(
            BatteryState { level: 11, cable_connected: true, headphones: false, microphone: false }.status_label(),
            "Carga completa"
        );
        assert_eq!(
            BatteryState { level: 14, cable_connected: true, headphones: false, microphone: false }.status_label(),
            "Erro de carga"
        );
    }

    #[test]
    fn builds_valid_bt_output_report_crc() {
        let out = build_bluetooth_output(OutputState {
            rumble_heavy: 180,
            rumble_light: 90,
            led_red: 10,
            led_green: 120,
            led_blue: 255,
            flash_on: 5,
            flash_off: 10,
        });
        assert_eq!(out[0], REPORT_ID_BT_OUTPUT);
        assert_eq!(out[1], 0xC0);
        assert_eq!(out[6], 90);
        assert_eq!(out[7], 180);
        assert_eq!(&out[8..11], &[10, 120, 255]);
        let computed = crc32_with_prefix(CRC_PREFIX_OUTPUT, &out[..74]);
        let stored = u32::from_le_bytes([out[74], out[75], out[76], out[77]]);
        assert_eq!(computed, stored);
    }
}
