//! La règle de l'assistant côté client — portage de
//! `apps/web/src/components/setupWizard/{wizardModel,wizardPhases}.ts`
//! (parité : `core/parity/setup/model.cases.json`). Le PARCOURS n'est pas
//! décidé ici : il vient du serveur (`SetupContext.flow`) ; le client montre
//! les écrans du parcours en cours, dans l'ordre, et aucun autre.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::flow::{SetupFlowShape, SetupFlowState, SetupPath, SetupStep, path_entry, path_only_steps, setup_stage};

/// Ce que le client lit du contexte de l'assistant (`SetupContext`) : le
/// parcours, et ce qui fixe la liste des écrans. Le reste reste dans le JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextRead {
    pub flow: SetupFlowState,
    /// Le serveur connaît l'écran TMDB (`flow.tmdb` présent).
    pub asks_tmdb: bool,
    pub media_host_path: Option<String>,
    pub media_folders: Option<MediaFolders>,
}

impl ContextRead {
    /// `None` : pas un contexte (un serveur d'avant le parcours n'a pas `flow`).
    pub fn parse(context: &Value) -> Option<Self> {
        let flow_raw = context.get("flow").filter(|flow| flow.is_object())?;
        Some(Self {
            flow: serde_json::from_value(flow_raw.clone()).ok()?,
            asks_tmdb: flow_raw.get("tmdb").is_some(),
            media_host_path: context.get("mediaHostPath").and_then(Value::as_str).map(str::to_owned),
            media_folders: context
                .get("mediaFolders")
                .and_then(|f| serde_json::from_value(f.clone()).ok()),
        })
    }

