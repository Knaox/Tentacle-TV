//! LA GRILLE EN ARC-EN-CIEL : l'ordre des affiches à l'écran. Les titres restent dans l'ordre du serveur
//! (`LibraryPage::cards` : les pages, la relecture et la mémoire s'y fient) ; `Shelf` tient l'ordre MONTRÉ.
//!
//! - Tout de suite, ce qu'on sait : une affiche déjà vue sur cet appareil a son ton (`extract::tone_of`).
//! - Puis au fil de l'eau : la suite de la bibliothèque se lit, les tons manquants se tirent derrière l'écran,
//!   et la grille se range par vagues.
//! - JAMAIS SOUS LA MAIN : tant que le pointeur est sur les affiches, rien ne bouge ; la vague attend qu'il
//!   s'en aille.
//! - Les affiches grises à la fin ; celles qu'on n'a pas encore lues, après elles (l'ordre est au moteur,
//!   `library::wall::arrange`).
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{App, Context, Entity, Task};
use tentacle_client::wall::arrange::{compare, small};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::theme::extract::{self, Tone};

use super::{LibraryPage, sort};

/// Au moins ce temps entre deux vagues : la grille ne frémit pas à chaque affiche lue.
const PACE: Duration = Duration::from_millis(1600);

#[derive(Default)]
pub(super) struct Shelf {
    /// Les affiches dans l'ordre de l'écran.
    pub shown: Vec<Entity<TitleCard>>,
    /// Le pointeur est sur les affiches.
    pub held: bool,
    /// Un ordre plus juste attend qu'il s'en aille.
    pub stale: bool,
    /// Seules les premières affiches d'un ordre gardé sont là (`head.rs`).
    pub head: bool,
    /// Toutes les affiches ont été lues : ce qui n'a pas de ton n'en aura pas (un titre sans affiche).
    read: bool,
    /// La durée de tous ses films, une fois la bibliothèque entière.
    pub ticks: Option<i64>,
    arranged: Option<Instant>,
    wave: Option<Task<()>>,
    reading: Option<Task<()>>,
    pub rest: Option<Task<()>>,
}

impl LibraryPage {
    /// La grille MONTRÉE est-elle rangée par couleur ?
    pub(super) fn by_color(&self) -> bool {
        sort::by_color(&self.shown_state)
    }

    /// Range la grille d'après ce qu'on sait maintenant, et le dit au spectre.
    pub(super) fn arrange(&mut self, cx: &mut Context<Self>) {
        self.shelf.ticks = self.whole_ticks(cx);
        (self.shelf.stale, self.shelf.wave) = (false, None);
        self.shelf.arranged = Some(Instant::now());
        if !self.by_color() {
            self.shelf.shown = self.cards.clone();
            self.spectrum.update(cx, |spectrum, cx| spectrum.close(cx));
            return;
        }
        let reversed = self.shown_state.sort_order == "Descending";
        let mut toned = self.toned(cx);
        toned.sort_by(|(a, _), (b, _)| compare(a.as_ref(), b.as_ref(), reversed));
        self.lay(toned, cx);
    }

    /// Pose les affiches dans cet ordre, et le dit au spectre.
    fn lay(&mut self, toned: Vec<(Option<Tone>, Entity<TitleCard>)>, cx: &mut Context<Self>) {
        let bands: Vec<(Tone, Entity<TitleCard>)> = (toned.iter())
            .filter_map(|(tone, card)| Some(((*tone)?, card.clone())))
            .collect();
        // Tout est lu, ou il ne manque que des titres sans affiche : le spectre est plein.
        let missing = |(tone, card): &(Option<Tone>, Entity<TitleCard>)| {
            tone.is_none() && card.read(cx).model().poster_url.is_some()
        };
        let whole = self.next.is_none() && !toned.iter().any(missing);
        let total = if whole || self.shelf.read {
            bands.len()
        } else {
            usize::try_from(self.total).unwrap_or(0).max(toned.len())
        };
        self.shelf.shown = toned.into_iter().map(|(_, card)| card).collect();
        if whole || (self.shelf.read && self.next.is_none()) {
            let id = |card: &Entity<TitleCard>| card.read(cx).model().item.id.clone();
            self.keep_shown_order(self.shelf.shown.iter().map(id).collect(), cx);
        }
        self.spectrum.update(cx, |spectrum, cx| spectrum.show(bands, total, cx));
        cx.notify();
    }

