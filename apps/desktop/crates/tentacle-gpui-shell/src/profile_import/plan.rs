//! Les RÈGLES de la reprise d'un profil (PURES, testées) : quelles clés passent, d'où vient la
//! session, ce qui ne s'écrase jamais.
//!
//! 1. Ce que l'app a DÉJÀ ne s'écrase pas : on ne comble que les clés absentes.
//! 2. Les sources passent dans l'ordre donné — la 1.50 d'avant (plus récente), puis Electron.
//! 3. La SESSION est un bloc (serveur, jeton, compte, identité de l'appareil, profil en cours,
//!    « voir en tant que ») : elle vient d'UNE source, jamais d'un mélange — un jeton est lié à
//!    l'identité d'appareil qui l'a obtenu. Une session déjà là gagne.
//!
//! ⚠️ Les valeurs portent des jetons : rien ici ne se journalise.

use std::collections::{BTreeMap, BTreeSet};

/// Le marqueur de la reprise, dans le stockage de l'app : présent, plus jamais de reprise.
pub const MARKER_KEY: &str = "tentacle_profile_import";

/// Les clés qui FONT la session (`session/store.rs`, `secure.rs`, `profileSessionStore.ts`).
pub const SESSION_KEYS: [&str; 15] = [
    "tentacle_server_url",
    "tentacle_token",
    "tentacle_user",
    "tentacle_device_id",
    "tentacle_device_id_jf",
    "tentacle_direct_session",
    "tentacle_last_session_mode",
    "tentacle_credentials",
    "tentacle_account_session",
    "tentacle_profile_session",
    "tentacle_admin_token",
    "tentacle_admin_user",
    "tentacle_impersonation",
    "tentacle_jellyfin_token",
    "tentacle_jellyfin_url",
];
/// La graine de l'appareil : jamais effacée (c'est l'appareil, pas la session).
const SEED_KEY: &str = "tentacle_device_id";
/// Sans aucune session à reprendre, ce qui garde l'appareil et prépare la connexion se reprend
/// quand même : le serveur (prérempli), la graine (le même appareil chez Jellyfin), l'écran de
/// connexion d'avant (H-13).
const DEVICE_KEYS: [&str; 3] = ["tentacle_server_url", SEED_KEY, "tentacle_last_session_mode"];
/// Sa présence EST la session (`session/store.rs` › `load`).
const USER_KEY: &str = "tentacle_user";
/// La dernière version des nouveautés vue (contrat de l'axe `nouveautes`, `besoins/nouveautes.md`) :
/// jamais un RECUL — la plus récente de l'app et des sources gagne.
pub const WHATS_NEW_KEY: &str = "tentacle_whats_new_seen";
/// Un Electron TROUVÉ sans version lisible : « vu jusqu'au bout d'Electron » — seule la 1.50 se montre.
pub const ELECTRON_SEEN_FLOOR: &str = "1.49.0";
/// Au-delà, une valeur est un cache, pas un réglage.
pub const MAX_VALUE_BYTES: usize = 512 * 1024;

/// D'où vient une source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Le profil de la 1.50 d'avant (dossier d'essai) : le format de CE bureau.
    Previous,
    /// Le `localStorage` d'Electron.
    Electron,
}

impl Origin {
    pub fn name(self) -> &'static str {
        match self {
            Self::Previous => "previous",
            Self::Electron => "electron",
        }
    }
}

pub struct Source {
    pub origin: Origin,
    pub pairs: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Set(String, String),
    Remove(String),
}

/// D'où vient la session après la reprise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionChoice {
    /// L'app en avait une : elle reste.
    Kept,
    From(Origin),
    None,
}

impl SessionChoice {
    pub fn name(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::From(origin) => origin.name(),
            Self::None => "none",
        }
    }
}

pub struct Plan {
    pub steps: Vec<Step>,
    pub session: SessionChoice,
    /// Les clés hors session comblées.
    pub filled: usize,
}

