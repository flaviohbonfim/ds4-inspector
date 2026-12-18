use cpui::{Color, Font, FontKind, Rect, Sizing, Tone, Ui};
use ds4_core::{
    ConnectionStatus, DriftStatus, TOUCHPAD_HEIGHT, TOUCHPAD_WIDTH, battery_scale_note,
    classify_drift, stick_deviation_pct,
};

use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_PILL, RADIUS_ROW};

pub fn render_overview(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    if !state.has_input {
        let desc = match &state.status {
            ConnectionStatus::Searching => {
                "Tentando abrir via HID nativo (Rust / IOKit) com fallback automático para DS4Tool..."
            }
            ConnectionStatus::Error { message } => message.as_str(),
            ConnectionStatus::Disconnected { reason } => reason.as_str(),
            ConnectionStatus::Connected => "Aguardando primeiro pacote de dados do controle...",
        };
        ui.column()
            .w_fill()
            .h_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .items_center()
            .justify_center()
            .p(28)
            .children(|ui| {
                ui.empty("Nenhum DualShock 4 lido ainda")
                    .description(desc)
                    .children(|_| {});
            });
        return;
    }

    // Top summary row: Battery card + Telemetry card
    ui.row().w_fill().gap(8).children(|ui| {
        render_battery_card(ui, state, p);
        render_telemetry_card(ui, state, p);
    });

    // Main live visualizer: triggers + sticks + buttons + touchpad
    ui.row().w_fill().h_fill().gap(8).children(|ui| {
        render_sticks_and_triggers_card(ui, state, p);
        render_buttons_and_touchpad_card(ui, state, p);
    });
}

fn render_battery_card(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let bat = state.controller.battery;
    let pct = bat.percentage();
    let accent = if bat.cable_connected {
        p.success
    } else if bat.is_low() {
        p.danger
    } else if pct <= 45 {
        p.warning
    } else {
        p.success
    };

    ui.column()
        .w_fill()
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .p(16)
        .gap(10)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("BATERIA")
                        .text_size(11.0)
                        .font_bold()
                        .text_color(p.text_dim);
                    ui.badge(bat.status_label()).tone(if bat.cable_connected {
                        Tone::Success
                    } else if bat.is_low() {
                        Tone::Danger
                    } else {
                        Tone::Neutral
                    });
                });

            ui.row().items_end().gap(10).children(|ui| {
                ui.text(format!("{pct}%"))
                    .text_size(34.0)
                    .font_bold()
                    .text_color(accent);
                ui.column().pb(5).gap(1).children(|ui| {
                    let power_src = if bat.cable_connected {
                        "Cabo USB conectado (carregando)"
                    } else {
                        "Usando apenas a bateria interna"
                    };
                    ui.text(power_src)
                        .text_size(12.0)
                        .text_color(p.text_primary);
                    ui.text(battery_scale_note(bat.level, bat.cable_connected))
                        .text_size(11.0)
                        .text_color(p.text_secondary);
                });
            });

            // Smooth battery gauge bar
            ui.canvas(Sizing::Grow(1.0), 14).paint(|painter| {
                let (w, h) = painter.size();
                painter.rounded(Rect::new(0.0, 0.0, w, h), h * 0.5, p.surface_inset);
                let fill_w =
                    (w * (f32::from(pct) / 100.0)).max(if pct > 0 { 10.0 } else { 0.0 });
                if fill_w > 0.0 {
                    painter.rounded(Rect::new(0.0, 0.0, fill_w, h), h * 0.5, accent);
                }
            });

            // Peripheral jacks & charging ETA
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(8)
                .children(|ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        let hp_color = if bat.headphones { p.success } else { p.text_dim };
                        let mic_color = if bat.microphone { p.success } else { p.text_dim };
                        ui.text(format!(
                            "Fone P2: {}",
                            if bat.headphones { "Conectado" } else { "Não" }
                        ))
                        .text_size(11.5)
                        .text_color(hp_color);
                        ui.text("·").text_size(11.5).text_color(p.text_dim);
                        ui.text(format!(
                            "Microfone: {}",
                            if bat.microphone { "Conectado" } else { "Não" }
                        ))
                        .text_size(11.5)
                        .text_color(mic_color);
                    });

                    if let Some(eta) = state.charge_eta {
                        ui.text(eta.label())
                            .text_size(11.5)
                            .font_medium()
                            .text_color(accent);
                    }
                });
        });
}

