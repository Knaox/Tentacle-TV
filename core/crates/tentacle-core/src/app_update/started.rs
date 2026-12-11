//! Ce que le pilote dit de l'installation, une fois par lancement : la version et le build
//! en service, le canal du flux, la clé de son archive, comment elle se met à jour.

use super::kinds::InstallChannel;
use super::release::current_label;
use super::version::Version;

pub struct Started {
    pub(super) current: Version,
    /// Le numéro de build compilé dans l'app (0 : inconnu) — lu sur le canal `dev` seulement.
    pub(super) current_build: u64,
    pub(super) feed_channel: String,
    pub(super) platform_key: String,
    pub(super) install: InstallChannel,
    pub(super) enabled: bool,
    /// Le choix « versions bêta » est offert (`beta.rs`).
    pub(super) beta_offered: bool,
}

impl Started {
    pub fn new(
        current: &str,
        current_build: u64,
        feed_channel: String,
        platform_key: String,
        install: InstallChannel,
        enabled: bool,
    ) -> Option<Self> {
        Some(Self {
            current: Version::parse(current)?,
            current_build,
            feed_channel,
            platform_key,
            install,
            enabled,
            beta_offered: false,
        })
    }

    /// Le pilote dit si le flux compilé a un frère (`stable` ↔ `beta`).
    pub fn offering_beta(mut self, offered: bool) -> Self {
        self.beta_offered = offered && self.enabled;
        self
    }

    /// Le nom de la sortie en service (« 1.50.0 », ou « 1.50.0+1538123 » sur le canal `dev`).
    pub fn label(&self) -> String {
        current_label(&self.current, self.current_build, &self.feed_channel)
    }
}
