//! La règle BALAYÉE sur une grille d'entrées : on n'y vérifie pas ce que `decide` fait
//! ligne à ligne, mais les PROPRIÉTÉS demandées par Damien, écrites sans lire son code
//! (modèle : `apps/desktop-cef/src/update/tests/invariant_tests.cpp`). Chaque propriété
//! garde son premier contre-exemple.

use std::collections::BTreeMap;

use super::super::manifest::Level;
use super::super::memory::LATER_SECONDS;
use super::super::rule::{ButtonAction, FeedReading, InstallChannel, Phase, Prompt, Verdict};
use super::super::version::Version;
use super::{Bench, KEY, NOW};

const REASONS: &[&str] = &[
    "other-channel",
    "stale-manifest",
    "store-not-serving",
    "up-to-date",
    "rolled-back",
    "no-asset",
    "mandatory-waiting",
    "critical",
    "below-min",
    "below-min-build",
    "important-snoozed",
    "preparing",
    "waiting-playback",
    "store-pending",
    "important",
    "normal-quiet",
    "normal-seen",
    "normal",
];
#[derive(Default)]
pub(super) struct Properties(pub BTreeMap<&'static str, (u64, String)>);

impl Properties {
    fn expect(&mut self, name: &'static str, holds: bool, case: &Bench, verdict: &Verdict) {
        let entry = self.0.entry(name).or_default();
        if !holds {
            if entry.0 == 0 {
                entry.1 = format!(
                    "actuelle {}+{} ({}) sur {:?}, flux {:?}, mémoire {:?}, réglage {}, appareil {:?} → {verdict:?}",
                    case.current,
                    case.current_build,
                    case.channel,
                    case.install,
                    case.feed,
                    case.memory,
                    case.quiet,
                    case.device
                );
            }
            entry.0 += 1;
        }
    }
}

fn with(case: &Bench, change: impl FnOnce(&mut Bench)) -> Verdict {
    let mut other = case.clone();
    change(&mut other);
    other.decide()
}

/// Ce que la demande dit, recalculé ici sans la règle.
struct Facts {
    /// Canal `dev` : la même version, à un build supérieur.
    rebuilt: bool,
    newer: bool,
    installable: bool,
    /// Canal `dev` : le build de l'app sous le plancher des builds de ce qu'elle reçoit (L-15).
    below_build: bool,
    mandatory_here: bool,
    self_replace: bool,
}

fn facts(case: &Bench) -> Facts {
    let FeedReading::Verified(m) = &case.feed else {
        unreachable!("la grille ne pose que des flux vérifiés")
    };
    let fresh = m.channel == case.channel && m.issued_at >= case.memory.last_issued_at;
    let on_store = matches!(case.install, InstallChannel::Store { .. });
    let dev = case.channel == "dev";
    let build = if dev && !on_store { m.build } else { 0 };
    let floor = match &case.install {
        _ if !dev => 0,
        InstallChannel::Store { store } => m.stores.get(store).map_or(0, |entry| entry.min_build),
        _ => m.min_build,
    };
    let below_build = case.current_build > 0 && case.current_build < floor;
    let builds_cured = !below_build || build >= floor;
    let target = match &case.install {
        InstallChannel::Store { store } => m.stores.get(store).map(|entry| entry.version.clone()),
        _ => Some(m.version.clone()),
    };
    let has_archive = on_store || m.assets.contains_key(KEY);
    let same = target.as_ref().is_some_and(|t| *t == case.current);
    let rebuilt = fresh && same && build > case.current_build;
    let newer = rebuilt || (fresh && target.as_ref().is_some_and(|t| *t > case.current));
    let name = |t: &Version| {
        if build > 0 {
            format!("{t}+{build}")
        } else {
            t.to_string()
        }
    };
    let bad = target
        .as_ref()
        .is_some_and(|t| case.memory.bad_versions.contains(&name(t)));
    let below = m.min_version.as_ref().is_some_and(|floor| case.current < *floor);
    let versions_cured = target.as_ref().is_some_and(|t| {
        rebuilt
            || m.min_version.as_ref().is_none_or(|floor| !below || t >= floor)
                && (m.level != Level::Mandatory || *t >= m.version)
    });
    let cured = builds_cured && versions_cured;
    let required = below_build || (!rebuilt && (below || m.level == Level::Mandatory));
    Facts {
        rebuilt,
        newer,
        installable: newer && !bad && has_archive,
        below_build,
        mandatory_here: newer && !bad && has_archive && required && cured,
        self_replace: case.install == InstallChannel::SelfReplace,
    }
}

pub(super) fn check(case: &Bench, props: &mut Properties) {
    let d = case.decide();
    let f = facts(case);
    let mut expect = |name, holds| props.expect(name, holds, case, &d);
    let failing = case.device.phase == Phase::Failed || case.device.retrying;

    expect("code de raison connu", REASONS.contains(&d.reason));
    expect(
        "rien sans version plus récente",
        f.newer || (d.prompt == Prompt::None && !d.prepare && !d.available),
    );
    expect(
        "jamais une sortie plus ancienne ni égale",
        d.target.as_ref().is_none_or(|t| *t > case.current || f.rebuilt),
    );
    expect(
        "un build de plus n'est qu'une normale, hors du plancher des builds",
        !(f.rebuilt && d.available) || f.below_build || (d.level == Level::Normal && d.prompt <= Prompt::Propose),
    );
    expect(
        "le nom d'une sortie ne porte un build que sur le canal dev",
        !d.release.contains('+') || (case.channel == "dev" && !matches!(case.install, InstallChannel::Store { .. })),
    );
    // Hors du canal dev, aucun numéro de build ne change quoi que ce soit.
    let other_builds = with(case, |c| {
        c.current_build = c.current_build.wrapping_add(7) % 11;
        if let FeedReading::Verified(m) = &mut c.feed {
            m.build = (m.build + 5) % 13;
        }
    });
    expect(
        "hors du canal dev, le build n'est pas lu",
        case.channel == "dev" || other_builds == d,
    );
    expect(
        "seule une obligatoire installable bloque",
        d.prompt != Prompt::Block || f.mandatory_here,
    );
    expect(
        "un écran plein dit toujours « obligatoire »",
        d.prompt != Prompt::Block || d.level == Level::Mandatory,
    );
    expect(
        "jamais de blocage après un échec (hors boutique)",
        !(f.self_replace && failing) || d.prompt != Prompt::Block,
    );
    expect(
        "une obligatoire installable n'est jamais muette",
        !f.mandatory_here || d.prompt >= Prompt::Insist,
    );
    expect(
        "une obligatoire installable ne se remet pas à plus tard",
        !f.mandatory_here || !d.can_postpone,
    );
    expect(
        "obligatoire hors boutique, sans échec → écran plein",
        !(f.mandatory_here && !failing) || d.prompt == Prompt::Block,
    );
    expect(
        "une normale ne fait jamais plus que proposer",
        d.level != Level::Normal || d.prompt <= Prompt::Propose,
    );
    expect(
        "une importante ne bloque jamais",
        d.level != Level::Important || d.prompt <= Prompt::Insist,
    );
    expect(
        "« Plus tard » seulement sur un avis affiché",
        !d.can_postpone || matches!(d.prompt, Prompt::Propose | Prompt::Insist),
    );
    expect(
        "on ne prépare que ce que l'app sait poser",
        !d.prepare || (f.self_replace && f.installable),
    );
    expect(
        "on ne pose à la fermeture que ce qu'on prépare",
        !d.install_on_quit || d.prepare,
    );
    expect(
        "un avis a toujours un bouton",
        d.prompt == Prompt::None || d.action != ButtonAction::None,
    );
    let button = match (&case.install, d.reason) {
        (_, "no-asset") => ButtonAction::Explain,
        (InstallChannel::SelfReplace, _) => ButtonAction::Install,
        (InstallChannel::Store { .. }, _) => ButtonAction::OpenStore,
        _ => ButtonAction::Explain,
    };
    expect(
        "le bouton est celui du canal",
        d.action == ButtonAction::None || d.action == button,
    );
    // 05/12 : l'avis n'attend plus la copie prête — il paraît dès que la mise à jour est connue,
    // et DIT qu'elle se prépare.
    expect(
        "hors boutique, un avis avant la copie prête dit qu'elle se prépare",
        !(f.self_replace
            && matches!(d.prompt, Prompt::Propose | Prompt::Insist)
            && !matches!(
                d.reason,
                "no-asset" | "mandatory-waiting" | "critical" | "below-min" | "below-min-build"
            ))
            || matches!(case.device.phase, Phase::Ready | Phase::Applying)
            || d.reason == "preparing",
    );
    expect(
        "une lecture retient l'avis, même pendant la préparation",
        !(case.device.playing && d.reason == "preparing"),
    );

    // Le réglage « Ne plus m'informer » ne tait QUE les normales.
    let quiet = with(case, |c| c.quiet = true);
    let loud = with(case, |c| c.quiet = false);
    expect(
        "le réglage ne change rien hors d'une normale",
        loud.level == Level::Normal || (quiet.prompt == loud.prompt && quiet.level == loud.level),
    );
    expect(
        "réglage allumé : aucune normale annoncée",
        quiet.level != Level::Normal || quiet.prompt == Prompt::None,
    );
    expect(
        "le réglage ne cache pas qu'une version existe",
        quiet.available == loud.available && quiet.target == loud.target,
    );

    // Une lecture retient les avis, jamais l'écran plein.
    let playing = with(case, |c| c.device.playing = true);
    let idle = with(case, |c| c.device.playing = false);
    expect(
        "une lecture ne lève pas l'écran plein",
        (idle.prompt == Prompt::Block) == (playing.prompt == Prompt::Block),
    );
    expect(
        "aucun avis pendant une lecture",
        matches!(playing.prompt, Prompt::None | Prompt::Block) || playing.reason == "mandatory-waiting",
    );

    // La mémoire de l'appareil ne change rien à un écran plein.
    let blank = with(case, |c| {
        c.memory.seen_normal.clear();
        c.memory.snoozed_key.clear();
    });
    expect(
        "ni « Plus tard » ni « déjà vue » ne changent un écran plein",
        (blank.prompt == Prompt::Block) == (d.prompt == Prompt::Block),
    );

    // « Plus tard » : silence jusqu'à l'échéance pour une importante, pour de bon pour une normale.
    if d.can_postpone {
        let later = with(case, |c| {
            if d.level == Level::Normal {
                c.memory.seen_normal.clone_from(&d.key);
            } else {
                c.memory.snoozed_key.clone_from(&d.key);
                c.memory.snoozed_until = NOW + LATER_SECONDS;
            }
        });
        expect("« Plus tard » fait taire l'avis", later.prompt == Prompt::None);
        expect(
            "« Plus tard » n'empêche pas la pose à la fermeture",
            later.install_on_quit == d.install_on_quit,
        );
        if d.level != Level::Normal {
            let tomorrow = with(case, |c| {
                c.memory.snoozed_key.clone_from(&d.key);
                c.memory.snoozed_until = NOW + LATER_SECONDS;
                c.now = NOW + LATER_SECONDS;
            });
            expect("une importante revient le lendemain", tomorrow.prompt == d.prompt);
        }
    }
}
