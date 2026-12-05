//! La règle, cas par cas : chaque niveau, chaque canal, chaque « jamais de blocage ».

use super::super::manifest::Level;
use super::super::memory::LATER_SECONDS;
use super::super::rule::{ButtonAction, FeedReading, InstallChannel, Phase, Prompt, resume_route};
use super::{Bench, NOW, manifest, served, store, v};

#[test]
fn a_normal_update_is_proposed_as_soon_as_known_and_once_per_version() {
    let bench = Bench::new("1.50.0", manifest("1.50.1", Level::Normal));
    // En préparation : l'avis paraît DÉJÀ et le dit (05/12 : il venait trop tard) ; la copie se
    // prépare et se posera à la fermeture.
    let preparing = bench.decide();
    assert_eq!((preparing.prompt, preparing.reason), (Prompt::Propose, "preparing"));
    assert!(preparing.prepare && preparing.install_on_quit && preparing.available);
    let ready = bench.clone().ready();
    let shown = ready.decide();
    assert_eq!((shown.prompt, shown.level), (Prompt::Propose, Level::Normal));
    assert_eq!((shown.action, shown.can_postpone), (ButtonAction::Install, true));
    // « Plus tard » : vue, plus jamais annoncée — elle se pose quand même à la fermeture.
    let mut seen = ready.clone();
    seen.memory.seen_normal = shown.key.clone();
    let quiet = seen.decide();
    assert_eq!((quiet.prompt, quiet.reason), (Prompt::None, "normal-seen"));
    assert!(quiet.install_on_quit);
    // La normale suivante parle de nouveau.
    seen.feed = FeedReading::Verified(Box::new(manifest("1.50.2", Level::Normal)));
    assert_eq!(seen.decide().prompt, Prompt::Propose);
}

#[test]
fn the_setting_silences_normal_updates_only() {
    let mut normal = Bench::new("1.50.0", manifest("1.50.1", Level::Normal)).ready();
    normal.quiet = true;
    let silenced = normal.decide();
    assert_eq!((silenced.prompt, silenced.reason), (Prompt::None, "normal-quiet"));
    // Trouvable à la main (Réglages › À propos), et posée à la fermeture.
    assert!(silenced.available && silenced.install_on_quit);
    let mut important = Bench::new("1.50.0", manifest("1.51.0", Level::Important)).ready();
    important.quiet = true;
    assert_eq!(important.decide().prompt, Prompt::Insist);
    let mut mandatory = Bench::new("1.50.0", manifest("1.51.0", Level::Mandatory));
    mandatory.quiet = true;
    assert_eq!(mandatory.decide().prompt, Prompt::Block);
}

#[test]
fn an_important_update_insists_and_later_means_tomorrow() {
    let bench = Bench::new("1.50.0", manifest("1.51.0", Level::Important)).ready();
    let verdict = bench.decide();
    assert_eq!((verdict.prompt, verdict.level), (Prompt::Insist, Level::Important));
    assert!(verdict.can_postpone);
    let mut later = bench.clone();
    later.memory.snoozed_key = verdict.key.clone();
    later.memory.snoozed_until = NOW + LATER_SECONDS;
    assert_eq!(later.decide().reason, "important-snoozed");
    later.now = NOW + LATER_SECONDS;
    assert_eq!(later.decide().prompt, Prompt::Insist, "le rappel revient à l'échéance");
    // Une normale qui TRAVERSE une importante jamais reçue insiste aussi.
    let mut crossing = manifest("1.51.2", Level::Normal);
    crossing.major_since = Some(v("1.51.0"));
    let crossed = Bench::new("1.50.0", crossing.clone()).ready().decide();
    assert_eq!((crossed.prompt, crossed.key.as_str()), (Prompt::Insist, "1.51.0"));
    // Déjà passée : une simple normale.
    assert_eq!(Bench::new("1.51.0", crossing).ready().decide().prompt, Prompt::Propose);
}