    fn toned(&self, cx: &App) -> Vec<(Option<Tone>, Entity<TitleCard>)> {
        let tone = |card: &Entity<TitleCard>| extract::tone_of(card.read(cx).model().poster_url.as_deref()?);
        self.cards.iter().map(|card| (tone(card), card.clone())).collect()
    }

    /// La grille telle qu'on l'avait quittée, titre pour titre : le retour d'une fiche se replie dans son affiche.
    /// Ce qui s'est appris depuis attend la vague suivante.
    pub(super) fn lay_as_left(&mut self, order: &[String], cx: &mut Context<Self>) {
        self.shelf.ticks = self.whole_ticks(cx);
        (self.shelf.stale, self.shelf.wave) = (false, None);
        self.shelf.arranged = Some(Instant::now());
        let rank: HashMap<&String, usize> = order.iter().zip(0..).collect();
        let mut toned = self.toned(cx);
        toned.sort_by_key(|(_, card)| rank.get(&card.read(cx).model().item.id).copied().unwrap_or(usize::MAX));
        self.lay(toned, cx);
    }

    /// Des tons de plus : une vague part, au plus tôt `PACE` après la précédente, jamais sous la main.
    fn more_tones(&mut self, cx: &mut Context<Self>) {
        if self.shelf.held {
            self.shelf.stale = true;
            return;
        }
        if self.shelf.wave.is_some() {
            return;
        }
        let since = self.shelf.arranged.map_or(PACE, |at| at.elapsed());
        let wait = PACE.saturating_sub(since);
        self.shelf.wave = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(wait).await;
            let _ = page.update(cx, |page, cx| {
                page.shelf.wave = None;
                if page.shelf.held {
                    page.shelf.stale = true;
                } else {
                    page.arrange(cx);
                }
            });
        }));
    }

    /// Le pointeur entre sur les affiches, ou les quitte.
    pub(super) fn hold(&mut self, held: bool, cx: &mut Context<Self>) {
        self.shelf.held = held;
        if !held && self.shelf.stale {
            self.more_tones(cx);
        }
    }

    /// Une grille vient d'être posée : rangée, puis la suite de la bibliothèque et les tons qui manquent.
    /// `left` : l'ordre où on l'avait laissée.
    pub(super) fn settle(&mut self, left: &[String], cx: &mut Context<Self>) {
        (self.shelf.reading, self.shelf.rest) = (None, None);
        (self.loading_more, self.shelf.read, self.shelf.head) = (false, false, false);
        if self.by_color() && !left.is_empty() {
            self.lay_as_left(left, cx);
        } else {
            self.arrange(cx);
        }
        if !self.by_color() {
            return;
        }
        if self.next.is_some() {
            self.read_rest(cx);
        } else {
            self.read_tones(cx);
        }
    }

    pub(super) fn read_tones(&mut self, cx: &mut Context<Self>) {
        // Dans l'ordre de l'écran : ce qu'on regarde se range d'abord.
        let urls: Vec<String> = (self.shelf.shown.iter())
            .filter_map(|card| card.read(cx).model().poster_url.as_deref().map(small))
            .collect();
        let page = cx.entity().downgrade();
        let app: &mut App = cx;
        self.shelf.reading = Some(extract::tones(urls, app, move |done, cx| {
            let _ = page.update(cx, |page, cx| {
                page.shelf.read = done && page.next.is_none();
                page.more_tones(cx);
            });
        }));
    }
}
