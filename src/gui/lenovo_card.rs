//! The "Lenovo style keys" card of the Keys tab.

use eframe::egui::{self, Button, Color32, RichText, Ui, Vec2};

use crate::i18n::t;
use crate::lenovo::{self, Preset};
use crate::{accent, card, mic_key_error_text, App, ERR, OK, WARN};

/// What a target does, in words; anything else is shown as written.
fn describe(target: &str) -> String {
    let words = match target {
        "mute" => t("Mute", "Muto"),
        "vol-" => t("Volume −", "Volume −"),
        "vol+" => t("Volume +", "Volume +"),
        "win+alt+k" => t("Mute microphone (only in a call)", "Muta microfono (solo in chiamata)"),
        "f20" => t("Mute microphone (with the app open)", "Disattiva il microfono (con l'app aperta)"),
        "bright-" => t("Screen brightness −", "Luminosità schermo −"),
        "bright+" => t("Screen brightness +", "Luminosità schermo +"),
        "win+p" => t("Switch display / project", "Cambia schermo / proietta"),
        "play" => t("Play/pause", "Play/pausa"),
        "win+shift+s" => t("Screen snip", "Cattura una porzione di schermo"),
        "calc" => t("Calculator", "Calcolatrice"),
        "prev" => t("Previous track", "Brano precedente"),
        "next" => t("Next track", "Brano successivo"),
        key if lenovo::F_KEYS.contains(&key) => return key.to_uppercase(),
        other => return other.into(),
    };
    words.into()
}

impl App {
    pub(crate) fn lenovo_card(&mut self, ui: &mut Ui) {
        let mut pick = None;
        card(ui, t("Lenovo style keys", "Tasti in stile Lenovo"), |ui| {
            let active = lenovo::active(&self.keymap);
            ui.horizontal(|ui| {
                for preset in Preset::ALL {
                    let label = match preset {
                        Preset::MediaFirst => t("Media keys first", "Prima i tasti multimediali"),
                        Preset::FKeysFirst => t("F1 to F12 first", "Prima F1–F12"),
                    };
                    // Like the lighting effects: a filled button marks the active one.
                    let selected = active == Some(preset);
                    let text = RichText::new(label);
                    let mut button = Button::new(if selected { text.color(Color32::WHITE) } else { text })
                        .min_size(Vec2::new(150.0, 32.0));
                    if selected {
                        button = button.fill(accent(ui));
                    }
                    if ui.add(button).clicked() {
                        pick = Some(preset);
                    }
                }
                ui.add_space(8.0);
                match active {
                    Some(_) => ui.label(RichText::new(t("● active", "● attivo")).color(OK).small()),
                    None => ui.label(
                        RichText::new(t("Neither matches the current map", "Nessuno corrisponde alla mappa attuale"))
                            .weak()
                            .small(),
                    ),
                };
            });
            ui.label(
                RichText::new(t(
                    "Choosing one only changes the map here: send it with \"Send keys and macros\".",
                    "La scelta cambia solo la mappa qui: inviala con \"Invia tasti e macro\".",
                ))
                .weak()
                .small(),
            );
            self.mic_key_notes(ui);
            // Closed by default, so the drawn keyboard stays in view.
            egui::CollapsingHeader::new(t("What each key does", "Cosa fa ogni tasto")).id_salt("lenovo-keys").show(
                ui,
                |ui| {
                    ui.columns(2, |cols| {
                        self.lenovo_list(&mut cols[0], "lenovo-left", &lenovo::F_KEYS[..6], &[]);
                        self.lenovo_list(&mut cols[1], "lenovo-right", &lenovo::F_KEYS[6..], &lenovo::FN_EXTRA);
                    });
                },
            );
        });
        if let Some(preset) = pick {
            preset.apply(&mut self.keymap);
            // The editor below may show the old target of the selected key.
            self.selected = None;
            self.key_error = None;
        }
    }

    /// What can keep F4 from muting the microphone.
    fn mic_key_notes(&self, ui: &mut Ui) {
        if let Some(e) = &self.mic_key_error {
            ui.label(RichText::new(mic_key_error_text(e)).color(ERR).small());
        }
        let note = if !cfg!(windows) {
            t("The app only mutes the microphone on Windows.", "L'app disattiva il microfono solo su Windows.")
        } else if !self.autostart {
            t(
                "For F4 to work after a restart, turn on \"Start with the computer\" in System.",
                "Perché F4 funzioni dopo il riavvio, attiva \"Avvia all'accensione del PC\" in Sistema.",
            )
        } else {
            return;
        };
        ui.label(RichText::new(note).color(WARN).small());
    }

    /// One row per key: what it does alone and with Fn. `fn_only` keys have no "alone" column.
    fn lenovo_list(&self, ui: &mut Ui, id: &str, keys: &[&str], fn_only: &[&str]) {
        // Text rows, not controls: no need for the height of a button.
        ui.spacing_mut().interact_size.y = 16.0;
        egui::Grid::new(id).num_columns(3).spacing([16.0, 2.0]).show(ui, |ui| {
            ui.label("");
            ui.label(RichText::new(t("Alone", "Da solo")).strong().small());
            ui.label(RichText::new(t("With Fn", "Con Fn")).strong().small());
            ui.end_row();
            for key in keys {
                ui.label(RichText::new(key.to_uppercase()).monospace().small());
                let alone = lenovo::target(&self.keymap.normal, key).map_or_else(|| key.to_uppercase(), describe);
                ui.label(RichText::new(alone).small());
                let with_fn = lenovo::target(&self.keymap.fn_layer, key)
                    .map_or_else(|| t("factory", "di fabbrica").to_string(), describe);
                ui.label(RichText::new(with_fn).small());
                ui.end_row();
            }
            for key in fn_only {
                let name = if *key == "pgup" { "PgUp" } else { "PgDn" };
                ui.label(RichText::new(name).monospace().small());
                ui.label(RichText::new("—").weak().small());
                let with_fn = lenovo::target(&self.keymap.fn_layer, key)
                    .map_or_else(|| t("factory", "di fabbrica").to_string(), describe);
                ui.label(RichText::new(with_fn).small());
                ui.end_row();
            }
        });
    }
}
