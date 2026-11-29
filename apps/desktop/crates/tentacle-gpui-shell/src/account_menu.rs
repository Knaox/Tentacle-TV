//! Le MENU DU COMPTE de la barre du haut (`UserAvatarMenu.tsx`, `userMenu/`) : le rond du compte,
//! puis — 260 de large, ancré sous lui à 8, bord droit aligné — l'identité (« Changer la photo de
//! profil », puis « Changer de profil » quand `comptes` le propose), « Mon compte », « Cet
//! appareil », et le pied : « Aide », « À propos », « Déconnexion ».
//!
//! Mesures de la référence (`controles-etat-menu-compte.md`) : en-tête de 68 (rond de 44 à 16 du
//! bord), lignes de 40 (14 / 20, 16 de marge, icône de 18 à 12), groupes séparés d'un filet avec 6
//! de marge, pied de 43,5 (liens 13 / 19,5).
//!
//! Une entrée ne paraît que si sa page existe (`route::knows`) : une zone pas encore livrée n'a pas
//! d'entrée qui mène à « Page introuvable ». « Passer hors ligne » attend son fournisseur
//! (`bar::provide(BarAction::GoOffline, …)`) : sans le mode hors ligne de la coquille, il enfermerait.
use gpui::{App, ClickEvent, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{DirectFamilyAnswer, DirectFamilyIntent, FamilyAnswer, FamilyIntent, SessionIntent, SessionMode};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{engine, i18n, route, session};

use crate::account_face::header;
use crate::account_menu_rows::{footer_link, group, row};
use crate::nav_places::{self, place};
use crate::top_nav::TopNav;

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Ferme le menu puis va à l'adresse.
fn go(nav: &WeakEntity<TopNav>, address: &'static str) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        route::navigate(address, cx);
    })
}

/// Ferme le menu puis joue un geste fourni par une zone, ancré au rond du compte.
fn run(nav: &WeakEntity<TopNav>, action: BarAction) -> Click {
    let nav = nav.clone();
    Box::new(move |_, window, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        bar::run(action, nav_places::of("nav-avatar"), window, cx);
    })
}

/// « Déconnexion » : d'abord « Se déconnecter ? » (H-14, `account_sign_out`), puis la session du
/// moteur se ferme — et, si la case est cochée, le serveur est oublié — et l'app revient à la
/// connexion que le moteur désigne (H-13).
fn sign_out(nav: &WeakEntity<TopNav>) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        let Some(view) = session::view(cx) else {
            return;
        };
        // La case « oublier ce serveur » : devant un serveur Tentacle, hors séance de profil.
        let offer_forget = view.mode == SessionMode::Server && session::profile_session(cx).is_none();
        let name = view.user_name.clone();
        let on_sign_out: crate::account_sign_out::OnSignOut = std::rc::Rc::new(move |forget, cx| {
            let client = engine::client(cx);
            let name = name.clone();
            cx.spawn(async move |cx| {
                // En direct, le compte d'une famille : la déconnexion ne la dissout pas, et c'est DIT
                // (F-24). Le moteur répond de la famille ; avec un serveur, il refuse et rien n'est dit.
                let family = FamilyIntent::Direct(Box::new(DirectFamilyIntent::DirectFamily));
                let kept = matches!(
                    client.ask(family).await,
                    Ok(FamilyAnswer::Direct(DirectFamilyAnswer::DirectFamily(view))) if view.role.is_some()
                );
                let _ = client.ask(SessionIntent::Logout).await;
                if forget {
                    let _ = client.ask(SessionIntent::ChangeServer).await;
                }
                cx.update(|cx| {
                    modal::close(cx);
                    if kept {
                        toast::show(cx, i18n::tr_with("familyDirect:signedOutKept", &[("name", name)]));
                    }
                    route::navigate("/login", cx);
                });
            })
            .detach();
        });
        crate::account_sign_out::open(cx, &view.server_url, &view.user_name, offer_forget, on_sign_out);
    })
}

