//! Les serveurs connus de l'appareil, et le compte déconnecté qui garde sa
//! tuile — ce que font jellyfin-androidtv et Swiftfin, prouvé sur les règles.

use super::tests::{NOW, TestHasher, reference, signed_in, two_accounts, with_pin};
use super::*;

fn seen<'a>(server_id: &'a str, url: &'a str, name: Option<&'a str>) -> ServerSeen<'a> {
    ServerSeen {
        server_id,
        url,
        name,
        version: Some("10.11.2"),
    }
}

#[test]
fn a_server_keeps_its_name_its_version_and_the_addresses_it_was_reached_by() {
    let mut accounts = DeviceAccounts::default();
    note_server(
        &mut accounts,
        &seen("5E0C-serveur", "http://192.168.1.10:8096/", Some("Salon")),
        NOW,
    );
    note_server(
        &mut accounts,
        &seen("5e0cserveur", "https://jellyfin.exemple.test", None),
        NOW + 5,
    );
    // La même adresse, écrite avec sa barre finale : elle remonte en tête, sans doublon.
    note_server(
        &mut accounts,
        &seen("5E0C-serveur", "http://192.168.1.10:8096", Some("")),
        NOW + 9,
    );
    let servers = direct_servers(&accounts);
    assert_eq!(
        servers.len(),
        1,
        "le même serveur sous deux écritures de son identifiant"
    );
    let server = &servers[0];
    assert_eq!(
        (server.name.as_deref(), server.version.as_deref(), server.last_used_at),
        (Some("Salon"), Some("10.11.2"), NOW + 9)
    );
    assert_eq!(server.server_url, "http://192.168.1.10:8096");
    assert_eq!(server.other_urls, vec!["https://jellyfin.exemple.test".to_owned()]);
    // Connu sans compte : il se propose quand même à qui veut se connecter.
    assert_eq!(server.accounts, 0);

    // Jamais plus de cinq adresses par serveur : les plus anciennes partent.
    for index in 0..8 {
        note_server(
            &mut accounts,
            &seen("5e0cserveur", &format!("http://adresse-{index}.test"), None),
            NOW + 20,
        );
    }
    let server = &direct_servers(&accounts)[0];
    assert_eq!(
        (server.server_url.as_str(), server.other_urls.len()),
        ("http://adresse-7.test", 4)
    );
}

#[test]
fn servers_are_listed_most_recently_used_first_then_by_name() {
    let mut accounts = DeviceAccounts::default();
    note_server(&mut accounts, &seen("b", "http://b.test", Some("Bureau")), NOW);
    note_server(&mut accounts, &seen("a", "http://a.test", Some("Atelier")), NOW);
    note_server(&mut accounts, &seen("c", "http://c.test", Some("Cave")), NOW + 1);
    let servers = direct_servers(&accounts);
    let names: Vec<Option<&str>> = servers.iter().map(|server| server.name.as_deref()).collect();
    assert_eq!(names, vec![Some("Cave"), Some("Atelier"), Some("Bureau")]);
}

#[test]
fn a_document_from_before_the_servers_draws_them_from_its_accounts() {
    let mut accounts = two_accounts();
    accounts.servers.clear();
    let text = write_device_accounts(&accounts).replace("\"signedIn\":true,", "");
    let read = read_device_accounts(Some(&text));
    // Un compte d'avant est connecté (il avait son jeton au coffre).
    assert!(read.accounts.iter().all(|account| account.signed_in));
    let servers = direct_servers(&read);
    assert_eq!(servers.len(), 1);
    assert_eq!(
        (servers[0].server_url.as_str(), servers[0].accounts),
        ("http://jellyfin.test:8096", 2)
    );
}

#[test]
fn signing_out_keeps_the_tile_and_the_pin_but_not_the_token() {
    let accounts = with_pin(two_accounts(), "bbbb2222", "4071");
    let change = sign_out_account(accounts, &reference("BBBB-2222"));
    assert_eq!(change.accounts.accounts.len(), 2, "la tuile reste");
    let lea = change.accounts.find(&reference("bbbb2222")).expect("Léa");
    assert!(!lea.signed_in && lea.pin.is_some());
    assert!(matches!(
        change.effects.as_slice(),
        [AccountEffect::ForgetToken { .. }, AccountEffect::Deactivate]
    ));
    assert_eq!(change.accounts.active, None);
    // Déjà déconnectée : rien de plus.
    assert!(
        sign_out_account(change.accounts.clone(), &reference("bbbb2222"))
            .effects
            .is_empty()
    );

    // La choisir mène à la connexion, sans son code local : le mot de passe prouve plus.
    let opening = open_account(
        change.accounts.clone(),
        &reference("bbbb2222"),
        None,
        true,
        true,
        &TestHasher,
        NOW + 60,
    );
    assert_eq!(
        opening.accounts, change.accounts,
        "rien n'est retenu tant qu'on n'est pas reconnecté"
    );
    let Ok(AccountEffect::SignIn { server_url, name, .. }) = opening.outcome else {
        panic!("la connexion était attendue");
    };
    assert_eq!(
        (server_url.as_str(), name.as_str()),
        ("http://jellyfin.test:8096", "Léa")
    );

    // Se reconnecter : de nouveau ouverte, son code local toujours là.
    let back = remember_account(change.accounts, &signed_in("bbbb2222", "Léa"), NOW + 90).accounts;
    let lea = back.find(&reference("bbbb2222")).expect("Léa");
    assert!(lea.signed_in && lea.pin.is_some());
    assert_eq!(back.accounts.len(), 2);
}

#[test]
fn a_signed_out_account_never_opens_alone() {
    // Un seul compte, déconnecté : l'écran de connexion, pas une reprise.
    let one = remember_account(DeviceAccounts::default(), &signed_in("aaaa1111", "Tom"), NOW).accounts;
    let out = sign_out_account(one, &reference("aaaa1111")).accounts;
    assert_eq!(direct_launch(&out, NOW), DirectLaunch::SignIn);
    // Un document qui le dirait encore « en cours » : l'entrée est oubliée à la lecture.
    let text = write_device_accounts(&out).replace(
        "\"active\":null",
        "\"active\":{\"serverId\":\"5E0C-serveur\",\"userId\":\"aaaa1111\"}",
    );
    assert_eq!(read_device_accounts(Some(&text)).active, None);
    // Sa tuile dit qu'il faut se connecter.
    assert!(!direct_picker(&out, NOW).profiles[0].signed_in);
}

#[test]
fn forgetting_a_server_names_the_accounts_that_go_with_it() {
    let mut elsewhere = signed_in("cccc3333", "Zoé");
    elsewhere.server_id = "AUTRE".to_owned();
    elsewhere.server_url = "https://ailleurs.test".to_owned();
    let mut accounts = remember_account(two_accounts(), &elsewhere, NOW + 10).accounts;
    let gone = forget_server(&mut accounts, "5e0c-SERVEUR");
    assert_eq!(gone.len(), 2);
    let left: Vec<String> = direct_servers(&accounts)
        .into_iter()
        .map(|server| server.server_url)
        .collect();
    // Les comptes s'oublient ensuite un à un (leur jeton avec) : d'ici là, leur serveur se déduit encore d'eux.
    assert!(left.contains(&"https://ailleurs.test".to_owned()));
    let mut rest = accounts;
    for account in gone {
        rest = forget_account(rest, &account).accounts;
    }
    assert_eq!(direct_servers(&rest).len(), 1);
}
