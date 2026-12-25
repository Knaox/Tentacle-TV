//! I-6 : la photo du compte ne disparaît jamais — ni évincée par la pression des affiches, ni
//! remplacée par l'initiale pendant qu'une nouvelle adresse se décode.
use std::sync::Arc;
use std::time::Instant;

use gpui::{AppContext, RenderImage, TestAppContext};
use image::Frame;
use smallvec::SmallVec;

use crate::images::pipeline::{Entry, ImagePipeline, Slot};
use crate::images::types::key_of;

/// Une image PRÊTE de `side` × `side` pixels, demandée par `owner` au tour `tour`.
fn ready(side: u32, owner: u64, tour: u64, seq: u64) -> Entry {
    let buffer = image::RgbaImage::new(side, side);
    let frames: SmallVec<[Frame; 1]> = SmallVec::from_buf([Frame::new(buffer)]);
    Entry {
        slot: Slot::Ready(Arc::new(RenderImage::new(frames))),
        uses: SmallVec::from_buf_and_len([(owner, tour), (0, 0)], 1),
        used_at: Instant::now(),
        seq,
        loaded_at: Some(Instant::now()),
        fade: false,
        painted: true,
        ghost: false,
        failures: 0,
        shown: None,
        waiting: Default::default(),
        ticket: Default::default(),
        task: None,
    }
}

fn loading(owner: u64, tour: u64, seq: u64) -> Entry {
    Entry {
        slot: Slot::Loading,
        loaded_at: None,
        ..ready(1, owner, tour, seq)
    }
}

#[gpui::test]
fn une_image_epinglee_n_est_jamais_evincee(cx: &mut TestAppContext) {
    // Budget nul : toute image inutilisée part à la première éviction.
    let pipeline = cx.new(|cx| ImagePipeline::new(0, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            let (photo, poster) = ("photo#gpui-decode=92x92", "affiche#gpui-decode=360x540");
            // La photo, la plus ANCIENNE (rang 1) : avant, la première rendue sous la pression.
            pipeline.entries.insert(key_of(photo), ready(92, 0, 0, 1));
            pipeline.entries.insert(key_of(poster), ready(64, 0, 0, 2));
            assert_eq!(pipeline.settle_pin("compte", photo.to_owned()), photo);
            pipeline.tour = 50;
            pipeline.purge_stale(cx);
            assert!(pipeline.entries.contains_key(&key_of(photo)), "la photo reste");
            assert!(
                !pipeline.entries.contains_key(&key_of(poster)),
                "l'affiche inutilisée part"
            );
        });
    });
}

#[gpui::test]
fn la_derniere_bonne_photo_reste_jusqu_au_decodage_de_la_nouvelle(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(0, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            let (old, new) = ("photo?tag=a#gpui-decode=92x92", "photo?tag=b#gpui-decode=92x92");
            pipeline.entries.insert(key_of(old), ready(92, 0, 0, 1));
            assert_eq!(pipeline.settle_pin("compte", old.to_owned()), old);
            // La nouvelle adresse charge : l'ancienne photo reste peinte (jamais l'initiale).
            pipeline.entries.insert(key_of(new), loading(0, 0, 2));
            assert_eq!(pipeline.settle_pin("compte", new.to_owned()), old);
            pipeline.tour = 50;
            pipeline.purge_stale(cx);
            assert!(pipeline.entries.contains_key(&key_of(old)), "toujours épinglée");
            // Décodée : elle prend la place, l'ancienne redevient une image ordinaire.
            pipeline.entries.insert(key_of(new), ready(92, 0, 0, 2));
            assert_eq!(pipeline.settle_pin("compte", new.to_owned()), new);
            pipeline.purge_stale(cx);
            assert!(!pipeline.entries.contains_key(&key_of(old)), "l'ancienne est rendue");
            assert!(pipeline.entries.contains_key(&key_of(new)));
        });
    });
}

/// La barre (vue en cache) a son hôte : sa photo reste en service pendant que la page se redessine
/// (défilement) — avant, comptée à la page, elle tombait hors service au rendu suivant de la page.
#[gpui::test]
fn la_barre_en_cache_garde_ses_images_pendant_que_la_page_defile(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(0, 1 << 20, cx));
    pipeline.update(cx, |pipeline, _| {
        let (page, nav) = (7, 9);
        pipeline.tour = 10;
        pipeline.enter_owner(page);
        pipeline.enter_owner(nav);
        let photo = ready(92, nav, 10, 1);
        pipeline.set_owner(0);
        assert_eq!(pipeline.owner, 0, "après la barre, plus rien ne lui est compté");
        for tour in 11..40 {
            pipeline.tour = tour;
            pipeline.enter_owner(page);
            pipeline.set_owner(0);
        }
        assert!(
            pipeline.in_service(&photo),
            "la barre ne s'est pas redessinée : sa photo sert"
        );
    });
}

/// La dernière page quittée garde ce qu'elle a MONTRÉ ; ses affiches chargées à l'approche, jamais peintes, tiennent
/// encore leurs pixels en mémoire vive : elles partent avec elle. Celle qui charge encore va au bout.
#[gpui::test]
fn une_affiche_jamais_montree_part_avec_sa_page(cx: &mut TestAppContext) {
    let pipeline = cx.new(|cx| ImagePipeline::new(0, 1 << 20, cx));
    cx.update(|cx| {
        pipeline.update(cx, |pipeline, cx| {
            let page = 7;
            pipeline.tour = 10;
            pipeline.enter_owner(page);
            let seen = Entry {
                shown: Some((page, 10)),
                ..ready(64, page, 10, 1)
            };
            pipeline.entries.insert(1, seen);
            pipeline.entries.insert(2, ready(64, page, 10, 2));
            pipeline.entries.insert(3, loading(page, 10, 3));
            pipeline.purge_stale(cx);
            assert_eq!(pipeline.entries.len(), 3, "tant qu'elle est là, tout sert");
            pipeline.forget_owner(page);
            pipeline.purge_stale(cx);
            let kept = [1, 2, 3].map(|key| pipeline.entries.contains_key(&key));
            assert_eq!(kept, [true, false, true]);
        });
    });
}
