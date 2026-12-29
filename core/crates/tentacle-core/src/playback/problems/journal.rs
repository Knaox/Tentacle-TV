//! LE JOURNAL LOCAL des échecs montrés : les cinquante derniers, chacun avec ce qui aide à le comprendre — l'écran, l'appareil,
//! les versions, et la lecture en cours telle que le moteur la connaît. Il ne quitte jamais l'appareil de lui-même.
//!
//! Sans secret : ni jeton, ni mot de passe, ni adresse. Tout texte passe par `scrub`, tout identifiant par `safe_id`.
//! La forme gardée est celle du mobile d'avant (`problemJournal.ts`) : son journal se relit tel quel.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::redact::scrub;
use super::types::{ProblemDetail, ProblemSeverity};
use crate::context::CoreContext;
use crate::family::iso_date::{js_date_parse, js_to_iso_string};
use crate::playback::session::evidence;
use crate::playback::tracking::TrackingPlayMethod;

/// ⚠️ Clé de l'app d'avant : elle traverse, elle ne se renomme pas.
pub const PROBLEM_JOURNAL_KEY: &str = "tentacle_problem_journal";
const CAPACITY: usize = 50;
/// La même erreur à la chaîne (un lecteur qui réessaie) ne pousse pas les autres dehors.
const REPEAT_MS: i64 = 5_000;
const LINES_MAX: usize = 12;
const LINE_MAX: usize = 240;

/// Ce que l'app seule sait de l'appareil.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct ProblemAppliance {
    /// « ios », « android », « macos »…
    pub platform: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    /// « phone », « tablet », « desktop », « tv ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_factor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_build: Option<String>,
    /// La version du serveur Tentacle : le moteur la pose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_version: Option<String>,
}

/// Un échec vient de se montrer.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProblemNote {
    /// Le code du support (« playbackStart/transcodeFailed »).
    pub code: String,
    pub severity: ProblemSeverity,
    #[serde(default)]
    pub details: Vec<ProblemDetail>,
    /// Les mêmes détails, dans la langue de l'app, si elle les a déjà écrits.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub lines: Option<Vec<String>>,
    /// La page où il s'est montré ; sa requête n'est pas gardée.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub screen: Option<String>,
    pub appliance: ProblemAppliance,
}

/// La lecture en cours au moment de l'échec.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct PlaybackEvidence {
    /// « mpv », « AVPlayer », « ExoPlayer », « cast ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// `DirectPlay`, `DirectStream`, `Transcode`, ou `Local` : un fichier gardé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_method: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub transcode_reasons: Vec<String>,
    /// « auto », « original », ou le débit choisi (« 8000000 »).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
}

impl PlaybackEvidence {
    /// Le nom de Jellyfin pour cette façon de lire.
    pub fn method(method: TrackingPlayMethod) -> String {
        super::types::wire_name(&method)
    }

    fn clean(self) -> Option<Self> {
        let reasons = self.transcode_reasons.iter().filter_map(|reason| safe_id(reason, 60));
        let clean = Self {
            engine: safe(self.engine, 40),
            play_method: safe(self.play_method, 20),
            transcode_reasons: reasons.take(8).collect(),
            quality: safe(self.quality, 40),
            play_session_id: safe(self.play_session_id, 64),
            item_id: safe(self.item_id, 64),
        };
        (clean != Self::default()).then_some(clean)
    }
}

/// Une ligne du journal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, optional_fields)]
pub struct ProblemEntry {
    pub code: String,
    pub severity: ProblemSeverity,
    /// L'heure, en ISO 8601 (UTC).
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    pub environment: ProblemAppliance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback: Option<PlaybackEvidence>,
    pub details: Vec<String>,
    /// Combien de fois de suite, si ce n'est pas une seule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeated: Option<u32>,
}

/// Le journal en mémoire ; `None` : pas encore relu.
#[derive(Default)]
struct Journal(Option<Vec<ProblemEntry>>);

/// Un identifiant n'a que ces caractères : aucun texte libre ne s'y glisse.
fn safe_id(value: &str, max: usize) -> Option<String> {
    let kept = |c: &char| c.is_ascii_alphanumeric() || "._:/@+[]()-".contains(*c);
    let clean: String = value.chars().filter(kept).take(max).collect();
    (!clean.is_empty()).then_some(clean)
}

fn safe(value: Option<String>, max: usize) -> Option<String> {
    safe_id(&value?, max)
}