/// Le menu ouvert ; `None` sans session.
pub fn account_menu(nav: &WeakEntity<TopNav>, rows: &MenuFocus, cx: &App) -> Option<GlassSurface> {
    let view = session::view(cx)?;
    let p = theme::palette();
    // La séance d'un PROFIL tait ce que le serveur lui refuse (`profileSessionRefusals`) — sauf
    // « Déconnexion » (D-27, décision de Damien du 23/11, écart voulu à CEF) : elle déconnecte le
    // COMPTE de l'appareil et ferme la séance de profil (le moteur dit au revoir aux deux jetons).
    let profile = session::profile_session(cx);
    let refused = |key: &str| match &profile {
        Some(profile) => ["admin", "pair", "onDevice", "goOffline"].contains(&key) || (profile.guest && key == "help"),
        None => false,
    };
    let known = |path: &str| route::knows(path, cx);
    // Hors ligne, `buildAllGroups` tait ce qui exige le serveur — « Statistiques », « Administration »,
    // « Connexion rapide », « Aide » — et « Sur cet appareil », que la barre porte déjà (ses onglets du
    // hors ligne). Restent les réglages, « À propos », la photo et « Déconnexion ».
    let online = !tentacle_gpui_kit::connectivity::offline(cx);
    // Ce que la session sait faire ICI vient du registre du moteur (`Feature` / `Supply`) : en
    // direct, ce que seul un serveur rend n'a pas d'entrée (D-25) — jamais une liste en dur.
    let here = |key: &str| tentacle_gpui_kit::cards::shared::feature_available(cx, key);
    let tr = i18n::tr;

    // Le bloc d'identité : qui l'on est, et « Changer de profil » juste dessous — atteignable une
    // fois connecté, que « Qui regarde ? » s'ouvre au lancement ou non (D-18, `comptes` le fournit).
    let switch = bar::available(BarAction::SwitchProfile, cx).then(|| {
        let label = tr("profilePicker:switcher.title");
        row(
            "nav-account-switch-profile",
            Icon::UsersThree,
            label,
            run(nav, BarAction::SwitchProfile),
            rows,
        )
    });
    // `buildAllGroups` (`menuItems.tsx`), dans son ordre.
    let mut account = Vec::new();
    if online && known("/stats") && here("community.stats") {
        account.push(row(
            "nav-account-stats",
            Icon::ChartBar,
            tr("nav:stats"),
            go(nav, "/stats"),
            rows,
        ));
    }
    if known("/settings") {
        let label = tr("nav:preferences");
        account.push(row(
            "nav-account-settings",
            Icon::SlidersHorizontal,
            label,
            go(nav, "/settings"),
            rows,
        ));
    }
    if online && view.is_admin && known("/admin") && here("account.administration") && !refused("admin") {
        account.push(row(
            "nav-account-admin",
            Icon::ShieldCheck,
            tr("nav:admin"),
            go(nav, "/admin"),
            rows,
        ));
    }
    let mut device = Vec::new();
    if online && known("/on-device") && !refused("onDevice") {
        let label = tr("nav:onDevice");
        device.push(row(
            "nav-account-on-device",
            Icon::DownloadSimple,
            label,
            go(nav, "/on-device"),
            rows,
        ));
    }
    if bar::available(BarAction::GoOffline, cx) && !refused("goOffline") {
        let label = tr("nav:goOffline");
        device.push(row(
            "nav-account-offline",
            Icon::WifiSlash,
            label,
            run(nav, BarAction::GoOffline),
            rows,
        ));
    }
    if online && known("/pair-device") && here("account.pairTv") && !refused("pair") {
        // Le NOM de l'entrée vient du moteur, d'après qui rend la fonction (F-19) : « Jumeler la TV »
        // avec un serveur, « Connexion rapide » — le nom que Jellyfin lui donne — en direct.
        // Un serveur qui offre la connexion rapide (`account.quickConnect`, F-23) : « Connexion rapide ».
        let provider_of = |key: &str| {
            tentacle_gpui_kit::session::features(cx).and_then(|view| {
                let feature = view
                    .features
                    .iter()
                    .find(|feature| feature.key == key && feature.available)?;
                feature.provider
            })
        };
        let entry =
            tentacle_client::pair_entry_with(provider_of("account.pairTv"), provider_of("account.quickConnect"));
        let label = tr(entry.map_or("nav:pairDevice", |entry| entry.menu_key));
        device.push(row(
            "nav-account-pair",
            Icon::Devices,
            label,
            go(nav, "/pair-device"),
            rows,
        ));
    }
    let mut support = Vec::new();
    if online && known("/support") && here("community.tickets") && !refused("help") {
        support.push(footer_link(
            "nav-account-help",
            tr("nav:help"),
            go(nav, "/support"),
            rows,
        ));
    }
    if known("/about") {
        support.push(footer_link(
            "nav-account-about",
            tr("nav:about"),
            go(nav, "/about"),
            rows,
        ));
    }

    // L'en-tête : le compte (sa photo change par la galerie), ou le PROFIL ouvert sur l'appareil.
    let head = match &profile {
        Some(profile) => {
            let badge = if profile.guest {
                "profilePicker:session.guestBadge"
            } else {
                "profilePicker:session.memberBadge"
            };
            let photo = profile.guest.then(|| run(nav, BarAction::ChangePhoto));
            header(&profile.name, crate::account_face::Look::of(cx), tr(badge), photo)
        }
        None => header(
            &view.user_name,
            crate::account_face::Look::of(cx),
            tr("profile:changePhoto"),
            Some(run(nav, BarAction::ChangePhoto)),
        ),
    };
    let identity = div()
        .border_b_1()
        .border_color(p.border_subtle)
        .when(switch.is_some(), |block| block.pb(px(6.0)))
        .child(head)
        .children(switch);

    // `FooterDanger` : « Déconnexion », à droite du pied.
    let logout = div()
        .id("nav-account-logout")
        .when_some(rows.take(), |logout, focus| logout.track_focus(&focus))
        .focus_visible(move |style| style.bg(p.status_error_bg))
        .relative()
        .child(place("nav-account-logout"))
        .ml_auto()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(6.0))
        .rounded(theme::RADIUS_MD)
        .text_size(px(13.0))
        .line_height(px(19.5))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(p.status_error_fg)
        .cursor_pointer()
        .hover(move |style| style.bg(p.status_error_bg))
        .child(icon(Icon::SignOut, px(16.0), p.status_error_fg))
        .child(tr("nav:logout"))
        .on_click(sign_out(nav));
    let footer = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(8.0))
        .py(px(6.0))
        .child(div().flex().min_w_0().items_center().gap(px(2.0)).children(support))
        .child(logout);

    // Une surface de VERRE du kit (CEF : `.lg-menu`, rayon du verre 16).
    Some(
        glass::surface("nav.account-menu", GlassSpec::surface().radius(16.0))
            .w(px(260.0))
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_dropdown)
            .shadow(theme::shadow_dropdown())
            .text_color(p.text_primary)
            .child(identity)
            .children(group(account))
            .children(group(device))
            .child(footer),
    )
}
