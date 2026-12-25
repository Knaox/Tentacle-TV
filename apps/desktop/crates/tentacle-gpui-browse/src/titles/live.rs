//! OÙ EN EST UNE DEMANDE, sans rien recharger : ce que l'extension dit des titres que le compte attend (`titles.mine`),
//! relu tant que l'un d'eux avance et qu'une page montre des titres hors bibliothèque — jamais autrement.
//!
//! La pastille d'un titre dit le plus précis de ce qu'on sait : « Demandé » dès le clic, puis les mots de l'extension,
//! puis « En cours · 42 % » quand il arrive.
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Task};
use tentacle_client::{ExtTone, MyTitle, MyTitleState, TitleState};
use tentacle_gpui_kit::{engine, i18n};

use super::ask;
use super::store::{self, TitleStore};

/// Un titre avance ; tous attendent encore.
const MOVING: Duration = Duration::from_secs(10);
const WAITING: Duration = Duration::from_secs(45);

#[derive(Default)]
pub(super) struct Requests {
    mine: BTreeMap<String, MyTitle>,
    /// Demandés d'ici : leur bouton reste à sa place et dit « Demandé », rien ne glisse sous la main.
    here: HashSet<String>,
    /// Les pages qui montrent de tels titres.
    pub(super) pages: Rc<()>,
    task: Option<Task<()>>,
    /// Plus rien n'avance : le suivi s'est arrêté de lui-même.
    resting: Rc<Cell<bool>>,
}

impl Requests {
    pub(super) fn shown_by(pages: Rc<()>) -> Self {
        Self {
            pages,
            ..Self::default()
        }
    }
}

/// La pastille d'un titre : ses mots, son ton.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub label: String,
    pub tone: ExtTone,
}

/// Combien attendre avant de relire ; `None` : plus rien n'avance. PUR.
fn rhythm<'a>(mine: impl IntoIterator<Item = &'a MyTitle>) -> Option<Duration> {
    let mut next = None;
    for title in mine {
        match title.state {
            MyTitleState::Arriving | MyTitleState::Importing => return Some(MOVING),
            MyTitleState::Pending | MyTitleState::Blocked => next = Some(WAITING),
        }
    }
    next
}

/// Ce que dit un titre en route ; en attente, les mots de l'extension suffisent.
fn moving(title: &MyTitle) -> Option<Told> {
    let label = i18n::tr(title.state.i18n_key());
    let percent = title.percent.map(|percent| {
        let percent = format!("{:.0}", percent.floor());
        i18n::tr_with("requests:percent", &[("percent", percent)])
    });
    match title.state {
        MyTitleState::Pending => None,
        MyTitleState::Blocked => Some(Told {
            label,
            tone: ExtTone::Warning,
        }),
        MyTitleState::Arriving | MyTitleState::Importing => Some(Told {
            label: [Some(label), percent]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
            tone: ExtTone::Info,
        }),
    }
}

/// La pastille de ce titre ; `None` : rien n'en est dit (« À la demande »).
pub fn told(key: &str, cx: &App) -> Option<Told> {
    let store = cx.try_global::<TitleStore>()?;
    let badge = store.states.get(key).and_then(|state| state.badge.as_ref());
    store
        .requests
        .mine
        .get(key)
        .and_then(moving)
        .or_else(|| {
            badge.map(|badge| Told {
                label: badge.label.clone(),
                tone: badge.tone,
            })
        })
        .or_else(|| {
            requested(key, cx).then(|| Told {
                label: i18n::tr("mue:absent.requested"),
                tone: ExtTone::Info,
            })
        })
}

/// La part arrivée d'un titre en route, de 0 à 1.
pub fn progress(key: &str, cx: &App) -> Option<f32> {
    let title = cx.try_global::<TitleStore>()?.requests.mine.get(key)?;
    title.percent.map(|percent| (percent / 100.0) as f32)
}

/// Demandé d'ici, à l'instant.
pub fn requested(key: &str, cx: &App) -> bool {
    cx.try_global::<TitleStore>()
        .is_some_and(|store| store.requests.here.contains(key))
}

/// La demande part : elle se voit tout de suite.
pub(super) fn sent(key: &str, cx: &mut App) {
    cx.default_global::<TitleStore>().requests.here.insert(key.to_owned());
    store::told_everywhere(cx);
}

/// La réponse à une demande dit la pastille et l'offre, pas toujours la page ni le résumé du titre : il les garde. PUR.
fn after_request(told: TitleState, known: Option<TitleState>) -> TitleState {
    let (page, overview) = known.map_or((None, None), |known| (known.page, known.overview));
    TitleState {
        page: told.page.or(page),
        overview: told.overview.or(overview),
        ..told
    }
}

/// Elle est revenue : prise (`ok`), son état remplace celui d'avant ; refusée, tout redevient comme avant — sauf si
/// l'extension en dit le véritable état (« déjà demandé »).
pub(super) fn settled(key: &str, ok: bool, state: Option<TitleState>, cx: &mut App) {
    let store = cx.default_global::<TitleStore>();
    if !ok {
        store.requests.here.remove(key);
    }
    let silent = state.is_none();
    if let Some(state) = state {
        let known = store.states.remove(key);
        store.states.insert(key.to_owned(), after_request(state, known));
    }
    store::told_everywhere(cx);
    if ok && silent {
        store::relearn(vec![key.to_owned()], cx);
    }
    follow(cx);
}

