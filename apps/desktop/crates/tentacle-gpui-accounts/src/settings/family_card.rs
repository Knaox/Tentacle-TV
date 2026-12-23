//! Réglages › Famille : LA famille partagée d'un serveur, lue (`family/serverFamily` : sa réponse et les
//! gestes permis), et ses profils en GRANDES IMAGES — le propriétaire, les membres, les invités, la même
//! rangée pour chacun ; en toucher une ouvre son panneau. La même rangée sert la famille gardée chez
//! Jellyfin (`family_direct_view`).
use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px, relative, size,
};
use serde_json::Value;
use tentacle_client::{Client, FamilyAnswer, FamilyIntent, FamilyServerAnswer, FamilyServerIntent, ServerFamily};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{Icon, bench, icon, images::ImageBox, t, theme};

use super::line::{line_hint, line_title};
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

/// Le profil est-il celui de la session ?
pub(super) fn is_viewer(profile: &Value, viewer: &str) -> bool {
    text(profile, "userId").is_some_and(|id| id.eq_ignore_ascii_case(viewer))
}

fn kind_of(profile: &Value) -> String {
    match profile["kind"].as_str().unwrap_or_default() {
        "owner" => t!("family:kindOwner"),
        "guest" => t!("family:kindGuest"),
        _ if profile["parent"].as_bool() == Some(true) => t!("family:kindParent"),
        _ => t!("family:kindMember"),
    }
}

/// Ce qu'on sait d'un profil, en une ligne : son rôle, depuis quand, qui l'a ajouté.
pub(super) fn facts(profile: &Value) -> String {
    let mut said = vec![kind_of(profile)];
    if let Some(since) = text(profile, "since") {
        said.push(t!("familyWeb:owned.since", date = short_date(&since)));
    }
    if let Some(by) = text(profile, "createdByName").filter(|_| profile["kind"].as_str() == Some("guest")) {
        said.push(t!("family:addedBy", name = by));
    }
    said.join(" · ")
}

/// L'image d'un profil, à la taille de sa boîte (`side` points au plus) : sa photo Jellyfin s'il en a une,
/// sinon son initiale sur le dégradé de sa couleur.
fn portrait(profile: &Value, side: f32, radius: f32, cx: &App) -> AnyElement {
    let name = text(profile, "name").unwrap_or_default();
    // La photo dite par le serveur, ou celle que « Qui regarde ? » connaît (en direct).
    let photo = text(profile, "userId").and_then(|id| crate::profiles::offer::photo_of(&id, cx).map(|url| (id, url)));
    if let Some((id, url)) = photo {
        return ImageBox::new(SharedString::from(format!("family-photo-{id}")), Some(url))
            .display_size(size(px(side), px(side)))
            .rounded(px(radius))
            .eager()
            .into_any_element();
    }
    let stops = tentacle_client::profile_color_stops(text(profile, "color").as_deref().unwrap_or(""));
    let initial = name
        .trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .bg(gpui::linear_gradient(
            135.0,
            gpui::linear_color_stop(stop_color(stops[0]), 0.0),
            gpui::linear_color_stop(stop_color(stops[1]), 1.0),
        ))
        .text_color(gpui::white())
        .font_family(theme::FONT_TITLE)
        .font_weight(theme::WEIGHT_EXTRABOLD)
        .text_size(px(side * 0.5))
        .line_height(px(side * 0.5))
        .child(initial)
        .into_any_element()
}

