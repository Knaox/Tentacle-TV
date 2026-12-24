//! Le SOMMAIRE de l'administration (`.set.adm nav`) : la vue d'ensemble, puis Activité, Comptes, Serveur.
//! Les sections viennent du moteur (`admin.sections` : ce que le serveur déclare, sa Famille) ; ici, leur
//! ordre et leurs groupes à l'écran, et « Invitations », qui a sa ligne sous « Utilisateurs ». Le dessin
//! est au kit (`SettingsShell`). Passer d'une section à l'autre REMPLACE l'adresse : Retour ramène d'où
//! l'on est venu.
use std::rc::Rc;

use gpui::{Div, SharedString};
use tentacle_client::AdminSection;
use tentacle_gpui_kit::components::{SettingsShell, ShellSection};
use tentacle_gpui_kit::{Icon, i18n, route, t};

/// Le chemin d'une section : la vue d'ensemble est l'index `/admin`.
pub fn section_path(id: &str) -> String {
    if id == "overview" {
        "/admin".to_owned()
    } else {
        format!("/admin/{id}")
    }
}

const ACTIVITY: &str = "admin:groupActivity";
const ACCOUNTS: &str = "admin:groupAccounts";
const SERVER: &str = "admin:groupServer";

/// L'ordre et le groupe des sections connues ; une section neuve du moteur suit, dans « Serveur ».
const ORDER: [(&str, Option<&str>); 12] = [
    ("overview", None),
    ("sessions", Some(ACTIVITY)),
    ("tickets", Some(ACTIVITY)),
    ("users", Some(ACCOUNTS)),
    ("invites", Some(ACCOUNTS)),
    ("family", Some(ACCOUNTS)),
    ("downloads", Some(ACCOUNTS)),
    ("services", Some(SERVER)),
    ("remote-access", Some(SERVER)),
    ("metadata", Some(SERVER)),
    ("plugins", Some(SERVER)),
    ("system", Some(SERVER)),
];

fn section_icon(id: &str) -> Icon {
    match id {
        "overview" => Icon::SquaresFour,
        "sessions" => Icon::Pulse,
        "tickets" => Icon::Lifebuoy,
        "users" => Icon::Users,
        "invites" => Icon::EnvelopeSimple,
        "family" => Icon::UsersThree,
        "downloads" => Icon::DownloadSimple,
        "services" => Icon::HardDrives,
        "metadata" => Icon::ImageSquare,
        "remote-access" => Icon::Globe,
        "plugins" => Icon::PuzzlePiece,
        "system" => Icon::Database,
        _ => Icon::SlidersHorizontal,
    }
}

/// Une ligne du sommaire : la section, la clé de son nom, la clé de son groupe.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    id: String,
    label: String,
    group: Option<&'static str>,
}

/// Les sections du moteur dans l'ordre de l'écran, « Invitations » comprise. PUR.
fn arrange(sections: &[(&str, &str)]) -> Vec<Line> {
    let known = |id: &str| sections.iter().find(|(section, _)| *section == id);
    let mut lines: Vec<Line> = ORDER
        .iter()
        .filter_map(|(id, group)| {
            let label = match *id {
                "invites" => known("users").map(|_| "navInvites"),
                id => known(id).map(|(_, label)| *label),
            }?;
            Some(Line {
                id: (*id).to_owned(),
                label: format!("admin:{label}"),
                group: *group,
            })
        })
        .collect();
    let strangers = sections
        .iter()
        .filter(|(id, _)| ORDER.iter().all(|(placed, _)| placed != id));
    lines.extend(strangers.map(|(id, label)| Line {
        id: (*id).to_owned(),
        label: format!("admin:{label}"),
        group: Some(SERVER),
    }));
    lines
}

/// Le nom d'une section, celui que dit le bouton de retour d'une page ouverte depuis elle.
pub fn section_name(id: &str) -> SharedString {
    let key = match id {
        "sessions" => "admin:navSessions",
        "tickets" => "admin:navTickets",
        "users" => "admin:navUsers",
        "invites" => "admin:navInvites",
        "family" => "admin:navFamily",
        "downloads" => "admin:navDownloads",
        "services" => "admin:navServices",
        "metadata" => "admin:navMetadata",
        "remote-access" => "admin:navRemoteAccess",
        "plugins" => "admin:navPlugins",
        "system" => "admin:navSystem",
        _ => "mueAdmin:name",
    };
    t!(key).into()
}

/// Le sommaire ; `stacked` : page étroite, ses lignes à la suite au-dessus de la page.
pub fn rail(sections: &[AdminSection], active: &'static str, stacked: bool) -> Div {
    let known: Vec<(&str, &str)> = sections.iter().map(|section| (section.id, section.label)).collect();
    let rows = arrange(&known).into_iter().map(|line| {
        let glyph = section_icon(&line.id);
        ShellSection {
            id: line.id.into(),
            label: i18n::tr(&line.label).into(),
            icon: Some((glyph, glyph)),
            group: line.group.map(|group| i18n::tr(group).into()),
        }
    });
    SettingsShell {
        id: "admin-rail",
        sections: rows.collect(),
        active: Some(active.into()),
        on_select: Rc::new(|id, _, cx| route::replace(section_path(id).as_str(), cx)),
        header: None,
        title: None,
        description: None,
        fluid: true,
    }
    .rail(stacked)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [(&str, &str); 11] = [
        ("overview", "navOverview"),
        ("sessions", "navSessions"),
        ("tickets", "navTickets"),
        ("users", "navUsers"),
        ("family", "navFamily"),
        ("downloads", "navDownloads"),
        ("services", "navServices"),
        ("metadata", "navMetadata"),
        ("remote-access", "navRemoteAccess"),
        ("plugins", "navPlugins"),
        ("system", "navSystem"),
    ];

    fn ids(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|line| line.id.as_str()).collect()
    }

    #[test]
    fn toutes_les_sections_et_les_invitations_sous_les_comptes() {
        let lines = arrange(&ALL);
        let order: Vec<&str> = ORDER.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids(&lines), order);
        assert_eq!(lines[4].label, "admin:navInvites");
        assert_eq!(lines[4].group, Some(ACCOUNTS));
    }

    #[test]
    fn une_section_absente_du_serveur_ne_parait_pas_une_neuve_suit() {
        let some = [
            ("overview", "navOverview"),
            ("system", "navSystem"),
            ("later", "navLater"),
        ];
        assert_eq!(ids(&arrange(&some)), ["overview", "system", "later"]);
    }
}
