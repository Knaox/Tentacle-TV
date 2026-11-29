use super::*;

fn slide(key: &str) -> StageSlide {
    StageSlide {
        key: key.to_owned(),
        image_url: Some(format!("http://banc/{key}.jpg")),
        halo_url: Some(format!("http://banc/{key}-halo.jpg")),
    }
}

fn shown(track: &BackdropTrack) -> Option<&str> {
    track.shown.as_ref().map(|placed| placed.slide.key.as_str())
}

/// Les quittés, du dessous au dessus : (diapositive, opacité figée).
fn leaving(track: &BackdropTrack) -> Vec<(&str, f32)> {
    track
        .leaving
        .iter()
        .map(|(placed, opacity)| (placed.slide.key.as_str(), *opacity))
        .collect()
}

/// Recule l'horloge du décor montré (le fondu « a duré » autant).
fn age(track: &mut BackdropTrack, by: Duration) {
    if let Some(placed) = track.shown.as_mut() {
        placed.since -= by;
    }
}

/// `a` posée, puis `b` décodée : le fondu enchaîné court.
fn crossfading_to_b() -> BackdropTrack {
    let mut track = BackdropTrack::default();
    track.want(slide("a"));
    age(&mut track, ENTRY_FADE);
    track.want(slide("b"));
    track.settle(Some(true), Some(true));
    track
}

#[test]
fn the_shown_backdrop_waits_for_the_next_image() {
    let mut track = BackdropTrack::default();
    // Une bannière qui ne montrait rien prend la première tout de suite.
    track.want(slide("a"));
    assert_eq!(shown(&track), Some("a"));
    // La suivante n'est pas décodée : l'ancienne reste, la voulue se charge invisible.
    track.want(slide("b"));
    assert!(track.settle(None, Some(true)));
    assert_eq!(shown(&track), Some("a"));
    assert_eq!(track.awaited().map(|s| s.key.as_str()), Some("b"));
    // Décodée (ou échouée) : elles s'enchaînent, l'ancienne dessous le temps du fondu.
    track.settle(Some(true), Some(true));
    assert_eq!(shown(&track), Some("b"));
    assert_eq!(leaving(&track).len(), 1);
    track.want(slide("c"));
    track.settle(Some(false), Some(false));
    assert_eq!(shown(&track), Some("c"));
}

#[test]
fn the_halo_is_awaited_too() {
    let mut track = BackdropTrack::default();
    track.want(slide("a"));
    track.want(slide("b"));
    // Le fond est là, son halo flouté pas encore : rien ne change (la lueur ne s'éteindrait plus).
    track.settle(Some(true), None);
    assert_eq!(shown(&track), Some("a"));
    track.settle(Some(true), Some(true));
    assert_eq!(shown(&track), Some("b"));
}

#[test]
fn it_stops_waiting_after_four_seconds() {
    let mut track = BackdropTrack::default();
    track.want(slide("a"));
    track.want(slide("b"));
    if let Some((_, since)) = track.wanted.as_mut() {
        *since -= SLIDE_WAIT;
    }
    track.settle(None, None);
    assert_eq!(shown(&track), Some("b"));
}

#[test]
fn the_leaving_halo_leaves_with_the_crossfade() {
    let mut track = crossfading_to_b();
    assert_eq!(leaving(&track), vec![("a", 1.0)]);
    let frame = gpui::size(gpui::px(100.0), gpui::px(50.0));
    // Pendant le fondu : le fond ET le halo quittés sont sous les nouveaux.
    assert_eq!(track.layers(frame).len(), 2);
    assert_eq!(track.halos(frame).len(), 2);
    // Au bout : retirés, l'horloge peut s'arrêter.
    age(&mut track, BACKDROP_EXIT);
    assert!(!track.settle(None, None));
    assert!(track.leaving.is_empty());
    assert_eq!(track.halos(frame).len(), 1);
}