fn render_telemetry_card(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let conn_label = state
        .device_info
        .as_ref()
        .map(|d| d.connection_type.label())
        .unwrap_or("—");
    let serial = state
        .device_info
        .as_ref()
        .map(|d| {
            if d.serial.is_empty() {
                "—"
            } else {
                d.serial.as_str()
            }
        })
        .unwrap_or("—");

    ui.column()
        .w(290)
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .p(16)
        .gap(10)
        .children(|ui| {
            ui.text("TELEMETRIA")
                .text_size(11.0)
                .font_bold()
                .text_color(p.text_dim);

            ui.row().w_fill().gap(10).children(|ui| {
                metric_box(
                    ui,
                    "Taxa",
                    &format!("{:.0} Hz", state.packet_rate_hz),
                    p.accent,
                    p,
                );
                metric_box(
                    ui,
                    "Pacotes",
                    &format!("{}", state.total_packets),
                    p.text_primary,
                    p,
                );
            });

            ui.row().w_fill().gap(10).children(|ui| {
                metric_box(ui, "Transporte", conn_label, p.text_primary, p);
                metric_box(
                    ui,
                    "Erros CRC",
                    &format!("{}", state.crc_errors),
                    if state.crc_errors > 0 {
                        p.warning
                    } else {
                        p.success
                    },
                    p,
                );
            });

            ui.text(format!("Serial/MAC: {serial}"))
                .text_size(11.0)
                .text_color(p.text_secondary);
        });
}

fn metric_box(ui: &mut Ui<'_>, label: &str, value: &str, value_color: Color, p: &AppPalette) {
    ui.column()
        .w_fill()
        .bg(p.surface_inset)
        .border(1, p.border)
        .rounded(RADIUS_ROW)
        .px(10)
        .py(7)
        .gap(2)
        .children(|ui| {
            ui.text(label).text_size(10.5).text_color(p.text_dim);
            ui.text(value)
                .text_size(15.0)
                .font_bold()
                .text_color(value_color);
        });
}

fn render_sticks_and_triggers_card(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let c = &state.controller;
    let l_dev = stick_deviation_pct(c.left_stick);
    let r_dev = stick_deviation_pct(c.right_stick);
    let l_drift = classify_drift(c.left_stick);
    let r_drift = classify_drift(c.right_stick);

    ui.column()
        .w_fill()
        .h_fill()
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .p(16)
        .gap(14)
        .children(|ui| {
            ui.text("GATILHOS & ANALÓGICOS")
                .text_size(11.0)
                .font_bold()
                .text_color(p.text_dim);

            // Shoulders & analog trigger bars
            ui.row().w_fill().gap(12).children(|ui| {
                trigger_bar(ui, "L1", "L2", c.buttons.l1, c.l2_trigger, p);
                trigger_bar(ui, "R1", "R2", c.buttons.r1, c.r2_trigger, p);
            });

            // Dual analog stick visualizers
            ui.row()
                .w_fill()
                .justify_between()
                .gap(16)
                .children(|ui| {
                    stick_widget(
                        ui,
                        "Analógico Esquerdo (L3)",
                        c.left_stick.x,
                        c.left_stick.y,
                        c.buttons.l3,
                        l_dev,
                        l_drift,
                        p,
                    );
                    stick_widget(
                        ui,
                        "Analógico Direito (R3)",
                        c.right_stick.x,
                        c.right_stick.y,
                        c.buttons.r3,
                        r_dev,
                        r_drift,
                        p,
                    );
                });

            // Currently pressed summary
            let pressed = c.buttons.pressed_names();
            let pressed_text = if pressed.is_empty() {
                "Nenhum botão pressionado".to_string()
            } else {
                format!("Pressionados: {}", pressed.join(" + "))
            };
            ui.row()
                .w_fill()
                .bg(p.surface_inset)
                .border(1, p.border)
                .rounded(RADIUS_ROW)
                .px(12)
                .py(8)
                .children(|ui| {
                    ui.text(pressed_text)
                        .text_size(12.0)
                        .text_color(if pressed.is_empty() {
                            p.text_dim
                        } else {
                            p.accent
                        });
                });
        });
}

