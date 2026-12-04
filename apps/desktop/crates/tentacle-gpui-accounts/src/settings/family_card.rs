//! Réglages › Famille avec un serveur : LA famille partagée (`FamilySection.tsx`, `ProfileRow.tsx`)
//! — le propriétaire en tête, puis les membres, puis les invités, la même liste pour chacun ; le
//! titre (« Ma famille », « Famille de … »), la phrase (capacité, invités). Chaque ligne : le rond
//! de 40, le nom (et « · Vous »), la pastille du rôle (`chip`, l'invité en accent), « Depuis le … »,
//! « Ajouté par … », « Code PIN ». La vue et ce qu'elle permet viennent du moteur
//! (`family/serverFamily` : réponse du serveur + lecture des gestes permis).
use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent, ServerFamily};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use crate::profiles::stop_color;

/// La Famille du serveur ; `None` : ce serveur n'en a pas.
pub async fn read_family(client: Client) -> Result<Option<ServerFamily>, Refused> {
    let intent = FamilyIntent::Server(Box::new(FamilyServerIntent::ServerFamily));
    match client.ask(intent).await? {
        FamilyAnswer::Server(FamilyServerAnswer::ServerFamily(found)) => Ok(found.map(|found| *found)),
        _ => Err(Refused::internal()),
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// La date d'arrivée (`AAAA-MM-JJ…` → `JJ/MM/AAAA`, l'écriture courte de la référence en français).
pub(crate) fn short_date(iso: &str) -> String {
    let day = iso.get(..10).unwrap_or(iso);
    let mut parts = day.split('-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(year), Some(month), Some(day)) => format!("{day}/{month}/{year}"),
        _ => day.to_owned(),
    }
}

/// Le rond de 40 (`FamilyAvatar`) : sa photo Jellyfin s'il en a une (l'adresse lue dans la liste
/// de « Qui regarde ? »), sinon l'initiale blanche sur le dégradé de sa couleur.
fn round(profile: &Value, cx: &gpui::App) -> gpui::Div {
    let name = text(profile, "name").unwrap_or_default();
    let photo = text(profile, "userId")
        .filter(|_| text(profile, "imageTag").is_some())
        .and_then(|id| crate::profiles::offer::photo_of(&id, cx).map(|url| (id, url)));
    if let Some((id, url)) = photo {
        return div()
            .size(px(40.0))
            .flex_none()
            .rounded(theme::RADIUS_PILL)
            .overflow_hidden()
            .child(
                tentacle_gpui_kit::images::ImageBox::new(
                    SharedString::from(format!("family-row-photo-{id}")),
                    Some(url),
                )
                .display_size(gpui::size(px(40.0), px(40.0)))
                .rounded(px(20.0))
                .eager(),
            );
    }
    let stops = tentacle_client::profile_color_stops(text(profile, "color").as_deref().unwrap_or(""));
    let initial = name
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
    div()
        .size(px(40.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(gpui::linear_gradient(
            135.0,
            gpui::linear_color_stop(stop_color(stops[0]), 0.0),
            gpui::linear_color_stop(stop_color(stops[1]), 1.0),
        ))
        .text_color(gpui::white())
        .font_weight(theme::WEIGHT_BOLD)
        .text_size(px(17.0))
        .child(initial)
}

/// La pastille du rôle (`chip h-5 px-1.5 text-[11px]`, l'invité en accent).
fn chip(kind: &str) -> gpui::Div {
    let p = theme::palette();
    let guest = kind == "guest";
    let label = match kind {
        "owner" => t!("family:kindOwner"),
        "guest" => t!("family:kindGuest"),
        _ => t!("family:kindMember"),
    };
    div()
        .h(px(20.0))
        .px(px(6.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(11.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .bg(if guest { p.accent_soft } else { p.fill_soft })
        .text_color(if guest { p.accent } else { p.text_secondary })
        .child(label)
}

pub(super) fn row(profile: &Value, viewer: &str, last: bool, right: Option<AnyElement>, cx: &gpui::App) -> gpui::Div {
    let p = theme::palette();
    let name = text(profile, "name").unwrap_or_default();
    let kind = text(profile, "kind").unwrap_or_default();
    let mut facts: Vec<AnyElement> = vec![chip(&kind).into_any_element()];
    if let Some(since) = text(profile, "since") {
        facts.push(
            div()
                .child(t!("familyWeb:owned.since", date = short_date(&since)))
                .into_any_element(),
        );
    }
    if let Some(by) = text(profile, "createdByName").filter(|_| kind == "guest") {
        facts.push(div().child(t!("family:addedBy", name = by)).into_any_element());
    }
    if profile.get("hasPin").and_then(Value::as_bool) == Some(true) {
        facts.push(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(icon(Icon::Lock, px(11.0), p.text_tertiary))
                .child(t!("familyWeb:owned.pinOn"))
                .into_any_element(),
        );
    }
    let is_self = text(profile, "userId").is_some_and(|id| id.eq_ignore_ascii_case(viewer));
    div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .px(px(16.0))
        .py(px(12.0))
        .when(!last, |row| row.border_b_1().border_color(p.border_subtle))
        .child(round(profile, cx))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(name),
                        )
                        .children(is_self.then(|| {
                            div()
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(format!("· {}", t!("familyWeb:owned.you")))
                        })),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(8.0))
                        .gap_y(px(2.0))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .children(facts),
                )
                .children(right),
        )
}

/// Le titre, la phrase et la liste ; `viewer` : le compte de la session (« · Vous »).
pub fn family_card(
    found: &ServerFamily,
    viewer: &str,
    mut rights: Vec<Option<AnyElement>>,
    cx: &gpui::App,
) -> (SharedString, Option<SharedString>, AnyElement) {
    let family = &found.overview["family"];
    let owner = family["role"].as_str() != Some("member");
    let owner_name = text(&family["owner"], "name").unwrap_or_default();
    let title = if family.is_null() || owner {
        t!("familyWeb:shared.titleOwner")
    } else {
        t!("familyWeb:shared.titleMember", owner = owner_name)
    };
    let profiles = family["profiles"].as_array().cloned().unwrap_or_default();
    let caption = (!family.is_null()).then(|| {
        let counts = &found.reading.counts;
        let mut said = String::new();
        if !owner {
            said.push_str(&t!("familyWeb:shared.memberNotice", owner = owner_name));
            said.push(' ');
        }
        said.push_str(&t!(
            "familyWeb:owned.capacity",
            count = counts.profiles,
            max = found.limits.max_profiles
        ));
        said.push_str(" · ");
        said.push_str(&t!(
            "familyWeb:owned.guests",
            count = counts.guests,
            max = found.limits.max_guests
        ));
        SharedString::from(said)
    });
    let count = profiles.len();
    let list = div()
        .children(profiles.iter().enumerate().map(|(index, profile)| {
            let right = rights.get_mut(index).and_then(Option::take);
            row(profile, viewer, index + 1 == count, right, cx)
        }))
        .into_any_element();
    (title.into(), caption, list)
}

impl super::page::SettingsPage {
    /// SON profil a-t-il un code ? (`None` : la famille n'est pas lue, ou il n'y est pas.)
    pub(super) fn own_has_pin(&self, cx: &gpui::App) -> Option<bool> {
        // En direct : le code LOCAL du compte ouvert, tel que « Qui regarde ? » le sait.
        if self.docs.direct_family.is_some() {
            return crate::profiles::offer::current(cx)?.current.map(|(_, has_pin)| has_pin);
        }
        let found = self.docs.family.get()?.as_ref()?;
        let viewer = tentacle_gpui_kit::session::view(cx)?.user_id;
        let profiles = found.overview["family"]["profiles"].as_array()?;
        let own = profiles
            .iter()
            .find(|profile| text(profile, "userId").is_some_and(|id| id.eq_ignore_ascii_case(&viewer)))?;
        Some(own.get("hasPin").and_then(Value::as_bool) == Some(true))
    }
}
