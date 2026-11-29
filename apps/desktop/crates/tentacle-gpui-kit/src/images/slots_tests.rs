use smol::future::{block_on, poll_once};

use super::{Acquire, Slot, Slots};

/// Un seul essai de prendre la place (sans attendre).
fn try_take<'a>(acquire: &mut Acquire<'a>) -> Option<Slot<'a>> {
    block_on(poll_once(acquire))
}

#[test]
fn l_approche_prend_toutes_les_places_sauf_une_quand_rien_a_l_ecran_ne_charge() {
    let slots = Slots::new(6, 2);
    let held: Vec<_> = (0..5)
        .map(|_| try_take(&mut slots.acquire(true)).expect("place libre"))
        .collect();
    assert!(
        try_take(&mut slots.acquire(true)).is_none(),
        "la dernière place reste à l'écran"
    );
    let visible = try_take(&mut slots.acquire(false)).expect("une image à l'écran demandée ensuite n'attend pas");
    drop((held, visible));
    assert!(try_take(&mut slots.acquire(true)).is_some());
}

#[test]
fn tant_qu_une_image_a_l_ecran_charge_l_approche_n_a_que_ses_deux_places() {
    let slots = Slots::new(6, 2);
    let visible = try_take(&mut slots.acquire(false)).expect("place libre");
    let near: Vec<_> = (0..2)
        .map(|_| try_take(&mut slots.acquire(true)).expect("place de l'approche"))
        .collect();
    assert!(
        try_take(&mut slots.acquire(true)).is_none(),
        "deux places pour l'approche tant qu'une image à l'écran charge"
    );
    let visible_too = try_take(&mut slots.acquire(false)).expect("l'écran garde les places libres");
    drop((visible, visible_too));
    assert!(
        try_take(&mut slots.acquire(true)).is_some(),
        "plus rien à l'écran : l'approche reprend les places libres"
    );
    drop(near);
}

#[test]
fn une_place_rendue_va_d_abord_a_l_image_a_l_ecran_qui_attend() {
    let slots = Slots::new(1, 1);
    let held = try_take(&mut slots.acquire(false)).expect("place libre");
    let mut near = slots.acquire(true);
    let mut visible = slots.acquire(false);
    assert!(try_take(&mut near).is_none());
    assert!(try_take(&mut visible).is_none());
    drop(held);
    // L'approche revérifie la première : l'image à l'écran qui attend passe quand même avant elle.
    assert!(try_take(&mut near).is_none(), "l'écran d'abord");
    let slot = try_take(&mut visible).expect("la place rendue va à l'écran");
    drop(slot);
    assert!(try_take(&mut near).is_some());
}

#[test]
fn une_attente_abandonnee_ne_retient_plus_l_approche() {
    let slots = Slots::new(2, 1);
    let first = try_take(&mut slots.acquire(false)).expect("place libre");
    let second = try_take(&mut slots.acquire(false)).expect("place libre");
    let mut waiting = slots.acquire(false);
    assert!(try_take(&mut waiting).is_none(), "plus de place");
    // L'image n'est plus voulue (sa page est quittée) : son attente tombe avec elle.
    drop(waiting);
    drop((first, second));
    assert!(try_take(&mut slots.acquire(true)).is_some());
}
