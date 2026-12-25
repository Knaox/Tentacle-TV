//! UNE CASE QUI MONTRE UN TITRE : c'est LA carte de l'app (`TitleCard`, `cards::outside` du kit). Dans une rangée elle
//! s'ouvre et ses voisines s'écartent ; dans une grille elle se lève ; sa bande-annonce s'y joue (`subject`), dans ses
//! couleurs. Ici, ce que la case déclare devient ce que la carte porte : son image (qui reprend ses couleurs), ses
//! pastilles, son bandeau, ses lignes, ses gestes — rejoués au volet de la vue.
use std::rc::Rc;

use gpui::{Context, Entity, SharedString, WeakEntity, Window, px};
use tentacle_client::{ViewAction, ViewActionTone, ViewDo, ViewGridItem, ViewTitleAct};
use tentacle_gpui_kit::cards::outside::{
    Hand, Outside, OutsideAct, OutsideBadge, OutsideFace, OutsideGesture, OutsideTitle, title_of,
};
use tentacle_gpui_kit::cards::{self, TitleCard};
use tentacle_gpui_kit::{Icon, i18n};

use super::buttons::label_of;
use super::card::CardShape;
use super::card_band::BAND_HEIGHT;
use super::title_dress::dress;
use super::tray::{pressed_glyph, rate_title};
use crate::act::run_key;
use crate::pane::Pane;
use crate::{look, media, summaries};

/// La case est-elle un titre, à montrer sur la carte de l'app ? Une affiche ou une vignette qui a une image et mène
/// quelque part ; en mode sélection, elle redevient une case à cocher.
pub(super) fn is_title(item: &ViewGridItem, shape: CardShape, selecting: bool) -> bool {
    let framed = matches!(shape, CardShape::Poster | CardShape::Landscape) && item.image.is_some();
    framed && !selecting && (item.subject.is_some() || item.open.is_some() || item.primary.is_some())
}

/// La légende d'une case, « Au cinéma le 16 déc. · 2026 » : la sortie, puis l'année. Le volet dit l'année dans ses
/// faits. Sans année au bout, la légende entière est la sortie. PUR.
fn split_year(subtitle: &str) -> (Option<&str>, Option<&str>) {
    let (release, last) = subtitle
        .rsplit_once(" · ")
        .map_or((None, subtitle.trim()), |(release, last)| {
            (Some(release.trim()), last.trim())
        });
    if last.len() == 4 && last.bytes().all(|byte| byte.is_ascii_digit()) {
        (release.filter(|release| !release.is_empty()), Some(last))
    } else {
        (Some(subtitle.trim()).filter(|subtitle| !subtitle.is_empty()), None)
    }
}

/// Les gestes de la case, dans son ordre : l'action principale, les autres du même ton, puis les ronds. Ceux qui n'ont
/// pas d'icône reviennent à part (le menu « ⋯ »).
fn gestures(item: &ViewGridItem, busy: impl Fn(&ViewAction) -> bool) -> (Vec<OutsideGesture>, Vec<ViewAction>) {
    let (mut acts, mut plain) = (Vec::new(), Vec::new());
    let primary = item.primary.iter().map(|action| (action, true));
    for (action, first) in primary.chain(item.actions.iter().map(|action| (action, false))) {
        // Les étoiles notent.
        let rates = matches!(
            &action.action,
            ViewDo::Title {
                act: ViewTitleAct::Rate,
                ..
            }
        );
        if action.disabled || rates {
            continue;
        }
        let plays = matches!(
            &action.action,
            ViewDo::Title {
                act: ViewTitleAct::Play,
                ..
            }
        );
        let leads = first || action.tone == ViewActionTone::Primary;
        let glyph = match (first, plays) {
            (true, true) => Some(Icon::PlayFill),
            (true, false) => Some(Icon::PlusBold),
            _ => look::action_glyph(action).or(leads.then_some(Icon::PlusBold)),
        };
        let Some(glyph) = glyph else {
            plain.push(action.clone());
            continue;
        };
        let (words, on) = (label_of(action, None), action.pressed == Some(true));
        acts.push(OutsideGesture {
            id: SharedString::from(action.id.clone()),
            label: if leads {
                format!("{words} — {}", item.title)
            } else {
                words.clone()
            },
            words,
            glyph: if on { pressed_glyph(glyph) } else { glyph },
            leads,
            on,
            busy: busy(action),
        });
    }
    (acts, plain)
}

