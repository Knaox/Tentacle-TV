//! LA PAGE DES TITRES GARDÉS (`/downloads` — `downloads/DownloadsPage.tsx`, `DownloadsOverview.tsx`,
//! `ui/SpaceMeter.tsx`, `DownloadsEmptyState.tsx`, `DownloadsSection.tsx`) : l'en-tête (retour, titre,
//! la place prise et libre), puis l'état vide, ou les transferts en cours et les films sur
//! l'appareil. Le moteur dit tout ; chaque changement de la file la fait relire.
use gpui::{Context, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_client::{Event, OfflineEvent, OfflineStatus, kept_order, kept_series};
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{connectivity, i18n, page, session, t};

use super::{parts, row};
use crate::ask::{self, Gesture, Kept};
use crate::driver;

pub struct DownloadsPage {
    kept: Resource<Kept>,
    scroll: gpui::ScrollHandle,
    _events: Subscription,
    _session: Subscription,
    _connectivity: Subscription,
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
            // `downloads://changed`, `downloads://progress` : la page se relit.
            _events: engine::on_event(cx, |page, event, cx| match event {
                Event::Offline(OfflineEvent::Changed) => page.reload(cx),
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
            selection: None,
            bulk_menu: false,
        }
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
        self.kept.set(kept);
        cx.notify();
    }

    /// Une ligne ; en sélection, sa case (et son clic la coche).
    fn row(
        &self,
        entry: &tentacle_client::OfflineListEntry,
        hide_series: bool,
        comma: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        row::row(entry, (hide_series, self.selected(entry.file.id)), comma, cx)
    }

    pub(super) fn gesture(&mut self, file_id: i64, gesture: Gesture, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            ask::gesture(client, file_id, gesture).await;
            page.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }
}

impl Render for DownloadsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let comma = i18n::current_lang().code() == "fr";
        let kept = match self.kept.state() {
            Loadable::Ready(kept) => Some(kept.clone()),
            _ => None,
        };
        let entries = kept.as_ref().map(|kept| kept.entries.clone()).unwrap_or_default();
        let used = kept.as_ref().and_then(|kept| kept.used_bytes);
        let header = div()
            .flex()
            .flex_wrap()
            .items_end()
            .justify_between()
            .gap_x(px(40.0))
            .gap_y(px(20.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(14.0))
                    .child(parts::back_button())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(div().text_scale(theme::DISPLAY_3).child(i18n::tr("nav:downloads")))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .text_color(p.text_secondary)
                                    .child(i18n::tr("downloads:pageSubtitle")),
                            ),
                    ),
            )
            .child(parts::space_meter(used, driver::disk::free_bytes(), comma));
        // Ce qui n'est plus là sort de la sélection.
        self.prune(&entries.iter().map(|entry| entry.file.id).collect::<Vec<_>>());
        // Rangés par série, saison, numéro, les films d'abord (M-14, règle du moteur `kept_order`).
        let mut entries = entries;
        entries.sort_by(kept_order);
        let (active, done): (Vec<_>, Vec<_>) = entries
            .iter()
            .partition(|entry| entry.file.status != OfflineStatus::Complete);
        let mut body = div().flex().flex_col().gap(px(28.0)).child(header);
        if kept.is_some() && entries.is_empty() {
            body = body.child(parts::empty_state());
        }
        if !active.is_empty() {
            let rows = active.iter().map(|entry| self.row(entry, false, comma, cx)).collect();
            body = body.child(parts::section(
                t!("downloads:activeCount", count = active.len()),
                None,
                rows,
            ));
        }
        // La bascule « Mode hors ligne », sous l'état vide ou la file (`DownloadsPage.tsx`).
        body = body.child(super::mode::mode_card(cx));
        // La sélection (I-19) : sur les titres de l'appareil.
        if !done.is_empty() {
            let files: Vec<i64> = done.iter().map(|entry| entry.file.id).collect();
            body = body.child(super::bulk::bar(self, &files, cx));
        }
        // Les films, puis une section par série (`groups.movies`, `groups.series` : par nom de série).
        let (movies, episodes): (Vec<_>, Vec<_>) = done.into_iter().partition(|entry| entry.series_name.is_none());
        if !movies.is_empty() {
            let summary = t!("downloads:deviceTitles", count = movies.len());
            let rows = movies.iter().map(|entry| self.row(entry, false, comma, cx)).collect();
            let files = movies.iter().map(|entry| entry.file.id).collect();
            let toggle = super::bulk::section_toggle(self, "movies", files, cx);
            body = body.child(parts::section_with(
                i18n::tr("downloads:sectionMovies"),
                Some(summary),
                toggle,
                rows,
            ));
        }
        for name in kept_series(&episodes) {
            let of: Vec<_> = episodes
                .iter()
                .filter(|entry| entry.series_name.as_deref() == Some(name.as_str()))
                .collect();
            let summary = t!("downloads:episodesCount", count = of.len());
            let rows = of.iter().map(|entry| self.row(entry, true, comma, cx)).collect();
            let files = of.iter().map(|entry| entry.file.id).collect();
            let toggle = super::bulk::section_toggle(self, &name, files, cx);
            body = body.child(parts::section_with(name, Some(summary), toggle, rows));
        }
        div()
            .id("offline-downloads")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .mx_auto()
                    .w_full()
                    .max_w(px(1040.0))
                    .px(px(32.0))
                    .pt(theme::TOPNAV_HEIGHT + px(96.0))
                    .pb(px(80.0))
                    .child(body),
            )
    }
}
