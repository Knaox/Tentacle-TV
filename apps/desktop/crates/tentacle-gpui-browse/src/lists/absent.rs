//! UN TITRE À LA DEMANDE dans une liste : gardé, pas encore sur le serveur. Sur la grille, sa carte est celle des
//! titres hors bibliothèque (`titles::card`) ; en ligne, il a son affiche, son nom, l'état de sa demande à la place de
//! ce qu'il en reste, et « Demander » à la place de « Lire ». Il ouvre sa page chez l'extension.
//!
//! Le jour de son arrivée, le moteur rend le titre de Jellyfin : la ligne devient une ligne ordinaire.
use gpui::{App, ClickEvent, Context, Div, Rgba, SharedString, div, prelude::*, px, relative};
use tentacle_client::{
    AbsentFace, CardModel, Client, ExtTone, ExternalCardVariant, ListPresence, MarkKind, PresenceCounts,
    UserDataToggle, UserList,
};
use tentacle_gpui_kit::cards::ask::set_user_data;
use tentacle_gpui_kit::cards::outside::title_of;
use tentacle_gpui_kit::components::{ButtonVariant, IconButton};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme;

use super::ListPage;
use crate::titles::badge::on_demand;
use crate::titles::card::{AbsentTitle, request_gesture, statuses, told_of};
use crate::titles::live::{self, Told};
use crate::titles::{ask, request, store};

/// Le trait d'un titre qui n'est pas là : la hauteur d'un ruban, sans ses couleurs.
const TRACK: f32 = 14.0;

/// Sa clé TMDB ; `None` : un titre de la bibliothèque.
pub(super) fn key_of(card: &CardModel) -> Option<&str> {
    title_of(&card.item.id).map(|_| card.item.id.as_str())
}

/// Le titre tel que sa liste le redessinera s'il y revient.
pub(super) fn face_of(card: &CardModel) -> AbsentFace {
    let item = &card.item;
    AbsentFace {
        key: item.id.clone(),
        title: item.name.clone(),
        year: item.production_year,
        poster_url: card.poster_url.clone(),
        backdrop_url: card.banner_url.clone(),
        vote: item.community_rating,
        genres: item.genres.clone().unwrap_or_default(),
        runtime_minutes: item.run_time_ticks.map(|ticks| ticks as f64 / 600_000_000.0),
    }
}

/// Met un titre dans la liste ou l'en retire, chez Jellyfin ou — à la demande — sur le serveur ; faux : refusé.
pub(super) async fn write(client: &Client, list: UserList, target: &str, face: Option<AbsentFace>, on: bool) -> bool {
    let (toggle, kind) = match list {
        UserList::Watchlist => (UserDataToggle::Watchlist, MarkKind::Watchlist),
        UserList::Favorites => (UserDataToggle::Favorite, MarkKind::Like),
    };
    match face {
        Some(face) => ask::mark(client, face, kind, on).await == Some(on),
        None => set_user_data(client, toggle, target, on).await.is_ok(),
    }
}

/// Où il en est : ses mots et leur encre.
pub(super) fn state(key: &str, cx: &App) -> (String, Rgba) {
    let p = theme::palette();
    let Told { label, tone } = live::told(key, cx).unwrap_or_else(on_demand);
    let ink = match tone {
        ExtTone::Neutral => p.text_secondary,
        ExtTone::Info => p.status_info_fg,
        ExtTone::Success => p.status_success_fg,
        ExtTone::Warning => p.status_warning_fg,
    };
    (label, ink)
}

/// La page de l'extension qui le montre.
pub(super) fn open(key: &str, cx: &mut App) {
    let page = store::state(key, cx).and_then(|state| state.page.as_ref());
    if let Some(href) = page.map(|page| page.href.clone()) {
        route::navigate(href.as_str(), cx);
    }
}

/// À la place du ruban : un trait sans couleurs, long comme le film, que son arrivée remplit.
pub(super) fn track(key: &str, share: f32, cx: &App) -> Div {
    let p = theme::palette();
    let done = live::progress(key, cx).map(|done| {
        let part = div().h_full().rounded(px(3.0)).bg(p.accent);
        part.w(relative(done.clamp(0.0, 1.0)))
    });
    div()
        .w(relative(share))
        .h(px(TRACK))
        .rounded(px(3.0))
        .bg(p.fill_soft)
        .children(done)
}

