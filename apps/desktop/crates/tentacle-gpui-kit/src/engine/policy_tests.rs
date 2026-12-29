use tentacle_client::FreshnessSubject as Subject;

use super::*;

fn view(name: &'static str, about: &[Subject], titles: bool) -> FreshnessView {
    FreshnessView {
        name,
        fresh_ms: 30_000,
        about: about.to_vec(),
        titles,
    }
}

fn installed(views: Vec<FreshnessView>) {
    VIEWS.set(views.into_iter().map(|view| (view.name, view)).collect());
}

fn age_of(key: &QueryKey) -> Duration {
    cache::read::<u8>(key).expect("gardée").1
}

#[test]
fn a_change_ages_what_speaks_of_it_and_the_answer_still_shows() {
    installed(vec![
        view("tests.resume", &[Subject::Resume], false),
        view("tests.latest", &[Subject::Latest], false),
        view("tests.fiche", &[], true),
    ]);
    let [resume, latest, fiche] = ["tests.resume", "tests.latest", "tests.fiche"].map(|name| QueryKey::new(name, &()));
    for key in [&resume, &latest, &fiche] {
        cache::keep(key, 1u8);
    }
    apply(&FreshnessEvent::Stale {
        about: vec![Subject::Resume],
        titles: None,
        names: None,
        here: false,
    });
    assert_eq!(age_of(&resume), Duration::MAX, "montrée, puis relue");
    assert!(age_of(&latest) < ORDINARY && age_of(&fiche) < ORDINARY);
    apply(&FreshnessEvent::Stale {
        about: Vec::new(),
        titles: Some(Vec::new()),
        names: None,
        here: false,
    });
    assert_eq!(age_of(&fiche), Duration::MAX);
    // Relue, elle vaut de nouveau sa durée.
    cache::keep(&resume, 2u8);
    assert!(age_of(&resume) < ORDINARY);
}

#[test]
fn the_same_answer_may_be_read_under_two_views() {
    let row = QueryKey::new("home.row", &"resume");
    let elsewhere = row.clone().read_as("reco.time.row");
    assert_eq!(row, elsewhere, "la même réponse au cache");
    cache::keep(&row, 7u8);
    assert_eq!(cache::recall::<u8>(&elsewhere), Some(7));
    assert_eq!((row.view(), elsewhere.view()), ("home.row", "reco.time.row"));
}

#[test]
fn a_right_that_changed_forgets_everything() {
    installed(vec![view("tests.kept", &[], false)]);
    let key = QueryKey::new("tests.kept", &());
    cache::write(&key, 1_u8);
    apply(&FreshnessEvent::Rights);
    assert!(cache::read::<u8>(&key).is_none());
}
