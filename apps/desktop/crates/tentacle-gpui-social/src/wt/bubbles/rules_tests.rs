use super::*;

fn text(key: &str, user: &str, body: &str) -> Incoming {
    Incoming {
        seen_key: key.into(),
        user_id: user.into(),
        username: user.to_uppercase(),
        is_self: user == "moi",
        admin: false,
        body: Body::Text {
            text: body.into(),
            header: None,
        },
        count: 1,
    }
}

fn emoji(key: &str, user: &str, emoji: &str, count: u32) -> Incoming {
    Incoming {
        body: Body::Emoji { emoji: emoji.into() },
        count,
        ..text(key, user, "")
    }
}

fn gif(key: &str, user: &str, url: &str) -> Incoming {
    Incoming {
        body: Body::Gif {
            url: url.into(),
            w: Some(220.0),
            h: Some(124.0),
        },
        ..text(key, user, "")
    }
}

/// Une pile déjà ouverte sur la séance « g » (le fil d'avant vu).
fn seeded(before: Vec<Incoming>) -> Stack {
    let mut stack = Stack::default();
    assert!(!stack.ingest(Some("g"), before, true, 0.0));
    stack
}

fn ids(stack: &Stack) -> Vec<(&str, bool)> {
    stack.bubbles().iter().map(|b| (b.id.as_str(), b.alive())).collect()
}

#[test]
fn le_fil_deja_la_ne_ressort_pas_mais_le_suivant_entre_les_miens_compris() {
    let mut stack = seeded(vec![text("m1", "ami", "salut")]);
    assert!(stack.bubbles().is_empty());
    assert!(stack.ingest(
        Some("g"),
        vec![text("m1", "ami", "salut"), text("m2", "moi", "coucou")],
        true,
        10.0
    ));
    assert_eq!(ids(&stack), [("m2", true)]);
    assert!(stack.bubbles()[0].is_self);
    // Revu (le même fil renvoyé) : rien de plus.
    assert!(!stack.ingest(Some("g"), vec![text("m2", "moi", "coucou")], true, 20.0));
}

#[test]
fn quatre_au_plus_et_la_plus_ancienne_part_la_premiere() {
    let mut stack = seeded(vec![]);
    for n in 1..=5 {
        stack.ingest(Some("g"), vec![text(&format!("m{n}"), "ami", "x")], true, n as f64);
    }
    assert_eq!(
        ids(&stack),
        [("m1", false), ("m2", true), ("m3", true), ("m4", true), ("m5", true)]
    );
    // Partie : elle quitte la pile après son fondu ; l'ordre d'arrivée reste.
    assert!(stack.tick(5.0 + EXIT_MS));
    assert_eq!(ids(&stack), [("m2", true), ("m3", true), ("m4", true), ("m5", true)]);
}

#[test]
fn une_rafale_d_emoji_fait_une_seule_bulle_qui_pulse() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![emoji("r1", "ami", "🔥", 1)], true, 0.0);
    stack.ingest(Some("g"), vec![emoji("r2", "ami", "🔥", 2)], true, 300.0);
    // Un message fait du même emoji seul rejoint la même bulle (la clé de `reactionBursts`).
    stack.ingest(Some("g"), vec![emoji("m9", "ami", "🔥", 1)], true, 600.0);
    assert_eq!(ids(&stack), [("ami|emoji:🔥", true)]);
    let bubble = &stack.bubbles()[0];
    assert_eq!((bubble.count, bubble.pulse), (3, 2));
    assert_eq!(bubble.expires, 600.0 + EMOJI_TTL_MS, "sa vie repart à chaque pulsation");
    // Un autre membre, ou un autre emoji : une autre bulle.
    stack.ingest(
        Some("g"),
        vec![emoji("r3", "moi", "🔥", 1), emoji("r4", "ami", "😂", 1)],
        true,
        700.0,
    );
    assert_eq!(stack.bubbles().len(), 3);
}

#[test]
fn le_compte_du_moteur_l_emporte_s_il_est_plus_haut() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![emoji("r1", "ami", "❤️", 1)], true, 0.0);
    stack.ingest(Some("g"), vec![emoji("r5", "ami", "❤️", 5)], true, 100.0);
    assert_eq!(stack.bubbles()[0].count, 5);
}

