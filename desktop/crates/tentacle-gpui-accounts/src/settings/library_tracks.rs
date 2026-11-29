//! Langues et sous-titres › « Pistes par bibliothèque » (`SettingsLanguages.tsx`,
//! `LibraryPrefCard.tsx`) : une carte `--surface-2` par bibliothèque de vidéos — son nom, ce qui est
//! choisi (pastilles « Audio : … », « ST : … (mode) »), « Modifier » ; ouverte, trois champs (audio,
//! sous-titres, mode) puis « Réinitialiser » / « Enregistrer ». Réglage du COMPTE, gardé par le
//! serveur (`accounts/libraryPrefs`). La musique n'y est pas (elle vit dans Octave).
use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, LibraryAnswer, LibraryEntry, LibraryIntent, LibraryPreference,
    LibraryPrefsAnswer, LibraryPrefsIntent, RemoteDataAnswer, RemoteDataIntent,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{i18n, t, theme};

use super::select::{SelectProps, select};

const CODES: [&str; 38] = [
    "fre", "fre-vff", "fre-vfq", "eng", "jpn", "ger", "spa", "ita", "por", "rus", "kor", "chi", "ara", "pol", "dut",
    "cze", "hin", "tha", "swe", "nor", "fin", "tur", "hun", "rum", "gre", "dan", "heb", "vie", "ind", "may", "ukr",
    "bul", "hrv", "srp", "cat", "tam", "tel", "per",
];
const KEYS: [&str; 38] = [
    "Fr", "FrVff", "FrVfq", "En", "Ja", "De", "Es", "It", "Pt", "Ru", "Ko", "Zh", "Ar", "Pl", "Nl", "Cs", "Hi", "Th",
    "Sv", "No", "Fi", "Tr", "Hu", "Ro", "El", "Da", "He", "Vi", "Id", "Ms", "Uk", "Bg", "Hr", "Sr", "Ca", "Ta", "Te",
    "Fa",
];
const MODES: [(&str, &str); 4] = [
    ("none", "modeDisabled"),
    ("always", "modeAlwaysOn"),
    ("forced", "modeForcedOnly"),
    ("signs", "modeSignsSongs"),
];

fn language(code: &str) -> String {
    if code == "original" {
        return t!("preferences:langOriginal");
    }
    CODES.iter().position(|known| *known == code).map_or_else(
        || code.to_owned(),
        |index| i18n::tr(&format!("preferences:lang{}", KEYS[index])),
    )
}

#[derive(Clone, Default)]
struct Draft {
    library: String,
    audio: String,
    subtitle: String,
    mode: String,
    /// Le menu ouvert : `audio`, `subtitle`, `mode`.
    open: Option<&'static str>,
}

pub struct LibraryTracks {
    libraries: Resource<Vec<(String, String)>>,
    prefs: Resource<Vec<LibraryPreference>>,
    draft: Option<Draft>,
}

/// Les bibliothèques du compte, sans la musique (D-15) : aussi les cibles des règles « avant la fin ».
pub(super) async fn read_libraries(client: Client) -> Result<Vec<(String, String)>, Refused> {
    match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::Libraries {}))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Libraries(entries)) => Ok(entries
            .into_iter()
            // D-15 : rien de musical dans Tentacle (ni musique, ni playlists) ; le reste comme la référence.
            .filter(|entry: &LibraryEntry| {
                !matches!(entry.view.collection_type.as_deref(), Some("music" | "playlists"))
            })
            .map(|entry| (entry.view.id, entry.view.name))
            .collect()),
        _ => Err(Refused::internal()),
    }
}

async fn prefs(client: Client, intent: LibraryPrefsIntent) -> Result<Vec<LibraryPreference>, Refused> {
    match client.ask(AccountsIntent::LibraryPrefs(intent)).await? {
        AccountsAnswer::LibraryPrefs(LibraryPrefsAnswer::LibraryPrefs { preferences }) => Ok(preferences),
        _ => Err(Refused::internal()),
    }
}

