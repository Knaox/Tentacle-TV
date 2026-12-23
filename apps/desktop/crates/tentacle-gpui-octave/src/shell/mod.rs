//! Le cadre d'Octave — `shell/OctaveShell.tsx` (bureau) : le rail de navigation à gauche, la page
//! au centre avec le DOCK qui flotte au-dessus d'elle (la page défile dessous, un fondu vers
//! l'encre au bas), la file d'attente en îlot à droite. Le bandeau des feux de macOS garde sa place.
//!
//! Une page de route (`Chrome::Bare` : la barre de Tentacle n'y est pas). L'état qui doit survivre
//! d'une vue à l'autre (le lecteur, la file ouverte) vit dans le lecteur global ; les playlists du
//! rail sont gardées en cache du moteur.

mod ambient_tint;
pub mod appearance;
mod arrival;
pub mod crossfade_chip;
mod crossfade_dial;
mod device_link;
pub mod dock;
mod dock_fit;
mod first_visit;
pub mod format_badge;
pub mod mode_slot;
mod now_playing;
mod now_playing_sheet;
mod ocean;
mod offline_row;
mod profile;
mod queue_panel;
mod range;
pub use range::duration_label;
pub use sheet_layer::install as install_sheet_layer;
pub use showcase::install as install_showcase;
mod sheet_layer;
mod sheet_parts;
mod showcase;
mod sidebar;
mod transport;
mod wordmark;

use gpui::{
    AnyView, Context, Entity, IntoElement, Render, Subscription, Window, div, linear_color_stop, linear_gradient,
    prelude::*, px,
};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::route::Route;
use tentacle_gpui_kit::{page, session};

use crate::data::{art, models::Playlist, queries};
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;
use crate::views;

pub struct OctavePage {
    view: AnyView,
    dock: Entity<dock::Dock>,
    /// La feuille « En cours » : la coquille la possède, son calque de racine la montre (`sheet_layer`).
    _sheet: Entity<now_playing_sheet::NowPlayingSheet>,
    player: Entity<OctavePlayer>,
    playlists: Resource<Vec<Playlist>>,
    /// La page dépasse : CEF lui retire alors les 8 points de SA barre de défilement (l'accueil y fait 6
    /// colonnes de 170, une bibliothèque courte 7 de 160).
    scrollable: bool,
    /// La séance pour laquelle les adresses de pochettes et les playlists valent.
    session: Option<tentacle_client::SessionView>,
    /// La portée a changé (Octave passe hors ligne, ou en revient) : la page se refait au prochain rendu.
    rebuild: bool,
    _subscriptions: Vec<Subscription>,
}

