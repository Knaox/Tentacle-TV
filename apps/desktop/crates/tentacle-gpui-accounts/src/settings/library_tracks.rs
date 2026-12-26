//! Langues et sous-titres : un panneau par bibliothèque de vidéos — l'audio, les sous-titres, leur langue
//! —, chaque choix écrit aussitôt. Réglage du COMPTE, gardé par le serveur (`accounts/libraryPrefs`). La
//! musique n'y est pas (elle vit dans Octave).
//!
//! Hors ligne : le moteur sert sa copie (bibliothèques et préférences photographiées), un geste s'y
//! applique aussitôt et part au retour du réseau ; la page le dit (`preferences:offlineSavedLocally`).
use gpui::{AnyElement, Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, LibraryPreference, LibraryPrefsAnswer, LibraryPrefsIntent,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Select};
use tentacle_gpui_kit::engine::{self, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{connectivity, i18n, t, theme};

use super::group::{framed, panel_title, scope_badge};
use super::line::{line, line_hint, lines};
use super::segmented::{Segment, segmented};
use super::setting_parts::leak_group;
use super::track_names::{CODES, MODES, language};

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
    /// Le numéro du dernier choix : la réponse d'un choix plus ancien ne le défait pas.
    writes: u64,
    /// Le réseau tombe ou revient : la page se relit (copie de l'appareil, ou serveur — la file part d'abord).
    _connectivity: Subscription,
}

async fn prefs(client: Client, intent: LibraryPrefsIntent) -> Result<Shown, Refused> {
    match client.ask(AccountsIntent::LibraryPrefs(intent)).await? {
        AccountsAnswer::LibraryPrefs(
            LibraryPrefsAnswer::LibraryPrefs(view)
            | LibraryPrefsAnswer::LibraryPrefSet(view)
            | LibraryPrefsAnswer::LibraryPrefReset(view),
        ) => Ok(Shown {
            prefs: view.preferences,
            libraries: view
                .libraries
                .into_iter()
                .map(|library| (library.id, library.name))
                .collect(),
            offline: view.offline,
        }),
        _ => Err(Refused::internal()),
    }
}

/// Ce que l'utilisateur change dans une bibliothèque ; une langue vide : aucune préférence.
#[derive(Clone)]
enum Change {
    Audio(String),
    Subtitle(String),
    Mode(String),
}

