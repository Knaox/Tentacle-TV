# À tester sous Windows — le profil d'Electron repris par le bureau Rust

Axe `win-profil`, 06/12/2026. À faire une fois, avant le passage d'un PC encore sous Electron ; un PC déjà passé au bureau
Rust n'a plus rien à y vérifier.

Electron ne vivait sous Windows que par le paquet MSIX du Microsoft Store (famille
`DamienROUGE.Tentacle_nc896ct3kqbem`) et rangeait tout dans `%APPDATA%\com.tentacle.media`, que Windows range
en réalité dans `%LOCALAPPDATA%\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media`.
Le bureau Rust est le MÊME paquet : mis à jour par le Store, il ouvre le même dossier et reprend, une seule fois,
ce que savait Electron — session (sans reconnexion), compte et profil de la Famille en cours, réglages, préférences
de pistes, nouveautés vues, dossier des titres gardés — comme sous macOS (`profile_import/`). Electron n'a jamais
rien chiffré pour l'app (pas de `safeStorage`) : rien à déchiffrer. Ses fichiers sont LUS, jamais modifiés.
Éprouvé sur le Mac : faux profil Windows (`profile_import/windows_tests.rs`), compilation croisée de la reprise
(clippy `-D warnings`). **Jamais lancé sous Windows.**

⚠️ Un `Tentacle.exe` lancé HORS du paquet (zip, `cargo build`, MSIX décompressé) écrit sans `--user-data=` dans le
VRAI `%APPDATA%\com.tentacle.media`, que le paquet du Store verrait ensuite par-dessus le sien : hors du paquet,
toujours `--user-data=`.

Avant (une fois) : Tentacle TV **1.42 du Microsoft Store** (Electron), connecté. Note ce qu'il montre : le serveur,
le compte, le profil de la Famille en cours (avatar en haut), la langue, une préférence de pistes (Réglages ›
Lecture), un titre gardé hors ligne. Puis **quitte-le** (zone de notification › Quitter) :
`Get-Process "Tentacle TV" -ErrorAction SilentlyContinue` ne doit rien rendre.

### Essai A — sur une COPIE du profil (sans risque, avant toute livraison Windows)

```powershell
$pkg = "$env:LOCALAPPDATA\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media"
$copie = "$env:TEMP\tentacle-reprise\com.tentacle.media"
```

| # | Geste | Attendu |
|---|---|---|
| W-1 | `Test-Path "$pkg\Local Storage\leveldb"`, puis `Test-Path "$env:APPDATA\com.tentacle.media"` | `True`, puis `False` le plus souvent (`True` : un reste de l'app Tauri d'avant — dis-le : la copie ci-dessous n'en prend alors qu'une part) |
| W-2 | `robocopy $pkg $copie /E /XD Cache "Code Cache" GPUCache DawnGraphiteCache DawnWebGPUCache` | la copie, `downloads\` compris (sa taille : `"{0:N1} Go" -f ((Get-ChildItem $pkg -Recurse -File \| Measure-Object Length -Sum).Sum/1GB)`) |
| W-3 | Le bureau Rust, dans `$rust` : l'artefact `tentacle-tv-msix` d'un run Windows de `desktop.yml` (`Copy-Item TentacleTV.msix t.zip; Expand-Archive t.zip .\tentacle-rust; $rust = ".\tentacle-rust"`), ou construit sur ce PC (prérequis plus haut ; Git Bash à la racine du dépôt : `TENTACLE_WINDOWS_FORMAT=zip bash apps/desktop/packaging/windows/package.sh`, puis `$rust = "$env:USERPROFILE\.cache\tentacle-desktop\dist\windows-x64\Tentacle"`) | `$rust` contient `Tentacle.exe`, `libmpv-2.dll`, `build-info.json` |
| W-4 | `$env:RUST_LOG="info"; & "$rust\Tentacle.exe" --user-data=$copie` | le journal (`$copie\logs\tentacle-gpui.log`) dit `[reprise] profil repris : {… "electron":"read" … "session":"electron" … "failed":0 …}` ; l'app s'ouvre sur l'accueil, **sans écran de connexion** |
| W-5 | Regarder | même serveur, même compte, **même profil de la Famille** en cours ; la langue, les préférences de pistes et les réglages d'Electron ; les nouveautés de la 1.50 une fois (Electron avait vu la 1.42) |
| W-6 | Hors ligne | les titres gardés dans Electron sont listés et se lisent réseau coupé (un dossier des médias choisi ailleurs dans Electron reste le même) |
| W-7 | Quitter, relancer la commande de W-4 | toujours connecté ; aucune nouvelle ligne `[reprise]` (une seule fois) |
| W-8 | `(Get-Content "$copie\tentacle-store.json" \| ConvertFrom-Json).tentacle_profile_import` | le marqueur de la reprise (aucun secret) ; le jeton n'est PAS dans ce fichier, il est dans `tentacle-vault.json` à côté |
| W-9 | `Remove-Item -Recurse -Force "$env:TEMP\tentacle-reprise"` (et `.\tentacle-rust`, `t.zip` s'ils viennent de l'artefact) | le PC comme avant ; Electron n'a pas été touché |

### Essai B — le vrai chemin, à la première livraison Windows (le Store)

Electron 1.42 du Store installé et connecté, l'état noté comme plus haut. Le Store le met à jour vers le bureau Rust
(comment la version arrive : section de l'axe `win-maj`). Ouvrir Tentacle TV depuis le menu Démarrer.

| # | Geste | Attendu |
|---|---|---|
| W-10 | Premier lancement | comme W-4 à W-6 : accueil sans connexion, même compte, même profil de la Famille, mêmes réglages, titres gardés présents |
| W-11 | `Get-ChildItem $pkg` | `tentacle-store.json`, `tentacle-vault.json`, `tentacle-core.db` APPARUS à côté de `Local Storage`, `Local State` et `tentacle-local.db` d'Electron, toujours là ; `backups\` si la base du hors ligne a changé de palier ; le marqueur se lit comme en W-8 avec `$pkg` |
| W-12 | Quitter, relancer | toujours connecté, rien de repris deux fois |

Si quelque chose manque : le marqueur (W-8), et `$pkg\logs\tentacle-gpui.log` (lignes `[reprise]`).
