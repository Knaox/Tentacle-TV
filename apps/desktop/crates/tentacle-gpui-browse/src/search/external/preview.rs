//! L'APERÇU d'un résultat hors bibliothèque — `useCardPreview` de `ExternalResultCard.tsx` : quand
//! l'extension donne l'identité TMDB du titre, la bande-annonce que le serveur connaît se joue au
//! survol prolongé, dans la mini-carte (`cards::preview::external` du kit : la même machine que
//! la bibliothèque). Son bandeau : « Demander » au ton de marque s'il est offert, « Plus d'infos »
//! (la page de l'extension), le titre, son année.
use std::rc::Rc;

use gpui::{AnyElement, ClickEvent, Context, IntoElement, SharedString};
use tentacle_client::ExternalSearchItem;
use tentacle_gpui_kit::cards::preview::external::{MiniButton, MiniContent, MiniTone, PreviewCard, title_of};
use tentacle_gpui_kit::{Icon, route};

use super::ExternalResults;

impl ExternalResults {
    /// La carte enveloppée de son aperçu (`key` : la clé TMDB du résultat), sinon telle quelle.
    pub(super) fn with_preview(
        &self,
        card: AnyElement,
        item: &ExternalSearchItem,
        (id, key): (&SharedString, &str),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(title) = title_of(key) else {
            return card;
        };
        let state = self.states.get(key);
        let offer = state.and_then(|state| state.request.as_ref());
        let buttons = offer
            .zip(self.request_click(key, cx))
            .map(|(offer, click)| {
                let click = Rc::new(click);
                MiniButton {
                    id: SharedString::from("request"),
                    label: format!("{} — {}", offer.label, item.title),
                    glyph: Icon::PlusBold,
                    tone: MiniTone::Brand,
                    active: false,
                    on_click: Rc::new(move |window, cx| click(&ClickEvent::Mouse(Default::default()), window, cx)),
                }
            })
            .into_iter()
            .collect();
        let href = item.href.clone();
        let content = MiniContent {
            name: item.title.clone(),
            still: item.image_url.clone(),
            // `meta` de la référence : l'année seule, sans ligne d'état.
            year: item.year.map(|year| format!("{year:.0}")),
            with_kind: false,
            vote: None,
            detail: None,
            buttons,
            stars: None,
            on_open: Some(Rc::new(move |_, cx| route::navigate(href.as_str(), cx))),
        };
        let frame = (self.width, self.width * 1.5);
        PreviewCard::new(
            SharedString::from(format!("{id}.preview")),
            key.to_owned(),
            title,
            frame,
            card,
            content,
        )
        // Le plateau de la carte relève ses zones sous l'identité de la carte (`external_card`).
        .controls(id.to_string())
        .into_any_element()
    }
}
