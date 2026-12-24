use tentacle_client::{ViewAction, ViewActionTone, ViewDo, ViewTitleAct};
use tentacle_gpui_kit::Icon;

use super::{Tone, pressed_look};

fn toggle(act: ViewTitleAct, pressed: Option<bool>) -> ViewAction {
    ViewAction {
        id: "t".into(),
        label: "t".into(),
        icon: None,
        tone: ViewActionTone::Quiet,
        confirm: None,
        disabled: false,
        pressed,
        action: ViewDo::Title {
            act,
            title: "movie:1".into(),
        },
    }
}

#[test]
fn a_pressed_toggle_is_drawn_full() {
    let on = pressed_look(&toggle(ViewTitleAct::Watchlist, Some(true)), Icon::BookmarkSimple);
    assert!(matches!(on, Some((Icon::BookmarkSimpleFill, Tone::On(_)))));
    let liked = pressed_look(&toggle(ViewTitleAct::Like, Some(true)), Icon::Heart);
    assert!(matches!(liked, Some((Icon::HeartFill, Tone::On(_)))));
    // Éteinte ou inconnue : dessinée éteinte.
    assert!(pressed_look(&toggle(ViewTitleAct::Like, Some(false)), Icon::Heart).is_none());
    assert!(pressed_look(&toggle(ViewTitleAct::Watchlist, None), Icon::BookmarkSimple).is_none());
}
