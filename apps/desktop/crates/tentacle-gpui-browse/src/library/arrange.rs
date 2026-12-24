//! LA GRILLE EN ARC-EN-CIEL : l'ordre des affiches à l'écran. Les titres restent dans l'ordre du serveur
//! (`LibraryPage::cards` : les pages, la relecture et la mémoire s'y fient) ; `Shelf` tient l'ordre MONTRÉ.
//!
//! - Tout de suite, ce qu'on sait : une affiche déjà vue sur cet appareil a son ton (`extract::tone_of`).
//! - Puis au fil de l'eau : la suite de la bibliothèque se lit, les tons manquants se tirent derrière l'écran,
//!   et la grille se range par vagues.
//! - JAMAIS SOUS LA MAIN : tant que le pointeur est sur les affiches, rien ne bouge ; la vague attend qu'il
//!   s'en aille.
//! - Les affiches grises à la fin ; celles qu'on n'a pas encore lues, après elles.
use std::cmp::Ordering;
use std::time::{Duration, Instant};

use gpui::{Context, Entity, Task};
use tentacle_client::CardModel;
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::theme::extract::{self, Tone};

use super::{LibraryPage, sort};
use crate::ask;

/// Au moins ce temps entre deux vagues : la grille ne frémit pas à chaque affiche lue.
const PACE: Duration = Duration::from_millis(1600);
/// Où commence l'arc-en-ciel : juste avant le rouge, entre les roses et lui.
const FIRST_HUE: f32 = 14.0;
/// Les pages lues ensemble pour finir la bibliothèque.
const TOGETHER: usize = 3;
/// Les cartes créées d'un coup.
const BORN_TOGETHER: usize = 40;
/// La taille d'une page du moteur (`catalog_filters`).
const PAGE: i64 = 50;

#[derive(Default)]
pub(super) struct Shelf {
    /// Les affiches dans l'ordre de l'écran.
    pub shown: Vec<Entity<TitleCard>>,
    /// Le pointeur est sur les affiches.
    held: bool,
    /// Un ordre plus juste attend qu'il s'en aille.
    stale: bool,
    /// Toutes les affiches ont été lues : ce qui n'a pas de ton n'en aura pas (un titre sans affiche).
    read: bool,
    /// La durée de tous ses films, une fois la bibliothèque entière.
    pub ticks: Option<i64>,
    arranged: Option<Instant>,
    wave: Option<Task<()>>,
    reading: Option<Task<()>>,
    rest: Option<Task<()>>,
}

/// La place d'une affiche. PUR.
fn compare(a: Option<&Tone>, b: Option<&Tone>, reversed: bool) -> Ordering {
    // Les colorées, les grises (de la plus claire à la plus sombre), les inconnues.
    let class = |tone: Option<&Tone>| match tone {
        Some(Tone { hue: Some(_), .. }) => 0u8,
        Some(_) => 1,
        None => 2,
    };
    class(a).cmp(&class(b)).then_with(|| {
        let (Some(a), Some(b)) = (a, b) else {
            return Ordering::Equal;
        };
        let turn = |hue: f32| (hue - FIRST_HUE).rem_euclid(360.0);
        match (a.hue, b.hue) {
            (Some(x), Some(y)) if reversed => turn(y).total_cmp(&turn(x)),
            (Some(x), Some(y)) => turn(x).total_cmp(&turn(y)),
            _ => b.light.total_cmp(&a.light),
        }
    })
}

const SIDES: [&str; 4] = ["maxHeight", "fillHeight", "maxWidth", "fillWidth"];

