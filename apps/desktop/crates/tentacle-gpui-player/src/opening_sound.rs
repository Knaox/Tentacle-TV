//! LE « TA-DUM » DE L'OUVERTURE : le fichier de la TV et du mobile, dérivé de la partition partagée
//! (`packages/shared/src/brandIntro/introScore.ts` ; `pnpm --filter @tentacle-tv/tv sound:intro`, jamais retouché),
//! joué par un cœur de libmpv sans image, à lui. Il naît sur un fil à part, en pause, une fois l'ouverture à l'écran ;
//! il part à l'heure que la coquille donne, et meurt avec la dernière note : rien ne reste vivant.
//!
//! Il se mêle à ce qui joue déjà (une sortie partagée, sans rien demander aux autres). Muet : un banc
//! (`hooks::silent`, `TENTACLE_MUTE`), ou une libmpv absente.
use std::cell::RefCell;
use std::fmt::Write as _;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use tentacle_gpui_kit::opening_sound::{self, Sound};

use crate::hooks;
use crate::video::mpv::MpvCore;

static FILE: &[u8] = include_bytes!("../../../../tv/assets/sound/boot-tadum.m4a");
/// Tout s'est tu.
const LENGTH: Duration = Duration::from_millis(5_100);
/// Du « joue » donné à mpv au premier son : 53 ms au banc (puits nul, PipeWire), qu'il ait dormi ou non.
const LEAD: Duration = Duration::from_millis(50);
/// L'ouverture attend le premier écran huit secondes au plus : au-delà, plus personne ne donnera l'heure.
const LONGEST_WAIT: Duration = Duration::from_secs(12);
/// En retard de moins que cela, il part tel quel ; au-delà il saute ce qui est passé, pour rester sur l'image ; le
/// « dum » passé, il se tait.
const UNHEARD: Duration = Duration::from_millis(30);
const TOO_LATE: Duration = Duration::from_millis(250);
/// Discret (l'échelle de mpv : −6 dB). Le fichier culmine à −9 dBFS.
const VOLUME: &str = "80";
/// Coupé : il s'éteint en deux dixièmes de seconde, sans claquement.
const FADE: [&str; 6] = ["64", "48", "34", "20", "8", "0"];
const FADE_STEP: Duration = Duration::from_millis(16);
/// Ce que la sortie a encore en file quand le volume arrive à zéro : le cœur lui survit, sinon le son se coupe net, au
/// volume d'avant l'extinction (mesuré au banc : un « ta » tranché).
const DRAIN: Duration = Duration::from_millis(150);

const OPTIONS: [(&str, &str); 18] = [
    ("config", "no"),
    ("load-scripts", "no"),
    ("ytdl", "no"),
    ("osc", "no"),
    ("terminal", "no"),
    ("msg-level", "all=warn"),
    ("input-default-bindings", "no"),
    ("force-window", "no"),
    ("vo", "null"),
    ("vid", "no"),
    ("video", "no"),
    ("audio-display", "no"),
    ("cache", "no"),
    ("idle", "yes"),
    ("pause", "yes"),
    ("volume-max", "100"),
    ("volume", VOLUME),
    ("audio-client-name", "Tentacle TV"),
];

enum Order {
    Start(Instant),
    Cut,
}

thread_local! {
    static ORDERS: RefCell<Option<Sender<Order>>> = const { RefCell::new(None) };
}

pub(crate) fn plug() {
    opening_sound::plug(Sound { prepare, start, cut });
}

fn prepare() {
    // `TENTACLE_MUTE` se lit ici sans canal de banc, comme pour l'aperçu des cartes : une app lancée muette l'est dès
    // son premier son.
    if hooks::silent() || std::env::var_os("TENTACLE_MUTE").is_some() {
        return;
    }
    let (orders, inbox) = channel();
    let thread = std::thread::Builder::new().name("opening-sound".into());
    if thread.spawn(move || play(&inbox)).is_ok() {
        ORDERS.set(Some(orders));
    }
}

