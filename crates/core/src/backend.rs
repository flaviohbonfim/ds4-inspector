use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use hidapi::{BusType, HidApi, HidDevice};
use serde::Deserialize;
use thiserror::Error;

use crate::models::{
    BackendKind, BatteryState, ButtonsState, ConnectionType, ControllerState, DPadDirection,
    DeviceInfo, ImuState, OutputState, StickState, TouchpadState,
};
use crate::protocol::{
    ParseError, REPORT_ID_CALIBRATION_USB, SIZE_CALIBRATION, SONY_VENDOR_ID,
    build_bluetooth_output, build_usb_output, is_supported_ds4_pid, model_name_for_pid,
    parse_report,
};

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("Nenhum DualShock 4 encontrado")]
    NotFound,
    #[error("Falha ao abrir dispositivo HID: {0}")]
    Hid(String),
    #[error("DS4Tool não encontrado")]
    ToolMissing,
    #[error("Dispositivo desconectado: {0}")]
    Disconnected(String),
    #[error("Erro de saída: {0}")]
    Output(String),
}

pub enum ReadOutcome {
    State(ControllerState),
    Timeout,
    CrcError,
}

/// Abstract DualShock 4 transport backend so UI/worker stay decoupled from IOKit or subprocesses.
pub trait ControllerBackend: Send {
    fn info(&self) -> &DeviceInfo;
    fn read_next(&mut self, timeout_ms: i32) -> Result<ReadOutcome, BackendError>;
    fn set_output(&mut self, state: OutputState) -> Result<(), BackendError>;
}

/// Opens a DualShock 4 using native Rust `hidapi` first, falling back to `DS4Tool` if needed.
pub fn open_best_backend() -> Result<(Box<dyn ControllerBackend>, Vec<String>), BackendError> {
    let mut logs = Vec::new();
    match HidBackend::open() {
        Ok(backend) => {
            logs.push(format!(
                "Conectado via HID nativo: {} ({})",
                backend.info.model_name,
                backend.info.connection_type.label()
            ));
            Ok((Box::new(backend), logs))
        }
        Err(err) => {
            logs.push(format!("HID nativo indisponível ({err}); tentando DS4Tool..."));
            match Ds4ToolBackend::open() {
                Ok(backend) => {
                    logs.push(format!(
                        "Conectado via DS4Tool fallback: {} ({})",
                        backend.info.model_name,
                        backend.info.connection_type.label()
                    ));
                    Ok((Box::new(backend), logs))
                }
                Err(tool_err) => {
                    logs.push(format!("Fallback DS4Tool também falhou: {tool_err}"));
                    Err(err)
                }
            }
        }
    }
}

// ============================================================================
// Native Rust HID Backend (`hidapi`)
// ============================================================================

pub struct HidBackend {
    device: HidDevice,
    info: DeviceInfo,
    buf: [u8; 128],
}

impl HidBackend {
    pub fn open() -> Result<Self, BackendError> {
        let api = HidApi::new().map_err(|e| BackendError::Hid(e.to_string()))?;
        #[cfg(target_os = "macos")]
        {
            // Keep the controller shared so macOS and games continue receiving inputs.
            api.set_open_exclusive(false);
        }

        let dev_info = api
            .device_list()
            .find(|d| d.vendor_id() == SONY_VENDOR_ID && is_supported_ds4_pid(d.product_id()))
            .ok_or(BackendError::NotFound)?;

        let pid = dev_info.product_id();
        let serial = dev_info.serial_number().unwrap_or("").to_string();
        let product = dev_info
            .product_string()
            .unwrap_or("DUALSHOCK 4 Wireless Controller")
            .to_string();
        let manufacturer = dev_info
            .manufacturer_string()
            .unwrap_or("Sony Interactive Entertainment")
            .to_string();
        let version_number = dev_info.release_number();

        let connection_type = match dev_info.bus_type() {
            BusType::Bluetooth => ConnectionType::Bluetooth,
            BusType::Usb => ConnectionType::Usb,
            _ if serial.contains(':') => ConnectionType::Bluetooth,
            _ => ConnectionType::Usb,
        };

        let device = dev_info
            .open_device(&api)
            .map_err(|e| BackendError::Hid(e.to_string()))?;

        // Reading calibration feature report 0x02 switches BT controllers into extended 0x11 mode.
        if connection_type == ConnectionType::Bluetooth {
            let mut feat = [0u8; SIZE_CALIBRATION];
            feat[0] = REPORT_ID_CALIBRATION_USB;
            let _ = device.get_feature_report(&mut feat);
        }

        let info = DeviceInfo {
            model_name: model_name_for_pid(pid).to_string(),
            product,
            manufacturer,
            vendor_id: SONY_VENDOR_ID,
            product_id: pid,
            version_number,
            serial,
            connection_type,
            transport: connection_type.label().to_string(),
            backend: Some(BackendKind::NativeHid),
        };

        Ok(Self {
            device,
            info,
            buf: [0u8; 128],
        })
    }
}

