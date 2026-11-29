use super::*;

fn slide(key: &str) -> StageSlide {
    StageSlide {
        key: key.to_owned(),
        image_url: Some(format!("http://banc/{key}.jpg")),
        halo_url: Some(format!("http://banc/{key}-halo.jpg")),
    }
}

fn shown(track: &BackdropTrack) -> Option<&str> {
    track.shown.as_ref().map(|(slide, _)| slide.key.as_str())
}

/// Recule l'horloge du décor montré (le fondu « a duré » autant).
fn age(track: &mut BackdropTrack, by: Duration) {
    if let Some((_, since)) = track.shown.as_mut() {
        *since -= by;
    }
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
    // Décodée (ou échouée) : elles s'enchaînent, l'ancienne pleine dessous le temps du fondu.
    track.settle(Some(true), Some(true));
    assert_eq!(shown(&track), Some("b"));
    assert!(track.leaving.is_some());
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
    let mut track = BackdropTrack::default();
    track.want(slide("a"));
    track.want(slide("b"));
    track.settle(Some(true), Some(true));
    let frame = gpui::size(gpui::px(100.0), gpui::px(50.0));
    // Pendant le fondu : le fond ET le halo quittés sont sous les nouveaux.
    assert_eq!(track.layers(frame).len(), 2);
    assert_eq!(track.halos(frame).len(), 2);
    // Au bout : retirés, l'horloge peut s'arrêter.
    age(&mut track, BACKDROP_EXIT);
    assert!(!track.settle(None, None));
    assert!(track.leaving.is_none());
    assert_eq!(track.halos(frame).len(), 1);
}

#[test]
fn the_two_halos_make_the_group_crossfade() {
    // Le conteneur atténue CHAQUE halo à `group` (GPUI) ; la référence atténue le fondu entier.
    for group in [0.3_f32, 0.55] {
        for step in 0..=10 {
            let p = step as f32 / 10.0;
            let (old, new) = (40.0_f32, 200.0_f32);
            let under = halo_under(p, group);
            // L'ancien sur la page (0), puis le nouveau par-dessus : couverture et couleur.
            let (a_old, a_new) = (group * under, group * p);
            let cover = a_new + (1.0 - a_new) * a_old;
            let color = new * a_new + old * a_old * (1.0 - a_new);
            assert!((cover - group).abs() < 1e-4, "p {p} : couverture {cover}");
            let want = group * (p * new + (1.0 - p) * old);
            assert!((color - want).abs() < 1e-2, "p {p} : {color} pour {want}");
        }
        assert_eq!(halo_under(1.0, group), 0.0, "rien à retirer au bout du fondu");
    }
}