fn trigger_bar(
    ui: &mut Ui<'_>,
    shoulder_label: &str,
    trigger_label: &str,
    shoulder_pressed: bool,
    value: u8,
    p: &AppPalette,
) {
    let frac = f32::from(value) / 255.0;
    ui.column().w_fill().gap(6).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row()
                    .bg(if shoulder_pressed {
                        p.accent_fill
                    } else {
                        p.surface_inset
                    })
                    .border(
                        1,
                        if shoulder_pressed {
                            p.accent
                        } else {
                            p.border
                        },
                    )
                    .rounded(RADIUS_ROW)
                    .px(10)
                    .py(3)
                    .children(|ui| {
                        ui.text(shoulder_label)
                            .text_size(11.5)
                            .font_bold()
                            .text_color(if shoulder_pressed {
                                Color::hex(0xFFFFFF)
                            } else {
                                p.text_secondary
                            });
                    });

                ui.text(format!("{trigger_label}: {value}/255"))
                    .text_size(11.5)
                    .text_color(if value > 0 {
                        p.text_primary
                    } else {
                        p.text_dim
                    });
            });

        ui.canvas(Sizing::Grow(1.0), 12).paint(|painter| {
            let (w, h) = painter.size();
            painter.rounded(Rect::new(0.0, 0.0, w, h), 6.0, p.surface_inset);
            if value > 0 {
                painter.rounded(Rect::new(0.0, 0.0, w * frac, h), 6.0, p.accent);
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn stick_widget(
    ui: &mut Ui<'_>,
    label: &str,
    x: u8,
    y: u8,
    clicked: bool,
    dev_pct: f32,
    drift: DriftStatus,
    p: &AppPalette,
) {
    let nx = (f32::from(x) - 127.5) / 127.5;
    let ny = (f32::from(y) - 127.5) / 127.5;

    let drift_tone = match drift {
        DriftStatus::Ok => Tone::Success,
        DriftStatus::Noticeable => Tone::Warning,
        DriftStatus::High => Tone::Danger,
    };

    ui.column().w_fill().items_center().gap(6).children(|ui| {
        ui.text(label)
            .text_size(11.5)
            .font_bold()
            .text_color(p.text_secondary);

        ui.canvas(176, 176).paint(|painter| {
            let (w, h) = painter.size();
            let cx = w * 0.5;
            let cy = h * 0.44;
            let r = w.min(h) * 0.37;

            // Outer circular well
            painter.rounded(
                Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
                r,
                p.surface_inset,
            );
            painter.circle(
                (cx, cy),
                r,
                if clicked { 3.0 } else { 1.5 },
                if clicked { p.accent } else { p.border_strong },
            );

            // Deadzone ring (~5%)
            painter.circle((cx, cy), r * 0.08, 1.0, p.border_strong);

            // Crosshair
            painter.line((cx - r + 6.0, cy), (cx + r - 6.0, cy), 1.0, p.border);
            painter.line((cx, cy - r + 6.0), (cx, cy + r - 6.0), 1.0, p.border);

            // Vector from center to knob
            let dot_x = cx + nx * (r - 11.0);
            let dot_y = cy + ny * (r - 11.0);
            painter.line((cx, cy), (dot_x, dot_y), 2.0, p.accent.alpha(0.65));

            // Stick knob
            let knob_r = if clicked { 11.5 } else { 9.0 };
            let knob_color = if clicked { p.success } else { p.accent };
            painter.rounded(
                Rect::new(dot_x - knob_r, dot_y - knob_r, knob_r * 2.0, knob_r * 2.0),
                knob_r,
                knob_color,
            );
            let font = Font::new(FontKind::Mono, 10.5);
            let coords = format!("{x},{y}");
            let tw = painter.measure(font, &coords);
            painter.text(font, (cx - tw * 0.5, cy + r + 10.0), coords, p.text_dim);
        });

        ui.row().items_center().gap(6).children(|ui| {
            ui.text(format!("desvio {dev_pct:.1}%"))
                .text_size(11.0)
                .text_color(p.text_secondary);
            ui.badge(drift.label()).tone(drift_tone);
        });
    });
}

fn render_buttons_and_touchpad_card(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let c = &state.controller;
    let b = c.buttons;

    ui.column()
        .w(410)
        .h_fill()
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .p(16)
        .gap(14)
        .children(|ui| {
            ui.text("BOTÕES, D-PAD & TOUCHPAD")
                .text_size(11.0)
                .font_bold()
                .text_color(p.text_dim);

            // D-Pad & Face buttons side by side
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(12)
                .children(|ui| {
                    // D-Pad 3x3 grid
                    ui.column().items_center().gap(4).children(|ui| {
                        ui.text("D-Pad")
                            .text_size(11.0)
                            .text_color(p.text_secondary);
                        ui.row().gap(4).children(|ui| {
                            dpad_spacer(ui);
                            key_cap(ui, "↑", c.dpad.up(), p.accent, p);
                            dpad_spacer(ui);
                        });
                        ui.row().gap(4).children(|ui| {
                            key_cap(ui, "←", c.dpad.left(), p.accent, p);
                            dpad_spacer(ui);
                            key_cap(ui, "→", c.dpad.right(), p.accent, p);
                        });
                        ui.row().gap(4).children(|ui| {
                            dpad_spacer(ui);
                            key_cap(ui, "↓", c.dpad.down(), p.accent, p);
                            dpad_spacer(ui);
                        });
                        ui.text(c.dpad.label()).text_size(10.5).text_color(p.text_dim);
                    });

                    // Center buttons
                    ui.column().items_center().gap(6).children(|ui| {
                        ui.text("Sistema")
                            .text_size(11.0)
                            .text_color(p.text_secondary);
                        ui.row().gap(6).children(|ui| {
                            pill_btn(ui, "Share", b.share, p.accent, p);
                            pill_btn(ui, "Options", b.options, p.accent, p);
                        });
                        pill_btn(ui, "PS", b.ps, p.accent, p);
                        pill_btn(ui, "Touch Click", b.touchpad_click, p.accent, p);
                    });

                    // Face buttons diamond
                    ui.column().items_center().gap(4).children(|ui| {
                        ui.text("Ações")
                            .text_size(11.0)
                            .text_color(p.text_secondary);
                        ui.row().gap(4).children(|ui| {
                            dpad_spacer(ui);
                            face_btn(ui, "△", b.triangle, p.ps_triangle, p);
                            dpad_spacer(ui);
                        });
                        ui.row().gap(4).children(|ui| {
                            face_btn(ui, "□", b.square, p.ps_square, p);
                            dpad_spacer(ui);
                            face_btn(ui, "○", b.circle, p.ps_circle, p);
                        });
                        ui.row().gap(4).children(|ui| {
                            dpad_spacer(ui);
                            face_btn(ui, "×", b.cross, p.ps_cross, p);
                            dpad_spacer(ui);
                        });
                        ui.text("Face").text_size(10.5).text_color(p.text_dim);
                    });
                });

            // Capacitive Touchpad live area
            ui.column().w_fill().gap(6).children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text("Touchpad (2 dedos)")
                            .text_size(11.5)
                            .font_bold()
                            .text_color(p.text_secondary);
                        let t0 = c.touchpad.touch0;
                        let t1 = c.touchpad.touch1;
                        let info = match (t0.active, t1.active) {
                            (false, false) => "Inativo".to_string(),
                            (true, false) => format!("T0 ({}, {})", t0.x, t0.y),
                            (false, true) => format!("T1 ({}, {})", t1.x, t1.y),
                            (true, true) => {
                                format!("T0({},{}) · T1({},{})", t0.x, t0.y, t1.x, t1.y)
                            }
                        };
                        ui.text(info).text_size(11.0).text_color(p.text_dim);
                    });

                ui.canvas(Sizing::Grow(1.0), 148).paint(|painter| {
                    let (w, h) = painter.size();
                    let clicked = b.touchpad_click;
                    painter.rounded(
                        Rect::new(0.0, 0.0, w, h),
                        10.0,
                        if clicked {
                            p.accent_soft
                        } else {
                            p.surface_inset
                        },
                    );

                    // Subtle grid
                    painter.line((w * 0.5, 8.0), (w * 0.5, h - 8.0), 1.0, p.border);
                    painter.line((8.0, h * 0.5), (w - 8.0, h * 0.5), 1.0, p.border);

                    let font = Font::new(FontKind::Mono, 10.0);
                    let touches = [
                        (c.touchpad.touch0, p.accent, "T0"),
                        (c.touchpad.touch1, p.success, "T1"),
                    ];
                    for (t, color, tag) in touches {
                        if !t.active {
                            continue;
                        }
                        let fx = (f32::from(t.x) / TOUCHPAD_WIDTH).clamp(0.0, 1.0) * w;
                        let fy = (f32::from(t.y) / TOUCHPAD_HEIGHT).clamp(0.0, 1.0) * h;
                        painter.rounded(Rect::new(fx - 13.0, fy - 13.0, 26.0, 26.0), 13.0, color);
                        painter.text(font, (fx + 16.0, fy - 5.0), tag, color);
                    }

                    if !c.touchpad.touch0.active && !c.touchpad.touch1.active {
                        let msg = "Toque no touchpad do controle";
                        let tw = painter.measure(font, msg);
                        let bg = if clicked {
                            p.accent_soft
                        } else {
                            p.surface_inset
                        };
                        let tx = (w - tw) * 0.5;
                        let ty = h * 0.5 - 5.0;
                        painter.rounded(Rect::new(tx - 10.0, ty - 6.0, tw + 20.0, 22.0), 6.0, bg);
                        painter.text(font, (tx, ty), msg, p.text_dim);
                    }
                });
            });
        });
}

