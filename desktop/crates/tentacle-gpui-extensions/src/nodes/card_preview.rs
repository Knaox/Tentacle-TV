//! Ce que la MINI-CARTE d'aperçu d'une case porte — le bandeau de `PreviewPanel.tsx` de l'extension de demandes sous
//! CEF, tiré de ce que la case déclare : son plateau (l'action principale en tête — « Demander »,
//! « Choisir les saisons » au ton de marque, « Regarder » en disque blanc —, puis ses gestes qui
//! ont une icône, ceux du plateau de la case), son titre et à sa droite les ÉTOILES de la note du
//! compte (`StarsInput` `sm`, `onMedia` : celles du survol de la case, `card_stars`), son année, sa
//! note publique, sa ligne d'état, son fond 16:9 (sinon son affiche) ; « Plus d'infos » ouvre ce que la case ouvre. La
//! mini-carte elle-même, sa machine et sa vidéo sont celles du kit (`cards::preview::external`).
use std::rc::Rc;

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, WeakEntity, Window};
use tentacle_client::{ViewAction, ViewDo, ViewGridItem, ViewTitleAct};
use tentacle_gpui_kit::cards::preview::external::{
    self, MiniAct, MiniButton, MiniContent, MiniStars, MiniTone, PreviewCard,
};
use tentacle_gpui_kit::{Icon, i18n};

use super::buttons::label_of;
use super::card::CardShape;
use super::tray::rate_title;
use crate::look;
use crate::pane::Pane;

/// Le geste rejoué au volet de la case (son état « en vol », sa relecture : ceux de la case).
fn run(pane: &WeakEntity<Pane>, action: &ViewAction, scope: &str) -> MiniAct {
    let (pane, action, scope) = (pane.clone(), action.clone(), scope.to_owned());
    Rc::new(move |_, cx| {
        let _ = pane.update(cx, |pane, cx| pane.act(&action, &scope, Default::default(), None, cx));
    })
}

/// Les étoiles de la mini-carte : celles de la case, sous leur propre portée (le cran visé dans la
/// mini-carte ne s'allume pas sur la case qu'elle couvre). Le volet n'est pas en cours de rendu
/// quand la mini-carte se dessine (une vue enfant se rend après le `render` de son parent).
fn stars(pane: &WeakEntity<Pane>, scope: &str, title: &str) -> MiniStars {
    let (pane, scope, title) = (pane.clone(), format!("{scope}/mini"), title.to_owned());
    Rc::new(move |_: &mut Window, cx: &mut App| {
        pane.update(cx, |pane, cx| pane.card_stars(&scope, &title, cx).into_any_element())
            .unwrap_or_else(|_| gpui::div().into_any_element())
    })
}

impl Pane {
    /// La case enveloppée de l'aperçu de son titre — si son `subject` se lit, hors du mode
    /// sélection et d'une tuile sans image (`quiet`) ; sinon la case telle quelle. `rail` : la
    /// rangée de la case (son nœud), où ses voisines s'écartent ; `None` dans une grille.
    pub(super) fn with_preview(
        &self,
        card: AnyElement,
        scope: &str,
        item: &ViewGridItem,
        (shape, width, height, rail): (CardShape, f32, f32, Option<&str>),
        quiet: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(title) = item.subject.as_deref().and_then(external::title_of).filter(|_| !quiet) else {
            return card;
        };
        let content = self.mini_content(scope, item, cx);
        let landscape = shape == CardShape::Landscape;
        let id = look::id(scope, "preview");
        let rail = rail.map(str::to_owned);
        // La barre d'onglets accrochée de la page, posée par ce même rendu (elle précède les cases).
        let ceiling = self.ui.sticky.is_some().then(|| self.ui.sticky_bottom.clone());
        PreviewCard::new(id, scope.to_owned(), title, (width, height), card, content)
            .landscape(landscape)
            .rail(rail)
            .ceiling(ceiling)
            .into_any_element()
    }

