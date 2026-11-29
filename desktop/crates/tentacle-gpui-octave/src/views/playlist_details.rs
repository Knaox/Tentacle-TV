//! « Modifier les détails » d'une playlist — `playlists/PlaylistDetailsDialog.tsx` : sur la modale du kit
//! (460 de large), le titre (`oc-heading text-lg`), « Nom » (200 caractères au plus, « Donnez un nom à la
//! playlist. » s'il est vide), puis la description si le serveur sait la garder (`octave.playlistManage`,
//! 1 000 caractères, compteur à droite) ; « Annuler » et « Enregistrer » calés à droite. Entrée enregistre,
//! Échap annule ; seul ce qui a changé part au serveur (`details_change`).

use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{
    Button, ButtonVariant, Field, InputEvent, InputState, TextArea, TextAreaState, modal,
};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650, WEIGHT_SEMIBOLD};

use crate::data::models::Playlist;
use crate::data::playlist_manage::{self, DESCRIPTION_MAX, NAME_MAX, details_change};

pub struct PlaylistDetails {
    playlist: Playlist,
    name: Entity<InputState>,
    description: Entity<TextAreaState>,
    with_description: bool,
    saving: bool,
    /// Le champ prend le focus au premier rendu (`autoFocus`) : la modale prend le sien à l'ouverture.
    focus_pending: bool,
    _enter: Subscription,
    _edits: [Subscription; 2],
}

/// Ouvre la boîte pour cette playlist (sa description : celle que la page connaît).
pub fn open(playlist: Playlist, cx: &mut App) {
    modal::open(cx, 460.0, move |window, cx| {
        cx.new(|cx| PlaylistDetails::new(playlist, window, cx)).into()
    });
}

impl PlaylistDetails {
    fn new(playlist: Playlist, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let with_description = tentacle_gpui_kit::cards::shared::feature_available(cx, "octave.playlistManage");
        let name = cx.new(|cx| InputState::new(window, cx).default_value(playlist.name.clone()));
        let before = playlist.description.clone().unwrap_or_default();
        let description = cx.new(|cx| {
            TextAreaState::new(window, cx)
                .placeholder(t!("music:playlistManage.descriptionPlaceholder"))
                .default_value(before)
                .auto_grow(4, 8)
        });
        let enter = cx.subscribe(&name, |view, _, event: &InputEvent, cx| {
            if let InputEvent::PressEnter { .. } = event {
                view.submit(cx);
            }
        });
        let edits = [
            cx.observe(&name, |_, _, cx| cx.notify()),
            cx.observe(&description, |_, _, cx| cx.notify()),
        ];
        Self {
            playlist,
            name,
            description,
            with_description,
            saving: false,
            focus_pending: true,
            _enter: enter,
            _edits: edits,
        }
    }

    fn texts(&self, cx: &App) -> (String, String) {
        let name: String = self.name.read(cx).value().chars().take(NAME_MAX).collect();
        let description: String = self
            .description
            .read(cx)
            .value()
            .chars()
            .take(DESCRIPTION_MAX)
            .collect();
        (name, description)
    }

    fn change(&self, cx: &App) -> Option<(Option<String>, Option<String>)> {
        let (name, description) = self.texts(cx);
        let before = self.playlist.description.clone().unwrap_or_default();
        details_change(
            (&self.playlist.name, &before),
            (&name, &description),
            self.with_description,
        )
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let Some(change) = self.change(cx).filter(|_| !self.saving) else {
            return;
        };
        self.saving = true;
        cx.notify();
        let me = cx.weak_entity();
        playlist_manage::save_details(
            self.playlist.jellyfin_id.clone(),
            change,
            move |done, cx| {
                if done {
                    modal::close(cx);
                } else {
                    let _ = me.update(cx, |view, cx| {
                        view.saving = false;
                        cx.notify();
                    });
                }
            },
            cx,
        );
    }
}

fn label(text: String) -> gpui::Div {
    let p = theme::palette();
    div()
        .text_size(px(13.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .child(text)
}

impl Render for PlaylistDetails {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) {
            self.name.update(cx, |state, cx| state.focus(window, cx));
        }
        let p = theme::palette();
        let (name, description) = self.texts(cx);
        let empty = name.trim().is_empty();
        let ready = self.change(cx).is_some() && !self.saving;
        let save = Button::new("octave-details-save", t!("music:playlistManage.save"))
            .variant(ButtonVariant::Solid)
            .disabled(!ready)
            .on_click(cx.listener(|view, _, _, cx| view.submit(cx)));
        let cancel = Button::new("octave-details-cancel", t!("music:playlistManage.cancel"))
            .variant(ButtonVariant::Soft)
            .disabled(self.saving)
            .on_click(|_, _, cx| modal::close(cx));
        div()
            .p(px(24.0))
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .font_weight(WEIGHT_650)
                    .text_size(px(18.0))
                    .line_height(px(28.0))
                    .text_color(p.text_primary)
                    .child(t!("music:playlistManage.detailsTitle")),
            )
            .child(label(t!("music:playlistManage.nameLabel")).mt(px(20.0)))
            .child(div().mt(px(6.0)).child(Field::new(&self.name).invalid(empty)))
            .when(empty, |form| {
                form.child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(13.0))
                        .text_color(p.status_error_fg)
                        .child(t!("music:playlistManage.nameRequired")),
                )
            })
            .when(self.with_description, |form| {
                form.child(
                    div()
                        .mt(px(16.0))
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .child(label(t!("music:playlistManage.descriptionLabel")))
                        .child(div().text_xs().text_color(p.text_quaternary).child(t!(
                            "music:playlistManage.descriptionCount",
                            count = description.chars().count(),
                            max = DESCRIPTION_MAX
                        ))),
                )
                .child(div().mt(px(6.0)).child(TextArea::new(&self.description)))
            })
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(cancel)
                    .child(save),
            )
    }
}
