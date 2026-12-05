//! Le PiP ANCRÉ de Linux, côté lecteur (04/12/2026 — le défaut d'une réduction). L'image réduite
//! reste DANS la fenêtre de l'application : la vidéo ne change pas de fenêtre (sa sous-surface,
//! rangée au-dessus de la page, à la place de la carte), et un POPUP de GPUI (`xdg_popup`, sans
//! saisie exclusive ni clavier) couvre la fenêtre pour y dessiner le cadre et les boutons — hors
//! de la carte il est transparent et laisse passer la souris. Les deux sont des surfaces FILLES
//! de la fenêtre : déplacée, agrandie, mise en plein écran, elle les emporte ; redimensionnée, la
//! carte est reposée à sa place retenue (`pip_home_changed`). La main la porte librement dans la
//! zone de la page (`pip_carried`) ; sa place est retenue sur l'appareil (`pip/docked.rs`).
//!
//! La place de la vidéo s'applique avec le dépôt de la fenêtre de l'APPLICATION : c'est elle
//! l'« hôte » dont les images mènent l'envol, l'échange de tampon et le glissement de taille
//! (`host_frame`) — en mode flottant, c'est la fenêtre PiP.

use gpui::{AnyWindowHandle, AppContext as _, Bounds, Context, Pixels, SharedString, Window, point, px, size};

use crate::pip::rules::Box2;
use crate::pip::{AfterFlight, PipSnapshot, PipView, PipWindow, docked};

use super::super::pip_link::close_window;
use super::super::player::Player;
use super::{last_corner, screen};

/// Le popup lui-même : ses options, sa taille tenue à celle de la fenêtre, sa perte.
#[path = "pip_popup.rs"]
mod popup;

/// M-7 (vague 4M) : la géométrie du PiP ancré au journal (`RUST_LOG=info`), à chaque ouverture et à
/// chaque changement de la fenêtre — de quoi lire, sur le poste Linux, ce que le lecteur croit de la
/// fenêtre (taille, état, échelle) et où il pose la carte. Une ligne par évènement, jamais par image.
pub(super) fn trace_home(why: &str, home: &crate::pip::flight::Home, card: &Box2) {
    let b = |b: &Box2| format!("{:.0},{:.0} {:.0}×{:.0}", b.x, b.y, b.width, b.height);
    log::info!(
        "PiP ancré, {why} : fenêtre {:.0}×{:.0} ({:?}, échelle {}), zone {}, carte {}",
        home.size.0,
        home.size.1,
        home.state,
        home.scale,
        b(&home.slot),
        b(card)
    );
}

fn bounds(b: &Box2) -> Bounds<Pixels> {
    Bounds::new(
        point(px(b.x as f32), px(b.y as f32)),
        size(px(b.width as f32), px(b.height as f32)),
    )
}

impl super::super::inner::Inner {
    /// La vidéo va revenir au lecteur : sa place dans la fenêtre est celle du lecteur de
    /// MAINTENANT — la fenêtre a pu changer de taille pendant le PiP, et la vidéo reparaissait un
    /// instant à son ancien cadre (mesuré : 3 à 4 ms, déformée de 14 %). La page du lecteur
    /// redira sa place exacte à sa première image (`slot.detach`).
    pub(in crate::video) fn aim_slot(&mut self) {
        let slot = screen::home().slot;
        if slot.width < 1.0 || slot.height < 1.0 {
            return;
        }
        if let Some(surface) = self.surface.as_deref_mut() {
            surface.place(super::flight::rect(&slot));
            self.slot.detach();
        }
    }
}

