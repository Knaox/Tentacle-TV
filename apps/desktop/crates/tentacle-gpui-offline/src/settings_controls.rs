//! Les CONTRÔLES des trois réglages des Téléchargements (`SettingsDownloads.tsx`, REC-13 de `comptes`)
//! que la page des réglages (`comptes`) pose dans ses lignes : l'emplacement (le dossier en service,
//! « Changer d'emplacement… » hors macOS), l'espace (occupé, libre), l'arrière-plan (interrupteur).
//! Une entité gardée pour l'app ; elle vit hors de la page des réglages : chaque changement
//! redessine les fenêtres.
//!
//! ⚠️ Sur macOS, pas de choix du dossier, comme CEF : l'app y est en bac à sable (Mac App Store),
//! l'emplacement est AFFICHÉ, en lecture seule, avec sa note (`locationFixedBySystem`).
use std::path::PathBuf;

use gpui::{AnyElement, App, AppContext, Context, Entity, Global, PathPromptOptions, div, prelude::*, px, relative};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Switch, toast};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{engine, i18n};

use crate::settings::{self, RootRefusal};

pub struct DownloadsControls {
    root: Option<PathBuf>,
    busy: bool,
    used: Option<i64>,
    free: Option<i64>,
}

struct Controls(Entity<DownloadsControls>);

impl Global for Controls {}

/// L'entité des contrôles, créée à la première demande ; l'espace se relit à chaque création de ligne.
pub fn controls(cx: &mut App) -> Entity<DownloadsControls> {
    if let Some(known) = cx.try_global::<Controls>() {
        return known.0.clone();
    }
    let entity = cx.new(|cx| {
        let mut controls = DownloadsControls {
            root: settings::current_root(),
            busy: false,
            used: None,
            free: None,
        };
        controls.refresh_space(cx);
        controls
    });
    cx.set_global(Controls(entity.clone()));
    entity
}

/// Le choix du dossier est-il offert ? Jamais sur macOS (bac à sable), comme CEF.
const fn can_pick_folder() -> bool {
    !cfg!(target_os = "macos")
}

/// Une phrase (14, tertiaire), comme celles des lignes de réglages.
fn said(text: String) -> gpui::Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

/// La part du disque que prennent les titres gardés, de ce qu'ils pourraient prendre ; un rien se voit
/// quand même. `None` : on ne sait pas, ou rien n'est gardé. PUR.
fn used_share(used: Option<i64>, free: Option<i64>) -> Option<f32> {
    let (used, free) = (used?.max(0) as f64, free?.max(0) as f64);
    (used > 0.0).then(|| ((used / (used + free)) as f32).max(0.01))
}

impl DownloadsControls {
    pub fn refresh_space(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            let (used, free) = settings::space(client).await;
            let _ = this.update(cx, |this, cx| {
                (this.used, this.free) = (used, free);
                cx.notify();
                cx.refresh_windows();
            });
        })
        .detach();
    }

    fn change_location(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        cx.refresh_windows();
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let chosen = picked
                .await
                .ok()
                .and_then(Result::ok)
                .flatten()
                .and_then(|paths| paths.into_iter().next());
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if let Some(path) = chosen {
                    let said = match settings::set_root(path, cx) {
                        Ok(path) => {
                            this.root = Some(path);
                            this.refresh_space(cx);
                            i18n::tr("downloads:locationChanged")
                        }
                        Err(RootRefusal::NotEmpty) => i18n::tr("downloads:locationLocked"),
                        Err(RootRefusal::NotWritable(Some(reason))) => {
                            i18n::tr_with("downloads:locationNotWritableWhy", &[("reason", reason)])
                        }
                        Err(RootRefusal::NotWritable(None)) => i18n::tr("downloads:locationNotWritable"),
                    };
                    toast::show(cx, said);
                }
                cx.notify();
                cx.refresh_windows();
            });
        })
        .detach();
    }

    /// `downloadsLocation` : le chemin (police à chasse fixe, sur un voile), puis sa note.
    pub fn location(&self) -> AnyElement {
        let p = theme::palette();
        let path = self
            .root
            .as_ref()
            .map_or_else(|| "…".to_owned(), |root| root.to_string_lossy().into_owned());
        let note = if can_pick_folder() {
            "downloads:locationHint"
        } else {
            "downloads:locationFixedBySystem"
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .px(px(16.0))
                    .py(px(12.0))
                    .rounded(px(14.0))
                    .bg(p.fill_subtle)
                    .font_family(theme::FONT_MONO)
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .text_color(p.text_secondary)
                    .child(path),
            )
            .child(said(i18n::tr(note)))
            .into_any_element()
    }

    /// `downloadsLocation.trailing` : « Changer d'emplacement… », hors macOS seulement.
    pub fn change_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        can_pick_folder().then(|| {
            Button::new("settings.downloads.change", i18n::tr("downloads:changeLocation"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, _, cx| this.change_location(cx)))
                .into_any_element()
        })
    }

    /// `downloadsSpace` : la part que prennent les titres gardés, face à ce qui reste sur le disque.
    pub fn space(&self) -> AnyElement {
        let p = theme::palette();
        let comma = i18n::current_lang().code() == "fr";
        let words =
            |key: &str, value: Option<i64>| said(i18n::tr_with(key, &[("size", crate::format::bytes(value, comma))]));
        let share = used_share(self.used, self.free);
        div()
            .child(
                div()
                    .h(px(26.0))
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(p.fill_medium)
                    .children(share.map(|share| div().h_full().w(relative(share)).rounded(px(8.0)).bg(p.accent))),
            )
            .child(
                div()
                    .mt(px(10.0))
                    .flex()
                    .justify_between()
                    .gap(px(12.0))
                    .child(words("mueSettings:downloads.used", self.used))
                    .child(words("mueSettings:downloads.free", self.free)),
            )
            .into_any_element()
    }

    /// `downloadsBackground` : finir les transferts fenêtre fermée (la préférence de l'appareil).
    pub fn background(cx: &App) -> AnyElement {
        Switch::new("settings.downloads.background", settings::background(cx))
            .on_change(|on, window, cx| {
                settings::set_background(on, cx);
                window.refresh();
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::used_share;

    #[test]
    fn the_bar_says_nothing_it_does_not_know() {
        assert_eq!(used_share(Some(25), Some(75)), Some(0.25));
        assert_eq!(used_share(Some(1), Some(1_000_000)), Some(0.01));
        assert_eq!(used_share(Some(0), Some(75)), None);
        assert_eq!(used_share(None, Some(75)), None);
        assert_eq!(used_share(Some(25), None), None);
    }
}
