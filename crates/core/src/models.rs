use serde::{Deserialize, Serialize};

/// Connection transport reported for a DualShock 4 controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    Usb,
    Bluetooth,
    #[default]
    Unknown,
}

impl ConnectionType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Usb => "USB",
            Self::Bluetooth => "Bluetooth",
            Self::Unknown => "Desconhecido",
        }
    }
}

/// Active backend driving communication with the controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    NativeHid,
    Ds4Tool,
}

impl BackendKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::NativeHid => "HID nativo (Rust / IOKit)",
            Self::Ds4Tool => "DS4Tool (fallback)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::NativeHid => "HID Nativo",
            Self::Ds4Tool => "DS4Tool",
        }
    }
}

/// Static metadata for the connected DualShock 4 device.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeviceInfo {
    pub model_name: String,
    pub product: String,
    pub manufacturer: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version_number: u16,
    pub serial: String,
    pub connection_type: ConnectionType,
    pub transport: String,
    pub backend: Option<BackendKind>,
}

/// 8-bit unsigned analog stick coordinates (center ~128).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StickState {
    pub x: u8,
    pub y: u8,
}

impl Default for StickState {
    fn default() -> Self {
        Self { x: 128, y: 128 }
    }
}

impl StickState {
    /// Normalized X coordinate in `[-1.0, 1.0]`.
    pub fn norm_x(self) -> f32 {
        (f32::from(self.x) - 127.5) / 127.5
    }

    /// Normalized Y coordinate in `[-1.0, 1.0]`.
    pub fn norm_y(self) -> f32 {
        (f32::from(self.y) - 127.5) / 127.5
    }

    /// Radial distance from center `[0.0, ~1.41]`.
    pub fn magnitude(self) -> f32 {
        let x = self.norm_x();
        let y = self.norm_y();
        (x * x + y * y).sqrt()
    }
}

/// D-pad direction decoded from the low nibble of buttons byte 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DPadDirection {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
    #[default]
    Neutral,
}

impl DPadDirection {
    pub fn from_raw(raw: u8) -> Self {
        match raw & 0x0F {
            0 => Self::North,
            1 => Self::NorthEast,
            2 => Self::East,
            3 => Self::SouthEast,
            4 => Self::South,
            5 => Self::SouthWest,
            6 => Self::West,
            7 => Self::NorthWest,
            _ => Self::Neutral,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::North => "↑ Cima",
            Self::NorthEast => "↗ Cima-Dir",
            Self::East => "→ Direita",
            Self::SouthEast => "↘ Baixo-Dir",
            Self::South => "↓ Baixo",
            Self::SouthWest => "↙ Baixo-Esq",
            Self::West => "← Esquerda",
            Self::NorthWest => "↖ Cima-Esq",
            Self::Neutral => "Centro",
        }
    }

    pub fn up(self) -> bool {
        matches!(self, Self::North | Self::NorthEast | Self::NorthWest)
    }

    pub fn down(self) -> bool {
        matches!(self, Self::South | Self::SouthEast | Self::SouthWest)
    }

    pub fn left(self) -> bool {
        matches!(self, Self::West | Self::NorthWest | Self::SouthWest)
    }

    pub fn right(self) -> bool {
        matches!(self, Self::East | Self::NorthEast | Self::SouthEast)
    }
}

/// All 14 digital buttons on the DualShock 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ButtonsState {
    pub square: bool,
    pub cross: bool,
    pub circle: bool,
    pub triangle: bool,
    pub l1: bool,
    pub r1: bool,
    pub l2: bool,
    pub r2: bool,
    pub share: bool,
    pub options: bool,
    pub l3: bool,
    pub r3: bool,
    pub ps: bool,
    pub touchpad_click: bool,
}

impl ButtonsState {
    pub fn pressed_names(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.cross {
            out.push("Cross (×)");
        }
        if self.circle {
            out.push("Circle (○)");
        }
        if self.square {
            out.push("Square (□)");
        }
        if self.triangle {
            out.push("Triangle (△)");
        }
        if self.l1 {
            out.push("L1");
        }
        if self.r1 {
            out.push("R1");
        }
        if self.l2 {
            out.push("L2");
        }
        if self.r2 {
            out.push("R2");
        }
        if self.share {
            out.push("Share");
        }
        if self.options {
            out.push("Options");
        }
        if self.l3 {
            out.push("L3");
        }
        if self.r3 {
            out.push("R3");
        }
        if self.ps {
            out.push("PS");
        }
        if self.touchpad_click {
            out.push("Touchpad");
        }
        out
    }
}

