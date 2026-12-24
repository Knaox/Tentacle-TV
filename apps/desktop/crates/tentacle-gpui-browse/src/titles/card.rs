//! LA CARTE d'un titre HORS bibliothèque (recherche, filmographie, saga, « Pour vous », accueil) : c'est LA carte
//! de l'app (`TitleCard`, `cards::outside` du kit) — elle s'ouvre dans une rangée, joue sa bande-annonce, prend ses
//! couleurs. Ici, ce qu'une extension dit du titre, dans ses mots : sa pastille, son offre, sa page, son résumé ; et
//! ses gestes — demander, garder à son arrivée, aimer, ne plus proposer, voir sa page —, dans l'ordre du moteur.
use std::rc::Rc;

use gpui::{App, Entity, SharedString, Window, px};
use tentacle_client::{CardTrayExtra, ExtBadge, ExternalCardOverlay, ExternalCardVariant, MarkKind, TitleRequestOffer};
use tentacle_gpui_kit::cards::outside::{
    Hand, Outside, OutsideAct, OutsideFace, OutsideGesture, OutsideTitle, TitleRef, title_of,
};
use tentacle_gpui_kit::cards::{CardShape, TitleCard};
use tentacle_gpui_kit::{Icon, i18n, route};

use super::badge::{badge_of, on_demand_badge};
use super::{request, store};

/// « Ne plus me proposer », rejoué par la page qui sait le faire.
pub type Dismiss = Rc<dyn Fn(&mut App)>;

/// Un titre absent, tel que sa page le connaît ; le reste (état, offre, résumé, marques, note) se lit au `store`.
pub struct AbsentTitle<'a> {
    /// Son nom dans l'arbre et au banc : unique dans la page.
    pub id: SharedString,
    pub name: &'a str,
    pub series: bool,
    pub year: Option<f64>,
    /// Sa petite ligne, quand l'extension en donne une ; sinon son année.
    pub subtitle: Option<&'a str>,
    pub poster: Option<&'a str>,
    /// Sa note publique.
    pub vote: Option<f64>,
    /// Sa clé TMDB (« movie:603 ») : sans elle, ni état, ni geste, ni bande-annonce.
    pub key: Option<&'a str>,
    /// La page de l'extension qui le montre ; sinon celle que son état donne.
    pub href: Option<&'a str>,
    /// Sa pastille, tant que son état n'en dit pas une autre.
    pub badge: Option<&'a ExtBadge>,
    /// `Reco` : « À la demande », et « Ne plus me proposer ».
    pub variant: ExternalCardVariant,
    pub dismiss: Option<Dismiss>,
    pub width: f32,
    /// Dans une rangée : elle s'y ouvre.
    pub in_rail: bool,
    /// Dans une grille où elle s'ouvre d'elle-même (la filmographie d'une personne).
    pub unrolls: bool,
}

/// La carte de ce titre, gardée tant que sa page la dessine.
pub fn absent_card(title: AbsentTitle<'_>, window: &mut Window, cx: &mut App) -> Entity<TitleCard> {
    let state = title.key.and_then(|key| store::state(key, cx)).cloned();
    let page = state.as_ref().and_then(|state| state.page.as_ref());
    let href = title.href.or(page.map(|page| page.href.as_str())).map(str::to_owned);
    let offer = state.as_ref().and_then(|state| state.request.clone());
    let badge = state.as_ref().and_then(|state| state.badge.as_ref()).or(title.badge);
    let year = title.year.map(|year| format!("{year:.0}"));
    let identity = title.key.and_then(title_of);
    let badges = match title.variant {
        ExternalCardVariant::Reco => vec![on_demand_badge(badge)],
        ExternalCardVariant::Poster => badge.map(badge_of).into_iter().collect(),
    };
    let overlay = store::overlay(title.variant, cx).cloned();
    let known = identity.is_some();
    let face = OutsideFace {
        title: identity,
        caption: caption(&title, year.clone(), href.is_some(), cx),
        facts: facts(year, identity, title.series),
        states: Vec::new(),
        badges,
        gestures: gestures(&title, overlay.as_ref(), offer.as_ref(), href.is_some(), cx),
        stars: overlay
            .filter(|overlay| overlay.rate && known)
            .map(|_| title.key.and_then(|key| store::score(key, cx))),
        opens: href.is_some(),
        bare: false,
        foot: 0.0,
        revision: 0,
    };
    let model = OutsideTitle {
        key: title.id.to_string(),
        name: title.name.to_owned(),
        series: identity.map_or(title.series, |title| title.is_series()),
        year: title.year.map(|year| year as i32),
        overview: state.and_then(|state| state.overview),
        poster_url: title.poster.map(str::to_owned),
        vote: title.vote,
        ..OutsideTitle::default()
    };
    let hand = hand(title.key.map(str::to_owned), offer, href, title.dismiss);
    let (in_rail, unrolls) = (title.in_rail, title.unrolls);
    let card = TitleCard::outside(
        title.id,
        (model.model(), Outside::new(face, hand)),
        CardShape::Poster,
        |card| match (in_rail, unrolls) {
            (true, _) => card.in_rail(),
            (_, true) => card.unrolls(),
            _ => card,
        },
        window,
        cx,
    );
    card.update(cx, |card, cx| card.set_width(px(title.width), cx));
    card
}

