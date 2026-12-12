//! LA RÈGLE des mises à jour du bureau — pure : ni réseau, ni horloge, ni fichier.
//!
//!   version courante, manifeste vérifié (ou son refus), réglage, canal, état de
//!   l'appareil  →  un VERDICT (rien, proposer, insister, bloquer) et ce que fait le bouton.
//!
//! - NORMALE : un avis discret, une fois par version, jamais pendant une lecture ;
//!   « Ne plus m'informer » la tait (elle seule).
//! - IMPORTANTE (elle-même, ou une normale qui traverse une importante jamais reçue,
//!   `majorSince`) : un avis qui insiste ; « Plus tard » le remet au lendemain, rien ne le fait taire.
//! - OBLIGATOIRE (`critical`, ou version courante sous le plancher `minVersion`) : un écran
//!   plein, sans échappatoire.
//!
//! Canaux `dev` et `beta` (`release.rs`) : à version égale, un BUILD supérieur est une
//! mise à jour NORMALE — OBLIGATOIRE seulement sous le PLANCHER DES BUILDS que la livraison a
//! signé (`minBuild`, L-15 : celui des archives, ou celui de la boutique qui sert cette
//! installation). Le niveau (`severity`) et `minVersion` parlent d'une VERSION : un build de plus
//! ne les lit pas. Sur `stable`, le build n'est pas lu. Une
//! installation de TEST d'Apple (TestFlight, flux `dev` seulement, `store_origin.rs`) compare le build que
//! TestFlight sert ; son bouton ouvre TestFlight, l'avis offre le retour à l'App Store.
//!
//! JAMAIS de blocage sans réseau, sur un flux refusé ou rejoué, sans archive pour cet
//! appareil, pour une version revenue en arrière, ni tant que la boutique ne SERT pas
//! une version qui lève le blocage.

pub use super::kinds::{ButtonAction, Device, FeedReading, InstallChannel, Phase, Prompt};
use super::manifest::Level;
use super::memory::DeviceMemory;
use super::release::{builds_count, release_label};
use super::store_origin::offers_stable_exit;
use super::version::Version;

/// Choix par défaut de la cheffe (14/11), à trancher par Damien — une ligne chacun.
/// (1) Une normale INFORME (avis discret) ; `false` : silencieuse, comme sous CEF.
pub const NORMAL_INFORMS_BY_DEFAULT: bool = true;
/// (2) Réglage « Ne plus m'informer » allumé : la normale se pose quand même à la
/// fermeture, là où l'app sait se remplacer ; `false` : elle attend un geste.
pub const QUIET_NORMAL_INSTALLS_ON_QUIT: bool = true;
/// Choix de la session `maj` : là où l'app ne sait PAS se remplacer (paquet, dossier
/// protégé) mais où une archive existe, l'obligatoire bloque et l'écran dit comment.
pub const MANDATORY_BLOCKS_WITHOUT_SELF_REPLACE: bool = true;

pub struct RuleInput<'a> {
    pub current: &'a Version,
    /// Le numéro de build de l'app en service (0 : inconnu). Lu sur le canal `dev` seulement.
    pub current_build: u64,
    /// Le canal du flux (« stable », « beta », « dev »).
    pub feed_channel: &'a str,
    pub install: &'a InstallChannel,
    /// La clé de l'archive de CET appareil dans `Manifest::assets`.
    pub platform_key: &'a str,
    pub feed: &'a FeedReading,
    pub memory: &'a DeviceMemory,
    /// « Ne plus m'informer des mises à jour ».
    pub quiet: bool,
    /// Secondes Unix.
    pub now: i64,
    pub device: Device,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub prompt: Prompt,
    /// Le niveau EFFECTIF pour cet appareil.
    pub level: Level,
    pub action: ButtonAction,
    /// La version que cet appareil peut recevoir.
    pub target: Option<Version>,
    /// Le NOM de cette sortie (`release_label` : la version, build compris sur le canal `dev`) —
    /// ce que le pilote prépare et ce que l'appareil retient ; vide : aucune.
    pub release: String,
    /// Une version plus récente existe ici (Réglages › À propos), même si rien ne s'affiche.
    pub available: bool,
    /// Télécharger, vérifier et préparer en fond (canal hors boutique).
    pub prepare: bool,
    /// Poser la copie préparée à la fermeture, sans bruit.
    pub install_on_quit: bool,
    /// « Plus tard » proposé.
    pub can_postpone: bool,
    /// Ce que « Plus tard » retient (l'importante de référence, ou la normale vue).
    pub key: String,
    /// L'avis offre le retour à la version stable (« Installer la version App Store ») : une
    /// installation de test d'Apple seulement (`store_origin.rs`).
    pub stable_exit: bool,
    /// Code stable : journaux, tests, écran.
    pub reason: &'static str,
}