fn start(at: Instant) {
    say(Order::Start(at));
}

fn cut() {
    say(Order::Cut);
    ORDERS.set(None);
}

fn say(order: Order) {
    ORDERS.with_borrow(|orders| {
        if let Some(orders) = orders {
            // Le fil a pu finir : le son est passé.
            let _ = orders.send(order);
        }
    });
}

/// Le fichier, tel que mpv l'ouvre sans disque.
fn in_memory(bytes: &[u8]) -> String {
    let mut url = String::with_capacity(6 + bytes.len() * 2);
    url.push_str("hex://");
    for byte in bytes {
        let _ = write!(url, "{byte:02x}");
    }
    url
}

/// Où il entre, parti `late` après l'heure ; `None` : trop tard, il se tait. PUR.
fn entry(late: Duration) -> Option<Duration> {
    if late <= UNHEARD {
        Some(Duration::ZERO)
    } else {
        (late < TOO_LATE).then_some(late)
    }
}

/// La vie du son, sur son fil.
fn play(orders: &Receiver<Order>) {
    let (events, _inbox) = futures_channel::mpsc::unbounded();
    let Ok(core) = MpvCore::create(&OPTIONS, &[], 0, events) else {
        return;
    };
    core.command(0, &["loadfile", &in_memory(FILE)]);
    let Ok(Order::Start(at)) = orders.recv_timeout(LONGEST_WAIT) else {
        return;
    };
    let go = at.checked_sub(LEAD).unwrap_or(at);
    if !quiet_for(orders, go.saturating_duration_since(Instant::now())) {
        return;
    }
    let Some(skipped) = entry(go.elapsed()) else {
        log::info!("ouverture : son tu, {} ms trop tard", go.elapsed().as_millis());
        return;
    };
    if !skipped.is_zero() {
        core.command(0, &["seek", &format!("{:.3}", skipped.as_secs_f64()), "absolute+exact"]);
    }
    core.set("pause", "no");
    log::info!("ouverture : son parti, {} ms sautées", skipped.as_millis());
    if !quiet_for(orders, LENGTH) {
        for volume in FADE {
            core.set("volume", volume);
            std::thread::sleep(FADE_STEP);
        }
        std::thread::sleep(DRAIN);
    }
}

/// Attend ce temps ; faux si l'ouverture est pressée d'ici là.
fn quiet_for(orders: &Receiver<Order>, time: Duration) -> bool {
    let end = Instant::now() + time;
    loop {
        match orders.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(Order::Cut) => return false,
            Ok(Order::Start(_)) => {}
            Err(RecvTimeoutError::Timeout) => return true,
            // Plus personne pour le couper : il va à son terme.
            Err(RecvTimeoutError::Disconnected) => {
                std::thread::sleep(end.saturating_duration_since(Instant::now()));
                return true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_sound_stays_on_the_image_and_a_missed_one_says_nothing() {
        let ms = Duration::from_millis;
        assert_eq!(entry(ms(0)), Some(ms(0)));
        assert_eq!(entry(ms(30)), Some(ms(0)));
        assert_eq!(entry(ms(120)), Some(ms(120)));
        assert_eq!(entry(ms(250)), None);
    }

    #[test]
    fn the_file_travels_whole() {
        assert_eq!(in_memory(&[0, 255, 16]), "hex://00ff10");
        // Un MP4 : sa première boîte est `ftyp`.
        assert_eq!(&FILE[4..8], b"ftyp");
        assert!(FILE.len() < 64 * 1024, "léger : {}", FILE.len());
    }

    #[test]
    fn a_press_stops_the_wait() {
        let (orders, inbox) = channel();
        orders.send(Order::Cut).expect("reçu");
        assert!(!quiet_for(&inbox, Duration::from_secs(5)));
        assert!(quiet_for(&inbox, Duration::from_millis(5)));
    }
}