impl OctavePage {
    pub fn new(route: &Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Octave dit lui-même quand il se montre (F-8) : avant de rien demander, pour compter SES demandes.
        let arrival = arrival::claim(cx);
        mode_slot::entered();
        appearance::enter(cx);
        // Le fond d'ambiance d'Octave (`OctaveAmbient`), peint par la coquille de l'app sous tout.
        ambient::set_backdrop(Backdrop::Ours, cx);
        // … puis teinté par la pochette en cours, dès le premier rendu (`ambient_tint`).
        ambient_tint::reset(cx);
        cx.on_release(|_, cx| ambient_tint::reset(cx)).detach();
        first_visit::arm(cx);
        // Une autre page : la liste qui tenait la sélection n'est plus là (`useListSelection`).
        crate::components::selection::clear(cx);
        let player = runtime::get(cx);
        let dock = cx.new(dock::Dock::new);
        let sheet = cx.new(now_playing_sheet::NowPlayingSheet::new);
        // La feuille vit dans un calque de racine, par-dessus la gouttière de l'app (`sheet_layer`).
        sheet_layer::host(&sheet, cx);
        let sheet_id = sheet.entity_id();
        cx.on_release(move |_, cx| sheet_layer::release(sheet_id, cx)).detach();
        let view = views::build(route, window, cx);
        let rail_playlists = Resource::cached(
            cx,
            queries::playlists_key(),
            queries::FRESH,
            |page| &mut page.playlists,
            queries::playlists,
        );
        arrival.follow(cx);
        let subscriptions = vec![
            cx.observe(&player, |_, _, cx| cx.notify()),
            art::observe(cx),
            crate::data::likes::observe(cx),
            crate::components::track_menu::observe(cx),
            crate::components::fade::observe(cx),
            // Les ordres gardés sans réseau partent au démarrage en ligne et à chaque retour du réseau.
            crate::data::order_outbox::observe(cx),
            // La musique gardée se relit aux nouvelles du moteur des transferts.
            tentacle_gpui_kit::engine::on_event(cx, |_, event, cx| {
                if let tentacle_client::Event::Offline(event) = event {
                    crate::data::offline::on_event(event, cx);
                }
            }),
            // Octave passe hors ligne (ou en revient) : la page et le rail relisent leur source (`modeScope`).
            crate::data::scope::observe(cx, |page, cx| {
                page.rebuild = true;
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
                cx.notify();
            }),
            // Une playlist créée, renommée, dupliquée, supprimée, remplie : le rail se relit.
            crate::data::playlist_add::observe(cx, |page, cx| {
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
            }),
            // Seulement quand la SÉANCE change (autre compte, autre serveur, reconnexion) : la séance du kit change
            // aussi pour sa photo, ses fonctions, la séance de profil — oublier alors toutes les adresses de
            // pochettes les faisait clignoter, plusieurs fois au lancement (D-48).
            session::observe_faces(cx, |page, cx| {
                let now = session::view(cx);
                if now == page.session {
                    // La photo du compte au pied du rail, la séance de profil : un nouveau rendu suffit.
                    cx.notify();
                    return;
                }
                page.session = now;
                art::forget(cx);
                crate::data::order_outbox::flush(cx);
                crate::data::offline::reload(cx);
                page.playlists = Resource::load(cx, |page| &mut page.playlists, queries::playlists);
            }),
        ];
        Self {
            view,
            dock,
            _sheet: sheet,
            player,
            playlists: rail_playlists,
            scrollable: false,
            session: session::view(cx),
            rebuild: false,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for OctavePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.rebuild) {
            // La vue de l'adresse courante, refaite pour la nouvelle portée (une page qu'elle ne sert plus
            // mène à l'accueil : `views::build`).
            let route = tentacle_gpui_kit::route::current(cx);
            self.view = views::build(&route, window, cx);
        }
        let ink = ambient::ink();
        let artwork = self
            .player
            .read(cx)
            .snapshot
            .current
            .as_ref()
            .and_then(|track| track.artwork_url.clone());
        ambient_tint::keep(artwork.as_deref(), cx);
        // La coquille de l'app pose déjà le bandeau des feux au-dessus de la page, et garde 8 points à droite
        // pour SA barre de défilement : chez CEF, celle d'Octave se pose PAR-DESSUS la page (`#octave-main`
        // fait 1 196 points sur 1 440) — la page d'Octave s'étend donc sous cette gouttière.
        let shell = div()
            .id("octave-shell")
            .absolute()
            .top_0()
            .left_0()
            .bottom_0()
            .right(px(-(page::SCROLLBAR_WIDTH)))
            .flex();
        // Le lecteur « En cours » posé couvre tout : lui seul se dessine (la mer bat quinze fois par seconde ;
        // le rail, la page et le dock dessous ne se remettent pas en page pour rien — `useCoverPages`).
        if now_playing_sheet::covering() && self.player.read(cx).sheet_open {
            return shell;
        }
        let scroll = page::scroll(cx);
        let playlists = self.playlists.get().cloned().unwrap_or_default();
        crate::data::playlist_add::remember(&playlists, cx);
        let rail = sidebar::sidebar(&playlists, window, cx);
        let queue_open = self.player.read(cx).queue_open;
        let player = self.player.clone();
        let queue = queue_open.then(|| {
            let queue = self.player.read(cx).queue.clone();
            let content = queue_panel::queue_panel(
                &queue,
                move |cx| {
                    player.update(cx, |player, cx| {
                        player.queue_open = false;
                        cx.notify();
                    })
                },
                window,
                cx,
            );
            queue_panel::island(content)
        });
        let main = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .id("octave-main")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(
                        div()
                            .pb(oc::DOCK_ROOM)
                            .when(self.scrollable, |content| content.pr(px(page::SCROLLBAR_WIDTH)))
                            .child(self.view.clone()),
                    ),
            )
            .child(scroll_probe(scroll.clone(), self.scrollable, cx.entity().downgrade()))
            // `.octave-dock-edge` : le bas de la page se fond dans l'encre sous le dock — pas sous le verre
            // (`octaveStage.css` : il peindrait de l'encre opaque sur le fond d'ambiance).
            .children((!tentacle_gpui_kit::glass::enabled()).then(|| {
                div()
                    .absolute()
                    .left_0()
                    .right(px(8.0))
                    .bottom_0()
                    .h(oc::DOCK_HEIGHT + oc::DOCK_INSET * 2.0 + px(24.0))
                    .bg(linear_gradient(
                        180.0,
                        // `transparent` du CSS se mêle en alpha prémultiplié : partir de l'encre transparente, jamais du noir.
                        linear_color_stop(gpui::Rgba { a: 0.0, ..ink }, 0.0),
                        linear_color_stop(ink, 0.8),
                    ))
            }))
            .children(crate::components::selection::bar::bar(cx))
            .child(self.dock.clone());
        shell.child(rail).child(main).children(queue)
    }
}

/// Après la mise en page : la page dépasse-t-elle (encore) ? Si l'état change, la coquille se redessine.
fn scroll_probe(scroll: gpui::ScrollHandle, shown: bool, shell: gpui::WeakEntity<OctavePage>) -> impl IntoElement {
    gpui::canvas(
        move |_, _, cx| {
            let scrollable = f32::from(scroll.max_offset().y) > 0.5;
            if scrollable != shown {
                let _ = shell.update(cx, |shell, cx| {
                    shell.scrollable = scrollable;
                    cx.notify();
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}
