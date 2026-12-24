//! L'INVITATION (`AffinityPill.tsx`) : une affinité tourne dans la salle et je n'y participe pas — « Participer ».
//! Un avis parmi les autres (`kit::notice`). Jamais sur une page de lecture, jamais par-dessus la modale (le moteur
//! le décide) ; masquable pour la séance.
use gpui::{App, Entity};
use tentacle_client::WtAffinityIntent;
use tentacle_gpui_kit::notice::{self, Notice, Stage, Weight};
use tentacle_gpui_kit::{Icon, route, t};

use super::{Affinity, said};

fn invitation(affinity: &Entity<Affinity>, stage: Stage, cx: &App) -> Option<Notice> {
    if stage == Stage::Film || crate::wt::before_the_app(&route::current(cx).path) {
        return None;
    }
    let view = affinity.read(cx).view()?;
    let pill = view.pill.as_ref()?;
    let starter = (view.members.iter())
        .find(|member| member.user_id == pill.started_by)
        .map(|member| member.name.clone())
        .unwrap_or_default();
    let ask = |intent: WtAffinityIntent| {
        let affinity = affinity.clone();
        move |cx: &mut App| affinity.update(cx, |affinity, cx| affinity.ask(intent.clone(), cx))
    };
    let (join, dismiss) = (
        ask(WtAffinityIntent::Open { view: None }),
        ask(WtAffinityIntent::PillDismiss),
    );
    let key = format!("affinity-{}", pill.session_id);
    let notice = Notice::new(key, Weight::Info, Icon::HandHeartFill)
        .title(t!(
            "watchTogether:affinityPillInvite",
            name = starter,
            kind = said::kind_label(pill.kind)
        ))
        .primary(t!("watchTogether:affinityJoin"), move |_, cx| join(cx))
        .close(move |_, cx| dismiss(cx));
    Some(notice)
}

/// Pose la source ; elle suit l'affinité.
pub(super) fn install(affinity: Entity<Affinity>, cx: &mut App) {
    cx.observe(&affinity, |_, cx| notice::changed(cx)).detach();
    notice::source(cx, move |stage, _, cx| {
        invitation(&affinity, stage, cx).into_iter().collect()
    });
}
