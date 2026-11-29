//! Le mode direct, prouvé par scénarios : plusieurs comptes sur l'appareil,
//! « Qui regarde ? » entre eux, le code PIN local et ses blocages.

use super::*;

/// 2026-11-12T15:00:00.000Z.
pub const NOW: i64 = 1_794_495_600_000;
pub const MINUTE: i64 = 60_000;

/// Une empreinte d'ESSAI (aucune cryptographie) : elle ne garde pas le code tel quel.
pub struct TestHasher;

impl PinHasher for TestHasher {
    fn seal(&self, pin: &str) -> String {
        format!(
            "test${}",
            pin.bytes()
                .map(|digit| (b'9' - digit + b'a') as char)
                .collect::<String>()
        )
    }
    fn matches(&self, pin: &str, verifier: &str) -> bool {
        self.seal(pin) == verifier
    }
}

pub fn signed_in(user_id: &str, name: &str) -> SignedIn {
    SignedIn {
        server_id: "5E0C-serveur".to_owned(),
        server_url: "http://jellyfin.test:8096".to_owned(),
        user_id: user_id.to_owned(),
        name: name.to_owned(),
        image_tag: None,
        is_administrator: false,
        server_name: None,
        server_version: None,
    }
}

pub fn reference(user_id: &str) -> AccountRef {
    AccountRef {
        server_id: "5e0cserveur".to_owned(),
        user_id: user_id.to_owned(),
    }
}

/// La référence telle que le document la garde (l'écriture de la connexion).
fn stored(user_id: &str) -> AccountRef {
    AccountRef {
        server_id: "5E0C-serveur".to_owned(),
        user_id: user_id.to_owned(),
    }
}

/// Deux comptes mémorisés : Léa (ouverte en dernier) et Tom.
pub fn two_accounts() -> DeviceAccounts {
    let first = remember_account(DeviceAccounts::default(), &signed_in("AAAA-1111", "Tom"), NOW).accounts;
    remember_account(first, &signed_in("bbbb2222", "Léa"), NOW + 1).accounts
}

pub fn with_pin(accounts: DeviceAccounts, user_id: &str, pin: &str) -> DeviceAccounts {
    let change = set_local_pin(accounts, &reference(user_id), Some(pin), None, &TestHasher, NOW);
    assert_eq!(change.outcome, Ok(true));
    change.accounts
}

#[test]
fn a_sign_in_is_remembered_once_whatever_the_id_spelling() {
    let accounts = two_accounts();
    assert_eq!(accounts.accounts.len(), 2);
    // Le même compte, identifiant en d'autres casse et tirets : mis à jour, pas doublé.
    let mut again = signed_in("aaaa1111", "Thomas");
    again.is_administrator = true;
    let change = remember_account(with_pin(accounts, "aaaa1111", "1234"), &again, NOW + 5);
    assert_eq!(change.accounts.accounts.len(), 2);
    let tom = change.accounts.find(&reference("AAAA-1111")).expect("Tom est mémorisé");
    assert_eq!(
        (tom.name.as_str(), tom.is_administrator, tom.added_at, tom.last_used_at),
        ("Thomas", true, NOW, NOW + 5)
    );
    // Se reconnecter par son mot de passe garde le code PIN local, et ouvre le compte.
    assert!(tom.pin.is_some());
    assert_eq!(change.accounts.active, Some(tom.reference()));
    assert_eq!(
        change.effects,
        vec![AccountEffect::Activate {
            account: tom.reference(),
            vault_key: "tentacle_account_token:5e0cserveur:aaaa1111".to_owned(),
        }]
    );
}

#[test]
fn the_stored_document_holds_no_secret_and_reads_back() {
    let accounts = with_pin(two_accounts(), "bbbb2222", "4071");
    let stored = write_device_accounts(&accounts);
    assert!(!stored.contains("4071"), "le code PIN n'est jamais gardé en clair");
    assert!(!stored.to_lowercase().contains("token"), "aucun jeton dans le document");
    assert_eq!(read_device_accounts(Some(&stored)), accounts);
}

#[test]
fn an_unreadable_document_is_no_account_never_an_error() {
    for raw in [
        None,
        Some(""),
        Some("pas du json"),
        Some("[]"),
        Some(r#"{"v":2,"accounts":[]}"#),
    ] {
        assert_eq!(read_device_accounts(raw), DeviceAccounts::default());
    }
    // Une entrée abîmée est sautée, un doublon ne compte qu'une fois, et un
    // compte en cours qui n'est plus dans la liste est oublié.
    let raw = r#"{"v":1,"accounts":[
        {"serverId":"s","serverUrl":"http://a","userId":"u1","name":"Un","addedAt":1,"lastUsedAt":2},
        {"serverId":"s","userId":"u2"},
        {"serverId":"S","serverUrl":"http://a","userId":"U-1","name":"Double","addedAt":3,"lastUsedAt":4}
    ],"active":{"serverId":"s","userId":"parti"},"stay":{"account":{"serverId":"s","userId":"u1"},"hasPin":false}}"#;
    let read = read_device_accounts(Some(raw));
    assert_eq!(
        read.accounts
            .iter()
            .map(|account| account.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Un"]
    );
    assert_eq!(read.active, None);
    assert!(read.stay.is_some());
}

