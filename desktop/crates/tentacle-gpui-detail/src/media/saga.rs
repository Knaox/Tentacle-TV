//! LA SAGA d'un film — `SagaSection.tsx`, `SagaColumn.tsx` : le nom de la saga selon TMDB et « 8 films ·
//! 6 dans la bibliothèque · 2 vus », puis ses volets de la bibliothèque dans l'ordre, chacun sur sa carte
//! du kit et son étiquette dessous (« Volet 4 · Cette fiche », le repère à l'accent : la couleur ne parle
//! jamais seule). Le film ouvert est cerclé et inerte : on y est déjà. Juste avant les similaires. La
//! saga et son ordre sont au moteur (`library.ficheSaga`) ; rien ne paraît à moitié.
use gpui::{AnyElement, Context, Div, Entity, div, prelude::*, px};
use tentacle_client::{CardModel, FicheSagaView, FicheView, SagaCue};
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{i18n, t};

use crate::ask;
use crate::media::MediaPage;

/// La largeur d'un volet (`POSTER_WIDTH.md` des rangées).
const WIDTH: f32 = 176.0;

pub struct SagaState {
    asked_for: Option<String>,
    found: Resource<Option<(FicheSagaView, Vec<CardModel>)>>,
    cards: Option<Vec<Entity<TitleCard>>>,
}

impl Default for SagaState {
    fn default() -> Self {
        Self {
            asked_for: None,
            found: Resource::idle(),
            cards: None,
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
        self.rows.saga.found = Resource::load(
            cx,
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
                    let mut card = TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Row);
                    card.set_width(px(WIDTH), cx);
                    card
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

pub fn section(page: &MediaPage) -> Option<Div> {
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
    let columns: Vec<AnyElement> = saga
        .entries
        .iter()
        .zip(cards.iter())
        .map(|(entry, card)| {
            let current = entry.cue == Some(SagaCue::Current);
            // Le film ouvert : cerclé, et INERTE (un calque le couvre) — on y est déjà.
            let poster = div()
                .relative()
                .rounded(px(14.0))
                .when(current, |poster| poster.border_2().border_color(p.accent).p(px(2.0)))
                .child(card.clone())
                .when(current, |poster| {
                    poster.child(div().id("detail-saga-current").absolute().inset_0().occlude())
                });
            div()
                .w(px(WIDTH))
                .flex_none()
                .flex()
                .flex_col()
                .child(poster)
                .child(label(entry.position, entry.cue))
                .into_any_element()
        })
        .collect();
    Some(
        div()
            .w_full()
            .child(
                div()
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .mb(px(16.0))
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(summary.join(" · ")),
                    ),
            )
            .child(
                div()
                    .id("detail-saga")
                    .flex()
                    .gap(px(16.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pb(px(8.0))
                    .horizontal_track()
                    .children(columns),
            ),
    )
}