/// Suit les demandes du compte : une lecture tout de suite, puis tant que l'une avance et qu'une page est là.
pub(super) fn follow(cx: &mut App) {
    let client = engine::client(cx);
    let lang = i18n::current_lang().code();
    let resting = Rc::new(Cell::new(false));
    let done = resting.clone();
    let task = cx.spawn(async move |cx| {
        loop {
            let mine = ask::mine(&client, lang).await;
            let next = cx.update(|cx| {
                let next = rhythm(mine.values());
                take(mine, cx);
                let requests = cx.try_global::<TitleStore>().map(|store| &store.requests);
                next.filter(|_| requests.is_some_and(|requests| Rc::strong_count(&requests.pages) > 1))
            });
            let Some(wait) = next else { break };
            cx.background_executor().timer(wait).await;
        }
        done.set(true);
    });
    let requests = &mut cx.default_global::<TitleStore>().requests;
    (requests.task, requests.resting) = (Some(task), resting);
}

/// Une page s'ouvre : si plus rien n'était suivi, on regarde de nouveau (une demande a pu partir d'ailleurs).
pub(super) fn wake(cx: &mut App) {
    let store = cx.try_global::<TitleStore>();
    if store.is_some_and(|store| store.requests.task.is_some() && store.requests.resting.get()) {
        follow(cx);
    }
}

/// Les titres qui n'attendent plus : arrivés, ou retirés — leur état se redemande. PUR.
fn gone(before: &BTreeMap<String, MyTitle>, now: &BTreeMap<String, MyTitle>) -> Vec<String> {
    let now: BTreeSet<&String> = now.keys().collect();
    before.keys().filter(|key| !now.contains(key)).cloned().collect()
}

fn take(mine: BTreeMap<String, MyTitle>, cx: &mut App) {
    let known = cx.try_global::<TitleStore>().map(|store| &store.requests.mine);
    if known.map_or(mine.is_empty(), |known| *known == mine) {
        return;
    }
    let left = known.map(|known| gone(known, &mine)).unwrap_or_default();
    let requests = &mut cx.default_global::<TitleStore>().requests;
    for key in &left {
        requests.here.remove(key);
    }
    requests.mine = mine;
    store::told_everywhere(cx);
    if !left.is_empty() {
        store::relearn(left, cx);
    }
}

#[cfg(test)]
mod tests {
    use tentacle_client::{ExtBadge, TitleMediaType, TitlePageLink, TitleRequestMode, TitleRequestOffer};

    use super::*;

    fn title(key: &str, state: MyTitleState, percent: Option<f64>) -> MyTitle {
        MyTitle {
            key: key.into(),
            media_type: TitleMediaType::Movie,
            tmdb_id: 1,
            title: "x".into(),
            year: None,
            image_url: None,
            seasons: None,
            state,
            percent,
            eta_seconds: None,
        }
    }

    #[test]
    fn it_only_reads_again_while_something_is_awaited() {
        let waiting = title("movie:1", MyTitleState::Pending, None);
        let moving = title("movie:2", MyTitleState::Arriving, Some(42.0));
        assert_eq!(rhythm([]), None);
        assert_eq!(rhythm([&waiting]), Some(WAITING));
        assert_eq!(rhythm([&waiting, &moving]), Some(MOVING));
    }

    #[test]
    fn a_title_on_its_way_says_how_far_and_a_waiting_one_keeps_the_words_of_the_extension() {
        assert_eq!(moving(&title("movie:1", MyTitleState::Pending, None)), None);
        let arriving = moving(&title("movie:1", MyTitleState::Arriving, Some(42.9))).unwrap();
        assert!(
            arriving.label.contains(" · ") && arriving.label.contains("42"),
            "{arriving:?}"
        );
        let blocked = moving(&title("movie:1", MyTitleState::Blocked, None)).unwrap();
        assert_eq!(blocked.tone, ExtTone::Warning);
    }

    #[test]
    fn a_requested_title_keeps_its_page_and_its_summary() {
        let page = TitlePageLink {
            label: "Voir".into(),
            href: "/x?m=1".into(),
        };
        let known = TitleState {
            badge: None,
            request: Some(TitleRequestOffer {
                mode: TitleRequestMode::Direct,
                label: "Demander".into(),
                href: None,
            }),
            page: Some(page.clone()),
            overview: Some("Un résumé.".into()),
        };
        let told = TitleState {
            badge: Some(ExtBadge {
                label: "Demandé".into(),
                tone: ExtTone::Info,
            }),
            request: None,
            page: None,
            overview: None,
        };
        let state = after_request(told, Some(known));
        assert_eq!(
            (state.page, state.overview.as_deref()),
            (Some(page), Some("Un résumé."))
        );
        assert!(state.request.is_none() && state.badge.is_some());
    }

    #[test]
    fn a_title_that_left_the_queue_is_asked_about_again() {
        let list = |keys: &[&str]| -> BTreeMap<String, MyTitle> {
            keys.iter()
                .map(|key| ((*key).to_owned(), title(key, MyTitleState::Pending, None)))
                .collect()
        };
        assert_eq!(gone(&list(&["movie:1", "tv:2"]), &list(&["tv:2", "tv:3"])), ["movie:1"]);
    }
}
