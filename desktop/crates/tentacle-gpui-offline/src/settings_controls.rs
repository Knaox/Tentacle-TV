//! Les CONTRÔLES des trois réglages des Téléchargements (`SettingsDownloads.tsx`, REC-13 de `comptes`)
//! que la page des réglages (`comptes`) pose dans ses lignes : l'emplacement (le dossier en service,
//! « Changer d'emplacement… » hors macOS), l'espace (occupé, libre), l'arrière-plan (interrupteur).
//! Une entité gardée pour l'app ; elle vit hors de la page des réglages : chaque changement
//! redessine les fenêtres.
//!
//! ⚠️ Sur macOS, pas de choix du dossier, comme CEF : l'app y est en bac à sable (Mac App Store),
//! l'emplacement est AFFICHÉ, en lecture seule, avec sa note (`locationFixedBySystem`).
use std::path::PathBuf;

use gpui::{AnyElement, App, AppContext, Context, Entity, Global, PathPromptOptions, div, prelude::*, px};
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

    /// `downloadsLocation` : le chemin (police à chasse fixe, sur `--surface-2`), puis sa note.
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
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.surface_2)
                    .font_family(theme::FONT_MONO)
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_secondary)
                    .child(path),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr(note)),
            )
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

    /// `downloadsSpace` : occupé par les titres gardés, libre sur le disque des médias.
    pub fn space(&self) -> AnyElement {
        let p = theme::palette();
        let comma = i18n::current_lang().code() == "fr";
        let line = |key: &str, value: Option<i64>| {
            div().child(i18n::tr_with(key, &[("size", crate::format::bytes(value, comma))]))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .text_size(px(13.0))
            .line_height(px(18.0))
            .text_color(p.text_secondary)
            .child(line("downloads:spaceUsed", self.used))
            .child(line("downloads:freeSpace", self.free))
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
