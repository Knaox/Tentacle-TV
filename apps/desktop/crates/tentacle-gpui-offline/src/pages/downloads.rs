//! LA PAGE DES TITRES GARDÉS (`/downloads`) : la place qu'ils prennent en un ruban, puis la liste — les
//! transferts, les films, les séries qui se déplient —, et le mode hors ligne. Le moteur dit tout ; chaque
//! changement de la file la fait relire.
use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use gpui::{AnyElement, Context, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_client::{Event, OfflineEvent, OfflineListEntry, OfflineStatus, kept_order, kept_series};
use tentacle_gpui_kit::components::{TitleSize, panel, title};
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::theme::{self, film};
use tentacle_gpui_kit::{comeback, connectivity, i18n, page, session};

use super::rate::Rates;
use super::{bulk, disk, mode, parts, row, series_row, thumb};
use crate::ask::{self, Gesture, Kept};
use crate::driver;

/// La colonne de la page (`.narrow`).
const WIDTH: f32 = 880.0;

pub struct DownloadsPage {
    kept: Resource<Kept>,
    scroll: gpui::ScrollHandle,
    /// Les séries dépliées, par leur nom.
    unfolded: BTreeSet<String>,
    pub(super) rates: Rates,
    /// L'affiche, chez le serveur, des transferts qui n'ont pas encore la leur ; ceux qu'on a demandés.
    pub(super) remote: HashMap<String, String>,
    asked: BTreeSet<String>,
    _events: Subscription,
    _session: Subscription,
    _connectivity: Subscription,
    _escape: Subscription,
    /// La sélection (I-19) : `None` hors du mode, sinon les fichiers cochés (règles du moteur, `bulk.rs`).
    pub(super) selection: Option<Vec<f64>>,
    /// Le menu « Supprimer après visionnage » de la sélection, ouvert.
    pub(super) bulk_menu: bool,
}

impl DownloadsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            kept: Resource::load(cx, |page| &mut page.kept, ask::kept),
            scroll: page::scroll(cx),
            unfolded: comeback::kept("series", cx).unwrap_or_default(),
            rates: Rates::default(),
            remote: HashMap::new(),
            asked: BTreeSet::new(),
            // `downloads://changed`, `downloads://progress` : la page se relit.
            _events: engine::on_event(cx, |page, event, cx| match event {
                Event::Offline(OfflineEvent::Changed) => {
                    thumb::forget();
                    page.reload(cx);
                }
                Event::Offline(OfflineEvent::Progress {
                    file_id,
                    bytes_done,
                    expected_size,
                }) => page.progress(*file_id, *bytes_done, *expected_size, cx),
                _ => {}
            }),
            _session: session::observe(cx, |page, cx| page.reload(cx)),
            // La bascule suit la connectivité (manuelle ou subie).
            _connectivity: connectivity::observe(cx, |_, cx| cx.notify()),
            // Échap referme d'abord le menu, puis la sélection, sans quitter la page.
            _escape: cx.observe_keystrokes(|page, event, _, cx| {
                if event.keystroke.key == "escape" && page.step_back() {
                    comeback::escape_spent();
                    cx.notify();
                }
            }),
            selection: None,
            bulk_menu: false,
        }
    }

    fn step_back(&mut self) -> bool {
        std::mem::take(&mut self.bulk_menu) || self.selection.take().is_some()
    }

    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        self.kept.reload(cx, |page| &mut page.kept, ask::kept);
    }

    /// `downloads://progress` : la ligne avance en place, sans relire la liste.
    fn progress(&mut self, file_id: i64, bytes_done: i64, expected: Option<i64>, cx: &mut Context<Self>) {
        let Some(mut kept) = self.kept.get().cloned() else {
            return;
        };
        let Some(entry) = kept.entries.iter_mut().find(|entry| entry.file.id == file_id) else {
            return;
        };
        entry.file.bytes_done = bytes_done;
        entry.file.expected_size = expected.or(entry.file.expected_size);
        self.rates.note(file_id, bytes_done, Instant::now());
        self.kept.set(kept);
        cx.notify();
    }

    /// Dépliée : par un clic, ou parce qu'on choisit des titres.
    pub(super) fn unfolded(&self, series: &str) -> bool {
        self.selection.is_some() || self.unfolded.contains(series)
    }

    pub(super) fn fold(&mut self, series: &str, cx: &mut Context<Self>) {
        if !self.unfolded.remove(series) {
            self.unfolded.insert(series.to_owned());
        }
        comeback::keep("series", self.unfolded.clone(), cx);
        cx.notify();
    }

    pub(super) fn gesture(&mut self, file_id: i64, gesture: Gesture, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            ask::gesture(client, file_id, gesture).await;
            page.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }

    /// En ligne, l'affiche d'un transfert se demande au serveur, une fois.
    fn ask_posters(&mut self, entries: &[OfflineListEntry], cx: &mut Context<Self>) {
        if connectivity::offline(cx) {
            return;
        }
        for entry in entries
            .iter()
            .filter(|entry| entry.file.status != OfflineStatus::Complete)
        {
            let id = entry.file.item_id.clone();
            if thumb::art(&id, thumb::Art::Poster).is_some() || !self.asked.insert(id.clone()) {
                continue;
            }
            let client = engine::client(cx);
            cx.spawn(async move |page, cx| {
                if let Some(url) = ask::poster_url(client, id.clone()).await {
                    let _ = page.update(cx, |page, cx| {
                        page.remote.insert(id, url);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    /// Les lignes de la liste : les transferts, les films, puis chaque série.
    fn lines(&self, entries: &[OfflineListEntry], comma: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (done, active): (Vec<_>, Vec<_>) =
            (entries.iter()).partition(|entry| entry.file.status == OfflineStatus::Complete);
        // Un transfert ne se coche pas : la sélection porte sur les titres de l'appareil.
        let mut lines: Vec<AnyElement> = (active.iter())
            .map(|entry| row::row(self, entry, (false, None), comma, cx))
            .collect();
        let (movies, episodes): (Vec<_>, Vec<_>) = done.into_iter().partition(|entry| entry.series_name.is_none());
        lines.extend((movies.iter()).map(|entry| {
            let selected = self.selected(entry.file.id);
            row::row(self, entry, (false, selected), comma, cx)
        }));
        for name in kept_series(&episodes) {
            let of: Vec<&OfflineListEntry> = (episodes.iter().copied())
                .filter(|entry| entry.series_name.as_deref() == Some(name.as_str()))
                .collect();
            lines.push(series_row::series(self, &name, &of, comma, cx));
        }
        lines
    }
}

impl Render for DownloadsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let comma = i18n::current_lang().code() == "fr";
        let kept = match self.kept.state() {
            Loadable::Ready(kept) => Some(kept.clone()),
            _ => None,
        };
        let mut entries = kept.as_ref().map(|kept| kept.entries.clone()).unwrap_or_default();
        let used = kept.as_ref().and_then(|kept| kept.used_bytes);
        // Ce qui n'est plus là sort de la sélection.
        self.prune(&entries.iter().map(|entry| entry.file.id).collect::<Vec<_>>());
        self.rates.keep(|id| entries.iter().any(|entry| entry.file.id == id));
        // Rangés par série, saison, numéro, les films d'abord (M-14, règle du moteur `kept_order`).
        entries.sort_by(kept_order);
        self.ask_posters(&entries, cx);
        // La page prend les couleurs du plus gros des titres dont l'image est là.
        let largest = (entries.iter())
            .filter_map(|entry| {
                Some((
                    disk::size_of(entry),
                    thumb::art(&entry.file.item_id, thumb::Art::Poster)?,
                ))
            })
            .max_by_key(|(size, _)| *size)
            .map(|(_, url)| url);
        film::show(largest.as_deref(), cx);
        let kept_here: Vec<i64> = (entries.iter())
            .filter(|entry| entry.file.status == OfflineStatus::Complete)
            .map(|entry| entry.file.id)
            .collect();
        let room = (f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT)).min(WIDTH);
        // « Sélectionner » tient à droite du titre, au pied du sous-titre.
        let select = bulk::select_button(self, &kept_here, cx);
        let named = if select.is_some() { room - 190.0 } else { room };
        let header = div()
            .flex()
            .items_end()
            .justify_between()
            .gap(px(20.0))
            .child(
                div()
                    .text_color(p.text_primary)
                    .child(title(i18n::tr("nav:downloads"), TitleSize::D1).max_width(px(named)))
                    .child(
                        div()
                            .mt(px(12.0))
                            .text_size(px(16.0))
                            .line_height(px(24.0))
                            .text_color(p.text_secondary)
                            .child(i18n::tr("downloads:pageSubtitle")),
                    ),
            )
            .children(select);
        let mut body = div().w(px(room)).flex().flex_col().child(header);
        if kept.is_some() {
            if entries.is_empty() {
                body = body.child(parts::empty_state().mt(px(40.0)));
            } else {
                body = body.child(
                    disk::ribbon(&entries, &self.remote, (used, driver::disk::free_bytes()), comma).mt(px(36.0)),
                );
                body = body.children(bulk::bar(self, &kept_here, cx).map(|bar| bar.mt(px(22.0))));
                let lines = self.lines(&entries, comma, cx).into_iter().enumerate();
                body = body.child(
                    panel()
                        .mt(px(if self.selection.is_some() { 14.0 } else { 28.0 }))
                        .px(px(22.0))
                        .py(px(8.0))
                        .children(lines.map(|(index, line)| {
                            div()
                                .when(index > 0, |line| line.border_t_1().border_color(p.border_subtle))
                                .child(line)
                        })),
                );
            }
        }
        body = body.child(mode::mode_card(cx).mt(px(14.0)));
        div()
            .id("offline-downloads")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .w_full()
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .child(body),
            )
    }
}
