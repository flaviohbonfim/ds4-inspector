use cpui::{CursorIcon, IconName, Tone, Ui};
use ds4_core::ConnectionStatus;

use crate::brand::app_icon;
use crate::i18n::{Language, backend_short_label, battery_status_label, conn_label, tr};
use crate::state::{ActiveTab, UiState};
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_PILL};

pub struct HeaderActions {
    pub reconnect: bool,
    pub toggle_theme: bool,
}

/// Custom frameless title bar matching the app's island style, draggable, with only a close button.
pub fn render_title_bar(ui: &mut Ui<'_>, lang: Language, p: &AppPalette) -> bool {
    let mut close_clicked = false;

    ui.row()
        .w_fill()
        .h(34)
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .px(12)
        .items_center()
        .justify_between()
        .drag_window()
        .children(|ui| {
            ui.row().items_center().gap(8).children(|ui| {
                if let Some(icon) = app_icon() {
                    ui.image(icon).size(18, 18);
                }
                ui.text(tr(lang, "app_title"))
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(p.text_secondary);
            });

            let ((), close_resp) = ui
                .row()
                .size(24, 24)
                .rounded(RADIUS_PILL)
                .bg(p.surface_elevated)
                .border(1, p.border)
                .items_center()
                .justify_center()
                .hover(|s| s.bg(p.danger).border(1, p.danger))
                .children_with_response(|ui| {
                    ui.icon(IconName::Close)
                        .size(12)
                        .text_color(p.text_secondary);
                });
            if close_resp.hovered() {
                ui.set_cursor(CursorIcon::Pointer);
            }
            if close_resp.clicked() {
                close_clicked = true;
            }
        });

    close_clicked
}

pub fn render_header(ui: &mut Ui<'_>, state: &mut UiState, p: &AppPalette) -> HeaderActions {
    let mut actions = HeaderActions {
        reconnect: false,
        toggle_theme: false,
    };
    let lang = state.lang();

    let (status_color, status_text) = match &state.status {
        ConnectionStatus::Connected => (p.success, tr(lang, "status_connected")),
        ConnectionStatus::Searching => (p.warning, tr(lang, "status_searching")),
        ConnectionStatus::Disconnected { .. } => (p.danger, tr(lang, "status_disconnected")),
        ConnectionStatus::Error { .. } => (p.danger, tr(lang, "status_no_connection")),
    };

    let title = state
        .device_info
        .as_ref()
        .map(|d| d.model_name.as_str())
        .unwrap_or("DualShock 4");

    ui.column()
        .w_fill()
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .px(16)
        .py(12)
        .gap(12)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(12)
                .children(|ui| {
                    ui.row().items_center().gap(10).children(|ui| {
                        ui.row()
                            .size(10, 10)
                            .rounded(RADIUS_PILL)
                            .bg(status_color)
                            .children(|_| {});

                        ui.column().gap(1).children(|ui| {
                            ui.row().items_center().gap(8).children(|ui| {
                                ui.text(title)
                                    .text_size(16.0)
                                    .font_bold()
                                    .text_color(p.text_primary);
                                ui.badge(status_text).tone(match &state.status {
                                    ConnectionStatus::Connected => Tone::Success,
                                    ConnectionStatus::Searching => Tone::Warning,
                                    _ => Tone::Danger,
                                });
                            });

                            if let Some(info) = &state.device_info {
                                let subtitle = format!(
                                    "{} · {:04X}:{:04X} · {}",
                                    conn_label(lang, info.connection_type),
                                    info.vendor_id,
                                    info.product_id,
                                    info.backend
                                        .map(|b| backend_short_label(lang, b))
                                        .unwrap_or("—")
                                );
                                ui.text(subtitle)
                                    .text_size(11.5)
                                    .text_color(p.text_secondary);
                            } else {
                                ui.text(tr(lang, "header_connect_hint"))
                                    .text_size(11.5)
                                    .text_color(p.text_dim);
                            }
                        });
                    });

                    ui.row().items_center().gap(8).children(|ui| {
                        if state.has_input {
                            let bat = state.controller.battery;
                            let pct = bat.percentage();
                            let (bg, fg) = if bat.cable_connected && !bat.is_charge_error() {
                                (p.success_soft, p.success)
                            } else if bat.is_low() || bat.is_charge_error() {
                                (p.danger_soft, p.danger)
                            } else {
                                (p.surface_elevated, p.text_primary)
                            };
                            let label = if bat.cable_connected && !bat.is_charge_error() {
                                format!("⚡ {pct}% · {}", battery_status_label(lang, bat))
                            } else {
                                format!("{pct}% · {}", battery_status_label(lang, bat))
                            };
                            ui.row()
                                .bg(bg)
                                .border(1, fg.alpha(0.35))
                                .rounded(RADIUS_PILL)
                                .px(10)
                                .py(4)
                                .items_center()
                                .children(|ui| {
                                    ui.text(label)
                                        .text_size(12.0)
                                        .font_bold()
                                        .text_color(fg);
                                });
                        }

                        if ui
                            .button(tr(lang, "header_reconnect"))
                            .outline()
                            .small()
                            .clicked()
                        {
                            actions.reconnect = true;
                        }

                        let dark = state.settings.dark_mode;
                        let theme_icon = if dark { IconName::Sun } else { IconName::Moon };
                        if ui
                            .button(if dark {
                                tr(lang, "theme_light")
                            } else {
                                tr(lang, "theme_dark")
                            })
                            .icon(theme_icon)
                            .ghost()
                            .small()
                            .clicked()
                        {
                            actions.toggle_theme = true;
                        }
                    });
                });

            ui.segmented(&mut state.active_tab).children(|seg| {
                seg.item(ActiveTab::Overview, tr(lang, "tab_overview"));
                seg.item(ActiveTab::Sensors, tr(lang, "tab_sensors"));
                seg.item(ActiveTab::Tests, tr(lang, "tab_tests"));
                seg.item(ActiveTab::Device, tr(lang, "tab_device"));
                seg.item(ActiveTab::Settings, tr(lang, "tab_settings"));
            });
        });

    actions
}