/// « Demander » (ou « Demandé »), à la place de « Lire » ; rien quand il n'y a rien à demander.
pub(super) fn ask_button(card: &CardModel, cx: &App) -> Option<IconButton> {
    let (key, name) = (card.item.id.clone(), card.item.name.clone());
    let offer = store::state(&key, cx).and_then(|state| state.request.clone());
    let gesture = request_gesture(Some(&key), &name, offer.as_ref(), cx)?;
    let button = IconButton::new(SharedString::from(format!("watchlist.request.{key}")), gesture.glyph)
        .variant(ButtonVariant::Soft)
        .title(gesture.words)
        .disabled(gesture.on);
    Some(button.on_click(move |_: &ClickEvent, _, cx| {
        cx.stop_propagation();
        if let Some(offer) = &offer {
            request::request(&key, &name, offer, cx);
        }
    }))
}

impl ListPage {
    /// Les cartes des titres à la demande : leur état se demande, et leur habit suit ce qu'on en apprend.
    pub(super) fn dress_absents(&self, cx: &mut Context<Self>) {
        let absents: Vec<_> = (self.cards.iter())
            .filter(|card| key_of(card.read(cx).model()).is_some())
            .cloned()
            .collect();
        if absents.is_empty() {
            return;
        }
        let keys: Vec<String> = absents
            .iter()
            .map(|card| card.read(cx).model().item.id.clone())
            .collect();
        store::want(keys, cx);
        for card in absents {
            let model = card.read(cx).model().clone();
            let item = &model.item;
            let title = AbsentTitle {
                id: SharedString::from(item.id.clone()),
                name: &item.name,
                series: item.r#type == "Series",
                year: item.production_year.map(f64::from),
                subtitle: None,
                poster: model.poster_url.as_deref(),
                vote: item.community_rating,
                key: Some(&item.id),
                href: None,
                badge: None,
                // « À la demande » se dit : elle est parmi des titres qui sont là.
                variant: ExternalCardVariant::Reco,
                dismiss: None,
                width: 0.0,
                in_rail: false,
                unrolls: false,
            };
            let outside = told_of(&title, None, cx);
            let statuses = statuses(&item.id, cx);
            card.update(cx, |card, cx| {
                card.set_outside(outside, cx);
                card.set_statuses(&statuses, cx);
            });
        }
    }
}

/// Pourquoi ce côté de la liste est vide, quand l'autre ne l'est pas ; `None` : ce n'est pas le filtre. PUR.
pub(super) fn nothing(presence: ListPresence, counts: &PresenceCounts) -> Option<&'static str> {
    match presence {
        ListPresence::OnDemand if counts.unread => Some("mue:library.onDemandUnread"),
        ListPresence::OnDemand if counts.on_demand == 0 && counts.server > 0 => Some("mue:library.nothingOnDemand"),
        ListPresence::Server if counts.server == 0 && counts.on_demand > 0 => Some("mue:library.nothingOnServer"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use tentacle_gpui_kit::cards::outside::OutsideTitle;

    use super::*;

    fn card(id: &str) -> CardModel {
        let title = OutsideTitle {
            key: id.into(),
            name: "Dune".into(),
            year: Some(2021),
            poster_url: Some("https://image.tmdb.org/t/p/w500/d.jpg".into()),
            ..OutsideTitle::default()
        };
        title.model()
    }

    #[test]
    fn only_a_tmdb_key_is_on_demand() {
        assert_eq!(key_of(&card("movie:438631")), Some("movie:438631"));
        assert_eq!(key_of(&card("f27caa37e5142225cceded48f6553502")), None);
    }

    #[test]
    fn an_empty_side_says_why_and_never_that_all_is_here_when_nobody_answered() {
        let counts = |server, on_demand, unread| PresenceCounts {
            server,
            on_demand,
            on_demand_total: on_demand,
            unread,
        };
        let said = nothing(ListPresence::OnDemand, &counts(7, 0, false));
        assert_eq!(said, Some("mue:library.nothingOnDemand"));
        let said = nothing(ListPresence::OnDemand, &counts(7, 0, true));
        assert_eq!(said, Some("mue:library.onDemandUnread"));
        let said = nothing(ListPresence::Server, &counts(0, 2, false));
        assert_eq!(said, Some("mue:library.nothingOnServer"));
        assert_eq!(nothing(ListPresence::All, &counts(0, 0, true)), None);
        assert_eq!(nothing(ListPresence::OnDemand, &counts(0, 0, false)), None);
    }

    #[test]
    fn what_leaves_the_list_can_come_back_with_its_name_and_poster() {
        let face = face_of(&card("movie:438631"));
        assert_eq!(
            (face.key.as_str(), face.title.as_str(), face.year),
            ("movie:438631", "Dune", Some(2021))
        );
        assert!(face.poster_url.is_some_and(|url| url.ends_with("/d.jpg")));
    }
}
