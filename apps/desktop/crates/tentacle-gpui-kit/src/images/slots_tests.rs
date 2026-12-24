use smol::future::{block_on, poll_once};

use super::{Acquire, Slot, Slots, Ticket};

/// Un seul essai de prendre la place (sans attendre).
fn try_take<'a>(acquire: &mut Acquire<'a>) -> Option<Slot<'a>> {
    block_on(poll_once(acquire))
}

#[test]
fn l_approche_prend_toutes_les_places_sauf_une_quand_rien_a_l_ecran_ne_charge() {
    let slots = Slots::new(6, 2);
    let held: Vec<_> = (0..5)
        .map(|_| try_take(&mut slots.acquire(&Ticket::new(false))).expect("place libre"))
        .collect();
    assert!(
        try_take(&mut slots.acquire(&Ticket::new(false))).is_none(),
        "la dernière place reste à l'écran"
    );
    let visible =
        try_take(&mut slots.acquire(&Ticket::new(true))).expect("une image à l'écran demandée ensuite n'attend pas");
    drop((held, visible));
    assert!(try_take(&mut slots.acquire(&Ticket::new(false))).is_some());
}

#[test]
fn tant_qu_une_image_a_l_ecran_charge_l_approche_n_a_que_ses_deux_places() {
    let slots = Slots::new(6, 2);
    let visible = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    let near: Vec<_> = (0..2)
        .map(|_| try_take(&mut slots.acquire(&Ticket::new(false))).expect("place de l'approche"))
        .collect();
    assert!(
        try_take(&mut slots.acquire(&Ticket::new(false))).is_none(),
        "deux places pour l'approche tant qu'une image à l'écran charge"
    );
    let visible_too = try_take(&mut slots.acquire(&Ticket::new(true))).expect("l'écran garde les places libres");
    drop((visible, visible_too));
    assert!(
        try_take(&mut slots.acquire(&Ticket::new(false))).is_some(),
        "plus rien à l'écran : l'approche reprend les places libres"
    );
    drop(near);
}

#[test]
fn une_place_rendue_va_d_abord_a_l_image_a_l_ecran_qui_attend() {
    let slots = Slots::new(1, 1);
    let held = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    let mut near = slots.acquire(&Ticket::new(false));
    let mut visible = slots.acquire(&Ticket::new(true));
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
    let first = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    let second = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    let mut waiting = slots.acquire(&Ticket::new(true));
    assert!(try_take(&mut waiting).is_none(), "plus de place");
    // L'image n'est plus voulue (sa page est quittée) : son attente tombe avec elle.
    drop(waiting);
    drop((first, second));
    assert!(try_take(&mut slots.acquire(&Ticket::new(false))).is_some());
}

#[test]
fn une_image_arrivee_a_l_ecran_en_attendant_passe_devant() {
    let slots = Slots::new(1, 1);
    let held = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    let (below, other) = (Ticket::new(false), Ticket::new(false));
    let (mut below_waits, mut other_waits) = (slots.acquire(&below), slots.acquire(&other));
    assert!(try_take(&mut other_waits).is_none() && try_take(&mut below_waits).is_none());
    // On défile : celle d'en dessous est à l'écran ; l'autre, demandée avant elle, ne l'est pas.
    assert!(below.see(true), "son rang change");
    assert!(try_take(&mut below_waits).is_none());
    drop(held);
    assert!(try_take(&mut other_waits).is_none());
    assert!(try_take(&mut below_waits).is_some());
    assert!(below.started() && !below.see(false), "partie, plus rien ne la range");
}

#[test]
fn un_serveur_en_http2_a_plus_de_places_et_les_rend_en_http1() {
    let slots = Slots::new(1, 1);
    let first = try_take(&mut slots.acquire(&Ticket::new(true))).expect("place libre");
    assert!(try_take(&mut slots.acquire(&Ticket::new(true))).is_none());
    slots.set_places(3, 1);
    let second = try_take(&mut slots.acquire(&Ticket::new(true))).expect("une demande de plus sur la connexion");
    slots.set_places(1, 1);
    drop(first);
    assert!(
        try_take(&mut slots.acquire(&Ticket::new(true))).is_none(),
        "une seule, prise"
    );
    drop(second);
    assert!(try_take(&mut slots.acquire(&Ticket::new(true))).is_some());
}