#[test]
fn a_mandatory_update_blocks_whatever_the_device_remembers() {
    let critical = Bench::new("1.50.0", manifest("1.50.1", Level::Mandatory));
    let verdict = critical.decide();
    assert_eq!((verdict.prompt, verdict.reason), (Prompt::Block, "critical"));
    assert!(!verdict.can_postpone && verdict.prepare);
    // Sous le plancher : obligatoire, même si la version n'est que normale.
    let mut floor = manifest("1.52.0", Level::Normal);
    floor.min_version = Some(v("1.51.0"));
    let below = Bench::new("1.50.0", floor.clone());
    assert_eq!(below.decide().reason, "below-min");
    assert_eq!(Bench::new("1.51.0", floor).ready().decide().prompt, Prompt::Propose);
    // Ni « Plus tard », ni le réglage, ni une lecture ne la lèvent.
    let mut stubborn = below.clone();
    stubborn.memory.snoozed_key = "1.52.0".to_owned();
    stubborn.memory.snoozed_until = NOW + 10;
    stubborn.memory.seen_normal = "1.52.0".to_owned();
    stubborn.quiet = true;
    stubborn.device.playing = true;
    assert_eq!(stubborn.decide().prompt, Prompt::Block);
}

#[test]
fn nothing_ever_blocks_without_a_trusted_and_installable_update() {
    let blocking = manifest("1.51.0", Level::Mandatory);
    let bench = Bench::new("1.50.0", blocking.clone());
    for (feed, reason) in [
        (FeedReading::NotChecked, "not-checked"),
        (FeedReading::Unreachable, "offline"),
        (FeedReading::Refused("bad_signature"), "feed-refused"),
    ] {
        let mut offline = bench.clone();
        offline.feed = feed;
        let verdict = offline.decide();
        assert_eq!(
            (verdict.prompt, verdict.reason, verdict.available),
            (Prompt::None, reason, false)
        );
    }
    // Rejoué (plus ancien que le dernier accepté), ou d'un autre canal.
    let mut replayed = bench.clone();
    replayed.memory.last_issued_at = 101;
    assert_eq!(replayed.decide().reason, "stale-manifest");
    let mut beta = blocking.clone();
    beta.channel = "beta".to_owned();
    assert_eq!(Bench::new("1.50.0", beta).decide().reason, "other-channel");
    // Revenue en arrière sur cet appareil : plus jamais.
    let mut bad = bench.clone();
    bad.memory.bad_versions = vec!["1.51.0".to_owned()];
    assert_eq!(
        (bad.decide().prompt, bad.decide().reason),
        (Prompt::None, "rolled-back")
    );
    // Sans archive pour cet appareil : dite, sans bloquer, « Plus tard » possible.
    let mut bare = blocking.clone();
    bare.assets.clear();
    let told = Bench::new("1.50.0", bare).decide();
    assert_eq!(
        (told.prompt, told.action, told.reason),
        (Prompt::Insist, ButtonAction::Explain, "no-asset")
    );
    assert!(told.can_postpone && !told.prepare);
    // Un échec (réseau, archive refusée) : on prévient sans bloquer jusqu'à ce qu'elle soit prête.
    let mut failed = bench.clone();
    failed.device.phase = Phase::Failed;
    failed.device.retrying = true;
    assert_eq!(
        (failed.decide().prompt, failed.decide().reason),
        (Prompt::Insist, "mandatory-waiting")
    );
    failed.device.phase = Phase::Downloading;
    assert_eq!(
        failed.decide().prompt,
        Prompt::Insist,
        "un nouvel essai ne rebloque pas"
    );
    failed.device.phase = Phase::Ready;
    failed.device.retrying = false;
    assert_eq!(failed.decide().prompt, Prompt::Block);
    // Déjà à jour, ou plus récente que le flux.
    assert_eq!(Bench::new("1.51.0", blocking.clone()).decide().reason, "up-to-date");
    assert_eq!(Bench::new("1.52.0", blocking).decide().prompt, Prompt::None);
}