/// Le geste « voir sa fiche » : le clic de la carte, dit par un bouton.
const DETAILS: &str = "view-details";

/// La main qui reçoit les gestes de la carte et les rejoue au volet.
fn hand(pane: WeakEntity<Pane>, scope: String, item: ViewGridItem) -> Hand {
    let rated = rate_title(&item).map(str::to_owned);
    Rc::new(move |act, cx| {
        let run = |action: &ViewAction, cx: &mut gpui::App| {
            let _ = pane.update(cx, |pane, cx| pane.act(action, &scope, Default::default(), None, cx));
        };
        match act {
            OutsideAct::Aimed => {
                summaries::want(item.subject.as_deref(), cx);
                let _ = pane.update(cx, |pane, cx| {
                    pane.aim(item.open.as_ref(), cx);
                    if let Some(title) = &rated {
                        pane.learn_score(title, cx);
                    }
                });
            }
            OutsideAct::Open => item.open.iter().for_each(|open| run(open, cx)),
            OutsideAct::Gesture(id) if id == DETAILS => item.open.iter().for_each(|open| run(open, cx)),
            OutsideAct::Gesture(id) => {
                let mut all = item.primary.iter().chain(&item.actions);
                if let Some(action) = all.find(|action| action.id == id.as_ref()) {
                    run(action, cx);
                }
            }
            OutsideAct::Rate(half) => {
                if let Some(title) = &rated {
                    let _ = pane.update(cx, |pane, cx| pane.pick_score(title, half, cx));
                }
            }
        }
    })
}

/// Où et comment la carte se pose.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub shape: CardShape,
    pub width: f32,
    /// Dans une rangée : elle s'y ouvre. Sinon l'écart entre deux colonnes de sa grille.
    pub row: bool,
    pub gap: f32,
    /// Sa place dans une grille qui se déroule.
    pub seat: Option<cards::Seat>,
    /// Le pourcentage écrit sur l'affiche qui arrive.
    pub figure: Option<f64>,
    /// Le volet écrit lui-même la légende.
    pub bare: bool,
}

