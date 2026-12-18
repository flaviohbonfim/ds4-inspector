use cpui::{Color, Rect, Sizing, Tone, Ui};
use ds4_core::{OutputState, WorkerCommand};

use crate::i18n::tr;
use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_ROW};

const LED_PRESETS: &[(&str, u8, u8, u8)] = &[
    ("tests_preset_ps", 0, 112, 255),
    ("tests_preset_red", 255, 45, 55),
    ("tests_preset_green", 34, 211, 102),
    ("tests_preset_purple", 168, 85, 247),
    ("tests_preset_cyan", 34, 211, 238),
    ("tests_preset_amber", 255, 168, 0),
    ("tests_preset_white", 255, 255, 255),
    ("tests_preset_off", 0, 0, 0),
];

pub fn render_tests(ui: &mut Ui<'_>, state: &mut UiState, p: &AppPalette) -> Vec<WorkerCommand> {
    let lang = state.lang();
    let mut cmds = Vec::new();
    let r = state.led_r.round().clamp(0.0, 255.0) as u32;
    let g = state.led_g.round().clamp(0.0, 255.0) as u32;
    let b = state.led_b.round().clamp(0.0, 255.0) as u32;
    let preview = Color::hex((r << 16) | (g << 8) | b);

    ui.row().w_fill().gap(8).children(|ui| {
        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(12)
            .children(|ui| {
                ui.text(tr(lang, "tests_led_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                ui.canvas(Sizing::Grow(1.0), 32).paint(|painter| {
                    let (w, h) = painter.size();
                    painter.rounded(Rect::new(0.0, 0.0, w, h), 10.0, p.surface_inset);
                    painter.rounded(Rect::new(6.0, 6.0, w - 12.0, h - 12.0), 6.0, preview);
                });

                ui.row().flex_wrap().gap(6).children(|ui| {
                    for &(key, pr, pg, pb) in LED_PRESETS {
                        if ui.button(tr(lang, key)).outline().small().clicked() {
                            state.led_r = f32::from(pr);
                            state.led_g = f32::from(pg);
                            state.led_b = f32::from(pb);
                            cmds.push(WorkerCommand::SetOutput(state.current_output()));
                        }
                    }
                });

                slider_row(ui, tr(lang, "tests_red"), &mut state.led_r, 0.0..=255.0, p);
                slider_row(ui, tr(lang, "tests_green"), &mut state.led_g, 0.0..=255.0, p);
                slider_row(ui, tr(lang, "tests_blue"), &mut state.led_b, 0.0..=255.0, p);
                slider_row(
                    ui,
                    tr(lang, "tests_flash_on"),
                    &mut state.flash_on,
                    0.0..=255.0,
                    p,
                );
                slider_row(
                    ui,
                    tr(lang, "tests_flash_off"),
                    &mut state.flash_off,
                    0.0..=255.0,
                    p,
                );

                ui.row().gap(8).children(|ui| {
                    if ui.button(tr(lang, "tests_apply_led")).primary().clicked() {
                        cmds.push(WorkerCommand::SetOutput(state.current_output()));
                    }
                    if ui.button(tr(lang, "tests_stop_flash")).ghost().clicked() {
                        state.flash_on = 0.0;
                        state.flash_off = 0.0;
                        cmds.push(WorkerCommand::SetOutput(state.current_output()));
                    }
                });
            });

        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(12)
            .children(|ui| {
                ui.text(tr(lang, "tests_rumble_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                ui.text(tr(lang, "tests_rumble_desc"))
                    .text_size(12.0)
                    .text_color(p.text_secondary);

                slider_row(
                    ui,
                    tr(lang, "tests_heavy"),
                    &mut state.rumble_heavy,
                    0.0..=255.0,
                    p,
                );
                slider_row(
                    ui,
                    tr(lang, "tests_light"),
                    &mut state.rumble_light,
                    0.0..=255.0,
                    p,
                );

                ui.row().flex_wrap().gap(8).children(|ui| {
                    if ui.button(tr(lang, "tests_pulse_light")).outline().clicked() {
                        cmds.push(WorkerCommand::PulseRumble {
                            heavy: 0,
                            light: 180,
                            duration_ms: 300,
                        });
                    }
                    if ui.button(tr(lang, "tests_pulse_strong")).outline().clicked() {
                        cmds.push(WorkerCommand::PulseRumble {
                            heavy: 220,
                            light: 120,
                            duration_ms: 400,
                        });
                    }
                    if ui.button(tr(lang, "tests_pulse_max")).outline().clicked() {
                        cmds.push(WorkerCommand::PulseRumble {
                            heavy: 255,
                            light: 255,
                            duration_ms: 250,
                        });
                    }
                });

                ui.row().gap(8).children(|ui| {
                    if ui
                        .button(tr(lang, "tests_apply_continuous"))
                        .primary()
                        .clicked()
                    {
                        cmds.push(WorkerCommand::SetOutput(state.current_output()));
                    }
                    if ui.button(tr(lang, "tests_stop_rumble")).danger().clicked() {
                        state.rumble_heavy = 0.0;
                        state.rumble_light = 0.0;
                        let out = OutputState {
                            rumble_heavy: 0,
                            rumble_light: 0,
                            ..state.current_output()
                        };
                        cmds.push(WorkerCommand::SetOutput(out));
                    }
                });

                ui.row()
                    .w_fill()
                    .bg(p.surface_inset)
                    .border(1, p.border)
                    .rounded(RADIUS_ROW)
                    .px(12)
                    .py(10)
                    .children(|ui| {
                        ui.text(tr(lang, "tests_tip"))
                            .text_size(11.5)
                            .text_color(p.text_dim);
                    });
            });
    });

    if let Some((ok, msg)) = &state.last_output_feedback {
        ui.alert(msg)
            .tone(if *ok { Tone::Success } else { Tone::Danger });
    }

    cmds
}

fn slider_row(
    ui: &mut Ui<'_>,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    p: &AppPalette,
) {
    ui.column().w_fill().gap(4).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text(label).text_size(12.0).text_color(p.text_secondary);
                ui.text(format!("{:.0}", *value))
                    .text_size(12.0)
                    .font_bold()
                    .text_color(p.text_primary);
            });
        ui.slider(value, range).step(1.0).w_fill();
    });
}
