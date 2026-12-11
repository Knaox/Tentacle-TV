//! Les essais des mises à jour du bureau : la règle par CAS (`cases`), puis BALAYÉE sur
//! une grille contre des propriétés écrites à part (`invariants`), la lecture du
//! manifeste (`reading`), le domaine par la porte (`door`), le canal de développement, où
//! le numéro de build compte (`dev_builds`), son build OBLIGATOIRE (`dev_mandatory`), et les
//! builds de test d'Apple (`testflight`).

mod beta_channel;
mod cases;
mod desk;
mod dev_builds;
mod dev_mandatory;
mod door;
mod door_channels;
mod invariants;
mod listing;
mod listing_floor;
mod properties;
mod reading;
mod server_notice;
mod testflight;

use super::manifest::{Asset, Level, Manifest, StoreEntry};
use super::memory::DeviceMemory;
use super::rule::{Device, FeedReading, InstallChannel, Phase, RuleInput, Verdict, decide};
use super::version::Version;

pub(super) const NOW: i64 = 1_000_000;
pub(super) const KEY: &str = "macos-arm64";

pub(super) fn v(text: &str) -> Version {
    Version::parse(text).expect("une version")
}

pub(super) fn asset() -> Asset {
    Asset {
        url: "https://example.org/a.tar.xz".to_owned(),
        sha256: "a".repeat(64),
        size: 1,
    }
}

/// Un manifeste du canal stable, avec l'archive de cet appareil.
pub(super) fn manifest(version: &str, level: Level) -> Manifest {
    Manifest {
        version: v(version),
        channel: "stable".to_owned(),
        level,
        issued_at: 100,
        assets: [(KEY.to_owned(), asset())].into(),
        ..Manifest::default()
    }
}

pub(super) fn store(name: &str) -> InstallChannel {
    InstallChannel::Store { store: name.to_owned() }
}

pub(super) fn served(mut manifest: Manifest, name: &str, version: &str) -> Manifest {
    manifest.stores.insert(
        name.to_owned(),
        StoreEntry {
            version: v(version),
            url: "https://apps.example/app".to_owned(),
            build: 0,
            min_build: 0,
        },
    );
    manifest
}

/// Un appareil et ce qu'il sait : la règle se rejoue en changeant un champ.
#[derive(Clone)]
pub(super) struct Bench {
    pub current: Version,
    /// Le build compilé dans l'app (0 : inconnu).
    pub current_build: u64,
    /// Le canal du flux COMPILÉ dans l'app.
    pub channel: &'static str,
    pub install: InstallChannel,
    pub feed: FeedReading,
    pub memory: DeviceMemory,
    pub quiet: bool,
    pub now: i64,
    pub device: Device,
}

impl Bench {
    pub fn new(current: &str, manifest: Manifest) -> Self {
        Self {
            current: v(current),
            current_build: 0,
            channel: "stable",
            install: InstallChannel::SelfReplace,
            feed: FeedReading::Verified(Box::new(manifest)),
            memory: DeviceMemory::default(),
            quiet: false,
            now: NOW,
            device: Device::default(),
        }
    }

    /// La copie est prête (canal hors boutique).
    pub fn ready(mut self) -> Self {
        self.device.phase = Phase::Ready;
        self
    }

    pub fn on(mut self, install: InstallChannel) -> Self {
        self.install = install;
        self
    }

    /// Une app du canal de développement, à tel build, face à un flux `dev` de tel build.
    pub fn dev(mut self, current_build: u64, feed_build: u64) -> Self {
        (self.channel, self.current_build) = ("dev", current_build);
        if let FeedReading::Verified(manifest) = &mut self.feed {
            (manifest.channel, manifest.build) = ("dev".to_owned(), feed_build);
        }
        self
    }

    pub fn decide(&self) -> Verdict {
        decide(&RuleInput {
            current: &self.current,
            current_build: self.current_build,
            feed_channel: self.channel,
            install: &self.install,
            platform_key: KEY,
            feed: &self.feed,
            memory: &self.memory,
            quiet: self.quiet,
            now: self.now,
            device: self.device,
        })
    }
}
