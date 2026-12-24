//! D-48 : une image en échec n'est jamais perdue pour la séance — elle se réessaie tant qu'elle sert,
//! et une image en échec qui ne sert plus est oubliée (redemandée, elle repart de zéro).
use std::time::{Duration, Instant};

use gpui::{AppContext, TestAppContext};
use smallvec::SmallVec;

use super::{Entry, ImagePipeline, LATE_RETRY, RETRY_DELAYS, Slot};

fn failed(failures: usize, owner: u64, tour: u64) -> Entry {
    Entry {
        slot: Slot::Failed {
            at: Instant::now(),
            wake: false,
            settled: false,
        },
        uses: SmallVec::from_buf_and_len([(owner, tour), (0, 0)], 1),
        used_at: Instant::now(),
        seq: 1,
        loaded_at: None,
        fade: true,
        painted: false,
        ghost: false,
        failures,
        shown: None,
        waiting: Default::default(),
        ticket: Default::default(),
        task: None,
    }
}

/// La même entrée, que plus personne n'a demandée depuis le délai d'oubli d'un échec.
fn long_unused(mut entry: Entry) -> Entry {
    let age = super::super::eviction::FAILED_FORGET_AFTER + Duration::from_secs(1);
    entry.used_at = Instant::now().checked_sub(age).expect("une horloge de plus de 6 s");
    entry
}

/// S1205 : une vue redessinée SEULE (hôte 0) demande une image qui échoue ; l'échec la réveille, et à l'image
/// suivante l'entrée « ne sert plus » — oubliée dans l'instant, elle était redemandée sans délai, à chaque image
/// dessinée (des milliers de demandes, puis le 429 du serveur). Elle garde maintenant son délai de réessai.
#[gpui::test]
fn un_echec_tout_juste_demande_n_est_pas_oublie_a_l_image_suivante(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            pipeline.tour = 10;
            // Hors page, demandée il y a trois images : plus « en service ».
            pipeline.entries.insert(1, failed(1, 0, 7));
            pipeline.purge_stale(cx);
            assert!(pipeline.entries.contains_key(&1), "l'échec reste");
            let wait = pipeline.retry_wait(1).expect("son réessai est prévu");
            assert!(
                wait > Duration::from_secs(1),
                "pas de nouvel essai dans l'instant : {wait:?}"
            );
            // Plus personne ne la demande : elle est oubliée, comme avant.
            let entry = pipeline.entries.remove(&1).expect("gardée");
            pipeline.entries.insert(1, long_unused(entry));
            pipeline.purge_stale(cx);
            assert!(!pipeline.entries.contains_key(&1));
        });
    });
}

#[gpui::test]
fn un_echec_se_reessaie_toujours_tant_que_l_image_sert(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    pipeline.update(cx, |pipeline, _| {
        for (failures, delay) in [
            (1, RETRY_DELAYS[0]),
            (3, RETRY_DELAYS[2]),
            (4, LATE_RETRY),
            (40, LATE_RETRY),
        ] {
            pipeline.entries.insert(failures as u64, failed(failures, 0, 0));
            let wait = pipeline
                .retry_wait(failures as u64)
                .expect("un nouvel essai est toujours prévu");
            assert!(
                wait <= delay && wait + Duration::from_secs(1) >= delay,
                "{failures} échecs : {wait:?}"
            );
        }
    });
}

#[gpui::test]
fn un_echec_qui_ne_sert_plus_est_oublie(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            pipeline.tour = 10;
            // Hôte 7 : une page quittée (plus dans `owner_tours`) ; hôte 8 : la page affichée.
            pipeline.owner_tours.insert(8, (10, None));
            pipeline.entries.insert(1, long_unused(failed(3, 7, 4)));
            pipeline.entries.insert(2, long_unused(failed(3, 8, 10)));
            pipeline.purge_stale(cx);
            assert!(
                !pipeline.entries.contains_key(&1),
                "la page quittée : l'échec est oublié"
            );
            assert!(
                pipeline.entries.contains_key(&2),
                "la page affichée : l'échec reste (il se réessaie)"
            );
        });
    });
}

/// E-2 : un corps que le décodeur ne sait pas lire (SVG, page d'erreur…) ne se réessaie pas tant que
/// l'image sert — le même serveur rendrait le même corps, et chaque essai redisait l'erreur au journal ;
/// la page quittée puis rouverte lui redonne UN essai (l'échec qui ne sert plus est oublié).
#[gpui::test]
fn un_format_illisible_ne_se_reessaie_pas_tant_qu_il_sert(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            let mut settled = failed(1, 8, 10);
            settled.slot = Slot::Failed {
                at: Instant::now(),
                wake: false,
                settled: true,
            };
            pipeline.entries.insert(1, long_unused(settled));
            assert_eq!(pipeline.retry_wait(1), None, "aucun nouvel essai");
            pipeline.tour = 10;
            pipeline.purge_stale(cx);
            assert!(
                !pipeline.entries.contains_key(&1),
                "la page quittée : oublié, comme tout échec"
            );
        });
    });
}

/// Besoin d'`octave` (F-8) : la DERNIÈRE page quittée garde ses images en service (un retour
/// dans les 30 s ne redécode rien) ; une seconde page quittée la remplace.
#[gpui::test]
fn la_derniere_page_quittee_garde_ses_images(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    pipeline.update(cx, |pipeline, _| {
        pipeline.tour = 10;
        pipeline.enter_owner(5);
        pipeline.enter_owner(6);
        let (home, other) = (failed(0, 5, 10), failed(0, 6, 10));
        pipeline.forget_owner(5);
        assert!(pipeline.in_service(&home), "l'accueil quitté garde ses images");
        pipeline.forget_owner(6);
        assert!(!pipeline.in_service(&home), "une autre page quittée prend sa place");
        assert!(pipeline.in_service(&other));
    });
}

/// Retour de Damien du 05/12 : une image en échec qui se RÉESSAIE reste dessinée en échec — le même aplat, pas
/// celui d'attente : une adresse cassée ne clignote plus à chaque essai. Une première demande attend, elle.
#[gpui::test]
fn une_reprise_reste_dessinee_en_echec(cx: &mut TestAppContext) {
    use super::ImageStatus;
    let pipeline = cx.new(|cx| ImagePipeline::new(1 << 20, 1 << 20, cx));
    pipeline.update(cx, |pipeline, _| {
        let loading = |failures| Entry {
            slot: Slot::Loading,
            ..failed(failures, 0, 0)
        };
        pipeline.entries.insert(super::key_of("https://a/1.jpg"), loading(2));
        pipeline.entries.insert(super::key_of("https://a/2.jpg"), loading(0));
        assert!(matches!(pipeline.status("https://a/1.jpg"), ImageStatus::Failed));
        assert!(matches!(pipeline.status("https://a/2.jpg"), ImageStatus::Loading));
    });
}
