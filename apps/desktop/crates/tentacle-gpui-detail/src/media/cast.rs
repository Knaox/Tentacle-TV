//! CASTING ET ÉQUIPE — `CastRow.tsx` : une rangée de portraits RONDS, l'équipe d'abord (réalisation,
//! création, scénario…), un filet, puis la distribution. Chaque portrait ouvre la filmographie de la
//! personne (`/person/:id`, avec le métier par lequel on l'atteint).
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px, size};
use tentacle_client::{CastCredit, FicheView};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{bench, i18n, route};

use super::seasons::section_header;
use super::{MediaPage, strip};

/// Le portrait : `md:w-28`, rond.
const PORTRAIT: f32 = 112.0;

/// L'adresse de la page d'une personne (`personPath`) : son métier suit, sauf pour un rôle joué.
fn person_path(credit: &CastCredit) -> String {
    let role = &credit.link_role;
    let named = !role.is_empty() && role.len() <= 30 && role.chars().all(|c| c.is_ascii_alphabetic());
    if named && role != "Actor" {
        format!("/person/{}?role={role}", credit.id)
    } else {
        format!("/person/{}", credit.id)
    }
}

/// Ses métiers sur ce titre (« Réalisation · Scénario »), sinon son personnage.
fn subtitle(credit: &CastCredit) -> Option<String> {
    if credit.crew_roles.is_empty() {
        return credit.character.clone().filter(|character| !character.is_empty());
    }
    Some(
        credit
            .crew_roles
            .iter()
            .map(|role| i18n::tr(&format!("media:role{role}")))
            .collect::<Vec<_>>()
            .join(" · "),
    )
}

fn card(credit: &CastCredit, crew: bool) -> Stateful<Div> {
    let p = theme::palette();
    let key = if crew { "crew" } else { "cast" };
    let id = SharedString::from(format!("detail.{key}.{}", credit.id));
    let group = SharedString::from(format!("{key}-{}", credit.id));
    let address = person_path(credit);
    let portrait = div()
        .relative()
        .size(px(PORTRAIT))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_3)
        // Les initiales, SOUS la photo : elle les recouvre en arrivant.
        .child(
            div()
                .absolute()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family(theme::FONT_DISPLAY)
                .text_scale(theme::TEXT_2XL)
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(credit.initials.clone()),
        )
        .children(credit.image_url.clone().map(|url| {
            div().absolute().size_full().child(
                ImageBox::new(SharedString::from(format!("{key}-photo-{}", credit.id)), Some(url))
                    .display_size(size(px(PORTRAIT), px(PORTRAIT)))
                    .placeholder(Placeholder::None)
                    .rounded(theme::RADIUS_PILL),
            )
        }))
        // Le survol ne déplace rien : un anneau déjà posé paraît (`inset 0 0 0 2px var(--text-primary)`).
        .child(
            div()
                .absolute()
                .size_full()
                .rounded(theme::RADIUS_PILL)
                .border_2()
                .border_color(p.text_primary)
                .invisible()
                .group_hover(group.clone(), |style| style.visible()),
        );
    div()
        .id(id.clone())
        .group(group)
        .relative()
        .children(bench::probe(id))
        .flex_none()
        .w(px(PORTRAIT))
        .flex()
        .flex_col()
        .items_center()
        .cursor_pointer()
        .child(portrait)
        .child(
            // `mt-2.5 line-clamp-2 text-sm font-semibold leading-snug`.
            div()
                .mt(px(10.0))
                .w_full()
                .text_center()
                .text_size(px(14.0))
                .line_height(px(19.25))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .line_clamp(2)
                .text_ellipsis()
                .child(credit.name.clone()),
        )
        .children(subtitle(credit).map(|subtitle| {
            // `mt-0.5 line-clamp-2 text-xs leading-snug`.
            div()
                .mt(px(2.0))
                .w_full()
                .text_center()
                .text_size(px(12.0))
                .line_height(px(16.5))
                .text_color(p.text_tertiary)
                .line_clamp(2)
                .text_ellipsis()
                .child(subtitle)
        }))
        // Hors ligne, la page d'une personne n'existe pas (le serveur seul la sait) : la carte reste inerte.
        .on_click(move |_, _, cx| {
            if !super::state::offline(cx) {
                route::navigate(address.as_str(), cx)
            }
        })
}

/// La section ; rien sans générique.
pub fn section(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    let p = theme::palette();
    let (crew, actors) = (&view.cast.crew, &view.cast.actors);
    if crew.is_empty() && actors.is_empty() {
        return None;
    }
    let mut row = div()
        .id("detail-cast")
        .mt(px(12.0))
        .flex()
        .items_start()
        .gap(px(20.0))
        .px(theme::ROW_GUTTER_DESKTOP)
        .py(px(8.0))
        .horizontal_track()
        .track_scroll(&page.cast.scroll)
        .children(
            crew.iter()
                .enumerate()
                .map(|(ix, credit)| card(credit, true).opacity(page.cast.alpha(ix))),
        );
    let mut next = crew.len();
    if !crew.is_empty() && !actors.is_empty() {
        // Le filet entre l'équipe et la distribution (`my-2 w-px self-stretch bg-line-subtle`).
        row = row.child(
            div()
                .flex_none()
                .my(px(8.0))
                .w(px(1.0))
                .self_stretch()
                .bg(p.border_subtle)
                .opacity(page.cast.alpha(next)),
        );
        next += 1;
    }
    row = row.children(
        actors
            .iter()
            .enumerate()
            .map(|(ix, credit)| card(credit, false).opacity(page.cast.alpha(next + ix))),
    );
    let row = strip::wire(
        "detail.cast",
        strip::track(row, MediaPage::CAST_STRIP, cx),
        MediaPage::CAST_STRIP,
        page,
        cx,
    );
    Some(
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(section_header(i18n::tr("media:castAndCrew")))
            .child(row),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn credit(link_role: &str) -> CastCredit {
        CastCredit {
            id: "p1".into(),
            name: "Fritz Lang".into(),
            initials: "FL".into(),
            image_url: None,
            link_role: link_role.into(),
            crew_roles: Vec::new(),
            character: None,
        }
    }

    #[test]
    fn le_metier_suit_dans_l_adresse_sauf_un_role_joue() {
        assert_eq!(person_path(&credit("Director")), "/person/p1?role=Director");
        assert_eq!(person_path(&credit("Actor")), "/person/p1");
        assert_eq!(person_path(&credit("")), "/person/p1");
        assert_eq!(person_path(&credit("Not a role")), "/person/p1");
    }
}