impl Player {
    /// Ouvre le PiP ANCRÉ : la carte d'une vidéo `video` dans la fenêtre de l'application, à sa
    /// place retenue. `false` : impossible ici (fenêtre inconnue, popup refusé) — rien n'a changé.
    pub(super) fn open_pip_docked(
        &mut self,
        video: (f64, f64),
        title: SharedString,
        poster: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some((parent, anchor)), home) = (screen::parent(), screen::home()) else {
            return false;
        };
        if home.slot.width < 1.0 || home.slot.height < 1.0 || self.inner.surface.is_none() {
            return false;
        }
        let spot = docked::remembered(cx);
        let pip = PipWindow::adopt_docked(&anchor, home.slot, video, self.inner.picture_aspect(), home.scale, spot);
        trace_home("ouverture", &home, &pip.card());
        let (card, grips) = (bounds(&pip.card()), pip.corner().grips());
        let options = popup::options(parent, home.size);
        let snapshot = PipSnapshot::of(self.state());
        let signals = self.pip_tx.clone();
        // Réduire : l'image vole du lecteur à sa carte (un changement de mode : sur place).
        let fly = self.inner.pip.is_none() && Self::flies(cx);
        let opened = cx.open_window(options, move |window, cx| {
            window.set_input_region(Some(&[card]));
            cx.new(|cx| {
                let mut view = PipView::new(snapshot, signals, title, true, cx);
                view.poster = poster;
                view.grips = grips;
                view.flying = fly;
                view.card.bounds = Some(card);
                view.watch_size(window, cx);
                view
            })
        });
        let Ok(handle) = opened else { return false };
        if !(fly && self.inner.plan_arrival(&pip, &home)) {
            let Some(px) = self.inner.surface.as_deref_mut().and_then(|s| s.lend(pip.host())) else {
                close_window(handle, cx);
                return false;
            };
            self.inner.set_output_size(px);
        }
        let flying = pip.flight.borrow().is_some();
        popup::asked(home.size);
        self.watch_popup(handle, cx);
        self.inner.pip = Some(pip);
        self.inner.update(|s| s.pip_active = true);
        if let Some(old) = self.pip_window.replace(handle) {
            close_window(old, cx);
        }
        if flying {
            self.fly_in(cx);
        } else {
            let _ = handle.update(cx, |view, _, _| view.flying = false);
            self.refresh_pip_host(cx);
            self.settle_pip_soon(None, cx);
        }
        true
    }

    /// La fenêtre dont les dépôts portent la place de la vidéo prêtée : celle de l'application
    /// (ancrée), la fenêtre PiP (flottante).
    fn pip_host_window(&self) -> Option<AnyWindowHandle> {
        match self.inner.pip.as_ref()?.is_docked() {
            true => screen::parent().map(|(window, _)| window),
            false => self.pip_window.map(Into::into),
        }
    }

    /// `step` sera appelé à la prochaine image de la fenêtre hôte, qui en dessinera une. Armé au
    /// tour suivant : cette fenêtre peut être celle qui nous appelle (la scène réduit depuis la
    /// fenêtre de l'application, alors en cours de mise à jour).
    pub(super) fn host_frame(&mut self, cx: &mut Context<Self>, step: fn(&mut Self, &mut Window, &mut Context<Self>)) {
        let (Some(host), me) = (self.pip_host_window(), cx.weak_entity()) else {
            return;
        };
        cx.defer(move |cx| {
            let _ = host.update(cx, |_, window, _| {
                window.on_next_frame(move |window, cx| {
                    let _ = me.update(cx, |player, cx| step(player, window, cx));
                });
                window.refresh();
            });
        });
    }

    /// La fenêtre hôte dépose une image : ce qui attend sur la vidéo prêtée s'applique avec elle.
    pub(in crate::video) fn refresh_pip_host(&self, cx: &mut Context<Self>) {
        let Some(host) = self.pip_host_window() else { return };
        cx.defer(move |cx| {
            let _ = host.update(cx, |_, window, _| window.refresh());
        });
    }

    /// La vue du PiP, depuis une image de la fenêtre hôte (qui est, flottante, sa propre fenêtre).
    pub(super) fn with_pip_view(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut PipView, &mut Context<PipView>),
    ) {
        match (window.root::<PipView>(), self.pip_window) {
            (Some(Some(view)), _) => view.update(cx, f),
            (_, Some(handle)) => {
                let _ = handle.update(cx, |view, _, cx| f(view, cx));
            }
            _ => {}
        }
    }

    /// Ancrée : la vue reçoit la place de sa carte et les bords qui se tirent.
    fn show_card(&mut self, cx: &mut Context<Self>) {
        let (Some(pip), Some(handle)) = (self.inner.pip.as_ref(), self.pip_window) else {
            return;
        };
        let (card, grips) = (bounds(&pip.card()), pip.corner().grips());
        let _ = handle.update(cx, |view, _, cx| {
            view.grips = grips;
            view.set_card(card, cx);
            cx.notify();
        });
    }

    /// Ancrée : la carte est montrée en `to`, tout de suite — la vidéo (avec le dépôt suivant de
    /// la fenêtre de l'application) et sa carte (le popup), dans le même tour.
    pub(super) fn place_card(&mut self, to: Box2, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        let before = pip.card();
        pip.settle_card(&to);
        let px = self.inner.surface.as_deref_mut().and_then(|s| s.fit_lent());
        self.show_card(cx);
        self.refresh_pip_host(cx);
        // Une autre taille : mpv la rendra une fois la main posée. Un déplacement : rien à poser.
        if (before.width, before.height) != (to.width, to.height) {
            self.settle_pip_soon(px, cx);
        }
    }

    /// La main porte la carte : son coin haut-gauche demandé, gardé dans la zone de la page.
    pub(crate) fn pip_carried(&mut self, x: f64, y: f64, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref().filter(|pip| pip.is_docked()) else {
            return;
        };
        if pip.flight.borrow().is_some() || pip.swap.get().is_some() {
            return; // l'image vole : rien à porter
        }
        pip.glide.take();
        let to = pip.carried((x, y));
        self.place_card(to, cx);
    }

    /// Un geste est fini (carte lâchée, bord lâché) : sa place est retenue sur l'appareil.
    pub(crate) fn pip_dropped(&mut self, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref().filter(|pip| pip.is_docked()) else {
            return;
        };
        docked::remember(pip.spot_at(&pip.card()), cx);
        self.show_card(cx);
    }

    /// La scène dit que la fenêtre de l'application a changé (taille, agrandie, plein écran,
    /// échelle) : le popup reprend sa taille, la carte sa place retenue dans la nouvelle zone —
    /// en plein vol, c'est l'arrivée de l'image qui change de place.
    pub fn pip_home_changed(&mut self, cx: &mut Context<Self>) {
        let (home, aspect) = (screen::home(), self.inner.picture_aspect());
        let Some(pip) = self.inner.pip.as_ref().filter(|pip| pip.is_docked()) else {
            return;
        };
        if home.slot.width < 1.0 || home.slot.height < 1.0 {
            return;
        }
        let before = pip.card();
        let card = pip.refit(home.slot, home.scale);
        trace_home("fenêtre changée", &home, &card);
        let mut busy = pip.swap.get().is_some();
        if let Some(flight) = pip.flight.borrow_mut().as_mut() {
            flight.aim(match flight.after {
                AfterFlight::Land => pip.picture().0,
                AfterFlight::Restore => pip.far_end(&home, aspect),
            });
            busy = true;
        }
        self.resize_popup(home.size, cx);
        if busy || card == before {
            return self.show_card(cx);
        }
        let px = self.inner.surface.as_deref_mut().and_then(|s| s.fit_lent());
        self.show_card(cx);
        self.settle_pip_soon(px, cx);
    }

    /// Le bouton d'ancrage : épingler dans la fenêtre de l'application, ou détacher (la
    /// superposition dans un coin de l'écran, au-dessus des autres fenêtres). Sur place.
    pub(crate) fn switch_pip_mode(&mut self, docked: bool, cx: &mut Context<Self>) {
        let Some(pip) = self.inner.pip.as_ref() else { return };
        if pip.is_docked() == docked || pip.flight.borrow().is_some() || pip.swap.get().is_some() {
            return;
        }
        let video = pip.video_size();
        let labels = self.pip_window.and_then(|handle| {
            let view = handle.read(cx).ok()?;
            Some((view.title.clone(), view.poster.clone()))
        });
        let (title, poster) = labels.unwrap_or_default();
        self.pip_motion = None;
        match docked {
            true => self.open_pip_docked(video, title, poster, cx),
            false => self.open_pip_linux(last_corner(), video, title, poster, cx),
        };
    }
}
