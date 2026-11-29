//! Le hors ligne appartient au compte de l'APPAREIL : la session d'un profil
//! n'en lit rien et n'y écrit rien — et un autre compte non plus.

use serde_json::json;

use super::kit::{Bench, PROFILE, enter_profile, final_path, kept, leave_profile, save, source};
use crate::offline::engine::files::FileStore;

#[test]
fn a_profile_session_sees_nothing_of_what_the_account_keeps() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 1_000, false);
    enter_profile(&bench);
    bench.events();

    // Rien à lire : ni la source, ni sa position.
    assert_eq!(source(&bench, "film"), json!(null));
    // Rien à écrire : la progression d'un profil ne va pas dans la base du compte.
    let refused = json!({ "status": "refused", "code": "offline_profile_session" });
    let writes = [
        (
            "savePlaybackState",
            json!({ "itemId": "film", "positionTicks": 9, "played": true, "queueForSync": true }),
        ),
        ("restartPlayback", json!({ "itemId": "film" })),
        ("setLocalWatched", json!({ "itemIds": ["film"], "played": true })),
    ];
    for (kind, fields) in writes {
        assert_eq!(bench.reply(kind, fields), refused, "{kind}");
    }
    assert!(bench.events().is_empty());
    // La purge, elle, est celle de l'appareil : elle tourne pour tous les comptes.
    assert_eq!(bench.ask("purgeDue", json!({})), 0);
    assert!(bench.files.exists(&final_path("film")));

    // Le profil refermé : le compte retrouve son titre là où il l'avait laissé.
    leave_profile(&bench);
    let back = source(&bench, "film");
    assert_eq!(
        (&back["positionTicks"], &back["played"]),
        (&json!(1_000), &json!(false))
    );
}

#[test]
fn another_account_reads_nothing_of_the_one_before() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    save(&bench, "film", 1_000, false);
    let platform = &bench.host.platform;
    platform.set_item("tentacle_token", "jeton-de-l-autre");
    platform.set_item("tentacle_user", &json!({ "Id": PROFILE, "Name": "Autre" }).to_string());
    bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(source(&bench, "film"), json!(null));
    // Plus de session du tout : personne au nom de qui lire.
    crate::session::install(&bench.host.context(), None);
    assert_eq!(
        bench.reply("localSource", json!({ "itemId": "film" }))["code"],
        "no_session"
    );
}