impl ControllerBackend for HidBackend {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn read_next(&mut self, timeout_ms: i32) -> Result<ReadOutcome, BackendError> {
        let len = self
            .device
            .read_timeout(&mut self.buf, timeout_ms)
            .map_err(|e| BackendError::Disconnected(e.to_string()))?;

        if len == 0 {
            return Ok(ReadOutcome::Timeout);
        }

        match parse_report(&self.buf[..len]) {
            Ok(state) => {
                // Confirm BT if an extended 0x11 packet arrives.
                if self.buf[0] == 0x11 && self.info.connection_type != ConnectionType::Bluetooth {
                    self.info.connection_type = ConnectionType::Bluetooth;
                    self.info.transport = "Bluetooth".to_string();
                }
                Ok(ReadOutcome::State(state))
            }
            Err(ParseError::ReducedBluetoothReport) => {
                // Retry requesting extended reports if still in reduced 10-byte BT mode.
                let mut feat = [0u8; SIZE_CALIBRATION];
                feat[0] = REPORT_ID_CALIBRATION_USB;
                let _ = self.device.get_feature_report(&mut feat);
                Ok(ReadOutcome::Timeout)
            }
            Err(ParseError::CrcMismatch) => Ok(ReadOutcome::CrcError),
            Err(_) => Ok(ReadOutcome::Timeout),
        }
    }

    fn set_output(&mut self, state: OutputState) -> Result<(), BackendError> {
        let res = match self.info.connection_type {
            ConnectionType::Bluetooth => {
                let report = build_bluetooth_output(state);
                self.device.write(&report)
            }
            ConnectionType::Usb | ConnectionType::Unknown => {
                let report = build_usb_output(state);
                self.device.write(&report)
            }
        };
        res.map(|_| ())
            .map_err(|e| BackendError::Output(e.to_string()))
    }
}