/// Une clé d'une source passe-t-elle ? Les caches et les clés de banc d'Electron restent derrière ;
/// la racine des médias se règle avec les titres gardés, jamais par recopie.
pub fn importable(origin: Origin, key: &str, value: &str) -> bool {
    if !key.starts_with("tentacle_") || key == MARKER_KEY || key == "tentacle_downloads_root" {
        return false;
    }
    if value.len() > MAX_VALUE_BYTES {
        return false;
    }
    match origin {
        Origin::Previous => true,
        Origin::Electron => {
            !matches!(
                key,
                // Le cache de React Query du web (3 Mo chez Damien) et l'index du cache de pochettes
                // d'Electron : rien que ce bureau relise.
                "tentacle_query_cache_v1"
                    | "tentacle_octave_art_known"
                    | "tentacle_test"
                    | "tentacle_tests"
                    | "tentacle_probe"
            ) && !key.starts_with("tentacle_debug_")
        }
    }
}

/// `1.43.0` → [1, 43, 0] : les nombres de tête (le moteur ne lit qu'une valeur qui commence par
/// `\d+.\d+`). Illisible : `None`.
fn version_of(raw: &str) -> Option<Vec<u64>> {
    let text = raw.trim();
    let head: String = text.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let parts: Vec<u64> = head.split('.').map_while(|part| part.parse().ok()).collect();
    (parts.len() >= 2).then_some(parts)
}

/// La version des nouveautés à écrire, si elle fait AVANCER celle de l'app.
fn whats_new_step(current: Option<&str>, sources: &[Source], electron_found: bool) -> Option<Step> {
    let here = current.and_then(version_of);
    let best = sources
        .iter()
        .filter_map(|source| source.pairs.get(WHATS_NEW_KEY))
        .filter_map(|value| version_of(value).map(|version| (version, value)))
        .max_by(|a, b| a.0.cmp(&b.0));
    let value = match (best, here) {
        (Some((version, value)), here) if here.as_ref().is_none_or(|here| &version > here) => value.trim().to_owned(),
        (None, None) if electron_found => ELECTRON_SEEN_FLOOR.to_owned(),
        _ => return None,
    };
    Some(Step::Set(WHATS_NEW_KEY.to_owned(), value))
}

/// Le plan de la reprise. `current` : la valeur qu'a déjà l'app ; `electron_found` : un profil
/// d'Electron est là, lisible ou non.
pub fn plan(current: &dyn Fn(&str) -> Option<String>, sources: &[Source], electron_found: bool) -> Plan {
    let present = |key: &str| current(key).is_some_and(|value| !value.is_empty());
    let mut steps = Vec::new();
    let mut written: BTreeSet<String> = BTreeSet::new();
    let has_user = |pairs: &BTreeMap<String, String>| pairs.get(USER_KEY).is_some_and(|user| !user.trim().is_empty());
    let session = if present(USER_KEY) {
        SessionChoice::Kept
    } else if let Some(source) = sources.iter().find(|source| has_user(&source.pairs)) {
        for key in SESSION_KEYS {
            match source.pairs.get(key) {
                Some(value) if importable(source.origin, key, value) => {
                    steps.push(Step::Set(key.to_owned(), value.clone()));
                }
                // Absente de la source : la valeur d'ici (une identité adoptée d'une session morte…)
                // ne doit pas se mêler au bloc repris. La graine reste.
                _ if key != SEED_KEY && present(key) => steps.push(Step::Remove(key.to_owned())),
                _ => {}
            }
            written.insert(key.to_owned());
        }
        SessionChoice::From(source.origin)
    } else {
        SessionChoice::None
    };
    let mut filled = 0;
    if let Some(step) = whats_new_step(current(WHATS_NEW_KEY).as_deref(), sources, electron_found) {
        steps.push(step);
        filled += 1;
    }
    written.insert(WHATS_NEW_KEY.to_owned());
    for source in sources {
        for (key, value) in &source.pairs {
            let session_key = SESSION_KEYS.contains(&key.as_str());
            let device_key = session == SessionChoice::None && DEVICE_KEYS.contains(&key.as_str());
            if (session_key && !device_key) || written.contains(key) || present(key) {
                continue;
            }
            if importable(source.origin, key, value) {
                steps.push(Step::Set(key.clone(), value.clone()));
                written.insert(key.clone());
                filled += usize::from(!session_key);
            }
        }
    }
    Plan { steps, session, filled }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
