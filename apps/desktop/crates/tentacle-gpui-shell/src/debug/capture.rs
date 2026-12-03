//! La CAPTURE de l'interface en PNG, depuis le menu de débogage — par le moyen que CE système a
//! (`UiCapture`, la règle du kit) :
//!
//! - macOS, binaire construit avec `bench` (`run.sh --debug`) : le rendu relu du GPU, sans écran
//!   (`Window::render_to_image`). La vidéo, une couche SOUS la fenêtre, n'y entre pas.
//! - Linux, bureau KDE : `spectacle`, la fenêtre telle que le compositeur la compose — la vidéo y
//!   entre. GPUI n'a pas de relecture du GPU sous Linux ni sous Windows (0.3.11) : sans outil du
//!   bureau, l'action n'existe pas.
//!
//! Le fichier va dans le dossier temporaire du système ; son chemin est dit au pied du menu et
//! copié dans le presse-papiers.
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{App, ClipboardItem, Window};
use tentacle_gpui_kit::debug::UiCapture;

/// L'outil de capture du bureau KDE.
const SPECTACLE: &str = "spectacle";

/// Un exécutable de ce nom est-il dans le `PATH` ? PUR pour ce qui décide (`dirs`).
fn in_path(name: &str, dirs: impl Iterator<Item = PathBuf>) -> bool {
    dirs.into_iter().any(|dir| dir.join(name).is_file())
}

/// Le moyen de capture de ce binaire, sur ce système — lu UNE fois, à l'installation du menu.
pub fn method() -> UiCapture {
    if cfg!(all(target_os = "macos", feature = "bench")) {
        return UiCapture::Offscreen;
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    if cfg!(target_os = "linux") && in_path(SPECTACLE, std::env::split_paths(&path)) {
        return UiCapture::Compositor;
    }
    UiCapture::None
}

/// Ce que la capture contient, en quelques mots (la ligne du diagnostic, la valeur de l'action).
pub fn describe(method: UiCapture) -> &'static str {
    match method {
        UiCapture::None => "aucun moyen ici",
        UiCapture::Offscreen => "hors écran, sans la vidéo",
        UiCapture::Compositor => "spectacle, vidéo comprise",
    }
}

fn target_file() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    std::env::temp_dir()
        .join("tentacle-debug")
        .join(format!("capture-{stamp}.png"))
}

#[cfg(feature = "bench")]
fn offscreen(window: &Window, path: &Path) -> Result<(), String> {
    let image = window.render_to_image().map_err(|error| error.to_string())?;
    image.save(path).map_err(|error| error.to_string())
}

#[cfg(not(feature = "bench"))]
fn offscreen(_: &Window, _: &Path) -> Result<(), String> {
    Err("ce binaire n'a pas la fonction bench".to_owned())
}

/// Capture ; rend la phrase du pied. Par le bureau, le résultat arrive après coup (`say_later`).
pub fn run(window: &mut Window, cx: &mut App) -> String {
    let path = target_file();
    if let Some(dir) = path.parent()
        && std::fs::create_dir_all(dir).is_err()
    {
        return format!("capture impossible : {} ne s'écrit pas", dir.display());
    }
    match tentacle_gpui_kit::debug::platform_traits(cx).ui_capture {
        UiCapture::None => "aucun moyen de capture sur ce système".to_owned(),
        UiCapture::Offscreen => match offscreen(window, &path) {
            Ok(()) => {
                cx.write_to_clipboard(ClipboardItem::new_string(path.display().to_string()));
                format!(
                    "capture écrite : {} (chemin copié) — sans la vidéo, une couche sous la fenêtre",
                    path.display()
                )
            }
            Err(error) => format!("capture en échec : {error}"),
        },
        UiCapture::Compositor => {
            // `spectacle -a` prend la fenêtre ACTIVE du bureau : jamais celle d'une autre app.
            if !window.is_window_active() {
                return "capture refusée : la fenêtre de l'app n'est pas au premier plan".to_owned();
            }
            cx.write_to_clipboard(ClipboardItem::new_string(path.display().to_string()));
            let shot = path.clone();
            let done = cx.background_executor().spawn(async move {
                std::process::Command::new(SPECTACLE)
                    .args(["--background", "--nonotify", "--activewindow", "--output"])
                    .arg(&shot)
                    .status()
                    .is_ok_and(|status| status.success())
                    && shot.is_file()
            });
            let said = path.clone();
            cx.spawn(async move |cx| {
                let text = if done.await {
                    format!(
                        "capture écrite : {} — la fenêtre composée, vidéo comprise",
                        said.display()
                    )
                } else {
                    "capture en échec : spectacle n'a rien écrit".to_owned()
                };
                cx.update(|cx| super::say_later(text, cx));
            })
            .detach();
            format!("capture en cours → {} (chemin copié)", path.display())
        }
    }
}

/// Le moyen, en un mot (la valeur de la ligne de l'action).
pub fn short(method: UiCapture) -> &'static str {
    match method {
        UiCapture::None => "aucun",
        UiCapture::Offscreen => "hors écran",
        UiCapture::Compositor => "spectacle",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_is_found_only_as_a_file_of_the_path() {
        let dir = std::env::temp_dir().join(format!("tentacle-capture-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dossier d'essai");
        std::fs::write(dir.join("outil"), b"").expect("fichier d'essai");
        assert!(in_path("outil", [dir.clone()].into_iter()));
        assert!(!in_path("absent", [dir.clone()].into_iter()));
        assert!(!in_path("outil", std::iter::empty()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn each_method_says_whether_the_video_is_in_the_capture() {
        assert!(describe(UiCapture::Offscreen).contains("sans la vidéo"));
        assert!(describe(UiCapture::Compositor).contains("vidéo comprise"));
        assert!(describe(UiCapture::None).contains("aucun"));
    }
}
