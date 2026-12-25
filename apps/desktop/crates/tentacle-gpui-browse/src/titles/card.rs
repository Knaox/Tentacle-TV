//! LA CARTE d'un titre HORS bibliothèque (recherche, filmographie, saga, « Pour vous », accueil) : c'est LA carte
//! de l'app (`TitleCard`, `cards::outside` du kit) — elle s'ouvre dans une rangée, joue sa bande-annonce, prend ses
//! couleurs. Ici, ce qu'une extension dit du titre, dans ses mots : sa pastille, son offre, sa page, son résumé ; et
//! ses gestes — demander, Ma liste, J'aime, ne plus proposer, voir sa page —, dans l'ordre du moteur, avec les mots et
//! les icônes d'un titre présent : dans Ma liste, il y est tout de suite, « à la demande ».
use std::rc::Rc;

use gpui::{App, Entity, SharedString, Window, px};
use tentacle_client::{
    AbsentFace, CardStatusKind, CardTrayExtra, ExtBadge, ExternalCardOverlay, ExternalCardVariant, MarkKind,
    TitleRequestOffer,
};
use tentacle_gpui_kit::cards::outside::{
    Hand, Outside, OutsideAct, OutsideFace, OutsideGesture, OutsideTitle, TitleRef, title_of,
};
use tentacle_gpui_kit::cards::tray::{toggle_glyph, toggle_label_key};
use tentacle_gpui_kit::cards::{CardShape, TitleCard};
use tentacle_gpui_kit::{Icon, i18n, route};

use super::badge::{badge_of, on_demand};
use super::live::{self, Told};
use super::{marks, request, store};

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

/// Ce que sa carte montre et fait : les faits, la pastille, les gestes, et la main qui les reçoit.
pub fn told_of(title: &AbsentTitle<'_>, dismiss: Option<Dismiss>, cx: &App) -> Outside {
    let state = title.key.and_then(|key| store::state(key, cx));
    let page = state.and_then(|state| state.page.as_ref());
    let href = title.href.or(page.map(|page| page.href.as_str())).map(str::to_owned);
    let offer = state.and_then(|state| state.request.clone());
    let given = title.badge.map(|badge| Told {
        label: badge.label.clone(),
        tone: badge.tone,
    });
    let told = title.key.and_then(|key| live::told(key, cx)).or(given);
    let year = title.year.map(|year| format!("{year:.0}"));
    let identity = title.key.and_then(title_of);
    let told = match title.variant {
        ExternalCardVariant::Reco => told.or_else(|| Some(on_demand())),
        ExternalCardVariant::Poster => told,
    };
    let overlay = store::overlay(title.variant, cx);
    let known = identity.is_some();
    let face = OutsideFace {
        title: identity,
        caption: caption(title, year.clone(), href.is_some(), cx),
        facts: facts(year, identity, title.series),
        states: Vec::new(),
        badges: told.as_ref().map(badge_of).into_iter().collect(),
        gestures: gestures(title, overlay, offer.as_ref(), (href.is_some(), dismiss.is_some()), cx),
        stars: overlay
            .filter(|overlay| overlay.rate && known)
            .map(|_| title.key.and_then(|key| store::score(key, cx))),
        opens: href.is_some(),
        bare: false,
        foot: 0.0,
        revision: 0,
    };
    Outside::new(face, hand(title.face(), offer, href, dismiss))
}

/// La carte de ce titre, gardée tant que sa page la dessine.
pub fn absent_card(mut title: AbsentTitle<'_>, window: &mut Window, cx: &mut App) -> Entity<TitleCard> {
    let dismiss = title.dismiss.take();
    let outside = told_of(&title, dismiss, cx);
    let state = title.key.and_then(|key| store::state(key, cx));
    let model = OutsideTitle {
        key: title.id.to_string(),
        name: title.name.to_owned(),
        series: title.is_series(),
        year: title.year.map(|year| year as i32),
        overview: state.and_then(|state| state.overview.clone()),
        poster_url: title.poster.map(str::to_owned),
        vote: title.vote,
        ..OutsideTitle::default()
    };
    let (in_rail, unrolls) = (title.in_rail, title.unrolls);
    let card = TitleCard::outside(
        title.id,
        (model.model(), outside),
        CardShape::Poster,
        |card| match (in_rail, unrolls) {
            (true, _) => card.in_rail(),
            (_, true) => card.unrolls(),
            _ => card,
        },
        window,
        cx,
    );
    let statuses = title.key.map(|key| statuses(key, cx)).unwrap_or_default();
    card.update(cx, |card, cx| {
        card.set_width(px(title.width), cx);
        card.set_statuses(&statuses, cx);
    });
    card
}

/// Ma liste, J'aime : ce que le compte a posé sur ce titre.
pub(crate) fn statuses(key: &str, cx: &App) -> Vec<CardStatusKind> {
    let kinds = [CardStatusKind::Watchlist, CardStatusKind::Favorite];
    let on = kinds.into_iter().zip(marks::marks(key, cx)).filter(|(_, on)| *on);
    on.map(|(kind, _)| kind).collect()
}

