//! LA SAGA d'un film — `SagaSection.tsx`, `SagaColumn.tsx` : le nom de la saga selon TMDB et « 8 films ·
//! 6 dans la bibliothèque · 2 vus », puis ses volets dans l'ordre, chacun sur sa carte et son étiquette
//! dessous (« Volet 4 · Cette fiche », le repère à l'accent : la couleur ne parle jamais seule) — ceux de
//! la bibliothèque sur la carte du kit, ceux qui MANQUENT (qu'une extension sait donner) sur la carte des
//! titres absents, dessinée par `parcourir` (l'emplacement `SAGA_ABSENT_SLOT`). Le film ouvert est
//! cerclé et inerte : on y est déjà. Juste avant les similaires. La saga et son ordre sont au moteur
//! (`library.ficheSaga`) ; rien ne paraît à moitié.
use std::cell::RefCell;

use gpui::{AnyElement, App, Context, Div, Entity, ScrollHandle, Window, div, prelude::*, px};
use tentacle_client::{CardModel, ExternalSearchItem, FicheSagaView, FicheView, SagaCue};
use tentacle_gpui_kit::cards::sizes::{self, CardSize};
use tentacle_gpui_kit::cards::{self, CardCaption, CardShape, TitleCard};
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::rail::follow::Follower;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{i18n, rail, t, view_slot};

use super::super::section::header;
use crate::ask;
use crate::media::MediaPage;

/// La largeur d'un volet : celle des cartes des rangées de la fiche (`useRowCardWidth`, `POSTER_WIDTH.md`
/// calée sur la fenêtre), comme « Titres similaires ».
fn card_width(window: &Window) -> f32 {
    sizes::fitted_width(
        sizes::poster_widths(CardSize::Medium),
        sizes::POSTER_VW,
        f32::from(rail::page_width(window)),
        f32::from(theme::ROW_GUTTER_DESKTOP),
    )
}
/// L'emplacement que `parcourir` fournit (`titles::saga_slot::SAGA_ABSENT_SLOT`) ; ses arguments sont du
/// MÊME type des deux côtés : le volet absent, la largeur d'une carte.
const SAGA_ABSENT_SLOT: &str = "sagaAbsentCard";
/// La clé de sa carte, avant l'identifiant du volet (`titles::saga_slot`).
const SAGA_ABSENT_SLOT_KEY: &str = "detail-saga.absent.";
/// L'écart entre deux volets.
const GAP: f32 = 12.0;

pub struct SagaState {
    asked_for: Option<String>,
    found: Resource<Option<(FicheSagaView, Vec<CardModel>)>>,
    cards: Option<Vec<Entity<TitleCard>>>,
    /// Sa piste, qui glisse pour montrer entière la carte qui s'ouvre.
    track: ScrollHandle,
    follow: RefCell<Follower>,
}

impl Default for SagaState {
    fn default() -> Self {
        Self {
            asked_for: None,
            found: Resource::idle(),
            cards: None,
            track: ScrollHandle::new(),
            follow: RefCell::default(),
        }
    }
}

impl MediaPage {
    /// Un FILM qui a une saga la demande, une fois.
    pub(crate) fn ensure_saga(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        let Some(collection_id) = view.saga_collection_id else {
            return;
        };
        if self.rows.saga.asked_for.as_deref() == Some(view.id.as_str()) {
            return;
        }
        self.rows.saga.asked_for = Some(view.id.clone());
        self.rows.saga.cards = None;
        let current = view.id.clone();
        self.rows.saga.found = Resource::cached(
            cx,
            QueryKey::new("detail.saga", &current),
            crate::media::STEADY,
            |page| &mut page.rows.saga.found,
            move |client| ask::fiche_saga(client, collection_id, current),
        );
    }

    /// La saga arrivée : ses cartes du kit naissent, une fois.
    pub(crate) fn sync_saga(&mut self, cx: &mut Context<Self>) {
        if self.rows.saga.cards.is_some() {
            return;
        }
        let Some(Some((_, models))) = self.rows.saga.found.get().cloned() else {
            return;
        };
        let cards = models
            .into_iter()
            .map(|model| {
                cx.new(|cx| {
                    TitleCard::new(model, CardShape::Poster, cx)
                        .caption(CardCaption::Row)
                        .in_rail()
                })
            })
            .collect();
        self.rows.saga.cards = Some(cards);
    }
}

