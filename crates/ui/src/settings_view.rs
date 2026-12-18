use cpui::{Tone, Ui};

use crate::i18n::{Language, tr, tr_fmt};
use crate::notifications::send_notification_sync;
use crate::settings::AppSettings;
use crate::state::UiState;
use crate::theme::{AppPalette, RADIUS_CARD, RADIUS_ROW};

pub fn render_settings(ui: &mut Ui<'_>, state: &mut UiState, p: &AppPalette) {
    let lang = state.settings.language;
    let prev_lang = state.settings.language;
    let prev_dark = state.settings.dark_mode;
    let prev_notify = state.settings.notify_full_charge;
    let prev_lvl10 = state.settings.notify_at_level_10;

    let mut test_clicked = false;

    ui.row().w_fill().gap(8).children(|ui| {
        // General card: Language & Appearance
        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(14)
            .children(|ui| {
                ui.text(tr(lang, "settings_general_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                ui.column().w_fill().gap(6).children(|ui| {
                    ui.text(tr(lang, "settings_language_label"))
                        .text_size(13.0)
                        .font_semibold()
                        .text_color(p.text_primary);
                    ui.text(tr(lang, "settings_language_desc"))
                        .text_size(11.5)
                        .text_color(p.text_secondary);
                    ui.segmented(&mut state.settings.language).children(|seg| {
                        seg.item(Language::En, Language::En.label());
                        seg.item(Language::PtBr, Language::PtBr.label());
                        seg.item(Language::Es, Language::Es.label());
                    });
                });

                ui.column().w_fill().gap(6).children(|ui| {
                    ui.text(tr(lang, "settings_appearance_label"))
                        .text_size(13.0)
                        .font_semibold()
                        .text_color(p.text_primary);
                    ui.text(tr(lang, "settings_appearance_desc"))
                        .text_size(11.5)
                        .text_color(p.text_secondary);
                    ui.segmented(&mut state.settings.dark_mode).children(|seg| {
                        seg.item(true, tr(lang, "theme_dark"));
                        seg.item(false, tr(lang, "theme_light"));
                    });
                });
            });

        // Notifications card
        ui.column()
            .w_fill()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(RADIUS_CARD)
            .p(16)
            .gap(14)
            .children(|ui| {
                ui.text(tr(lang, "settings_notifications_section"))
                    .text_size(11.0)
                    .font_bold()
                    .text_color(p.text_dim);

                ui.column().w_fill().gap(4).children(|ui| {
                    ui.switch(
                        &mut state.settings.notify_full_charge,
                        tr(lang, "settings_notify_full_label"),
                    );
                    ui.text(tr(lang, "settings_notify_full_desc"))
                        .text_size(11.5)
                        .text_color(p.text_secondary);
                });

                ui.column().w_fill().gap(4).children(|ui| {
                    ui.switch(
                        &mut state.settings.notify_at_level_10,
                        tr(lang, "settings_notify_level10_label"),
                    );
                    ui.text(tr(lang, "settings_notify_level10_desc"))
                        .text_size(11.5)
                        .text_color(p.text_secondary);
                });

                ui.row().gap(8).items_center().children(|ui| {
                    if ui
                        .button(tr(lang, "settings_notify_test_btn"))
                        .outline()
                        .small()
                        .clicked()
                    {
                        test_clicked = true;
                    }
                });

                if let Some((ok, msg)) = &state.notification_feedback {
                    ui.alert(msg)
                        .tone(if *ok { Tone::Success } else { Tone::Danger });
                }
            });
    });

    // Storage & future settings info card
    ui.column()
        .w_fill()
        .bg(p.surface)
        .border(1, p.border)
        .rounded(RADIUS_CARD)
        .p(16)
        .gap(8)
        .children(|ui| {
            ui.text(tr(lang, "settings_storage_section"))
                .text_size(11.0)
                .font_bold()
                .text_color(p.text_dim);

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
                    ui.text(tr(lang, "settings_config_path"))
                        .text_size(12.0)
                        .text_color(p.text_secondary);
                    ui.text(AppSettings::config_path().display().to_string())
                        .text_size(11.5)
                        .mono()
                        .text_color(p.text_primary);
                });

            ui.text(tr(lang, "settings_upcoming"))
                .text_size(11.5)
                .text_color(p.text_dim);
        });

    if test_clicked {
        let title = tr(state.settings.language, "settings_notify_test_title");
        let body = tr(state.settings.language, "settings_notify_test_body");
        match send_notification_sync(title, body) {
            Ok(()) => {
                state.notification_feedback = Some((
                    true,
                    tr(state.settings.language, "settings_notify_test_sent").to_string(),
                ));
            }
            Err(err) => {
                state.notification_feedback = Some((
                    false,
                    tr_fmt(
                        state.settings.language,
                        "settings_notify_test_err",
                        &[("err", err)],
                    ),
                ));
            }
        }
    }

    if state.settings.dark_mode != prev_dark {
        state.appearance_dirty = true;
    }

    if state.settings.language != prev_lang
        || state.settings.dark_mode != prev_dark
        || state.settings.notify_full_charge != prev_notify
        || state.settings.notify_at_level_10 != prev_lvl10
    {
        state.settings.save();
    }
}
