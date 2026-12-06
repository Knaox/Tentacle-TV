//! Les essais de la file (`outbox.rs`) : rafales d'emojis et de GIF, et le serveur qui tient la même règle.
use super::*;

/// Un client qui clique aux instants donnés et vide sa file dès qu'un jeton revient : ce qui
/// part (instants), et ce qui est refusé.
fn spam(held: Held, clicks: &[f64]) -> (Vec<f64>, usize) {
    let policy = held.kind().policy();
    let (mut bucket, mut waiting, mut sent, mut refused) = (None, 0_usize, Vec::new(), 0);
    let mut clock = 0.0;
    let mut next_click = 0;
    let end = clicks.last().copied().unwrap_or(0.0) + 60_000.0;
    while clock <= end {
        // Les clics de cet instant.
        while next_click < clicks.len() && clicks[next_click] <= clock {
            let (fate, next) = fate(bucket, policy, waiting, held.max(), clock);
            bucket = next;
            match fate {
                Fate::Now => sent.push(clock),
                Fate::Held => waiting += 1,
                Fate::Refused => refused += 1,
            }
            next_click += 1;
        }
        // La file se vide au rythme du seau.
        while waiting > 0 && wait_for_token(bucket, policy, clock) <= 0.0 {
            let (allowed, next) = take_rate_token(bucket, policy, clock);
            bucket = Some(next);
            assert!(allowed);
            waiting -= 1;
            sent.push(clock);
        }
        clock += 10.0;
    }
    (sent, refused)
}

/// Le serveur, avec la même règle : combien il en IGNORE (la latence ne fait que l'aider).
fn server_drops(held: Held, sent: &[f64], latency: f64) -> usize {
    let policy = held.kind().policy();
    let mut bucket = None;
    sent.iter()
        .filter(|at| {
            let (allowed, next) = take_rate_token(bucket, policy, **at + latency);
            bucket = Some(next);
            !allowed
        })
        .count()
}

#[test]
fn cinquante_emojis_en_cinq_secondes_partent_tous_et_le_serveur_n_en_ignore_aucun() {
    let clicks: Vec<f64> = (0..50).map(|i| f64::from(i) * 100.0).collect();
    let (sent, refused) = spam(Held::Reaction, &clicks);
    assert_eq!((sent.len(), refused), (50, 0));
    assert_eq!(server_drops(Held::Reaction, &sent, 40.0), 0);
}

#[test]
fn cinquante_emojis_en_une_seconde_la_file_retient_ce_qui_depasse() {
    let clicks: Vec<f64> = (0..50).map(|i| f64::from(i) * 20.0).collect();
    let (sent, refused) = spam(Held::Reaction, &clicks);
    // 20 d'un coup, ~10 rendus pendant la seconde, 20 retenus : le reste est refusé, rien ne coupe.
    assert!(sent.len() >= 40, "{} partis", sent.len());
    assert_eq!(sent.len() + refused, 50);
    assert_eq!(server_drops(Held::Reaction, &sent, 40.0), 0);
}

#[test]
fn vingt_gif_en_cinq_secondes_partent_tous_au_rythme_du_seau() {
    let clicks: Vec<f64> = (0..20).map(|i| f64::from(i) * 250.0).collect();
    let (sent, refused) = spam(Held::Gif, &clicks);
    assert_eq!((sent.len(), refused), (20, 0));
    // Six d'affilée, puis un par seconde : le dernier part vers 14 s.
    assert!(sent[19] > 13_000.0 && sent[19] < 15_500.0, "dernier à {} ms", sent[19]);
    assert_eq!(server_drops(Held::Gif, &sent, 40.0), 0);
    assert_eq!(server_drops(Held::Gif, &sent, 0.0), 0);
}

#[test]
fn un_geste_ne_double_jamais_ceux_qui_attendent() {
    let policy = Held::Gif.kind().policy();
    // Le seau a de quoi, mais un GIF attend devant : celui-ci se range derrière lui.
    let full = Some(WtRateBucket { tokens: 3.0, at: 0.0 });
    assert_eq!(fate(full, policy, 1, GIF_HOLD_MAX, 0.0).0, Fate::Held);
    assert_eq!(fate(full, policy, GIF_HOLD_MAX, GIF_HOLD_MAX, 0.0).0, Fate::Refused);
    assert_eq!(fate(full, policy, 0, GIF_HOLD_MAX, 0.0).0, Fate::Now);
}

#[test]
fn le_jeton_revient_au_rythme_soutenu_marge_comprise() {
    let policy = Held::Gif.kind().policy();
    let empty = Some(WtRateBucket {
        tokens: 0.25,
        at: 1_000.0,
    });
    assert_eq!(wait_for_token(empty, policy, 1_000.0), 750.0 + DRAIN_MARGIN_MS);
    assert_eq!(wait_for_token(empty, policy, 1_750.0), 0.0);
    assert_eq!(wait_for_token(None, policy, 0.0), 0.0);
}