impl LibraryTracks {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            libraries: Resource::load(cx, |view: &mut Self| &mut view.libraries, read_libraries),
            prefs: Resource::load(
                cx,
                |view: &mut Self| &mut view.prefs,
                |client| prefs(client, LibraryPrefsIntent::LibraryPrefs),
            ),
            draft: None,
        }
    }

    fn edit(&mut self, library: &str, cx: &mut Context<Self>) {
        if self.draft.as_ref().is_some_and(|draft| draft.library == library) {
            self.draft = None;
        } else {
            let pref = self
                .prefs
                .get()
                .and_then(|all| all.iter().find(|pref| pref.library_id == library));
            self.draft = Some(Draft {
                library: library.to_owned(),
                audio: pref.and_then(|pref| pref.audio_lang.clone()).unwrap_or_default(),
                subtitle: pref.and_then(|pref| pref.subtitle_lang.clone()).unwrap_or_default(),
                mode: pref.map_or_else(|| "none".to_owned(), |pref| pref.subtitle_mode.clone()),
                open: None,
            });
        }
        cx.notify();
    }

    fn send(&mut self, intent: LibraryPrefsIntent, cx: &mut Context<Self>) {
        self.draft = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let fresh = prefs(client, intent).await;
            let _ = view.update(cx, |view, cx| {
                if let Ok(fresh) = fresh {
                    view.prefs.set(fresh);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn field(&self, draft: &Draft, which: &'static str, cx: &mut Context<Self>) -> gpui::Div {
        let none = if which == "audio" {
            t!("preferences:default")
        } else {
            t!("preferences:none")
        };
        let (value, options): (String, Vec<(String, String)>) = match which {
            "mode" => (
                draft.mode.clone(),
                MODES
                    .iter()
                    .map(|(id, key)| ((*id).to_owned(), i18n::tr(&format!("preferences:{key}"))))
                    .collect(),
            ),
            _ => {
                let mut options = vec![(String::new(), none)];
                if which == "audio" {
                    options.push(("original".to_owned(), t!("preferences:langOriginal")));
                }
                options.extend(CODES.iter().map(|code| ((*code).to_owned(), language(code))));
                (
                    if which == "audio" {
                        draft.audio.clone()
                    } else {
                        draft.subtitle.clone()
                    },
                    options,
                )
            }
        };
        let label = match which {
            "audio" => t!("preferences:audio"),
            "subtitle" => t!("preferences:subtitles"),
            _ => t!("preferences:subtitleMode"),
        };
        let field = select(
            SelectProps {
                id: SharedString::from(format!("tracks-{which}-{}", draft.library)),
                width: px(200.0),
                open: draft.open == Some(which),
                options,
                value,
            },
            Box::new(cx.listener(move |view, _, _, cx| {
                if let Some(draft) = view.draft.as_mut() {
                    draft.open = if draft.open == Some(which) { None } else { Some(which) };
                }
                cx.notify();
            })),
            |picked| {
                Box::new(cx.listener(move |view, _, _, cx| {
                    if let Some(draft) = view.draft.as_mut() {
                        match which {
                            "audio" => draft.audio = picked.clone(),
                            "subtitle" => draft.subtitle = picked.clone(),
                            _ => draft.mode = picked.clone(),
                        }
                        draft.open = None;
                    }
                    cx.notify();
                }))
            },
            cx.listener(|view, _, _, cx| {
                if let Some(draft) = view.draft.as_mut() {
                    draft.open = None;
                }
                cx.notify();
            }),
        );
        div()
            .child(
                div()
                    .mb(px(6.0))
                    .text_size(px(12.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(theme::palette().text_tertiary)
                    .child(label),
            )
            .child(field)
    }
}

impl Render for LibraryTracks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let libraries = self.libraries.get().cloned().unwrap_or_default();
        let mut list = div().flex().flex_col().gap(px(8.0));
        for (id, name) in libraries {
            list = list.child(super::library_card::card(self, &id, &name, cx));
        }
        list
    }
}

impl LibraryTracks {
    pub(super) fn pref_of(&self, library: &str) -> Option<LibraryPreference> {
        self.prefs
            .get()?
            .iter()
            .find(|pref| pref.library_id == library)
            .cloned()
    }

    pub(super) fn draft_for(&self, library: &str) -> Option<Draft2> {
        self.draft
            .as_ref()
            .filter(|draft| draft.library == library)
            .map(|draft| Draft2(draft.clone()))
    }

    pub(super) fn fields(&self, draft: &Draft2, cx: &mut Context<Self>) -> [gpui::Div; 3] {
        [
            self.field(&draft.0, "audio", cx),
            self.field(&draft.0, "subtitle", cx),
            self.field(&draft.0, "mode", cx),
        ]
    }

    pub(super) fn toggle(&mut self, library: &str, cx: &mut Context<Self>) {
        self.edit(library, cx);
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.draft.clone() else { return };
        let some = |value: String| (!value.is_empty()).then_some(value);
        self.send(
            LibraryPrefsIntent::LibraryPrefSet {
                library_id: draft.library,
                audio_lang: some(draft.audio),
                subtitle_lang: some(draft.subtitle),
                subtitle_mode: draft.mode,
            },
            cx,
        );
    }

    pub(super) fn reset(&mut self, library: String, cx: &mut Context<Self>) {
        self.send(LibraryPrefsIntent::LibraryPrefReset { library_id: library }, cx);
    }
}

/// Le brouillon d'une carte ouverte, vu de la carte.
pub struct Draft2(Draft);

pub fn language_name(code: &str) -> String {
    language(code)
}

pub fn mode_name(mode: &str) -> String {
    MODES
        .iter()
        .find(|(id, _)| *id == mode)
        .map(|(_, key)| i18n::tr(&format!("preferences:{key}")))
        .unwrap_or_default()
}

/// Les boutons d'une carte.
pub fn small(id: SharedString, label: String, variant: ButtonVariant) -> Button {
    Button::new(id, label).variant(variant).size(ButtonSize::Small)
}
