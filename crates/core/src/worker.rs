use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, TryRecvError};

use crate::backend::{ControllerBackend, ReadOutcome, open_best_backend};
use crate::diagnostics::RateMeter;
use crate::models::{ConnectionStatus, OutputState, WorkerCommand, WorkerEvent};

pub type WakeFn = Arc<dyn Fn() + Send + Sync>;

struct ActivePulse {
    until: Instant,
    restore: OutputState,
}

/// Spawns the background controller polling & output thread.
pub fn spawn_worker(evt_tx: Sender<WorkerEvent>, wake: WakeFn) -> Sender<WorkerCommand> {
    let (cmd_tx, cmd_rx) = crossbeam_channel::unbounded::<WorkerCommand>();

    thread::Builder::new()
        .name("ds4-worker".to_string())
        .spawn(move || run_loop(cmd_rx, evt_tx, wake))
        .expect("spawn ds4-worker thread");

    cmd_tx
}

fn emit(evt_tx: &Sender<WorkerEvent>, wake: &WakeFn, event: WorkerEvent) {
    let _ = evt_tx.send(event);
    wake();
}

fn run_loop(cmd_rx: Receiver<WorkerCommand>, evt_tx: Sender<WorkerEvent>, wake: WakeFn) {
    let mut backend: Option<Box<dyn ControllerBackend>> = None;
    let mut rate_meter = RateMeter::default();
    let mut total_packets: u64 = 0;
    let mut crc_errors: u64 = 0;
    let mut last_ui_push = Instant::now() - Duration::from_secs(1);
    let mut last_connect_attempt = Instant::now() - Duration::from_secs(10);
    let mut current_output = OutputState::default();
    let mut active_pulse: Option<ActivePulse> = None;

    emit(
        &evt_tx,
        &wake,
        WorkerEvent::StatusChanged(ConnectionStatus::Searching),
    );

    loop {
        // Drain pending commands first.
        loop {
            match cmd_rx.try_recv() {
                Ok(WorkerCommand::Shutdown) | Err(TryRecvError::Disconnected) => {
                    if let Some(b) = backend.as_mut() {
                        let _ = b.set_output(OutputState {
                            rumble_heavy: 0,
                            rumble_light: 0,
                            ..current_output
                        });
                    }
                    return;
                }
                Ok(WorkerCommand::Reconnect) => {
                    backend = None;
                    rate_meter.reset();
                    total_packets = 0;
                    crc_errors = 0;
                    active_pulse = None;
                    last_connect_attempt = Instant::now() - Duration::from_secs(10);
                    emit(
                        &evt_tx,
                        &wake,
                        WorkerEvent::StatusChanged(ConnectionStatus::Searching),
                    );
                    emit(
                        &evt_tx,
                        &wake,
                        WorkerEvent::Log("Reconexão solicitada manualmente.".to_string()),
                    );
                }
                Ok(WorkerCommand::SetOutput(output)) => {
                    current_output = output;
                    active_pulse = None;
                    if let Some(b) = backend.as_mut() {
                        match b.set_output(output) {
                            Ok(()) => emit(
                                &evt_tx,
                                &wake,
                                WorkerEvent::OutputResult {
                                    ok: true,
                                    message: format!(
                                        "Saída enviada: RGB({}, {}, {}) · Rumble({}, {})",
                                        output.led_red,
                                        output.led_green,
                                        output.led_blue,
                                        output.rumble_heavy,
                                        output.rumble_light
                                    ),
                                },
                            ),
                            Err(err) => emit(
                                &evt_tx,
                                &wake,
                                WorkerEvent::OutputResult {
                                    ok: false,
                                    message: err.to_string(),
                                },
                            ),
                        }
                    } else {
                        emit(
                            &evt_tx,
                            &wake,
                            WorkerEvent::OutputResult {
                                ok: false,
                                message: "Controle não conectado.".to_string(),
                            },
                        );
                    }
                }
                Ok(WorkerCommand::PulseRumble {
                    heavy,
                    light,
                    duration_ms,
                }) => {
                    if let Some(b) = backend.as_mut() {
                        let pulse_state = OutputState {
                            rumble_heavy: heavy,
                            rumble_light: light,
                            ..current_output
                        };
                        match b.set_output(pulse_state) {
                            Ok(()) => {
                                active_pulse = Some(ActivePulse {
                                    until: Instant::now()
                                        + Duration::from_millis(duration_ms.clamp(60, 5000)),
                                    restore: OutputState {
                                        rumble_heavy: 0,
                                        rumble_light: 0,
                                        ..current_output
                                    },
                                });
                                emit(
                                    &evt_tx,
                                    &wake,
                                    WorkerEvent::OutputResult {
                                        ok: true,
                                        message: format!(
                                            "Pulso de vibração: heavy={heavy}, light={light} ({duration_ms}ms)"
                                        ),
                                    },
                                );
                            }
                            Err(err) => emit(
                                &evt_tx,
                                &wake,
                                WorkerEvent::OutputResult {
                                    ok: false,
                                    message: err.to_string(),
                                },
                            ),
                        }
                    }
                }
                Err(TryRecvError::Empty) => break,
            }
        }

        // Stop timed rumble pulse when elapsed.
        if let Some(pulse) = active_pulse.as_ref()
            && Instant::now() >= pulse.until
        {
            let restore = pulse.restore;
            active_pulse = None;
            current_output.rumble_heavy = 0;
            current_output.rumble_light = 0;
            if let Some(b) = backend.as_mut() {
                let _ = b.set_output(restore);
            }
        }

        // Connect or retry every 1.5s when disconnected.
        if backend.is_none() {
            if last_connect_attempt.elapsed() >= Duration::from_millis(1500) {
                last_connect_attempt = Instant::now();
                match open_best_backend() {
                    Ok((opened, logs)) => {
                        for msg in logs {
                            emit(&evt_tx, &wake, WorkerEvent::Log(msg));
                        }
                        let info = opened.info().clone();
                        backend = Some(opened);
                        emit(&evt_tx, &wake, WorkerEvent::DeviceConnected(info));
                        emit(
                            &evt_tx,
                            &wake,
                            WorkerEvent::StatusChanged(ConnectionStatus::Connected),
                        );
                    }
                    Err(err) => {
                        emit(
                            &evt_tx,
                            &wake,
                            WorkerEvent::StatusChanged(ConnectionStatus::Error {
                                message: err.to_string(),
                            }),
                        );
                    }
                }
            }
            thread::sleep(Duration::from_millis(40));
            continue;
        }

        // Read next report from active backend.
        let result = backend.as_mut().unwrap().read_next(20);
        match result {
            Ok(ReadOutcome::State(state)) => {
                let now = Instant::now();
                total_packets += 1;
                let hz = rate_meter.record(now);
                // Throttle UI snapshots to ~60 Hz so rendering stays silky smooth.
                if now.duration_since(last_ui_push) >= Duration::from_millis(16) {
                    last_ui_push = now;
                    emit(
                        &evt_tx,
                        &wake,
                        WorkerEvent::InputUpdated {
                            state,
                            packet_rate_hz: hz,
                            total_packets,
                            crc_errors,
                        },
                    );
                }
            }
            Ok(ReadOutcome::CrcError) => {
                crc_errors += 1;
            }
            Ok(ReadOutcome::Timeout) => {}
            Err(err) => {
                let reason = err.to_string();
                backend = None;
                rate_meter.reset();
                active_pulse = None;
                last_connect_attempt = Instant::now();
                emit(&evt_tx, &wake, WorkerEvent::Log(format!("Desconectado: {reason}")));
                emit(
                    &evt_tx,
                    &wake,
                    WorkerEvent::StatusChanged(ConnectionStatus::Disconnected { reason }),
                );
            }
        }
    }
}
