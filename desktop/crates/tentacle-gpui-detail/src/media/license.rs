//! « LICENCE & ATTRIBUTION » — `LicenseAttribution.tsx` : pour un film ouvert (licence au moteur,
//! `FicheView.license`), un panneau du socle aligné sur la gouttière des rangées : la licence (son nom
//! en lien), les auteurs par rôle, la source, les modifications, la mention de droits.
//!
//! Écarts : ni le badge de la licence (une image d'un site tiers), ni l'icône « Scales » (absente du
//! kit) devant le titre.
use gpui::{Div, SharedString, div, prelude::*, px};
use tentacle_client::{FicheView, LicenseCreator};
use tentacle_gpui_kit::components::{eyebrow, panel_opaque as panel};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

/// `ROLE_I18N_KEYS` : les rôles qui ont leur mot ; les autres se disent tels quels.
fn role_label(role: &str) -> String {
    let key = match role {
        "Director" => "media:licenseDirector",
        "Producer" => "media:licenseProducer",
        "Executive Producer" => "media:licenseExecutiveProducer",
        "Concept Art" => "media:licenseConceptArt",
        "Studio" => "media:licenseStudio",
        _ => return role.to_owned(),
    };
    i18n::tr(key)
}

/// Un lien du panneau : la teinte franche, souligné au survol (la couleur seule ne dit pas « lien »).
fn link(id: SharedString, label: String, url: String, with_glyph: bool) -> impl IntoElement {
    let accent = theme::palette().accent;
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .flex()
        .items_center()
        .gap(px(4.0))
        .text_color(accent)
        .cursor_pointer()
        .hover(|style| style.underline())
        .on_click(move |_, _, cx| cx.open_url(&url))
        .child(label)
        .when(with_glyph, |link| {
            link.child(icon(Icon::ArrowSquareOut, px(14.0), accent))
        })
}

fn creator(index: usize, creator: &LicenseCreator) -> Div {
    let p = theme::palette();
    let name: gpui::AnyElement = match &creator.url {
        Some(url) => link(
            SharedString::from(format!("detail.license.creator.{index}")),
            creator.name.clone(),
            url.clone(),
            false,
        )
        .into_any_element(),
        None => div().child(creator.name.clone()).into_any_element(),
    };
    div().child(eyebrow(role_label(&creator.role))).child(
        div()
            .mt(px(2.0))
            .text_size(px(14.0))
            .text_color(p.text_secondary)
            .child(name),
    )
}

pub fn section(view: &FicheView) -> Option<Div> {
    let license = view.license.as_ref()?;
    let p = theme::palette();
    let attribution = &license.attribution;
    let body = panel()
        .p(px(24.0))
        .child(
            div()
                .mb(px(16.0))
                .text_size(px(18.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(i18n::tr("media:licenseTitle")),
        )
        .child(
            div()
                .mb(px(16.0))
                .text_size(px(14.0))
                .font_weight(WEIGHT_MEDIUM)
                .child(link(
                    "detail.license.name".into(),
                    license.license.full_name.clone(),
                    license.license.url.clone(),
                    false,
                )),
        )
        .when(!attribution.creators.is_empty(), |body| {
            body.child(
                div()
                    .mb(px(12.0))
                    .flex()
                    .flex_wrap()
                    .gap_x(px(32.0))
                    .gap_y(px(8.0))
                    .children(
                        attribution
                            .creators
                            .iter()
                            .enumerate()
                            .map(|(index, one)| creator(index, one)),
                    ),
            )
        })
        .when(!attribution.source_url.is_empty(), |body| {
            let name = if attribution.source_name.is_empty() {
                attribution.source_url.clone()
            } else {
                attribution.source_name.clone()
            };
            body.child(
                div()
                    .mb(px(12.0))
                    .child(eyebrow(i18n::tr("media:licenseSource")))
                    .child(div().mt(px(2.0)).text_size(px(14.0)).child(link(
                        "detail.license.source".into(),
                        name,
                        attribution.source_url.clone(),
                        true,
                    ))),
            )
        })
        .children(license.modifications.clone().map(|modifications| {
            div()
                .mb(px(12.0))
                .child(eyebrow(i18n::tr("media:licenseModifications")))
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(modifications),
                )
        }))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(p.text_quaternary)
                .child(attribution.copyright_notice.clone()),
        );
    Some(div().w_full().mt(px(24.0)).px(theme::ROW_GUTTER_DESKTOP).child(body))
}