fn none(reason: &'static str) -> Verdict {
    Verdict {
        reason,
        ..Verdict::default()
    }
}

fn action_of(install: &InstallChannel) -> ButtonAction {
    match install {
        InstallChannel::SelfReplace => ButtonAction::Install,
        InstallChannel::Store { .. } => ButtonAction::OpenStore,
        InstallChannel::PackageManager { .. } | InstallChannel::Manual { .. } => ButtonAction::Explain,
    }
}

/// L'obligatoire bloque-t-elle MAINTENANT ? Hors boutique : seulement si elle peut
/// s'installer (en route sans échec, ou prête) — après un échec, on prévient sans bloquer.
fn blocks_now(install: &InstallChannel, device: Device) -> bool {
    match install {
        InstallChannel::SelfReplace => device.phase != Phase::Failed && !device.retrying,
        InstallChannel::Store { .. } => true,
        InstallChannel::PackageManager { .. } | InstallChannel::Manual { .. } => MANDATORY_BLOCKS_WITHOUT_SELF_REPLACE,
    }
}

pub fn decide(input: &RuleInput<'_>) -> Verdict {
    let manifest = match input.feed {
        FeedReading::NotChecked => return none("not-checked"),
        FeedReading::Unreachable => return none("offline"),
        FeedReading::Refused(_) => return none("feed-refused"),
        FeedReading::Verified(manifest) => manifest,
    };
    if manifest.channel != input.feed_channel {
        return none("other-channel");
    }
    if manifest.issued_at < input.memory.last_issued_at {
        return none("stale-manifest");
    }
    let (current, self_replace) = (input.current, *input.install == InstallChannel::SelfReplace);
    // Ce que CET appareil peut recevoir : la version du flux s'il a son archive, ou ce
    // que sa boutique sert aujourd'hui.
    // Le build ne compte que sur `dev` et `beta`. Une boutique a les SIENS : celui de son entrée
    // (TestFlight), jamais celui de l'archive — une boutique qui n'en dit aucun n'en a pas.
    let builds = builds_count(input.feed_channel);
    // Le plancher des builds suit la MÊME source : l'entrée de la boutique, ou les archives.
    let builds_of = |build: u64, floor: u64| if builds { (build, floor) } else { (0, 0) };
    let (target, installable, (build, build_floor)) = match input.install {
        InstallChannel::Store { store } => match manifest.stores.get(store) {
            Some(entry) => (entry.version.clone(), true, builds_of(entry.build, entry.min_build)),
            None => return none("store-not-serving"),
        },
        _ => (
            manifest.version.clone(),
            manifest.assets.contains_key(input.platform_key),
            builds_of(manifest.build, manifest.min_build),
        ),
    };
    // Canal `dev` : la MÊME version, reconstruite plus tard — une mise à jour normale.
    let rebuilt = target == *current && build > input.current_build;
    if target <= *current && !rebuilt {
        let behind = manifest.version > *current;
        return none(if behind { "store-not-serving" } else { "up-to-date" });
    }
    let release = release_label(&target, build);
    if input.memory.is_bad(&release) {
        return none("rolled-back");
    }
    let below_floor = manifest.min_version.as_ref().is_some_and(|floor| current < floor);
    let critical = manifest.level == Level::Mandatory;
    // Sous le plancher des builds (canal `dev`) ; un build inconnu (0) ne l'est jamais.
    let below_build_floor = input.current_build > 0 && input.current_build < build_floor;
    // Un build de plus n'est ni important ni obligatoire par le NIVEAU (il parle d'une version) :
    // seulement sous le plancher des builds signé par la livraison.
    let mandatory = below_build_floor || (!rebuilt && (below_floor || critical));
    // Installer `target` lève-t-il le blocage ? (Une boutique en retard ne le lève pas.) Pour un
    // build de plus, seul le plancher des builds compte.
    let builds_cure = !below_build_floor || build >= build_floor;
    let versions_cure = rebuilt
        || manifest
            .min_version
            .as_ref()
            .is_none_or(|floor| !below_floor || target >= *floor)
            && (!critical || target >= manifest.version);
    let cures = builds_cure && versions_cure;
    let base = Verdict {
        action: action_of(input.install),
        target: Some(target.clone()),
        release: release.clone(),
        available: true,
        stable_exit: offers_stable_exit(input.install),
        ..Verdict::default()
    };
    if !installable {
        // Aucune archive pour cet appareil : une obligatoire le DIT, sans bloquer ; une autre se tait.
        let key = release;
        let told = mandatory && !input.memory.snoozed(&key, input.now) && !input.device.playing;
        return Verdict {
            prompt: if told { Prompt::Insist } else { Prompt::None },
            level: if mandatory { Level::Mandatory } else { Level::Normal },
            action: ButtonAction::Explain,
            can_postpone: told,
            key,
            reason: "no-asset",
            ..base
        };
    }
    if mandatory && cures {
        let blocks = blocks_now(input.install, input.device);
        return Verdict {
            prompt: if blocks { Prompt::Block } else { Prompt::Insist },
            level: Level::Mandatory,
            prepare: self_replace,
            install_on_quit: self_replace,
            reason: match () {
                () if !blocks => "mandatory-waiting",
                () if critical && !rebuilt => "critical",
                () if below_floor && !rebuilt => "below-min",
                () => "below-min-build",
            },
            ..base
        };
    }
    // Hors boutique, l'avis paraît DÈS que la mise à jour est connue (demande du 05/12 : il venait
    // trop tard) ; tant que la copie n'est pas PRÊTE, il le dit (`preparing`) et le bouton, pressé
    // tôt, relance dès qu'elle l'est (`session.requested`).
    let ready = !self_replace || matches!(input.device.phase, Phase::Ready | Phase::Applying);
    // Traverse-t-on une importante ? La version elle-même, une importante publiée entre-temps
    // (`majorSince`), ou une obligatoire que la boutique ne sert pas encore.
    let self_important = !rebuilt && manifest.level == Level::Important && target >= manifest.version;
    let crossed = manifest
        .major_since
        .as_ref()
        .filter(|since| current < *since && **since <= target);
    let reference = match (mandatory, self_important, crossed) {
        (true, _, _) | (false, true, _) => Some(release.clone()),
        (false, false, Some(since)) => Some(since.to_string()),
        (false, false, None) => None,
    };
    if let Some(key) = reference {
        let (prompt, reason) = match () {
            () if input.memory.snoozed(&key, input.now) => (Prompt::None, "important-snoozed"),
            () if input.device.playing => (Prompt::None, "waiting-playback"),
            () if !ready => (Prompt::Insist, "preparing"),
            () if mandatory => (Prompt::Insist, "store-pending"),
            () => (Prompt::Insist, "important"),
        };
        return Verdict {
            prompt,
            level: Level::Important,
            prepare: self_replace,
            install_on_quit: self_replace,
            can_postpone: prompt == Prompt::Insist,
            key,
            reason,
            ..base
        };
    }
    let key = release;
    let (prompt, reason) = match () {
        () if input.quiet => (Prompt::None, "normal-quiet"),
        () if !NORMAL_INFORMS_BY_DEFAULT => (Prompt::None, "normal-silent"),
        () if input.memory.seen_normal == key => (Prompt::None, "normal-seen"),
        () if input.device.playing => (Prompt::None, "waiting-playback"),
        () if !ready => (Prompt::Propose, "preparing"),
        () => (Prompt::Propose, "normal"),
    };
    Verdict {
        prompt,
        level: Level::Normal,
        prepare: self_replace,
        install_on_quit: self_replace && (!input.quiet || QUIET_NORMAL_INSTALLS_ON_QUIT),
        can_postpone: prompt == Prompt::Propose,
        key,
        reason,
        ..base
    }
}

/// La route à rouvrir après la relance : celle où l'on était, sauf une LECTURE (elle ne
/// reprend jamais seule) et tout ce qui n'est pas un chemin de l'app.
pub fn resume_route(route: &str) -> Option<&str> {
    let plain = route.starts_with('/') && !route.starts_with("//") && route.len() <= 512;
    let safe = plain && !route.contains("://") && !route.chars().any(char::is_control);
    let playing = route == "/watch" || route.starts_with("/watch/") || route.starts_with("/watch?");
    (safe && !playing && route != "/").then_some(route)
}
