//! LE GUIDE « Bandes-annonces » (`/help/trailers`) : pourquoi une fiche n'en
//! montre pas, et ce que chacun peut y faire. La STRUCTURE ici (parties,
//! sources, « bon à savoir », étapes, liens RÉSOLUS pour ce compte et cette
//! plateforme) ; les MOTS dans l'espace i18n `trailerHelp`. Portage de
//! `packages/shared/src/help/trailerGuide.ts`, prouvé par la parité
//! (`core/parity/discovery/trailerGuide.cases.json`). Les liens vers le tableau
//! de bord de Jellyfin et l'administration de Tentacle ne s'ouvrent qu'à un
//! administrateur : pour les autres, `target: null`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

pub const TRAILER_GUIDE_PATH: &str = "/help/trailers";
const PARTS: [&str; 2] = ["everyone", "admin"];
pub const JELLYFIN_EXTRAS_DOC_URL: &str = "https://jellyfin.org/docs/general/server/media/movies#extras";

enum Link {
    Jellyfin(&'static str, &'static str),
    Admin(&'static str, &'static str),
    Docs(&'static str, &'static str),
}

struct Step {
    id: &'static str,
    title_key: &'static str,
    paragraph_keys: &'static [&'static str],
    example_key: Option<&'static str>,
    optional: bool,
    links: &'static [Link],
}

const LIBRARIES: Link = Link::Jellyfin("/web/#/dashboard/libraries", "linkJellyfinLibraries");

const STEPS: &[Step] = &[
    Step {
        id: "tmdb",
        title_key: "stepTmdbTitle",
        paragraph_keys: &["stepTmdbLibraries", "stepTmdbPlugin"],
        example_key: None,
        optional: false,
        links: &[
            LIBRARIES,
            Link::Jellyfin("/web/#/dashboard/plugins", "linkJellyfinPlugins"),
        ],
    },
    Step {
        id: "refresh",
        title_key: "stepRefreshTitle",
        paragraph_keys: &["stepRefreshHow", "stepRefreshTentacle"],
        example_key: None,
        optional: false,
        links: &[LIBRARIES, Link::Admin("/admin", "linkAdminOverview")],
    },
    Step {
        id: "localFiles",
        title_key: "stepLocalTitle",
        paragraph_keys: &["stepLocalHow", "stepLocalSeries"],
        example_key: Some("stepLocalExample"),
        optional: true,
        links: &[Link::Docs(JELLYFIN_EXTRAS_DOC_URL, "linkJellyfinDocs")],
    },
    Step {
        id: "jellyseerr",
        title_key: "stepJellyseerrTitle",
        paragraph_keys: &["stepJellyseerrBody"],
        example_key: None,
        optional: true,
        links: &[
            Link::Admin("/admin/plugins", "linkAdminPlugins"),
            Link::Admin("/admin/metadata", "linkAdminMetadata"),
        ],
    },
    Step {
        id: "update",
        title_key: "stepUpdateTitle",
        paragraph_keys: &["stepUpdateJellyfin12", "stepUpdateAppleTv"],
        example_key: None,
        optional: false,
        links: &[Link::Admin("/admin/services", "linkAdminServices")],
    },
];

/// Ce qu'une plateforme sait ouvrir.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerGuideContext")]
pub struct GuideContext {
    pub is_admin: bool,
    /// La racine du tableau de bord de Jellyfin pour le navigateur de l'administrateur ; `null` : inconnue.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub jellyfin_url: Option<String>,
    /// `"app"` : l'administration est DANS l'application ; une origine web : dans le navigateur ; `null` : nulle part.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub admin_origin: Option<String>,
}

fn trim_slashes(value: &str) -> &str {
    value.trim_end_matches('/')
}

fn resolve(link: &Link, ctx: &GuideContext) -> Value {
    match *link {
        Link::Docs(url, _) => json!({ "href": url, "external": true }),
        Link::Jellyfin(page, _) => match (&ctx.jellyfin_url, ctx.is_admin) {
            (Some(root), true) if !root.is_empty() => {
                json!({ "href": format!("{}{page}", trim_slashes(root)), "external": true })
            }
            _ => Value::Null,
        },
        Link::Admin(route, _) => match (ctx.admin_origin.as_deref(), ctx.is_admin) {
            (Some("app"), true) => json!({ "href": route, "external": false }),
            (Some(origin), true) if !origin.is_empty() => {
                json!({ "href": format!("{}{route}", trim_slashes(origin)), "external": true })
            }
            _ => Value::Null,
        },
    }
}

fn label(link: &Link) -> &'static str {
    match *link {
        Link::Jellyfin(_, key) | Link::Admin(_, key) | Link::Docs(_, key) => key,
    }
}

/// Le guide entier, ses liens résolus pour ce contexte.
pub fn trailer_guide(ctx: &GuideContext) -> Value {
    let steps: Vec<Value> = STEPS
        .iter()
        .map(|step| {
            let links: Vec<Value> = step
                .links
                .iter()
                .map(|link| json!({ "labelKey": label(link), "target": resolve(link, ctx) }))
                .collect();
            json!({
                "id": step.id,
                "titleKey": step.title_key,
                "paragraphKeys": step.paragraph_keys,
                "exampleKey": step.example_key,
                "optional": step.optional,
                "links": links,
            })
        })
        .collect();
    json!({
        "path": TRAILER_GUIDE_PATH,
        "parts": PARTS.iter().map(|part| json!({ "part": part, "href": format!("{TRAILER_GUIDE_PATH}#{part}") })).collect::<Vec<_>>(),
        "sources": [
            { "id": "local", "icon": "file", "titleKey": "sourceLocalTitle", "bodyKey": "sourceLocalBody" },
            { "id": "remote", "icon": "globe", "titleKey": "sourceRemoteTitle", "bodyKey": "sourceRemoteBody" },
        ],
        "notes": [
            { "key": "noteRare", "icon": "film" },
            { "key": "notePhone", "icon": "smartphone" },
            { "key": "noteAppleTv", "icon": "tv" },
        ],
        "steps": steps,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::host::testing::TestHost;
    use crate::parity;

    #[test]
    fn the_guide_matches_the_typescript_model_with_its_links_resolved() {
        let cases = parity::load::<Value, Value>("discovery/trailerGuide.cases.json");
        assert!(cases.len() >= 4, "le jeu de cas communs est trop mince");
        let host = TestHost::new();
        for case in cases {
            let reply =
                host.ask(json!({ "domain": "discovery", "type": "trailerGuide", "context": case.input["context"] }));
            assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
            parity::assert_same_json(&reply["data"], &case.expected, &case.name);
        }
    }
}
