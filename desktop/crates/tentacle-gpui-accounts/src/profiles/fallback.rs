//! Le RETOUR AU COMPTE quand le réseau tombe pendant la séance d'un profil (`offlineSessionFallback`,
//! `offline/accountFallback.ts`) : le hors ligne appartient au compte de l'appareil, une séance de
//! profil n'en voit rien. La coquille le demande (`connectivity::return_to_account`) ; le MOTEUR rend
//! la session au compte sans le serveur (`profileFallback` : la réserve du compte), puis la session
//! relue se dit à toute l'app (photo et séance de profil retirées par `offer`).
//!
//! Au LANCEMENT hors ligne, l'app peut ignorer que la séance est celle d'un profil (la famille
//! gardée manque, ou se lit après le passage) : à chaque passage hors ligne de lui-même, le moteur
//! est interrogé directement — il sait s'il garde une séance de profil — et un retour qu'il a fait
//! passe par `return_to_account`, pour que le message de passage le dise (`connectivity::fell_back`).
use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::{FamilyAnswer, FamilyIntent, FamilySessionAnswer, FamilySessionIntent};
use tentacle_gpui_kit::{connectivity, engine, session};

struct Watcher {
    _session: Subscription,
    _connectivity: Subscription,
    /// Le passage hors ligne pour lequel le moteur a déjà été interrogé.
    asked: Option<u64>,
}

struct WatcherHandle(#[allow(dead_code)] Entity<Watcher>);

impl Global for WatcherHandle {}

/// Le moteur vient de rendre la séance au compte de lui-même : le prochain `return_to_account` le dit.
#[derive(Default)]
struct EngineReturned(bool);

impl Global for EngineReturned {}

fn ask_engine(cx: &mut App) -> gpui::Task<bool> {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        matches!(
            client
                .ask(FamilyIntent::Session(Box::new(FamilySessionIntent::ProfileFallback)))
                .await,
            Ok(FamilyAnswer::Session(FamilySessionAnswer::ProfileFallback(true)))
        )
    })
}

pub fn install(cx: &mut App) {
    cx.set_global(EngineReturned::default());
    let watcher = cx.new(|cx: &mut Context<Watcher>| Watcher {
        // La séance de profil connue APRÈS le passage hors ligne : le retour se fait quand même.
        _session: session::observe(cx, |_, cx| {
            if session::profile_session(cx).is_some() && connectivity::offline(cx) && !connectivity::manual(cx) {
                cx.defer(|cx| {
                    connectivity::return_to_account(cx);
                });
            }
        }),
        // Un passage hors ligne de lui-même que l'app ne sait pas être celui d'un profil : le moteur.
        _connectivity: connectivity::observe(cx, |watcher: &mut Watcher, cx| {
            let Some(episode) = connectivity::auto_episode(cx) else {
                return;
            };
            if watcher.asked == Some(episode) || session::profile_session(cx).is_some() {
                return;
            }
            watcher.asked = Some(episode);
            let returned = ask_engine(cx);
            cx.spawn(async move |_, cx| {
                if returned.await {
                    cx.update(|cx| {
                        cx.global_mut::<EngineReturned>().0 = true;
                        connectivity::return_to_account(cx);
                    });
                }
            })
            .detach();
        }),
        asked: None,
    });
    cx.set_global(WatcherHandle(watcher));
    connectivity::provide_account_return(cx, |cx| {
        // Déjà rendue par le moteur : il ne reste qu'à relire l'offre.
        if std::mem::take(&mut cx.global_mut::<EngineReturned>().0) {
            super::offer::refresh(cx);
            return true;
        }
        // Rien à rendre hors d'une séance de profil.
        if session::profile_session(cx).is_none() {
            return false;
        }
        let returned = ask_engine(cx);
        cx.spawn(async move |cx| {
            if returned.await {
                cx.update(super::offer::refresh);
            }
        })
        .detach();
        true
    });
}
