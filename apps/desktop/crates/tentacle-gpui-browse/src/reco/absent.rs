//! UNE RECOMMANDATION HORS BIBLIOTHÈQUE : la carte des titres absents (`titles::card`), variante `reco` — « À la
//! demande » (ou l'état que l'extension en donne), et « Ne plus me proposer » parmi ses gestes.
use std::rc::Rc;

use gpui::{App, Entity, SharedString, Window};
use tentacle_client::{ExternalCardVariant, RecoCard};
use tentacle_gpui_kit::cards::TitleCard;

use crate::titles::card::{self, AbsentTitle};

/// « Ne plus me proposer » d'une page qui sait le faire (la clé de reco du titre).
pub(crate) type Dismiss = Rc<dyn Fn(String, &mut App)>;

/// La carte d'un titre absent de la rangée `row`.
pub(crate) fn absent_card(
    row: &str,
    card: &RecoCard,
    width: f32,
    dismiss: Option<&Dismiss>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TitleCard> {
    let key = card.key.as_str();
    let dismiss = dismiss.map(|dismiss| {
        let (dismiss, key) = (dismiss.clone(), key.to_owned());
        Rc::new(move |cx: &mut App| dismiss(key.clone(), cx)) as card::Dismiss
    });
    let title = AbsentTitle {
        id: SharedString::from(format!("reco.{row}.{key}")),
        name: &card.title,
        series: false,
        year: card.year,
        subtitle: None,
        poster: card.poster_url.as_deref(),
        vote: card.vote_average,
        key: Some(key),
        href: None,
        badge: None,
        variant: ExternalCardVariant::Reco,
        dismiss,
        width,
        in_rail: true,
        unrolls: false,
    };
    card::absent_card(title, window, cx)
}
