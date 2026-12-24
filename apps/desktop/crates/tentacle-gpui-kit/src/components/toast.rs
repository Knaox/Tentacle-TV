//! LA CONFIRMATION (`toast`) : une phrase brève, qui part seule. Un avis comme les autres (`notice`), sans signe ;
//! un geste qui a échoué porte le sien.
//!
//! ```ignore
//! toast::show(cx, t!("common:saved"));
//! toast::failed(cx, t!("common:error"));
//! ```
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Global, SharedString, Window};

use crate::Icon;
use crate::notice::{self, Notice, Stage, Weight};

/// Le temps qu'une confirmation reste à l'écran.
const SHOWN: Duration = Duration::from_millis(4000);
/// Avec une action, plus longtemps (`ACTION_DURATION_MS`).
const SHOWN_WITH_ACTION: Duration = Duration::from_millis(7000);
/// Pas plus de trois à la fois : la plus ancienne cède.
const MAX: usize = 3;

/// Le geste d'une confirmation (« Ouvrir », « Annuler ») : son libellé et ce qu'il fait.
type Action = (SharedString, Rc<dyn Fn(&mut App)>);

struct Toast {
    serial: usize,
    text: SharedString,
    weight: Weight,
    action: Option<Action>,
}

#[derive(Default)]
struct Toasts {
    shown: Vec<Toast>,
    count: usize,
}

impl Global for Toasts {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(Toasts::default());
    notice::source(cx, said);
}

/// Montre une confirmation (texte déjà traduit) ; elle part au bout de 4 s.
pub fn show(cx: &mut App, text: impl Into<SharedString>) {
    push(cx, text.into(), Weight::Brief, None);
}

/// Un geste a échoué : la même, avec son signe.
pub fn failed(cx: &mut App, text: impl Into<SharedString>) {
    push(cx, text.into(), Weight::Failed, None);
}

/// Une confirmation avec un GESTE (« Annuler ») ; un clic le joue et la ferme. Elle reste 7 s.
pub fn show_with_action(
    cx: &mut App,
    text: impl Into<SharedString>,
    label: impl Into<SharedString>,
    on_action: impl Fn(&mut App) + 'static,
) {
    push(cx, text.into(), Weight::Brief, Some((label.into(), Rc::new(on_action))));
}

fn dismiss(cx: &mut App, serial: usize) {
    cx.global_mut::<Toasts>().shown.retain(|toast| toast.serial != serial);
    notice::changed(cx);
}

fn push(cx: &mut App, text: SharedString, weight: Weight, action: Option<Action>) {
    let shown = if action.is_some() { SHOWN_WITH_ACTION } else { SHOWN };
    let toasts = cx.global_mut::<Toasts>();
    toasts.count += 1;
    let serial = toasts.count;
    // La même phrase, redite : la nouvelle prend la place de l'ancienne, et son temps repart.
    toasts.shown.retain(|toast| toast.text != text);
    toasts.shown.push(Toast {
        serial,
        text,
        weight,
        action,
    });
    if toasts.shown.len() > MAX {
        toasts.shown.remove(0);
    }
    notice::changed(cx);
    cx.spawn(async move |cx| {
        cx.background_executor().timer(shown).await;
        cx.update(|cx| dismiss(cx, serial));
    })
    .detach();
}

fn said(_: Stage, _: &mut Window, cx: &mut App) -> Vec<Notice> {
    let toasts = &cx.global::<Toasts>().shown;
    let one = |toast: &Toast| {
        // La clé suit les mots : redite, la confirmation reste où elle est au lieu de repartir et revenir.
        let notice = Notice::new(format!("toast-{}", toast.text), toast.weight, Icon::WarningCircle);
        let notice = notice.title(toast.text.clone());
        match toast.action.clone() {
            None => notice,
            Some((label, on_action)) => {
                let serial = toast.serial;
                notice.primary(label, move |_, cx| {
                    on_action(cx);
                    dismiss(cx, serial);
                })
            }
        }
    };
    toasts.iter().map(one).collect()
}