fn clean_appliance(appliance: ProblemAppliance, server_version: Option<String>) -> ProblemAppliance {
    ProblemAppliance {
        platform: safe_id(&appliance.platform, 40).unwrap_or_else(|| "unknown".to_owned()),
        os_version: safe(appliance.os_version, 40),
        form_factor: safe(appliance.form_factor, 20),
        app_version: safe(appliance.app_version, 40),
        app_build: safe(appliance.app_build, 40),
        server_version: safe(server_version, 40),
    }
}

/// Un échec de lecture, du hors ligne ou de la télé : la lecture en cours l'éclaire. Ailleurs, elle n'y est pour rien.
fn is_about_playback(code: &str) -> bool {
    ["playback", "offlinePlayback", "cast"]
        .iter()
        .any(|start| code.starts_with(start))
}

fn entry_of(
    note: ProblemNote,
    server_version: Option<String>,
    playback: Option<PlaybackEvidence>,
    now: i64,
) -> ProblemEntry {
    let raw = |detail: &ProblemDetail| {
        let values = serde_json::to_string(&detail.values).unwrap_or_default();
        format!("{} {values}", detail.key)
    };
    let lines = note.lines.unwrap_or_else(|| note.details.iter().map(raw).collect());
    let lines = lines
        .iter()
        .map(|line| scrub(line, LINE_MAX))
        .filter(|line| !line.is_empty());
    let path = note
        .screen
        .as_deref()
        .and_then(|screen| screen.split(['?', '#']).next());
    ProblemEntry {
        at: js_to_iso_string(now).unwrap_or_default(),
        severity: note.severity,
        screen: path.and_then(|path| safe_id(path, 120)),
        environment: clean_appliance(note.appliance, server_version),
        playback: playback
            .filter(|_| is_about_playback(&note.code))
            .and_then(PlaybackEvidence::clean),
        details: lines.take(LINES_MAX).collect(),
        code: safe_id(&note.code, 80).unwrap_or_else(|| "page/unknown".to_owned()),
        repeated: None,
    }
}

/// L'échec en tête ; le même, redit aussitôt, ne fait que compter.
fn push(list: &mut Vec<ProblemEntry>, entry: ProblemEntry) {
    let when = |entry: &ProblemEntry| js_date_parse(&entry.at);
    if let Some(head) = list.first_mut().filter(|head| head.code == entry.code)
        && let (Some(before), Some(now)) = (when(head), when(&entry))
        && now - before < REPEAT_MS
    {
        head.repeated = Some(head.repeated.unwrap_or(1) + 1);
        return;
    }
    list.insert(0, entry);
    list.truncate(CAPACITY);
}

/// Ce que l'app d'avant avait gardé ; une ligne illisible s'oublie, les autres restent.
fn parse(raw: Option<&str>) -> Vec<ProblemEntry> {
    let rows: Vec<Value> = raw.and_then(|raw| serde_json::from_str(raw).ok()).unwrap_or_default();
    let read = rows.into_iter().filter_map(|row| serde_json::from_value(row).ok());
    read.take(CAPACITY).collect()
}

/// Relit le journal gardé, une fois.
async fn open(context: &CoreContext) {
    if context.read_state(|journal: &Journal| journal.0.is_some()) {
        return;
    }
    let raw = context.services.store.get(PROBLEM_JOURNAL_KEY).await.ok().flatten();
    context.with_state(|journal: &mut Journal| {
        journal.0.get_or_insert_with(|| parse(raw.as_deref()));
    });
}

/// Note un échec montré. Un stockage qui refuse ne coûte que la trace.
pub async fn note(context: &CoreContext, note: ProblemNote) {
    let playback = evidence(context);
    let entry = entry_of(
        note,
        crate::session::tentacle_version(context),
        playback,
        context.now_ms(),
    );
    open(context).await;
    let list = context.with_state(|journal: &mut Journal| {
        let list = journal.0.get_or_insert_default();
        push(list, entry);
        list.clone()
    });
    let _ = context.services.store.set_json(PROBLEM_JOURNAL_KEY, &list).await;
}

/// Le journal, le plus récent d'abord : ce que « Signaler un problème » joindra.
pub async fn entries(context: &CoreContext) -> Vec<ProblemEntry> {
    open(context).await;
    context.read_state(|journal: &Journal| journal.0.clone().unwrap_or_default())
}
