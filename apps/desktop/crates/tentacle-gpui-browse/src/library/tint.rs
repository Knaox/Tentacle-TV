//! LA PAGE PREND LA COULEUR DE L'AFFICHE VISÉE (`data-hover` de la maquette) : un pointeur qui s'arrête sur
//! un titre habille la page de son film ; parti, elle revient à ce qu'elle portait. Un pointeur qui traverse
//! la grille ne change rien.
use std::time::Duration;

use gpui::{App, Context, Task};
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme::film;

/// Le pointeur s'est posé, il ne passe plus.
const SETTLED: Duration = Duration::from_millis(170);
/// D'une affiche à sa voisine, la page ne repasse pas par sa couleur à elle.
const LEFT: Duration = Duration::from_millis(320);

#[derive(Default)]
pub(crate) struct Tint {
    waiting: Option<Task<()>>,
    /// La page porte la couleur d'une affiche, ou va la prendre.
    worn: bool,
}

impl Tint {
    /// Une affiche est visée : la page ne dit pas sa propre image pendant ce temps.
    pub fn is_worn(&self) -> bool {
        self.worn
    }

    /// Le pointeur est sur cette image (`None` : il l'a quittée). `own` : l'image que la page porte d'elle-même.
    pub fn over<T: 'static>(&mut self, image: Option<String>, own: Option<String>, cx: &mut Context<T>) {
        if image.is_none() && !self.worn {
            // Rien n'avait changé : l'attente en route s'annule.
            self.waiting = None;
            return;
        }
        let wait = if image.is_some() { SETTLED } else { LEFT };
        self.worn = image.is_some();
        let here = route::current(cx).path;
        self.waiting = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(wait).await;
            cx.update(|cx| {
                // La page quittée entre-temps ne parle plus pour l'app.
                if route::current(cx).path == here {
                    wear(image.or(own), cx);
                }
            });
        }));
    }
}

fn wear(image: Option<String>, cx: &mut App) {
    match image {
        Some(image) => film::show(Some(&image), cx),
        None => film::clear(cx),
    }
}