impl Pane {
    /// La carte de cette case.
    pub(super) fn title_card(
        &mut self,
        scope: &str,
        item: &ViewGridItem,
        spot: Spot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TitleCard> {
        let Spot {
            shape,
            width,
            row,
            gap,
            seat,
            figure,
            bare,
        } = spot;
        let identity = item.subject.as_deref().and_then(title_of);
        let (release, year) = item.subtitle.as_deref().map_or((None, None), split_year);
        let kind = identity.map(|title| {
            i18n::tr(if title.is_series() {
                "common:series"
            } else {
                "common:movie"
            })
        });
        // « Film · 2026 » : le type est déjà dans les faits.
        let release = release.filter(|release| kind.as_ref().is_none_or(|kind| !release.eq_ignore_ascii_case(kind)));
        let facts: Vec<String> = match &kind {
            Some(kind) => year.map(str::to_owned).into_iter().chain([kind.clone()]).collect(),
            None => item.subtitle.iter().cloned().collect(),
        };
        let states = release.filter(|_| kind.is_some()).map(str::to_owned).into_iter();
        let (gestures, plain) = gestures(item, |action| self.running.contains(&run_key(scope, &action.id)));
        let opens = item.open.as_ref().is_some_and(|open| !open.disabled);
        let details = opens.then(|| OutsideGesture {
            id: DETAILS.into(),
            words: String::new(),
            label: i18n::tr("cards:moreInfo"),
            glyph: Icon::Info,
            leads: false,
            on: false,
            busy: false,
        });
        let share = arriving(item, shape);
        let image = item.image.as_ref().and_then(|image| media::shown_url(image, cx));
        let landscape = shape == CardShape::Landscape;
        // Son fond 16:9 : une image d'un hôte déclaré, ou servie par l'extension.
        let wide = item.backdrop.as_ref().and_then(|image| media::shown_url(image, cx));
        let face = OutsideFace {
            title: identity,
            caption: item.subtitle.iter().chain(&item.lines).cloned().collect(),
            facts: facts.join(" · "),
            states: states.chain(item.lines.iter().cloned()).take(2).collect(),
            badges: badges(item, figure.is_some()),
            gestures: gestures.into_iter().chain(details).collect(),
            stars: rate_title(item).map(super::card_stars::score_of),
            opens,
            bare,
            foot: if item.band.is_some() { BAND_HEIGHT } else { 0.0 },
            // Une part de couleurs, une progression, un menu : ce que l'habillage montre et que la carte ne lit pas.
            revision: (share.unwrap_or(2.0) * 10_000.0) as u64 + u64::from(self.ui.menu.is_some()),
        };
        let model = OutsideTitle {
            key: scope.to_owned(),
            name: item.title.clone(),
            series: identity.is_some_and(|title| title.is_series()),
            year: year.and_then(|year| year.parse().ok()),
            overview: summaries::of(item.subject.as_deref(), cx),
            banner_url: if landscape { image.clone() } else { wide },
            poster_url: image.filter(|_| !landscape),
            logo_url: None,
            vote: item.rating.filter(|_| share.is_none()),
        };
        let pane = cx.entity().downgrade();
        let outside = Outside::new(face, hand(pane.clone(), scope.to_owned(), item.clone()));
        let outside = outside.dressed(dress(pane, scope, item, (share, figure), plain));
        let format = if landscape {
            cards::CardShape::Landscape
        } else {
            cards::CardShape::Poster
        };
        let bar = self.ui.sticky.is_some().then(|| self.ui.sticky_bottom.clone());
        let card = TitleCard::outside(
            look::id(scope, "title"),
            (model.model(), outside),
            format,
            |card| {
                if row {
                    card.in_rail()
                } else {
                    card.grid_gap(gap).under(bar)
                }
            },
            window,
            cx,
        );
        card.update(cx, |card, cx| {
            card.set_seat(seat);
            card.set_width(px(width), cx);
        });
        card
    }
}

/// La part des couleurs qu'une affiche a déjà, tant qu'elle arrive.
fn arriving(item: &ViewGridItem, shape: CardShape) -> Option<f64> {
    let coming = item.reveal.or(item.band.as_ref().and_then(|band| band.value));
    coming.filter(|share| *share < 1.0 && shape == CardShape::Poster)
}

/// Ses pastilles ; le pourcentage d'une affiche qui arrive prend leur coin.
fn badges(item: &ViewGridItem, arriving: bool) -> Vec<OutsideBadge> {
    let shown = item.badges.iter().filter(|_| !arriving);
    let badge = shown.map(|badge| OutsideBadge {
        label: badge.label.clone(),
        ink: super::card_band::media_tone(badge.tone),
    });
    badge.collect()
}

#[cfg(test)]
mod tests {
    use super::split_year;

    #[test]
    fn the_caption_gives_its_year_to_the_facts_and_its_release_to_the_state_line() {
        assert_eq!(
            split_year("Au cinéma le 16 déc. · 2026"),
            (Some("Au cinéma le 16 déc."), Some("2026"))
        );
        assert_eq!(split_year("2026"), (None, Some("2026")));
        assert_eq!(
            split_year("En streaming · Sortie le 2 déc."),
            (Some("En streaming · Sortie le 2 déc."), None)
        );
        assert_eq!(split_year("Au cinéma"), (Some("Au cinéma"), None));
        assert_eq!(split_year(""), (None, None));
    }
}