/// « 2021 · Film ».
fn facts(year: Option<String>, identity: Option<TitleRef>, series: bool) -> String {
    let series = identity.map_or(series, |title| title.is_series());
    let kind = i18n::tr(if series { "common:series" } else { "common:movie" });
    year.into_iter().chain([kind]).collect::<Vec<_>>().join(" · ")
}

/// Sa petite ligne ; « — indisponible » quand aucune extension ne sait le montrer.
fn caption(title: &AbsentTitle<'_>, year: Option<String>, opens: bool, cx: &App) -> Vec<String> {
    let line = title.subtitle.map(str::to_owned).or(year);
    // Tant que l'extension n'a pas répondu, on ne sait pas : rien ne se dit, rien ne se dédit.
    let lost = !opens && title.key.is_none_or(|key| store::answered(key, cx));
    if !lost {
        return line.into_iter().collect();
    }
    vec![format!(
        "{} — {}",
        line.unwrap_or_default(),
        i18n::tr("reco:unavailableHint")
    )]
}

fn gesture(id: &'static str, label: String, glyph: Icon, on: bool) -> OutsideGesture {
    OutsideGesture {
        id: SharedString::from(id),
        words: String::new(),
        label,
        glyph,
        leads: false,
        on,
        busy: false,
    }
}

/// Ses gestes, dans l'ordre que le moteur rend (`ExternalCardOverlay`) ; tant qu'il n'a pas répondu, « Demander »
/// et sa page. PUR, hors de la mémoire des marques.
fn gestures(
    title: &AbsentTitle<'_>,
    overlay: Option<&ExternalCardOverlay>,
    offer: Option<&TitleRequestOffer>,
    opens: bool,
    cx: &App,
) -> Vec<OutsideGesture> {
    let ask = offer.map(|offer| OutsideGesture {
        words: offer.label.clone(),
        leads: true,
        ..gesture(
            "request",
            format!("{} — {}", offer.label, title.name),
            Icon::PlusBold,
            false,
        )
    });
    let mut acts: Vec<OutsideGesture> = ask.into_iter().collect();
    if let (Some(overlay), Some(key)) = (overlay, title.key) {
        let [watchlist, favorite] = store::marks(key, cx);
        if overlay.watchlist {
            let (words, glyph) = if watchlist {
                ("cards:removeFromWatchlistOnArrival", Icon::BookmarkSimpleFill)
            } else {
                ("cards:addToWatchlistOnArrival", Icon::BookmarkSimple)
            };
            acts.push(gesture("watchlist", i18n::tr(words), glyph, watchlist));
        }
        if overlay.favorite {
            let (words, glyph) = if favorite {
                ("cards:removeFromFavoritesOnArrival", Icon::HeartFill)
            } else {
                ("cards:addToFavoritesOnArrival", Icon::Heart)
            };
            acts.push(gesture("favorite", i18n::tr(words), glyph, favorite));
        }
        if title.dismiss.is_some() && overlay.extras.contains(&CardTrayExtra::Dismiss) {
            acts.push(gesture("dismiss", i18n::tr("cards:dismiss"), Icon::EyeSlash, false));
        }
    }
    if opens {
        acts.push(gesture("details", i18n::tr("cards:moreInfo"), Icon::Info, false));
    }
    acts
}

/// La main qui reçoit ses gestes.
fn hand(key: Option<String>, offer: Option<TitleRequestOffer>, href: Option<String>, dismiss: Option<Dismiss>) -> Hand {
    let open = move |cx: &mut App| {
        if let Some(href) = &href {
            route::navigate(href.as_str(), cx);
        }
    };
    Rc::new(move |act, cx| {
        let key = key.as_deref();
        match (act, key) {
            (OutsideAct::Open, _) => open(cx),
            (OutsideAct::Aimed, Some(key)) => {
                // Le survol du moteur (une fois pour toutes les cartes), puis la note du compte.
                store::want(None::<String>, cx);
                store::learn_score(key, cx);
            }
            (OutsideAct::Rate(score), Some(key)) => store::rate(key, score, cx),
            (OutsideAct::Gesture(id), key) => match (id.as_ref(), key, &offer) {
                ("details", ..) => open(cx),
                ("dismiss", ..) => dismiss.iter().for_each(|dismiss| dismiss(cx)),
                ("request", Some(key), Some(offer)) => request::from_store(key, offer, cx),
                ("watchlist", Some(key), _) => store::toggle(key, MarkKind::Watchlist, cx),
                ("favorite", Some(key), _) => store::toggle(key, MarkKind::Like, cx),
                _ => {}
            },
            (OutsideAct::Aimed | OutsideAct::Rate(_), None) => {}
        }
    })
}
