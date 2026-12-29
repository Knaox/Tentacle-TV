//! « Qui coupe, qui reprend », cas par cas : ce que Damien vit sur son téléphone.

use serde_json::json;

use super::{AppPlace, SoundFact, SoundVerdict, SoundWatch};

const FRONT: AppPlace = AppPlace {
    in_front: true,
    locked: false,
    shared_screen: false,
};
const BEHIND: AppPlace = AppPlace {
    in_front: false,
    locked: false,
    shared_screen: false,
};
const LOCKED: AppPlace = AppPlace {
    in_front: false,
    locked: true,
    shared_screen: false,
};
const BESIDE: AppPlace = AppPlace {
    in_front: true,
    locked: false,
    shared_screen: true,
};
const BACK: SoundFact = SoundFact::Back { may_resume: true };

fn cut(place: Option<AppPlace>) -> SoundFact {
    SoundFact::Cut {
        for_good: false,
        late: false,
        place,
    }
}

/// On joue, le système coupe, puis rend le son.
fn cut_then_back(fact: SoundFact) -> SoundVerdict {
    let mut watch = SoundWatch::default();
    assert_eq!(watch.hear(true, fact), SoundVerdict::Pause);
    watch.hear(false, BACK)
}

#[test]
fn a_call_gives_the_sound_back() {
    assert_eq!(
        cut_then_back(cut(Some(FRONT))),
        SoundVerdict::Resume,
        "iPhone, app devant"
    );
    assert_eq!(
        cut_then_back(cut(Some(LOCKED))),
        SoundVerdict::Resume,
        "iPhone verrouillé"
    );
    assert_eq!(cut_then_back(cut(None)), SoundVerdict::Resume, "Android");
}

#[test]
fn another_app_waits_for_play() {
    assert_eq!(
        cut_then_back(cut(Some(BEHIND))),
        SoundVerdict::Nothing,
        "iPhone, on est dans Instagram"
    );
    assert_eq!(
        cut_then_back(cut(Some(BESIDE))),
        SoundVerdict::Nothing,
        "iPad, elle est à côté"
    );
    let mut android = SoundWatch::default();
    android.hear(true, cut(None));
    assert_eq!(android.hear(false, SoundFact::OtherMedia), SoundVerdict::Nothing);
    assert_eq!(
        android.hear(false, BACK),
        SoundVerdict::Nothing,
        "Android, une vidéo a sonné"
    );
}

#[test]
fn what_is_taken_for_good_or_told_late_does_not_come_back() {
    let for_good = SoundFact::Cut {
        for_good: true,
        late: false,
        place: None,
    };
    let late = SoundFact::Cut {
        for_good: false,
        late: true,
        place: Some(FRONT),
    };
    assert_eq!(cut_then_back(for_good), SoundVerdict::Nothing);
    assert_eq!(cut_then_back(late), SoundVerdict::Nothing);
}

#[test]
fn paused_before_the_call_stays_paused() {
    let mut watch = SoundWatch::default();
    assert_eq!(watch.hear(false, cut(None)), SoundVerdict::Nothing);
    assert_eq!(watch.hear(false, BACK), SoundVerdict::Nothing);
}

#[test]
fn a_gesture_during_the_call_wins() {
    let mut watch = SoundWatch::default();
    watch.hear(true, cut(None));
    watch.forget();
    assert_eq!(watch.hear(false, BACK), SoundVerdict::Nothing);
}

#[test]
fn the_system_does_not_offer_it() {
    let mut watch = SoundWatch::default();
    watch.hear(true, cut(Some(FRONT)));
    assert_eq!(
        watch.hear(false, SoundFact::Back { may_resume: false }),
        SoundVerdict::Nothing
    );
    assert_eq!(
        watch.hear(false, BACK),
        SoundVerdict::Nothing,
        "une fin ne vaut qu'une fois"
    );
}

#[test]
fn an_alarm_during_a_call_still_owes_the_sound() {
    let mut watch = SoundWatch::default();
    watch.hear(true, cut(None));
    assert_eq!(watch.hear(false, cut(None)), SoundVerdict::Nothing);
    assert_eq!(watch.hear(false, BACK), SoundVerdict::Resume);
}

#[test]
fn unplugged_headphones_never_restart_alone() {
    let mut watch = SoundWatch::default();
    assert_eq!(watch.hear(true, SoundFact::OutputLost), SoundVerdict::Pause);
    assert_eq!(watch.hear(false, BACK), SoundVerdict::Nothing);
    watch.hear(true, cut(None));
    watch.hear(false, SoundFact::OutputLost);
    assert_eq!(
        watch.hear(false, BACK),
        SoundVerdict::Nothing,
        "débranché pendant l'appel"
    );
}

/// Ce que le natif écrit : ces mots traversent, ils ne se renomment pas.
#[test]
fn the_words_the_native_side_writes() {
    let read = |value| serde_json::from_value::<SoundFact>(value).expect("un fait du natif");
    assert_eq!(read(json!({ "fact": "cut" })), cut(None));
    assert_eq!(
        read(json!({ "fact": "cut", "place": { "inFront": true, "locked": false, "sharedScreen": false } })),
        cut(Some(FRONT))
    );
    assert_eq!(read(json!({ "fact": "otherMedia" })), SoundFact::OtherMedia);
    assert_eq!(read(json!({ "fact": "back", "mayResume": true })), BACK);
    assert_eq!(read(json!({ "fact": "outputLost" })), SoundFact::OutputLost);
}