// ============================================================================
// Fallback Subprocess Backend (`DS4Tool`)
// ============================================================================

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolInfoJson {
    connection_type: Option<String>,
    product: Option<String>,
    manufacturer: Option<String>,
    #[serde(rename = "productID")]
    product_id: Option<u16>,
    #[serde(rename = "vendorID")]
    vendor_id: Option<u16>,
    version_number: Option<u16>,
    serial_number: Option<String>,
    transport: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolStateJson {
    battery: BatteryState,
    buttons: ButtonsState,
    dpad: u8,
    frame_counter: u8,
    imu: ImuState,
    l2_trigger: u8,
    left_stick: StickState,
    r2_trigger: u8,
    right_stick: StickState,
    timestamp: u16,
    touchpad: TouchpadState,
}

impl From<ToolStateJson> for ControllerState {
    fn from(s: ToolStateJson) -> Self {
        Self {
            left_stick: s.left_stick,
            right_stick: s.right_stick,
            dpad: DPadDirection::from_raw(s.dpad),
            buttons: s.buttons,
            l2_trigger: s.l2_trigger,
            r2_trigger: s.r2_trigger,
            touchpad: s.touchpad,
            imu: s.imu,
            battery: s.battery,
            timestamp: s.timestamp,
            frame_counter: s.frame_counter,
        }
    }
}

pub struct Ds4ToolBackend {
    tool_path: PathBuf,
    info: DeviceInfo,
    child: Option<Child>,
    rx: Receiver<Option<ControllerState>>,
}

impl Ds4ToolBackend {
    fn resolve_tool_path() -> Option<PathBuf> {
        if let Ok(home) = std::env::var("HOME") {
            let local = PathBuf::from(home).join(".local/bin/DS4Tool");
            if local.exists() {
                return Some(local);
            }
        }
        which_in_path("DS4Tool")
    }

    pub fn open() -> Result<Self, BackendError> {
        let tool_path = Self::resolve_tool_path().ok_or(BackendError::ToolMissing)?;
        let output = Command::new(&tool_path)
            .args(["info", "--json"])
            .output()
            .map_err(|e| BackendError::Hid(e.to_string()))?;

        if !output.status.success() {
            return Err(BackendError::NotFound);
        }

        let parsed: ToolInfoJson = serde_json::from_slice(&output.stdout)
            .map_err(|e| BackendError::Hid(format!("JSON inválido do DS4Tool: {e}")))?;

        let pid = parsed.product_id.unwrap_or(0);
        let connection_type = match parsed.connection_type.as_deref() {
            Some("bluetooth") => ConnectionType::Bluetooth,
            Some("usb") => ConnectionType::Usb,
            _ => ConnectionType::Unknown,
        };

        let info = DeviceInfo {
            model_name: model_name_for_pid(pid).to_string(),
            product: parsed
                .product
                .unwrap_or_else(|| "DUALSHOCK 4 Wireless Controller".to_string()),
            manufacturer: parsed
                .manufacturer
                .unwrap_or_else(|| "Sony Interactive Entertainment".to_string()),
            vendor_id: parsed.vendor_id.unwrap_or(SONY_VENDOR_ID),
            product_id: pid,
            version_number: parsed.version_number.unwrap_or(0),
            serial: parsed.serial_number.unwrap_or_default(),
            connection_type,
            transport: parsed
                .transport
                .unwrap_or_else(|| connection_type.label().to_string()),
            backend: Some(BackendKind::Ds4Tool),
        };

        let (child, rx) = Self::spawn_monitor(&tool_path)?;
        Ok(Self {
            tool_path,
            info,
            child: Some(child),
            rx,
        })
    }

    fn spawn_monitor(
        tool_path: &PathBuf,
    ) -> Result<(Child, Receiver<Option<ControllerState>>), BackendError> {
        let mut child = Command::new(tool_path)
            .args(["monitor", "--json", "--timeout", "86400"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| BackendError::Hid(e.to_string()))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| BackendError::Hid("Falha ao abrir stdout do DS4Tool".to_string()))?;

        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                let trimmed = line.trim();
                if !trimmed.starts_with('{') {
                    continue;
                }
                if let Ok(parsed) = serde_json::from_str::<ToolStateJson>(trimmed) {
                    if tx.send(Some(parsed.into())).is_err() {
                        break;
                    }
                }
            }
            let _ = tx.send(None);
        });

        Ok((child, rx))
    }

    fn stop_monitor(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn restart_monitor(&mut self) -> Result<(), BackendError> {
        self.stop_monitor();
        thread::sleep(Duration::from_millis(80));
        let (child, rx) = Self::spawn_monitor(&self.tool_path)?;
        self.child = Some(child);
        self.rx = rx;
        Ok(())
    }
}

impl Drop for Ds4ToolBackend {
    fn drop(&mut self) {
        self.stop_monitor();
    }
}

impl ControllerBackend for Ds4ToolBackend {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn read_next(&mut self, timeout_ms: i32) -> Result<ReadOutcome, BackendError> {
        let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
        let start = Instant::now();
        loop {
            match self.rx.try_recv() {
                Ok(Some(state)) => return Ok(ReadOutcome::State(state)),
                Ok(None) => {
                    return Err(BackendError::Disconnected(
                        "Processo DS4Tool encerrou".to_string(),
                    ));
                }
                Err(TryRecvError::Disconnected) => {
                    return Err(BackendError::Disconnected(
                        "Canal DS4Tool fechado".to_string(),
                    ));
                }
                Err(TryRecvError::Empty) => {
                    if start.elapsed() >= timeout {
                        return Ok(ReadOutcome::Timeout);
                    }
                    thread::sleep(Duration::from_millis(4));
                }
            }
        }
    }

    fn set_output(&mut self, state: OutputState) -> Result<(), BackendError> {
        self.stop_monitor();
        let led_res = Command::new(&self.tool_path)
            .args([
                "led",
                &state.led_red.to_string(),
                &state.led_green.to_string(),
                &state.led_blue.to_string(),
            ])
            .output();
        let rumble_res = if state.rumble_heavy > 0 || state.rumble_light > 0 {
            Some(
                Command::new(&self.tool_path)
                    .args([
                        "rumble",
                        &state.rumble_heavy.to_string(),
                        &state.rumble_light.to_string(),
                    ])
                    .output(),
            )
        } else {
            None
        };
        let _ = self.restart_monitor();

        match led_res {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                return Err(BackendError::Output(
                    String::from_utf8_lossy(&out.stderr).trim().to_string(),
                ));
            }
            Err(e) => return Err(BackendError::Output(e.to_string())),
        }

        if let Some(Ok(out)) = rumble_res
            && !out.status.success()
        {
            return Err(BackendError::Output(
                String::from_utf8_lossy(&out.stderr).trim().to_string(),
            ));
        }

        Ok(())
    }
}

fn which_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
