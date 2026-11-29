//! La mesure du débit RÉEL de la connexion par le téléchargement témoin de
//! Jellyfin, `GET /Playback/BitrateTest?size=N` — sa part PURE : ce qu'on
//! demande, dans quel ordre, et ce qu'on tire des durées.
//!
//! Portage à l'identique de `jellyfin/bitrateMeasure.ts` (api-client). La
//! mesure est UNE photographie, pas un tuner permanent : gardée 10 min, et
//! tout échec rend « rien » — l'appelant n'applique alors AUCUN plafond. Elle
//! suit la voie du média : une mesure prise sur une voie ne vaut pas pour une
//! autre (`bitrate_route_key`).
//!
//! Deux façons de chronométrer, selon ce que le réseau de l'hôte sait dire :
//! - `Stream` : le temps du CORPS seul, compté à l'arrivée des en-têtes (un
//!   navigateur lit le corps en flux) — deux passes, la meilleure ;
//! - `Buffered` : la réponse n'arrive qu'avec le corps ENTIER (React Native,
//!   et le réseau du cœur) — la latence d'abord, deux petites requêtes, puis
//!   le témoin, deux passes ; le débit, c'est le témoin moins la latence.
//!
//! Le TypeScript mène les requêtes lui-même ; ici la règle DIT la requête
//! suivante (`next_request`) et reçoit ce qu'elle a donné (`record`).

use crate::playback::js_number::js_round;
use crate::playback::recovery::{js_max, js_min};

/// La taille du témoin, en octets.
pub const BITRATE_TEST_SIZE_BYTES: f64 = 3_000_000.0;
/// Au-delà, une requête de la mesure est abandonnée.
pub const BITRATE_TEST_TIMEOUT_MS: f64 = 8_000.0;
/// La durée de vie d'une mesure.
pub const BITRATE_CACHE_MS: f64 = 10.0 * 60_000.0;
// Bornes de vraisemblance : en dessous, la mesure dit surtout que le réseau
// était en panne ; au-dessus, que le corps était déjà dans un cache local.
pub const BITRATE_MIN_BPS: f64 = 100_000.0;
pub const BITRATE_MAX_BPS: f64 = 1_000_000_000.0;
/// La petite requête qui ne mesure que la latence (aller-retour, serveur, proxy).
pub const BITRATE_LATENCY_PROBE_BYTES: f64 = 1_000.0;

/// La clé d'une voie : une mesure de la voie proxy ne vaut pas pour la voie
/// directe. `direct_media_base_url` : l'adresse de Jellyfin quand le média y
/// va en direct.
pub fn bitrate_route_key(direct_media_base_url: Option<&str>) -> String {
    match direct_media_base_url {
        Some(base) => format!("direct:{base}"),
        None => "proxy".to_owned(),
    }
}

/// Des bits/s bornés, ou rien (durée nulle, valeur invraisemblable).
pub fn bounded_bps(bytes: f64, seconds: f64) -> Option<f64> {
    // `!(seconds > 0)` : une durée nulle, négative ou `NaN`.
    if seconds.is_nan() || seconds <= 0.0 {
        return None;
    }
    let bps = js_round((bytes * 8.0) / seconds);
    (BITRATE_MIN_BPS..=BITRATE_MAX_BPS).contains(&bps).then_some(bps)
}

/// Ce qu'une requête de la mesure a donné.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BitrateSample {
    /// La durée chronométrée, en secondes (le corps seul en `Stream`, la
    /// requête entière en `Buffered`).
    Seconds { seconds: f64 },
    /// La réponse n'est pas arrivée dans le délai — ce n'est pas un échec du serveur.
    TimedOut,
    /// Le serveur a refusé, ou le réseau a cassé.
    Failed,
}

