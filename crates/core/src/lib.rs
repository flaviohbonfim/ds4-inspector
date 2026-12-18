pub mod backend;
pub mod diagnostics;
pub mod models;
pub mod protocol;
pub mod worker;

pub use backend::{BackendError, ControllerBackend, Ds4ToolBackend, HidBackend, open_best_backend};
pub use diagnostics::{
    ChargeEta, ChargeEtaEstimator, DriftStatus, EtaSource, RateMeter, battery_scale_note,
    classify_drift, format_eta_duration, stick_deviation_pct,
};
pub use models::{
    BackendKind, BatteryState, ButtonsState, ConnectionStatus, ConnectionType, ControllerState,
    DPadDirection, DeviceInfo, ImuState, OutputState, StickState, TouchFinger, TouchpadState,
    WorkerCommand, WorkerEvent,
};
pub use protocol::{
    TOUCHPAD_HEIGHT, TOUCHPAD_WIDTH, build_bluetooth_output, build_usb_output, parse_bluetooth,
    parse_report, parse_usb,
};
pub use worker::{WakeFn, spawn_worker};
