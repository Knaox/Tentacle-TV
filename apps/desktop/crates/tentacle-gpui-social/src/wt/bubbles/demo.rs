//! La DÉMONSTRATION des bulles, au menu de débogage (F9 › Affichage › « Bulles Watch Together ») : une
//! séance factice (le chat posé sur un groupe « demo », sans serveur ni compte) où entrent un message
//! d'une amie et le mien, un GIF animé fabriqué ici (`images::sample_gif`, aucun réseau), une rafale
//! d'emojis. `TENTACLE_WT_BUBBLES_DEMO=loop` la lance seule au démarrage, en boucle (banc de captures).
//! Jamais dans un paquet livré : seulement avec le menu de débogage (`debug::wanted`).
use std::time::Duration;

use gpui::App;
use tentacle_gpui_kit::debug::{self, DebugAction, DebugGroup, DebugStatus};
use tentacle_gpui_kit::images;

use super::rules::{Body, Incoming};
use super::{Bubbles, handle};

const CHOICES: &[(&str, &str)] = &[
    ("text", "Messages (une amie, puis moi)"),
    ("gif", "GIF animé envoyé"),
    ("burst", "Rafale d'emojis"),
    ("all", "Tout à la suite"),
    ("loop", "Tout, en boucle"),
    ("panel", "Tout, panneau du chat ouvert (en boucle)"),
    ("stop", "Arrêter"),
];

/// Un pas de la démonstration : attendre, puis faire entrer.
type Step = (u64, Incoming);

pub(super) fn install(cx: &mut App) {
    if !debug::wanted() {
        return;
    }
    debug::add_action(
        cx,
        DebugAction::button("wt-bubbles", DebugGroup::Display, "Bulles Watch Together", "w")
            .hint("Une séance factice, sans serveur : messages, GIF animé et rafale d'emojis entrent en bulles à l'écran.")
            .choices(CHOICES)
            .status(|cx| DebugStatus::on(handle(cx).is_some_and(|bubbles| bubbles.read(cx).demo)))
            .run(|choice, _, cx| run(choice.unwrap_or("all"), cx)),
    );
    if let Ok(choice) = std::env::var("TENTACLE_WT_BUBBLES_DEMO") {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            cx.update(|cx| run(&choice, cx));
        })
        .detach();
    }
}

fn run(choice: &str, cx: &mut App) -> String {
    let Some(bubbles) = handle(cx) else {
        return "bulles absentes".to_owned();
    };
    let on = choice != "stop";
    crate::wt::chat::floating::demo_view(on, choice == "panel", cx);
    let looped = matches!(choice, "loop" | "panel");
    let choice_owned = choice.to_owned();
    bubbles.update(cx, |bubbles, cx| {
        bubbles.demo = on;
        bubbles.demo_run += 1;
        bubbles.stack = super::rules::Stack::default();
        let now = bubbles.now();
        bubbles.stack.ingest(Some("demo"), Vec::new(), now);
        bubbles.changed(cx);
        let serial = bubbles.demo_run;
        cx.spawn(async move |bubbles, cx| {
            loop {
                // Des pas neufs à chaque tour : une clé déjà vue ne rentre plus.
                for (wait, item) in steps(&choice_owned) {
                    cx.background_executor().timer(Duration::from_millis(wait)).await;
                    let alive = bubbles.update(cx, |bubbles: &mut Bubbles, cx| {
                        // Relancée ou arrêtée entre-temps : celle-ci s'efface.
                        if !bubbles.demo || bubbles.demo_run != serial {
                            return false;
                        }
                        let now = bubbles.now();
                        bubbles.stack.ingest(Some("demo"), vec![item], now);
                        bubbles.changed(cx);
                        true
                    });
                    if !matches!(alive, Ok(true)) {
                        return;
                    }
                }
                if !looped {
                    return;
                }
                cx.background_executor().timer(Duration::from_secs(6)).await;
            }
        })
        .detach();
    });
    format!("bulles : {choice}")
}

fn steps(choice: &str) -> Vec<Step> {
    match choice {
        "text" => texts(),
        "gif" => gif(),
        "burst" => burst(),
        "stop" => Vec::new(),
        _ => [texts(), gif(), burst()].concat(),
    }
}

fn item(key: String, user: &str, is_self: bool, body: Body) -> Incoming {
    Incoming {
        seen_key: key,
        user_id: user.to_lowercase(),
        username: user.to_owned(),
        is_self,
        admin: false,
        body,
        count: 1,
    }
}

fn text(body: &str) -> Body {
    Body::Text {
        text: body.to_owned(),
        header: None,
    }
}

/// Des clés neuves à chaque tour (une clé vue ne rentre plus).
fn fresh(name: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!("demo-{name}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn texts() -> Vec<Step> {
    vec![
        (
            200,
            item(fresh("m"), "Léa", false, text("Cette scène 😂😂 je ne m'en remets pas")),
        ),
        (
            900,
            item(fresh("m"), "Moi", true, text("Attends la suite, ça devient fou 🔥")),
        ),
    ]
}

/// Un GIF animé fabriqué ici, dans le dossier temporaire : son adresse.
pub(in crate::wt) fn sample_url() -> String {
    let path = std::env::temp_dir().join("tentacle-wt-bubbles-demo.gif");
    if !path.exists()
        && let Ok(bytes) = images::sample_gif(24, 220, 124)
    {
        let _ = std::fs::write(&path, bytes);
    }
    images::file_url(&path)
}

fn gif() -> Vec<Step> {
    let body = Body::Gif {
        url: sample_url(),
        w: Some(220.0),
        h: Some(124.0),
    };
    vec![(600, item(fresh("g"), "Moi", true, body))]
}

fn burst() -> Vec<Step> {
    let fire = || Body::Emoji {
        emoji: "🔥".to_owned()
    };
    let mut steps: Vec<Step> = (0..6)
        .map(|n| (if n == 0 { 700 } else { 260 }, item(fresh("r"), "Léa", false, fire())))
        .collect();
    steps.push((
        300,
        item(
            fresh("r"),
            "Moi",
            true,
            Body::Emoji {
                emoji: "😂".to_owned()
            },
        ),
    ));
    steps
}
