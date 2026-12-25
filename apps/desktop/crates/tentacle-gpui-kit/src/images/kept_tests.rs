use super::*;

const POSTER: &str = "https://chez.moi/Items/42/Images/Primary?fillWidth=400&tag=abc";

#[test]
fn only_an_image_that_cannot_change_is_kept() {
    assert!(lasting(POSTER).is_some());
    assert!(lasting("https://image.tmdb.org/t/p/w342/x.jpg").is_some());
    assert_eq!(
        lasting("https://chez.moi/Items/42/Images/Primary"),
        None,
        "sans version"
    );
    assert_eq!(
        lasting("https://chez.moi/Items/42/Images/Primary?tag="),
        None,
        "version vide"
    );
    // Une extension peut rendre une autre image à chaque compte : jamais gardée, version ou non.
    assert_eq!(lasting("https://chez.moi/api/plugins/x/logo.png?w=2"), None);
    assert_eq!(lasting("https://chez.moi/api/plugins/x/logo.png?tag=1"), None);
    assert_eq!(
        lasting("https://chez.moi/api/plugins/x/Items/42/Images/Primary?tag=1"),
        None
    );
    assert_eq!(lasting("https://chez.moi/une/autre/image?tag=1"), None);
    assert!(lasting("https://chez.moi/api/music/artwork/7?tag=t").is_some());
    // Un site qui se fait passer pour TMDB dans son chemin n'en est pas un.
    assert_eq!(lasting("https://ailleurs.test/https://image.tmdb.org/t/p/x.jpg"), None);
}

#[test]
fn a_new_sign_in_finds_the_same_image_and_no_token_is_written() {
    let signed = |key: &str, token: &str| lasting(&format!("{POSTER}&{key}={token}")).expect("versionnée");
    assert_eq!(signed("api_key", "un"), signed("ApiKey", "deux"));
    assert_eq!(signed("api_key", "un"), lasting(POSTER).expect("versionnée"));
    assert!(!signed("api_key", "SECRET").contains("SECRET"));
}

#[test]
fn another_version_another_size_or_another_account_is_another_image() {
    let base = lasting(POSTER);
    for other in [
        "https://chez.moi/Items/42/Images/Primary?fillWidth=400&tag=abd",
        "https://chez.moi/Items/42/Images/Primary?fillWidth=800&tag=abc",
        "https://chez.moi/Items/43/Images/Primary?fillWidth=400&tag=abc",
        "https://chez.moi/Items/42/Images/Logo?fillWidth=400&tag=abc",
    ] {
        assert_ne!(lasting(other), base, "{other}");
    }
    let photo = |user: &str| lasting(&format!("https://chez.moi/Users/{user}/Images/Primary?tag=t"));
    assert_ne!(photo("moi"), photo("toi"));
}

#[test]
fn it_never_fills_a_disk() {
    const GB: u64 = 1024 * 1024 * 1024;
    assert_eq!(budget(Some(86 * GB)), MOST);
    assert_eq!(budget(Some(5 * GB)), 5 * GB / SHARE);
    assert_eq!(budget(Some(0)), 0);
    assert_eq!(budget(None), MOST);
}

#[test]
fn a_file_that_is_no_image_goes_away() {
    let dir = std::env::temp_dir().join(format!("tentacle-kept-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("dossier d'essai");
    let (good, bad) = (dir.join("a.img"), dir.join("b.img"));
    let mut png = Vec::new();
    image::RgbaImage::new(2, 2)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("encodée");
    fs::write(&good, &png).expect("écrit");
    fs::write(&bad, b"<html>panne</html>").expect("écrit");
    assert_eq!(read_file(&good).as_deref(), Some(png.as_slice()));
    assert_eq!(read_file(&bad), None);
    assert!(!bad.exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_image_of_jellyfin_is_the_same_by_either_way() {
    let through = lasting("https://chez.moi/api/jellyfin/Items/42/Images/Primary?fillWidth=400&tag=abc&ApiKey=x");
    let direct = lasting("http://192.168.1.2:8096/jellyfin/Items/42/Images/Primary?fillWidth=400&tag=abc&api_key=y");
    assert_eq!(through, direct);
    assert_eq!(direct, lasting(POSTER));
    // Ce que Jellyfin ne nomme pas garde son serveur.
    let art = |server: &str| lasting(&format!("https://{server}/api/music/artwork/7?tag=t"));
    assert_ne!(art("chez.moi"), art("ailleurs.test"));
}
