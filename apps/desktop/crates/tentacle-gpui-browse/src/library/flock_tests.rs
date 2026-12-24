use super::*;

const LAID: Laid = Laid {
    columns: 4,
    card: 100.0,
    stride: 200.0,
    top: 0.0,
    view: 400.0,
};

fn ids(of: &[u64]) -> Vec<EntityId> {
    of.iter().map(|id| EntityId::from(*id)).collect()
}

#[test]
fn a_new_order_sends_each_poster_to_its_place() {
    // Deux rangées de quatre à l'écran ; la première et la cinquième s'échangent.
    let (before, after) = (ids(&[1, 2, 3, 4, 5, 6, 7, 8]), ids(&[5, 2, 3, 4, 1, 6, 7, 8]));
    assert_eq!(
        plan((&before, &LAID), &after, &LAID, &(0..8)),
        [(0, Step::Flies(0.0, 200.0)), (4, Step::Flies(0.0, -200.0))]
    );
    assert!(plan((&before, &LAID), &before, &LAID, &(0..8)).is_empty());
}

#[test]
fn what_comes_from_far_enters_by_the_edge() {
    let before = ids(&(1..=40).collect::<Vec<_>>());
    let mut order: Vec<u64> = (1..=40).collect();
    order.swap(0, 39);
    let steps = plan((&before, &LAID), &ids(&order), &LAID, &(0..12));
    // La quarantième vient du bord du bas (430), pas de la dixième rangée ; la première part vers le bas.
    assert_eq!(steps[0], (0, Step::Flies(3.0 * 114.0, 430.0)));
    assert_eq!(steps[1], (0, Step::Leaves((0.0, 0.0), 1.0)));
    assert_eq!(steps.len(), 2);
}

#[test]
fn a_filter_clears_what_it_leaves_out_and_closes_the_ranks() {
    let steps = plan((&ids(&[1, 2, 3]), &LAID), &ids(&[1, 3, 9]), &LAID, &(0..3));
    assert_eq!(
        steps,
        [
            (1, Step::Flies(114.0, 0.0)),
            (2, Step::Appears),
            (1, Step::Leaves((114.0, 0.0), 0.0)),
        ]
    );
}

#[test]
fn the_wave_leaves_from_the_corner_one_reads_first() {
    let late = |at: usize| LAID.ripple(LAID.place(at)).as_secs_f32();
    assert_eq!(late(0), 0.0);
    assert!(late(1) < late(4) && late(4) < late(7));
    assert!(LAID.ripple((300.0, 9000.0)).as_secs_f32() <= LAST);
}

#[test]
fn only_the_rows_near_the_screen_are_built() {
    // L'écran montre 0 à 400, on construit jusqu'à 460 plus bas : quatre rangées de 200, entières.
    assert_eq!(LAID.built(100), 0..16);
    let lower = Laid { top: 2000.0, ..LAID };
    assert_eq!(lower.built(100), 32..56);
    assert_eq!(lower.built(40), 32..40);
}

#[test]
fn a_column_less_sends_every_poster_to_the_next_row() {
    let wide = Laid { columns: 5, ..LAID };
    let order = ids(&[1, 2, 3, 4, 5, 6]);
    let steps = plan((&order, &wide), &order, &LAID, &(0..6));
    // La cinquième, au bout de la première rangée, passe à la seconde ; celles d'avant ne bougent pas.
    assert_eq!(steps[0], (4, Step::Flies(4.0 * 114.0, -200.0)));
    assert_eq!(steps[1], (5, Step::Flies(-114.0, 0.0)));
}
