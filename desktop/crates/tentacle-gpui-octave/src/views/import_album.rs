//! « Un album » de l'import — `into/ImportAlbumPane.tsx` : on cherche dans la bibliothèque, on choisit, et TOUS ses
//! titres entrent dans la playlist, dans l'ordre de l'album (`data/import_into.rs`). Sans frappe : les albums
//! ajoutés récemment. Une rangée de 56 au moins : la pochette (44), le titre, puis « artistes · année · N titres » ;
//! choisie, le fond de survol et la coche. « Vos imports » (les sorties d'une extension) n'est pas porté.

use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, SearchField, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{engine, i18n, t};

use super::import_playlist::ImportPlaylist;
use super::import_playlist_parts::{buttons, heading, line};
use crate::components::artwork::Artwork;
use crate::data::import_into::{self, Target};
use crate::data::models::Album;
use crate::data::music;

impl ImportPlaylist {
    /// Sans frappe, les albums ajoutés récemment ; sinon, ceux de la recherche (20 au plus).
    pub(super) fn search_albums(&mut self, cx: &mut Context<Self>) {
        let query = self.album_query.read(cx).value().trim().to_owned();
        self.album_serial += 1;
        let serial = self.album_serial;
        self.album_searching = true;
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let albums = if query.is_empty() {
                music::home(client)
                    .await
                    .map(|home| home.recently_added.into_iter().take(12).collect())
            } else {
                music::search(client, query, 20).await.map(|found| found.albums)
            };
            view.update(cx, |view, cx| {
                if view.album_serial == serial {
                    view.album_searching = false;
                    view.albums = albums.unwrap_or_default();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn start_album(&mut self, cx: &mut Context<Self>) {
        let Some(album) = self.chosen.clone() else { return };
        let target = match &self.target {
            Some((playlist_id, name)) => Target::Existing {
                playlist_id: playlist_id.clone(),
                name: name.clone(),
            },
            None => Target::New {
                fallback: t!("musicImport:defaultName", date = today()),
            },
        };
        import_into::import_album(album, target, cx);
        cx.notify();
    }

    fn album_row(&self, album: &Album, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let oc = crate::theme::palette();
        let selected = self.chosen.as_ref().is_some_and(|chosen| chosen.key == album.key);
        let artists: Vec<&str> = album.artists.iter().map(|artist| artist.name.as_str()).collect();
        let mut meta: Vec<String> = Vec::new();
        if !artists.is_empty() {
            meta.push(artists.join(", "));
        }
        if let Some(year) = album.year.filter(|year| *year > 0.0) {
            meta.push(format!("{year}"));
        }
        if let Some(count) = album.track_count.filter(|count| *count > 0.0) {
            meta.push(t!("musicImport:albumTracks", count = count as i64));
        }
        let picked = album.clone();
        div()
            .id(SharedString::from(format!("octave-import-album-{}", album.key)))
            .flex()
            .min_h(px(56.0))
            .w_full()
            .items_center()
            .gap_3()
            .rounded(px(10.0))
            .px_2()
            .py(px(6.0))
            .cursor_pointer()
            .when(selected, |row| row.bg(oc.hover))
            .hover(move |style| style.bg(oc.hover))
            .child(
                Artwork::new(
                    SharedString::from(format!("octave-import-art-{}", album.key)),
                    album.artwork_url.as_deref(),
                    px(44.0),
                )
                .thumb()
                .label(album.title.clone())
                .render(cx),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_sm()
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(album.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .text_color(p.text_tertiary)
                            .child(meta.join(" · ")),
                    ),
            )
            .when(selected, |row| row.child(icon(Icon::Check, px(16.0), oc.accent)))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.chosen = Some(picked.clone());
                cx.notify();
            }))
            .into_any_element()
    }

    /// Le volet entier, sous le titre et les onglets.
    pub(super) fn album_pane(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = theme::palette();
        let searching = !self.album_query.read(cx).value().trim().is_empty();
        let rows: Vec<AnyElement> = self.albums.iter().map(|album| self.album_row(album, cx)).collect();
        let none = searching && !self.album_searching && rows.is_empty();
        let into = self.target.is_some();
        let title = match &self.target {
            Some((_, name)) => t!("musicImport:intoTitle", name = name.clone()),
            None => t!("musicImport:title"),
        };
        let mut out = vec![heading(title)];
        out.extend(self.tabs(cx));
        out.extend([
            div()
                .mt_4()
                .child(line(t!("musicImport:albumIntro"), p.text_secondary))
                .into_any_element(),
            div()
                .mt_4()
                .child(SearchField::new(&self.album_query).busy(self.album_searching))
                .into_any_element(),
            div()
                .id("octave-import-albums")
                .mt_4()
                .max_h(px(320.0))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1()
                .when(!searching && !rows.is_empty(), |list| {
                    list.child(
                        div()
                            .px_2()
                            .pb_1()
                            .text_xs()
                            .text_color(p.text_tertiary)
                            .child(t!("musicImport:albumRecent").to_uppercase()),
                    )
                })
                .children(rows)
                .when(none, |list| {
                    list.child(
                        div()
                            .px_2()
                            .py_6()
                            .text_center()
                            .text_sm()
                            .text_color(p.text_tertiary)
                            .child(t!("musicImport:albumNone")),
                    )
                })
                .into_any_element(),
            buttons(vec![
                Button::new("octave-import-album-cancel", t!("musicImport:cancel"))
                    .variant(ButtonVariant::Ghost)
                    .on_click(|_, _, cx| modal::close(cx))
                    .into_any_element(),
                Button::new(
                    "octave-import-album-start",
                    t!(if into {
                        "musicImport:albumStartInto"
                    } else {
                        "musicImport:albumStart"
                    }),
                )
                .variant(ButtonVariant::Solid)
                .disabled(self.chosen.is_none() || import_into::busy(cx))
                .on_click(cx.listener(|view, _, _, cx| view.start_album(cx)))
                .into_any_element(),
            ]),
        ]);
        out
    }
}

/// Le jour, en mots (`Intl.DateTimeFormat` : « 24 novembre », « November 24 ») — en temps universel : le bureau n'a
/// pas de fuseau. Seulement pour un album sans titre (le nom de repli d'une playlist neuve).
fn today() -> String {
    const FR: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() / 86_400) as i64;
    // Le calendrier civil depuis un compte de jours (H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as usize;
    match i18n::current_lang() {
        i18n::Lang::Fr => format!("{day} {}", FR[month - 1]),
        i18n::Lang::En => format!("{} {day}", EN[month - 1]),
    }
}
