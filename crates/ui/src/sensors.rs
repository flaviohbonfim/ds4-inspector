use cpui::{Color, Rect, Sizing, Ui};

use crate::i18n::tr;
use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_ROW};

pub fn render_sensors(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let lang = state.lang();
    if !state.has_input {
        ui.column()
            .w_fill()
            .h_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .items_center()
            .justify_center()
            .children(|ui| {
                ui.empty(tr(lang, "sensors_empty_title"))
                    .description(tr(lang, "sensors_empty_desc"))
                    .children(|_| {});
            });
        return;
    }

    let imu = state.controller.imu;
    let ax_g = f32::from(imu.accel_x) / 8192.0;
    let ay_g = f32::from(imu.accel_y) / 8192.0;
    let az_g = f32::from(imu.accel_z) / 8192.0;
    let accel_mag = (ax_g * ax_g + ay_g * ay_g + az_g * az_g).sqrt();

    ui.row().w_fill().gap(8).children(|ui| {
        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(14)
            .children(|ui| {
                ui.text(tr(lang, "gyro_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);
                axis_bar(ui, "Pitch", imu.gyro_pitch, 4000.0, p.accent, p);
                axis_bar(ui, "Yaw", imu.gyro_yaw, 4000.0, p.success, p);
                axis_bar(ui, "Roll", imu.gyro_roll, 4000.0, p.warning, p);
                ui.text(tr(lang, "gyro_hint"))
                    .text_size(11.5)
                    .text_color(p.text_secondary);
            });

        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(14)
            .children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text(tr(lang, "accel_section"))
                            .text_size(11.0)
                            .font_bold()
                            .text_color(p.text_dim);
                        ui.text(format!("|a| ≈ {accel_mag:.2} g"))
                            .text_size(11.5)
                            .font_bold()
                            .text_color(p.accent);
                    });
                axis_bar(
                    ui,
                    &format!("X ({ax_g:+.2}g)"),
                    imu.accel_x,
                    12000.0,
                    p.ps_circle,
                    p,
                );
                axis_bar(
                    ui,
                    &format!("Y ({ay_g:+.2}g)"),
                    imu.accel_y,
                    12000.0,
                    p.ps_triangle,
                    p,
                );
                axis_bar(
                    ui,
                    &format!("Z ({az_g:+.2}g)"),
                    imu.accel_z,
                    12000.0,
                    p.ps_cross,
                    p,
                );
                ui.text(tr(lang, "accel_hint"))
                    .text_size(11.5)
                    .text_color(p.text_secondary);
            });
    });

    ui.row().w_fill().gap(8).children(|ui| {
        ui.column()
            .w(280)
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .items_center()
            .children(|ui| {
                ui.text(tr(lang, "tilt_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);
                ui.canvas(210, 170).paint(|painter| {
                    let (w, h) = painter.size();
                    let cx = w * 0.5;
                    let cy = h * 0.5;
                    let r = w.min(h) * 0.42;

                    painter.rounded(
                        Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
                        r,
                        p.surface_inset,
                    );
                    painter.circle((cx, cy), r, 1.5, p.border_strong);
                    painter.circle((cx, cy), r * 0.5, 1.0, p.border);
                    painter.line((cx - r, cy), (cx + r, cy), 1.0, p.border);
                    painter.line((cx, cy - r), (cx, cy + r), 1.0, p.border);

                    let nx = ax_g.clamp(-1.0, 1.0);
                    let nz = az_g.clamp(-1.0, 1.0);
                    let bx = cx - nx * (r - 12.0);
                    let by = cy + nz * (r - 12.0);
                    painter.rounded(Rect::new(bx - 9.0, by - 9.0, 18.0, 18.0), 9.0, p.accent);
                });
            });

        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .children(|ui| {
                ui.text(tr(lang, "counters_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);
                ui.row().w_fill().gap(10).children(|ui| {
                    stat_tile(
                        ui,
                        tr(lang, "counter_timestamp"),
                        &format!("{}", state.controller.timestamp),
                        p,
                    );
                    stat_tile(
                        ui,
                        tr(lang, "counter_frame"),
                        &format!("{}", state.controller.frame_counter),
                        p,
                    );
                });
                ui.row().w_fill().gap(10).children(|ui| {
                    stat_tile(
                        ui,
                        tr(lang, "counter_touch"),
                        &format!(
                            "{} (seq {})",
                            state.controller.touchpad.packet_count,
                            state.controller.touchpad.packet_counter
                        ),
                        p,
                    );
                    stat_tile(
                        ui,
                        tr(lang, "counter_crc"),
                        &format!("{}", state.crc_errors),
                        p,
                    );
                });
            });
    });
}

fn axis_bar(ui: &mut Ui<'_>, label: &str, value: i16, max_abs: f32, color: Color, p: &AppPalette) {
    let norm = (f32::from(value) / max_abs).clamp(-1.0, 1.0);
    ui.column().w_fill().gap(4).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text(label).text_size(12.0).text_color(p.text_secondary);
                ui.text(format!("{value:+}"))
                    .text_size(12.0)
                    .font_bold()
                    .text_color(p.text_primary);
            });
        ui.canvas(Sizing::Grow(1.0), 12).paint(|painter| {
            let (w, h) = painter.size();
            let mid = w * 0.5;
            painter.rounded(Rect::new(0.0, 0.0, w, h), 6.0, p.surface_inset);
            painter.line((mid, 0.0), (mid, h), 1.0, p.border_strong);
            if norm >= 0.0 {
                painter.rounded(Rect::new(mid, 0.0, mid * norm, h), 6.0, color);
            } else {
                let bw = mid * (-norm);
                painter.rounded(Rect::new(mid - bw, 0.0, bw, h), 6.0, color);
            }
        });
    });
}

fn stat_tile(ui: &mut Ui<'_>, label: &str, value: &str, p: &AppPalette) {
    ui.column()
        .w_fill()
        .bg(p.surface_inset)
        .border(1, p.border)
        .rounded(RADIUS_ROW)
        .px(12)
        .py(10)
        .gap(3)
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(p.text_dim);
            ui.text(value)
                .text_size(16.0)
                .font_bold()
                .text_color(p.text_primary);
        });
}
