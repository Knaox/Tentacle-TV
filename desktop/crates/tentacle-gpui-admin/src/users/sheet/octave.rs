//! La rubrique « Musique · Octave » de la fiche des droits (`OctaveRightsGroup.tsx`,
//! `OctaveAccessRight.tsx`, serveur `octave.rights`), après la Famille : « Accès à Octave » (droit
//! Tentacle), puis, dits à la façon d'Octave, les droits JELLYFIN qui touchent la musique — ses
//! bibliothèques, le hors ligne, la conversion du son —, écrits dans les MÊMES champs que les
//! rubriques d'origine (même écriture, même état relu). Le débit à distance et la lecture se lisent
//! ici, se règlent dans « Lecture ».
use gpui::{Context, Div, ParentElement, Styled, div, px};
use serde_json::{Value, json};
use tentacle_client::{AdminUserSheet, user_octave_rights as rules};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::UserSheet;
use super::bodies::{body, flag};
use super::extras::{Extra, Kind};
use super::rows::{labelled, note, quiet, toggle_row};

/// Un nombre comme JavaScript l'écrit (`2.5`, `8`).
fn shown(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

impl UserSheet {
    fn octave_access(&self) -> Option<bool> {
        self.octave.dto().and_then(|dto| dto["access"].as_bool())
    }

    pub(super) fn octave_summary(&self, rights: &Value, view: &AdminUserSheet) -> String {
        let music = rules::music_libraries(&view.libraries);
        rules::octave_summary(self.octave_access(), rights, &music)
            .into_iter()
            .map(|part| {
                let values: Vec<(&str, String)> = part
                    .values
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.clone()))
                    .collect();
                i18n::tr_with(&format!("userRights:{}", part.key), &values)
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub(super) fn octave_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let music = rules::music_libraries(&view.libraries);
        let mut out = body()
            .child(quiet(t!("userRights:octave.hint")))
            .child(self.octave_access_right(cx));
        if !flag(rights, "enableMediaPlayback") {
            out = out.child(note(Icon::Warning, t!("userRights:octave.playbackOff"), true));
        }
        out = if music.is_empty() {
            out.child(note(Icon::Info, t!("userRights:octave.noMusicLibrary"), false))
        } else if flag(rights, "enableAllFolders") {
            out.child(note(Icon::Info, t!("userRights:octave.allLibraries"), false))
        } else {
            let items = music
                .iter()
                .map(|library| (library.id.clone(), library.name.clone(), None))
                .collect();
            let words = (
                t!("userRights:octave.libraries.label"),
                t!("userRights:octave.libraries.hint"),
                t!("userRights:octave.noMusicLibrary"),
            );
            out.child(self.folder_list("octave", "enabledFolders", words, items, false, rights, cx))
        };
        let offline = Some((
            t!("userRights:octave.offline.label"),
            t!("userRights:octave.offline.hint"),
        ));
        let convert = Some((
            t!("userRights:octave.convert.label"),
            t!("userRights:octave.convert.hint"),
        ));
        let bitrate = match rules::bitrate_mbps(rights["remoteClientBitrateLimit"].as_f64().unwrap_or(0.0)) {
            Some(mbps) => t!("userRights:octave.bitrate", mbps = shown(mbps)),
            None => t!("userRights:octave.bitrateNone"),
        };
        out.child(self.toggle_right("octave", "enableContentDownloading", rights, view, offline, cx))
            .child(self.toggle_right("octave", "enableAudioPlaybackTranscoding", rights, view, convert, cx))
            .child(note(Icon::Info, bitrate, false))
    }

    /// « Accès à Octave » — la même rangée qu'un droit Jellyfin ; un refus est dit dessous.
    fn octave_access_right(&self, cx: &mut Context<Self>) -> Div {
        let label = t!("userRights:octave.access.label");
        let Some(on) = self.octave_access() else {
            let failed = matches!(self.octave, Extra::Failed);
            let line = labelled(
                label,
                t!(if failed {
                    "userRights:octave.access.loadError"
                } else {
                    "userRights:octave.access.loading"
                }),
            )
            .min_w_0()
            .flex_1();
            return div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(line)
                .children(failed.then(|| {
                    Button::new("right-octave-retry", t!("userRights:retry"))
                        .variant(ButtonVariant::Soft)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.read_extra(Kind::Octave, cx)))
                }));
        };
        toggle_row(
            "right-octave-access",
            label,
            t!(if on {
                "userRights:octave.access.hint"
            } else {
                "userRights:octave.access.hintOff"
            }),
            on,
            self.octave.pending(),
            self.octave
                .failed("access")
                .then(|| t!("userRights:octave.access.saveError")),
            cx.listener(move |sheet, _, _, cx| sheet.write_extra(Kind::Octave, "access", json!(!on), cx)),
        )
    }
}
