//! L'APERÇU d'une carte hors bibliothèque de « Pour vous », de l'accueil et de la saga — `RecoCard`
//! (`useCardPreview` par la clé TMDB, `disabled: !openable`) et `ExternalResultCard` : la bande-annonce
//! que le serveur connaît se joue au survol prolongé, dans la mini-carte du kit
//! (`cards::preview::external`, la même machine que la bibliothèque). Son plateau : « Demander » au
//! ton de marque s'il est offert, Ma liste à l'arrivée, J'aime, « Ne plus me proposer » d'une
//! recommandation ; un clic l'ouvre sur la page du titre chez l'extension. Sans page où aller,
//! aucune enveloppe : la carte ne promet rien.
use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, IntoElement, SharedString};
use tentacle_client::{MarkKind, TitleRequestOffer};
use tentacle_gpui_kit::cards::preview::external::{MiniAct, MiniButton, MiniContent, MiniTone, PreviewCard, title_of};
use tentacle_gpui_kit::{Icon, i18n, route};

use super::{request, store};

/// « Ne plus me proposer » d'une recommandation, rejoué par la page qui sait le faire.
pub type Dismiss = Rc<dyn Fn(&mut App)>;

/// Ce que la mini-carte dit du titre.
pub struct PreviewArgs<'a> {
    /// L'identité de la carte (celle de son plateau : ses zones de commande).
    pub id: &'a SharedString,
    /// La clé TMDB (« movie:603 »).
    pub key: &'a str,
    pub name: &'a str,
    pub still: Option<String>,
    pub year: Option<String>,
    pub width: f32,
    /// La page du titre chez l'extension.
    pub href: String,
    pub offer: Option<TitleRequestOffer>,
    /// « Ne plus me proposer » d'une recommandation.
    pub dismiss: Option<Dismiss>,
}

fn quiet(id: &str, label: String, glyph: Icon, active: bool, on_click: MiniAct) -> MiniButton {
    MiniButton {
        id: SharedString::from(id.to_owned()),
        label,
        glyph,
        tone: MiniTone::Quiet,
        active,
        on_click,
    }
}

/// La carte enveloppée de son aperçu ; sans identité TMDB lisible, telle quelle.
pub fn with_preview(card: AnyElement, args: PreviewArgs<'_>, cx: &App) -> AnyElement {
    let Some(title) = title_of(args.key) else {
        return card;
    };
    let mut buttons = Vec::new();
    if let Some(offer) = args.offer {
        let label = format!("{} — {}", offer.label, args.name);
        let click = Rc::new(request::store_click(args.key, offer));
        buttons.push(MiniButton {
            id: SharedString::from("request"),
            label,
            glyph: Icon::PlusBold,
            tone: MiniTone::Brand,
            active: false,
            on_click: Rc::new(move |window, cx| click(&ClickEvent::Mouse(Default::default()), window, cx)),
        });
    }
    let [watchlist, favorite] = store::marks(args.key, cx);
    let mark = |kind: MarkKind| -> MiniAct {
        let key = args.key.to_owned();
        Rc::new(move |_, cx| store::toggle(&key, kind, cx))
    };
    let watchlist_key = if watchlist {
        "cards:removeFromWatchlistOnArrival"
    } else {
        "cards:addToWatchlistOnArrival"
    };
    let favorite_key = if favorite {
        "cards:removeFromFavoritesOnArrival"
    } else {
        "cards:addToFavoritesOnArrival"
    };
    let watchlist_glyph = if watchlist {
        Icon::BookmarkSimpleFill
    } else {
        Icon::BookmarkSimple
    };
    let favorite_glyph = if favorite { Icon::HeartFill } else { Icon::Heart };
    buttons.push(quiet(
        "watchlist",
        i18n::tr(watchlist_key),
        watchlist_glyph,
        watchlist,
        mark(MarkKind::Watchlist),
    ));
    buttons.push(quiet(
        "favorite",
        i18n::tr(favorite_key),
        favorite_glyph,
        favorite,
        mark(MarkKind::Like),
    ));
    if let Some(dismiss) = args.dismiss {
        let on_click: MiniAct = Rc::new(move |_, cx| dismiss(cx));
        buttons.push(quiet(
            "dismiss",
            i18n::tr("cards:dismiss"),
            Icon::EyeSlash,
            false,
            on_click,
        ));
    }
    let href = args.href;
    let content = MiniContent {
        name: args.name.to_owned(),
        still: args.still,
        year: args.year,
        with_kind: false,
        vote: None,
        detail: None,
        buttons,
        stars: None,
        on_open: Some(Rc::new(move |_, cx| route::navigate(href.as_str(), cx))),
    };
    let frame = (args.width, args.width * 1.5);
    PreviewCard::new(
        SharedString::from(format!("{}.preview", args.id)),
        args.key.to_owned(),
        title,
        frame,
        card,
        content,
    )
    // Le plateau de la carte relève ses zones sous l'identité de la carte (`card_hover.rs`).
    .controls(args.id.to_string())
    .into_any_element()
}
