//! LES VERSIONS PASSÉES, pour les relire (`/whats-new`) : le moteur ne rend que ce qui n'a pas encore été
//! vu (`whatsNewDecide`). La liste (`registry.rs`) est celle de SON registre ; un essai la tient contre
//! lui, ligne à ligne. Ce fichier dit ce qui s'en montre ici.

pub use super::registry::RELEASES;
use tentacle_client::{WhatsNewFeature, WhatsNewKind};
use tentacle_gpui_kit::t;

/// Une nouveauté, et ce sans quoi elle n'existe pas ici.
#[derive(Clone, Copy)]
pub struct Item {
    prefix: &'static str,
    id: &'static str,
    kind: WhatsNewKind,
    scene: &'static str,
    route: Option<&'static str>,
    capability: Option<&'static str>,
    requires: Option<&'static str>,
    admin_only: bool,
}

pub struct Release {
    pub version: &'static str,
    /// Son titre à l'affiche et sa phrase : la clé, sans `_title` ni `_lead`. Sans elle, « Du neuf ».
    pub poster: Option<&'static str>,
    pub features: &'static [Item],
}

/// Le titre à l'affiche et la phrase de cette version.
pub fn poster(version: &str) -> (String, String) {
    let release = RELEASES.iter().find(|release| release.version == version);
    match release.and_then(|release| release.poster) {
        Some(key) => (
            t!(&format!("mueSettings:news.{key}.title")),
            t!(&format!("mueSettings:news.{key}.lead")),
        ),
        None => (t!("mueSettings:news.title"), t!("mueSettings:news.lead")),
    }
}

pub(super) const fn of(prefix: &'static str, id: &'static str, kind: WhatsNewKind, scene: &'static str) -> Item {
    Item {
        prefix,
        id,
        kind,
        scene,
        route: None,
        capability: None,
        requires: None,
        admin_only: false,
    }
}

impl Item {
    #[cfg(test)]
    pub(super) const fn scene(&self) -> &'static str {
        self.scene
    }

    pub(super) const fn route(mut self, route: &'static str) -> Self {
        self.route = Some(route);
        self
    }

    pub(super) const fn capability(mut self, capability: &'static str) -> Self {
        self.capability = Some(capability);
        self
    }

    pub(super) const fn requires(mut self, requires: &'static str) -> Self {
        self.requires = Some(requires);
        self
    }

    pub(super) const fn admin_only(mut self) -> Self {
        self.admin_only = true;
        self
    }
}

/// Qui regarde, et ce que le serveur et l'appareil permettent.
pub struct Audience<'a> {
    pub is_admin: bool,
    /// Le serveur sait-il faire ceci ?
    pub capable: &'a dyn Fn(&str) -> bool,
    /// Les traits de l'appareil (`liquidGlass`, `liquidGlassPlayer`, `jellyfinDirect`).
    pub traits: &'a [&'a str],
}

/// Les nouveautés d'une version, telles que l'écran les montre ; celles que ce compte, ce serveur ou cet
/// appareil n'a pas disparaissent. PUR.
pub fn shown(release: &Release, audience: &Audience<'_>) -> Vec<WhatsNewFeature> {
    let here = |item: &&Item| {
        (audience.is_admin || !item.admin_only)
            && item.capability.is_none_or(|key| (audience.capable)(key))
            && item.requires.is_none_or(|name| audience.traits.contains(&name))
    };
    let told = |item: &Item| WhatsNewFeature {
        id: item.id,
        kind: item.kind,
        title_key: format!("{}_{}_title", item.prefix, item.id),
        body_key: format!("{}_{}_body", item.prefix, item.id),
        scene: item.scene,
        route: item.route,
        version: release.version,
    };
    release.features.iter().filter(here).map(told).collect()
}

#[cfg(test)]
mod tests {
    use tentacle_gpui_kit::i18n;

    use super::*;

    const REGISTRY: &str =
        include_str!("../../../../../../core/crates/tentacle-core/src/library/whats_new/registry.rs");

    fn all(is_admin: bool) -> Vec<WhatsNewFeature> {
        let audience = Audience {
            is_admin,
            capable: &|_| true,
            traits: &["liquidGlass", "liquidGlassPlayer", "jellyfinDirect"],
        };
        RELEASES.iter().flat_map(|release| shown(release, &audience)).collect()
    }

    #[test]
    fn the_list_is_the_one_of_the_engine() {
        let known = REGISTRY.matches("Feature::new(").count();
        assert_eq!(all(true).len(), known, "le registre du moteur a changé");
        for feature in all(true) {
            let line = format!("\"{}\", Kind::{:?}, \"{}\"", feature.id, feature.kind, feature.scene);
            assert!(REGISTRY.contains(&line), "{line}");
        }
    }

    #[test]
    fn every_feature_has_its_words() {
        for feature in all(true) {
            for key in [&feature.title_key, &feature.body_key] {
                let key = format!("whatsNew:{key}");
                assert_ne!(i18n::tr(&key), key);
            }
        }
    }

    /// L'écran dit la 1.60 dès maintenant, avant même que l'app n'en porte le numéro : la page ne regarde pas la
    /// version de l'app. La feuille du lancement, elle, attend ce numéro (`whatsNewDecide`).
    #[test]
    fn the_page_opens_on_the_newest_release_and_its_poster() {
        assert_eq!(RELEASES[0].version, "1.60.0");
        assert!(RELEASES[0].features.len() <= 6);
        assert_ne!(poster("1.60.0").0, poster("1.50.0").0);
        assert!(!poster("1.60.0").0.contains("mueSettings:"));
    }

    #[test]
    fn what_is_not_here_is_not_told() {
        assert!(all(false).len() < all(true).len());
        let bare = Audience {
            is_admin: true,
            capable: &|_| false,
            traits: &[],
        };
        let release = RELEASES
            .iter()
            .find(|release| release.version == "1.50.0")
            .expect("la 1.50");
        let ids: Vec<_> = shown(release, &bare).into_iter().map(|feature| feature.id).collect();
        assert!(!ids.contains(&"nativeGlass") && !ids.contains(&"directJellyfin"));
        assert!(ids.contains(&"offline"));
    }
}
