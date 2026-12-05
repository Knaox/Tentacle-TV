//! La PAGE D'ESSAI du lecteur (`/dev/lecture`, menu de débogage seulement) : un fichier du DISQUE
//! joué par le vrai lecteur (même cœur, mêmes options, même surface), sans serveur ni séance — pour
//! éprouver la chaîne vidéo d'un système (HDR, décodage, cadence) avec une mire connue, et lire le
//! verdict du menu de débogage dessus. Aucun habillage : l'image, une légende à l'encre, « Revenir ».
//!
//! Le fichier vient du sélecteur du système (action « Lire un fichier local »), ou d'un banc
//! (`TENTACLE_DEBUG_FILE`). Le son est COUPÉ : c'est une épreuve d'image.
use std::path::PathBuf;

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, FontWeight, Global, IntoElement, KeyDownEvent, ParentElement,
    Render, Styled, WeakEntity, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::theme::{self, hex};

use crate::chrome::tokens::{fg, fg_2, ink};
use crate::contract::LoadRequest;
use crate::video::{Player, video_slot};

pub(super) const PATH: &str = "/dev/lecture";

/// Le fichier choisi, en attente de la page.
struct Pending(Option<PathBuf>);

impl Global for Pending {}

/// Le lecteur de la page d'essai, tant qu'elle vit (le menu de débogage le lit comme celui de la scène).
struct Shown(WeakEntity<Player>);

impl Global for Shown {}

pub(super) fn install(cx: &mut App) {
    route::register_with(cx, PATH, Chrome::Stage, |_, _, window, cx| {
        cx.new(|cx| TestPage::new(window, cx)).into()
    });
}

/// Le fichier d'un banc (`TENTACLE_DEBUG_FILE`), s'il existe.
pub(super) fn bench_file() -> Option<PathBuf> {
    std::env::var_os("TENTACLE_DEBUG_FILE")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

/// Banc seulement (`TENTACLE_DEBUG_URL`, une adresse `http…`) : un flux du RÉSEAU joué par la page
/// d'essai, ouvert comme la séance l'ouvre (`open_options` : la réserve d'après
/// `TENTACLE_BENCH_BITRATE`, en bit/s) — la réserve sur disque ne se mesure pas sur un fichier.
fn bench_stream(player: &Entity<Player>, cx: &mut App) -> Option<String> {
    let url = crate::hooks::bench_var("TENTACLE_DEBUG_URL")?.into_string().ok()?;
    if !url.starts_with("http") {
        return None;
    }
    let bitrate = crate::hooks::bench_var("TENTACLE_BENCH_BITRATE")
        .and_then(|value| value.to_str().and_then(|text| text.parse().ok()));
    let request = LoadRequest {
        url,
        kind: crate::contract::StreamKind::Progressive,
        title: "Banc".into(),
        engine_options: crate::video::open_options(bitrate, false),
        ..LoadRequest::default()
    };
    player.update(cx, |player, cx| {
        player.load(request, cx);
        player.set_muted(true);
    });
    Some("flux de banc".to_owned())
}

/// Ouvre la page d'essai sur ce fichier.
pub(super) fn open(path: PathBuf, cx: &mut App) {
    cx.set_global(Pending(Some(path)));
    route::navigate(PATH, cx);
}

/// Le lecteur de la page d'essai, si elle est à l'écran.
pub(super) fn player(cx: &App) -> Option<Entity<Player>> {
    cx.try_global::<Shown>()?.0.upgrade()
}

struct TestPage {
    player: Entity<Player>,
    /// Le nom du fichier (la légende), ou ce qui a manqué.
    caption: String,
    focus: FocusHandle,
}

impl TestPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let player = cx.new(|cx| Player::new(window, cx));
        cx.observe(&player, |_, _, cx| cx.notify()).detach();
        let pending = cx.try_global::<Pending>().and_then(|pending| pending.0.clone());
        if let Some(caption) = pending.is_none().then(|| bench_stream(&player, cx)).flatten() {
            return Self::shown(player, caption, window, cx);
        }
        let caption = match pending.or_else(bench_file) {
            Some(path) => {
                let name = path
                    .file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
                let request = LoadRequest {
                    url: path.to_string_lossy().into_owned(),
                    title: name.clone(),
                    ..LoadRequest::default()
                };
                player.update(cx, |player, cx| {
                    player.load(request, cx);
                    player.set_muted(true);
                });
                name
            }
            None => "aucun fichier choisi".to_owned(),
        };
        Self::shown(player, caption, window, cx)
    }

    fn shown(player: Entity<Player>, caption: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.set_global(Shown(player.downgrade()));
        // La page s'en va (Échap, une autre adresse) : le cœur de mpv et la surface sont rendus.
        let leaving = player.clone();
        cx.on_release(move |_, cx| leaving.update(cx, |player, cx| player.stop(cx)))
            .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self { player, caption, focus }
    }

    /// Quitte la page : l'adresse d'avant (la lecture s'arrête avec la page).
    fn leave(cx: &mut Context<Self>) {
        cx.defer(|cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => Self::leave(cx),
            "space" => {
                let player = self.player.read(cx);
                if player.state().paused {
                    player.play();
                } else {
                    player.pause();
                }
            }
            _ => {}
        }
    }
}

impl Render for TestPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let started = self.player.read(cx).state().started;
        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|page, event: &KeyDownEvent, _, cx| page.on_key(event, cx)))
            // L'attente : opaque tant que la première image n'est pas là (jamais l'image d'avant).
            .when(!started, |page| page.bg(hex(0x0D0B13)))
            .child(div().absolute().inset_0().child(video_slot(self.player.clone())))
            .child(
                div()
                    .absolute()
                    .left(px(24.0))
                    .bottom(px(20.0))
                    .px(px(12.0))
                    .py(px(7.0))
                    .rounded(px(10.0))
                    .bg(ink())
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .font_family(theme::FONT_TEXT)
                    .text_size(px(12.0))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg())
                            .child(format!("Fichier d'essai · {}", self.caption)),
                    )
                    .child(div().text_color(fg_2()).child("son coupé · Espace : pause"))
                    // Le clavier peut être au panneau de débogage : « Revenir » se clique aussi.
                    .child(
                        div()
                            .id("dev-player-leave")
                            .relative()
                            .children(tentacle_gpui_kit::bench::probe("dev-player-leave"))
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(6.0))
                            .bg(gpui::rgba(0xffffff1f))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg())
                            .cursor_pointer()
                            .child("Revenir (Échap)")
                            .on_click(cx.listener(|_, _, _, cx| Self::leave(cx))),
                    ),
            )
    }
}
