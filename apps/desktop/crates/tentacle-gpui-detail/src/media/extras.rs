//! LA RANGÉE « EXTRAS » — `ExtrasRow.tsx` : les bandes-annonces LOCALES et les bonus du titre, lus par
//! le lecteur (`/watch/<id>`) — vignette 16:9 (208 × 117, `rounded-card`, `bg-surface-2`), au survol un
//! voile `rgba(11, 11, 12, 0.4)` et le triangle de lecture, puis le titre (14, 600) et le genre (12) ;
//! dans une bande qui défile (`HorizontalScrollRow` : bords fondus, flèches). Les titres et genres
//! viennent du moteur (`extra_labels.rs`). Les vidéos EN LIGNE (YouTube, Dailymotion, catalogue)
//! attendent la visionneuse du lecteur (`player::OpenTrailer`).
use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::{ExtraTitle, FicheCard, FicheRow, FicheView};
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t, theme};

use super::geometry::{PAD_LEFT, PAD_RIGHT};
use super::section::header;
use super::strip::{self, Strip};
use super::{MediaPage, extras_online};
use crate::ask;

/// `w-44 sm:w-52` : la vignette d'un extra sur le bureau.
const WIDTH: f32 = 208.0;
const HEIGHT: f32 = 117.0;

/// Les extras d'un titre, et leur bande.
pub struct ExtrasState {
    asked_for: Option<String>,
    pub cards: Resource<Vec<FicheCard>>,
    pub strip: Strip,
}

impl Default for ExtrasState {
    fn default() -> Self {
        Self {
            asked_for: None,
            cards: Resource::idle(),
            strip: Strip::default(),
        }
    }
}

impl MediaPage {
    pub(crate) const EXTRAS_STRIP: strip::Field = strip::Field {
        read: |page| &page.rows.extras.strip,
        write: |page| &mut page.rows.extras.strip,
    };

    /// Les extras locaux de la fiche. Un film : les siens (`localExtrasToFetch` : ses compteurs). Une
    /// série, un épisode : les leurs ET ceux de la série et des saisons que le plan retient (REC-34,
    /// `useFicheExtras` — « Retour sur la saison » vit sur la saison) : le moteur compose.
    pub(crate) fn ensure_extras(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        if self.rows.extras.asked_for.as_deref() == Some(view.id.as_str()) {
            return;
        }
        if matches!(view.kind.as_str(), "Series" | "Episode") {
            self.rows.extras.asked_for = Some(view.id.clone());
            let item_id = view.id.clone();
            self.rows.extras.cards = Resource::cached(
                cx,
                QueryKey::new("detail.extras", &item_id),
                super::STEADY,
                |page| &mut page.rows.extras.cards,
                move |client| ask::fiche_row(client, FicheRow::ItemExtras { item_id }),
            );
            return;
        }
        let has = view.local_trailer_count.unwrap_or(0.0) > 0.0 || view.special_feature_count.unwrap_or(0.0) > 0.0;
        if !has {
            return;
        }
        self.rows.extras.asked_for = Some(view.id.clone());
        let owner = serde_json::json!({
            "Id": view.id,
            "LocalTrailerCount": view.local_trailer_count.unwrap_or(0.0),
            "SpecialFeatureCount": view.special_feature_count.unwrap_or(0.0),
        });
        self.rows.extras.cards = Resource::cached(
            cx,
            QueryKey::new("detail.extras", &view.id),
            super::STEADY,
            |page| &mut page.rows.extras.cards,
            move |client| ask::fiche_row(client, FicheRow::Extras { owners: vec![owner] }),
        );
    }
}

/// Le titre et le genre d'un extra, écrits (`buildExtraEntries`) ; le genre se tait s'il redit le titre.
fn labels(card: &FicheCard) -> (String, String) {
    let Some(extra) = &card.extra else {
        return (card.name.clone(), String::new());
    };
    let kind = i18n::tr(extra.kind.label_key());
    let title = match &extra.title {
        ExtraTitle::Kind { kind } => i18n::tr(kind.label_key()),
        ExtraTitle::Numbered { kind, number } => {
            t!(
                "common:extraNumbered",
                kind = i18n::tr(kind.label_key()),
                number = number.clone()
            )
        }
        ExtraTitle::Text { text } => text.clone(),
    };
    let subtitle = if kind == title { String::new() } else { kind };
    (title, subtitle)
}

