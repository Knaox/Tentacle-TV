//! Où en est l'import d'un album vers une playlist — `into/ImportIntoStatus.tsx` : l'ajout des titres (et le nom de
//! l'album), puis la fin — « … est prête », ce qui est entré, « Fermer » et « Ouvrir la playlist » — ou l'échec, avec
//! ses mots (`intoFailure.*`), « Fermer » et « Réessayer ». Les onglets de l'import (`into/ImportModeTabs.tsx`) :
//! un contrôle segmenté, seulement s'il y a plus d'une voie.

use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Segmented, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{route, t, theme};

use super::import_playlist::ImportPlaylist;
use super::import_playlist_parts::{buttons, heading, line};
use crate::data::import_into::{self, IntoState, Phase};
use crate::paths;

impl ImportPlaylist {
    /// « Lien ou liste », « Un album » : les voies offertes ; une seule, aucun contrôle.
    pub(super) fn tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modes = self.modes(cx);
        if modes.len() < 2 {
            return None;
        }
        let mut choice = Segmented::new("octave-import-mode").selected(self.shown_mode(cx));
        for mode in modes {
            choice = choice.option(mode, t!(&format!("musicImport:mode.{mode}")));
        }
        let me = cx.entity().downgrade();
        let choice = choice.on_select(move |mode, _, cx| {
            let mode = if mode == "album" { "album" } else { "link" };
            let _ = me.update(cx, |view, cx| {
                view.mode = mode;
                cx.notify();
            });
        });
        Some(div().mt_4().child(choice).into_any_element())
    }

    pub(super) fn album_status(&self, state: &IntoState, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = theme::palette();
        match (state.phase, &state.result) {
            (Phase::Filling, _) => vec![
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon(Icon::CircleNotch, px(24.0), p.text_tertiary))
                    .child(
                        div()
                            .min_w_0()
                            .child(heading(t!("musicImport:filling")))
                            .child(line(state.label.clone(), p.text_tertiary)),
                    )
                    .into_any_element(),
                buttons(vec![
                    Button::new("octave-import-into-hide", t!("musicImport:hide"))
                        .variant(ButtonVariant::Soft)
                        .on_click(|_, _, cx| modal::close(cx))
                        .into_any_element(),
                ]),
            ],
            (Phase::Done, Some(done)) => {
                let playlist = done.playlist_id.clone();
                vec![
                    heading(t!("musicImport:doneTitle", name = done.name.clone())),
                    div()
                        .mt_1()
                        .child(line(
                            t!("musicImport:intoDone", count = done.added, name = done.name.clone()),
                            p.text_secondary,
                        ))
                        .into_any_element(),
                    buttons(vec![
                        Button::new("octave-import-into-close", t!("musicImport:close"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx| {
                                import_into::reset(cx);
                                modal::close(cx);
                            })
                            .into_any_element(),
                        Button::new("octave-import-into-open", t!("musicImport:open"))
                            .variant(ButtonVariant::Solid)
                            .on_click(move |_, _, cx| {
                                import_into::reset(cx);
                                modal::close(cx);
                                route::navigate(paths::playlist(&playlist).as_str(), cx);
                            })
                            .into_any_element(),
                    ]),
                ]
            }
            _ => {
                let failure = state.failure.unwrap_or("failed");
                vec![
                    div()
                        .flex()
                        .items_start()
                        .gap_3()
                        .child(icon(Icon::WarningCircle, px(20.0), p.status_warning_fg))
                        .child(line(t!(&format!("musicImport:intoFailure.{failure}")), p.text_primary))
                        .into_any_element(),
                    buttons(vec![
                        Button::new("octave-import-into-close", t!("musicImport:close"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx| {
                                import_into::reset(cx);
                                modal::close(cx);
                            })
                            .into_any_element(),
                        Button::new("octave-import-into-retry", t!("musicImport:retry"))
                            .variant(ButtonVariant::Solid)
                            .on_click(cx.listener(|_, _, _, cx| {
                                import_into::reset(cx);
                                cx.notify();
                            }))
                            .into_any_element(),
                    ]),
                ]
            }
        }
    }
}