#[test]
fn a_change_mid_crossfade_freezes_the_arriving_backdrop() {
    let mut track = crossfading_to_b();
    age(&mut track, Duration::from_millis(400));
    let reached = track.arriving();
    assert!(reached > 0.0 && reached < 1.0);
    // Retour à `a` en plein fondu : `b` reste là où il en était, sur `a` plein, et `a` refond dessus.
    track.want(slide("a"));
    track.settle(Some(true), Some(true));
    assert_eq!(shown(&track), Some("a"));
    let stack = leaving(&track);
    assert_eq!(stack[0], ("a", 1.0));
    assert_eq!(stack[1].0, "b");
    assert!(
        (stack[1].1 - reached).abs() < 0.05,
        "figé à {} pour {reached}",
        stack[1].1
    );
    // Deux fois `a` à l'écran : deux identités de calques.
    let ids: Vec<String> = track.stack().iter().map(|(placed, _)| placed.id()).collect();
    assert_eq!(ids.len(), 3);
    assert_ne!(ids[0], ids[2]);
    // La pile part quand le revenu est plein.
    age(&mut track, BACKDROP_EXIT);
    track.settle(None, None);
    assert!(track.leaving.is_empty());
}

#[test]
fn a_full_backdrop_hides_what_it_covered() {
    let mut track = crossfading_to_b();
    // `b` est plein, `a` pas encore retiré (50 ms de marge) : changer ne garde que `b` dessous.
    age(&mut track, CROSSFADE);
    track.want(slide("c"));
    track.settle(Some(true), Some(true));
    assert_eq!(leaving(&track), vec![("b", 1.0)]);
}

#[test]
fn a_burst_of_changes_keeps_a_bounded_stack() {
    let mut track = crossfading_to_b();
    for key in ["c", "d", "e", "f"] {
        age(&mut track, Duration::from_millis(100));
        track.want(slide(key));
        track.settle(Some(true), Some(true));
    }
    assert_eq!(shown(&track), Some("f"));
    assert_eq!(track.leaving.len(), MAX_LEAVING);
}

/// Peint `layers` (couleur, opacité dans le groupe) comme GPUI : chacun atténué à `group`, sur la
/// page (0) ; rend (couverture, couleur).
fn paint(layers: &[(f32, f32)], group: f32) -> (f32, f32) {
    let opacities: Vec<f32> = layers.iter().map(|(_, opacity)| *opacity).collect();
    let painted = group_opacities(&opacities, group);
    layers
        .iter()
        .zip(painted)
        .fold((0.0, 0.0), |(cover, color), ((value, _), opacity)| {
            let alpha = group * opacity;
            (alpha + (1.0 - alpha) * cover, value * alpha + color * (1.0 - alpha))
        })
}

/// Le même groupe dans la référence : fondu DANS le groupe, puis le tout atténué à `group`.
fn reference(layers: &[(f32, f32)], group: f32) -> (f32, f32) {
    let (cover, color) = layers
        .iter()
        .fold((0.0_f32, 0.0_f32), |(cover, color), (value, opacity)| {
            (
                opacity + (1.0 - opacity) * cover,
                value * opacity + color * (1.0 - opacity),
            )
        });
    (group * cover, group * color)
}

#[test]
fn the_halos_make_the_group_crossfade() {
    // Le conteneur atténue CHAQUE halo à `group` (GPUI) ; la référence atténue le fondu entier.
    for group in [0.3_f32, 0.55] {
        for step in 0..=10 {
            let p = step as f32 / 10.0;
            // Le fondu simple (l'ancien plein dessous), puis un changement en plein fondu (figé à 0,6).
            for layers in [
                vec![(40.0, 1.0), (200.0, p)],
                vec![(40.0, 1.0), (120.0, 0.6), (200.0, p)],
            ] {
                let (cover, color) = paint(&layers, group);
                let (want_cover, want_color) = reference(&layers, group);
                assert!(
                    (cover - want_cover).abs() < 1e-4,
                    "p {p} : couverture {cover} pour {want_cover}"
                );
                assert!((color - want_color).abs() < 1e-2, "p {p} : {color} pour {want_color}");
            }
        }
        // Seul, le halo garde son opacité ; plein au bout du fondu, il ne laisse rien aux autres.
        assert_eq!(group_opacities(&[0.4], group), vec![0.4]);
        assert_eq!(group_opacities(&[1.0, 0.7, 1.0], group)[..2], [0.0, 0.0]);
    }
}