/// « Volet 4 · Cette fiche » : le rang en tertiaire, le repère à l'accent ; la hauteur reste même vide.
fn label(position: Option<u32>, cue: Option<SagaCue>) -> Div {
    let p = theme::palette();
    let rank = position.map(|position| t!("media:sagaPart", position = position));
    let cue = cue.map(|cue| {
        i18n::tr(match cue {
            SagaCue::Current => "media:sagaCurrent",
            SagaCue::Resume => "media:sagaResume",
            SagaCue::UpNext => "media:sagaUpNext",
        })
    });
    div()
        .h(px(20.0))
        .pt(px(4.0))
        .px(px(2.0))
        .flex()
        .gap(px(4.0))
        .truncate()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_tertiary)
        .children(rank.clone())
        .when(rank.is_some() && cue.is_some(), |line| line.child("·"))
        .children(cue.map(|cue| div().font_weight(WEIGHT_SEMIBOLD).text_color(p.accent).child(cue)))
}

/// La colonne d'un volet : sa carte, puis son étiquette.
fn column(card: AnyElement, width: f32, (position, cue): (Option<u32>, Option<SagaCue>)) -> AnyElement {
    div()
        // Sa carte peut s'ouvrir : la colonne s'élargit avec elle, son étiquette garde sa place.
        .flex_none()
        .flex()
        .flex_col()
        .child(card)
        .child(label(position, cue).w(px(width)))
        .into_any_element()
}

pub fn section(page: &MediaPage, window: &mut Window, cx: &mut App) -> Option<Div> {
    let (saga, _) = page.rows.saga.found.get()?.as_ref()?;
    let cards = page.rows.saga.cards.as_ref()?;
    let p = theme::palette();
    let title = saga.name.clone().unwrap_or_else(|| i18n::tr("media:sagaFallbackTitle"));
    let mut summary = Vec::new();
    if let Some(count) = saga.part_count {
        summary.push(t!("media:sagaFilms", count = count));
    }
    summary.push(t!("media:sagaInLibrary", count = saga.in_library));
    if saga.watched > 0 {
        summary.push(t!("media:sagaWatched", count = saga.watched));
    }
    let width = card_width(window);
    for card in cards {
        card.update(cx, |card, cx| card.set_width(px(width), cx));
    }
    // La carte ouverte de l'app, si elle est d'ici : son volet se cherche par sa clé (un absent est à `parcourir`).
    let open = cards::open::turn::opened(cx);
    let mut keys: Vec<String> = cards.iter().map(|card| card.read(cx).key().to_owned()).collect();
    let mut columns: Vec<AnyElement> = saga
        .entries
        .iter()
        .zip(cards.iter())
        .map(|(entry, card)| {
            let current = entry.cue == Some(SagaCue::Current);
            // Le film ouvert : cerclé, et INERTE (un calque le couvre) — on y est déjà. L'anneau
            // (`ring-2 ring-offset-2`, rayon 14) se pose HORS de la mise en page, à 2 points de la
            // carte : il ne la rogne ni ne la décale.
            let poster = div().relative().child(card.clone()).when(current, |poster| {
                poster
                    .child(
                        div()
                            .absolute()
                            .top(px(-4.0))
                            .left(px(-4.0))
                            .right(px(-4.0))
                            .bottom(px(-4.0))
                            .rounded(px(18.0))
                            .border_2()
                            .border_color(p.accent),
                    )
                    .child(div().id("detail-saga-current").absolute().inset_0().occlude())
            });
            column(poster.into_any_element(), width, (entry.position, entry.cue))
        })
        .collect();
    // Les volets absents, chacun à SA place dans la saga entière (`at`).
    for absent in &saga.absent {
        let args: (ExternalSearchItem, f32) = (absent.item.clone(), width);
        let Some(card) = view_slot::render(SAGA_ABSENT_SLOT, &args, window, cx) else {
            continue;
        };
        let at = (absent.at as usize).min(columns.len());
        columns.insert(at, column(card, width, (absent.position, absent.cue)));
        keys.insert(at.min(keys.len()), format!("{SAGA_ABSENT_SLOT_KEY}{}", absent.item.id));
    }
    let opened = open.and_then(|(key, wide)| keys.iter().position(|known| *known == key).map(|rank| (rank, wide)));
    let track = page.rows.saga.track.clone();
    let gutters = (theme::ROW_GUTTER_DESKTOP, theme::ROW_GUTTER_DESKTOP);
    let mut follow = page.rows.saga.follow.borrow_mut();
    follow.step_between(gutters, (&track, opened), width + GAP, window);
    Some(
        div().w_full().child(header(title, Some(summary.join(", ")))).child(
            // Les marges de `MediaRow` (`gap-3 pt-8 pb-6`) : la carte qui grandit au survol, son
            // ombre et l'anneau du film ouvert passent, que la piste rognerait à son bord.
            div()
                .id("detail-saga")
                .flex()
                .gap(px(GAP))
                .px(theme::ROW_GUTTER_DESKTOP)
                .pt(px(32.0))
                .pb(px(24.0))
                .horizontal_track()
                .track_scroll(&track)
                .children(columns),
        ),
    )
}
