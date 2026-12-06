//! Langues et sous-titres › « Pistes par bibliothèque » (`SettingsLanguages.tsx`,
//! `LibraryPrefCard.tsx`) : une carte `--surface-2` par bibliothèque de vidéos — son nom, ce qui est
//! choisi (pastilles « Audio : … », « ST : … (mode) »), « Modifier » ; ouverte, trois champs (audio,
//! sous-titres, mode) puis « Réinitialiser » / « Enregistrer ». Réglage du COMPTE, gardé par le
//! serveur (`accounts/libraryPrefs`). La musique n'y est pas (elle vit dans Octave).
//!
//! Hors ligne (retours du 05/12) : le moteur sert sa copie (bibliothèques et préférences
//! photographiées), un geste s'y applique aussitôt et part au retour du réseau ; la page le dit
//! (`preferences:offlineSavedLocally`, comme la référence).
use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Window, div, px};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, LibraryPreference, LibraryPrefsAnswer, LibraryPrefsIntent,
};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{connectivity, i18n, t, theme};

use super::select::{SelectProps, select};
use super::track_names::{CODES, MODES, language};
pub use super::track_names::{language_name, mode_name, small};

#[derive(Clone, Default)]
struct Draft {
    library: String,
    audio: String,
    subtitle: String,
    mode: String,
    /// Le menu ouvert : `audio`, `subtitle`, `mode`.
    open: Option<&'static str>,
}

/// Ce que le moteur rend : les préférences en vigueur, les bibliothèques, et d'où elles viennent.
#[derive(Clone, Default)]
struct Shown {
    prefs: Vec<LibraryPreference>,
    libraries: Vec<(String, String)>,
    /// Servi de la copie de l'appareil (le serveur ne répond pas).
    offline: bool,
}

pub struct LibraryTracks {
    shown: Resource<Shown>,
    draft: Option<Draft>,
    /// Le réseau tombe ou revient : la page se relit (copie de l'appareil, ou serveur — la file part d'abord).
    _connectivity: Subscription,
}

async fn prefs(client: Client, intent: LibraryPrefsIntent) -> Result<Shown, Refused> {
    match client.ask(AccountsIntent::LibraryPrefs(intent)).await? {
        AccountsAnswer::LibraryPrefs(LibraryPrefsAnswer::LibraryPrefs {
            preferences,
            libraries,
            offline,
            ..
        }) => Ok(Shown {
            prefs: preferences,
            libraries: libraries
                .into_iter()
                .map(|library| (library.id, library.name))
                .collect(),
            offline,
        }),
        _ => Err(Refused::internal()),
    }
}

impl LibraryTracks {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let me = cx.weak_entity();
        let mut was_offline = connectivity::offline(cx);
        let watch = connectivity::on_change(cx, move |cx| {
            let offline = connectivity::offline(cx);
            if offline != was_offline {
                was_offline = offline;
                let _ = me.update(cx, |view, cx| {
                    view.shown.reload(
                        cx,
                        |view: &mut Self| &mut view.shown,
                        |client| prefs(client, LibraryPrefsIntent::LibraryPrefs),
                    );
                });
            }
        });
        Self {
            _connectivity: watch,
            shown: Resource::load(
                cx,
                |view: &mut Self| &mut view.shown,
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
                .shown
                .get()
                .and_then(|shown| shown.prefs.iter().find(|pref| pref.library_id == library));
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
                    view.shown.set(fresh);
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
        let shown = self.shown.get().cloned().unwrap_or_default();
        let p = theme::palette();
        let mut list = div().flex().flex_col().gap(px(8.0));
        if shown.offline {
            // La bande d'avertissement de la référence (`bg-status-warning-bg`, 13 / 500).
            list = list.child(
                div()
                    .mb(px(12.0))
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.status_warning_bg)
                    .text_color(p.status_warning_fg)
                    .text_size(px(13.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .child(t!("preferences:offlineSavedLocally")),
            );
        }
        for (id, name) in shown.libraries {
            list = list.child(super::library_card::card(self, &id, &name, cx));
        }
        list
    }
}

impl LibraryTracks {
    pub(super) fn pref_of(&self, library: &str) -> Option<LibraryPreference> {
        self.shown
            .get()?
            .prefs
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
