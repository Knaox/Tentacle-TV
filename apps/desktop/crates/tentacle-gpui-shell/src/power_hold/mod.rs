//! « Mode performances » (Damien, 25/12) — Linux seulement : le PC passe en profil « performance » tant que la fenêtre
//! de Tentacle est active, et revient au sien ensuite. AUTOMATIQUE d'office.
//!
//! power-profiles-daemon (ou `tuned-ppd`, Bazzite et Fedora) sait TENIR un profil pour une app : le choix de
//! l'utilisateur ne change pas, il revient dès qu'elle le rend. Tentacle le tient tant que sa fenêtre est active, le
//! rend quelques secondes après qu'on est passé à autre chose, et le service le reprend de lui-même si l'app
//! disparaît (sa connexion au bus se ferme).
//!
//! - AUTOMATIQUE le tient sur secteur quel que soit le profil du PC, et sur batterie tant qu'elle est assez chargée
//!   (`rule.rs`) — jamais par-dessus une économie d'énergie demandée sur batterie ou un profil que le service ne saurait
//!   rendre, ni quand les animations sont réduites, ni après qu'un profil a été choisi à la main (`ledger.rs`).
//! - TOUJOURS le tient sans condition ; un profil choisi à la main l'emporte jusqu'à la prochaine activation.
//! - JAMAIS ne demande rien.
//!
//! Le câble et la charge se suivent au pas de `calm`, sans minuteur d'ici. La ligne n'existe dans les Réglages que là
//! où le service offre un profil « performance ».
//!
//! Un banc (`TENTACLE_BENCH_PORT`, `TENTACLE_BACKGROUND`) ne tient rien sur le bus de la machine : il lui faut un bus à
//! lui (`DBUS_SYSTEM_BUS_ADDRESS`), avec un faux service.
use std::cell::Cell;
use std::time::Duration;

use gpui::{App, IntoElement as _, ParentElement as _, Styled as _, div};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{device, settings_slot, t};

use crate::calm;
use rule::{Ask, HoldChoice};

mod ledger;
mod linux;
mod rule;

/// La clé du réglage, gardée sur l'appareil : `auto`, `true` (toujours), `false` (jamais), ou absente (automatique).
/// Jamais renommée.
const KEY: &str = "tentacle_performance_mode";
/// L'identifiant de la ligne (`accounts/src/settings/extras.rs`).
const ROW: &str = "performanceMode";
/// Le profil se rend après ce temps : un menu, une autre fenêtre de l'app, un coup d'œil ailleurs ne le font pas battre.
const LINGERS: Duration = Duration::from_secs(4);

#[derive(Clone, Copy)]
struct State {
    /// Faux tant que l'app n'est pas lancée (un essai), et sur un banc sans bus à lui.
    armed: bool,
    choice: HoldChoice,
    /// La fenêtre a la main, ou l'avait il y a moins de `LINGERS`.
    in_front: bool,
    /// Le tour de l'activation : un départ programmé qui n'est plus du tour ne fait rien.
    turn: u32,
    /// L'énergie suffisait-elle ? (`rule::feeds`)
    fed: bool,
    /// Le dernier mot dit au fil.
    said: Ask,
}

thread_local! {
    static STATE: Cell<State> = const {
        Cell::new(State {
            armed: false,
            choice: HoldChoice::Auto,
            in_front: false,
            turn: 0,
            fed: false,
            said: Ask::Rest,
        })
    };
}

fn change(edit: impl FnOnce(&mut State)) -> State {
    let mut state = STATE.get();
    edit(&mut state);
    STATE.set(state);
    state
}

/// Au lancement, avant la fenêtre, une fois lu ce que dit le système (`calm::follow`) : l'app s'ouvre devant, le profil
/// se demande tout de suite et sert à l'ouverture. La fenêtre qui ne prendrait pas la main le rend (`activated`).
pub(crate) fn install(on_a_bench: bool, cx: &mut App) {
    settings_slot::provide(cx, "performanceMode.trailing", |_, cx| {
        linux::offered(cx).then(|| {
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe(ROW))
                .child(control())
                .into_any_element()
        })
    });
    let private_bus = std::env::var_os("DBUS_SYSTEM_BUS_ADDRESS").is_some();
    let armed = rule::may_hold(on_a_bench, private_bus);
    let choice = HoldChoice::from_key(&device::get(KEY, cx).unwrap_or_default());
    change(|state| (state.armed, state.choice, state.in_front) = (armed, choice, true));
    if !armed {
        log::info!("mode performances : un banc ne touche pas au profil de la machine");
    }
    say(false, true);
}

fn control() -> Segmented {
    [
        (HoldChoice::Auto, t!("mueSettings:entries.performanceMode.auto")),
        (HoldChoice::Always, t!("mueSettings:entries.performanceMode.always")),
        (HoldChoice::Never, t!("mueSettings:entries.performanceMode.never")),
    ]
    .into_iter()
    .fold(Segmented::new(ROW), |row, (choice, label)| {
        row.option(choice.key(), label)
    })
    .selected(STATE.get().choice.key())
    .on_select(|key, _, cx| choose(HoldChoice::from_key(key), cx))
}

fn choose(choice: HoldChoice, cx: &mut App) {
    device::set(KEY, choice.key(), cx);
    change(|state| state.choice = choice);
    say(true, true);
    cx.refresh_windows();
}

/// La fenêtre de l'app prend ou perd la main.
pub(crate) fn activated(active: bool, cx: &mut App) {
    if !STATE.get().armed {
        return;
    }
    let turn = change(|state| {
        state.turn = state.turn.wrapping_add(1);
        state.in_front |= active;
    })
    .turn;
    if active {
        return say(false, true);
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LINGERS).await;
        if STATE.get().turn == turn {
            change(|state| state.in_front = false);
            say(false, true);
        }
    })
    .detach();
}

/// Au pas de `calm` : ne parle que si le câble, la charge ou le mouvement réduit ont changé la réponse.
pub(crate) fn keep_up() {
    say(false, false);
}

/// Dit au fil ce que l'app veut à cet instant. `chosen` : le réglage vient de changer ; `again` : le redire même pareil
/// (« Toujours » reprend ainsi un profil qu'une main avait repris).
fn say(chosen: bool, again: bool) {
    let State {
        armed,
        choice,
        in_front,
        said,
        ..
    } = STATE.get();
    if !armed {
        return;
    }
    let energy = calm::energy();
    let fed = change(|state| state.fed = rule::feeds(energy, state.fed)).fed;
    let ask = rule::ask(choice, in_front, device::reduced_motion(), energy.source, fed);
    if again || ask != said {
        change(|state| state.said = ask);
        linux::tell(linux::Word { ask, chosen });
    }
}