    pub fn path(&self) -> Option<SetupPath> {
        self.flow.selection.as_ref().map(|selection| selection.path)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupMediaFolders")]
pub struct MediaFolders {
    pub root: String,
    pub movies: String,
    pub tvshows: String,
}

/// La liste des écrans : le code, le parcours, le Jellyfin vide, l'écran TMDB.
pub fn flow_shape(needs_code: bool, context: Option<&ContextRead>) -> SetupFlowShape {
    SetupFlowShape {
        needs_code,
        path: context.and_then(ContextRead::path),
        no_libraries: Some(context.and_then(|c| c.flow.no_libraries).unwrap_or(false)),
        asks_tmdb: Some(context.is_some_and(|c| c.asks_tmdb)),
    }
}

/// Où reprendre une installation commencée : l'étape du serveur ; relié sans
/// le mot de passe en mémoire (jamais gardé) : le premier écran, qui le redemande.
pub fn resume_step(context: &ContextRead, has_credentials: bool) -> SetupStep {
    match context.path() {
        Some(path) if context.flow.linked && !has_credentials => path_entry(path),
        _ => setup_stage(&context.flow),
    }
}

/// Les écrans où le Jellyfin choisi est rappelé en tête.
pub fn shows_chosen_server(step: SetupStep, path: Option<SetupPath>, no_libraries: bool) -> bool {
    path.is_some_and(|path| {
        path_only_steps(path, no_libraries).contains(&step) || matches!(step, SetupStep::Recap | SetupStep::Apply)
    })
}

/// On crée des bibliothèques : Jellyfin neuf, ou configuré trouvé vide.
pub fn creates_libraries(context: Option<&ContextRead>) -> bool {
    context.is_some_and(|c| c.path() == Some(SetupPath::Fresh) || c.flow.no_libraries == Some(true))
}

pub const METADATA_LANGUAGES: [&str; 7] = ["fr", "en", "de", "it", "es", "pt", "nl"];
pub const METADATA_COUNTRIES: [&str; 12] = ["FR", "CH", "BE", "LU", "CA", "US", "GB", "DE", "IT", "ES", "PT", "NL"];

fn default_country(language: &str) -> &'static str {
    match language {
        "fr" => "FR",
        "de" => "DE",
        "it" => "IT",
        "es" => "ES",
        "pt" => "PT",
        "nl" => "NL",
        _ => "US",
    }
}

/// La culture d'interface de Jellyfin, par langue.
pub fn ui_culture_of(language: &str) -> &'static str {
    match language {
        "fr" => "fr",
        "de" => "de",
        "it" => "it",
        "es" => "es",
        "pt" => "pt-PT",
        "nl" => "nl",
        _ => "en-US",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WizardLocale {
    pub language: String,
    pub country: String,
}

/// La langue et le pays proposés d'office : ceux du navigateur, s'ils sont connus.
pub fn default_locale(browser_language: Option<&str>) -> WizardLocale {
    let raw = browser_language.unwrap_or("");
    let mut parts = raw.split('-');
    let lang = parts.next().unwrap_or("").to_lowercase();
    let region = parts.next().unwrap_or("").to_uppercase();
    let language = if METADATA_LANGUAGES.contains(&lang.as_str()) {
        lang
    } else {
        "en".to_owned()
    };
    let country = if METADATA_COUNTRIES.contains(&region.as_str()) {
        region
    } else {
        default_country(&language).to_owned()
    };
    WizardLocale { language, country }
}

fn forbidden(c: char) -> bool {
    matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
}

/// Le nom devient un dossier chez Jellyfin : la même règle que le serveur.
/// (`\s` de JavaScript : les blancs Unicode, comme `js_trim`.)
pub fn is_valid_library_name(name: &str) -> bool {
    let count = name.encode_utf16().count();
    let edge = |c: char| !crate::text::is_js_whitespace(c) && !forbidden(c);
    count > 0
        && count <= 64
        && name.chars().next().is_some_and(edge)
        && name.chars().last().is_some_and(edge)
        && !name.chars().any(forbidden)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupLibraryPlan")]
pub struct LibraryPlan {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SetupExistingLibrary")]
pub struct ExistingLibrary {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub paths: Vec<String>,
}

/// « Films » et « Séries », sauf celles qui existent déjà ; dans la pile, sur les dossiers de `init`.
pub fn default_libraries(
    context: Option<&ContextRead>,
    existing: &[ExistingLibrary],
    movies: &str,
    tvshows: &str,
    in_stack: bool,
) -> Vec<LibraryPlan> {
    let folders = if in_stack {
        context.and_then(|c| c.media_folders.as_ref())
    } else {
        None
    };
    let taken_path = |path: &String| existing.iter().any(|library| library.paths.contains(path));
    let taken_name = |name: &str| {
        existing
            .iter()
            .any(|library| library.name.to_lowercase() == name.to_lowercase())
    };
    [
        (movies, "movies", folders.map(|f| f.movies.clone())),
        (tvshows, "tvshows", folders.map(|f| f.tvshows.clone())),
    ]
    .into_iter()
    .map(|(name, kind, path)| LibraryPlan {
        name: name.to_owned(),
        kind: kind.to_owned(),
        paths: path.into_iter().collect(),
    })
    .filter(|plan| !taken_name(&plan.name) && !plan.paths.iter().any(taken_path))
    .collect()
}

/// Les chemins de l'hôte où déposer les médias (pile complète d'avant).
pub fn host_media_paths(context: Option<&ContextRead>) -> Vec<String> {
    let Some(context) = context else { return Vec::new() };
    let (Some(root), Some(folders)) = (context.media_host_path.as_deref(), context.media_folders.as_ref()) else {
        return Vec::new();
    };
    let root = root.trim_end_matches('/');
    if root.is_empty() {
        return Vec::new();
    }
    // `slice` de JavaScript : en unités UTF-16.
    let skip = folders.root.encode_utf16().count();
    let sub = |path: &str| {
        let rest: Vec<u16> = path.encode_utf16().skip(skip).collect();
        String::from_utf16_lossy(&rest).trim_start_matches('/').to_owned()
    };
    [&folders.movies, &folders.tvshows]
        .iter()
        .map(|path| format!("{root}/{}", sub(path)))
        .collect()
}

/// Le code d'installation glissé dans le lien des journaux (`/setup#code=…`).
pub fn code_from_hash(hash: &str) -> Option<String> {
    let body = hash.strip_prefix('#').map(|rest| (rest, true)).unwrap_or((hash, false));
    // Le motif : `^#code=` ou `&code=`, puis 12 à 20 de `[0-9A-Za-z-]`, puis `&` ou la fin.
    let mut starts: Vec<usize> = Vec::new();
    if body.1 && body.0.starts_with("code=") {
        starts.push(0);
    }
    starts.extend(body.0.match_indices("&code=").map(|(at, _)| at + 1));
    starts.into_iter().find_map(|at| {
        let value = &body.0[at + "code=".len()..];
        let end = value.find('&').unwrap_or(value.len());
        let code = &value[..end];
        let valid = (12..=20).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        valid.then(|| code.to_uppercase())
    })
}

/// Les cinq grandes étapes de l'en-tête.
pub const WIZARD_PHASES: [&str; 5] = ["start", "jellyfin", "content", "install", "finish"];

pub fn phase_of(step: SetupStep) -> &'static str {
    match step {
        SetupStep::Welcome | SetupStep::Code => "start",
        SetupStep::Jellyfin | SetupStep::Account | SetupStep::SignIn => "jellyfin",
        SetupStep::Libraries | SetupStep::Recommended | SetupStep::Tmdb => "content",
        SetupStep::Recap | SetupStep::Apply => "install",
        SetupStep::Remote | SetupStep::Done => "finish",
    }
}

/// Une grande étape vue depuis l'écran `step` : `done`, `current`, `upcoming`.
pub fn phase_state(phase: &str, step: SetupStep) -> &'static str {
    let here = WIZARD_PHASES.iter().position(|p| *p == phase_of(step));
    let index = WIZARD_PHASES.iter().position(|p| *p == phase);
    match (index, here) {
        (Some(index), Some(here)) if index < here => "done",
        (Some(index), Some(here)) if index == here => "current",
        _ => "upcoming",
    }
}