#[test]
fn a_store_only_blocks_once_it_serves_a_version_that_cures() {
    let mut blocking = manifest("1.51.0", Level::Normal);
    blocking.min_version = Some(v("1.51.0"));
    let mac = || store("mac-app-store");
    // En examen : la boutique n'a pas d'entrée — rien, surtout pas un blocage.
    let waiting = Bench::new("1.50.0", blocking.clone()).on(mac()).decide();
    assert_eq!((waiting.prompt, waiting.reason), (Prompt::None, "store-not-serving"));
    // La boutique sert une version qui ne lève pas le plancher : on insiste, sans bloquer.
    let behind = Bench::new("1.50.0", served(blocking.clone(), "mac-app-store", "1.50.5"))
        .on(mac())
        .decide();
    assert_eq!((behind.prompt, behind.reason), (Prompt::Insist, "store-pending"));
    assert_eq!(behind.target, Some(v("1.50.5")));
    // Elle sert la version : l'écran plein, et le bouton ouvre la fiche.
    let live = Bench::new("1.50.0", served(blocking.clone(), "mac-app-store", "1.51.0"))
        .on(mac())
        .decide();
    assert_eq!((live.prompt, live.action), (Prompt::Block, ButtonAction::OpenStore));
    assert!(!live.prepare && !live.install_on_quit, "une boutique ne se prépare pas");
    // L'entrée d'une AUTRE boutique ne compte pas ; une entrée déjà installée non plus.
    let other = served(blocking.clone(), "microsoft-store", "1.51.0");
    assert_eq!(Bench::new("1.50.0", other).on(mac()).decide().prompt, Prompt::None);
    let same = served(blocking, "mac-app-store", "1.50.0");
    assert_eq!(
        Bench::new("1.50.0", same).on(mac()).decide().reason,
        "store-not-serving"
    );
    // Une normale servie par la boutique : proposée tout de suite (rien à préparer).
    let normal = served(manifest("1.50.1", Level::Normal), "mac-app-store", "1.50.1");
    assert_eq!(Bench::new("1.50.0", normal).on(mac()).decide().prompt, Prompt::Propose);
}

#[test]
fn a_package_or_a_protected_folder_is_told_how() {
    let package = InstallChannel::PackageManager {
        format: "deb".to_owned(),
    };
    let manual = InstallChannel::Manual {
        why: "not-writable".to_owned(),
    };
    for install in [package, manual] {
        let normal = Bench::new("1.50.0", manifest("1.50.1", Level::Normal))
            .on(install.clone())
            .decide();
        assert_eq!((normal.prompt, normal.action), (Prompt::Propose, ButtonAction::Explain));
        assert!(!normal.prepare && !normal.install_on_quit);
        let mandatory = Bench::new("1.50.0", manifest("1.51.0", Level::Mandatory))
            .on(install)
            .decide();
        assert_eq!(
            (mandatory.prompt, mandatory.action),
            (Prompt::Block, ButtonAction::Explain)
        );
    }
}

#[test]
fn notices_wait_for_the_end_of_a_playback_but_the_full_screen_does_not() {
    for level in [Level::Normal, Level::Important] {
        let mut bench = Bench::new("1.50.0", manifest("1.51.0", level)).ready();
        bench.device.playing = true;
        assert_eq!(
            (bench.decide().prompt, bench.decide().reason),
            (Prompt::None, "waiting-playback")
        );
    }
    let mut mandatory = Bench::new("1.50.0", manifest("1.51.0", Level::Mandatory));
    mandatory.device.playing = true;
    assert_eq!(mandatory.decide().prompt, Prompt::Block);
}

#[test]
fn the_relaunch_reopens_the_screen_but_never_a_playback() {
    assert_eq!(resume_route("/library/abc?sort=name"), Some("/library/abc?sort=name"));
    for refused in [
        "/",
        "",
        "/watch/42",
        "/watch",
        "/watch?id=1",
        "//evil",
        "https://evil/x",
        "/a\nb",
        "x",
    ] {
        assert_eq!(resume_route(refused), None, "{refused}");
    }
    assert_eq!(resume_route(&format!("/{}", "a".repeat(600))), None);
}