/// Un profil de la rangée : sa grande image, son nom, son rôle. `open` : son panneau est dessous.
fn tile(
    profile: &Value,
    viewer: &str,
    open: bool,
    on_pick: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let p = theme::palette();
    let name = text(profile, "name").unwrap_or_default();
    let id = text(profile, "userId").unwrap_or_default();
    let mut role = kind_of(profile);
    if is_viewer(profile, viewer) {
        role = format!("{} · {role}", t!("mueSettings:family.you"));
    }
    let has_pin = profile["hasPin"].as_bool() == Some(true);
    let ring = if open { p.accent } else { theme::hex_alpha(0, 0.0) };
    div()
        .id(SharedString::from(format!("settings-family-{id}")))
        .relative()
        .children(bench::probe(format!("settings.family.{id}")))
        .title(t!("mueSettings:family.select", name = name))
        .tab_index(0)
        .min_w_0()
        .cursor_pointer()
        .child(
            div()
                .relative()
                .w_full()
                .pb(relative(1.0))
                .child(div().absolute().inset_0().child(portrait(profile, 200.0, 20.0, cx)))
                // L'anneau du profil ouvert, un jour entre lui et l'image.
                .child(
                    div()
                        .absolute()
                        .inset(px(-5.0))
                        .rounded(px(24.0))
                        .border(px(2.5))
                        .border_color(ring),
                ),
        )
        .child(
            div()
                .mt(px(10.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(line_title(name).min_w_0().truncate().text_size(px(16.0)))
                .children(has_pin.then(|| icon(Icon::LockFill, px(13.0), p.text_tertiary))),
        )
        .child(line_hint(role).truncate())
        .on_click(move |_, window, cx| on_pick(window, cx))
}

/// La rangée des profils ; `on_pick` reçoit l'identifiant touché.
pub(super) fn portraits(
    profiles: &[Value],
    viewer: &str,
    open: Option<&str>,
    on_pick: impl Fn(String, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> gpui::Div {
    div()
        .grid()
        .grid_cols(5)
        .gap_x(px(12.0))
        .gap_y(px(20.0))
        .children(profiles.iter().map(|profile| {
            let id = text(profile, "userId").unwrap_or_default();
            let on_pick = on_pick.clone();
            let is_open = open.is_some_and(|open| open.eq_ignore_ascii_case(&id));
            tile(
                profile,
                viewer,
                is_open,
                move |window, cx| on_pick(id.clone(), window, cx),
                cx,
            )
        }))
}

/// Le titre de la famille (« Ma famille », « Famille de … ») et sa phrase (capacité, invités).
pub(super) fn family_words(found: &ServerFamily) -> (String, Option<String>) {
    let family = &found.overview["family"];
    let member = family["role"].as_str() == Some("member");
    let owner_name = text(&family["owner"], "name").unwrap_or_default();
    let title = if member {
        t!("familyWeb:shared.titleMember", owner = owner_name)
    } else {
        t!("familyWeb:shared.titleOwner")
    };
    let caption = (!family.is_null()).then(|| {
        let counts = &found.reading.counts;
        let capacity = t!(
            "familyWeb:owned.capacity",
            count = counts.profiles,
            max = found.limits.max_profiles
        );
        let guests = t!(
            "familyWeb:owned.guests",
            count = counts.guests,
            max = found.limits.max_guests
        );
        let notice = member.then(|| format!("{} ", t!("familyWeb:shared.memberNotice", owner = owner_name)));
        format!("{}{capacity} · {guests}", notice.unwrap_or_default())
    });
    (title, caption)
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
        let own = profiles.iter().find(|profile| is_viewer(profile, &viewer))?;
        Some(own.get("hasPin").and_then(Value::as_bool) == Some(true))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_profile_says_its_role_since_when_and_by_whom() {
        let guest = json!({ "kind": "guest", "since": "2026-12-01T10:00:00Z", "createdByName": "Nora" });
        assert_eq!(facts(&guest), "Invité · Depuis le 01/12/2026 · Ajouté par Nora");
        // Un membre n'a été « ajouté » par personne ; un parent dit son rôle.
        assert_eq!(facts(&json!({ "kind": "member", "createdByName": "Nora" })), "Membre");
        assert_eq!(facts(&json!({ "kind": "member", "parent": true })), "Parent");
        assert!(is_viewer(&json!({ "userId": "AB" }), "ab"));
    }
}
