//! La DÉMONSTRATION des avis (menu de débogage) : chaque gravité, une confirmation, un échec, une pile — sur une page
//! comme sur un film. Rien d'autre ne se passe ; les vrais avis gardent leurs sources.
use std::cell::RefCell;
use std::time::{Duration, Instant};

use gpui::App;
use tentacle_gpui_kit::Icon;
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::debug::{DebugAction, DebugGroup, DebugStatus};
use tentacle_gpui_kit::notice::{self, Clock, Notice, TICK, Weight};

const CHOICES: &[(&str, &str)] = &[
    ("info", "Information"),
    ("warning", "Avertissement"),
    ("blocking", "Panne"),
    ("line", "Une ligne"),
    ("wait", "Attente"),
    ("brief", "Confirmation"),
    ("failed", "Échec"),
    ("pile", "La pile"),
    ("close", "Fermer"),
];
const SHOWN: Duration = Duration::from_secs(12);

struct Demo {
    id: &'static str,
    clock: Clock,
}

thread_local! {
    static SHOWING: RefCell<Vec<Demo>> = const { RefCell::new(Vec::new()) };
}

fn drop_one(id: &'static str, cx: &mut App) {
    SHOWING.with_borrow_mut(|showing| showing.retain(|demo| demo.id != id));
    notice::changed(cx);
}

fn describe(demo: &Demo) -> Notice {
    let id = demo.id;
    let close = move |_: &mut gpui::Window, cx: &mut App| drop_one(id, cx);
    let key = format!("demo-{id}");
    let notice = match id {
        "warning" => Notice::new(key, Weight::Warning, Icon::HardDrives)
            .title("Serveur Tentacle à mettre à jour")
            .line("Cette application exige le serveur Tentacle v1.53.0 au moins ; le vôtre est en v1.50.0. Mettez-le à jour.")
            .primary("Voir comment mettre à jour", close)
            .link("Ne plus afficher jusqu'aux prochaines nouveautés", close),
        "blocking" => Notice::new(key, Weight::Blocking, Icon::HardDrives)
            .title("Jellyfin ne répond toujours pas")
            .line("Votre position est gardée : la lecture reprendra dès son retour.")
            .primary("Réessayer", close),
        "line" => Notice::new(key, Weight::Info, Icon::UsersThree)
            .title("Lecture de groupe en cours")
            .primary("Rejoindre", close),
        "wait" => return Notice::new(key, Weight::Info, Icon::UsersThree).title("En attente de Knaoxtest2…").busy(),
        _ => Notice::new(key, Weight::Info, Icon::WifiSlash)
            .title("Vous êtes hors ligne")
            .line("Vérifiez votre connexion Internet.")
            .line("Tentacle passe en mode hors ligne : ce qui est sur cet appareil reste lisible."),
    };
    notice
        .close(close)
        .countdown(demo.clock.left(Instant::now()), demo.clock.runs())
        .hover(move |held, _| {
            SHOWING.with_borrow_mut(|showing| {
                for demo in showing.iter_mut().filter(|demo| demo.id == id) {
                    demo.clock.hold(held, Instant::now());
                }
            });
        })
}

fn show(ids: &[&'static str], cx: &mut App) {
    let now = Instant::now();
    SHOWING.with_borrow_mut(|showing| {
        for id in ids {
            showing.retain(|demo| demo.id != *id);
            showing.push(Demo {
                id,
                clock: Clock::new(SHOWN, now),
            });
        }
    });
    notice::changed(cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            let left = cx.update(|cx| {
                SHOWING.with_borrow_mut(|showing| showing.retain(|demo| !demo.clock.over(Instant::now())));
                notice::changed(cx);
                SHOWING.with_borrow(Vec::len)
            });
            if left == 0 {
                break;
            }
        }
    })
    .detach();
}

/// L'action du menu, et sa source.
pub fn action(cx: &mut App) -> DebugAction {
    notice::source(cx, |_, _, _| {
        SHOWING.with_borrow(|showing| showing.iter().map(describe).collect())
    });
    DebugAction::button("notices", DebugGroup::App, "Avis", "v")
        .hint("Un avis factice de chaque sorte, sur cette page ou sur le film. Douze secondes, suspendues au survol.")
        .choices(CHOICES)
        .status(|_| DebugStatus::on(SHOWING.with_borrow(|showing| !showing.is_empty())))
        .run(|choice, _, cx| {
            match choice.unwrap_or("info") {
                "brief" => toast::show(cx, "Enregistré"),
                "failed" => toast::failed(cx, "Impossible d'enregistrer. Réessayez."),
                "pile" => {
                    show(&["info", "line", "blocking"], cx);
                    toast::show(cx, "Celle-ci attend sa place");
                }
                "close" => {
                    SHOWING.with_borrow_mut(Vec::clear);
                    notice::changed(cx);
                }
                id => {
                    let known = CHOICES
                        .iter()
                        .find(|(known, _)| *known == id)
                        .map_or("info", |(known, _)| known);
                    show(&[known], cx);
                }
            }
            "avis de démonstration".to_owned()
        })
}
