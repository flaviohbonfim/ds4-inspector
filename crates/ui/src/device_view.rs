use cpui::{Scrollbar, Ui};

use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_ROW};

pub fn render_device_view(ui: &mut Ui<'_>, state: &UiState, p: &AppPalette) {
    ui.row().w_fill().h_fill().gap(8).children(|ui| {
        // Metadata card
        ui.column()
            .w(420)
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .children(|ui| {
                ui.text("INFORMAÇÕES DO DISPOSITIVO")
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                if let Some(info) = &state.device_info {
                    info_row(ui, "Modelo", &info.model_name, p);
                    info_row(ui, "Produto", &info.product, p);
                    info_row(ui, "Fabricante", &info.manufacturer, p);
                    info_row(ui, "Vendor ID", &format!("0x{:04X}", info.vendor_id), p);
                    info_row(ui, "Product ID", &format!("0x{:04X}", info.product_id), p);
                    info_row(
                        ui,
                        "Versão / Firmware",
                        &format!("0x{:04X}", info.version_number),
                        p,
                    );
                    info_row(
                        ui,
                        "Serial / MAC",
                        if info.serial.is_empty() {
                            "—"
                        } else {
                            &info.serial
                        },
                        p,
                    );
                    info_row(ui, "Conexão", info.connection_type.label(), p);
                    info_row(ui, "Transporte", &info.transport, p);
                    info_row(
                        ui,
                        "Backend ativo",
                        info.backend.map(|b| b.label()).unwrap_or("—"),
                        p,
                    );
                } else {
                    ui.text("Nenhum dispositivo conectado no momento.")
                        .text_size(12.5)
                        .text_color(p.text_secondary);
                }
            });

        // Connection / activity log card
        ui.column()
            .w_fill()
            .h_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(10)
            .children(|ui| {
                ui.text("LOG DE CONEXÃO & TESTES")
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
                            ui.text("Sem eventos registrados ainda.")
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
