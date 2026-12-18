#[cfg(target_os = "macos")]
mod macos;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpui::{Appearance, Options};
use ds4_core::{WakeFn, WorkerEvent, open_best_backend, spawn_worker};
use ds4_ui::{APP_ICON_PNG, Ds4InspectorApp, WakerSlot, app_icon, build_themes};

fn run_probe() -> anyhow::Result<()> {
    let (mut backend, logs) = open_best_backend()?;
    for line in logs {
        println!("{line}");
    }
    let info = backend.info().clone();
    println!(
        "Device: {} | {:04X}:{:04X} | {} | backend={:?}",
        info.model_name, info.vendor_id, info.product_id, info.connection_type.label(), info.backend
    );

    let start = Instant::now();
    let mut got = 0u64;
    let mut crc = 0u64;
    let mut last_state = None;
    while start.elapsed() < Duration::from_secs(2) {
        match backend.read_next(50)? {
            ds4_core::backend::ReadOutcome::State(s) => {
                got += 1;
                last_state = Some(s);
            }
            ds4_core::backend::ReadOutcome::CrcError => crc += 1,
            ds4_core::backend::ReadOutcome::Timeout => {}
        }
    }

    if let Some(s) = last_state {
        println!(
            "Read {got} packets (crc_errors={crc}) | Battery: {}% (raw={}, cable={}) | L=({},{}) R=({},{})",
            s.battery.percentage(),
            s.battery.level,
            s.battery.cable_connected,
            s.left_stick.x,
            s.left_stick.y,
            s.right_stick.x,
            s.right_stick.y
        );
    } else {
        println!("No valid packets received in 2s (crc_errors={crc})");
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    if std::env::args().any(|a| a == "--probe") {
        return run_probe();
    }

    let (evt_tx, evt_rx) = crossbeam_channel::unbounded::<WorkerEvent>();

    let waker_slot: WakerSlot = Arc::new(Mutex::new(None));
    let waker_ref = Arc::clone(&waker_slot);
    let wake: WakeFn = Arc::new(move || {
        if let Ok(guard) = waker_ref.lock()
            && let Some(waker) = guard.as_ref()
        {
            waker.wake();
        }
    });

    let cmd_tx = spawn_worker(evt_tx, wake);
    let (light, dark) = build_themes();

    let mut options = Options::new("DS4 Inspector")
        .size(1060, 742)
        .min_size(840, 600)
        .centered()
        .decorations(false)
        .transparent(true)
        .appearance(Appearance::Dark)
        .themes(light, dark);
    if let Some(icon) = app_icon() {
        options = options.icon(icon.clone());
    }

    let app = Ds4InspectorApp::new(cmd_tx, evt_rx, waker_slot);
    #[cfg(target_os = "macos")]
    let app = app.with_on_ready(|| macos::set_dock_icon(APP_ICON_PNG));

    cpui::run(options, app).map_err(|err| anyhow::anyhow!("CPUI runtime error: {err}"))
}