    fn mini_content(&self, scope: &str, item: &ViewGridItem, cx: &mut Context<Self>) -> MiniContent {
        let pane = cx.entity().downgrade();
        let mut buttons = Vec::new();
        if let Some(primary) = item.primary.as_ref().filter(|action| !action.disabled) {
            // Une lecture : le disque blanc ; une demande : le « + » au dégradé de marque.
            let watch = matches!(
                primary.action,
                ViewDo::Title {
                    act: ViewTitleAct::Play,
                    ..
                }
            );
            buttons.push(MiniButton {
                id: SharedString::from(format!("primary-{}", primary.id)),
                label: format!("{} — {}", label_of(primary, None), item.title),
                glyph: if watch { Icon::PlayFill } else { Icon::PlusBold },
                tone: if watch { MiniTone::Light } else { MiniTone::Brand },
                active: false,
                on_click: run(&pane, primary, scope),
            });
        }
        let rated = rate_title(item);
        // « Noter » : les étoiles à droite du titre, plus un rond du plateau.
        let rates = |action: &&ViewAction| {
            rated.is_some()
                && matches!(
                    action.action,
                    ViewDo::Title {
                        act: ViewTitleAct::Rate,
                        ..
                    }
                )
        };
        for action in item.actions.iter().filter(|action| !action.disabled && !rates(action)) {
            let Some(glyph) = look::action_glyph(action) else {
                continue;
            };
            buttons.push(MiniButton {
                id: SharedString::from(action.id.clone()),
                label: label_of(action, None),
                glyph,
                tone: MiniTone::Quiet,
                active: false,
                on_click: run(&pane, action, scope),
            });
        }
        let (release, year) = item.subtitle.as_deref().map_or((None, None), split_year);
        let series = item
            .subject
            .as_deref()
            .and_then(external::title_of)
            .is_some_and(|title| title.is_series());
        let on_open = item
            .open
            .as_ref()
            .filter(|open| !open.disabled)
            .map(|open| run(&pane, open, scope));
        MiniContent {
            name: item.title.clone(),
            // Le fond 16:9 du titre (`backdropUrl(…, "w780")` de la référence), sinon son affiche ;
            // l'image d'un hôte déclaré (TMDB) seulement : une image servie au jeton n'y va pas.
            still: [item.backdrop.as_ref(), item.image.as_ref()]
                .into_iter()
                .flatten()
                .find(|image| !image.auth)
                .map(|image| image.url.clone()),
            year: year.map(str::to_owned),
            with_kind: true,
            vote: item.rating,
            // `statusText`, sinon le manque, sinon la sortie (`PosterCard` de la référence).
            detail: item
                .band
                .as_ref()
                .map(|band| band.label.clone())
                .or_else(|| item.lines.first().cloned())
                .or_else(|| release.filter(|release| !kind_only(release, series)).map(str::to_owned)),
            buttons,
            stars: rated.map(|title| stars(&pane, scope, title)),
            on_open,
        }
    }
}

/// La légende d'une case, « Au cinéma le 16 déc. · 2026 » (`ChannelLine` de la référence : la
/// sortie, puis l'année) : la mini-carte dit l'année dans ses faits, la sortie en ligne d'état.
/// Sans année au bout, la légende entière est la sortie.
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

/// Une « sortie » qui n'est que le type du titre (« Film · 2026 ») : les faits le disent déjà.
fn kind_only(release: &str, series: bool) -> bool {
    release.eq_ignore_ascii_case(&i18n::tr(if series { "common:series" } else { "common:movie" }))
}

/// Les cases d'une rangée, reculées de la place que la mini-carte ouverte prend à gauche (`lead`,
/// `rail_lead` du kit) : celles d'avant s'écartent, la case ouverte reprend sa place.
pub(super) fn rail_back(mut cards: Vec<AnyElement>, lead: f32) -> Vec<AnyElement> {
    if lead > 0.0
        && let Some(first) = cards.first_mut()
    {
        let card = std::mem::replace(first, gpui::div().into_any_element());
        *first = gpui::div()
            .flex_none()
            .ml(gpui::px(-lead))
            .child(card)
            .into_any_element();
    }
    cards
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
