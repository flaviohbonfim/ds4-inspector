use cpui::{Scrollbar, Ui};

use crate::i18n::{backend_long_label, conn_label, tr};
use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_ROW};

pub fn render_device_view(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    let lang = state.lang();
    ui.row().w_fill().h_fill().gap(8).children(|ui| {
        ui.column()
            .w(420)
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .children(|ui| {
                ui.text(tr(lang, "device_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                if let Some(info) = &state.device_info {
                    info_row(ui, tr(lang, "device_model"), &info.model_name, p);
                    info_row(ui, tr(lang, "device_product"), &info.product, p);
                    info_row(ui, tr(lang, "device_manufacturer"), &info.manufacturer, p);
                    info_row(
                        ui,
                        tr(lang, "device_vid"),
                        &format!("0x{:04X}", info.vendor_id),
                        p,
                    );
                    info_row(
                        ui,
                        tr(lang, "device_pid"),
                        &format!("0x{:04X}", info.product_id),
                        p,
                    );
                    info_row(
                        ui,
                        tr(lang, "device_version"),
                        &format!("0x{:04X}", info.version_number),
                        p,
                    );
                    info_row(
                        ui,
                        tr(lang, "device_serial"),
                        if info.serial.is_empty() {
                            "—"
                        } else {
                            &info.serial
                        },
                        p,
                    );
                    info_row(
                        ui,
                        tr(lang, "device_connection"),
                        conn_label(lang, info.connection_type),
                        p,
                    );
                    info_row(ui, tr(lang, "device_transport"), &info.transport, p);
                    info_row(
                        ui,
                        tr(lang, "device_backend"),
                        info.backend
                            .map(|b| backend_long_label(lang, b))
                            .unwrap_or("—"),
                        p,
                    );
                } else {
                    ui.text(tr(lang, "device_none"))
                        .text_size(12.5)
                        .text_color(p.text_secondary);
                }
            });

        ui.column()
            .w_fill()
            .h_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .children(|ui| {
                ui.text(tr(lang, "log_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                ui.scroll()
                    .w_fill()
                    .h_fill()
                    .scrollbar(Scrollbar::Auto)
                    .gap(4)
                    .children(|ui| {
                        if state.logs.is_empty() {
                            ui.text(tr(lang, "log_empty"))
                                .text_size(12.0)
                                .text_color(p.text_dim);
                        } else {
                            for line in state.logs.iter().rev() {
                                ui.row()
                                    .w_fill()
                                    .bg(p.surface_inset)
                                    .border(1, p.border)
                                    .rounded(RADIUS_ROW)
                                    .px(10)
                                    .py(6)
                                    .children(|ui| {
                                        ui.text(line)
                                            .text_size(11.5)
                                            .text_color(p.text_secondary);
                                    });
                            }
                        }
                    });
            });
    });
}

fn info_row(ui: &mut Ui<'_>, label: &str, value: &str, p: &AppPalette) {
    ui.row()
        .w_fill()
        .bg(p.surface_inset)
        .border(1, p.border)
        .rounded(RADIUS_ROW)
        .px(12)
        .py(8)
        .items_center()
        .justify_between()
        .gap(12)
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(p.text_secondary);
            ui.text(value)
                .text_size(12.0)
                .font_bold()
                .text_color(p.text_primary);
        });
}