/// La préférence une fois changée. PUR.
fn changed(mut pref: LibraryPreference, change: Change) -> LibraryPreference {
    let some = |value: String| (!value.is_empty()).then_some(value);
    match change {
        Change::Audio(code) => pref.audio_lang = some(code),
        Change::Subtitle(code) => pref.subtitle_lang = some(code),
        Change::Mode(mode) => pref.subtitle_mode = mode,
    }
    pref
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
            writes: 0,
            shown: Resource::remembered(
                cx,
                QueryKey::new("settings.libraryTracks", &()),
                |view: &mut Self| &mut view.shown,
                |client| prefs(client, LibraryPrefsIntent::LibraryPrefs),
            ),
        }
    }

    fn pref_of(&self, library: &str) -> Option<LibraryPreference> {
        let shown = self.shown.get()?;
        shown.prefs.iter().find(|pref| pref.library_id == library).cloned()
    }

    /// Le choix se voit tout de suite ; la réponse du moteur fait foi.
    fn choose(&mut self, library: &str, change: Change, cx: &mut Context<Self>) {
        let current = self.pref_of(library).unwrap_or_else(|| LibraryPreference {
            library_id: library.to_owned(),
            audio_lang: None,
            subtitle_lang: None,
            subtitle_mode: "none".to_owned(),
        });
        let next = changed(current, change);
        let intent = LibraryPrefsIntent::LibraryPrefSet {
            library_id: next.library_id.clone(),
            audio_lang: next.audio_lang.clone(),
            subtitle_lang: next.subtitle_lang.clone(),
            subtitle_mode: next.subtitle_mode.clone(),
        };
        self.show(library, Some(next));
        self.send(intent, cx);
    }

    fn reset(&mut self, library: &str, cx: &mut Context<Self>) {
        self.show(library, None);
        let library_id = library.to_owned();
        self.send(LibraryPrefsIntent::LibraryPrefReset { library_id }, cx);
    }

    fn show(&mut self, library: &str, pref: Option<LibraryPreference>) {
        if let Some(mut shown) = self.shown.get().cloned() {
            shown.prefs.retain(|known| known.library_id != library);
            shown.prefs.extend(pref);
            self.shown.set(shown);
        }
    }

    fn send(&mut self, intent: LibraryPrefsIntent, cx: &mut Context<Self>) {
        self.writes += 1;
        let ticket = self.writes;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let fresh = match prefs(client.clone(), intent).await {
                Ok(fresh) => Some(fresh),
                // Refusé : ce que le compte garde vraiment.
                Err(_) => prefs(client, LibraryPrefsIntent::LibraryPrefs).await.ok(),
            };
            let _ = view.update(cx, |view, cx| {
                if let Some(fresh) = fresh.filter(|_| view.writes == ticket) {
                    view.shown.set(fresh);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Un menu de langues ; la première ligne : aucune préférence.
    fn languages(
        &self,
        library: &str,
        which: &'static str,
        value: Option<&str>,
        none: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut select = Select::new(
            format!("tracks-{which}-{library}"),
            value.unwrap_or_default().to_owned(),
        )
        .pill()
        .option("", none);
        if which == "audio" {
            select = select.option("original", t!("preferences:langOriginal"));
        }
        for code in CODES {
            select = select.option(code, language(code));
        }
        let library = library.to_owned();
        select
            .on_select(cx.listener(move |view, code: &str, _, cx| {
                let change = if which == "audio" {
                    Change::Audio(code.to_owned())
                } else {
                    Change::Subtitle(code.to_owned())
                };
                view.choose(&library, change, cx);
            }))
            .into_any_element()
    }

    fn library(&self, id: &str, name: &str, cx: &mut Context<Self>) -> gpui::Div {
        let pref = self.pref_of(id);
        let mode = pref
            .as_ref()
            .map_or("none", |pref| pref.subtitle_mode.as_str())
            .to_owned();
        let audio = pref.as_ref().and_then(|pref| pref.audio_lang.as_deref());
        let subtitle = pref.as_ref().and_then(|pref| pref.subtitle_lang.as_deref());
        let modes = MODES
            .iter()
            .map(|(id, key)| Segment {
                id,
                label: i18n::tr(&format!("preferences:{key}")).into(),
            })
            .collect();
        let (view, library) = (cx.entity().downgrade(), id.to_owned());
        let mode_choice = segmented(leak_group(&format!("tracks-{id}")), &mode, modes, move |mode, _, cx| {
            view.update(cx, |view, cx| view.choose(&library, Change::Mode(mode.to_owned()), cx))
                .ok();
        });
        let mut rows = vec![
            line(
                t!("preferences:audio"),
                None,
                Some(self.languages(id, "audio", audio, t!("preferences:default"), cx)),
            )
            .into_any_element(),
            line(t!("preferences:subtitles"), None, Some(mode_choice.into_any_element())).into_any_element(),
        ];
        // Des sous-titres coupés n'ont pas de langue à choisir.
        if mode != "none" {
            let menu = self.languages(id, "subtitle", subtitle, t!("preferences:none"), cx);
            rows.push(line(t!("mueSettings:languages.subtitleLanguage"), None, Some(menu)).into_any_element());
        }
        let library = id.to_owned();
        let reset = pref.is_some().then(|| {
            Button::new(format!("tracks-reset-{id}"), t!("preferences:reset"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |view, _, _, cx| view.reset(&library, cx)))
        });
        framed(&format!("tracks.{id}"))
            .pb(px(10.0))
            .child(
                panel_title(name.to_owned(), None).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .children(reset)
                        .child(scope_badge("account")),
                ),
            )
            .child(lines(rows))
    }
}

impl Render for LibraryTracks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown.get().cloned() else {
            return div();
        };
        let p = theme::palette();
        let offline = shown.offline.then(|| {
            div()
                .mb(px(14.0))
                .px(px(22.0))
                .py(px(14.0))
                .rounded(px(18.0))
                .bg(p.status_warning_bg)
                .child(line_hint(t!("preferences:offlineSavedLocally")).text_color(p.status_warning_fg))
        });
        div().children(offline).children(
            shown
                .libraries
                .iter()
                .map(|(id, name)| self.library(id, name, cx))
                .collect::<Vec<_>>(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_touches_one_thing_and_an_empty_language_means_none() {
        let pref = LibraryPreference {
            library_id: "films".to_owned(),
            audio_lang: Some("fre".to_owned()),
            subtitle_lang: Some("eng".to_owned()),
            subtitle_mode: "always".to_owned(),
        };
        let next = changed(pref.clone(), Change::Audio(String::new()));
        assert_eq!((next.audio_lang, next.subtitle_lang.as_deref()), (None, Some("eng")));
        let next = changed(pref, Change::Mode("none".to_owned()));
        assert_eq!(
            (next.audio_lang.as_deref(), next.subtitle_mode.as_str()),
            (Some("fre"), "none")
        );
    }
}
