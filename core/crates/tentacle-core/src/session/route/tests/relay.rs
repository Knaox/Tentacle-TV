//! Les sessions que la route laisse au RELAIS : web, TV jumelée, jeton du
//! serveur, compte restreint au-delà de Jellyfin, autre Jellyfin à l'adresse
//! publiée, jeton refusé, serveur qui ne publie rien.

use super::*;

#[test]
fn the_web_the_tv_and_any_token_of_the_server_always_go_through_the_relay() {
    for (platform, token, reason) in [
        (Platform::Web, TEST_TOKEN, "web"),
        (Platform::Tv, "jeton.d-appareil.factice", "deviceToken"),
        (Platform::Mobile, "jeton.de-profil.factice", "deviceToken"),
    ] {
        let host = TestHost::new();
        server_publishes(&host, Some(LOCAL), None);
        jellyfin_answers(&host, TEST_SERVER_ID, open_policy());
        server_session(&host, platform, token);
        assert_eq!(kind_and_reason(&host), ("relay".to_owned(), reason.to_owned()));
        assert_eq!(
            host.http.count(HttpMethod::Get, "/System/Info/Public"),
            0,
            "aucune sonde"
        );
        assert_eq!(
            host.context().jellyfin().unwrap().access().base_url,
            "https://tentacle.test/api/jellyfin"
        );
    }
}

#[test]
fn an_account_the_server_restricts_beyond_jellyfin_stays_on_the_relay() {
    let host = TestHost::new();
    server_publishes(&host, Some(LOCAL), None);
    let mut policy = open_policy();
    policy["EnableAllFolders"] = json!(false);
    jellyfin_answers(&host, TEST_SERVER_ID, policy);
    server_session(&host, Platform::Mobile, TEST_TOKEN);
    assert_eq!(
        kind_and_reason(&host),
        ("relay".to_owned(), "restrictedAccount".to_owned())
    );
    assert_eq!(host.http.count(HttpMethod::Get, "/Users/Me"), 1);
    host.advance(600_000);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/Users/Me"),
        1,
        "rien ne se resonde de lui-même"
    );
}

#[test]
fn another_jellyfin_at_the_published_address_never_sees_the_token() {
    let host = TestHost::new();
    server_publishes(&host, Some(LOCAL), None);
    jellyfin_answers(&host, "ffffffffffffffffffffffffffffffff", open_policy());
    server_session(&host, Platform::Mobile, TEST_TOKEN);
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "unreachable".to_owned()));
    assert_eq!(host.http.count(HttpMethod::Get, "/Users/Me"), 0);
}

#[test]
fn a_token_jellyfin_refuses_and_a_server_that_publishes_nothing_keep_the_relay() {
    let host = TestHost::new();
    server_publishes(&host, Some(LOCAL), None);
    let public = json!({ "Id": TEST_SERVER_ID });
    host.http
        .json(HttpMethod::Get, "/System/Info/Public", 200, &public.to_string());
    host.http.json(HttpMethod::Get, "/Users/Me", 401, "");
    server_session(&host, Platform::Mobile, TEST_TOKEN);
    assert_eq!(kind_and_reason(&host).1, "tokenRefused");

    let host = TestHost::with_server_session();
    host.settle();
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "noAddress".to_owned()));
}