#[test]
fn launch_asks_who_is_watching_from_two_accounts() {
    assert_eq!(direct_launch(&DeviceAccounts::default(), NOW), DirectLaunch::SignIn);
    let one = remember_account(DeviceAccounts::default(), &signed_in("aaaa1111", "Tom"), NOW).accounts;
    assert_eq!(
        direct_launch(&one, NOW),
        DirectLaunch::Resume {
            account: stored("aaaa1111")
        }
    );
    let two = two_accounts();
    assert_eq!(direct_launch(&two, NOW), DirectLaunch::Picker);
    let picker = direct_picker(&two, NOW);
    assert!(picker.picker_required && !picker.stay_checked);
    assert_eq!(
        picker
            .profiles
            .iter()
            .map(|profile| (profile.name.as_str(), profile.current))
            .collect::<Vec<_>>(),
        vec![("Tom", false), ("Léa", true)]
    );
}

#[test]
fn a_remembered_account_opens_alone_until_it_is_locked_or_its_pin_changes() {
    let accounts = with_pin(two_accounts(), "aaaa1111", "1234");
    // Tom choisi, case cochée : son code est demandé, puis l'appareil le retient.
    let opened = open_account(
        accounts,
        &reference("aaaa1111"),
        Some("1234"),
        true,
        true,
        &TestHasher,
        NOW,
    );
    assert!(opened.outcome.is_ok());
    assert_eq!(
        direct_launch(&opened.accounts, NOW + 1),
        DirectLaunch::Resume {
            account: stored("AAAA-1111")
        }
    );
    assert!(direct_picker(&opened.accounts, NOW).stay_checked);
    // Son code retiré : le choix ne vaut plus, la question revient.
    let removed = set_local_pin(
        opened.accounts.clone(),
        &reference("aaaa1111"),
        None,
        Some("1234"),
        &TestHasher,
        NOW,
    );
    assert_eq!(removed.outcome, Ok(false));
    assert_eq!(direct_launch(&removed.accounts, NOW), DirectLaunch::Picker);
    // « Changer de profil » oublie le compte retenu : le choix vaut pour UN profil.
    let left = leave_account(opened.accounts);
    assert_eq!(left.effects, vec![AccountEffect::Deactivate]);
    assert_eq!((left.accounts.active.clone(), left.accounts.stay.clone()), (None, None));
    assert_eq!(direct_launch(&left.accounts, NOW), DirectLaunch::Picker);
}

#[test]
fn forgetting_an_account_drops_its_token_and_its_pin_not_the_jellyfin_account() {
    let accounts = with_pin(two_accounts(), "bbbb2222", "4071");
    let change = forget_account(accounts, &reference("BBBB-2222"));
    assert_eq!(change.accounts.accounts.len(), 1);
    assert_eq!(
        change.effects,
        vec![
            AccountEffect::ForgetToken {
                account: AccountRef {
                    server_id: "5E0C-serveur".to_owned(),
                    user_id: "bbbb2222".to_owned()
                },
                vault_key: "tentacle_account_token:5e0cserveur:bbbb2222".to_owned(),
            },
            AccountEffect::Deactivate,
        ]
    );
    // Un compte inconnu : rien ne change.
    let same = forget_account(change.accounts.clone(), &reference("inconnu"));
    assert_eq!((same.accounts, same.effects.len()), (change.accounts, 0));
}

#[test]
fn the_device_knows_its_servers_most_recently_used_first() {
    let mut elsewhere = signed_in("cccc3333", "Zoé");
    elsewhere.server_id = "AUTRE".to_owned();
    elsewhere.server_url = "https://ailleurs.test".to_owned();
    let accounts = remember_account(two_accounts(), &elsewhere, NOW + 10).accounts;
    let servers = direct_servers(&accounts);
    let seen: Vec<(&str, usize)> = servers
        .iter()
        .map(|server| (server.server_url.as_str(), server.accounts))
        .collect();
    assert_eq!(
        seen,
        vec![("https://ailleurs.test", 1), ("http://jellyfin.test:8096", 2)]
    );
    // Le même compte sur deux serveurs : deux tuiles, deux clés.
    let picker = direct_picker(&accounts, NOW);
    assert_eq!(picker.profiles.len(), 3);
    assert!(direct_servers(&DeviceAccounts::default()).is_empty());
}

#[test]
fn with_every_account_signed_out_the_device_asks_to_sign_in_never_who_is_watching() {
    // F-20 : deux comptes connectés ; l'un se déconnecte — « Qui regarde ? » reste (il y paraît
    // déconnecté, le choisir mène à la connexion) ; le second aussi — plus de choix de profils.
    let two = two_accounts();
    let one_out = sign_out_account(two, &reference("aaaa1111")).accounts;
    assert_eq!(direct_launch(&one_out, NOW), DirectLaunch::Picker);
    assert_eq!(
        super::picker::reconnect_candidate(&one_out),
        None,
        "un compte est encore connecté"
    );
    let tom = direct_picker(&one_out, NOW)
        .profiles
        .into_iter()
        .find(|profile| profile.name == "Tom")
        .expect("Tom reste montré");
    assert!(!tom.signed_in && !tom.current);
    let opening = open_account(
        one_out.clone(),
        &reference("aaaa1111"),
        None,
        false,
        false,
        &TestHasher,
        NOW,
    );
    assert!(
        matches!(opening.outcome, Ok(AccountEffect::SignIn { .. })),
        "déconnecté, il ne s'ouvre plus sans se reconnecter"
    );

    let all_out = sign_out_account(one_out, &reference("bbbb2222")).accounts;
    assert_eq!(direct_launch(&all_out, NOW), DirectLaunch::SignIn);
    // Même avec une tuile de la Famille absente de l'appareil.
    assert_eq!(direct_launch_with(&all_out, 1, NOW), DirectLaunch::SignIn);
    // La connexion se propose au dernier compte employé.
    let last = super::picker::reconnect_candidate(&all_out).expect("un compte à reconnecter");
    assert_eq!(last.name, "Léa");
    assert_eq!(super::picker::reconnect_candidate(&DeviceAccounts::default()), None);
}