impl BitrateSample {
    fn seconds(self) -> Option<f64> {
        match self {
            Self::Seconds { seconds } => Some(seconds),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitrateMeasureMode {
    Stream,
    Buffered,
}

/// Une mesure en cours : les requêtes déjà faites, et son verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct BitrateMeasureRun {
    mode: BitrateMeasureMode,
    samples: Vec<BitrateSample>,
    /// `Some` : la mesure est finie (`Some(None)` : sans résultat).
    verdict: Option<Option<f64>>,
}

impl BitrateMeasureRun {
    pub fn new(mode: BitrateMeasureMode) -> Self {
        Self {
            mode,
            samples: Vec::new(),
            verdict: None,
        }
    }

    /// La taille à demander ensuite (`?size=N`) ; rien : la mesure est finie.
    pub fn next_request(&self) -> Option<f64> {
        if self.verdict.is_some() {
            return None;
        }
        let probes = match self.mode {
            BitrateMeasureMode::Stream => 0,
            BitrateMeasureMode::Buffered => 2,
        };
        Some(if self.samples.len() < probes {
            BITRATE_LATENCY_PROBE_BYTES
        } else {
            BITRATE_TEST_SIZE_BYTES
        })
    }

    /// Ce que la requête demandée a donné.
    pub fn record(&mut self, sample: BitrateSample) {
        if self.verdict.is_some() {
            return;
        }
        self.samples.push(sample);
        self.verdict = match self.mode {
            BitrateMeasureMode::Stream => self.stream_verdict(),
            BitrateMeasureMode::Buffered => self.buffered_verdict(),
        };
    }

    /// Le débit mesuré, en bits/s ; `None` tant qu'elle n'est pas finie, ou
    /// finie sans résultat (`is_done` les départage).
    pub fn result(&self) -> Option<f64> {
        self.verdict.flatten()
    }

    pub fn is_done(&self) -> bool {
        self.verdict.is_some()
    }

    /// Deux passes, la meilleure retenue. La première paie ce qu'aucun
    /// segment de lecture ne paiera (connexion à ouvrir, montée en régime
    /// TCP, la concurrence des affiches de l'accueil) : seule, elle bridait à
    /// tort. La seconde part sur une connexion déjà chaude.
    fn stream_verdict(&self) -> Option<Option<f64>> {
        let pass = |sample: &BitrateSample| {
            sample
                .seconds()
                .and_then(|seconds| bounded_bps(BITRATE_TEST_SIZE_BYTES, seconds))
        };
        let Some(first) = pass(self.samples.first()?) else {
            return Some(None);
        };
        let second = pass(self.samples.get(1)?);
        Some(Some(js_max(first, second.unwrap_or(0.0))))
    }

    /// La latence d'abord — deux petites requêtes, la meilleure (la première
    /// ouvre la connexion) —, puis le témoin, deux passes, la meilleure.
    ///
    /// Un témoin hors délai alors que les DEUX sondes ont répondu dit quand
    /// même quelque chose : le lien porte moins que 3 Mo en 8 s. Cette borne
    /// haute est retenue, sans seconde passe — sinon la connexion la plus
    /// lente, celle qui a le plus besoin du plafond, n'en aurait aucun. Une
    /// sonde muette, elle, ne dit rien du débit : pas de mesure.
    fn buffered_verdict(&self) -> Option<Option<f64>> {
        let Some(first_probe) = self.samples.first()?.seconds() else {
            return Some(None);
        };
        let second_probe = self.samples.get(1)?.seconds();
        let latency = js_min(first_probe, second_probe.unwrap_or(first_probe));
        let first = match *self.samples.get(2)? {
            BitrateSample::TimedOut => {
                let ceiling = second_probe
                    .and_then(|_| bounded_bps(BITRATE_TEST_SIZE_BYTES, BITRATE_TEST_TIMEOUT_MS / 1_000.0 - latency));
                return Some(ceiling);
            }
            BitrateSample::Failed => return Some(None),
            BitrateSample::Seconds { seconds } => seconds,
        };
        let second = self.samples.get(3)?.seconds();
        let total = js_min(first, second.unwrap_or(first));
        Some(bounded_bps(BITRATE_TEST_SIZE_BYTES, total - latency))
    }
}

/// Une mesure retenue : son débit, son heure, sa voie.
#[derive(Clone, Debug, PartialEq)]
pub struct BitrateMeasured {
    pub bps: f64,
    pub at: f64,
    pub route: String,
}

/// La dernière mesure (bits/s) si elle a moins de 10 min, sinon rien. Avec
/// une voie (`wanted_route`), seulement si elle a été prise sur CETTE voie :
/// une mesure du direct ne dit rien d'une lecture repassée par le proxy.
/// Aucun plafond le temps de remesurer vaut mieux qu'un plafond venu d'un
/// autre lien.
pub fn cached_bitrate(measured: Option<&BitrateMeasured>, wanted_route: Option<&str>, now: f64) -> Option<f64> {
    let measured = measured?;
    if wanted_route.is_some_and(|route| route != measured.route) {
        return None;
    }
    (now - measured.at <= BITRATE_CACHE_MS).then_some(measured.bps)
}