fn dpad_spacer(ui: &mut Ui<'_>) {
    ui.row().size(32, 32).children(|_| {});
}

fn key_cap(ui: &mut Ui<'_>, label: &str, active: bool, color: Color, p: &AppPalette) {
    ui.row()
        .size(32, 32)
        .rounded(RADIUS_ROW)
        .bg(if active { color } else { p.surface_inset })
        .border(1, if active { color } else { p.border_strong })
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label)
                .text_size(14.0)
                .font_bold()
                .text_color(if active {
                    Color::hex(0xFFFFFF)
                } else {
                    p.text_secondary
                });
        });
}

fn face_btn(ui: &mut Ui<'_>, label: &str, active: bool, color: Color, p: &AppPalette) {
    ui.row()
        .size(32, 32)
        .rounded(RADIUS_PILL)
        .bg(if active { color } else { p.surface_inset })
        .border(1.5, if active { color } else { color.alpha(0.5) })
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label)
                .text_size(15.0)
                .font_bold()
                .text_color(if active {
                    Color::hex(0xFFFFFF)
                } else {
                    color
                });
        });
}

fn pill_btn(ui: &mut Ui<'_>, label: &str, active: bool, color: Color, p: &AppPalette) {
    ui.row()
        .rounded(RADIUS_PILL)
        .bg(if active { color } else { p.surface_inset })
        .border(1, if active { color } else { p.border_strong })
        .px(10)
        .py(4)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .font_bold()
                .text_color(if active {
                    Color::hex(0xFFFFFF)
                } else {
                    p.text_secondary
                });
        });
}