/// L'adresse d'une petite image de la même affiche : elle suffit à sa couleur. PUR.
fn small(url: &str) -> String {
    let Some((path, query)) = url.split_once('?') else {
        return url.to_owned();
    };
    let parts: Vec<String> = query
        .split('&')
        .map(|part| match part.split_once('=') {
            Some((name, _)) if SIDES.iter().any(|side| name.eq_ignore_ascii_case(side)) => format!("{name}=96"),
            _ => part.to_owned(),
        })
        .collect();
    format!("{path}?{}", parts.join("&"))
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
        let mut toned: Vec<(Option<Tone>, Entity<TitleCard>)> = (self.cards.iter())
            .map(|card| {
                let url = card.read(cx).model().poster_url.as_deref();
                (url.and_then(extract::tone_of), card.clone())
            })
            .collect();
        toned.sort_by(|(a, _), (b, _)| compare(a.as_ref(), b.as_ref(), reversed));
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
        self.spectrum.update(cx, |spectrum, cx| spectrum.show(bands, total, cx));
        cx.notify();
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
    pub(super) fn settle(&mut self, cx: &mut Context<Self>) {
        (self.shelf.reading, self.shelf.rest) = (None, None);
        (self.loading_more, self.shelf.read) = (false, false);
        self.arrange(cx);
        if !self.by_color() {
            return;
        }
        if self.next.is_some() {
            self.read_rest(cx);
        } else {
            self.read_tones(cx);
        }
    }

    fn read_tones(&mut self, cx: &mut Context<Self>) {
        // Dans l'ordre de l'écran : ce qu'on regarde se range d'abord.
        let urls: Vec<String> = (self.shelf.shown.iter())
            .filter_map(|card| card.read(cx).model().poster_url.as_deref().map(small))
            .collect();
        let page = cx.entity().downgrade();
        let app: &mut gpui::App = cx;
        self.shelf.reading = Some(extract::tones(urls, app, move |done, cx| {
            let _ = page.update(cx, |page, cx| {
                page.shelf.read = done && page.next.is_none();
                page.more_tones(cx);
            });
        }));
    }

    /// La couleur range la bibliothèque ENTIÈRE : le reste de ses pages, trois à la fois, posées d'un coup.
    fn read_rest(&mut self, cx: &mut Context<Self>) {
        let Some(start) = self.next else { return };
        self.loading_more = true;
        let (generation, id, state) = (self.generation, self.id.clone(), sort::wire(&self.shown_state));
        let (client, total) = (engine::client(cx), self.total);
        // Les tons de la première page n'attendent pas la dernière.
        self.read_tones(cx);
        self.shelf.rest = Some(cx.spawn(async move |page, cx| {
            let mut more: Vec<CardModel> = Vec::new();
            let mut next = Some(start);
            let starts: Vec<i64> = (0..).map(|k| start + k * PAGE).take_while(|at| *at < total).collect();
            'reading: for lot in starts.chunks(TOGETHER) {
                let asked: Vec<_> = lot
                    .iter()
                    .map(|at| {
                        let (client, id, state, at) = (client.clone(), id.clone(), state.clone(), *at);
                        cx.spawn(async move |_| ask::library_page_cards(client, id, state, at).await)
                    })
                    .collect();
                for (one, at) in asked.into_iter().zip(lot) {
                    // Une page qui manque : la grille s'arrête là, sa suite se demandera en défilant.
                    let Ok(found) = one.await else {
                        next = Some(*at);
                        break 'reading;
                    };
                    next = found.next_page_start;
                    more.extend(found.cards);
                }
            }
            // Mille cartes naissent par petits paquets : aucune image ne les attend toutes.
            let mut born = Vec::with_capacity(more.len());
            let mut more = more.into_iter().peekable();
            while more.peek().is_some() {
                let lot: Vec<CardModel> = more.by_ref().take(BORN_TOGETHER).collect();
                let Ok(lot) = page.update(cx, |_, cx| {
                    lot.into_iter().map(|model| Self::card(model, cx)).collect::<Vec<_>>()
                }) else {
                    return;
                };
                born.extend(lot);
                cx.background_executor().timer(Duration::from_millis(4)).await;
            }
            let _ = page.update(cx, |page, cx| {
                if page.generation != generation || !matches!(page.first, Loadable::Ready(())) {
                    return;
                }
                page.loading_more = false;
                page.next = next;
                page.cards.extend(born);
                if page.shelf.held {
                    // Sous la main : la suite se pose après ce qu'on regarde, le rangement attend.
                    let shown = page.shelf.shown.len();
                    let tail = page.cards.iter().skip(shown).cloned().collect::<Vec<_>>();
                    page.shelf.shown.extend(tail);
                    page.shelf.stale = true;
                } else {
                    page.arrange(cx);
                }
                page.read_tones(cx);
                cx.notify();
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hue: Option<f32>, light: f32) -> Tone {
        Tone {
            hue,
            light,
            tints: [[0; 3]; extract::TINTS],
        }
    }

    #[test]
    fn a_rainbow_then_the_greys_then_what_is_not_read_yet() {
        let red = tone(Some(28.0), 0.5);
        let blue = tone(Some(250.0), 0.5);
        let rose = tone(Some(5.0), 0.5);
        let (white, black) = (tone(None, 0.9), tone(None, 0.1));
        let mut all = [None, Some(&black), Some(&rose), Some(&blue), Some(&white), Some(&red)];
        all.sort_by(|a, b| compare(*a, *b, false));
        assert_eq!(
            all,
            [Some(&red), Some(&blue), Some(&rose), Some(&white), Some(&black), None]
        );
        // À l'envers, les grises restent à la fin.
        all.sort_by(|a, b| compare(*a, *b, true));
        assert_eq!(
            all,
            [Some(&rose), Some(&blue), Some(&red), Some(&white), Some(&black), None]
        );
    }

    #[test]
    fn a_color_is_read_from_a_small_picture() {
        assert_eq!(
            small("https://h/Items/4/Images/Primary?maxHeight=450&quality=85&tag=ab"),
            "https://h/Items/4/Images/Primary?maxHeight=96&quality=85&tag=ab"
        );
        assert_eq!(small("https://h/x.jpg"), "https://h/x.jpg");
    }
}