/// Single capacitive touch point on the 1920×942 DualShock 4 touchpad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchFinger {
    pub active: bool,
    #[serde(rename = "trackingID")]
    pub tracking_id: u8,
    pub x: u16,
    pub y: u16,
}

/// Two-finger touchpad snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchpadState {
    pub touch0: TouchFinger,
    pub touch1: TouchFinger,
    pub packet_count: u8,
    pub packet_counter: u8,
}

/// Raw 6-axis IMU readings (gyroscope + accelerometer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImuState {
    pub gyro_pitch: i16,
    pub gyro_yaw: i16,
    pub gyro_roll: i16,
    pub accel_x: i16,
    pub accel_y: i16,
    pub accel_z: i16,
}

/// Battery and peripheral jack status reported by the DualShock 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryState {
    /// Raw battery level nibble (`0..=11` when cable connected, `0..=8/10` on battery).
    pub level: u8,
    pub cable_connected: bool,
    pub headphones: bool,
    pub microphone: bool,
}

impl BatteryState {
    /// Estimated battery percentage matching the Linux kernel `hid-playstation.c` driver.
    ///
    /// Raw values `0..=9` map to the midpoint of each 10% bucket (`level * 10 + 5`).
    /// Value `10` (`0x0A`) maps to 100%, `11` (`0x0B`) indicates full charge on cable,
    /// and `14`/`15` indicate charging error states when the cable is connected.
    pub fn percentage(self) -> u8 {
        if self.cable_connected {
            match self.level {
                0..=9 => self.level * 10 + 5,
                10 | 11 => 100,
                _ => 0,
            }
        } else {
            match self.level {
                0..=9 => self.level * 10 + 5,
                _ => 100,
            }
        }
    }

    pub fn is_full(self) -> bool {
        if self.cable_connected {
            self.level == 11
        } else {
            self.level >= 10
        }
    }

    pub fn is_charge_error(self) -> bool {
        self.cable_connected && matches!(self.level, 14 | 15)
    }

    pub fn is_low(self) -> bool {
        !self.cable_connected && self.percentage() <= 25
    }

    pub fn status_label(self) -> &'static str {
        if self.is_charge_error() {
            "Erro de carga"
        } else if self.cable_connected {
            if self.is_full() {
                "Carga completa"
            } else {
                "Carregando"
            }
        } else if self.is_low() {
            "Bateria baixa"
        } else {
            "Na bateria"
        }
    }
}

/// Complete parsed input snapshot from one DualShock 4 HID report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControllerState {
    pub left_stick: StickState,
    pub right_stick: StickState,
    pub dpad: DPadDirection,
    pub buttons: ButtonsState,
    pub l2_trigger: u8,
    pub r2_trigger: u8,
    pub touchpad: TouchpadState,
    pub imu: ImuState,
    pub battery: BatteryState,
    pub timestamp: u16,
    pub frame_counter: u8,
}

/// Desired lightbar, flash timing, and rumble motor output state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputState {
    pub rumble_heavy: u8,
    pub rumble_light: u8,
    pub led_red: u8,
    pub led_green: u8,
    pub led_blue: u8,
    pub flash_on: u8,
    pub flash_off: u8,
}

impl Default for OutputState {
    fn default() -> Self {
        Self {
            rumble_heavy: 0,
            rumble_light: 0,
            led_red: 0,
            led_green: 112,
            led_blue: 255,
            flash_on: 0,
            flash_off: 0,
        }
    }
}

/// Live connection status published to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Searching,
    Connected,
    Disconnected { reason: String },
    Error { message: String },
}

/// Commands sent from the UI to the background controller worker.
#[derive(Debug, Clone)]
pub enum WorkerCommand {
    Reconnect,
    SetOutput(OutputState),
    PulseRumble {
        heavy: u8,
        light: u8,
        duration_ms: u64,
    },
    Shutdown,
}

/// Events sent from the background worker to the UI.
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    StatusChanged(ConnectionStatus),
    DeviceConnected(DeviceInfo),
    InputUpdated {
        state: ControllerState,
        packet_rate_hz: f32,
        total_packets: u64,
        crc_errors: u64,
    },
    OutputResult {
        ok: bool,
        message: String,
    },
    Log(String),
}