/// Ce qu'une vignette montre, locale ou en ligne.
struct Face {
    id: SharedString,
    image_url: Option<String>,
    title: String,
    subtitle: String,
}

fn tile(index: usize, face: Face, alpha: f32) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let id = face.id;
    div()
        .id(id.clone())
        .group(id.clone())
        .relative()
        .children(bench::probe(id.clone()))
        .flex()
        .flex_col()
        .flex_none()
        .w(px(WIDTH))
        .cursor_pointer()
        .opacity(alpha)
        .child(
            div()
                .relative()
                .w(px(WIDTH))
                .h(px(HEIGHT))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .bg(p.surface_2)
                .child(
                    ImageBox::new(("detail-extra", index), face.image_url)
                        .display_size(size(px(WIDTH), px(HEIGHT)))
                        .rounded(theme::RADIUS_LG),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        // `bg-[rgba(11,11,12,0.4)]`, montré au survol de la vignette.
                        .bg(theme::hex_alpha(0x0B0B0C, 0.4))
                        .invisible()
                        .group_hover(id, |style| style.visible())
                        .child(icon(Icon::PlayFill, px(20.0), theme::hex_alpha(0xFFFFFF, 1.0))),
                ),
        )
        .child(
            // `title={label}` (H-6) : un titre coupé se lit entier au survol.
            div()
                .id(("detail-extra-title", index))
                .tooltip(tentacle_gpui_kit::components::tip(face.title.clone()))
                .mt(px(8.0))
                .truncate()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(face.title),
        )
        .when(!face.subtitle.is_empty(), |tile| {
            tile.child(
                div()
                    .truncate()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(face.subtitle),
            )
        })
}

/// La section : les extras LOCAUX, puis les vidéos en ligne du catalogue ; rien sans l'un ni l'autre.
pub fn section(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    let local: &[FicheCard] = page.rows.extras.cards.get().map_or(&[], Vec::as_slice);
    let online = page
        .actions
        .trailers
        .get()
        .map(|trailers| extras_online::tiles(view, trailers))
        .unwrap_or_default();
    if local.is_empty() && online.is_empty() {
        return None;
    }
    let strip_state = &page.rows.extras.strip;
    let locals = local.iter().enumerate().map(|(index, card)| {
        let (title, subtitle) = labels(card);
        let item_id = card.id.clone();
        let face = Face {
            id: format!("detail.extra.{}", card.id).into(),
            image_url: card.image_url.clone(),
            title,
            subtitle,
        };
        tile(index, face, strip_state.alpha(index))
            .on_click(move |_, _, cx| route::navigate(format!("/watch/{item_id}"), cx))
    });
    let start = local.len();
    let onlines = online.into_iter().enumerate().map(|(offset, online)| {
        let index = start + offset;
        let item_id = view.id.clone();
        let face = Face {
            id: format!("detail.extra.{}", online.key).into(),
            image_url: Some(online.thumb_url.clone()),
            title: online.title.clone(),
            subtitle: online.subtitle.clone(),
        };
        tile(index, face, strip_state.alpha(index)).on_click(move |_, _, cx| extras_online::open(&item_id, &online, cx))
    });
    let track = div()
        .id("detail-extras")
        .flex()
        .gap(px(12.0))
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .pb(px(8.0))
        .horizontal_track()
        .track_scroll(&page.rows.extras.strip.scroll)
        .children(locals)
        .children(onlines);
    let track = strip::wire(
        "detail.extras",
        strip::track(track, MediaPage::EXTRAS_STRIP, cx),
        MediaPage::EXTRAS_STRIP,
        page,
        cx,
    );
    Some(
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(header(i18n::tr("common:extras"), None))
            .child(track),
    )
}
