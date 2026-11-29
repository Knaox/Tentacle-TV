//! La question des DOUBLONS GROUPÉS — « 2 des 11 titres sont déjà dans « X ». » : tout, sans les doublons, ou
//! rien (`openPlaylistChooserForMany`, règle groupée) ; tous doublons : « Les 11 titres sont déjà dans « X ».
//! Les ajouter quand même ? ». Sur la modale du kit (420), comme `ConfirmDialog` : titre, message, boutons
//! calés à droite.

use gpui::{App, AppContext, Context, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

use crate::data::models::Playlist;
use crate::data::playlist_pick;

pub struct DuplicateMany {
    items: Vec<String>,
    fresh: Vec<String>,
    playlist: Playlist,
    position: Option<f64>,
}

/// `items` : tous les titres, dans l'ordre ; `fresh` : ceux qui n'y sont pas encore.
pub fn ask(items: Vec<String>, fresh: Vec<String>, playlist: Playlist, position: Option<f64>, cx: &mut App) {
    modal::open(cx, 540.0, move |_, cx| {
        cx.new(|_| DuplicateMany {
            items,
            fresh,
            playlist,
            position,
        })
        .into()
    });
}

impl Render for DuplicateMany {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let (total, duplicates) = (self.items.len(), self.items.len() - self.fresh.len());
        let name = self.playlist.name.clone();
        let message = if self.fresh.is_empty() {
            t!("music:selection.allDuplicates", count = total, name = name)
        } else {
            t!(
                "music:selection.someDuplicates",
                count = duplicates,
                total = total,
                name = name
            )
        };
        let all = (self.items.clone(), self.playlist.clone(), self.position);
        let some = (self.fresh.clone(), self.playlist.clone(), self.position);
        let cancel = Button::new("octave-dups-cancel", t!("music:playlist.duplicateCancel"))
            .variant(ButtonVariant::Soft)
            .on_click(|_, _, cx| modal::close(cx));
        let everything = Button::new("octave-dups-all", t!("music:playlist.duplicateConfirm"))
            .variant(if self.fresh.is_empty() {
                ButtonVariant::Solid
            } else {
                ButtonVariant::Soft
            })
            .on_click(move |_, _, cx| {
                modal::close(cx);
                playlist_pick::insert_chosen(all.0.clone(), all.1.clone(), all.2, cx);
            });
        let skip = (!self.fresh.is_empty()).then(|| {
            Button::new("octave-dups-skip", t!("music:selection.skipDuplicates"))
                .variant(ButtonVariant::Solid)
                .on_click(move |_, _, cx| {
                    modal::close(cx);
                    playlist_pick::insert_chosen(some.0.clone(), some.1.clone(), some.2, cx);
                })
        });
        div()
            .p(px(24.0))
            .child(
                div()
                    .font_family(theme::FONT_DISPLAY)
                    .text_scale(theme::HEADING_3)
                    .text_color(p.text_primary)
                    .child(t!("music:playlist.duplicateTitle")),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_tertiary)
                    .child(message),
            )
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .child(cancel)
                    .child(everything)
                    .children(skip),
            )
    }
}
