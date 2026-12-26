//! L'apparence demandée PAR LA PORTE : du JSON entre, du JSON sort.
use serde_json::{Value, json};

use super::choice::{FILM_KEY, SKIN_KEY, key};
use super::picture::memory;
use super::{Handheld, Place, Schemes, Skin, themes};
use crate::host::testing::TestHost;

const BACKDROP: &str = "http://h/Items/1/Images/Backdrop/0?tag=a&maxWidth=1280&api_key=secret";
const POSTER: &str = "http://h/Items/1/Images/Primary?tag=b";

fn ask(host: &TestHost, mut intent: Value) -> Value {
    intent["domain"] = json!("appearance");
    let reply = host.ask(intent.clone());
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(
        (&reply["domain"], &reply["type"]),
        (&json!("appearance"), &intent["type"])
    );
    reply["data"].clone()
}

fn look(host: &TestHost, one: Value) -> Value {
    ask(host, json!({ "type": "looks", "asks": [one] }))[0].clone()
}

/// Des pixels d'une couleur, en base64 standard.
fn plain([r, g, b]: [u8; 3], side: usize) -> String {
    let bytes: Vec<u8> = [r, g, b, 255].repeat(side * side);
    let mut text = crate::session::rapid::codes::base64url(&bytes)
        .replace('-', "+")
        .replace('_', "/");
    while !text.len().is_multiple_of(4) {
        text.push('=');
    }
    text
}

fn learn(host: &TestHost, url: &str, color: [u8; 3], side: usize) -> Value {
    let pixels = plain(color, side);
    ask(
        host,
        json!({ "type": "learn", "url": url, "pixels": pixels, "width": side, "height": side }),
    )
}

#[test]
fn a_page_at_rest_wears_the_theme_quietly_in_both_schemes() {
    let host = TestHost::new();
    let page = look(&host, json!({}));
    assert_eq!((&page["film"], &page["wants"]), (&Value::Null, &json!([])));
    let expected = serde_json::to_value(Schemes::of(&Handheld::of(
        Place::Page,
        Skin::BRAND,
        None,
        Default::default(),
    )));
    for scheme in ["dark", "light"] {
        assert_eq!(page[scheme], expected.as_ref().unwrap()[scheme]);
    }
    let action = &page["dark"]["action"];
    assert_eq!(action["stops"].as_array().map(Vec::len), Some(5));
    // Le bout rose, un cheveu plus profond que celui de la marque : le blanc s'y lit.
    assert_eq!(
        (&action["stops"][0], &action["stops"][4]),
        (&json!("#7c3aed"), &json!("#d72274"))
    );
    assert_eq!(action["ink"], "#ffffff");
    // Le bas d'une image rejoint la page en sombre, et garde sa couleur en clair.
    assert_eq!(page["dark"]["stage"], page["dark"]["surface0"]);
    assert_ne!(page["light"]["stage"], page["dark"]["stage"]);
}

#[test]
fn a_video_is_dark_in_both_schemes() {
    let video = look(&TestHost::new(), json!({ "place": "video" }));
    assert_eq!(video["light"], video["dark"]);
}

#[test]
fn a_film_is_read_once_and_known_afterwards() {
    let host = TestHost::new();
    let asked = json!({ "pictures": [BACKDROP, POSTER] });
    let before = look(&host, asked.clone());
    assert_eq!((&before["film"], &before["wants"]), (&Value::Null, &json!([BACKDROP])));

    let read = learn(&host, BACKDROP, [20, 70, 140], 64);
    assert_eq!(read["wanted"], false);
    assert_eq!(read["tone"]["tints"].as_array().map(Vec::len), Some(16));
    let after = look(&host, asked.clone());
    assert_eq!((&after["film"], &after["wants"]), (&read["skin"], &json!([])));
    assert_ne!(after["dark"]["surface0"], before["dark"]["surface0"]);
    // La même image, d'une autre taille et d'un autre hôte.
    let small = "https://autre/Items/1/Images/Backdrop/0?maxWidth=96&tag=a";
    let known = ask(&host, json!({ "type": "pictures", "urls": [small, POSTER] }));
    assert_eq!((&known[0]["skin"], &known[0]["tone"]), (&read["skin"], &read["tone"]));
    assert_eq!((&known[1]["wanted"], &known[1]["skin"]), (&json!(true), &Value::Null));
    // « Garder mon thème » : le film ne change rien.
    let mut kept = asked;
    kept["filmMode"] = json!("keep");
    kept["place"] = json!("own");
    let own = look(&host, json!({ "place": "own" }));
    assert_eq!(look(&host, kept)["dark"], own["dark"]);
}

#[test]
fn a_picture_of_another_size_gives_the_same_colors() {
    let host = TestHost::new();
    let small = learn(&host, BACKDROP, [150, 16, 22], 64);
    let large = learn(&host, POSTER, [150, 16, 22], 96);
    assert_eq!(small["skin"], large["skin"]);
}

#[test]
fn an_unreadable_picture_lets_the_next_one_speak() {
    let host = TestHost::new();
    let blank = ask(
        &host,
        json!({ "type": "learn", "url": BACKDROP, "pixels": "", "width": 0, "height": 0 }),
    );
    assert_eq!((&blank["wanted"], &blank["skin"]), (&json!(false), &Value::Null));
    let page = look(&host, json!({ "pictures": [BACKDROP, POSTER] }));
    assert_eq!(page["wants"], json!([POSTER]));
}

