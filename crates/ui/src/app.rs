use std::sync::{Arc, Mutex};

use cpui::{App, AppControl, Ui, Waker};
use crossbeam_channel::{Receiver, Sender};
use ds4_core::{ConnectionStatus, WorkerCommand, WorkerEvent};

use crate::device_view::render_device_view;
use crate::header::{render_header, render_title_bar};
use crate::overview::render_overview;
use crate::sensors::render_sensors;
use crate::state::{ActiveTab, UiState};
use crate::tests_view::render_tests;
use crate::theme::{AppPalette, ISLAND_GAP, ISLAND_MARGIN, appearance_for_dark};

pub type WakerSlot = Arc<Mutex<Option<Waker>>>;

pub struct Ds4InspectorApp {
    state: UiState,
    cmd_tx: Sender<WorkerCommand>,
    evt_rx: Receiver<WorkerEvent>,
    waker_slot: WakerSlot,
    on_ready: Option<Box<dyn FnOnce()>>,
}

impl Ds4InspectorApp {
    pub fn new(
        cmd_tx: Sender<WorkerCommand>,
        evt_rx: Receiver<WorkerEvent>,
        waker_slot: WakerSlot,
    ) -> Self {
        Self {
            state: UiState::default(),
            cmd_tx,
            evt_rx,
            waker_slot,
            on_ready: None,
        }
    }

    pub fn with_on_ready(mut self, f: impl FnOnce() + 'static) -> Self {
        self.on_ready = Some(Box::new(f));
        self
    }

    fn drain_events(&mut self) {
        while let Ok(evt) = self.evt_rx.try_recv() {
            match evt {
                WorkerEvent::StatusChanged(status) => {
                    if !matches!(status, ConnectionStatus::Connected) {
                        self.state.has_input = false;
                        self.state.packet_rate_hz = 0.0;
                        self.state.charge_eta = None;
                        self.state.charge_eta_estimator.reset();
                    }
                    self.state.status = status;
                }
                WorkerEvent::DeviceConnected(info) => {
                    self.state.device_info = Some(info);
                }
                WorkerEvent::InputUpdated {
                    state,
                    packet_rate_hz,
                    total_packets,
                    crc_errors,
                } => {
                    self.state.controller = state;
                    self.state.has_input = true;
                    self.state.packet_rate_hz = packet_rate_hz;
                    self.state.total_packets = total_packets;
                    self.state.crc_errors = crc_errors;
                    self.state.charge_eta = self.state.charge_eta_estimator.update(
                        state.battery.level,
                        state.battery.cable_connected,
                        std::time::Instant::now(),
                    );
                }
                WorkerEvent::OutputResult { ok, message } => {
                    self.state.push_log(message.clone());
                    self.state.last_output_feedback = Some((ok, message));
                }
                WorkerEvent::Log(msg) => {
                    self.state.push_log(msg);
                }
            }
        }
    }
}

impl Drop for Ds4InspectorApp {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(WorkerCommand::Shutdown);
    }
}

impl App for Ds4InspectorApp {
    fn update(&mut self, cx: &mut AppControl) {
        if let Some(on_ready) = self.on_ready.take() {
            on_ready();
        }
        if let Ok(mut guard) = self.waker_slot.lock()
            && guard.is_none()
        {
            *guard = Some(cx.waker());
        }
        self.drain_events();
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.state.appearance_dirty {
            self.state.appearance_dirty = false;
            ui.set_appearance(appearance_for_dark(self.state.dark_mode));
        }

        let p = AppPalette::for_dark(self.state.dark_mode);
        let mut pending_cmds = Vec::new();
        let mut close_requested = false;

        // Rounded outer shell for transparent frameless window.
        ui.column()
            .fill()
            .bg(p.background)
            .border(1, p.border_strong)
            .rounded(14.0)
            .p(ISLAND_MARGIN)
            .gap(ISLAND_GAP)
            .children(|ui| {
                if render_title_bar(ui, p) {
                    close_requested = true;
                }

                let actions = render_header(ui, &mut self.state, p);
                if actions.reconnect {
                    pending_cmds.push(WorkerCommand::Reconnect);
                }
                if actions.toggle_theme {
                    self.state.dark_mode = !self.state.dark_mode;
                    self.state.appearance_dirty = true;
                }
                if actions.close {
                    close_requested = true;
                }

                match self.state.active_tab {
                    ActiveTab::Overview => render_overview(ui, &self.state, p),
                    ActiveTab::Sensors => render_sensors(ui, &self.state, p),
                    ActiveTab::Tests => pending_cmds.extend(render_tests(ui, &mut self.state, p)),
                    ActiveTab::Device => render_device_view(ui, &self.state, p),
                }
            });

        for cmd in pending_cmds {
            let _ = self.cmd_tx.send(cmd);
        }

        if close_requested {
            ui.request_close();
        }
    }
}