impl AbsentTitle<'_> {
    fn is_series(&self) -> bool {
        let identity = self.key.and_then(title_of);
        identity.map_or(self.series, |title| title.is_series())
    }

    /// Le titre tel que Ma liste le redessinera ; `None` : sans clé TMDB, il ne s'y met pas.
    fn face(&self) -> Option<AbsentFace> {
        Some(AbsentFace {
            key: self.key?.to_owned(),
            title: self.name.to_owned(),
            year: self.year.map(|year| year as i32),
            poster_url: self.poster.map(str::to_owned),
            vote: self.vote,
            ..AbsentFace::default()
        })
    }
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

/// « Demander », avec les mots de l'extension ; demandé d'ici, le même bouton le dit et ne fait plus rien.
pub(crate) fn request_gesture(
    key: Option<&str>,
    name: &str,
    offer: Option<&TitleRequestOffer>,
    cx: &App,
) -> Option<OutsideGesture> {
    if key.is_some_and(|key| live::requested(key, cx)) {
        let words = i18n::tr("mue:absent.requested");
        return Some(OutsideGesture {
            words: words.clone(),
            leads: true,
            ..gesture("request", format!("{words} — {name}"), Icon::CheckBold, true)
        });
    }
    offer.map(|offer| OutsideGesture {
        words: offer.label.clone(),
        leads: true,
        ..gesture("request", format!("{} — {name}", offer.label), Icon::PlusBold, false)
    })
}

/// Ma liste ou J'aime : les mots et le glyphe d'un titre présent.
pub(crate) fn toggle_gesture(kind: CardStatusKind, on: bool) -> OutsideGesture {
    let (label, glyph) = (i18n::tr(toggle_label_key(kind, on)), toggle_glyph(kind, on));
    gesture(kind.as_str(), label, glyph, on)
}

/// Ses gestes, dans l'ordre que le moteur rend (`ExternalCardOverlay`) ; tant qu'il n'a pas répondu, « Demander »
/// et sa page.
fn gestures(
    title: &AbsentTitle<'_>,
    overlay: Option<&ExternalCardOverlay>,
    offer: Option<&TitleRequestOffer>,
    (opens, dismisses): (bool, bool),
    cx: &App,
) -> Vec<OutsideGesture> {
    let ask = request_gesture(title.key, title.name, offer, cx);
    let mut acts: Vec<OutsideGesture> = ask.into_iter().collect();
    if let (Some(overlay), Some(key)) = (overlay, title.key) {
        let [watchlist, favorite] = marks::marks(key, cx);
        if overlay.watchlist {
            acts.push(toggle_gesture(CardStatusKind::Watchlist, watchlist));
        }
        if overlay.favorite {
            acts.push(toggle_gesture(CardStatusKind::Favorite, favorite));
        }
        if dismisses && overlay.extras.contains(&CardTrayExtra::Dismiss) {
            acts.push(gesture("dismiss", i18n::tr("cards:dismiss"), Icon::EyeSlash, false));
        }
    }
    if opens {
        acts.push(gesture("details", i18n::tr("cards:moreInfo"), Icon::Info, false));
    }
    acts
}

/// La main qui reçoit ses gestes.
fn hand(
    face: Option<AbsentFace>,
    offer: Option<TitleRequestOffer>,
    href: Option<String>,
    dismiss: Option<Dismiss>,
) -> Hand {
    let open = move |cx: &mut App| {
        if let Some(href) = &href {
            route::navigate(href.as_str(), cx);
        }
    };
    Rc::new(move |act, cx| match (act, &face) {
        (OutsideAct::Open, _) => open(cx),
        (OutsideAct::Aimed, Some(face)) => {
            // Le survol du moteur (une fois pour toutes les cartes), puis la note du compte.
            store::want(None::<String>, cx);
            store::learn_score(&face.key, cx);
        }
        (OutsideAct::Rate(score), Some(face)) => store::rate(&face.key, score, cx),
        (OutsideAct::Gesture(id), face) => match (id.as_ref(), face) {
            ("details", _) => open(cx),
            ("dismiss", _) => dismiss.iter().for_each(|dismiss| dismiss(cx)),
            ("request", Some(face)) => {
                if let Some(offer) = &offer {
                    request::request(&face.key, &face.title, offer, cx);
                }
            }
            ("watchlist", Some(face)) => marks::toggle(face.clone(), MarkKind::Watchlist, cx),
            ("favorite", Some(face)) => marks::toggle(face.clone(), MarkKind::Like, cx),
            _ => {}
        },
        (OutsideAct::Aimed | OutsideAct::Rate(_), None) => {}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_toggles_wear_the_words_and_the_icons_of_a_title_that_is_here() {
        let off = toggle_gesture(CardStatusKind::Watchlist, false);
        assert_eq!(
            (off.id.as_ref(), off.glyph, off.on),
            ("watchlist", Icon::BookmarkSimple, false)
        );
        assert_eq!(off.label, i18n::tr("cards:addToWatchlist"));
        let on = toggle_gesture(CardStatusKind::Favorite, true);
        assert_eq!((on.id.as_ref(), on.glyph, on.on), ("favorite", Icon::HeartFill, true));
        assert_eq!(on.label, i18n::tr("cards:removeFromFavorites"));
    }
}