#[test]
fn wrong_pixels_are_refused() {
    let host = TestHost::new();
    for (pixels, side, code) in [
        ("AAAA", 64, "picture_size"),
        ("é", 1, "picture_unreadable"),
        ("AAAA", 4096, "picture_size"),
    ] {
        let reply = host.ask(json!({
            "domain": "appearance", "type": "learn", "url": POSTER, "pixels": pixels, "width": side, "height": side,
        }));
        assert_eq!((&reply["status"], &reply["code"]), (&json!("refused"), &json!(code)));
    }
}

#[test]
fn a_code_is_read_or_refused() {
    let host = TestHost::new();
    let read = |text: &str| ask(&host, json!({ "type": "readCode", "text": text }));
    let lagoon = themes::code(themes::READY[1].skin);
    assert_eq!(
        (&read(&lagoon)["ready"], &read(&lagoon)["code"]),
        (&json!("lagoon"), &json!(lagoon))
    );
    assert_eq!(read("mue-298-68-330-150"), Value::Null);
    // Un curseur : ramené dans ses bornes, et plus un thème prêt.
    let skin = json!({ "hue": 370.0, "chroma": 3.0, "keyHue": 12.0, "keyChroma": 0.1, "keyLight": 0.1 });
    let mine = ask(&host, json!({ "type": "theme", "skin": skin }));
    assert_eq!(
        (&mine["code"], &mine["ready"]),
        (&json!("mue-10-100-12-100-67"), &Value::Null)
    );
}

#[test]
fn a_theme_is_chosen_for_one_profile_and_every_page_wears_it() {
    let host = TestHost::with_direct_session();
    let user = host.context().session.user_id().unwrap();
    let cherry = themes::READY[6].skin;
    assert_eq!(ask(&host, json!({ "type": "choice" }))["theme"]["ready"], "ink");
    let chosen = ask(&host, json!({ "type": "choose", "theme": cherry, "filmMode": "take" }));
    assert_eq!(
        (&chosen["theme"]["ready"], &chosen["filmMode"]),
        (&json!("cherry"), &json!("take"))
    );
    // Les clés et les valeurs du bureau livré.
    let kept = |base: &str| host.platform.item(&key(base, &user));
    assert_eq!(kept(SKIN_KEY), Some(themes::code(cherry)));
    assert_eq!(kept(FILM_KEY).as_deref(), Some("take"));
    let page = look(&host, json!({ "place": "own" }));
    assert_eq!(page["dark"]["surface0"], json!(cherry.palette(false).surface_0));
    // Un seul des deux : l'autre ne bouge pas.
    let chosen = ask(&host, json!({ "type": "choose", "filmMode": "keep" }));
    assert_eq!(
        (&chosen["theme"]["ready"], &chosen["filmMode"]),
        (&json!("cherry"), &json!("keep"))
    );
}

#[test]
fn nobody_chooses_without_a_session() {
    let reply = TestHost::new().ask(json!({ "domain": "appearance", "type": "choose", "filmMode": "keep" }));
    assert_eq!(
        (&reply["status"], &reply["code"]),
        (&json!("refused"), &json!("no_session"))
    );
}

#[test]
fn the_page_of_colors_has_its_eight_themes() {
    let page = ask(&TestHost::new(), json!({ "type": "themes" }));
    let ids: Vec<_> = page["ready"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["ready"].clone())
        .collect();
    assert_eq!(
        json!(ids),
        json!(["ink", "lagoon", "abyss", "moss", "gold", "ember", "cherry", "silver"])
    );
    assert_eq!(page["hueTrack"].as_array().map(Vec::len), Some(13));
    assert_eq!(page["hueTrack"][0], page["hueTrack"][12]);
}

#[test]
fn a_passage_starts_and_ends_where_it_says() {
    let host = TestHost::new();
    let film = json!({ "film": Skin::new(208.0, 0.062, 32.0, 0.165, 0.72) });
    let steps = ask(&host, json!({ "type": "passage", "from": {}, "to": film, "steps": 4 }));
    assert_eq!(steps.as_array().map(Vec::len), Some(4));
    assert_eq!(steps[0]["dark"], look(&host, json!({}))["dark"]);
    assert_eq!(steps[3]["light"]["surface0"], look(&host, film)["light"]["surface0"]);
}

#[test]
fn the_memory_forgets_the_oldest_half_when_it_is_full() {
    let host = TestHost::new();
    let context = &host.context();
    context
        .storage
        .transaction(|db| {
            db.execute_batch(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
                 INSERT INTO appearance_pictures (key, rule, seen_at) SELECT i, 1, i - 100000 FROM n;",
            )?;
            Ok(())
        })
        .unwrap();
    memory::learn(context, POSTER, &[[150, 16, 22, 255]; 4096]);
    let count = context
        .storage
        .run(|db| {
            db.query_row("SELECT COUNT(*) FROM appearance_pictures", [], |row| {
                row.get::<_, i64>(0)
            })
        })
        .unwrap();
    assert_eq!(count, 10_000);
    assert_ne!(
        memory::known(context, &[POSTER.to_owned()])[0].seen,
        super::picture::Seen::Unread
    );
}