#[test]
fn un_gif_renvoye_pulse_et_un_autre_gif_fait_sa_bulle() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![gif("r1", "ami", "https://x/a.gif")], true, 0.0);
    stack.ingest(Some("g"), vec![gif("r2", "ami", "https://x/a.gif")], true, 100.0);
    stack.ingest(Some("g"), vec![gif("r3", "ami", "https://x/b.gif")], true, 200.0);
    assert_eq!(
        ids(&stack),
        [("ami|gif:https://x/a.gif", true), ("ami|gif:https://x/b.gif", true)]
    );
    assert_eq!(stack.bubbles()[0].count, 2);
}

#[test]
fn une_bulle_echue_part_puis_quitte_la_pile() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![text("m1", "ami", "x")], true, 0.0);
    assert_eq!(stack.next_deadline(), Some(TEXT_TTL_MS));
    assert!(!stack.tick(TEXT_TTL_MS - 1.0));
    assert!(stack.tick(TEXT_TTL_MS));
    assert_eq!(ids(&stack), [("m1", false)]);
    assert_eq!(stack.next_deadline(), Some(TEXT_TTL_MS + EXIT_MS));
    assert!(stack.tick(TEXT_TTL_MS + EXIT_MS));
    assert!(stack.bubbles().is_empty());
    assert_eq!(stack.next_deadline(), None);
}

#[test]
fn une_rafale_ne_ressuscite_pas_une_bulle_partie() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![emoji("r1", "ami", "🔥", 1)], true, 0.0);
    stack.tick(EMOJI_TTL_MS);
    // La même réaction encore annoncée (même dernière clé) : déjà vue.
    assert!(!stack.ingest(Some("g"), vec![emoji("r1", "ami", "🔥", 1)], true, EMOJI_TTL_MS + 10.0));
    // Une nouvelle : une bulle neuve, pas la partante.
    stack.ingest(Some("g"), vec![emoji("r2", "ami", "🔥", 1)], true, EMOJI_TTL_MS + 20.0);
    assert_eq!(ids(&stack), [("ami|emoji:🔥", false), ("ami|emoji:🔥", true)]);
}

#[test]
fn un_long_texte_reste_plus_longtemps_mais_pas_sans_fin() {
    let short = Body::Text {
        text: "ok".into(),
        header: None,
    };
    let long = Body::Text {
        text: "a".repeat(110),
        header: None,
    };
    let huge = Body::Text {
        text: "a".repeat(2_000),
        header: None,
    };
    assert_eq!(ttl(&short), TEXT_TTL_MS);
    assert_eq!(ttl(&long), TEXT_TTL_MS + 50.0 * 40.0);
    assert_eq!(ttl(&huge), 9_000.0);
}

#[test]
fn fil_deja_sous_les_yeux_rien_n_entre_et_tout_part() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![text("m1", "ami", "x")], true, 0.0);
    assert!(stack.ingest(Some("g"), vec![text("m2", "ami", "y")], false, 10.0));
    assert_eq!(ids(&stack), [("m1", false)]);
    // Vu pendant ce temps : il ne ressort pas plus tard.
    assert!(!stack.ingest(Some("g"), vec![text("m2", "ami", "y")], true, 20.0));
}

#[test]
fn changer_de_groupe_repart_de_zero() {
    let mut stack = seeded(vec![]);
    stack.ingest(Some("g"), vec![text("m1", "ami", "x")], true, 0.0);
    assert!(stack.ingest(None, vec![], true, 10.0));
    assert!(stack.bubbles().is_empty());
    // Une autre séance : son fil d'arrivée ne ressort pas.
    assert!(!stack.ingest(Some("h"), vec![text("m7", "ami", "x")], true, 20.0));
    assert!(stack.bubbles().is_empty());
}

#[test]
fn la_pile_tient_sous_le_haut_de_l_ecran() {
    assert_eq!(first_fitting(&[64.0, 64.0, 132.0], 8.0, 400.0), 0);
    assert_eq!(first_fitting(&[64.0, 64.0, 132.0], 8.0, 210.0), 1);
    assert_eq!(
        first_fitting(&[64.0, 132.0], 8.0, 100.0),
        1,
        "la plus récente reste, même trop haute"
    );
    assert_eq!(first_fitting(&[], 8.0, 100.0), 0);
}
