# Changelog — Desktop (macOS + Windows + Linux)

Blocs `## [X.Y.Z]` avec `### FR` / `### EN`. Lu par `.github/workflows/desktop.yml` :
Mac App Store / TestFlight (max 4000 caractères), Microsoft Store (max 1500),
Release GitHub Linux (illimité). Une seule version pour les trois OS
(`versions.json` → `desktop`), un seul tag `desktop-vX.Y.Z`.
Variante par canal : un bloc `## [mac-X.Y.Z]` remplace le bloc nu pour App
Store Connect uniquement (`asc-release-notes.mjs`, CHANNEL=mac) — utile quand
les notes Apple doivent rester génériques. Même mécanique pour
`## [win-X.Y.Z]`, lu par le Microsoft Store (`msstore-submit.mjs`, CHANNEL=win
par défaut) : il sert quand les trois OS ne partent PAS du même point. C'est le
cas en 1.20.10 — la 1.20.9 est arrivée sur le Microsoft Store, nulle part
ailleurs, donc Windows ne reçoit que les correctifs qui ont suivi, là où macOS
et Linux reçoivent l'ensemble.

## [1.60.2]
<!-- Correctifs depuis la 1.60.1 stable. Partie d'abord pour Linux seul (cran test, 28/12) : c'est là que vit le canal bêta. -->
### FR
- Accueil : le bandeau réglé sur « Pour vous » montre des titres de votre bibliothèque, même quand aucune recommandation n'en vient
- Accueil : deux réglages changés coup sur coup sont gardés tous les deux
- Bibliothèques : quand l'une d'elles ne s'ouvre pas, l'app le dit et propose « Réessayer », au lieu de charger sans fin
- Linux : l'app en version bêta reçoit aussi les versions stables, et reste sur le canal bêta

### EN
- Home: the banner set to “For you” shows titles from your library, even when none of the recommendations come from it
- Home: two settings changed one right after the other are both kept
- Libraries: when one fails to open, the app says so and offers “Retry” instead of loading forever
- Linux: the beta app now receives stable versions too, and stays on the beta channel

## [mac-1.60.1]
<!-- Bloc Mac : la 1.60.0 n'y est jamais sortie. Ce bloc passe en tête, celui de la 1.60.0 le suit tout seul (notes cumulées depuis la version en vente) : pas de « correctif de la 1.60 » pour qui ne l'a pas eue. -->
### FR
- Lecture : un film aux sous-titres en images (Blu-ray, DVD, télévision) se lit directement ; votre serveur ne convertit plus tout le film pour les afficher, et le HDR comme le Dolby Vision sont conservés
- Watch Together : dans l'Affinité, l'avis d'un titre qui vous plaît à tous s'affiche au-dessus de l'affiche
- Bibliothèques rangées par couleur : les couleurs restent en mémoire d'un lancement à l'autre

### EN
- Playback: a film with picture-based subtitles (Blu-ray, DVD, broadcast) now plays directly; your server no longer converts the whole film to show them, and HDR and Dolby Vision are preserved
- Watch Together: in Affinity, the notice for a title you all like shows above the poster
- Libraries sorted by color: colors are remembered from one launch to the next

## [1.60.1]
<!-- Bloc nu : Linux et Microsoft Store. Un correctif rapide de la 1.60.0 ; le Mac a le sien. -->
### FR
- Correctif rapide de la version 1.60
- Lecture : un film aux sous-titres en images (Blu-ray, DVD, télévision) se lit directement ; votre serveur ne convertit plus tout le film pour les afficher, et le HDR comme le Dolby Vision sont conservés
- Bibliothèques rangées par couleur : les couleurs restent en mémoire, elles ne sont plus recalculées à chaque lancement
- Watch Together : dans l'Affinité, l'avis d'un titre qui vous plaît à tous passe au-dessus de l'affiche, plus derrière

### EN
- Hotfix for version 1.60
- Playback: a film with picture-based subtitles (Blu-ray, DVD, broadcast) now plays directly; your server no longer converts the whole film to show them, and HDR and Dolby Vision are preserved
- Libraries sorted by color: colors are remembered instead of being worked out again at every launch
- Watch Together: in Affinity, the notice for a title you all like now shows above the poster, no longer behind it

## [mac-1.60.0]
<!-- Bloc Mac : TestFlight et App Store Connect. La refonte du bureau ; textes des nouveautés validés par Damien (24/12). Rien sur les extensions. -->
### FR
- Tentacle fait peau neuve : tout est redessiné, et ce sont vos films qui donnent les couleurs
- Une affiche s'ouvre sous la souris : sur l'accueil, la carte se déroule, ses voisines s'écartent, et la bande-annonce joue dedans quand il y en a une
- Regardez ensemble, dans votre salle : chacun a son fauteuil, vous discutez à côté, et le film part pour tout le monde en même temps, aussi en connexion directe à Jellyfin
- Un lecteur qui s'efface : la barre n'est plus qu'un trait fin, les épisodes se choisissent sur de grandes images
- Combien de temps avez-vous ? Réglez la durée de votre soirée : seuls les titres qui tiennent dedans restent allumés
- Rangez vos films par couleur : votre bibliothèque devient un arc-en-ciel
- Téléchargements : l'avancement total, et chaque titre avec le sien
- Ma liste se trie par recommandation (serveur Tentacle 1.60)
- Une coupure de réseau ne quitte plus le film : la lecture reprend au même endroit

### EN
- Tentacle has a whole new look: everything is redesigned, and your films set the colours
- A poster opens under the mouse: on the home screen the card unfolds, its neighbours move aside, and the trailer plays inside when there is one
- Watch together, in your own room: everyone has a seat, you chat on the side, and the film starts for everybody at once, also when connected directly to Jellyfin
- A player that steps back: the bar is now a thin line, and episodes are picked from large pictures
- How much time do you have? Set the length of your evening: only the titles that fit stay lit
- Sort your films by colour: your library becomes a rainbow
- Downloads: the overall progress, and each title with its own
- My list can be sorted by recommendation (Tentacle server 1.60)
- A network drop no longer closes the film: playback resumes at the same spot

## [1.60.0]
<!-- Bloc nu : Linux et Microsoft Store (≤ 1 500 caractères par langue). La refonte du bureau. Rien sur les extensions. -->
### FR
- Tentacle fait peau neuve : tout est redessiné, et ce sont vos films qui donnent les couleurs
- Une affiche s'ouvre sous la souris : sur l'accueil, la carte se déroule, ses voisines s'écartent, et la bande-annonce joue dedans quand il y en a une
- Regardez ensemble, dans votre salle : chacun a son fauteuil, vous discutez à côté, et le film part pour tout le monde en même temps, aussi en connexion directe à Jellyfin
- Un lecteur qui s'efface : la barre n'est plus qu'un trait fin, les épisodes se choisissent sur de grandes images
- Combien de temps avez-vous ? Réglez la durée de votre soirée : seuls les titres qui tiennent dedans restent allumés
- Rangez vos films par couleur : votre bibliothèque devient un arc-en-ciel
- Téléchargements : l'avancement total, et chaque titre avec le sien
- Ma liste se trie par recommandation (serveur Tentacle 1.60)
- Une coupure de réseau ne quitte plus le film : la lecture reprend au même endroit

### EN
- Tentacle has a whole new look: everything is redesigned, and your films set the colours
- A poster opens under the mouse: on the home screen the card unfolds, its neighbours move aside, and the trailer plays inside when there is one
- Watch together, in your own room: everyone has a seat, you chat on the side, and the film starts for everybody at once, also when connected directly to Jellyfin
- A player that steps back: the bar is now a thin line, and episodes are picked from large pictures
- How much time do you have? Set the length of your evening: only the titles that fit stay lit
- Sort your films by colour: your library becomes a rainbow
- Downloads: the overall progress, and each title with its own
- My list can be sorted by recommendation (Tentacle server 1.60)
- A network drop no longer closes the film: playback resumes at the same spot

## [mac-1.52.0]
<!-- Bloc Mac : App Store Connect seulement. Retours du 11/12 (« voir en tant que », import de playlist) et du 12/12 (photos, playlist partagée, Affinité, hors ligne, bibliothèque). Rien sur les extensions ; la case bêta est Linux seulement. -->
### FR
- « Voir en tant que » : la pastille « Quitter », en bas de la fenêtre, vous ramène à votre compte sans vous déconnecter
- Octave : l'import d'une playlist fonctionne aussi en « voir en tant que » (serveur Tentacle 1.52) ; un import refusé le dit, au lieu d'annoncer que le serveur ne répond pas
- Octave : un titre ajouté à une playlist partagée entre en tête, comme dans vos propres playlists, ou au bout selon son réglage « Nouveaux titres » (serveur Tentacle 1.52)
- Watch Together : dans l'Affinité, un clic sur la carte du dessus ouvre la fiche du titre ; de même dans « Affiner »
- Une photo de profil changée paraît aussitôt, sans redémarrer l'app, et hors ligne aussi ; dans Watch Together, la photo de chaque membre suit ses changements (serveur Tentacle 1.52)
- Hors ligne : garder une saison ou une série ne reprend plus les épisodes déjà sur l'ordinateur ; la liste des épisodes suit ce que l'ordinateur garde et laisse décochés ceux déjà vus
- Bibliothèque : le curseur paraît dans la recherche, et les champs des filtres prennent le clic sur toute leur largeur
- Ouvrir « Plus » ne fait plus disparaître le dernier onglet de la barre
- Watch Together : le panneau dit en toutes lettres que votre groupe est ouvert sur un autre appareil

### EN
- "View as": the "Leave" pill at the bottom of the window takes you back to your account without signing out
- Octave: importing a playlist also works in "View as" (Tentacle server 1.52); a refused import says so, instead of claiming the server is not responding
- Octave: a track added to a shared playlist goes to the top, as in your own playlists, or to the bottom depending on its "New tracks" setting (Tentacle server 1.52)
- Watch Together: in Affinity, clicking the top card opens the title's page; the same goes for "Refine"
- A changed profile picture shows right away, without restarting the app, and offline too; in Watch Together, each member's picture follows their changes (Tentacle server 1.52)
- Offline: keeping a season or a series no longer fetches episodes already on the computer again; the episode list follows what the computer keeps and leaves those already watched unchecked
- Library: the cursor shows in the search field, and the filter fields take a click across their whole width
- Opening "More" no longer hides the last tab of the bar
- Watch Together: the panel says in plain words that your group is open on another device

## [1.52.0]
<!-- Bloc nu : Linux et Microsoft Store (≤ 1 500 caractères par langue). Retours du 11/12 et du 12/12 ; la case bêta est Linux seulement (Windows passe par le Store). -->
### FR
- « Voir en tant que » : la pastille « Quitter », en bas de la fenêtre, vous ramène à votre compte sans vous déconnecter
- Octave : l'import d'une playlist fonctionne aussi en « voir en tant que » (serveur Tentacle 1.52) ; un import refusé le dit, au lieu d'annoncer que le serveur ne répond pas
- Octave : un titre ajouté à une playlist partagée entre en tête, comme dans vos propres playlists, ou au bout selon son réglage « Nouveaux titres » (serveur Tentacle 1.52)
- Watch Together : dans l'Affinité, un clic sur la carte du dessus ouvre la fiche du titre ; de même dans « Affiner »
- Une photo de profil changée paraît aussitôt, sans redémarrer l'app, et hors ligne aussi ; dans Watch Together, la photo de chaque membre suit ses changements (serveur Tentacle 1.52)
- Hors ligne : garder une saison ou une série ne reprend plus les épisodes déjà sur l'ordinateur ; la liste des épisodes suit ce que l'ordinateur garde et laisse décochés ceux déjà vus
- Bibliothèque : le curseur paraît dans la recherche, et les champs des filtres prennent le clic sur toute leur largeur
- Ouvrir « Plus » ne fait plus disparaître le dernier onglet de la barre
- Linux : Réglages › Cet appareil › « Recevoir les versions bêta »

### EN
- "View as": the "Leave" pill at the bottom of the window takes you back to your account without signing out
- Octave: importing a playlist also works in "View as" (Tentacle server 1.52); a refused import says so, instead of claiming the server is not responding
- Octave: a track added to a shared playlist goes to the top, as in your own playlists, or to the bottom depending on its "New tracks" setting (Tentacle server 1.52)
- Watch Together: in Affinity, clicking the top card opens the title's page; the same goes for "Refine"
- A changed profile picture shows right away, without restarting the app, and offline too; in Watch Together, each member's picture follows their changes (Tentacle server 1.52)
- Offline: keeping a season or a series no longer fetches episodes already on the computer again; the episode list follows what the computer keeps and leaves those already watched unchecked
- Library: the cursor shows in the search field, and the filter fields take a click across their whole width
- Opening "More" no longer hides the last tab of the bar
- Linux: Settings › This device › "Receive beta versions"

## [mac-1.51.0]
<!-- Bloc Mac : App Store Connect seulement. Les correctifs Windows n'y entrent pas ; rien sur les extensions. -->
### FR
- Octave : un titre qui entre dans votre bibliothèque reste à sa place dans une playlist gardée hors ligne ; sa copie n'est remplacée qu'une fois la nouvelle prête
- Correctifs de sécurité

### EN
- Octave: a track that joins your library keeps its place in a playlist kept offline; its copy is replaced only once the new one is ready
- Security fixes

## [1.51.0]
<!-- Bloc nu : Linux et Microsoft Store (≤ 1 500 caractères par langue). Une version de correctifs (10/12). -->
### FR
- Windows : l'icône de Tentacle TV garde son chapeau de pirate dans la barre des tâches et dans Alt+Tab quand l'app est ouverte
- Windows : le pointeur de la souris disparaît avec les commandes du lecteur et revient au premier mouvement
- Windows : l'image dans l'image s'ouvre et se referme en douceur, et sa fenêtre se redimensionne facilement par ses bords et ses coins
- Octave : un titre qui entre dans votre bibliothèque reste à sa place dans une playlist gardée hors ligne ; sa copie n'est remplacée qu'une fois la nouvelle prête
- Correctifs de sécurité

### EN
- Windows: Tentacle TV's taskbar and Alt+Tab icon keeps its pirate hat while the app is open
- Windows: the mouse pointer hides with the player controls and comes back as soon as you move it
- Windows: picture-in-picture opens and closes smoothly, and its window is easy to resize by its edges and corners
- Octave: a track that joins your library keeps its place in a playlist kept offline; its copy is replaced only once the new one is ready
- Security fixes

## [mac-1.50.0]
<!-- Bloc Mac : App Store Connect seulement (jusqu'à ~3 800 caractères par langue). Tout ce qui change depuis le dernier bureau LIVRÉ (Electron 1.42.0 au Mac App Store ; 1.43.0 ailleurs, son bloc suit) : nouveautés et défauts de la 1.42.0 corrigés ; jamais les correctifs de la migration Rust (parité CEF/Electron). Rien sur les extensions. Vague 4J : la connexion rapide et la limite de profils (serveur 1.50.0, pas encore publié) et le retrait d'épisodes y entrent ; pas la reprise des données d'Electron (une mise à jour d'Electron gardait déjà tout), ni Octave hors ligne et la coche « vu » d'un épisode hors ligne (déjà en 1.42.0). -->
<!-- CONNEXION DIRECTE À JELLYFIN : à retirer si le paquet du store est compilé sans (desktop.yml, jellyfin_direct=false). -->
### FR
- **Une application entièrement nouvelle** — Tentacle TV pour Mac est réécrite en application native, sur un moteur commun refait en Rust : elle s'ouvre plus vite, chaque écran répond sans attendre, elle demande moins de mémoire, et le lecteur vidéo vit dans la même fenêtre que l'interface
- **Une refonte visuelle complète** — barre du haut, accueil et bannière, fiches, saisons et épisodes, bibliothèques et filtres, recherche, pages des personnes, Ma liste, Favoris, réglages et administration : nouvelles polices, nouvelles icônes, un lecteur aux commandes regroupées en capsules, des menus de pistes et de qualité plus clairs
- **Un thème clair refait** — plus doux et plus lisible, et les fiches ne se voilent plus de gris sous une image sombre
- **Liquid Glass natif sur macOS 26** — le vrai verre du système pour la barre, les menus et la recherche, lisible sur toutes les images, même les plus claires ; allumé d'office, il se coupe dans Réglages › Apparence
- **Connexion directe à Jellyfin** — pas de serveur Tentacle ? Connectez-vous directement à votre serveur Jellyfin, par mot de passe ou par Quick Connect, et retrouvez vos bibliothèques
- **Hors ligne, comme en ligne** — un titre gardé a la même fiche qu'en ligne : épisodes et leur avancement, résumés, acteurs et leurs photos ; et il se lit de la même façon : aperçu sur la barre de lecture, choix de l'épisode, « Passer l'intro » et « Passer le générique »
- Hors ligne, la reprise est exacte, épisode après épisode, et rien ne part au serveur pendant que vous regardez sans connexion, même s'il est joignable ; une série vue sur un autre appareil ne reprend plus à l'épisode 1
- **Épisodes sur l'ordinateur** — depuis la fiche d'une série, en ligne comme hors ligne, retirez de l'appareil un épisode ou toute une sélection ; hors ligne, une saison entière ou une sélection se marque vue ou non vue, et le serveur l'apprend au retour d'Internet
- **Musique** — la lecture aléatoire est retenue par playlist, d'une écoute à l'autre, même après avoir quitté l'application
- **Octave : des suggestions à la fin de vos playlists** — 5 titres suggérés s'affichent à part, sous les vôtres ; la lecture y passe d'elle-même quand la playlist se termine, puis 5 autres suivent ; « Lecture continue » se règle dans les Réglages d'Octave (serveur Tentacle 1.50)
- **Octave : Enrichir une playlist** — des titres à votre goût se glissent dans une playlist sans la modifier ; ajoutez-les à la playlist ou écartez-les d'un clic (serveur Tentacle 1.50)
- **Watch Together** — vos messages, GIF et emojis en bulles sur l'image ; au-delà du rythme permis, réactions et GIF patientent au lieu d'être perdus
- **Mises à jour** — « Ne plus m'informer des mises à jour » : seules les mises à jour importantes s'annoncent encore ; l'interrupteur se retrouve dans Réglages › Compte et sécurité › Cet appareil
- **Famille** — « Se déconnecter » est possible depuis un profil ; la fenêtre de déconnexion rappelle le serveur et propose d'oublier aussi ce serveur sur cet appareil
- **Connexion rapide** — connectez cet ordinateur sans mot de passe, par un code validé depuis un appareil déjà connecté, ou validez le code d'un autre appareil, et retrouvez vos appareils connectés (serveur Tentacle 1.50)
- Administration : le nombre de profils par famille se règle pour tout le serveur (serveur Tentacle 1.50)
- « Qui regarde ? » : un anneau tourne sur le profil choisi quand son ouverture prend du temps
- **Ma liste** — un titre marqué vu à la main en sort, comme après l'avoir regardé jusqu'au bout ; une série à qui il ne reste qu'un épisode s'y montre par cet épisode
- Vu, favori et Ma liste changent dès le clic ; marquer une saison entière répond aussitôt
- L'adresse du serveur s'affiche en entier, chemin compris
- Langues : la VFF ou la VFQ choisie est bien celle jouée ; « Forcés uniquement » n'affiche que les forcés
- Les aperçus des bandes-annonces ne repartent plus de zéro et ne démarrent plus sous un bouton
- Une page qui tarde à s'ouvrir le dit, par une barre fine en haut de la fenêtre

### EN
- **An all-new app** — Tentacle TV for Mac is rewritten as a native app, on a shared engine rebuilt in Rust: it opens faster, every screen responds right away, it needs less memory, and the video player lives in the same window as the interface
- **A complete visual redesign** — top bar, home and banner, title pages, seasons and episodes, libraries and filters, search, people pages, My List, Favorites, settings and administration: new fonts, new icons, a player with its controls grouped in capsules, clearer track and quality menus
- **A redone light theme** — softer and easier to read, and title pages no longer turn grey under a dark image
- **Native Liquid Glass on macOS 26** — the system's real glass for the top bar, menus and search, readable over every image, even the brightest; on by default, turn it off in Settings › Appearance
- **Direct connection to Jellyfin** — no Tentacle server? Sign in directly to your Jellyfin server, with a password or Quick Connect, and find your libraries
- **Offline, just like online** — a kept title has the same page as online: episodes and their progress, overviews, cast and their photos; and it plays the same way: previews on the seek bar, episode picker, "Skip intro" and "Skip credits"
- Offline, resuming is exact, episode after episode, and nothing goes to the server while you watch without a connection, even when it can be reached; a series watched on another device no longer restarts at episode 1
- **Episodes on your computer** — from a series page, online or offline, remove one episode or a whole selection from this device; offline, a whole season or a selection can be marked watched or unwatched, and the server learns it once you are back online
- **Music** — shuffle is remembered per playlist, from one listen to the next, even after quitting the app
- **Octave: suggestions at the end of your playlists** — 5 suggested tracks show separately, below your own; playback moves on to them when the playlist ends, then 5 more follow; "Autoplay" can be turned off in Octave settings (Tentacle server 1.50)
- **Octave: Enrich a playlist** — tracks you'll like slip into a playlist without changing it; add them to the playlist or dismiss them in one click (Tentacle server 1.50)
- **Watch Together** — your messages, GIFs and emoji pop up over the picture; past the allowed pace, reactions and GIFs wait instead of being dropped
- **Updates** — "Don't notify me about updates": only important updates are still announced; the switch lives in Settings › Account and security › This device
- **Family** — "Sign out" works from a profile; the sign-out window shows the server and offers to forget it on this device too
- **Quick Connect** — sign this computer in without a password, with a code approved from a device that is already signed in, or approve another device's code, and find your connected devices (Tentacle server 1.50)
- Administration: the number of profiles per family can be set for the whole server (Tentacle server 1.50)
- "Who's watching?": a ring spins on the chosen profile when it takes a while to open
- **My List** — a title marked as watched by hand leaves it, as after watching it to the end; a series with only one episode left shows that episode
- Watched, favorite and My List change as soon as you click; marking a whole season responds right away
- The server address shows in full, path included
- Languages: the chosen VFF or VFQ is the one that plays; "Forced only" shows only forced subtitles
- Trailer previews no longer restart from zero and no longer start under a button
- A page that is slow to open says so, with a thin bar at the top of the window

## [1.50.0]
<!-- Bloc nu : Linux et Microsoft Store (≤ 1 500 caractères par langue). Même règle que le bloc Mac, en plus court. -->
<!-- CONNEXION DIRECTE À JELLYFIN : à retirer si le paquet est compilé sans (desktop.yml, jellyfin_direct=false). -->
### FR
- **Une application entièrement nouvelle** — réécrite en application native sur un moteur refait en Rust : plus rapide à ouvrir, plus fluide, moins gourmande en mémoire, le lecteur dans la même fenêtre
- **Une refonte visuelle complète** — toutes les pages, nouvelles polices et icônes, un lecteur aux commandes en capsules, et un thème clair refait, plus doux et plus lisible
- **Connexion directe à Jellyfin** — sans serveur Tentacle, par mot de passe ou Quick Connect
- **Hors ligne, comme en ligne** — même fiche (épisodes, résumés, acteurs et photos), même lecture (aperçu sur la barre, choix de l'épisode, « Passer l'intro »), reprise exacte, et rien ne part au serveur
- **Octave** — à la fin d'une playlist, 5 titres suggérés s'enchaînent ; « Enrichir » y glisse des titres à votre goût ; l'aléatoire est retenu par playlist
- Watch Together : vos messages et GIF en bulles à l'écran
- **Mises à jour** — « Ne plus m'informer des mises à jour », réactivable dans Réglages › Compte et sécurité
- **Famille** — « Se déconnecter » depuis un profil, et oublier le serveur en partant
- **Connexion rapide** — sans mot de passe, par un code validé depuis un appareil déjà connecté (serveur Tentacle 1.50)
- Épisodes : retirez-en de l'appareil un ou toute une sélection depuis la fiche de la série ; hors ligne, une saison se marque vue ou non vue
- Ma liste : un titre marqué vu à la main en sort ; vu, favori et Ma liste changent dès le clic
- Une page qui tarde à s'ouvrir le dit, par une barre fine en haut de la fenêtre

### EN
- **An all-new app** — rewritten as a native app on an engine rebuilt in Rust: faster to open, smoother, lighter on memory, the player in the same window
- **A complete visual redesign** — every page, new fonts and icons, a player with its controls in capsules, and a redone light theme, softer and easier to read
- **Direct connection to Jellyfin** — no Tentacle server needed, with a password or Quick Connect
- **Offline, just like online** — the same page (episodes, overviews, cast and photos), the same playback (seek-bar previews, episode picker, "Skip intro"), exact resume, and nothing goes to the server
- **Octave** — at the end of a playlist, 5 suggested tracks play on; "Enrich" slips in tracks you'll like; shuffle is remembered per playlist
- Watch Together: your messages and GIFs pop up on screen
- **Updates** — "Don't notify me about updates", back on in Settings › Account and security
- **Family** — "Sign out" from a profile, and forget the server as you leave
- **Quick Connect** — no password, with a code approved from a device that is already signed in (Tentacle server 1.50)
- Episodes: remove one or a whole selection from this device from the series page; offline, a season can be marked watched or unwatched
- My List: a title marked as watched by hand leaves it; watched, favorite and My List change as soon as you click
- A page that is slow to open says so, with a thin bar at the top of the window

## [1.43.0]
<!-- Bloc nu : macOS, Linux et Microsoft Store (pas de bloc [mac-1.43.0] ni [win-1.43.0]). Lot « pg » d'Octave. Rien sur les extensions ni sur leur source de musique. -->
### FR
- **Octave : des playlists de plusieurs milliers de titres** — l'import n'est plus limité : la playlist arrive en entier, chaque titre avec sa pochette et son album (serveur Tentacle 1.43)
- Octave : une grande playlist importée s'affiche et se met à jour sans ralentir l'application

### EN
- **Octave: playlists of several thousand songs** — import is no longer limited: the playlist comes in whole, each song with its cover and album (Tentacle server 1.43)
- Octave: a large imported playlist shows and updates without slowing the app down

## [1.42.0]
<!-- Bloc nu : macOS, Linux et Microsoft Store (pas de bloc [mac-1.42.0] ni [win-1.42.0]). Lot « ol » d'Octave. Rien sur les extensions ni sur leur source de musique. -->
### FR
- **Octave hors ligne : vos playlists dans votre ordre** — une playlist gardée sur l'ordinateur suit le dernier ordre choisi en ligne, même depuis un autre appareil ; réordonnée hors ligne, elle garde ce nouvel ordre, envoyé au serveur dès le retour d'Internet et fusionné avec ce qui a changé ailleurs
- **Octave : un titre qui ne peut pas être lu se voit tout de suite** — grisé dans la recherche, les suggestions, les albums, chez l'artiste et dans vos playlists ; le cliquer dit pourquoi, et il reste à portée pour l'ajouter à une playlist ou à vos favoris (serveur Tentacle 1.42)
- Octave : un titre refusé pendant l'écoute est sauté aussitôt, la lecture ne s'arrête plus

### EN
- **Octave offline: your playlists in your order** — a playlist kept on the computer follows the last order you chose online, even from another device; reordered offline, it keeps that new order, sent to the server as soon as you are back online and merged with what changed elsewhere
- **Octave: a song that can't be played shows right away** — greyed out in search, suggestions, albums, artist pages and your playlists; clicking it says why, and you can still add it to a playlist or your favorites (Tentacle server 1.42)
- Octave: a song refused while listening is skipped at once, playback no longer stops

## [mac-1.41.0]
<!-- Bloc Mac : App Store Connect seulement. Même texte que le bloc nu, plus le Liquid Glass (macOS 26). -->
### FR
- **Liquid Glass, chacun le sien** : coupé d'office dans Tentacle, allumé d'office dans Octave ; les deux se règlent dans Réglages › Apparence, et un choix déjà fait est gardé
- **Octave : des playlists plus simples à ranger** — réordonner une playlist au glisser ne s'emballe plus, la file d'attente se réordonne aussi, les playlists favorites se rangent dans votre ordre et passent en tête de « Ajouter à une playlist », et le « ⋯ » d'un titre d'une playlist propose de le retirer
- **Octave : un titre indisponible** reste dans sa playlist, grisé : il est sauté pendant l'écoute, jamais gardé hors ligne, et le choisir explique pourquoi il ne se lit pas
- **Octave : recherches récentes et titres récemment recherchés**, partagés avec le téléphone (serveur Tentacle 1.41) ; la barre de progression va exactement où l'on clique ; fondu de 5 s d'office ; rouvert, Octave repart de son accueil ; « Sur cet appareil » devient « Hors ligne » dans la barre

### EN
- **Liquid Glass, each its own**: off by default in Tentacle, on by default in Octave; both are set in Settings › Appearance, and a choice already made is kept
- **Octave: easier playlist tidying** — dragging inside a playlist no longer runs away, the queue can be reordered too, favorite playlists follow your order and come first in "Add to a playlist", and a playlist song's "⋯" offers to remove it
- **Octave: an unavailable song** stays in its playlist, greyed out: it is skipped while listening, never kept offline, and picking it explains why it does not play
- **Octave: recent searches and recently searched songs**, shared with your phone (Tentacle server 1.41); the progress bar seeks exactly where you click; 5 s crossfade by default; reopened, Octave starts from its home; "On this device" becomes "Offline" in the sidebar

## [1.41.0]
<!-- Bloc nu : Linux et Microsoft Store (pas de bloc [win-1.41.0]). Une nouveauté commune s'ajoute aussi dans [mac-1.41.0]. -->
### FR
- **Octave : des playlists plus simples à ranger** — réordonner une playlist au glisser ne s'emballe plus, la file d'attente se réordonne aussi, les playlists favorites se rangent dans votre ordre et passent en tête de « Ajouter à une playlist », et le « ⋯ » d'un titre d'une playlist propose de le retirer
- **Octave : un titre indisponible** reste dans sa playlist, grisé : il est sauté pendant l'écoute, jamais gardé hors ligne, et le choisir explique pourquoi il ne se lit pas
- **Octave : recherches récentes et titres récemment recherchés**, partagés avec le téléphone (serveur Tentacle 1.41) ; la barre de progression va exactement où l'on clique ; fondu de 5 s d'office ; rouvert, Octave repart de son accueil ; « Sur cet appareil » devient « Hors ligne » dans la barre

### EN
- **Octave: easier playlist tidying** — dragging inside a playlist no longer runs away, the queue can be reordered too, favorite playlists follow your order and come first in "Add to a playlist", and a playlist song's "⋯" offers to remove it
- **Octave: an unavailable song** stays in its playlist, greyed out: it is skipped while listening, never kept offline, and picking it explains why it does not play
- **Octave: recent searches and recently searched songs**, shared with your phone (Tentacle server 1.41); the progress bar seeks exactly where you click; 5 s crossfade by default; reopened, Octave starts from its home; "On this device" becomes "Offline" in the sidebar

## [mac-1.40.0]
<!-- Bloc Mac : App Store Connect seulement (CHANNEL=mac). Le Liquid Glass n'existe que sur macOS 26 : il ne paraît QUE dans ce bloc.
     Les autres nouveautés de la 1.40.0 s'ajoutent ICI aussi, SOUS la puce du verre (même texte que le bloc nu). Jamais un commentaire DANS « ### FR » / « ### EN » : il partirait chez le store.
     Fonction purement client : aucune version de serveur exigée. -->
### FR
- **Octave, le nouveau mode musique** : un lecteur de musique intégré à Tentacle pour écouter les albums, les artistes et les playlists de votre bibliothèque personnelle. Une bascule « Mode musique » dans la barre l'ouvre aussitôt ; il a son apparence, sa file d'attente, un « en cours » en plein écran et une houle animée qui suit la musique. Octave demande un serveur Tentacle 1.40, aujourd'hui en aperçu restreint, réservé aux testeurs autorisés ; sur macOS 26, il a son propre réglage de Liquid Glass. Il s'activera de lui-même dès la sortie officielle du serveur 1.40 — d'ici là, rien ne change dans l'application
- **Octave : partager une playlist par un lien** — un ami qui a son propre serveur Tentacle l'importe chez lui, ses titres retrouvés dans sa bibliothèque ; et la **transition douce** entre les titres se règle directement dans le lecteur
- **Tentacle en Liquid Glass sur macOS Tahoe** : sur un Mac à jour avec macOS 26, l'application adopte le verre d'Apple. La barre de navigation flotte en petits groupes de verre presque transparent : la page défile dessous et se courbe à leur bord, et les textes passent du clair au sombre selon ce qui passe dessous. Boutons, menus, fenêtres et pages hors ligne suivent, l'action principale teintée aux couleurs de Tentacle. Activé d'office, à couper dans Réglages › Apparence ; « Réduire la transparence », « Augmenter le contraste » et « Réduire les animations » de macOS sont pris en compte
- **Le lecteur, tout en verre** : sur un Mac à puce Apple, les commandes flottent sur le film en petites formes de verre clair qui naissent d'une seule goutte et s'en séparent ; les pistes, les sous-titres, la vitesse et les épisodes s'ouvrent depuis leur bouton dans des panneaux de verre. La vidéo garde son HDR
- **Plus léger pour la carte graphique** : les bannières de l'accueil et de « Pour vous » ne tournent plus quand elles sont sorties de l'écran, et leur mouvement coûte bien moins

### EN
- **Octave, the new music mode**: a music player built into Tentacle to listen to the albums, artists and playlists of your personal library. A "Music mode" switch in the bar opens it at once; it has its own look, its queue, a full-screen "now playing" and an animated swell that follows the music. Octave needs a Tentacle 1.40 server, currently in a limited preview reserved for authorized testers; on macOS 26, it has its own Liquid Glass setting. It will turn on by itself as soon as the 1.40 server is officially released — until then, nothing changes in the app
- **Octave: share a playlist with a link** — a friend with their own Tentacle server imports it, its songs matched in their library; and the **crossfade** between songs is adjusted right in the player
- **Tentacle in Liquid Glass on macOS Tahoe**: on a Mac running macOS 26, the app takes on Apple's glass. The navigation bar floats in small groups of nearly clear glass: the page scrolls underneath and bends at their edge, and labels switch between light and dark to match what passes beneath. Buttons, menus, windows and offline pages follow, with the main action tinted in Tentacle's colors. On by default, can be turned off in Settings › Appearance; macOS "Reduce transparency", "Increase contrast" and "Reduce motion" are taken into account
- **The player, all glass**: on Macs with Apple silicon, the controls float over the movie as small shapes of clear glass that are born from a single drop and pull apart; tracks, subtitles, speed and episodes open from their button in glass panels. The video keeps its HDR
- **Lighter on the graphics card**: the Home and "For you" banners no longer rotate once scrolled off screen, and their motion costs far less

## [win-1.40.0]
<!-- Bloc Windows : Microsoft Store seulement (CHANNEL=win). Ni le verre (macOS 26), ni les correctifs Linux. -->
### FR
- **Octave, le nouveau mode musique** : un lecteur de musique intégré à Tentacle pour écouter les albums, les artistes et les playlists de votre bibliothèque personnelle. Une bascule « Mode musique » dans la barre l'ouvre aussitôt ; il a son apparence, sa file d'attente, un « en cours » en plein écran et une houle animée qui suit la musique. Octave demande un serveur Tentacle 1.40, aujourd'hui en aperçu restreint, réservé aux testeurs autorisés : il s'activera de lui-même dès la sortie officielle du serveur 1.40 — d'ici là, rien ne change dans l'application
- **Octave : partager une playlist par un lien** — un ami qui a son propre serveur Tentacle l'importe chez lui, ses titres retrouvés dans sa bibliothèque ; et la **transition douce** entre les titres se règle directement dans le lecteur
- **Plus léger pour la carte graphique** : les bannières de l'accueil et de « Pour vous » ne tournent plus quand elles sont sorties de l'écran, et leur mouvement coûte bien moins

### EN
- **Octave, the new music mode**: a music player built into Tentacle to listen to the albums, artists and playlists of your personal library. A "Music mode" switch in the bar opens it at once; it has its own look, its queue, a full-screen "now playing" and an animated swell that follows the music. Octave needs a Tentacle 1.40 server, currently in a limited preview reserved for authorized testers: it will turn on by itself as soon as the 1.40 server is officially released — until then, nothing changes in the app
- **Octave: share a playlist with a link** — a friend with their own Tentacle server imports it, its songs matched in their library; and the **crossfade** between songs is adjusted right in the player
- **Lighter on the graphics card**: the Home and "For you" banners no longer rotate once scrolled off screen, and their motion costs far less

## [1.40.0]
<!-- Bloc nu : Release GitHub Linux (Windows a son bloc [win-1.40.0], macOS [mac-1.40.0]). Le Liquid Glass n'y figure pas (macOS 26 seulement).
     Une nouveauté commune aux trois OS s'ajoute aussi dans [mac-1.40.0] et [win-1.40.0]. -->
### FR
- **Octave, le nouveau mode musique** : un lecteur de musique intégré à Tentacle pour écouter les albums, les artistes et les playlists de votre bibliothèque personnelle. Une bascule « Mode musique » dans la barre l'ouvre aussitôt ; il a son apparence, sa file d'attente, un « en cours » en plein écran et une houle animée qui suit la musique. Octave demande un serveur Tentacle 1.40, aujourd'hui en aperçu restreint, réservé aux testeurs autorisés : il s'activera de lui-même dès la sortie officielle du serveur 1.40 — d'ici là, rien ne change dans l'application
- **Octave : partager une playlist par un lien** — un ami qui a son propre serveur Tentacle l'importe chez lui, ses titres retrouvés dans sa bibliothèque ; et la **transition douce** entre les titres se règle directement dans le lecteur
- **Plein écran sous Linux (GNOME, Fedora…)** : sans écran HDR branché, le lecteur s'ouvre en fenêtre et le bouton plein écran fonctionne de nouveau ; avec un écran HDR, il propose de passer en X11 au lieu d'échouer. Quitter une bande-annonce rend aussi la fenêtre
- **Plus léger pour la carte graphique** : les bannières de l'accueil et de « Pour vous » ne tournent plus quand elles sont sorties de l'écran, et leur mouvement coûte bien moins

### EN
- **Octave, the new music mode**: a music player built into Tentacle to listen to the albums, artists and playlists of your personal library. A "Music mode" switch in the bar opens it at once; it has its own look, its queue, a full-screen "now playing" and an animated swell that follows the music. Octave needs a Tentacle 1.40 server, currently in a limited preview reserved for authorized testers: it will turn on by itself as soon as the 1.40 server is officially released — until then, nothing changes in the app
- **Octave: share a playlist with a link** — a friend with their own Tentacle server imports it, its songs matched in their library; and the **crossfade** between songs is adjusted right in the player
- **Full screen on Linux (GNOME, Fedora…)**: without an HDR display plugged in, the player opens in a window and the full-screen button works again; with an HDR display, it offers to switch to X11 instead of failing. Leaving a trailer also gives the window back
- **Lighter on the graphics card**: the Home and "For you" banners no longer rotate once scrolled off screen, and their motion costs far less
## [1.31.2]
<!-- Livrée sur LINUX seulement (le 2026-10-22). Les blocs mac-1.31.2 et win-1.31.2 ne gardent que ce qui touche ces deux systèmes : leurs notes cumulées de la version suivante les reprendront, sans les correctifs Linux. -->
### FR
- **Linux : la lecture fonctionne sur toutes les sessions** : sous GNOME et wlroots sans écran HDR, l'application passe d'elle-même par XWayland, où le plein écran fonctionne, et la fenêtre réapparaît après ce changement ; si le plein écran est imposé, le bouton propose X11 au lieu d'échouer
- **Linux, X11** : la vidéo n'est plus rognée au format du film, et le clavier reste à l'interface au démarrage d'une lecture
- **Linux, GNOME** : quitter une bande-annonce rend la fenêtre
- **Linux, KDE** : la mise en veille n'est plus bloquée une fois l'application fermée
- **Paquets .deb, .rpm et Arch** : ils déclarent ce dont la lecture a besoin (plus de lecteur muet au premier lancement), apt ne choisit plus l'émulation OSS d'ALSA, et le dossier d'installation est lisible par tous
- **Mises à jour sur openSUSE** (par zypper) **et sur les systèmes à racine immuable** (Bazzite, Silverblue…), qui proposent l'AppImage
- **Sécurité** : une mise à jour ne s'installe qu'après vérification de son empreinte par l'application elle-même, dans un dossier privé ; la navigation et les liens externes sont mieux bornés ; Electron 43.7

### EN
- **Linux: playback works on every session**: on GNOME and wlroots without an HDR display, the app goes through XWayland on its own, where full screen works, and the window comes back after that switch; when full screen is forced, the button offers X11 instead of failing
- **Linux, X11**: the video is no longer cropped to the movie's shape, and the keyboard stays with the interface when playback starts
- **Linux, GNOME**: leaving a trailer gives the window back
- **Linux, KDE**: sleep is no longer blocked once the app is closed
- **.deb, .rpm and Arch packages**: they declare what playback needs (no more silent player on first launch), apt no longer picks ALSA's OSS emulation, and the install folder is readable by everyone
- **Updates on openSUSE** (through zypper) **and on immutable systems** (Bazzite, Silverblue…), which offer the AppImage
- **Security**: an update is only installed after the app itself checks its fingerprint, in a private folder; navigation and external links are more tightly bounded; Electron 43.7

## [mac-1.31.2]
### FR
- **Sécurité** : la navigation et les liens externes sont mieux bornés, une adresse de serveur n'est acceptée qu'en http(s) ; Electron 43.7

### EN
- **Security**: navigation and external links are more tightly bounded, a server address is only accepted as http(s); Electron 43.7

## [win-1.31.2]
### FR
- **Sécurité** : la navigation et les liens externes sont mieux bornés, une adresse de serveur n'est acceptée qu'en http(s) ; Electron 43.7

### EN
- **Security**: navigation and external links are more tightly bounded, a server address is only accepted as http(s); Electron 43.7

## [1.31.1]
<!-- Bloc nu : les trois canaux partent de la 1.31.0. Tout le Watch Together nouveau exige le serveur 1.31.1 (capacités watchTogether.*) : face à un serveur plus ancien, comportement d'avant. -->
### FR
- **Watch Together avec le téléphone et la tablette** : l'app mobile rejoint maintenant vos séances, groupes et mode affinité compris, parfaitement synchronisée, même quand l'un d'entre vous regarde en qualité réduite (serveur 1.31.1)
- **Une séance reste sur l'appareil qui l'a rejointe** : ouvrir Tentacle ailleurs avec le même compte ne vous fait plus entrer dans la séance, ne lance plus le film et, en quittant, ne fait plus sortir les autres ; l'appareil propose seulement « Rejoindre ici »
- **Personne ne passe l'intro avant que tout le monde soit là** : le saut d'un passage attend que chaque membre soit prêt, puis se fait pour toute la séance
- **Avancer vite reste synchronisé** : plusieurs appuis rapides sur « +30 s » arrivent tous, chez tout le monde
- **Un chat vivant** : émojis, réactions et GIF à la chaîne, et « … est en train d'écrire »
- **Le hors ligne appartient au compte connecté sur l'ordinateur** : un autre profil de la famille ne le voit pas, et sans connexion l'application revient d'elle-même à ce compte
- **« Lecture » sur une série déjà vue** la reprend au premier épisode, au lieu de renvoyer à la fiche

### EN
- **Watch Together with phones and tablets**: the mobile app now joins your sessions, groups and affinity mode included, perfectly in sync, even when one of you watches at reduced quality (server 1.31.1)
- **A session stays on the device that joined it**: opening Tentacle elsewhere with the same account no longer pulls you into the session, no longer starts the movie and, when you leave, no longer takes the others out; that device only offers "Join here"
- **Nobody skips the intro before everyone is there**: skipping waits until every member is ready, then happens for the whole session
- **Fast-forwarding stays in sync**: several quick "+30 s" presses all arrive, for everyone
- **A lively chat**: emoji, reactions and GIFs in a row, and "… is typing"
- **Offline belongs to the account signed in on the computer**: another family profile does not see it, and without a connection the app switches back to that account on its own
- **"Play" on a series already watched** starts it again from the first episode, instead of opening its page

## [1.31.0]
<!-- Bloc nu : les trois canaux partent de la 1.30.0. « Tendances actuelles » exige le serveur 1.31.0 (capacité reco.trending) : face à un serveur plus ancien, ni la rangée ni l'interrupteur. -->
### FR
- **« Tendances actuelles » en tête de « Pour vous »** : ce qui se regarde le plus cette semaine, films et séries, sans tenir compte de vos goûts. À couper dans Réglages › Personnalisation (serveur 1.31.0)
- **Une fiche qui arrive d'un seul geste** : en ouvrant un film ou une série, le décor, l'affiche, le logo, les textes et le bouton « Bande-annonce » apparaissent ensemble, sans image qui surgit après coup, même sur une connexion lente, et l'affiche vole jusqu'à sa place plus fluidement
- **Les bonnes bandes-annonces** : la bande-annonce officielle du titre exact, en VF d'abord puis en VOSTFR ; plus d'interview, de coulisses ni de vidéo d'un homonyme (serveur 1.31.0)
- **Quitter pendant l'image dans l'image** : l'application se ferme proprement, sans message d'erreur

### EN
- **“Trending now” at the top of “For you”**: what everyone is watching this week, movies and shows, regardless of your tastes. Turn it off in Settings › Personalization (server 1.31.0)
- **A detail page that arrives in one motion**: opening a movie or series brings in the backdrop, poster, logo, text and the “Trailer” button together, with no image popping in afterwards, even on a slow connection, and the poster glides to its place more smoothly
- **The right trailers**: the official trailer of the exact title, dubbed in your language first, then subtitled; no more interviews, behind-the-scenes or videos of a same-name title (server 1.31.0)
- **Quitting while picture-in-picture is open**: the app now closes cleanly, with no error message

## [1.30.0]
<!-- Bloc nu : les trois canaux partent de la 1.28.2. Les aperçus de bande-annonce et « Qui regarde ? » exigent le serveur 1.30.0 (capacités trailers.preview et family.desktopProfiles) : face à un serveur plus ancien, l'app n'en montre rien, écran des nouveautés compris. -->
### FR
- **Aperçus de bande-annonce** : laissez le pointeur sur une affiche, sa bande-annonce démarre dans une mini-carte, avec le son, et les cartes voisines s'écartent. Dessous : Lire, Ma liste, favori, vu, « Plus d'infos », la note, l'année et les genres ; un clic coupe le son, et les aperçus s'éteignent dans Réglages › Apparence (serveur 1.30.0)
- **« Qui regarde ? » sur l'ordinateur** : chacun ouvre son profil, derrière son code PIN s'il en a un. Proposé à l'ouverture par défaut ; « Ne plus proposer à la prochaine ouverture », au lancement comme dans « Changer de profil », ouvre ensuite directement le profil choisi — sur cet ordinateur seulement. L'administrateur peut le couper ou le régler pour tous (serveur 1.30.0)
- **Un menu de l'avatar plus simple** : « Changer de profil » en tête, qui ramène à « Qui regarde ? », puis vous, cet appareil, et l'aide en pied
- **Posez votre code PIN** : rejoindre une famille le propose aussitôt, en expliquant pourquoi, et un profil sans code reçoit une « Action recommandée » (serveur 1.30.0)
- **« Vous regardez encore ? »** : après une heure et demie de lecture sans le moindre geste, la question paraît en bas à droite ; sans réponse, la lecture se met en pause. Réglable dans Réglages › Lecture, pour tous vos appareils (serveur 1.30.0)
- **Un profil ouvert sur l'ordinateur regarde**, comme sur la TV : seule la Famille s'y gère, par le propriétaire ou un membre, avec ses droits et derrière son code PIN — « Gérer les profils » reste dans ce profil, sans passer par le compte de l'ordinateur (serveur 1.30.0)
- **Photos de profil** : une galerie de 36 personnages illustrés, chacun avec son nom et son histoire, à choisir depuis le menu de l'avatar — l'import d'une photo personnelle reste là. Un compte sans photo se la voit proposer une fois, au premier lancement. Les invités de la Famille ont aussi la leur, depuis Réglages › Famille ou leur profil
- **Dans une famille, votre avatar prend la couleur de votre profil**, partout dans l'application
- **« Vider le cache et réinitialiser »** dit ce qu'il efface vraiment : les réglages de l'appareil, les recherches récentes et le cache, jamais votre session
- **Une cloche refaite** : les notifications groupées par jour, leur état d'un coup d'œil, « Tout marquer lu », et un clic qui mène à l'endroit exact — la fiche d'un titre qui vient d'arriver, par exemple (serveur 1.30.0)
- **Contrôle parental et droits** : le contrôle parental d'un invité ou d'un membre mineur depuis Réglages › Famille, et les bibliothèques qu'il voit, et tous les droits d'un compte dans l'administration (serveur 1.30.0)
- **Plus rien de coupé dans une petite fenêtre** : menus, notifications, filtres et clic droit restent dans la fenêtre, se retournent près d'un bord et défilent quand elle est basse
- **Bandeau principal au choix** : Personnalisation, réorganisée en « Bandeau principal » et « Rangées de l'accueil », propose aussi vos films ou séries les mieux recommandés (serveur 1.30.0)
- **« Pour vous » sans clé TMDB** : un message simple dit que les recommandations ne sont pas encore activées ; un administrateur y trouve le chemin de la clé
- **Plus fluide** : les rangées entrent en douceur, carte après carte ; le défilement ne saute plus, ni sur l'accueil ni dans « Pour vous » ; les résultats de la recherche paraissent d'un bloc ; et un aperçu de bande-annonce s'ouvre en fiche sans coupure

### EN
- **Trailer previews**: rest the pointer on a poster and its trailer starts in a mini card, with sound, while the cards next to it make room. Below it: Play, My List, favorite, watched, “More info”, your rating, the year and the genres; one click mutes it, and previews can be turned off in Settings › Appearance (server 1.30.0)
- **“Who's watching?” on your computer**: everyone opens their own profile, behind their PIN if they have one. Shown at startup by default; “Don't ask at the next startup”, at launch or in “Switch profile”, then opens the chosen profile directly — on this computer only. The administrator can turn it off or set it for everyone (server 1.30.0)
- **A simpler avatar menu**: “Switch profile” at the top, which brings back “Who's watching?”, then you, this device, and help at the bottom
- **Set your PIN**: joining a family suggests it right away, explaining why, and a profile without one gets a “Recommended action” (server 1.30.0)
- **“Are you still watching?”**: after an hour and a half of playback without a single gesture, the question shows up at the bottom right; with no answer, playback pauses. Adjustable in Settings › Playback, for all your devices (server 1.30.0)
- **A profile opened on a computer only watches**, just like on TV: only the Family can be managed there, by the owner or a member, with their rights and behind their PIN — “Manage profiles” stays in that profile, without going through the computer's account (server 1.30.0)
- **Profile pictures**: a gallery of 36 illustrated characters, each with a name and a story, to pick from the avatar menu — uploading your own photo is still there. Accounts without a picture are offered it once, on first launch. Family guests get one too, from Settings › Family or their own profile
- **In a family, your avatar takes your profile's color**, everywhere in the app
- **“Clear cache and reset”** now says what it really clears: this device's settings, recent searches and the cache — never your session
- **A redesigned bell**: notifications grouped by day, their state at a glance, “Mark all as read”, and a click that takes you to the exact place — the page of a title that just arrived, for instance (server 1.30.0)
- **Parental controls and rights**: a guest's or a minor member's parental controls from Settings › Family, and the libraries they see, and all of an account's rights in the admin (server 1.30.0)
- **Nothing cut off in a small window anymore**: menus, notifications, filters and the right-click menu stay inside the window, flip near an edge and scroll when it is short
- **Choose the main banner**: Personalization, now grouped into “Main banner” and “Home rows”, also offers your best-recommended movies or shows (server 1.30.0)
- **“For you” without a TMDB key**: a simple message says recommendations aren't turned on yet; administrators get the way to the key
- **Smoother**: rows slide in gently, card after card; scrolling no longer jumps, on Home or in “For you”; search results appear all at once; and a trailer preview opens into its page without a cut

## [1.28.2]
<!-- Bloc nu : les trois canaux partent de la 1.28.1. « Films pour vous » à l'accueil exige le serveur 1.27.1 (capacité reco.moviesRow) ; non proposée face à un serveur plus ancien. -->
### FR
- **« Pour vous » refaite** : la page s'ouvre sur « À la une ce soir », le titre qui vous correspond le mieux, avec la raison de ce choix, sa correspondance et de quoi le lancer tout de suite (lecture, bande-annonce, fiche, Ma liste) ; à côté, quatre autres idées pour qui hésite
- **Chaque titre dit pourquoi** : « Du réalisateur de… », « Parce que vous avez aimé… », sous chaque carte, et dans le titre des rangées, dont celles consacrées à un réalisateur ou à un acteur
- **« Films pour vous »** : une rangée rien que pour les films, en deuxième position, que vous pouvez aussi ajouter à l'accueil (serveur 1.27.1)
- **La page ne bouge plus sous vos yeux** : refuser un titre ne fait partir que sa carte ; les nouvelles suggestions attendent votre prochaine visite, ou un clic sur « Nouvelles suggestions »
- **Un titre marqué vu, aimé ou noté** quitte la page en douceur, une fois la souris partie de sa rangée
- **« Vu » sur une série** la marque vue en entier, tous ses épisodes compris, et la carte l'affiche aussitôt

### EN
- **“For you” redesigned**: the page opens on “Tonight's pick”, the title that matches you best, with the reason for the pick, how well it matches and everything to start it right away (play, trailer, details, My list); next to it, four more ideas if you hesitate
- **Every title says why**: “From the director of…”, “Because you liked…”, under each card and in row titles, including rows dedicated to a director or an actor
- **“Movies for you”**: a row just for movies, in second place, which you can also add to your home page (server 1.27.1)
- **The page no longer shifts under your eyes**: dismissing a title only removes its card; new suggestions wait for your next visit, or a click on “New picks”
- **A title marked watched, liked or rated** leaves the page smoothly, once the mouse has left its row
- **“Watched” on a series** marks the whole series, every episode included, and the card shows it right away

## [1.28.1]
<!-- Bloc nu : correctifs mineurs, les trois canaux partent de la 1.28.0. « Réanalyser maintenant » exige le serveur 1.27.0 (capacité admin.libraryRescan) ; caché face à un serveur plus ancien. -->
### FR
- **Quitter une vidéo l'arrête vraiment** : le son et l'image ne continuent plus en fond sur la fiche après le retour
- **Le bouton « Lecture » répond à tous les coups** : une page en train de se fermer ne retient plus le clic
- **Un titre sans images ni résumé s'ouvre normalement** : sa fiche ne reste plus vide, une affiche de remplacement s'affiche et la lecture est possible tout de suite
- **Une série dont les épisodes n'ont pas de numéro de saison** garde son bouton « Lecture »
- **Métadonnées manquantes** : un message explique qu'elles viennent de Jellyfin ; l'administrateur peut lancer « Réanalyser maintenant », et la fiche se met à jour seule (serveur 1.27.0)
- **Windows** : une mise à jour réussie par le Microsoft Store n'est plus signalée comme un échec

### EN
- **Leaving a video really stops it**: sound and picture no longer keep playing behind the details page after you go back
- **The “Play” button always responds**: a page that is closing no longer swallows the click
- **A title without images or overview opens normally**: its page no longer stays blank, a placeholder poster shows and playback works right away
- **A series whose episodes have no season number** keeps its “Play” button
- **Missing metadata**: a message explains that it comes from Jellyfin; the administrator can run “Rescan now”, and the page updates by itself (server 1.27.0)
- **Windows**: a successful Microsoft Store update is no longer reported as a failure

## [1.28.0]
### FR
- **Lecture en incrustation** : le bouton à côté du plein écran, ou la touche I, réduit la vidéo dans une petite fenêtre rangée dans le coin de l'application, et vous continuez à parcourir Tentacle — sur macOS (puces Apple), Windows et Linux (KDE)
- **Dans l'incrustation** : les contrôles paraissent au survol — pause, -10 / +30 s, retour au lecteur (ou double-clic), fermer ; tirez un coin ou tournez la molette pour la redimensionner, détachez-la pour la garder au-dessus de tout ; l'épisode suivant, comme toute lecture lancée depuis l'application, s'y charge et s'y joue
- **Navigation** : les pages se quittent en fondu au lieu de disparaître d'un coup
- **Accueil** : « Vu » se coche dès le clic sur une carte, qui ne quitte sa rangée qu'une fois la souris partie
- **Plein écran (Linux, KDE)** : la barre des tâches et les notifications ne passent plus par-dessus la vidéo quand vous cliquez sur une fenêtre d'un autre écran
- **Linux (KDE)** : la vidéo ne reste plus parfois détachée de la fenêtre au lancement d'une lecture
- **Mise à jour du serveur** : pendant la migration de sa base de données, un écran d'attente remplace les erreurs

### EN
- **Picture-in-picture**: the button next to fullscreen, or the I key, shrinks the video into a small window docked in the app's corner while you keep browsing Tentacle — on macOS (Apple silicon), Windows and Linux (KDE)
- **In picture-in-picture**: the controls show on hover — pause, -10 / +30 s, back to the player (or double-click), close; pull a corner or turn the mouse wheel to resize it, undock it to keep it on top of everything; the next episode, like anything you start from the app, loads and plays right there
- **Navigation**: pages now fade out instead of vanishing at once
- **Home**: “Watched” checks the moment you click it on a card, which only leaves its row once your mouse moves away
- **Fullscreen (Linux, KDE)**: the taskbar and notifications no longer show over the video when you click a window on another screen
- **Linux (KDE)**: the video no longer sometimes stays detached from the window when playback starts
- **Server update**: while its database is being migrated, a waiting screen replaces the errors

## [1.27.0]
<!-- Bloc nu : les trois canaux (Mac App Store, Microsoft Store 1500 caractères, Linux) partent tous de la 1.26.0, livrée le 04/10. La panne de Jellyfin et l'administration exigent le serveur 1.24.0 (état de Jellyfin dit par le serveur, routes des passages et de l'accès à distance). -->
### FR
- **Jellyfin redémarre pendant un film ?** Avec le serveur 1.24.0, la lecture continue sans rechargement ; message temporaire, avec compte à rebours
- **Hors ligne** : le message dit la cause (pas de réseau, serveur Tentacle ou Jellyfin injoignable) et s'efface seul
- **Un transcodage coupé par un redémarrage de Jellyfin reprend au bon endroit**, au lieu de finir le film en avance
- **Qualité réduite plus fidèle** : le son d'origine (DTS, TrueHD…) est gardé, le Dolby Vision et le HDR restent intacts quand seul le conteneur change, et la vidéo passe en HEVC quand le serveur l'autorise
- **Le chargement s'affiche dès qu'on choisit une qualité**
- **L'épisode suivant revérifie la connexion** et revient en lecture directe quand elle le permet
- **La piste audio choisie reste en place**, sans retour à la piste par défaut en cours de lecture
- **Jumeler une TV** : dès le dernier caractère du code ; une TV déjumelée quitte aussitôt la liste
- **Accueil** : une carte vue, ou retirée de Ma liste ou des favoris, reste en place tant que le pointeur est sur sa rangée
- **Affiner** : « Afficher le synopsis » répond de nouveau au clic, et Espace l'ouvre toujours
- **Administration** (serveur 1.24.0) : « Jellyfin redémarre » au lieu d'une erreur, la détection des passages installée ou réparée en un clic, l'accès à distance plus clair, et des sessions étiquetées juste
- La rangée des titres entamés s'appelle désormais « Là où vous en étiez »
- **Serveur plus ancien : rien ne casse**, ce qui exige un serveur récent reste caché

### EN
- **Jellyfin restarts during a movie?** With server 1.24.0, playback continues with no reload; temporary message, with a countdown
- **Offline**: the message says why (no network, Tentacle server or Jellyfin unreachable) and clears itself
- **A transcode interrupted by a Jellyfin restart resumes at the right place**, instead of ending the movie early
- **More faithful reduced quality**: original audio (DTS, TrueHD…) is kept, Dolby Vision and HDR stay intact when only the container changes, and video switches to HEVC when the server allows it
- **Loading shows as soon as you pick a quality**
- **The next episode re-checks the connection** and returns to direct play when it allows
- **Your chosen audio track stays put**, with no switch back to the default track during playback
- **Pairing a TV**: pairing starts as soon as the last character of the code is typed, and an unpaired TV leaves the list right away
- **Home**: a card you mark as watched, or remove from My List or Favorites, stays put while the pointer is on its row
- **Refine**: "Show synopsis" responds to clicks again, and Space always opens it
- **Administration** (server 1.24.0): "Jellyfin is restarting" instead of an error, skip detection installed or repaired in one click, clearer remote access, and accurately labeled sessions
- The in-progress row is now called "Where you left off"
- **Older server: nothing breaks**, what needs a recent server stays hidden

## [1.26.0]
<!-- Bloc nu : Windows (Microsoft Store, 1500 caractères) et Linux partent de la 1.25.5. Le Mac App Store, où la 1.25.5 n'a pas été validée, a son bloc mac-. -->
### FR
- **Famille** : depuis les réglages, créez votre famille, invitez des comptes du serveur ou ajoutez des profils invités pour vos Apple TV, chacun avec son code PIN facultatif
- **Famille partagée** : chaque membre voit toute la famille ; le propriétaire décide qui peut créer des invités, et quels invités peuvent demander des films, à leur propre nom
- **Les invitations à rejoindre une famille** s'affichent à l'ouverture de l'app et en direct ; acceptez, refusez, ou répondez plus tard depuis la cloche
- **Qualité réduite : le lecteur dit pourquoi** (réseau, limite Internet fixée sur Jellyfin, ou vidéo convertie par le serveur), et la raison se relit dans le menu Qualité
- **Sauter pendant une vidéo convertie** : un chargement visible dès l'appui, et plusieurs sauts rapides ne relancent la conversion qu'une fois

### EN
- **Family**: from Settings, create your family, invite server accounts or add guest profiles for your Apple TVs, each with an optional PIN
- **Shared family**: every member sees the whole family; the owner decides who can create guests, and which guests can request movies, in their own name
- **Family invitations** appear when the app opens and in real time; accept, decline, or answer later from the notification bell
- **Quality lowered: the player now says why** (network, an Internet limit set on Jellyfin, or video converted by the server), and the reason stays in the Quality menu
- **Skipping in converted video**: loading shows right away, and several quick skips restart the conversion only once

## [mac-1.26.0]
<!-- App Store Connect (4000 caractères) : la 1.25.5 n'a pas été validée par Apple — on reprend ses notes (tout depuis la 1.25.0), et les nouveautés de la 1.26.0 en tête. -->
### FR
- **Famille** : depuis les réglages, créez votre famille, invitez des comptes du serveur ou ajoutez des profils invités pour vos Apple TV, chacun avec son code PIN facultatif
- **Famille partagée** : chaque membre voit toute la famille ; le propriétaire décide qui peut créer des invités, et quels invités peuvent demander des films, à leur propre nom
- **Les invitations à rejoindre une famille** s'affichent à l'ouverture de l'app et en direct ; acceptez, refusez, ou répondez plus tard depuis la cloche
- **Qualité réduite : le lecteur dit pourquoi** (réseau, limite Internet fixée sur Jellyfin, ou vidéo convertie par le serveur), et la raison se relit dans le menu Qualité
- **Sauter pendant une vidéo convertie** : un chargement visible dès l'appui, et plusieurs sauts rapides ne relancent la conversion qu'une fois
- **Quand une lecture ou une page échoue, l'application dit pourquoi** et propose quoi faire : Réessayer, Qualité réduite, Autre version, les détails techniques repliés. Un fichier manquant ne bascule plus vers un lecteur de secours, et une lecture qui échoue dès le départ ne reste plus en chargement sans fin
- **L'image ne vibre plus en plein écran** sur les écrans sans encoche — MacBook Air, MacBook Pro 13 pouces, Mac mini, iMac et écrans externes
- **Plus d'image en blocs dans les scènes d'action quand la qualité baisse** : une qualité réduite garde une définition que son débit peut tenir — 1080p, 720p, 540p ou 360p —, et la qualité automatique adapte le débit à la connexion au lieu de tomber d'un cran entier
- **Un titre que le serveur n'a jamais lu démarre presque aussi vite qu'un autre** : 0,25 à 0,38 s du clic à l'image, au lieu de 0,55 à 1 s
- **La reprise au bon endroit** : la fiche montre la position quittée dès la sortie du lecteur, même quand Jellyfin 12.1 l'écrit en retard ; un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture »
- **La lecture directe tient pendant une panne** du serveur Tentacle ou de Jellyfin, au lieu de se couper jusqu'au redémarrage
- **« Derniers ajouts », une carte par série** : « 4 nouveaux épisodes », « Nouvelle saison · 8 épisodes », « Nouvelle série », ouverte sur la saison du dernier ajout
- **La bannière d'accueil montre le logo des films et des séries**, et son bouton principal prend les couleurs de Tentacle
- **Administration** : un tableau de bord qui dit l'essentiel, des avertissements qui s'effacent seuls et se masquent pour de bon, la commande de mise à jour du serveur à copier, et la raison du transcodage en clair dans les sessions (« S1 E1 » pour un épisode)
- Les messages de l'administrateur restent visibles en plein écran ; plus de mention légale au premier lancement ; « 1 saison », et non plus « 1 saisons »

### EN
- **Family**: from Settings, create your family, invite server accounts or add guest profiles for your Apple TVs, each with an optional PIN
- **Shared family**: every member sees the whole family; the owner decides who can create guests, and which guests can request movies, in their own name
- **Family invitations** appear when the app opens and in real time; accept, decline, or answer later from the notification bell
- **Quality lowered: the player now says why** (network, an Internet limit set on Jellyfin, or video converted by the server), and the reason stays in the Quality menu
- **Skipping in converted video**: loading shows right away, and several quick skips restart the conversion only once
- **When playback or a page fails, the app says why** and what to do: Retry, Lower quality, Other version, with technical details folded away. A missing file no longer falls back to a backup player, and playback that fails right away no longer loads forever
- **The picture no longer shakes in full screen** on displays without a notch — MacBook Air, 13-inch MacBook Pro, Mac mini, iMac and external displays
- **No more blocky picture in action scenes when quality drops**: a reduced quality keeps a resolution its bitrate can hold — 1080p, 720p, 540p or 360p — and automatic quality fits the bitrate to the connection instead of dropping a whole step
- **A title the server has never read starts almost as fast as any other**: 0.25 to 0.38 s from the click to the picture, instead of 0.55 to 1 s
- **Resume at the right spot**: the title page shows the position you left as soon as you leave the player, even when Jellyfin 12.1 writes it late; a title already watched, played again then left partway, comes back in "Continue watching"
- **Direct streaming holds through an outage** of the Tentacle server or Jellyfin, instead of turning off until a restart
- **"Latest additions", one card per series**: "4 new episodes", "New season · 8 episodes", "New series", opening on the season of the latest addition
- **The home banner shows the logo of movies and series**, and its main button takes Tentacle's colors
- **Administration**: a dashboard that says what matters, warnings that fade on their own and can be hidden for good, the server update command to copy, and transcoding reasons in plain words in sessions ("S1 E1" for an episode)
- Admin messages stay visible in full screen; no more legal notice at first launch; "1 season", no longer "1 seasons"

## [1.25.5]
<!-- Bloc nu : Windows (Microsoft Store, 1500 caractères) et Linux partent de la 1.25.4. Le Mac App Store, resté à la 1.25.0, a son bloc mac-. -->
### FR
- **Quand une lecture ou une page échoue, l'application dit pourquoi** et propose quoi faire : Réessayer, Qualité réduite, Autre version. Un fichier manquant ne bascule plus vers un lecteur de secours, et une lecture qui échoue dès le départ ne reste plus en chargement sans fin
- **Plus d'image en blocs dans les scènes d'action quand la qualité baisse** : une qualité réduite garde une définition que son débit peut tenir, et l'automatique adapte le débit à la connexion au lieu de tomber d'un cran entier
- **Administration** : un tableau de bord plus lisible, des avertissements qui s'effacent seuls et se masquent pour de bon, la commande de mise à jour du serveur à copier, et la raison du transcodage en clair dans les sessions (« S1 E1 » pour un épisode)
- Les messages de l'administrateur restent visibles en plein écran
- Le bouton principal des bannières aux couleurs de Tentacle, et plus de mention légale au premier lancement

### EN
- **When playback or a page fails, the app says why** and what to do: Retry, Lower quality, Other version. A missing file no longer falls back to a backup player, and playback that fails right away no longer loads forever
- **No more blocky picture in action scenes when quality drops**: a reduced quality keeps a resolution its bitrate can hold, and automatic quality fits the bitrate to the connection instead of dropping a whole step
- **Administration**: a clearer dashboard, warnings that fade on their own and can be hidden for good, the server update command to copy, and transcoding reasons in plain words in sessions ("S1 E1" for an episode)
- Admin messages stay visible in full screen
- The main banner button in Tentacle colors, and no more legal notice at first launch

## [mac-1.25.5]
<!-- App Store Connect (4000 caractères) : le Mac App Store en est resté à la 1.25.0 (les 1.25.3 et 1.25.4 n'y ont pas été publiées) — tout depuis. -->
### FR
- **Quand une lecture ou une page échoue, l'application dit pourquoi** et propose quoi faire : Réessayer, Qualité réduite, Autre version, les détails techniques repliés. Un fichier manquant ne bascule plus vers un lecteur de secours, et une lecture qui échoue dès le départ ne reste plus en chargement sans fin
- **L'image ne vibre plus en plein écran** sur les écrans sans encoche — MacBook Air, MacBook Pro 13 pouces, Mac mini, iMac et écrans externes
- **Plus d'image en blocs dans les scènes d'action quand la qualité baisse** : une qualité réduite garde une définition que son débit peut tenir — 1080p, 720p, 540p ou 360p —, et la qualité automatique adapte le débit à la connexion au lieu de tomber d'un cran entier
- **Un titre que le serveur n'a jamais lu démarre presque aussi vite qu'un autre** : 0,25 à 0,38 s du clic à l'image, au lieu de 0,55 à 1 s
- **La reprise au bon endroit** : la fiche montre la position quittée dès la sortie du lecteur, même quand Jellyfin 12.1 l'écrit en retard ; un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture »
- **La lecture directe tient pendant une panne** du serveur Tentacle ou de Jellyfin, au lieu de se couper jusqu'au redémarrage
- **« Derniers ajouts », une carte par série** : « 4 nouveaux épisodes », « Nouvelle saison · 8 épisodes », « Nouvelle série », ouverte sur la saison du dernier ajout
- **La bannière d'accueil montre le logo des films et des séries**, et son bouton principal prend les couleurs de Tentacle
- **Administration** : un tableau de bord qui dit l'essentiel, des avertissements qui s'effacent seuls et se masquent pour de bon, la commande de mise à jour du serveur à copier, et la raison du transcodage en clair dans les sessions (« S1 E1 » pour un épisode)
- Les messages de l'administrateur restent visibles en plein écran ; plus de mention légale au premier lancement ; « 1 saison », et non plus « 1 saisons »

### EN
- **When playback or a page fails, the app says why** and what to do: Retry, Lower quality, Other version, with technical details folded away. A missing file no longer falls back to a backup player, and playback that fails right away no longer loads forever
- **The picture no longer shakes in full screen** on displays without a notch — MacBook Air, 13-inch MacBook Pro, Mac mini, iMac and external displays
- **No more blocky picture in action scenes when quality drops**: a reduced quality keeps a resolution its bitrate can hold — 1080p, 720p, 540p or 360p — and automatic quality fits the bitrate to the connection instead of dropping a whole step
- **A title the server has never read starts almost as fast as any other**: 0.25 to 0.38 s from the click to the picture, instead of 0.55 to 1 s
- **Resume at the right spot**: the title page shows the position you left as soon as you leave the player, even when Jellyfin 12.1 writes it late; a title already watched, played again then left partway, comes back in "Continue watching"
- **Direct streaming holds through an outage** of the Tentacle server or Jellyfin, instead of turning off until a restart
- **"Latest additions", one card per series**: "4 new episodes", "New season · 8 episodes", "New series", opening on the season of the latest addition
- **The home banner shows the logo of movies and series**, and its main button takes Tentacle's colors
- **Administration**: a dashboard that says what matters, warnings that fade on their own and can be hidden for good, the server update command to copy, and transcoding reasons in plain words in sessions ("S1 E1" for an episode)
- Admin messages stay visible in full screen; no more legal notice at first launch; "1 season", no longer "1 seasons"

## [1.25.4]
<!-- Bloc nu pour les trois systèmes : macOS, Windows et Linux partent tous de la 1.25.3. -->
### FR
- **« Derniers ajouts », une carte par série** : les épisodes et les saisons d'une même série arrivés ensemble ne remplissent plus la rangée. Une seule carte, celle de la série, dit à la place de l'année ce qu'elle apporte — « 4 nouveaux épisodes », « Nouvelle saison · 8 épisodes », « Nouvelle série » — et s'ouvre sur la saison du dernier ajout. La rangée reste variée et va jusqu'à 20 cartes
- Sur une affiche étroite, cette ligne passe sur deux lignes plutôt que de couper le nombre d'épisodes

### EN
- **"Latest additions", one card per series**: episodes and seasons of the same series that arrived together no longer fill the row. A single card, the series', says what it brings in place of the year — "4 new episodes", "New season · 8 episodes", "New series" — and opens on the season of the latest addition. The row stays varied and goes up to 20 cards
- On a narrow poster, that line wraps onto two lines instead of cutting the episode count

## [1.25.3]
<!-- Bloc nu : la Release Linux, qui part de la 1.25.1. macOS et Windows en sont restés à la 1.25.0 dans leurs boutiques (la 1.25.1 n'est sortie que sous Linux, la 1.25.2 qu'en TestFlight) : ils ont leurs blocs mac- et win-. -->
### FR
- **La fiche montre la position quittée dès la sortie du lecteur**, même quand Jellyfin 12.1 l'écrit en retard ou la perd : « Reprendre » repart du bon endroit, avec une seule réécriture si la position manque encore 20 s plus tard
- **La lecture directe tient pendant une panne** : une coupure passagère du serveur Tentacle ou de Jellyfin la coupait jusqu'au redémarrage de l'application ; elle reprend désormais dès que le serveur répond
- **La bannière d'accueil montre le logo des films et des séries**, et celui de la série sur un épisode ; une série sans logo affiche son titre au lieu d'une image cassée
- La fiche d'une série d'une seule saison dit « 1 saison », et non plus « 1 saisons »
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture », même quand la lecture passe par le serveur Tentacle

### EN
- **The title page shows the position you left as soon as you leave the player**, even when Jellyfin 12.1 writes it late or loses it: "Resume" starts from the right spot, with a single rewrite if the position is still missing 20 s later
- **Direct streaming holds through an outage**: a brief Tentacle server or Jellyfin outage turned it off until the app was restarted; it now comes back as soon as the server answers
- **The home banner shows the logo of movies and series**, and the series' logo on an episode; a series without a logo shows its title instead of a broken image
- A series with a single season says "1 season", no longer "1 seasons"
- A title already watched, played again then left partway, comes back in "Continue watching", even when playback goes through the Tentacle server

## [mac-1.25.3]
<!-- App Store Connect (4000 caractères) : le Mac App Store part de la 1.25.0. -->
### FR
- **L'image ne vibre plus en plein écran** sur les écrans sans encoche — MacBook Air, MacBook Pro 13 pouces, Mac mini, iMac et écrans externes. La vidéo sautait de la hauteur de la barre de menus plusieurs fois par seconde ; elle reste désormais immobile
- **Un titre que le serveur n'a jamais lu démarre presque aussi vite qu'un autre** : dès que sa fiche est ouverte, ou qu'une carte est survolée un instant, le serveur lit d'avance le début et la fin du fichier. Mesuré du clic à la première image : 0,25 à 0,38 s au lieu de 0,55 à 1 s
- **La fiche montre la position quittée dès la sortie du lecteur**, même quand Jellyfin 12.1 l'écrit en retard ou la perd : « Reprendre » repart du bon endroit, avec une seule réécriture si la position manque encore 20 s plus tard
- **La lecture directe tient pendant une panne** : une coupure passagère du serveur Tentacle ou de Jellyfin la coupait jusqu'au redémarrage de l'application ; elle reprend désormais dès que le serveur répond
- **La bannière d'accueil montre le logo des films et des séries**, et celui de la série sur un épisode ; une série sans logo affiche son titre au lieu d'une image cassée
- La fiche d'une série d'une seule saison dit « 1 saison », et non plus « 1 saisons »
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture », même quand la lecture passe par le serveur Tentacle

### EN
- **The picture no longer shakes in full screen** on displays without a notch — MacBook Air, 13-inch MacBook Pro, Mac mini, iMac and external displays. The video jumped by the height of the menu bar several times per second; it now stays still
- **A title the server has never read starts almost as fast as any other**: as soon as its page is open, or a card is hovered for a moment, the server reads the start and the end of the file ahead of time. Measured from the click to the first frame: 0.25 to 0.38 s instead of 0.55 to 1 s
- **The title page shows the position you left as soon as you leave the player**, even when Jellyfin 12.1 writes it late or loses it: "Resume" starts from the right spot, with a single rewrite if the position is still missing 20 s later
- **Direct streaming holds through an outage**: a brief Tentacle server or Jellyfin outage turned it off until the app was restarted; it now comes back as soon as the server answers
- **The home banner shows the logo of movies and series**, and the series' logo on an episode; a series without a logo shows its title instead of a broken image
- A series with a single season says "1 season", no longer "1 seasons"
- A title already watched, played again then left partway, comes back in "Continue watching", even when playback goes through the Tentacle server

## [win-1.25.3]
<!-- Microsoft Store : 1500 caractères. Il part de la 1.25.0, comme macOS. -->
### FR
- **Un titre jamais lu démarre presque aussi vite qu'un autre** : le serveur lit d'avance le début et la fin du fichier dès que sa fiche s'ouvre ou qu'une carte est survolée — 0,25 à 0,38 s du clic à l'image, au lieu de 0,55 à 1 s
- **La reprise au bon endroit** : la fiche montre la position quittée dès la sortie du lecteur, même quand Jellyfin 12.1 l'écrit en retard ou la perd
- **La lecture directe tient pendant une panne** du serveur Tentacle ou de Jellyfin, au lieu de se couper jusqu'au redémarrage
- **La bannière d'accueil montre le logo des films et des séries** ; une série sans logo affiche son titre
- « 1 saison », et non plus « 1 saisons »
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture »

### EN
- **A title never read before starts almost as fast as any other**: the server reads the start and the end of the file ahead of time as soon as its page opens or a card is hovered — 0.25 to 0.38 s from the click to the picture, instead of 0.55 to 1 s
- **Resume at the right spot**: the title page shows the position you left as soon as you leave the player, even when Jellyfin 12.1 writes it late or loses it
- **Direct streaming holds through an outage** of the Tentacle server or Jellyfin, instead of turning off until a restart
- **The home banner shows the logo of movies and series**; a series without a logo shows its title
- "1 season", no longer "1 seasons"
- A title already watched, played again then left partway, comes back in "Continue watching"

## [1.25.2]
### FR
- **macOS : l'image ne vibre plus en plein écran** sur les écrans sans encoche — MacBook Air, MacBook Pro 13 pouces, Mac mini, iMac et écrans externes. La vidéo sautait de la hauteur de la barre de menus plusieurs fois par seconde ; elle reste désormais immobile

### EN
- **macOS: the picture no longer shakes in full screen** on displays without a notch — MacBook Air, 13-inch MacBook Pro, Mac mini, iMac and external displays. The video jumped by the height of the menu bar several times per second; it now stays still

## [1.25.1]
### FR
- **Sous Linux, n'importe quel titre démarre sans attendre la carte graphique** (KDE Plasma) : le lecteur est prêt dès l'ouverture de l'application et le reste d'un titre à l'autre. Le premier film d'une séance, ou un autre titre choisi après être revenu à la bibliothèque, ne recréent plus la sortie vidéo de mpv — trois quarts de seconde de pilote graphique à chaque fois. Mesuré de la demande de lecture à la première image : environ 1 s auparavant, 0,15 à 0,3 s désormais. Au repos, le lecteur prêt occupe 91 Mo de mémoire vidéo ; sur batterie, rien n'est gardé
- **Cartes NVIDIA : la sortie vidéo naît 160 ms plus vite** (Linux) : mpv n'y crée plus de file de calcul asynchrone, qui ne sert pas sur ces cartes
- **Un titre que le serveur n'a jamais lu démarre presque aussi vite qu'un autre** (Windows, macOS, Linux) : dès que sa fiche est ouverte, ou qu'une carte est survolée un instant, le serveur lit d'avance le début et la fin du fichier. Mesuré du clic à la première image : 0,25 à 0,38 s au lieu de 0,55 à 1 s

### EN
- **On Linux, any title starts without waiting for the graphics card** (KDE Plasma): the player is ready as soon as the app opens and stays ready from one title to the next. The first film of a session, or another title picked after going back to the library, no longer rebuild mpv's video output — three quarters of a second of graphics driver every time. Measured from the play request to the first frame: about 1 s before, 0.15 to 0.3 s now. At rest, the ready player uses 91 MB of video memory; on battery, nothing is kept
- **NVIDIA cards: the video output starts 160 ms sooner** (Linux): mpv no longer creates an async compute queue there, which these cards do not benefit from
- **A title the server has never read starts almost as fast as any other** (Windows, macOS, Linux): as soon as its page is open, or a card is hovered for a moment, the server reads the start and the end of the file ahead of time. Measured from the click to the first frame: 0.25 to 0.38 s instead of 0.55 to 1 s

## [1.25.0]
### FR
- **Vos statistiques** : une nouvelle page dit votre temps devant l'écran, vos genres, vos films préférés et vos acteurs favoris, votre rythme et vos records, ce que vous écoutez vraiment (« VF ou VO ? ») et l'origine des titres. Un lien public les partage, sans compte ni lecture possible, et se révoque à tout moment
- **Watch Together : le mode Affinité** — swipez ensemble les films, séries ou animés de la bibliothèque ; dès que tout le groupe aime le même titre, « C'est un match ! » propose de le regarder ensemble. Trois gestes, pas un de plus : j'aime, pas pour moi, annuler. Ouvrir ou quitter l'Affinité vaut pour tout le groupe
- **La saga d'un film** sur sa fiche : tous les volets dans l'ordre, leur rang, ceux que vous avez vus et celui qui vient ensuite
- **Des cartes plus claires** : plus de gros bouton Lecture au milieu des affiches, un « Lire » discret en tête des actions, et un clic sur une vignette 16:9 lance la lecture. Le même survol partout, recherche, pages des personnes et lignes d'épisodes comprises ; un seul marqueur « vu », et « Sur cet appareil » pour ce que vous avez téléchargé
- **Saisons et épisodes bien plus rapides** : la saison en cours s'ouvre d'emblée, une grosse saison s'affiche six fois plus vite, et les pastilles de saison se lisent sur n'importe quelle image
- **Bandes-annonces** : les bandes-annonces de saison, les bonus et les bandes-annonces locales s'affichent enfin sur la fiche. Un guide (Aide › Bandes-annonces) explique comment les obtenir, et un lien discret apparaît sur la fiche quand le serveur n'est pas réglé ; on peut le masquer pour de bon, sur tous ses appareils
- **Hors ligne** : la fiche d'un film ou d'une série téléchargés prend la nouvelle fiche, et l'accueil hors ligne se lit comme l'autre, avec Reprendre, À suivre et la place utilisée
- **Recommandations** : un « j'aime » dans Affiner met le cœur au titre, même s'il n'arrive dans la bibliothèque que plus tard ; un titre ajouté à Ma liste, aimé, vu ou noté quitte « Pour vous » quand vous quittez sa rangée, jamais sous le curseur ; un titre seulement dans Ma liste ne fausse plus vos goûts
- **Affiner** : glisser vers le bas passe le titre, et la carte jugée ne tremble plus en passant sous la suivante
- **Avec Jellyfin 12** : le choix de la version d'un film ou d'un épisode, « Fait partie de » sur la fiche, le filtre des bibliothèques par langue audio ou de sous-titres, et la VO parmi vos langues audio préférées
- **Le bouton Copier fonctionne** : il ne copiait rien dans l'application de bureau (les liens de partage de Ma liste et des favoris), et il dit maintenant si la copie a réussi
- **Des textes lisibles** : la fiche sur un décor clair, les légendes sous les cartes
- La mention légale du premier lancement s'ouvre dans la langue affichée
- **Administrateurs : la vue d'ensemble** dit si votre Jellyfin et sa dernière version publiée sont compatibles, montre l'état réel des réglages Jellyfin conseillés et les applique d'un clic quand c'est sûr, et compte les titres qui ont une bande-annonce, avec la raison de ceux qui n'en ont pas. Services dit si chaque greffon de détection des passages (génériques, résumés) est actif, installé ou absent
- **Administrateurs : « Accès au serveur »** dans la vue d'ensemble — le lien public et la lecture directe, chacun avec son état réellement vérifié depuis le serveur, ce que chaque adresse a répondu, pourquoi il compte et où le régler

### EN
- **Your stats**: a new page shows your screen time, your genres, your favorite movies and actors, your pace and your records, what you really listen to ("Dubbed or original?") and where your titles come from. A public link shares them, with no account and nothing playable, and can be revoked at any time
- **Watch Together: Affinity mode** — swipe the library's movies, series or anime together; as soon as the whole group likes the same title, "It's a match!" offers to watch it together. Three gestures, no more: like, not for me, undo. Opening or leaving Affinity applies to the whole group
- **A movie's saga** on its page: every installment in order, its rank, the ones you have watched and the one that comes next
- **Clearer cards**: no more big Play button in the middle of posters, a discreet "Play" leading the actions, and clicking a 16:9 thumbnail starts playback. The same hover everywhere, search, people pages and episode rows included; a single "watched" marker, and "On this device" for what you downloaded
- **Much faster seasons and episodes**: the current season opens right away, a large season shows up six times faster, and season pills read on any image
- **Trailers**: season trailers, extras and local trailers finally show on the title page. A guide (Help › Trailers) explains how to get them, and a discreet link appears on the title page when the server is not set up; it can be hidden for good, on all your devices
- **Offline**: a downloaded movie or series opens in the new title page, and the offline home reads like the online one, with Resume, Up next and the space used
- **Recommendations**: a "like" in Refine hearts the title, even if it only reaches the library later; a title added to My list, liked, watched or rated leaves "For you" once you leave its row, never under the pointer; a title that is only in My list no longer skews your taste
- **Refine**: dragging down skips the title, and the judged card no longer shakes by slipping under the next one
- **With Jellyfin 12**: pick the version of a movie or an episode, "Part of" on the title page, filter libraries by audio or subtitle language, and original language among your preferred audio languages
- **The Copy button works**: it copied nothing in the desktop app (the share links of My list and favorites), and it now tells you whether the copy succeeded
- **Readable text**: the title page on a light backdrop, the captions under cards
- The first-launch legal notice opens in the displayed language
- **Administrators: the overview** tells whether your Jellyfin and its latest published version are compatible, shows the real state of the recommended Jellyfin settings and applies them in one click when it is safe, and counts the titles that have a trailer, with the reason for those that do not. Services tells whether each segment-detection plugin (credits, recaps) is active, installed or missing
- **Administrators: "Server access"** in the overview — the public link and direct streaming, each with its state actually checked from the server, what each address answered, why it matters and where to set it

## [win-1.25.0]
<!-- Microsoft Store : 1500 caractères. Le bloc nu part vers macOS et Linux. -->
### FR
- **Vos statistiques** : temps passé, genres, favoris, records, « VF ou VO ? », à partager par un lien révocable
- **Watch Together : le mode Affinité** — swipez ensemble, et un match propose de regarder le titre à plusieurs
- **La saga d'un film** sur sa fiche, dans l'ordre
- **Des cartes plus claires** : un « Lire » discret, le même survol partout, un seul marqueur « vu »
- **Saisons et épisodes bien plus rapides**, la saison en cours d'emblée
- **Bandes-annonces** de saison, bonus et locales sur la fiche, un guide dans l'Aide et un rappel masquable
- **Hors ligne** : la nouvelle fiche et un accueil repensé
- **Affiner** : un « j'aime » met le cœur au titre, glisser vers le bas le passe
- **Avec Jellyfin 12** : choix de la version, filtres de langue, VO
- **Le bouton Copier fonctionne** de nouveau
- **Administrateurs** : compatibilité de Jellyfin, réglages conseillés et accès au serveur dans la vue d'ensemble

### EN
- **Your stats**: time spent, genres, favorites, records, "Dubbed or original?", shareable through a revocable link
- **Watch Together: Affinity mode** — swipe together, and a match offers to watch the title as a group
- **A movie's saga** on its page, in order
- **Clearer cards**: a discreet "Play", the same hover everywhere, a single "watched" marker
- **Much faster seasons and episodes**, the current season right away
- **Season trailers**, extras and local trailers on the title page, a guide in Help and a reminder you can hide
- **Offline**: the new title page and a redesigned home
- **Refine**: a "like" hearts the title, dragging down skips it
- **With Jellyfin 12**: version choice, language filters, original language
- **The Copy button works** again
- **Administrators**: Jellyfin compatibility, recommended settings and server access in the overview

## [1.24.0]
### FR
- **Une fiche média refaite** : le décor occupe tout l'écran, avec le logo du titre, la note en grand et vos marqueurs ; « Lecture » ou « Reprendre » indique le temps restant, les actions sont réunies en une capsule, et les images du titre s'ouvrent en plein écran
- **Un clic sur un acteur ou un membre de l'équipe** ouvre sa page : portrait, biographie et ses titres présents sur le serveur
- **Des affiches qui en disent plus** : la note du public et la vôtre, Ma liste, favori et déjà vu se lisent sans survoler ; au survol, la lecture au centre, les étoiles et les actions rapides
- **Affiner vos recommandations** : dans Recommandations, une pile de titres à juger (j'aime, coup de cœur, pas pour moi), au glisser ou au clavier. Chaque verdict pèse vraiment dans ce qui vous est proposé
- **Bibliothèque, Ma liste et Mes favoris refaits** avec un même panneau d'outils ; Ma liste range vos titres par étape (à découvrir, en cours, terminés), propose « Reprendre », la vue grille ou liste et un retrait annulable ; Mes favoris se regroupent par type, genre ou décennie. Le bouton Partager se voit enfin
- **Un seul retour** pour sortir d'une suite de titres similaires ouverts les uns après les autres
- **Connexion, inscription et mot de passe oublié refaits**, plus lisibles et accessibles, avec le choix de la langue
- **L'écran des téléchargements refait** : un bilan de la file et de l'espace utilisé, la bascule du mode hors ligne, des sections par série et « Réessayer » sur un échec
- **Les listes et fiches partagées refaites** : on voit ce qui est partagé et comment rejoindre le serveur

### EN
- **A redesigned title page**: the backdrop fills the screen, with the title's logo, the rating in large and your markers; "Play" or "Resume" shows the time left, actions are gathered in one capsule, and the title's images open full screen
- **Clicking an actor or a crew member** opens their page: portrait, biography and their titles on the server
- **Posters that say more**: the audience rating and yours, My list, favorite and watched read at a glance; on hover, play in the center, stars and quick actions
- **Refine your recommendations**: in Recommendations, a stack of titles to judge (like, love, not for me), by dragging or with the keyboard. Every verdict truly weighs on what you are offered
- **Library, My list and My favorites redesigned** with one shared toolbar; My list sorts your titles by stage (to discover, in progress, finished), offers "Resume", a grid or list view and an undoable removal; My favorites group by type, genre or decade. The Share button is finally visible
- **One back** to leave a chain of similar titles opened one after another
- **Sign in, sign up and forgotten password redesigned**, clearer and more accessible, with a language choice
- **The downloads screen redesigned**: a summary of the queue and the space used, the offline mode switch, sections per series and "Retry" on a failure
- **Shared lists and title pages redesigned**: you see what is shared and how to join the server

## [1.23.0]
### FR
- **Administration : une vue d'ensemble** — l'administration s'ouvre sur l'état de Jellyfin et de la base de données, les sessions en direct, les tickets ouverts, les mises à jour de plugins, les comptes et les invitations actives ; chaque tuile mène à sa section
- **Administration : un menu rangé en trois groupes** (Activité, Comptes, Serveur) qui reste à l'écran, et des pages qui prennent toute la largeur de la fenêtre
- **Des contours, survols et anneaux de focus s'affichent enfin** : épisode ou saison sélectionnés, tickets, champs de connexion et de mot de passe, boutons de l'administration
- **Administrateurs : les invitations refaites** — des préréglages (1, 5 ou 10 personnes, 1 à 30 jours), le lien prêt à copier dès la création, et chaque invitation avec son statut, son échéance et les comptes qu'elle a ouverts. Le lien copié mène enfin au serveur : il pointait vers l'application elle-même et ne s'ouvrait nulle part
- **Administrateurs : la page Services refaite** — l'état de chaque service d'un regard, une section par service, les modifications non enregistrées visibles et annulables ; Jellyfin se teste sans ressortir la clé d'administration (serveur 1.19.3), et la réinitialisation du serveur demande de taper « réinitialiser »
- **Le bandeau « Clé Jellyfin hors service » s'affiche de nouveau** : il ne se montrait plus depuis la 1.20.9
- **Administrateurs : la page Utilisateurs refaite** — la photo de chaque compte, un résumé (comptes, actifs sur 7 jours, appareils jumelés), la recherche, un filtre et un tri ; un compte s'ouvre en fiche avec son activité, ses droits de téléchargement, ses appareils jumelés à révoquer et « Voir en tant que »
- **Administrateurs : la page Métadonnées refaite** — l'état de la clé TMDB d'un regard, testée sans être enregistrée, remplacée, retirée après confirmation ; un refus dit s'il vient de TMDB ou du réseau du serveur ; le calcul des recommandations se suit en direct ; la région se choisit parmi les pays couverts par TMDB, avec drapeaux, recherche et aperçu de leurs plateformes (serveur 1.19.3)
- **Administrateurs : la page Plugins refaite** — des cartes qui disent où en est chaque plugin (actif, mise à jour disponible, module serveur), un geste par carte avec son propre état ; un marketplace avec recherche, catégories et fiche détaillée (notes de version, dépôt) ; des sources qui disent ce que leur registre a donné. Le redémarrage du serveur qu'impose un module serveur est annoncé, puis suivi jusqu'au retour du serveur (serveur 1.19.3)

### EN
- **Administration: an overview** — administration opens on Jellyfin and database health, live sessions, open tickets, plugin updates, accounts and active invitations; every tile leads to its section
- **Administration: a menu sorted into three groups** (Activity, Accounts, Server) that stays on screen, and pages that use the full width of the window
- **Outlines, hover states and focus rings finally show up**: selected episode or season, tickets, sign-in and password fields, administration buttons
- **Administrators: invitations redesigned** — presets (1, 5 or 10 people, 1 to 30 days), the link ready to copy as soon as it is created, and each invitation with its status, expiry and the accounts it opened. The copied link now leads to the server: it pointed to the app itself and opened nowhere
- **Administrators: the Services page redesigned** — every service's state at a glance, one section per service, unsaved changes visible and cancellable; Jellyfin can be tested without digging out the admin key again (server 1.19.3), and resetting the server asks you to type "reset"
- **The "Jellyfin key out of service" banner shows again**: it had stopped appearing since 1.20.9
- **Administrators: the Users page redesigned** — each account's photo, a summary (accounts, active in the last 7 days, paired devices), search, a filter and sorting; an account opens into a sheet with its activity, download rights, paired devices to revoke and "View as"
- **Administrators: the Metadata page redesigned** — the TMDB key's state at a glance, tested without saving, replaced, removed after confirmation; a rejection says whether it comes from TMDB or from the server's network; the recommendation run can be followed live; the region is picked among the countries TMDB covers, with flags, search and a preview of their platforms (server 1.19.3)
- **Administrators: the Plugins page redesigned** — cards telling where each plugin stands (enabled, update available, server module), one action per card with its own state; a marketplace with search, categories and a detail sheet (release notes, repository); sources telling what their registry returned. The server restart a server module requires is announced, then followed until the server is back (server 1.19.3)

## [1.22.0]
### FR
- **Une recherche digne de ce nom** : ⌘K ou Ctrl+K où que vous soyez, ou un clic dans la barre — les résultats arrivent à chaque lettre, en quelques millisecondes, calculés par le serveur Tentacle. Les fautes de frappe se corrigent (« Résultats pour … »), la suite du titre se propose en gris (⇥ l'accepte), et l'on trouve aussi par acteur, réalisateur, genre ou studio, chacun avec sa page. Le meilleur résultat se lance d'un clic
- **Une nouvelle barre de navigation** : une capsule qui flotte au-dessus du contenu, avec un onglet par bibliothèque — plus de menu à ouvrir pour atteindre « Films ». Ce qui n'a pas de place passe dans « Plus », qui prend le nom de la page courante quand elle y est rangée
- **La barre se personnalise** : un clic droit sur un onglet le retire — bibliothèques comprises —, et « Personnaliser la barre » (dans « Plus ») permet de tout réordonner en glissant, d'épingler Ma liste, Mes favoris ou une extension, et de revenir à la barre d'origine
- **Les recherches des bibliothèques, de Ma liste et de Mes favoris** : une croix pour effacer, le nombre de titres trouvés au bout du champ, et quand rien ne répond, la bonne orthographe proposée (« Essayer « dune » ») et la recherche dans tout Tentacle
- **Watch Together : créer un groupe ne lance plus l'invitation d'office** — on arrive sur le groupe (ce qui est au programme, qui est là), puis on invite une ou plusieurs personnes ; les invitations restent affichées « en attente » jusqu'à la réponse
- **« Retour » dès l'écran de chargement** : un film qui tarde à démarrer (serveur lent, transcodage qui s'amorce) se quitte d'un clic ou d'Échap, sans attendre
- **Seulement des films et des séries** : les bibliothèques que Tentacle ne sait pas lire (musique, livres, photos, vidéos personnelles…) n'apparaissent plus — ni onglet, ni rangée, ni page vide ; les films, les séries et les animés restent
- **Fermer l'application en pleine lecture arrête vraiment la lecture sur le serveur** : Jellyfin continuait d'afficher le film « en cours » pendant cinq minutes après la fermeture de la fenêtre — le message de fin, parti de la page, n'atteignait jamais le serveur. L'application l'envoie désormais elle-même avant de quitter, à la bonne position, que la lecture passe en direct ou par le serveur Tentacle
- **C'est le serveur Tentacle qui suit la lecture** : l'application lui confie sa position sur la connexion déjà ouverte, et Jellyfin ne reçoit plus un report toutes les dix secondes — seulement ce qui change (pause, reprise, saut, pistes) et un signe de vie toutes les quatre minutes. Si l'application plante ou perd le réseau, le serveur arrête la lecture de lui-même, à la bonne position
- **Le tableau de bord de Jellyfin pilote l'application** : pause, reprise, arrêt, saut, pistes — et les messages de l'administrateur s'affichent, même en pleine lecture ; un message temporaire affiche son compte à rebours, suspendu tant qu'on le survole
- **Administrateurs : « Sessions en direct »** montre qui regarde quoi, sur quelle application et en quelle version, comment le média arrive — lecture directe, remux (sans perte, presque rien pour le serveur), transcodage audio ou transcodage (le plus lourd), et pourquoi — et les séances Watch Together. Pause, arrêt et message, pour une personne ou tout un groupe : chaque commande se voit, de l'envoi (« Pause demandée… ») à l'effet constaté (« En pause »)
- **Sous Linux, la vidéo suit la fenêtre réduite** : réduire l'application en pleine lecture laissait l'image à l'écran, détachée de tout ; elle se réduit et revient désormais avec la fenêtre (KDE Plasma et X11)
- **Alt+Tab montre la lecture en cours** (Linux, KDE Plasma) : le sélecteur de fenêtres ne présentait que l'interface ; la vidéo y paraît sous le nom et l'icône de Tentacle
- Nécessite un serveur 1.19.0 ou plus

### EN
- **Search worthy of the name**: ⌘K or Ctrl+K from anywhere, or a click in the bar — results arrive with every letter, in a few milliseconds, computed by the Tentacle server. Typos get corrected ("Results for …"), the rest of the title is suggested in grey (⇥ accepts it), and you can also search by actor, director, genre or studio, each with its own page. The top result plays in one click
- **A new navigation bar**: a capsule floating above the content, with one tab per library — no more menu to open to reach "Movies". What does not fit goes into "More", which takes the current page's name when it lives there
- **Make the bar your own**: right-click a tab to remove it — libraries included — and "Customize the bar" (in "More") lets you reorder everything by dragging, pin My List, My Favorites or an extension, and go back to the original bar
- **Library, My List and My Favorites search**: a cross to clear, the number of titles found at the end of the field, and when nothing matches, the right spelling suggested ("Try 'dune'") and a search across all of Tentacle
- **Watch Together: creating a group no longer jumps straight to invitations** — you land on the group (what is playing, who is there), then invite one or more people; invites stay listed as "waiting" until they get an answer
- **"Back" right from the loading screen**: a film that is slow to start (slow server, transcoding spinning up) can be left with a click or Esc, without waiting
- **Movies and shows only**: libraries Tentacle cannot play (music, books, photos, home videos…) no longer appear — no tab, no row, no empty page; movies, shows and anime stay
- **Closing the app during playback really stops playback on the server**: Jellyfin kept showing the film as "playing" for five minutes after the window was closed — the final message, sent from the page, never reached the server. The app now sends it itself before quitting, at the right position, whether playback goes direct or through the Tentacle server
- **The Tentacle server tracks playback**: the app hands it its position over the connection it already holds, and Jellyfin no longer gets a report every ten seconds — only what changes (pause, resume, seek, tracks) and a sign of life every four minutes. If the app crashes or loses the network, the server stops playback on its own, at the right position
- **Jellyfin's dashboard controls the app**: pause, resume, stop, seek, tracks — and the administrator's messages show up, even during playback; a temporary message shows its countdown, held while you hover it
- **Administrators: "Live sessions"** shows who is watching what, on which app and version, how the media gets there — direct play, remux (lossless, next to nothing for the server), audio transcode or transcoding (the heaviest), and why — and Watch Together sessions. Pause, stop and message, for one person or a whole group: every command shows, from sending ("Pause requested…") to the observed effect ("Paused")
- **On Linux, the video follows the minimized window**: minimizing the app during playback left the picture on screen, detached from everything; it now minimizes and comes back with the window (KDE Plasma and X11)
- **Alt+Tab shows what is playing** (Linux, KDE Plasma): the window switcher only showed the interface; the video now appears there under Tentacle's name and icon
- Requires a server on 1.19.0 or newer

## [win-1.22.0]
<!-- Bloc Windows : le bloc nu dépasse les 1500 caractères du Microsoft Store,
     qui le couperait à la puce EN SILENCE — la ligne de compatibilité serveur
     passerait à la trappe. Ici : le même contenu, resserré, et rien de ce qui
     ne concerne que Linux. -->
### FR
- **Une recherche digne de ce nom** : Ctrl+K ou la barre — des résultats à chaque lettre, en quelques millisecondes, les fautes de frappe corrigées, et la recherche par acteur, réalisateur, genre ou studio
- **Une nouvelle barre de navigation** : un onglet par bibliothèque, à réordonner, retirer ou épingler (clic droit, « Personnaliser la barre »)
- **Watch Together** : créer un groupe n'impose plus l'invitation, on invite ensuite une ou plusieurs personnes
- **« Retour » dès l'écran de chargement** : un film qui tarde à démarrer se quitte d'un clic ou d'Échap
- **Seulement des films et des séries** : les bibliothèques de musique, de livres ou de photos n'apparaissent plus
- **Fermer l'application en pleine lecture arrête vraiment la lecture sur le serveur** : Jellyfin ne la montre plus « en cours » pendant cinq minutes
- **C'est le serveur Tentacle qui suit la lecture** : bien moins de requêtes vers Jellyfin, et un arrêt à la bonne position même après un plantage
- **Le tableau de bord de Jellyfin pilote l'application** : pause, reprise, arrêt, saut, pistes — et les messages de l'administrateur s'affichent, même en pleine lecture
- **Administrateurs : « Sessions en direct »** : qui regarde quoi et en quelle version, remux et transcodages distingués, chaque commande suivie jusqu'à son effet
- Nécessite un serveur 1.19.0 ou plus

### EN
- **Search worthy of the name**: Ctrl+K or the bar — results with every letter, in a few milliseconds, typos corrected, and search by actor, director, genre or studio
- **A new navigation bar**: one tab per library, to reorder, remove or pin (right-click, "Customize the bar")
- **Watch Together**: creating a group no longer forces the invite step; invite one or more people afterwards
- **"Back" right from the loading screen**: a film that is slow to start can be left with a click or Esc
- **Movies and shows only**: music, book and photo libraries no longer appear
- **Closing the app during playback really stops playback on the server**: Jellyfin no longer shows it as "playing" for five minutes
- **The Tentacle server tracks playback**: far fewer requests to Jellyfin, and a stop at the right position even after a crash
- **Jellyfin's dashboard controls the app**: pause, resume, stop, seek, tracks — and the administrator's messages show up, even during playback
- **Administrators: "Live sessions"**: who is watching what and on which version, remux and transcodes told apart, every command tracked to its effect
- Requires a server on 1.19.0 or newer

## [1.21.4]
### FR
- **Sous Linux, l'épisode suivant démarre en un quart de seconde** (KDE Plasma) : mpv reste au chaud entre deux lectures — sa sortie vidéo, son décodeur et sa fenêtre survivent au changement de fichier, là où chaque épisode recréait tout, trois quarts de seconde de pilote graphique puis une demi-seconde d'attente fixe à l'arrêt. Mesuré : 262 ms au lieu de 1,9 s
- **La lecture ne retient plus l'application** (Linux) : mpv était interrogé depuis le thread principal au moment précis où il montait sa sortie vidéo, et tout attendait avec lui — jusqu'à 216 ms par épisode
- **La fenêtre vidéo n'est plus recollée à chaque film** (Linux, KDE Plasma) : la vérification du calage lisait l'échelle d'un autre écran et reposait la colle après chaque première image ; elle mesure désormais au bon moment, à la bonne échelle, et la colle, posée une fois, ne laisse plus rien derrière elle dans le compositeur
- **Les nuanceurs de mpv sont mis en cache, et les réglages d'ouverture partent d'un trait** (Windows, macOS, Linux) : le cache n'existait pas sous libmpv, et cinq allers-retours précédaient chaque ouverture
- Nécessite un serveur 1.17.3 ou plus

### EN
- **On Linux, the next episode starts in a quarter of a second** (KDE Plasma): mpv stays warm between two playbacks — its video output, decoder and window survive the file change, where every episode used to rebuild everything, three quarters of a second of graphics driver and then a fixed half-second wait on stop. Measured: 262 ms instead of 1.9 s
- **Playback no longer holds the application** (Linux): mpv was queried from the main thread at the very moment it was setting up its video output, and everything waited with it — up to 216 ms per episode
- **The video window is no longer re-glued on every film** (Linux, KDE Plasma): the alignment check read another screen's scale and re-applied the glue after every first frame; it now measures at the right moment, at the right scale, and the glue, applied once, leaves nothing behind in the compositor
- **mpv's shaders are cached, and the opening settings are sent in one go** (Windows, macOS, Linux): the cache did not exist under libmpv, and five round trips preceded every open
- Requires a server on 1.17.3 or newer

## [1.21.3]
### FR
- **Regarder ensemble, vraiment ensemble** : la synchronisation du visionnage de groupe est refondue. La reprise après une pause est planifiée par le serveur — chaque lecteur s'y cale et démarre en avance de sa propre latence, au lieu de repartir à la réception du message ; après un saut, la salle attend que chacun soit posé sur l'image visée avant de repartir au même instant ; la dérive se corrige en continu par une variation de vitesse inaudible (±5 % au plus, hauteur préservée). Le compte à rebours d'un saut est celui de la salle, réglé par l'hôte : le même chiffre chez tous, un clic saute, une croix éteint pour tous. L'écart de chaque membre se lit dans le panneau du groupe
- **La position de mpv est lue sur son horloge audio** : ce qui sort du haut-parleur à l'instant, et non l'image en file d'affichage, qui avance par sauts de 40 ms — c'est aussi ce que mesure un navigateur, et deux lecteurs comparés sur la même horloge n'ont plus ce décalage d'une image, que l'on entendait comme un léger écho entre un ordinateur et un onglet web
- **En transcodage, un saut atterrit là où vous l'avez demandé** : la liste de lecture du serveur annonce ses segments à trois secondes près, mais leur contenu commence à l'image clé suivante — mpv atterrissait une à dix secondes trop loin à chaque déplacement, et en séance de groupe il ne parvenait jamais à se caler sur la position commune. Le lecteur recule désormais le décodeur avant chaque saut et vient s'arrêter à l'image
- **La barre des tâches ne passe plus devant le film** (Linux) : en plein écran, le panneau du bureau pouvait s'afficher par-dessus l'image — le plus souvent au retour de la souris depuis un autre écran. Il ne l'a jamais recouverte : il s'intercalait entre la vidéo et la fenêtre, transparente, qui la laissait voir
- **L'icône de l'application a ses coins arrondis** (Windows, Linux, macOS) : elle s'affichait en carré dans la barre des tâches et dans le Dock, là où l'App Store la montre déjà arrondie sur un Mac récent. Sous Linux, une mise à jour la rafraîchit désormais — l'AppImage ne remplaçait que le programme, et la barre des tâches gardait l'icône du jour de l'installation
- Nécessite un serveur 1.17.3 ou plus

### EN
- **Watching together, truly together**: group-watch synchronization is rebuilt. Resuming after a pause is scheduled by the server — every player lines up on it and starts early by its own latency, instead of restarting when the message arrives; after a seek, the room waits until everyone is settled on the target frame before restarting at the same instant; drift is corrected continuously by an inaudible speed change (±5 % at most, pitch preserved). The skip countdown belongs to the room and follows the host's settings: the same number for everyone, a click skips, a cross turns it off for all. Each member's offset shows in the group panel
- **mpv's position is read from its audio clock**: what comes out of the speaker right now, not the frame queued for display, which moves in 40 ms steps — that is also what a browser measures, and two players compared on the same clock no longer carry that one-frame offset, heard as a slight echo between a computer and a web tab
- **While transcoding, a seek lands where you asked**: the server's playlist announces its segments to the nearest three seconds, but their content starts at the next keyframe — mpv landed one to ten seconds too far on every move, and in a group session it could never settle on the shared position. The player now backs the decoder up before each seek and stops on the exact frame
- **The taskbar no longer sits in front of the film** (Linux): in fullscreen, the desktop panel could show up over the picture — most often when the mouse came back from another screen. It never covered it: it slipped between the video and our window, which is transparent and let it through
- **The app icon has rounded corners** (Windows, Linux, macOS): it appeared as a square in the taskbar and in the Dock, where the App Store already shows it rounded on a recent Mac. On Linux an update now refreshes it — the AppImage only replaced the program, and the taskbar kept the icon from installation day
- Requires a server on 1.17.3 or newer

## [win-1.21.3]
<!-- Bloc Windows par LONGUEUR, pas par point de départ : le bloc nu dépasse les
     1500 caractères du Microsoft Store, qui coupe à la puce en silence — la
     puce de l'icône (Windows compris) partait à la trappe. Mêmes nouveautés,
     dites court. Commentaire posé AVANT ### FR (cf. mac-1.21.2). -->
### FR
- **Regarder ensemble, vraiment ensemble** : la reprise après une pause est planifiée par le serveur et chaque lecteur s'y cale ; après un saut, la salle attend que chacun soit posé sur l'image visée ; la dérive se corrige en continu par une variation de vitesse inaudible. Le compte à rebours d'un saut est celui de la salle, réglé par l'hôte, et l'écart de chaque membre se lit dans le panneau du groupe
- **La position de mpv est lue sur son horloge audio**, celle qu'un navigateur mesure aussi : plus de décalage d'une image, entendu comme un léger écho entre un ordinateur et un onglet web
- **En transcodage, un saut atterrit là où vous l'avez demandé** : mpv atterrissait une à dix secondes trop loin, et ne parvenait jamais à se caler sur la position d'une séance de groupe
- **L'icône de l'application a ses coins arrondis** : elle s'affichait en carré dans la barre des tâches
- Nécessite un serveur 1.17.3 ou plus

### EN
- **Watching together, truly together**: resuming after a pause is scheduled by the server and every player lines up on it; after a seek, the room waits until everyone is settled on the target frame; drift is corrected continuously by an inaudible speed change. The skip countdown belongs to the room, set by the host, and each member's offset shows in the group panel
- **mpv's position is read from its audio clock**, the one a browser measures too: no more one-frame offset, heard as a slight echo between a computer and a web tab
- **While transcoding, a seek lands where you asked**: mpv landed one to ten seconds too far, and could never settle on a group session's position
- **The app icon has rounded corners**: it appeared as a square in the taskbar
- Requires a server on 1.17.3 or newer

## [win-1.21.2]
<!-- Bloc Windows : la 1.21.1 EST arrivée sur le Microsoft Store, donc Windows
     ne reçoit que ce qui a suivi — et rien de ce qui ne concerne que macOS
     (fenêtre Intel, écran SDR, ombre de fenêtre, panneau de greffon). Sans ce
     bloc, le Store lirait le bloc nu et tronquerait à 1500 caractères, EN
     SILENCE : la ligne de compatibilité serveur y passait déjà à la trappe en
     1.21.1 (1495 caractères sur 1500). -->
### FR
- **La note s'affiche sur toutes les cartes, et c'est la bonne** : un lot « +6 épisodes » ou un épisode isolé porte la note de sa SÉRIE — c'est déjà son affiche et son titre qu'ils montrent. Les vignettes d'épisodes, la recherche et le catalogue hors ligne en ont une, eux aussi
- **Ma liste et Mes favoris se cherchent et se filtrent** : recherche, genres, années, note minimum, plateformes, tri et compte de résultats — les filtres de la bibliothèque, au même endroit et au même rendu, avec une bannière. Il fallait jusqu'ici faire défiler des centaines d'affiches
- **Le réglage « Qualité de rendu » disparaît** : son mode « Économe » allégeait le lissage de l'image, là où le coût est dans le décodage. Un seul rendu désormais, et le réglage laissé sur l'appareil est effacé au démarrage
- **L'affichage interne de mpv ne dessine plus par-dessus la vidéo** : ce qui paraît pendant la lecture est l'interface, une seule fois
- **La note d'un titre recommandé reste lisible** : « Ne plus me proposer » la recouvrait au survol d'une carte étroite
- Nécessite un serveur 1.17.2 ou plus

### EN
- **Every card shows a score, and it is the right one**: a “+6 episodes” batch or a lone episode carries its SERIES score — it is already the show's poster and title they display. Episode thumbnails, search results and the offline catalogue have one too
- **My List and My Favorites can be searched and filtered**: search, genres, years, minimum score, platforms, sorting and a result count — the library's own filters, in the same place with the same look, with a banner. Until now you scrolled through hundreds of posters
- **The "Rendering quality" setting is gone**: its "Data saver" mode eased the picture's smoothing passes, where the cost is in decoding. One renderer from now on, and the setting left on the device is cleared at startup
- **mpv's own on-screen display no longer draws over the video**: what appears during playback is the interface, once
- **A recommended title's score stays readable**: "Stop suggesting this" covered it when hovering a narrow card
- Requires a server on 1.17.2 or newer

## [mac-1.21.2]
<!-- Bloc macOS CUMULATIF : 1.21.1 → 1.21.2. L'App Store est resté en 1.21.0 —
     la 1.21.1 est partie sur le Microsoft Store et sur la Release GitHub Linux,
     nulle part ailleurs. Sans ce cumul, les neuf nouveautés de la 1.21.1
     (plafond de débit, « Sur cet appareil », téléchargement par série, accueil
     hors ligne, détail des transferts…) ne seraient jamais annoncées aux
     utilisateurs Mac. Le bloc nu ## [1.21.1] reste l'archive de ce que Windows
     et Linux ont reçu, et ne bouge plus. Commentaire posé AVANT ### FR : placé
     après les puces, il serait happé par la dernière section. -->
### FR
- **La note s'affiche sur toutes les cartes, et c'est la bonne** : un lot « +6 épisodes » ou un épisode isolé porte la note de sa SÉRIE — c'est déjà son affiche et son titre qu'ils montrent. Les vignettes d'épisodes, la recherche et le catalogue hors ligne en ont une, eux aussi
- **Ma liste et Mes favoris se cherchent et se filtrent** : recherche, genres, années, note minimum, plateformes, tri et compte de résultats — les filtres de la bibliothèque, au même endroit et au même rendu, avec une bannière. Il fallait jusqu'ici faire défiler des centaines d'affiches
- **Le réglage « Qualité de rendu » disparaît** : son mode « Économe » allégeait le lissage de l'image, là où le coût est dans le décodage. Un seul rendu désormais, et le réglage laissé sur l'appareil est effacé au démarrage
- **L'affichage interne de mpv ne dessine plus par-dessus la vidéo** : ce qui paraît pendant la lecture est l'interface, une seule fois
- **La note d'un titre recommandé reste lisible** : « Ne plus me proposer » la recouvrait au survol d'une carte étroite
- **Le panneau d'un module ne fige plus la fenêtre entière** (macOS) : ouvrir les filtres d'un greffon floutait et assombrissait tout, sans plus rien de cliquable nulle part
- **Sur un Mac à processeur Intel, la vidéo tient dans une seule fenêtre** : elle est peinte dans la nôtre au lieu d'une seconde calée dessous, et le décodage matériel y propose la copie mémoire avant tout repli logiciel. La machine chauffait dès la première image d'un film
- **Un écran SDR n'affiche plus des couleurs délavées** (macOS) : la chaîne vidéo n'y impose plus la courbe HDR, et la vue repasse en huit bits
- **La fenêtre ne coûte plus rien quand rien ne bouge** (macOS) : son ombre, invisible sur une fenêtre transparente, était recalculée à chaque image — 72 % du processeur graphique sur l'accueil au repos, contre 19 % sans elle
- **Pour les administrateurs : un plafond de débit des téléchargements**, réglable dans la page Téléchargements de l'administration — clients extérieurs et réseau local séparément, avec des adresses à traiter comme locales, partagé équitablement entre les comptes (serveur 1.17.2 ou plus)
- **« Sur cet appareil » se trouve enfin** : le catalogue de ce que la machine porte s'ouvre depuis le menu du profil, serveur joignable ou non — il fallait jusqu'ici attendre une coupure pour revoir ce qu'on avait gardé
- **Une bascule hors ligne qui s'explique** : un bandeau dit pourquoi l'application vient de passer au contenu local, au lieu de laisser la bibliothèque rétrécir en silence
- **Toute une série depuis sa fiche** : le bouton de téléchargement apparaît sur les séries, avec une case par saison ; depuis un épisode, on élargit à sa saison ou à toute la série sans quitter la fenêtre
- **Un accueil hors ligne à part entière** : bandeau avec le logo du titre et la reprise, résumé de la machine (titres, espace, dernier ajout), filtre par bibliothèque, et des écrans vides qui proposent quelque chose
- **Les transferts disent ce qui se passe** : étape en cours (transfert puis finalisation), débit, temps restant, pourcentage, cause exacte d'une erreur et délai avant la prochaine tentative
- **« Tout mettre en pause »** : suspendre une saison demandait vingt-quatre clics
- **Une pause ou une annulation ne repart plus toute seule** : un transfert coupé net était pris pour une panne, et relancé cinq secondes plus tard
- **En visionnage de groupe, refuser de passer l'intro vaut vraiment pour tous** : la croix masquait le bouton chez chacun, mais un compte à rebours pouvait repartir — sur un second appareil du même compte, ou après un recalage de position — et son saut entraînait toute la salle. Le refus tient désormais jusqu'à l'épisode suivant, seul l'hôte passe l'intro automatiquement (les autres gardent le bouton, sans décompte), et vos autres appareils reçoivent aussi le refus (serveur 1.17.2 ou plus)
- Nécessite un serveur 1.17.2 ou plus

### EN
- **Every card shows a score, and it is the right one**: a “+6 episodes” batch or a lone episode carries its SERIES score — it is already the show's poster and title they display. Episode thumbnails, search results and the offline catalogue have one too
- **My List and My Favorites can be searched and filtered**: search, genres, years, minimum score, platforms, sorting and a result count — the library's own filters, in the same place with the same look, with a banner. Until now you scrolled through hundreds of posters
- **The "Rendering quality" setting is gone**: its "Data saver" mode eased the picture's smoothing passes, where the cost is in decoding. One renderer from now on, and the setting left on the device is cleared at startup
- **mpv's own on-screen display no longer draws over the video**: what appears during playback is the interface, once
- **A recommended title's score stays readable**: "Stop suggesting this" covered it when hovering a narrow card
- **A plugin's panel no longer freezes the whole window** (macOS): opening a module's filters blurred and darkened everything, with nothing left to click anywhere
- **On an Intel Mac, video fits in a single window**: it is painted inside ours instead of a second one parked underneath, and hardware decoding there offers the memory copy before any software fallback. The machine used to heat up from a film's first frame
- **An SDR display no longer shows washed-out colours** (macOS): the video chain stops forcing the HDR curve on it, and the view goes back to eight bits
- **The window costs nothing when nothing moves** (macOS): its shadow, invisible on a transparent window, was recomputed on every frame — 72% of the GPU on an idle home screen, against 19% without it
- **For administrators: a download speed cap**, set from the admin Downloads page — external clients and local network separately, with addresses to treat as local, shared fairly between accounts (server 1.17.2 or newer)
- **"On this device" is finally findable**: the catalogue of what the machine holds opens from the profile menu, server reachable or not — until now you had to wait for an outage to see what you had kept
- **An offline switch that explains itself**: a banner says why the app just fell back to local content, instead of letting the library shrink in silence
- **A whole show from its page**: the download button now appears on shows, with one checkbox per season; from an episode you can widen to its season or the whole show without leaving the window
- **A real offline home**: a banner with the title's logo and resume, a summary of the machine (titles, space, last added), a filter by library, and empty screens that offer something
- **Transfers say what is happening**: current step (transfer then finalizing), rate, time left, percentage, the exact cause of an error and the delay before the next attempt
- **"Pause everything"**: pausing a season used to take twenty-four clicks
- **A pause or a cancel never restarts on its own**: a transfer cut short was taken for a failure, and retried five seconds later
- **In group watching, refusing to skip the intro truly counts for everyone**: the cross hid the button for each member, but a countdown could start again — on a second device signed in with the same account, or after a position correction — and its skip dragged the whole room along. The refusal now holds until the next episode, only the host skips the intro automatically (everyone else keeps the button, without a countdown), and your other devices receive the refusal too (server 1.17.2 or newer)
- Requires a server on 1.17.2 or newer

## [1.21.2]
### FR
- **La note s'affiche sur toutes les cartes, et c'est la bonne** : un lot « +6 épisodes » ou un épisode isolé porte la note de sa SÉRIE — c'est déjà son affiche et son titre qu'ils montrent. Les vignettes d'épisodes, la recherche et le catalogue hors ligne en ont une, eux aussi
- **Ma liste et Mes favoris se cherchent et se filtrent** : recherche, genres, années, note minimum, plateformes, tri et compte de résultats — les filtres de la bibliothèque, au même endroit et au même rendu, avec une bannière. Il fallait jusqu'ici faire défiler des centaines d'affiches
- **Le réglage « Qualité de rendu » disparaît** : son mode « Économe » allégeait le lissage de l'image, là où le coût est dans le décodage. Un seul rendu désormais, et le réglage laissé sur l'appareil est effacé au démarrage
- **L'affichage interne de mpv ne dessine plus par-dessus la vidéo** : ce qui paraît pendant la lecture est l'interface, une seule fois
- **La note d'un titre recommandé reste lisible** : « Ne plus me proposer » la recouvrait au survol d'une carte étroite
- **Le panneau d'un module ne fige plus la fenêtre entière** (macOS) : ouvrir les filtres d'un greffon floutait et assombrissait tout, sans plus rien de cliquable nulle part
- **Sur un Mac à processeur Intel, la vidéo tient dans une seule fenêtre** : elle est peinte dans la nôtre au lieu d'une seconde calée dessous, et le décodage matériel y propose la copie mémoire avant tout repli logiciel. La machine chauffait dès la première image d'un film
- **Un écran SDR n'affiche plus des couleurs délavées** (macOS) : la chaîne vidéo n'y impose plus la courbe HDR, et la vue repasse en huit bits
- **La fenêtre ne coûte plus rien quand rien ne bouge** (macOS) : son ombre, invisible sur une fenêtre transparente, était recalculée à chaque image — 72 % du processeur graphique sur l'accueil au repos, contre 19 % sans elle
- Nécessite un serveur 1.17.2 ou plus

### EN
- **Every card shows a score, and it is the right one**: a “+6 episodes” batch or a lone episode carries its SERIES score — it is already the show's poster and title they display. Episode thumbnails, search results and the offline catalogue have one too
- **My List and My Favorites can be searched and filtered**: search, genres, years, minimum score, platforms, sorting and a result count — the library's own filters, in the same place with the same look, with a banner. Until now you scrolled through hundreds of posters
- **The "Rendering quality" setting is gone**: its "Data saver" mode eased the picture's smoothing passes, where the cost is in decoding. One renderer from now on, and the setting left on the device is cleared at startup
- **mpv's own on-screen display no longer draws over the video**: what appears during playback is the interface, once
- **A recommended title's score stays readable**: "Stop suggesting this" covered it when hovering a narrow card
- **A plugin's panel no longer freezes the whole window** (macOS): opening a module's filters blurred and darkened everything, with nothing left to click anywhere
- **On an Intel Mac, video fits in a single window**: it is painted inside ours instead of a second one parked underneath, and hardware decoding there offers the memory copy before any software fallback. The machine used to heat up from a film's first frame
- **An SDR display no longer shows washed-out colours** (macOS): the video chain stops forcing the HDR curve on it, and the view goes back to eight bits
- **The window costs nothing when nothing moves** (macOS): its shadow, invisible on a transparent window, was recomputed on every frame — 72% of the GPU on an idle home screen, against 19% without it
- Requires a server on 1.17.2 or newer

## [1.21.1]
### FR
- **Pour les administrateurs : un plafond de débit des téléchargements**, réglable dans la page Téléchargements de l'administration — clients extérieurs et réseau local séparément, avec des adresses à traiter comme locales, partagé équitablement entre les comptes (serveur 1.17.2 ou plus)
- **« Sur cet appareil » se trouve enfin** : le catalogue de ce que la machine porte s'ouvre depuis le menu du profil, serveur joignable ou non — il fallait jusqu'ici attendre une coupure pour revoir ce qu'on avait gardé
- **Une bascule hors ligne qui s'explique** : un bandeau dit pourquoi l'application vient de passer au contenu local, au lieu de laisser la bibliothèque rétrécir en silence
- **Toute une série depuis sa fiche** : le bouton de téléchargement apparaît sur les séries, avec une case par saison ; depuis un épisode, on élargit à sa saison ou à toute la série sans quitter la fenêtre
- **Un accueil hors ligne à part entière** : bandeau avec le logo du titre et la reprise, résumé de la machine (titres, espace, dernier ajout), filtre par bibliothèque, et des écrans vides qui proposent quelque chose
- **Les transferts disent ce qui se passe** : étape en cours (transfert puis finalisation), débit, temps restant, pourcentage, cause exacte d'une erreur et délai avant la prochaine tentative
- **« Tout mettre en pause »** : suspendre une saison demandait vingt-quatre clics
- **Une pause ou une annulation ne repart plus toute seule** : un transfert coupé net était pris pour une panne, et relancé cinq secondes plus tard
- **En visionnage de groupe, refuser de passer l'intro vaut vraiment pour tous** : la croix masquait le bouton chez chacun, mais un compte à rebours pouvait repartir — sur un second appareil du même compte, ou après un recalage de position — et son saut entraînait toute la salle. Le refus tient désormais jusqu'à l'épisode suivant, seul l'hôte passe l'intro automatiquement (les autres gardent le bouton, sans décompte), et vos autres appareils reçoivent aussi le refus (serveur 1.17.2 ou plus)
- Nécessite un serveur 1.17.2 ou plus

### EN
- **For administrators: a download speed cap**, set from the admin Downloads page — external clients and local network separately, with addresses to treat as local, shared fairly between accounts (server 1.17.2 or newer)
- **"On this device" is finally findable**: the catalogue of what the machine holds opens from the profile menu, server reachable or not — until now you had to wait for an outage to see what you had kept
- **An offline switch that explains itself**: a banner says why the app just fell back to local content, instead of letting the library shrink in silence
- **A whole show from its page**: the download button now appears on shows, with one checkbox per season; from an episode you can widen to its season or the whole show without leaving the window
- **A real offline home**: a banner with the title's logo and resume, a summary of the machine (titles, space, last added), a filter by library, and empty screens that offer something
- **Transfers say what is happening**: current step (transfer then finalizing), rate, time left, percentage, the exact cause of an error and the delay before the next attempt
- **"Pause everything"**: pausing a season used to take twenty-four clicks
- **A pause or a cancel never restarts on its own**: a transfer cut short was taken for a failure, and retried five seconds later
- **In group watching, refusing to skip the intro truly counts for everyone**: the cross hid the button for each member, but a countdown could start again — on a second device signed in with the same account, or after a position correction — and its skip dragged the whole room along. The refusal now holds until the next episode, only the host skips the intro automatically (everyone else keeps the button, without a countdown), and your other devices receive the refusal too (server 1.17.2 or newer)
- Requires a server on 1.17.2 or newer

## [win-1.21.0]
### FR
- **Les recommandations arrivent** : un moteur complet apprend vos goûts (vus, favoris, notes) et sert « Pour vous », « À découvrir », « Parce que vous avez aimé… », « Avec {acteur} », « Animés pour vous » — la page s'affiche instantanément et n'est jamais vide
- **Noter, partout** : au survol d'une affiche, sur la fiche, sur l'affiche de fin et sur chaque épisode avec sa note TMDB à côté ; synchronisation TMDB, confettis à la validation
- **Filtres par plateforme** avec les logos de vos services, stricts et instantanés
- **L'accueil se compose** dans Réglages → Personnalisation ; acteurs favoris ; partage de vos coups de cœur depuis Favoris
- **Qualité « Auto »** selon le débit réel ; la bannière repart au premier geste ; la liste d'épisodes du lecteur s'ouvre sur l'épisode courant
- **« L'Étreinte »**, le nouveau logo
- **Les cartes de recommandation se lancent** : un bouton Lecture au survol reprend ou démarre l'épisode 1
- **Ma liste suit vos visionnages** : un titre sort une fois regardé jusqu'au bout et revient seul au prochain épisode
- **« Pour vous » identique accueil/page Recommandations**, filtre compris ; Mes favoris et les rangées reco dans « Rangées de l'accueil »
- **Tickets de support en tableau** : une colonne par statut, la notification ouvre le ticket, fermeture par l'auteur avec motif
- Correctifs : rangées vides après défilement, transition depuis les reco, Dolby en HLS
- Nécessite un serveur 1.17.0 ou plus

### EN
- **Recommendations are here**: a full engine learns your taste (watched, favorites, ratings) and serves "For you", "Worth discovering", "Because you liked…", "With {actor}", "Anime for you" — the page shows up instantly and is never empty
- **Rate anywhere**: on hover over a poster, on the details page, on the end poster and on every episode with its TMDB score next to it; TMDB sync, confetti on validation
- **Platform filters** with your services' logos, strict and instant
- **Compose your home** under Settings → Personalization; favorite actors; share your favorites from the Favorites page
- **"Auto" quality** from the real bandwidth; the banner resumes at the first gesture; the player's episode list opens on the current episode
- **"The Embrace"**, the new logo
- **Recommendation cards can be played**: a Play button on hover resumes or starts episode 1
- **My List follows what you watch**: a title leaves once watched to the end and returns by itself at the next episode
- **"For you" identical on the home and the Recommendations page**, filter included; "Home rows" lists My favorites and every reco row
- **Support tickets as a board**: one column per status, the notification opens the ticket, closing by the author with a reason
- Fixes: rows left empty after a scroll, details transition from recommendations, Dolby track in HLS
- Requires server 1.17.0 or newer

## [mac-1.21.0]
### FR
- **Les recommandations arrivent.** Un moteur complet construit votre profil de goût sur vos vus, vos favoris et vos notes : « Pour vous », « Disponible dans votre bibliothèque », « À découvrir », « Parce que vous avez aimé… », « Avec {acteur} », « Animés pour vous » et plus. La page s'affiche instantanément, précalculée par le serveur et gardée sur l'appareil, et elle n'est jamais vide : Tendances, ce que les utilisateurs de Tentacle regardent et les mieux notés de votre bibliothèque tiennent la scène pendant que votre profil se calcule
- **L'accueil se compose** dans Réglages → Personnalisation : rangées, bandeau principal, équilibre entre valeurs sûres et découvertes, titres hors bibliothèque, recommandations communautaires, acteurs favoris
- **Dites-nous ce que vous aimez** : à la première visite d'un compte vierge, cinq choix amorcent votre profil
- **Noter, partout** : au survol d'une affiche, sur la fiche, sur l'affiche de fin d'épisode, et sur chaque épisode avec sa note TMDB à côté. Vos notes se synchronisent vers TMDB, et valider une note fait jaillir quelques confettis
- **Vos acteurs** : aimez un acteur ou un réalisateur, des rangées « Avec … » naissent de vos choix
- **Filtres par plateforme** : un menu avec les logos de vos services filtre les recommandations selon vos abonnements — strict, instantané, et qui suit votre compte
- **Partagez vos coups de cœur** : la page Favoris fabrique un lien public de vos titres likés
- **Admin → Métadonnées** : clé TMDB et région des plateformes
- **La qualité « Auto »** mesure le débit réel vers le serveur et choisit un palier que la connexion porte ; votre choix manuel prime toujours
- **La bannière repart au premier geste** après s'être figée pour laisser le GPU redescendre ; la liste d'épisodes du lecteur s'ouvre sur l'épisode courant ; la barre de navigation montre son débordement
- **« L'Étreinte »** : le nouveau logo enlace l'écran — mascotte, splash et icône suivent
- **Les cartes de recommandation se lancent** : au survol d'un titre présent en bibliothèque, un bouton Lecture reprend là où vous en étiez ou démarre l'épisode 1, avec la qualité (4K, HDR…) et les langues (VF, VOSTFR…) de ce qui va être lu ; les titres « à la demande » restent tels quels
- **Ma liste suit vos visionnages, pas vos clics** : marquer un titre comme vu à la main ne le retire plus de Ma liste ; il n'en sort qu'une fois réellement regardé jusqu'au bout — un film, ou le dernier épisode disponible d'une série, même encore en cours de diffusion, et quel que soit l'endroit d'où la lecture est partie. Une série sortie ainsi y revient d'elle-même dès qu'un nouvel épisode arrive, jamais si vous l'avez retirée vous-même
- **« Pour vous » est le même sur l'accueil et sur la page Recommandations**, filtre de plateformes compris : une puce à côté du titre le montre sur l'accueil et le retire d'une croix ; la bannière tire ses titres au hasard à chaque visite, et seuls les titres sortis sont recommandés
- **« Rangées de l'accueil » propose tout** : « Mes favoris » et chaque rangée permanente de recommandation, seulement celles que le serveur sait servir ; l'ordre choisi s'applique sur toutes les plateformes. Sans clé TMDB, l'accueil garde des recommandations génériques et l'admin voit un bandeau
- **Correctifs** : une rangée ne reste plus vide après un défilement rapide ; la fiche s'ouvre depuis les recommandations avec sa transition ; plus de piste Dolby copiée vers le HLS fMP4
- **Les tickets de support deviennent un tableau** : une colonne par statut, la fiche en volet latéral, un clic sur une notification ouvre directement le ticket ; l'auteur ferme le sien en disant pourquoi, l'admin déplace les cartes et supprime un ou plusieurs tickets ; la cloche se met à jour à l'instant, et les administrateurs sont prévenus de chaque nouveau ticket
- **La page Thème de l'admin disparaît**, comme l'interrupteur serveur d'auto-play : les réglages de lecture de chaque compte décident seuls
- **Le journal de diagnostic du lecteur s'écrit enfin** : quand on l'active pour un dépannage, le paquet de l'App Store visait un dossier que son bac à sable lui interdit — il repartait vide, sans rien dire
- Nécessite un serveur 1.17.0 ou plus

### EN
- **Recommendations are here.** A full engine builds your taste profile from what you watch, favorite and rate: "For you", "Available in your library", "Worth discovering", "Because you liked…", "With {actor}", "Anime for you" and more. The page shows up instantly, precomputed by the server and kept on the device, and it is never empty: Trending, what Tentacle users are watching and your library's top rated hold the stage while your profile is computed
- **Compose your home** under Settings → Personalization: rows, main banner, the balance between safe bets and discoveries, titles outside your library, community recommendations, favorite actors
- **Tell us what you like**: on the first visit of a fresh account, five picks seed your profile
- **Rate anywhere**: on hover over a poster, on the details page, on the end-of-episode poster, and on every episode with its TMDB score next to it. Your ratings sync to TMDB, and validating a rating throws a few confetti
- **Your actors**: like an actor or a director and "With …" rows grow from your picks
- **Platform filters**: a menu with your services' logos filters recommendations by your subscriptions — strict, instant, and following your account
- **Share your favorites**: the Favorites page builds a public link of your liked titles
- **Admin → Metadata**: the TMDB key and the platform region
- **"Auto" quality** measures the real bandwidth to your server and picks a tier the connection can carry; your manual choice always wins
- **The banner resumes at the first gesture** after freezing to let the GPU rest; the player's episode list opens on the current episode; the navigation bar shows its overflow
- **"The Embrace"**: the new logo hugs the screen — mascot, splash and icon follow
- **Recommendation cards can be played**: hovering a title in your library shows a Play button that resumes where you left off or starts episode 1, with the quality (4K, HDR…) and languages (VF, VOSTFR…) of what will play; "on demand" titles are unchanged
- **My List follows what you watch, not what you click**: marking a title watched by hand no longer removes it from My List; it only leaves once actually watched to the end — a movie, or the last available episode of a series, even one still airing, wherever playback was started from. A series that left this way comes back on its own as soon as a new episode arrives, never if you removed it yourself
- **"For you" is the same on the home and on the Recommendations page**, platform filter included: a chip next to the title shows it on the home and removes it with a cross; the banner draws its titles at random on every visit, and only released titles are recommended
- **"Home rows" offers everything**: "My favorites" and every permanent recommendation row, only those the server can serve; the chosen order applies on every platform. Without a TMDB key, the home keeps generic recommendations and the admin sees a banner
- **Fixes**: a row no longer stays empty after a fast scroll; the details page opens from recommendations with its transition; no more Dolby track copied into HLS fMP4
- **Support tickets become a board**: one column per status, the ticket in a side panel, clicking a notification opens the ticket directly; the author closes their own, saying why, the admin drags cards and deletes one or several tickets; the bell updates instantly, and administrators are told about every new ticket
- **The admin Theme page is gone**, and so is the server-side auto-play switch: each account's playback settings decide alone
- **The player's diagnostic log is finally written**: when turned on for troubleshooting, the App Store package aimed at a folder its sandbox forbids — it came back empty, without a word
- Requires server 1.17.0 or newer

## [1.21.0]
### FR
- **Les recommandations arrivent.** Un moteur complet construit votre profil de goût sur vos vus, vos favoris et vos notes, et sert des rangées à votre goût : « Pour vous », « Disponible dans votre bibliothèque », « À découvrir », « Parce que vous avez aimé… », « Avec {acteur} », « Les utilisateurs de Tentacle regardent aussi », « Sortir de votre zone de confort ». Vos favoris et vos séries entamées n'y figurent jamais : un favori sert de graine, une série entamée vit dans « Reprendre »
- **La page Recommandations s'affiche instantanément** : le serveur la précalcule en arrière-plan, l'app la garde sur l'appareil et la rend d'un coup, puis la rafraîchit en silence dès qu'elle a été reconstruite — plus de carrousels qui arrivent un par un, plus de squelette hors de la toute première visite, et les premières affiches sont préchargées avant même d'ouvrir la page
- **Les animés comptent enfin** : les séries suivies pèsent selon leurs épisodes et deviennent des graines, une rangée « Animés pour vous » et une part d'animés dans « Pour vous » pour ceux qui en regardent — rien ne change pour les autres
- **L'accueil assume la personnalisation** : la bannière « Sélectionné pour vous » et la rangée « Pour vous » sont actives d'entrée — et tant que la reco n'a rien à montrer, la bannière de reprise garde sa place. Sur l'accueil par défaut, vos bibliothèques passent avant « Déjà visionné »
- **L'accueil se compose** dans Réglages → Personnalisation : choisissez et ordonnez ses rangées (bibliothèques, rangées de recommandation), le bandeau principal (reprise, aléatoire, recommandation ou un favori fixe), l'équilibre entre valeurs sûres et découvertes, l'inclusion des titres hors bibliothèque, les recommandations communautaires et le partage de votre historique, la remise à zéro du profil
- **La page Recommandations n'est plus jamais vide** : les Tendances, « Ce que les utilisateurs de Tentacle regardent » et les mieux notés de votre bibliothèque tiennent la scène pendant que votre profil se calcule — un bandeau dit toujours ce qui se passe
- **Dites-nous ce que vous aimez** : à la toute première visite d'un compte vierge, une grille de titres de votre bibliothèque amorce votre profil en cinq choix — elle ne s'impose qu'une fois, jamais à un compte qui a déjà un historique
- **Noter, partout** : des étoiles au survol de n'importe quelle affiche (la note globale reste lisible pendant le survol), sur la fiche, et sur l'affiche de fin d'épisode dont le décompte s'interrompt le temps du geste. Vos notes se synchronisent vers TMDB si l'admin a posé la clé ; noter ou écarter un titre le retire aussitôt des rangées
- **Chaque épisode se note** : étoiles dans la liste Saisons & Épisodes de la fiche et sur la fiche de l'épisode, la note TMDB de l'épisode à côté (Jellyfin à défaut), vos notes visibles dans la liste des épisodes du lecteur — et valider une note fait jaillir quelques confettis, partout où l'on note
- **Vos acteurs** : aimez un acteur ou un réalisateur depuis une fiche, des rangées « Avec … » naissent de vos choix — gérées au contact des rangées, portraits compris, et dans Réglages → Personnalisation
- **Filtres par plateforme** : un menu avec les logos de vos services (Netflix, Disney+, Prime Video, Crunchyroll, Apple TV, Paramount+, HBO Max, ADN, OCS, Canal+, Arte) filtre les recommandations selon vos abonnements. Le filtre est strict — un titre dont la disponibilité est inconnue n'apparaît jamais sous un service —, il suit votre compte d'un appareil à l'autre, et en changer est instantané : chaque plateforme a sa page prête, le survol la précharge, l'échange attend les premières affiches
- **Partagez vos coups de cœur** : la page Favoris fabrique un lien public de vos titres likés, comme pour la liste à voir
- **Admin → Métadonnées** : la clé TMDB (validée avant d'être stockée) et la région des plateformes se règlent depuis l'admin. La clé TMDB active les recommandations de tous les comptes ; sans elle, la page reste utile avec du contenu général
- **La qualité « Auto »** : l'app mesure le débit réel vers le serveur — si la connexion ne porte pas le fichier, un palier adapté prend le relais, badge « Auto » au sélecteur et message discret ; votre choix manuel prime toujours
- **La liste d'épisodes du lecteur s'ouvre sur l'épisode courant**
- **La bannière repart au premier geste** : après vingt secondes sans souris ni clavier, elle se fige pour laisser le GPU redescendre ; au moindre geste ou défilement, la diapositive suivante arrive aussitôt avec son fondu et son zoom
- **La barre de navigation montre son débordement** : fondu de bord, flèches discrètes et molette quand la fenêtre est étroite — plus d'entrée inatteignable
- **« L'Étreinte »** : le nouveau logo enlace l'écran — mascotte, splash, icône et favicon suivent, et le rose d'accent entre dans la palette
- **Les cartes de recommandation se lancent** : au survol d'un titre présent en bibliothèque, un bouton Lecture reprend là où vous en étiez ou démarre l'épisode 1, avec la qualité (4K, HDR…) et les langues (VF, VOSTFR…) de ce qui va être lu ; les titres « à la demande » restent tels quels
- **Ma liste suit vos visionnages, pas vos clics** : marquer un titre comme vu à la main ne le retire plus de Ma liste ; il n'en sort qu'une fois réellement regardé jusqu'au bout — un film, ou le dernier épisode disponible d'une série, même encore en cours de diffusion, et quel que soit l'endroit d'où la lecture est partie. Une série sortie ainsi y revient d'elle-même dès qu'un nouvel épisode arrive, jamais si vous l'avez retirée vous-même
- **« Pour vous » est le même sur l'accueil et sur la page Recommandations** : l'accueil lit la page de votre filtre de plateformes — bannière comprise — et la rangée est entière : la bannière tire cinq titres au hasard, d'autres à chaque visite ; le filtre vaut donc aussi pour l'accueil, où une puce à côté du titre de la première rangée le montre et le retire d'une croix, du compte. Seuls les titres sortis sont recommandés — un film au moins en salles, une série déjà diffusée
- **« Rangées de l'accueil » propose tout** : « Mes favoris » et chaque rangée permanente de recommandation (Tendances, « Ce que les utilisateurs de Tentacle regardent », « Les mieux notés de votre bibliothèque »), seulement celles que le serveur sait servir ; l'ordre choisi s'applique sur toutes les plateformes. Sans clé TMDB, l'accueil garde des recommandations génériques et l'admin voit un bandeau sur toutes les pages
- **Correctifs** : une rangée ne reste plus vide après un défilement rapide (il fallait remonter tout en haut ou recharger) ; la fiche s'ouvre depuis les recommandations et leur bannière avec sa transition ; hors ligne, « Réessayer » montre qu'il essaie ; plus de piste Dolby copiée vers le HLS fMP4 — l'initialisation sortait sans codec et la lecture échouait
- **Les tickets de support deviennent un tableau** : une colonne par statut, la fiche en volet latéral, et un clic sur une notification ouvre directement le ticket ; l'auteur peut fermer le sien en disant pourquoi ; l'admin déplace les cartes et supprime un ou plusieurs tickets
- **La cloche se met à jour à l'instant**, sur toutes les pages — et les administrateurs sont prévenus de chaque nouveau ticket, réponse ou fermeture
- **La page Thème de l'admin disparaît** (thèmes saisonniers, couleurs, CSS personnalisé), comme l'interrupteur serveur d'auto-play : les réglages de lecture de chaque compte décident seuls
- **Les nouveautés se montrent** : après une mise à jour, un écran animé présente ce qui change, une fois par version — et se revoit depuis À propos
- Compatibilité : cette version demande un serveur 1.17.0 ou plus
- **Le journal de diagnostic du lecteur s'écrit enfin** : quand on l'active pour un dépannage, le paquet de l'App Store visait un dossier que son bac à sable lui interdit — il repartait vide, sans rien dire

### EN
- **Recommendations are here.** A full engine builds your taste profile from what you watch, favorite and rate, and serves rows to match: "For you", "Available in your library", "Worth discovering", "Because you liked…", "With {actor}", "Tentacle users also watch", "Step outside your comfort zone". Your favorites and started series never show up there: a favorite is a seed, a started series lives in "Resume"
- **The Recommendations page shows up instantly**: the server precomputes it in the background, the app keeps it on the device and renders it at once, then refreshes it silently as soon as it has been rebuilt — no more rows arriving one by one, no skeleton beyond the very first visit, and the first posters are preloaded before you even open the page
- **Anime finally counts**: followed series weigh by episodes watched and become seeds, an "Anime for you" row and a share of anime in "For you" for those who watch it — nothing changes for anyone else
- **The home screen embraces personalization**: the "Picked for you" banner and the "For you" row are on by default — and while recommendations have nothing to show, the resume banner keeps its place. On the default home, your libraries come before "Already watched"
- **Compose your home** under Settings → Personalization: pick and order its rows (libraries, recommendation rows), the main banner (resume, random, recommendation or a fixed favorite), the balance between safe bets and discoveries, whether to include titles outside your library, community recommendations and the sharing of your history, and a profile reset
- **The Recommendations page is never empty again**: Trending, "What Tentacle users are watching" and your library's top rated hold the stage while your profile is computed — a banner always says what's happening
- **Tell us what you like**: on the very first visit of a fresh account, a grid of titles from your library seeds your profile in five picks — it only imposes itself once, never on an account that already has a history
- **Rate anywhere**: stars on hover over any poster (the global rating stays readable during the hover), on the details page, and on the end-of-episode poster, whose countdown pauses for the gesture. Your ratings sync to TMDB when the admin has set the key; rating or dismissing a title removes it from the rows at once
- **Every episode can be rated**: stars in the Seasons & Episodes list of the details page and on the episode page, the TMDB episode score next to them (Jellyfin as a fallback), your ratings shown in the player's episode list — and validating a rating throws a few confetti, wherever you rate
- **Your actors**: like an actor or a director from a details page and "With …" rows grow from your picks — managed right next to the rows, portraits included, and under Settings → Personalization
- **Platform filters**: a menu with your services' logos (Netflix, Disney+, Prime Video, Crunchyroll, Apple TV, Paramount+, HBO Max, ADN, OCS, Canal+, Arte) filters recommendations by your subscriptions. The filter is strict — a title with unknown availability never shows up under a service —, it follows your account across devices, and switching is instant: every platform has its page ready, hovering prefetches it, the swap waits for the first posters
- **Share your favorites**: the Favorites page builds a public link of your liked titles, just like the watchlist
- **Admin → Metadata**: the TMDB key (validated before being stored) and the platform region are set from the admin. The TMDB key switches recommendations on for every account; without it the page stays useful with general content
- **"Auto" quality**: the app measures the real bandwidth to your server — when the connection can't carry the file, a suitable tier takes over, with an "Auto" badge in the selector and a discreet message; your manual choice always wins
- **The player's episode list opens on the current episode**
- **The banner resumes at the first gesture**: after twenty seconds without mouse or keyboard it freezes to let the GPU rest; at the slightest gesture or scroll, the next slide arrives at once with its fade and zoom
- **The navigation bar shows its overflow**: edge fade, discreet arrows and mouse-wheel scrolling in narrow windows — no more unreachable entries
- **"The Embrace"**: the new logo hugs the screen — mascot, splash, icon and favicon follow, and the accent pink joins the palette
- **Recommendation cards can be played**: hovering a title in your library shows a Play button that resumes where you left off or starts episode 1, with the quality (4K, HDR…) and languages (VF, VOSTFR…) of what will play; "on demand" titles are unchanged
- **My List follows what you watch, not what you click**: marking a title watched by hand no longer removes it from My List; it only leaves once actually watched to the end — a movie, or the last available episode of a series, even one still airing, wherever playback was started from. A series that left this way comes back on its own as soon as a new episode arrives, never if you removed it yourself
- **"For you" is the same on the home and on the Recommendations page**: the home reads the page of your platform filter — banner included — and the row is complete: the banner draws five titles at random, different ones on every visit; the filter thus applies to the home too, where a chip next to the first row's title shows it and removes it with a cross, from the account. Only released titles are recommended — a movie at least in theaters, a series already aired
- **"Home rows" offers everything**: "My favorites" and every permanent recommendation row (Trending, "What Tentacle users are watching", "Top rated in your library"), only those the server can serve; the chosen order applies on every platform. Without a TMDB key, the home keeps generic recommendations and the admin sees a banner on every page
- **Fixes**: a row no longer stays empty after a fast scroll (you had to scroll back to the top or reload); the details page opens from recommendations and their banner with its transition; offline, "Retry" shows that it is trying; no more Dolby track copied into HLS fMP4 — the init segment came out without a codec and playback failed
- **Support tickets become a board**: one column per status, the ticket in a side panel, and clicking a notification opens the ticket directly; the author can close their own, saying why; the admin drags cards and deletes one or several tickets
- **The bell updates instantly**, on every page — and administrators are told about every new ticket, reply or closing
- **The admin Theme page is gone** (seasonal themes, colors, custom CSS), and so is the server-side auto-play switch: each account's playback settings decide alone
- **What's new shows itself**: after an update, an animated screen presents what changed, once per version — and can be seen again from About
- Compatibility: this version requires server 1.17.0 or newer
- **The player's diagnostic log is finally written**: when turned on for troubleshooting, the App Store package aimed at a folder its sandbox forbids — it came back empty, without a word

## [mac-1.20.11]
<!-- Bloc macOS CUMULATIF : 1.20.9 → 1.20.11. L'App Store est resté en 1.20.8
     (la 1.20.9 renumérotée 1.20.10 n'y est jamais partie) ; sans ce cumul,
     ces nouveautés ne seraient jamais annoncées aux utilisateurs Mac. Le
     contenu 1.20.10 est CONDENSÉ pour tenir sous les 4000 caractères ASC —
     la CI tronque à la puce, en silence. Commentaire posé AVANT ### FR :
     placé après les puces, il serait happé par la dernière section. -->
### FR
- **L'affiche de fin d'épisode a été redessinée** : la même pastille blanche que les boutons du lecteur, le temps restant montré dans le geste « Lire maintenant », un fond en dégradés qui laisse respirer la bannière de la série
- **Écarter la fiche « à suivre » pendant le générique ne supprime plus l'affiche de fin.** À la toute fin de l'épisode, elle paraît avec un décompte neuf — refuser une vignette sur l'image n'a jamais voulu dire renoncer à la suite
- **La fin d'une lecture ne laisse plus d'image figée.** Fermer l'affiche ramène à la fiche du média — et un film ou un dernier épisode y retournent tout seuls
- **Sauter jusqu'à la fin vaut la fin.** Un +30 s qui dépasse le générique — ou la poignée relâchée sur le bord — termine la lecture et fait paraître l'affiche de fin, au lieu de laisser le lecteur calé à quelques dixièmes du bord
- **L'affiche de fin se règle**, dans Réglages > Lecture > À la fin d'un épisode : sa bascule, et son aperçu vivant — la vraie affiche, comme pour les autres boutons
- **Un seul bouton, blanc, partout.** Il compte, se refuse d'une croix, et dit où il mène : la scène post-générique, l'épisode suivant — ou terminer, sur le dernier épisode d'une série
- **Le générique de fin se règle séparément sur les films et sur les séries**, et les films le passent tout seuls d'origine — vers la scène post-générique ; sans scène à rejoindre, aucun bouton : le générique se joue, l'écran de fin arrive
- **Les génériques et les scènes post-génériques sont enfin trouvés sur les films.** Quand le serveur ne signale rien de crédible, Tentacle lit les vignettes de la barre de progression et les établit lui-même — « Spider-Man : No Way Home » mène désormais à sa scène post-générique
- **Les passages d'un épisode se règlent un par un** : générique de début, résumé, générique de fin, aperçu du suivant — bouton, automatique ou rien, avec décompte et délai réglables. Et les réglages se VOIENT : un aperçu montre le vrai bouton du lecteur, qui change sous vos yeux
- **Les réglages de lecture suivent votre COMPTE** sur tous vos appareils, et la fin d'épisode a ses réglages vraiment indépendants : la fiche « à suivre », son compte à rebours — réglable —, l'enchaînement
- **L'épisode suivant est celui d'APRÈS celui que vous venez de regarder** — sur la fiche, l'accueil et le lecteur — et la fin d'une saison enchaîne sur la suivante
- **« Reprendre la lecture » montre l'image exacte où vous vous êtes arrêté**, la même sur tous vos appareils, hors ligne compris
- **Fini les cartes noires et les rangées vides** : une image manquée se retente d'elle-même, et un rayon qui n'a pas pu se charger le dit et propose de réessayer
- **L'épisode terminé est aussitôt coché sur la fiche**, et un épisode repris depuis le début redevient « en cours », à l'endroit exact où vous en êtes
- **Quitter un film ne déplace plus la fenêtre** (macOS) — plus de transition imposée, plus de rectangle noir résiduel
- **Le lecteur se lit mieux** : un voile sombre derrière les barres, un seul panneau à la fois avec sa croix, plus d'habillage sur l'écran de chargement, plus de saut d'intro pendant le lancement, et les surbrillances retrouvées
- **Watch Together : l'invitation s'ouvre d'elle-même à l'accueil**, et le logo porte le nombre d'invitations en attente

### EN
- **The end-of-episode poster has been redesigned**: the same white pill as the player buttons, the time left shown inside the "Play now" gesture, a background of gradients that lets the series banner breathe
- **Dismissing the "up next" card during the credits no longer removes the end poster.** At the very end of the episode it appears with a fresh countdown — refusing a thumbnail on the picture never meant giving up on what's next
- **The end of playback no longer leaves a frozen frame.** Closing the poster returns to the details page — and a film or a final episode goes back there on its own
- **Skipping to the end IS the end.** A +30s that overshoots the credits — or the handle released on the edge — ends playback and brings up the end poster, instead of leaving the player parked a few tenths from the edge
- **The end poster is now yours to set**, under Settings > Playback > At the end of an episode: its own switch, and a live preview — the real poster, as for the other buttons
- **One button, white, everywhere.** It counts down, can be refused with a cross, and says where it leads: the post-credit scene, the next episode — or ending playback, on the last episode of a series
- **Closing credits are set separately for films and for series**, and films skip them on their own out of the box — to the post-credit scene; with no scene to reach, no button at all: the credits play out, the end screen arrives
- **Closing credits and post-credit scenes are at last found on films.** When the server marks nothing credible, Tentacle reads the progress-bar thumbnails and works them out itself — "Spider-Man: No Way Home" now leads to its post-credit scene
- **Passages within an episode are set one by one**: opening titles, recap, closing credits, preview of the next — button, automatic or nothing, with an adjustable countdown and delay. And the settings are SHOWN: a preview displays the player's real button, changing before your eyes
- **Playback settings follow your ACCOUNT** on all your devices, and the end of an episode has genuinely independent settings: the "up next" card, its countdown — adjustable — and autoplay
- **The next episode is the one AFTER what you just watched** — on the details page, the home screen and the player — and the end of a season carries on to the next
- **"Continue watching" shows the exact frame where you stopped**, the same on all your devices, offline included
- **No more black cards or empty rows**: a missed image retries on its own, and a shelf that failed to load says so and offers to retry
- **A finished episode is ticked on the series page right away**, and an episode restarted from the beginning goes back to "in progress", at the very spot you reached
- **Leaving a film no longer moves the window** (macOS) — no forced transition, no leftover black rectangle
- **The player reads better**: a dark veil behind the bars, one panel at a time with its own cross, no controls over the loading screen, no intro skip firing during launch, and the lost highlights are back
- **Watch Together: the invitation opens on its own on the home screen**, and the icon carries the number of pending invitations

## [1.20.11]
### FR
- **L'affiche de fin d'épisode a été redessinée** : la même pastille blanche que les boutons du lecteur, le temps restant montré dans le geste « Lire maintenant », un fond en dégradés qui laisse respirer la bannière de la série
- **Écarter la fiche « à suivre » pendant le générique ne supprime plus l'affiche de fin.** À la toute fin de l'épisode, elle paraît avec un décompte neuf — refuser une vignette sur l'image n'a jamais voulu dire renoncer à la suite
- **La fin d'une lecture ne laisse plus d'image figée.** Fermer l'affiche ramène à la fiche du média — et un film ou un dernier épisode y retournent tout seuls
- **Sauter jusqu'à la fin vaut la fin.** Un +30 s qui dépasse le générique — ou la poignée relâchée sur le bord — termine la lecture et fait paraître l'affiche de fin, au lieu de laisser le lecteur calé à quelques dixièmes du bord
- **L'affiche de fin se règle**, dans Réglages > Lecture > À la fin d'un épisode : sa bascule, et son aperçu vivant — la vraie affiche, comme pour les autres boutons
- **En séance Watch Together, un refus n'éteint plus l'écran des autres** : le décompte de la salle s'annule, l'affiche reste une proposition, et chacun peut encore lancer la suite

### EN
- **The end-of-episode poster has been redesigned**: the same white pill as the player buttons, the time left shown inside the "Play now" gesture, a background of gradients that lets the series banner breathe
- **Dismissing the "up next" card during the credits no longer removes the end poster.** At the very end of the episode it appears with a fresh countdown — refusing a thumbnail on the picture never meant giving up on what's next
- **The end of playback no longer leaves a frozen frame.** Closing the poster returns to the details page — and a film or a final episode goes back there on its own
- **Skipping to the end IS the end.** A +30s that overshoots the credits — or the handle released on the edge — ends playback and brings up the end poster, instead of leaving the player parked a few tenths from the edge
- **The end poster is now yours to set**, under Settings > Playback > At the end of an episode: its own switch, and a live preview — the real poster, as for the other buttons
- **In a Watch Together session, one refusal no longer clears everyone's screen**: the room's countdown is cancelled, the poster stays as an offer, and anyone can still start what's next

## [win-1.20.10]
### FR
- **Le saut vers la scène post-générique tombe juste.** Il arrivait jusqu'à dix secondes APRÈS le début de la scène — les premières secondes étaient perdues. Il atterrit désormais sur la dernière image du générique : on ne rate plus rien
- **Les fausses détections ne font plus de fausses promesses.** Un bouton « post-générique » pouvait paraître alors que l'épisode continue sous les crédits, un « Passer l'intro » se poser sur l'épilogue quand l'opening y est rejoué, un défilement de cast très dense passer pour une scène (« Avatar : la voie de l'eau ») — et la scène très sombre d'« Iron Man », elle, n'était jamais trouvée. Chaque cas est réglé, sur relevés réels
- **Une scène post-générique n'est plus emportée par l'épisode suivant.** Le bouton « Aller à la scène post-générique » s'affichait, puis dix secondes plus tard l'épisode suivant démarrait tout seul, sans qu'on ait rien demandé : le décompte de l'enchaînement courait sous le bouton, sans jamais se montrer
- **« Reprendre la lecture » montre l'image exacte où vous vous êtes arrêté** — la même sur tous vos appareils, hors ligne compris — au lieu de l'affiche de l'épisode
- **Un film n'affiche plus « Terminer la lecture ».** Un bouton ne paraît que s'il y a une scène post-générique à rejoindre ; sinon le générique se joue, et l'écran de fin arrive tout seul
- **Le bouton paraît dès les cartes illustrées sombres d'un générique** (« Captain America : Brave New World »), plus seulement à l'arrivée du défilement noir
- **Les panneaux du lecteur passent au-dessus des boutons de saut.** Le choix des pistes s'ouvrait SOUS la pilule « Passer l'intro » quand les deux se montraient ensemble
- **Fini les cartes noires dans les rangées.** Une vignette qui échouait une fois le restait jusqu'au rechargement de la page, et des affiches étaient réclamées au serveur alors que rien ne les annonçait — une rangée entière pouvait ainsi passer au noir. Une image manquée se retente désormais d'elle-même, et réapparaît dès que le serveur l'a récupérée
- **Une rangée ne reste plus vide sous son titre.** Il arrivait qu'un rayon s'affiche sans une seule affiche, et qu'il faille changer de fenêtre puis revenir pour qu'il se remplisse
- **Un rayon qui n'a pas pu se charger le dit, et propose de réessayer**, au lieu de disparaître sans un mot — rien ne distinguait une bibliothèque sans nouveauté d'une requête tombée
- **La fiche « à suivre » adopte le dessin du bouton de saut** : même pastille blanche, même façon de montrer le temps qui reste. La barre violette et le compte à rebours affiché en double ont disparu, et le titre de l'épisode tient enfin en entier

### EN
- **The jump to the post-credit scene lands on the mark.** It used to arrive up to ten seconds AFTER the scene had started — its first seconds were lost. It now lands on the last frame of the credits: nothing is missed any more
- **False detections no longer make false promises.** A “post-credit scene” button could appear while the episode carries on under the credits, a “Skip intro” could sit on the epilogue when the opening theme is replayed there, an unusually dense cast crawl could pass for a scene (“Avatar: The Way of Water”) — and Iron Man's very dark scene was never found at all. Each case is fixed, against real measurements
- **A post-credits scene is no longer swept away by the next episode.** The “Go to the post-credits scene” button appeared, then ten seconds later the next episode started on its own, without being asked: the autoplay countdown was running underneath the button, never showing itself
- **“Continue watching” shows the exact frame where you stopped** — the same on all your devices, offline included — instead of the episode artwork
- **A film no longer shows “End playback”.** A button only appears when there is a post-credit scene to reach; otherwise the credits play out, and the end screen arrives on its own
- **The button now shows from the dark illustrated title cards of the credits** (“Captain America: Brave New World”), not only once the black crawl arrives
- **The player panels now sit above the skip buttons.** The track picker used to open UNDER the “Skip intro” pill when both were on screen
- **No more black cards in the rows.** A thumbnail that failed once stayed black until the page was reloaded, and posters were being requested from the server when nothing announced them — a whole row could go dark. A missed image now retries on its own, and comes back as soon as the server has fetched it
- **A row no longer stays empty under its title.** A shelf could appear without a single poster, and it took switching windows and coming back for it to fill in
- **A shelf that failed to load now says so and offers to retry**, instead of vanishing without a word — nothing told a library with nothing new apart from a request that had fallen over
- **The “up next” card now matches the skip button**: same white pill, same way of showing the time left. The purple bar and the countdown shown twice are gone, and the episode title finally fits

## [mac-1.20.10]
### FR
- **Un seul bouton, blanc, partout.** Il compte, il se refuse d'une croix, et il dit où il mène : pendant un générique de fin suivi d'une scène, il propose de sauter jusqu'à la scène, pas jusqu'à l'épisode suivant — et sur le DERNIER épisode d'une série, quand le générique reprend après la scène, il propose alors de terminer la lecture. La croix ne paraît que sur l'image nue — elle arrête le décompte et retire le bouton — sans jamais vous priver du geste : montrez les commandes, il est là
- **Le générique de fin se règle séparément sur les films et sur les séries**, et les films le passent tout seuls d'origine — le bouton mène alors à la scène post-générique. Un film ne se ferme jamais tout seul — et sans scène à rejoindre, il n'affiche plus aucun bouton : le générique se joue, l'écran de fin arrive
- **Les génériques de fin et les scènes post-génériques sont enfin trouvés sur les films.** Quand le serveur ne signale rien de crédible — le cas de la plupart des films — Tentacle regarde les vignettes de la barre de progression et établit lui-même où commence le générique, et où vit la scène qui le suit. « Spider-Man : No Way Home » ne proposait rien du tout ; le bouton mène désormais à la scène post-générique, pas à la fin du film
- **Les passages d'un épisode se règlent un par un**, dans Réglages > Lecture : générique de début, résumé de l'épisode précédent, générique de fin, aperçu du suivant. Pour chacun, trois choix — proposer un bouton, passer tout seul, ne rien faire — et, pour le saut automatique, le décompte et son **délai au millième de seconde près**
- **« Reprendre la lecture » montre l'image exacte où vous vous êtes arrêté** — la même sur tous vos appareils, hors ligne compris — au lieu de l'affiche de l'épisode
- **Les commandes se lisent sur toute image.** Un léger voile sombre se pose derrière les barres du lecteur — texte et boutons ne se perdent plus sur une scène claire
- **L'épisode suivant est celui d'APRÈS celui que vous venez de regarder.** Commencer une saison par son épisode 6 proposait « suivant : épisode 1 », parce que tout épisode non vu comptait comme un trou à combler ; et remettre un épisode en « non lu » le faisait revenir en tête. La proposition suit désormais votre dernière lecture — sur la fiche, sur l'accueil et dans le lecteur —, et la fin d'une saison enchaîne sur le premier épisode de la suivante
- **Quitter un film ne déplace plus la fenêtre** (macOS). Elle reste exactement comme vous l'avez laissée — en plein écran si vous y étiez, en plein écran fenêtré ou fenêtrée sinon — sans transition et sans changement de bureau. Le rectangle noir qui restait parfois par-dessus l'application en sortant d'un film en plein écran disparaît avec : il venait de cette transition, ouverte à l'instant où la vidéo s'arrête
- **Un épisode repris depuis le début ne reste plus « vu ».** Terminer un épisode, revenir en arrière puis quitter le laissait coché sur la fiche et absent de l'accueil — alors que la reprise, elle, était bien là où vous l'aviez laissée. Il redevient un épisode en cours, à l'endroit exact où vous en êtes
- **Fini les cartes noires dans les rangées.** Une vignette qui échouait une fois le restait jusqu'au rechargement de la page, et des affiches étaient réclamées au serveur alors que rien ne les annonçait — une rangée entière pouvait ainsi passer au noir. Une image manquée se retente désormais d'elle-même, et réapparaît dès que le serveur l'a récupérée
- **Une rangée ne reste plus vide sous son titre.** Il arrivait qu'un rayon s'affiche sans une seule affiche, et qu'il faille changer de fenêtre puis revenir pour qu'il se remplisse
- **Un rayon qui n'a pas pu se charger le dit, et propose de réessayer**, au lieu de disparaître sans un mot — rien ne distinguait une bibliothèque sans nouveauté d'une requête tombée
- **L'épisode qu'on vient de terminer est enfin coché sur la fiche de la série.** On finissait un épisode, on ouvrait la fiche, et il y restait marqué non vu — la liste ne se rafraîchissait qu'au bout de plusieurs minutes
- **Le menu de vitesse de lecture a une croix pour se fermer**, et ne s'ouvre plus par-dessus la liste des épisodes ou le choix des pistes : un seul panneau à la fois
- **L'habillage du lecteur ne se pose plus sur l'écran de chargement.** La barre de commandes s'affichait pendant l'attente, avec une progression à zéro qui ne mesurait rien — et sur le web elle restait cliquable tout en étant invisible
- **Une invitation à regarder ensemble s'ouvre d'elle-même quand vous êtes à l'accueil** : il ne reste qu'à accepter. Ailleurs elle ne vous interrompt pas — le logo Watch Together porte désormais le NOMBRE d'invitations en attente, là où un simple point ne disait pas combien
- **Plusieurs surbrillances ne se peignaient plus** : la vitesse de lecture sélectionnée, la piste audio ou de sous-titres choisie, l'épisode en cours dans la liste, l'anneau des vignettes d'acteur. Un défaut d'assemblage des couleurs du thème les effaçait en silence
- **Deux nouveaux réglages de fin d'épisode**, dans Réglages > Lecture. « Proposer l'épisode suivant » gouverne la petite fiche du générique ; « Enchaîner tout seul » gouverne le compte à rebours, sur la fiche comme sur l'écran de fin. Coupez le second et rien ne démarre sans vous : la fiche et l'écran de fin restent affichés, simplement sans décompte
- **« Passer l'intro automatiquement » est désormais activé d'origine.** Si vous l'aviez éteint, il le reste
- **Le saut d'intro ne part plus pendant le chargement** : la pilule apparaissait par-dessus l'écran de chargement et le saut se déclenchait à l'instant du lancement
- **Les réglages de saut se voient au lieu de se lire.** Dans Réglages > Lecture > Réglages avancés, un aperçu montre le vrai bouton du lecteur : changez une option, il change sous vos yeux. Les explications passent de trois lignes à une, et le détail attend derrière « En savoir plus »
- **Les réglages de lecture suivent votre COMPTE**, plus l'appareil : ce que vous posez sur l'ordinateur vaut devant la télévision et sur le téléphone
- **Trois réglages de fin d'épisode, vraiment indépendants** : afficher la fiche « à suivre », afficher son compte à rebours, enchaîner tout seul. Couper le décompte ne fait plus disparaître la fiche
- **Le compte à rebours « épisode suivant » se règle**, dans Réglages > Lecture > Réglages avancés — et il s'adapte : si la fiche paraît quatre secondes avant la fin, l'épisode suivant part au bout de trois secondes et demie, au lieu d'attendre dix secondes sur l'écran de fin

### EN
- **One button, white, everywhere.** It counts down, it can be refused with a cross, and it says where it leads: during closing credits followed by a scene, it offers to skip to the scene, not to the next episode — and on the LAST episode of a series, when the credits resume after the scene, it then offers to end playback. The cross only appears over the bare picture — it stops the countdown and takes the button away — without ever denying you the gesture: bring up the controls and it is there
- **Closing credits are set separately for films and for series**, and films skip them on their own out of the box — the button then leads to the post-credit scene. A film never closes on its own — and with no scene to reach, it shows no button at all: the credits play out, the end screen arrives
- **Closing credits and post-credit scenes are at last found on films.** When the server marks nothing credible — the case for most films — Tentacle looks at the thumbnails behind the progress bar and works out for itself where the credits start, and where the scene after them lives. “Spider-Man: No Way Home” offered nothing at all; the button now leads to the post-credit scene, not to the end of the film
- **Passages within an episode are set one by one**, under Settings > Playback: opening titles, recap of the previous episode, closing credits, preview of the next. For each, three choices — offer a button, skip on its own, do nothing — and, for automatic skipping, the countdown and its **delay to the millisecond**
- **“Continue watching” shows the exact frame where you stopped** — the same on all your devices, offline included — instead of the episode artwork
- **The player controls read on any picture.** A light dark veil now sits behind the player bars — text and buttons no longer get lost over a bright scene
- **The next episode is the one AFTER what you just watched.** Starting a season at episode 6 used to offer "next: episode 1", because every unwatched episode counted as a gap to fill; and marking an episode unwatched brought it back to the front. The suggestion now follows your last viewing — on the details page, on the home screen and in the player — and the end of a season carries on to the first episode of the next
- **Leaving a film no longer moves the window** (macOS). It stays exactly as you left it — full screen if you were in full screen, zoomed or windowed otherwise — with no transition and no desktop switch. The black rectangle that sometimes stayed on top of the app after leaving a full-screen film goes with it: it came from that very transition, opening at the moment playback stops
- **An episode you restart from the beginning no longer stays “watched”.** Finishing an episode, rewinding, then leaving used to leave it ticked on the series page and gone from the home screen — while the resume point sat exactly where you left it. It goes back to being in progress, at the very spot you reached
- **No more black cards in the rows.** A thumbnail that failed once stayed black until the page was reloaded, and posters were being requested from the server when nothing announced them — a whole row could go dark. A missed image now retries on its own, and comes back as soon as the server has fetched it
- **A row no longer stays empty under its title.** A shelf could appear without a single poster, and it took switching windows and coming back for it to fill in
- **A shelf that failed to load now says so and offers to retry**, instead of vanishing without a word — nothing told a library with nothing new apart from a request that had fallen over
- **The episode you have just finished is at last ticked on the series page.** You finished an episode, opened the page, and it still showed as unwatched — the list only refreshed after several minutes
- **The playback speed menu has a cross to close it**, and no longer opens on top of the episode list or the track picker: one panel at a time
- **The player controls no longer sit on top of the loading screen.** The control bar showed during the wait, with a progress bar at zero that measured nothing — and on the web it stayed clickable while being invisible
- **A Watch Together invitation opens on its own when you are on the home screen**: all that is left is to accept. Elsewhere it does not interrupt you — the Watch Together icon now carries the NUMBER of pending invitations, where a plain dot never said how many
- **Several highlights had stopped being painted**: the selected playback speed, the chosen audio or subtitle track, the current episode in the list, the ring on cast portraits. A flaw in how theme colours were assembled was silently dropping them
- **Two new end-of-episode settings**, under Settings > Playback. "Offer the next episode" governs the small card shown over the closing credits; "Play the next episode on its own" governs the countdown, on the card and on the end screen alike. Turn the second off and nothing starts without you: the card and the end screen still appear, simply without a countdown
- **"Skip the intro automatically" is now on out of the box.** If you had turned it off, it stays off
- **Intro skipping no longer fires during loading**: the pill used to appear over the loading screen and the skip triggered the moment playback was launched
- **Skip settings are shown instead of described.** Under Settings > Playback > Advanced settings, a preview shows the player's real button: change an option and it changes before your eyes. The explanations go from three lines to one, and the detail waits behind “More about this”
- **Playback settings follow your ACCOUNT**, not the device: what you set on the computer applies in front of the television and on the phone
- **Three end-of-episode settings, genuinely independent**: show the “up next” card, show its countdown, play the next episode on its own. Turning the countdown off no longer hides the card
- **The “next episode” countdown is now yours to set**, under Settings > Playback > Advanced settings — and it adapts: if the card appears four seconds before the end, the next episode starts after three and a half, instead of waiting ten seconds on the end screen

## [1.20.10]
### FR
- **Fini les cartes noires dans les rangées.** Une vignette qui échouait une fois le restait jusqu'au rechargement de la page, et des affiches étaient réclamées au serveur alors que rien ne les annonçait — une rangée entière pouvait ainsi passer au noir. Une image manquée se retente désormais d'elle-même, et réapparaît dès que le serveur l'a récupérée
- **Une rangée ne reste plus vide sous son titre.** Il arrivait qu'un rayon s'affiche sans une seule affiche, et qu'il faille changer de fenêtre puis revenir pour qu'il se remplisse
- **Un rayon qui n'a pas pu se charger le dit, et propose de réessayer**, au lieu de disparaître sans un mot — rien ne distinguait une bibliothèque sans nouveauté d'une requête tombée
- **L'épisode qu'on vient de terminer est enfin coché sur la fiche de la série.** On finissait un épisode, on ouvrait la fiche, et il y restait marqué non vu — la liste ne se rafraîchissait qu'au bout de plusieurs minutes
- **Le menu de vitesse de lecture a une croix pour se fermer**, et ne s'ouvre plus par-dessus la liste des épisodes ou le choix des pistes : un seul panneau à la fois
- **L'épisode suivant est celui d'APRÈS celui que vous venez de regarder.** Commencer une saison par son épisode 6 proposait « suivant : épisode 1 », parce que tout épisode non vu comptait comme un trou à combler ; et remettre un épisode en « non lu » le faisait revenir en tête. La proposition suit désormais votre dernière lecture — sur la fiche, sur l'accueil et dans le lecteur —, et la fin d'une saison enchaîne sur le premier épisode de la suivante
- **L'habillage du lecteur ne se pose plus sur l'écran de chargement.** La barre de commandes s'affichait pendant l'attente, avec une progression à zéro qui ne mesurait rien — et sur le web elle restait cliquable tout en étant invisible
- **Une invitation à regarder ensemble s'ouvre d'elle-même quand vous êtes à l'accueil** : il ne reste qu'à accepter. Ailleurs elle ne vous interrompt pas — le logo Watch Together porte désormais le NOMBRE d'invitations en attente, là où un simple point ne disait pas combien
- **Plusieurs surbrillances ne se peignaient plus** : la vitesse de lecture sélectionnée, la piste audio ou de sous-titres choisie, l'épisode en cours dans la liste, l'anneau des vignettes d'acteur. Un défaut d'assemblage des couleurs du thème les effaçait en silence
- **Quitter un film ne déplace plus la fenêtre** (macOS). Elle reste exactement comme vous l'avez laissée — en plein écran si vous y étiez, en plein écran fenêtré ou fenêtrée sinon — sans transition et sans changement de bureau. Le rectangle noir qui restait parfois par-dessus l'application en sortant d'un film en plein écran disparaît avec : il venait de cette transition, ouverte à l'instant où la vidéo s'arrête
- **Deux nouveaux réglages de fin d'épisode**, dans Réglages > Lecture. « Proposer l'épisode suivant » gouverne la petite fiche du générique ; « Enchaîner tout seul » gouverne le compte à rebours, sur la fiche comme sur l'écran de fin. Coupez le second et rien ne démarre sans vous : la fiche et l'écran de fin restent affichés, simplement sans décompte
- **« Passer l'intro automatiquement » est désormais activé d'origine.** Si vous l'aviez éteint, il le reste
- **Le saut d'intro ne part plus pendant le chargement** : la pilule apparaissait par-dessus l'écran de chargement et le saut se déclenchait à l'instant du lancement
- **Les passages d'un épisode se règlent un par un**, dans Réglages > Lecture : générique de début, résumé de l'épisode précédent, générique de fin, aperçu du suivant. Pour chacun, trois choix — proposer un bouton, passer tout seul, ne rien faire — et, pour le saut automatique, le décompte et son **délai au millième de seconde près**
- **Un seul bouton, blanc, partout.** Il compte, il se refuse d'une croix, et il dit où il mène : pendant un générique de fin suivi d'une scène, il propose de sauter jusqu'à la scène, pas jusqu'à l'épisode suivant — et sur le DERNIER épisode d'une série, quand le générique reprend après la scène, il propose alors de terminer la lecture. La croix ne paraît que sur l'image nue — elle arrête le décompte et retire le bouton — sans jamais vous priver du geste : montrez les commandes, il est là
- **Le générique de fin se règle séparément sur les films et sur les séries**, et les films le passent tout seuls d'origine — le bouton mène alors à la scène post-générique. Un film ne se ferme jamais tout seul — et sans scène à rejoindre, il n'affiche plus aucun bouton : le générique se joue, l'écran de fin arrive
- **Un épisode repris depuis le début ne reste plus « vu ».** Terminer un épisode, revenir en arrière puis quitter le laissait coché sur la fiche et absent de l'accueil — alors que la reprise, elle, était bien là où vous l'aviez laissée. Il redevient un épisode en cours, à l'endroit exact où vous en êtes
- **Les génériques de fin et les scènes post-génériques sont enfin trouvés sur les films.** Quand le serveur ne signale rien de crédible — le cas de la plupart des films — Tentacle regarde les vignettes de la barre de progression et établit lui-même où commence le générique, et où vit la scène qui le suit. « Spider-Man : No Way Home » ne proposait rien du tout ; le bouton mène désormais à la scène post-générique, pas à la fin du film
- **Les réglages de saut se voient au lieu de se lire.** Dans Réglages > Lecture > Réglages avancés, un aperçu montre le vrai bouton du lecteur : changez une option, il change sous vos yeux. Les explications passent de trois lignes à une, et le détail attend derrière « En savoir plus »
- **Les réglages de lecture suivent votre COMPTE**, plus l'appareil : ce que vous posez sur l'ordinateur vaut devant la télévision et sur le téléphone
- **Trois réglages de fin d'épisode, vraiment indépendants** : afficher la fiche « à suivre », afficher son compte à rebours, enchaîner tout seul. Couper le décompte ne fait plus disparaître la fiche
- **Le compte à rebours « épisode suivant » se règle**, dans Réglages > Lecture > Réglages avancés — et il s'adapte : si la fiche paraît quatre secondes avant la fin, l'épisode suivant part au bout de trois secondes et demie, au lieu d'attendre dix secondes sur l'écran de fin
- **Linux : la fenêtre vidéo ne se détache plus.** Au deuxième lancement de l'application — et à tous les suivants — la vidéo s'ouvrait dans une fenêtre libre, flottant par-dessus l'interface, jusqu'au redémarrage du poste. Elle suit de nouveau la fenêtre, et l'application vérifie désormais qu'elle la suit vraiment
- **Linux tourne enfin sur la même application que Windows et macOS.** Vos films téléchargés, votre session et vos réglages sont repris tels quels à la mise à jour — rien à refaire
- **Le HDR arrive sur Linux.** Sur une session Wayland avec un bureau récent (KDE Plasma 6.2+, GNOME 48+, Hyprland), un film HDR est transmis tel quel à votre écran, sans être aplati. Sous X11 il reste converti : X.Org ne gère pas les couleurs étendues et ne les gérera jamais
- **Le lecteur vidéo voyage dans le paquet.** Plus rien à installer à côté, et le HEVC fonctionne enfin — les versions de mpv fournies par les distributions en sont dépourvues
- **Sur Wayland, la lecture suit votre fenêtre** — fenêtrée ou plein écran, comme sur Windows et macOS — sur KDE Plasma, où le compositeur sait placer la vidéo pour nous. Le HDR y fonctionne dans les deux cas. Sur les autres bureaux Wayland (GNOME, wlroots), le protocole n'autorise pas une application à placer ses fenêtres : la lecture y occupe tout l'écran. Un réglage permet de repasser en X11 pour retrouver la fenêtre partout, sans HDR
- **Votre machine ne s'endort plus en pleine séance**, même réglée pour se suspendre au bout d'un moment d'inactivité
- **L'AppImage s'installe vraiment** : la commande d'installation unique lui pose son entrée de menu et son icône, et sait la désinstaller. Le paquet Arch est produit directement, plus par recompression du paquet Debian
- Les **touches média** du clavier et l'intégration au bureau (icône, épinglage) fonctionnent comme sur les autres systèmes
- **L'application n'emprunte plus sa police à un service extérieur.** Elle voyage désormais dans le paquet : le texte s'affiche même sans accès à Internet — un serveur sur votre réseau suffit — et plus rien n'est demandé à Google au lancement
- **« Reprendre la lecture » montre l'image exacte où vous vous êtes arrêté** — la même sur tous vos appareils, hors ligne compris — au lieu de l'affiche de l'épisode
- **Les commandes se lisent sur toute image.** Un léger voile sombre se pose derrière les barres du lecteur — texte et boutons ne se perdent plus sur une scène claire

### EN
- **No more black cards in the rows.** A thumbnail that failed once stayed black until the page was reloaded, and posters were being requested from the server when nothing announced them — a whole row could go dark. A missed image now retries on its own, and comes back as soon as the server has fetched it
- **A row no longer stays empty under its title.** A shelf could appear without a single poster, and it took switching windows and coming back for it to fill in
- **A shelf that failed to load now says so and offers to retry**, instead of vanishing without a word — nothing told a library with nothing new apart from a request that had fallen over
- **The episode you have just finished is at last ticked on the series page.** You finished an episode, opened the page, and it still showed as unwatched — the list only refreshed after several minutes
- **The playback speed menu has a cross to close it**, and no longer opens on top of the episode list or the track picker: one panel at a time
- **The next episode is the one AFTER what you just watched.** Starting a season at episode 6 used to offer "next: episode 1", because every unwatched episode counted as a gap to fill; and marking an episode unwatched brought it back to the front. The suggestion now follows your last viewing — on the details page, on the home screen and in the player — and the end of a season carries on to the first episode of the next
- **The player controls no longer sit on top of the loading screen.** The control bar showed during the wait, with a progress bar at zero that measured nothing — and on the web it stayed clickable while being invisible
- **A Watch Together invitation opens on its own when you are on the home screen**: all that is left is to accept. Elsewhere it does not interrupt you — the Watch Together icon now carries the NUMBER of pending invitations, where a plain dot never said how many
- **Several highlights had stopped being painted**: the selected playback speed, the chosen audio or subtitle track, the current episode in the list, the ring on cast portraits. A flaw in how theme colours were assembled was silently dropping them
- **Leaving a film no longer moves the window** (macOS). It stays exactly as you left it — full screen if you were in full screen, zoomed or windowed otherwise — with no transition and no desktop switch. The black rectangle that sometimes stayed on top of the app after leaving a full-screen film goes with it: it came from that very transition, opening at the moment playback stops
- **Two new end-of-episode settings**, under Settings > Playback. "Offer the next episode" governs the small card shown over the closing credits; "Play the next episode on its own" governs the countdown, on the card and on the end screen alike. Turn the second off and nothing starts without you: the card and the end screen still appear, simply without a countdown
- **"Skip the intro automatically" is now on out of the box.** If you had turned it off, it stays off
- **Intro skipping no longer fires during loading**: the pill used to appear over the loading screen and the skip triggered the moment playback was launched
- **Passages within an episode are set one by one**, under Settings > Playback: opening titles, recap of the previous episode, closing credits, preview of the next. For each, three choices — offer a button, skip on its own, do nothing — and, for automatic skipping, the countdown and its **delay to the millisecond**
- **One button, white, everywhere.** It counts down, it can be refused with a cross, and it says where it leads: during closing credits followed by a scene, it offers to skip to the scene, not to the next episode — and on the LAST episode of a series, when the credits resume after the scene, it then offers to end playback. The cross only appears over the bare picture — it stops the countdown and takes the button away — without ever denying you the gesture: bring up the controls and it is there
- **Closing credits are set separately for films and for series**, and films skip them on their own out of the box — the button then leads to the post-credit scene. A film never closes on its own — and with no scene to reach, it shows no button at all: the credits play out, the end screen arrives
- **An episode you restart from the beginning no longer stays “watched”.** Finishing an episode, rewinding, then leaving used to leave it ticked on the series page and gone from the home screen — while the resume point sat exactly where you left it. It goes back to being in progress, at the very spot you reached
- **Closing credits and post-credit scenes are at last found on films.** When the server marks nothing credible — the case for most films — Tentacle looks at the thumbnails behind the progress bar and works out for itself where the credits start, and where the scene after them lives. “Spider-Man: No Way Home” offered nothing at all; the button now leads to the post-credit scene, not to the end of the film
- **Skip settings are shown instead of described.** Under Settings > Playback > Advanced settings, a preview shows the player's real button: change an option and it changes before your eyes. The explanations go from three lines to one, and the detail waits behind “More about this”
- **Playback settings follow your ACCOUNT**, not the device: what you set on the computer applies in front of the television and on the phone
- **Three end-of-episode settings, genuinely independent**: show the “up next” card, show its countdown, play the next episode on its own. Turning the countdown off no longer hides the card
- **The “next episode” countdown is now yours to set**, under Settings > Playback > Advanced settings — and it adapts: if the card appears four seconds before the end, the next episode starts after three and a half, instead of waiting ten seconds on the end screen
- **Linux: the video window no longer detaches.** From the second launch of the app onwards, video opened in a free-floating window over the interface until the machine was restarted. It follows the app window again — and the app now checks that it really does
- **Linux now runs the same application as Windows and macOS.** Your downloaded films, your session and your settings carry over as they are — nothing to redo
- **HDR comes to Linux.** On a Wayland session with a recent desktop (KDE Plasma 6.2+, GNOME 48+, Hyprland), an HDR film is passed to your screen untouched instead of being flattened. Under X11 it is still converted: X.Org does not handle extended colour and never will
- **The video player travels inside the package.** Nothing left to install alongside, and HEVC finally works — the mpv builds shipped by distributions do not carry it
- **On Wayland, playback follows your window** — windowed or full screen, as on Windows and macOS — on KDE Plasma, where the compositor can place the video for us. HDR works in both cases. On other Wayland desktops (GNOME, wlroots) the protocol does not let an application place its own windows, so playback takes the whole screen there. A setting switches back to X11 for windowed playback everywhere, without HDR
- **Your machine no longer falls asleep mid-film**, even when set to suspend after a while idle
- **The AppImage really installs**: the one-line install command gives it a menu entry and an icon, and knows how to remove it. The Arch package is now built directly rather than repacked from the Debian one
- Keyboard **media keys** and desktop integration (icon, pinning) work as they do on the other systems
- **The app no longer borrows its font from an outside service.** It now travels inside the package: text shows even with no Internet access — a server on your own network is enough — and nothing is requested from Google at start-up
- **“Continue watching” shows the exact frame where you stopped** — the same on all your devices, offline included — instead of the episode artwork
- **The player controls read on any picture.** A light dark veil now sits behind the player bars — text and buttons no longer get lost over a bright scene

## [1.20.8]
### FR
- Nouveau réglage dans Réglages > Lecture : passer l'intro automatiquement. Éteint par défaut ; une fois allumé, le générique de début d'une série est passé au bout de trois secondes
- Le décompte se lit sur le bouton habituel, qui ne bouge pas de place, et une croix discrète garde l'intro sur l'épisode en cours — sans renoncer au saut manuel

### EN
- New setting under Settings > Playback: skip the intro automatically. Off by default; once on, a series' opening titles are skipped after three seconds
- The countdown reads on the usual button, which does not move, and a discreet cross keeps the intro on the episode you are watching — without giving up the manual skip

## [1.20.7]
### FR
- Les pages ouvertes par un plugin s'affichent enfin dans la police de l'application. Elles tournaient en police système, ce qui les faisait détonner sur chaque écran
- Les pages apportées par un plugin peuvent être retirées de la barre de navigation depuis le menu « Bibliothèques » — elles y figurent par défaut
- Le raccourci de recherche affiche ⌘K sur Mac au lieu de « Ctrl+K » ; les deux fonctionnaient déjà, seul l'affichage était faux
- Une page de plugin reçoit le clavier dès son ouverture : ⌘K y ouvre sa propre recherche au lieu de la recherche globale

### EN
- Pages opened by a plugin finally use the app's font. They were running on the system font, which made them stand out on every screen
- Plugin pages can be removed from the navigation bar from the Libraries menu — they are pinned by default
- The search shortcut hint shows ⌘K on Mac instead of "Ctrl+K"; both already worked, only the label was wrong
- A plugin page receives the keyboard as soon as it opens: ⌘K opens its own search instead of the global one

## [1.20.6]
### FR
- L'application ne vous déconnecte plus à chaque démarrage. Elle demandait au serveur de valider votre session sans lui joindre votre jeton d'identification : le serveur répondait qu'il ne la connaissait pas, et vous étiez renvoyé à l'écran de connexion. Le navigateur n'était pas concerné, il transmet cette preuve autrement
- Un refus isolé du serveur ne ferme plus votre session : il en faut deux, confirmés à cinq secondes d'intervalle. Une coupure réseau ou un serveur qui redémarre ne vous déconnecte plus au passage
- **La recherche retrouve les titres ponctués.** « Spider Man » ne rendait rien alors que « Spider-Man » rendait sept films : le serveur compare le terme au titre sans tenir compte de la casse ni des accents, mais les tirets et les apostrophes comptent. La recherche réessaie désormais d'elle-même quand une saisie ne donne rien, puis reclasse les résultats sur ce qui a été tapé. Les listes que l'on filtre en tapant en profitent aussi
- **Une affiche absente n'est plus tenue pour définitivement absente** : les bannières et les cartes la redemandent, là où un simple ralentissement du serveur condamnait jusqu'ici des affiches parfaitement valides
### EN
- The app no longer signs you out every time it starts. It was asking the server to validate your session without attaching your identification token: the server replied that it did not know the session, and you were sent back to the sign-in screen. The browser was unaffected — it presents that proof another way
- A single refusal from the server no longer ends your session: two are required, confirmed five seconds apart. A network drop or a restarting server no longer signs you out along the way
- **Search now finds punctuated titles.** "Spider Man" returned nothing while "Spider-Man" returned seven films: the server ignores case and accents when matching, but hyphens and apostrophes count. Search now retries on its own when a query comes back empty, then reranks results against what was typed. Lists filtered by typing benefit too
- **A missing poster is no longer treated as permanently missing**: banners and cards ask for it again, where a brief server slowdown used to condemn perfectly valid artwork

## [mac-1.20.6]
<!-- Bloc macOS CUMULATIF : 1.20.6 + 1.20.5 + 1.20.4. Ces deux dernières ont été
     publiées ailleurs mais PAS sur l'App Store ; sans ce cumul, leurs nouveautés
     ne seraient jamais annoncées aux utilisateurs Mac. Repris tel quel par
     asc-release-notes.mjs, qui cherche « mac-<version> » avant de se replier sur
     le bloc nu — Windows et Linux gardent donc la 1.20.6 seule. Limite ASC :
     4000 caractères PAR LANGUE, on est très en dessous.

     ATTENTION au placement : un commentaire posé APRÈS les puces d'un bloc est
     happé par la dernière sous-section (`grab` s'arrête au prochain `###`, pas
     à la fin des puces). Ici il est avant `### FR`, donc hors de FR comme de EN.
     Mesuré : placé plus bas, il ajoutait 6 fausses lignes aux notes anglaises. -->
### FR
- L'application ne vous déconnecte plus à chaque démarrage. Elle demandait au serveur de valider votre session sans lui joindre votre jeton d'identification : le serveur répondait qu'il ne la connaissait pas, et vous étiez renvoyé à l'écran de connexion
- Un refus isolé du serveur ne ferme plus votre session : il en faut deux, confirmés à cinq secondes d'intervalle. Une coupure réseau ou un serveur qui redémarre ne vous déconnecte plus au passage
- Vitesse de lecture réglable, de 0,5× à 4× : un bouton compteur dans la barre du lecteur
- Les sous-titres n'affichent plus leur code de mise en forme. Un texte prévu en haut de l'image y est réellement placé, au lieu d'apparaître précédé de « {\an8} »
- L'image n'est plus recompressée quand l'ordinateur sait déjà la lire : les fichiers 4K HDR et Dolby Vision sont transmis tels quels, et le serveur cesse de les ré-encoder en permanence
- Disparition d'un plafond de débit de 42 Mb/s qui n'aurait jamais dû exister : un disque Blu-ray 4K n'est plus converti au seul motif qu'il est trop détaillé
- Le démarrage d'une vidéo ne passe plus par un écran noir : une seule attente, puis l'image
- Les paliers de qualité proposés sont calculés d'après le fichier lu : plus de « 1080p 30 Mb/s » offert sur une source qui n'en fait que 12
- Correction d'un plantage au lancement d'une vidéo sur les Mac à processeur Intel
### EN
- The app no longer signs you out every time it starts. It was asking the server to validate your session without attaching your identification token: the server replied that it did not know the session, and you were sent back to the sign-in screen
- A single refusal from the server no longer ends your session: two are required, confirmed five seconds apart. A network drop or a restarting server no longer signs you out along the way
- Adjustable playback speed, from 0.5× to 4×: a speedometer button in the player bar
- Subtitles no longer show their formatting codes. Text meant for the top of the picture is actually placed there, instead of appearing prefixed with "{\an8}"
- The picture is no longer re-compressed when the computer can already play it: 4K HDR and Dolby Vision files are passed through as-is, and the server stops re-encoding them permanently
- A 42 Mb/s bitrate ceiling that should never have existed is gone: a 4K Blu-ray disc is no longer converted purely for being too detailed
- Starting a video no longer goes through a black screen: one wait, then the picture
- The quality steps on offer are worked out from the file being played: no more "1080p 30 Mb/s" offered on a source that only runs at 12
- Fixed a crash when starting a video on Intel-based Macs

## [1.20.5]
### FR
- Vitesse de lecture réglable, de 0,5× à 4× : un bouton compteur dans la barre du lecteur
- Les sous-titres n'affichent plus leur code de mise en forme. Un texte prévu en haut de l'image y est réellement placé, au lieu d'apparaître précédé de « {\an8} »
- L'image n'est plus recompressée quand l'ordinateur sait déjà la lire : les fichiers 4K HDR et Dolby Vision sont transmis tels quels, et le serveur cesse de les ré-encoder en permanence
- Disparition d'un plafond de débit de 42 Mb/s qui n'aurait jamais dû exister : un disque Blu-ray 4K n'est plus converti au seul motif qu'il est trop détaillé
- Le démarrage d'une vidéo ne passe plus par un écran noir : une seule attente, puis l'image
- Les paliers de qualité proposés sont calculés d'après le fichier lu : plus de « 1080p 30 Mb/s » offert sur une source qui n'en fait que 12
### EN
- Adjustable playback speed, from 0.5× to 4×: a speedometer button in the player bar
- Subtitles no longer show their formatting codes. Text meant for the top of the picture is actually placed there, instead of appearing prefixed with "{\an8}"
- The picture is no longer re-compressed when the computer can already play it: 4K HDR and Dolby Vision files are passed through as-is, and the server stops re-encoding them permanently
- A 42 Mb/s bitrate ceiling that should never have existed is gone: a 4K Blu-ray disc is no longer converted purely for being too detailed
- Starting a video no longer goes through a black screen: one wait, then the picture
- The quality steps on offer are worked out from the file being played: no more "1080p 30 Mb/s" offered on a source that only runs at 12

<!-- Bloc rapatrié de la branche release/desktop-v1.20.4, jamais fusionnée dans
     main : la 1.20.4 a bien été publiée (build du 02/08/2026) mais ses notes
     n'existaient que là. Archive. -->
## [1.20.4]
### FR
- Correction d'un plantage au lancement d'une vidéo sur les Mac à processeur Intel
### EN
- Fixed a crash when starting a video on Intel-based Macs

## [1.20.3]
### FR
- Corrections d'anomalies mineures
### EN
- Minor issues fixed

## [mac-1.20.3]
### FR
- Cette version fait passer l'application macOS sur une nouvelle base technique, déjà en service sur Windows. Le lecteur vidéo, vos données et vos réglages sont inchangés : rien à réinstaller, rien à reconfigurer
- HDR véritable : sur un écran compatible, l'image est transmise telle quelle au lieu d'être ramenée en couleurs standard, et l'écran passe en HDR le temps du film
- La vidéo en plein écran occupe enfin tout l'écran : plus de bandes noires sur les bords, ni de barre de menus qui reste visible quand on part d'une fenêtre agrandie
- Sur plusieurs écrans, le plein écran reste sur l'écran où se trouve la fenêtre au lieu de partir chez le voisin
- La fenêtre retrouve une vraie barre : on la déplace en la saisissant, et les commandes de fenêtre ne débordent plus sur le contenu
- La lecture démarre d'une traite : l'image n'apparaît plus avant que de quoi la tenir soit prêt
- Interface améliorée : les affiches et les vignettes se détachent nettement de la page au survol, et leurs informations apparaissent sans attendre
- Mémoire optimisée : l'application ne garde en mémoire que ce qui est réellement à l'écran, quelle que soit la taille de votre catalogue
- Mode hors ligne repensé : ses propres menus, un catalogue rangé par série, et seuls les titres disponibles sans connexion vous sont proposés
- Le catalogue hors ligne montre où vous en êtes : coche sur ce qui est vu, barre sur ce qui est en cours. Un titre déjà vu se relance depuis le début
- Sélection multiple dans votre bibliothèque hors ligne : retirer ou relancer plusieurs titres d'un coup
- Ce que vous regardez hors ligne remonte sur votre serveur au retour du réseau : position et épisodes vus
- La préparation d'un titre pour le hors ligne se poursuit quand vous passez sur autre chose, et l'ordinateur ne s'endort plus en cours de route. S'il s'endort quand même, elle reprend d'elle-même au réveil
- Fermer l'application pendant une préparation hors ligne demande confirmation, au lieu de l'interrompre sans un mot
- Corrections d'anomalies mineures
### EN
- This version moves the macOS app to a new technical foundation, already in use on Windows. The video player, your data and your settings are unchanged: nothing to reinstall, nothing to set up again
- True HDR: on a compatible display the picture is passed through as-is instead of being flattened to standard colours, and the screen switches to HDR for the length of the film
- A video in fullscreen finally fills the whole screen: no more black bars around the edges, and no menu bar left showing when starting from a maximised window
- With several displays, fullscreen stays on the screen the window is on instead of jumping to the neighbour
- The window has a proper title bar again: grab it to move the window, and the window controls no longer sit on top of the content
- Playback starts in one go: the picture no longer appears before there is enough buffered to keep it running
- Improved interface: posters and thumbnails now lift cleanly off the page on hover, and their details appear without delay
- Optimised memory: the app only keeps on hand what is actually on screen, however large your catalogue
- Reworked offline mode: its own menus, a catalogue grouped by series, and only the titles available without a connection are offered
- The offline catalogue shows where you stand: a tick on what is watched, a bar on what is in progress. A title already watched restarts from the beginning
- Multiple selection in your offline library: remove or restart several titles at once
- What you watch offline syncs back to your server when the network returns: position and watched episodes
- Preparing a title for offline use keeps going when you switch to something else, and the computer no longer falls asleep partway through. Should it sleep anyway, it resumes on its own when it wakes
- Closing the app while a title is being prepared for offline use now asks for confirmation instead of cutting it off without a word
- Minor issues fixed

## [1.20.2]
### FR
- Interface améliorée : les affiches et les vignettes se détachent nettement de la page au survol, et leurs informations apparaissent sans attendre
- Corrections d'anomalies mineures
- Mémoire optimisée : l'application ne garde en mémoire que ce qui est réellement à l'écran, quelle que soit la taille de votre catalogue
### EN
- Improved interface: posters and thumbnails now lift cleanly off the page on hover, and their details appear without delay
- Minor issues fixed
- Optimised memory: the app only keeps on hand what is actually on screen, however large your catalogue

## [1.20.1]
### FR
- La vidéo en plein écran occupe enfin tout l'écran : plus de bandes noires sur les bords, ni de barre des tâches qui reste visible quand on part d'une fenêtre agrandie
- Sur plusieurs écrans, le plein écran reste sur l'écran où se trouve la fenêtre au lieu de partir chez le voisin
- Vos téléchargements continuent quand vous passez sur autre chose, et l'ordinateur ne s'endort plus au milieu d'un transfert. S'il s'endort quand même, ils repartent tout seuls au réveil
- Fermer l'application pendant un téléchargement demande confirmation, au lieu de l'interrompre sans un mot
### EN
- A video in fullscreen finally fills the whole screen: no more black bars around the edges, and no taskbar left showing when starting from a maximised window
- With several displays, fullscreen stays on the screen the window is on instead of jumping to the neighbour
- Your downloads keep going when you switch to something else, and the computer no longer falls asleep in the middle of a transfer. Should it sleep anyway, they resume on their own when it wakes
- Closing the app during a download now asks for confirmation instead of cutting it off without a word

## [1.20.0]
### FR
- La version Windows repose désormais sur Electron : le lecteur, vos données et vos réglages sont inchangés, rien à réinstaller
- HDR véritable : sur un écran compatible, l'image est transmise telle quelle au lieu d'être ramenée en couleurs standard, et l'écran passe en HDR le temps du film
- Navigation hors ligne repensée : ses propres menus, un catalogue rangé par série, et seuls les titres disponibles vous sont proposés
- Le catalogue hors ligne montre où vous en êtes : coche sur ce qui est vu, barre sur ce qui est en cours. Un titre déjà vu se relance depuis le début
- Sélection multiple dans votre bibliothèque hors ligne : retirer ou relancer plusieurs titres d'un coup
- Ce que vous regardez hors ligne remonte sur votre serveur au retour du réseau : position et épisodes vus
### EN
- The Windows version now runs on Electron: the video player, your data and your settings are unchanged — nothing to reinstall, nothing to set up again
- True HDR: on a compatible display the picture is passed through as-is instead of being flattened to standard colours, and the screen switches to HDR for the length of the film
- Reworked offline navigation: its own menus, a catalogue grouped by series, and only the titles actually available are offered
- The offline catalogue shows where you stand: a tick on what is watched, a bar on what is in progress. A title already watched restarts from the beginning
- Multiple selection in your offline library: remove or restart several titles at once
- What you watch offline syncs back to your server when the network returns: position and watched episodes

## [1.17.1]
### FR
- Windows : plus de scintillement à l'ouverture d'une fiche depuis la recherche, ni au retour d'une vidéo vers sa fiche — la fenêtre reste opaque en dehors de la lecture, et ne devient transparente que le temps du film
- Ouvrir une fiche depuis la recherche l'anime désormais comme partout ailleurs : l'affiche cliquée rejoint sa place sur la fiche, au lieu d'apparaître sans transition
- En quittant le lecteur, la fiche est là telle qu'on l'a laissée : elle ne rejoue plus son ouverture par-dessus un écran noir. Idem après un simple rafraîchissement
- « Reprendre la lecture » se réordonne tout de suite : le titre qu'on vient de regarder repasse en tête, sans attendre
- Vu, Ma liste et Favoris se voient immédiatement sur les vignettes « nouveaux épisodes » des derniers ajouts, sans recharger la page
- L'accueil revient en haut de page quand on y retourne
- Le survol d'une affiche ne reste plus accroché derrière le curseur quand on fait défiler rapidement
### EN
- Windows: no more flickering when opening a title from search, or when coming back from a video to its details — the window now stays opaque outside playback, and only turns transparent for the length of the film
- Opening a title from search is now animated like everywhere else: the poster you clicked flies to its place on the details page, instead of appearing with no transition
- Leaving the player drops you back on the details page exactly as you left it — it no longer replays its opening over a black screen. Same after a plain refresh
- "Continue watching" reorders right away: the title you just watched moves back to the front, no waiting
- Watched, My list and Favourites now show up instantly on the "new episodes" tiles of recent additions, with no page reload
- Home scrolls back to the top when you return to it
- A poster's hover no longer lingers behind the cursor when you scroll quickly

## [1.17.0]
### FR
- Nouvelle interface : bannière d'accueil retravaillée, affiches au liseré lumineux et halo qui suit le curseur
- Aperçu au survol des épisodes : la vignette déplie sous elle un volet avec lecture, résumé, note, durée, qualité et progression
- Le bouton Lecture d'une série lance directement l'épisode à reprendre, ou le premier si vous la commencez
- Ouverture d'une fiche animée : l'affiche cliquée rejoint sa place sur la fiche, qui se charge par anticipation dès le survol
- Fiche média revue : le visuel d'un épisode s'affiche enfin au bon format, actions plus lisibles, et la page s'ouvre sur la bannière au lieu de sauter à la liste des épisodes
- Filtres de bibliothèque en menus déroulants (tri, genres cherchables, année, note, plateformes) : la grille reste visible pendant le filtrage
- Bannière encadrée : ses couleurs débordent du cadre en un halo qui suit l'image et son zoom, sur l'accueil comme sur la fiche média
- Survol des épisodes : plus de à-coup à l'ouverture de l'aperçu, qui prolonge désormais la vignette au lieu de s'y superposer
- L'aperçu s'ouvre sur toutes les cartes : quand la place manque en bas, ou quand la carte touche le bord de la rangée, les informations se posent sur la carte elle-même en voile translucide plutôt que de déborder
- L'aperçu suit sa carte quand vous faites défiler la page au lieu de disparaître, et retrouve son déroulé complet dès qu'il y a de nouveau la place
- Les rangées se calent sur des cartes entières : plus de carte coupée en deux au bord du carrousel
- Ouverture d'une fiche : le visuel garde son format pendant tout le trajet, et la bannière d'accueil ouvre la fiche avec la même animation que les cartes
- Transitions raccourcies dans toute l'application : l'ouverture d'une fiche passe de 0,7 à 0,45 s, et les textes apparaissent d'une même cascade sur toutes les pages
- La fiche média s'ouvre toujours en haut, sur sa bannière, et la bande noire qui masquait l'affiche sous le titre a disparu
- Halo lumineux également sur la bannière des bibliothèques
- Tri « Derniers ajouts » : il listait en fait les plus anciens ajouts — chaque tri part désormais dans son sens naturel
- Photo de profil sans liseré : sur un si petit disque, il rognait l'image
- Votre photo de profil reste affichée hors ligne : elle est conservée sur l'appareil et mise à jour à chaque retour en ligne
- Thème clair : dégradés de défilement des carrousels corrigés, ils viraient au noir
### EN
- New interface: reworked home banner, posters with a glowing edge and a highlight that follows the cursor
- Episode hover preview: the thumbnail unfolds a panel with playback, synopsis, rating, runtime, quality and progress
- A series' Play button now starts the episode to resume, or the first one if you are beginning it
- Animated detail opening: the poster you clicked travels to its place on the page, which preloads on hover
- Revised media page: an episode's artwork finally uses the right format, clearer actions, and the page opens on the banner instead of jumping to the episode list
- Library filters as dropdown menus (sort, searchable genres, year, rating, platforms): the grid stays visible while filtering
- Framed banner: its colours spill out of the frame as a glow that follows the artwork and its zoom, on the home page and the media page alike
- Episode hover: no more jolt when the preview opens — it now continues the thumbnail instead of stacking on top of it
- The preview opens on every card: when there is no room below, or when the card touches the edge of the row, the information settles onto the card itself as a translucent veil rather than spilling out
- The preview follows its card as you scroll instead of vanishing, and regains its full unfold as soon as there is room again
- Rows settle on whole cards: no more card cut in half at the edge of the carousel
- Opening a media page: the artwork keeps its shape for the whole journey, and the home banner opens the page with the same animation as the cards
- Shorter transitions throughout: opening a media page goes from 0.7 s to 0.45 s, and text now appears with the same cascade on every page
- The media page always opens at the top, on its banner, and the black band that hid the artwork under the title is gone
- Glow effect on the library banner too
- "Recently added" sort: it actually listed the oldest additions — every sort now starts in its natural direction
- Profile picture without its outline: on such a small disc it was cropping the image
- Your profile picture stays visible offline: it is kept on the device and refreshed every time you come back online
- Light theme: carousel scroll gradients fixed, they turned black

## [mac-1.17.0]
### FR
- Application nettement plus fluide : survol des affiches, défilement des rangées, barre de navigation et ouverture d'une fiche ont tous été allégés — même rendu, beaucoup moins de calcul
- Chargement plus léger : les affiches hors écran ne sont plus dessinées, et la bannière d'accueil se met en pause dès qu'elle sort de vue ou que la fenêtre passe en arrière-plan
- Le plein écran est respecté : quitter une vidéo ne fait plus sortir l'application du plein écran, sauf si c'est le lecteur qui l'y avait mise
- Le bouton plein écran du lecteur suit désormais celui de macOS : bouton vert, Ctrl+Cmd+F et Mission Control sont pris en compte, et Échap quitte d'abord le plein écran
- Nouvelle interface : bannière encadrée dont les couleurs débordent en un halo qui suit l'image, affiches au liseré lumineux, halo qui suit le curseur
- Aperçu au survol des épisodes : la vignette déplie un volet avec lecture, résumé, note, durée, qualité et progression — sans à-coup, sur toutes les cartes (celles du bord de rangée s'y calent, celles du bas de l'écran déplient vers le haut), et il suit sa carte quand vous faites défiler la page
- Les rangées se calent sur des cartes entières : plus de carte coupée en deux au bord du carrousel
- Ouverture d'une fiche animée : le visuel cliqué rejoint sa place sur la fiche en gardant son format, la bannière d'accueil comprise, et la page s'ouvre en haut
- Fiche média revue : le visuel d'un épisode s'affiche au bon format, actions plus lisibles
- Filtres de bibliothèque en menus déroulants (tri, genres cherchables, année, note, plateformes) : la grille reste visible pendant le filtrage
- Le bouton Lecture d'une série lance directement l'épisode à reprendre, ou le premier si vous la commencez
- Votre photo de profil reste affichée hors ligne, mise à jour à chaque retour en ligne
- Lecture hors ligne : aucune donnée réseau consommée pendant la lecture — fiche, chapitres, « passer l'intro » / « passer le générique », préférences de langues et épisode suivant fonctionnent de bout en bout
- Sélecteur d'épisodes du lecteur disponible hors ligne, groupé par saison
- Préférences de langues et langue de l'interface modifiables hors ligne : enregistrées localement puis synchronisées au retour en ligne, sans écrasement
- La progression vue hors ligne est envoyée à Jellyfin dès le retour en ligne (reprise à jour sur vos autres appareils)
- Chat de groupe (Watch Together) : les contrôles du lecteur ne restent plus bloqués à l'écran après avoir écrit un message
- Thème clair : dégradés de défilement des carrousels corrigés, ils viraient au noir
### EN
- Noticeably smoother app: poster hovering, row scrolling, the navigation bar and opening a media page have all been lightened — same look, far less computation
- Lighter loading: posters off screen are no longer drawn, and the home banner pauses as soon as it scrolls out of view or the window goes to the background
- Full screen is respected: leaving a video no longer takes the app out of full screen, unless the player is what put it there
- The player's full-screen button now follows the macOS one: green button, Ctrl+Cmd+F and Mission Control are picked up, and Esc leaves full screen first
- New interface: framed banner whose colours spill out as a glow that follows the artwork, posters with a glowing edge and a highlight that follows the cursor
- Episode hover preview: the thumbnail unfolds a panel with playback, synopsis, rating, runtime, quality and progress — without a jolt, on every card (those at the edge of a row line up against it, those near the bottom unfold upwards), and it follows its card as you scroll
- Rows settle on whole cards: no more card cut in half at the edge of the carousel
- Animated page opening: the artwork you clicked travels to its place keeping its shape, home banner included, and the page opens at the top
- Revised media page: an episode's artwork uses the right format, clearer actions
- Library filters as dropdown menus (sort, searchable genres, year, rating, platforms): the grid stays visible while filtering
- A series' Play button starts the episode to resume, or the first one if you are beginning it
- Your profile picture stays visible offline, refreshed every time you come back online
- Offline playback: no network data used during playback — details, chapters, "skip intro" / "skip credits", language preferences and next episode all work end to end
- In-player episode picker available offline, grouped by season
- Language preferences and interface language editable offline: saved locally, then synced once back online, with no overwrite
- Progress watched offline is sent to Jellyfin as soon as you are back online (up-to-date resume on your other devices)
- Group chat (Watch Together): player controls no longer stay stuck on screen after typing a message
- Light theme: carousel scroll gradients fixed, they turned black

## [1.16.2]
### FR
- Chat de groupe (Watch Together) : les contrôles du lecteur ne restent plus bloqués à l'écran après avoir écrit un message ou cliqué dans le chat — ils s'estompent dès que vous ne touchez plus à rien et reviennent en tapant ou en bougeant la souris
- Lecture d'un fichier téléchargé : zéro donnée réseau consommée pendant la lecture, même en ligne — fiche, chapitres, « passer l'intro » / « passer le générique », préférences de langues et épisode suivant fonctionnent entièrement depuis le disque (le sélecteur d'épisodes, ouvert volontairement, affiche toute la série quand vous êtes en ligne)
- « Passer l'intro » et « passer le générique » fonctionnent désormais hors ligne sur les contenus téléchargés (enregistrés au téléchargement, récupérés automatiquement pour les téléchargements existants)
- Sélecteur d'épisodes du lecteur disponible hors ligne : il liste les épisodes téléchargés de la série, groupés par saison
- Préférences de langues et langue de l'interface entièrement consultables et modifiables hors ligne : enregistrées localement puis synchronisées automatiquement au retour en ligne, sans écrasement
- Suppression après visionnage : choisissez un délai (immédiatement, 1 h, 6 h, 12 h ou 24 h) ; le téléchargement affiche quand il sera supprimé, et la suppression a lieu même si l'application était fermée à l'échéance
- La progression d'un fichier lu localement est envoyée à Jellyfin en fin de lecture (reprise à jour sur vos autres appareils)
### EN
- Group chat (Watch Together): player controls no longer stay stuck on screen after typing a message or clicking in the chat — they fade as soon as you stop interacting and come back when you type or move the mouse
- Playing a downloaded file: zero network data used during playback, even while online — details, chapters, "skip intro" / "skip credits", language preferences and next episode all work entirely from disk (the episode picker, opened deliberately, shows the full series while you are online)
- "Skip intro" and "skip credits" now work offline on downloaded content (saved at download time, fetched automatically for existing downloads)
- In-player episode picker available offline: it lists the downloaded episodes of the series, grouped by season
- Language preferences and interface language fully viewable and editable offline: saved locally, then synced automatically once back online, with no overwrite
- Delete after watching: pick a delay (immediately, 1 h, 6 h, 12 h or 24 h); the download shows when it will be removed, and deletion happens even if the app was closed when the time came
- Progress of a locally played file is sent to Jellyfin at the end of playback (up-to-date resume on your other devices)

## [1.16.1]
### FR
- Coupure de connexion détectée en quelques secondes : l'application réagit immédiatement au lieu d'attendre
- La lecture démarre sans délai quand le serveur est injoignable
- Fiabilité du mode hors ligne renforcée et corrections diverses
### EN
- Connection loss now detected within seconds: the app reacts immediately instead of waiting
- Playback starts without delay when the server is unreachable
- Improved offline mode reliability and various fixes

## [mac-1.16.0]
### FR
- Améliorations de la lecture et de la stabilité
- Optimisations de performance et corrections diverses
- Interface affinée dans les thèmes clair et sombre
### EN
- Playback and stability improvements
- Performance optimizations and various fixes
- Interface refinements in light and dark themes

## [1.16.0]
### FR
- Téléchargements : enregistrez un film, un épisode ou une saison entière sur l'ordinateur depuis sa fiche, en qualité Originale (fichier source) ou Allégée (1080p, 720p ou 480p, taille estimée avant lancement, sous-titres inclus)
- Mode Hors ligne : bascule automatique quand le serveur ne répond plus, retour automatique dès qu'il répond, bascule manuelle possible — catalogue local avec affiches, fiches et lecture sans aucune connexion
- Écran Téléchargements : progression en direct, pause/reprise (y compris après une coupure ou un redémarrage), suppression avec confirmation, espace occupé et espace libre, option « supprimer après visionnage »
- Lecture locale prioritaire : un contenu téléchargé est toujours lu depuis le disque, même connecté ; la position est conservée hors ligne et resynchronisée avec le serveur au retour en ligne
- Multi-comptes : chaque compte ne voit que ses téléchargements ; un même contenu téléchargé par deux comptes n'occupe l'espace qu'une seule fois
- Droits pilotés par le serveur : l'administrateur choisit qui peut télécharger et qui a droit au mode Allégé (écrit directement dans Jellyfin)
- Catalogue hors ligne organisé par saison, avec page dédiée : bannière, résumé et épisodes triés par numéro
- Hors ligne comme en ligne : aperçus de la barre de progression, affiche au chargement, sous-titres, menu des langues lisible et préférences de langues appliquées
### EN
- Downloads: save a movie, an episode or a whole season to your computer from its page, as Original (source file) or Light quality (1080p, 720p or 480p, size estimated up front, subtitles included)
- Offline mode: automatic switch when the server stops responding, automatic return as soon as it responds, manual switch available — local catalog with artwork, pages and playback without any connection
- Downloads screen: live progress, pause/resume (including after a network cut or an app restart), confirmed deletion, used and free space, per-item "delete after watching" option
- Local playback first: downloaded content always plays from disk, even while online; position is kept offline and resynced with the server when back online
- Multi-account: each account only sees its own downloads; the same content downloaded by two accounts only uses disk space once
- Server-driven rights: the administrator chooses who can download and who gets Light mode (written directly into Jellyfin)
- Offline catalog organized by season, with a dedicated page: banner, summary and episodes sorted by number
- Offline as online: seek bar previews, loading artwork, subtitles, readable language menu and language preferences applied

## [1.15.1]
### FR
- Thème clair refondu sur les bannières et les fiches : l'affiche reste vive (plus de voile nacré ni de flou), le texte posé sur l'image est blanc dans les deux thèmes, sur un dégradé sombre lisible même quand l'affiche est claire
- Micro-interactions raffinées : boutons à ressort, pastille de navigation qui glisse entre les onglets, entrée en cascade de la bannière, survol des affiches avec élévation douce — « réduire les animations » respecté
- Ombres des cartes et liseré de la barre de navigation harmonisés avec le thème (fini les traits blancs et ombres noires figés en clair)
- Espacement des rangées de l'accueil resserré
### EN
- Light theme reworked on banners and detail pages: artwork stays vivid (no more pearly veil or blur), on-image text is white in both themes, over a dark gradient that stays readable even on bright posters
- Refined micro-interactions: springy buttons, navigation pill sliding between tabs, cascading banner entrance, soft card hover lift — "reduce motion" honored
- Card shadows and navigation bar border aligned with the theme (no more fixed white lines and black shadows in light mode)
- Tighter spacing between home rows

## [1.15.0]
### FR
- Thème clair, sombre ou automatique : l'application suit le réglage de votre système en direct, sur Windows comme sur macOS — choix dans Réglages, section Apparence
- Réglages repensés en navigation latérale (Apparence, Sécurité, Lecture) : mot de passe, appareils jumelés et changement de serveur sont enfin regroupés dans Sécurité
- Administration repensée sur le même modèle : chaque section accessible d'un clic, sans défilement, avec sa propre icône — et sans les boutons redondants
- Bannières d'accueil et fiches : en thème clair, un flou progressif remplace les voiles — l'affiche garde ses couleurs, le texte reste lisible
- Effet Liquid Glass activable dans Apparence : réfraction sur les surfaces translucides, repli automatique sur l'effet verre classique quand le moteur ne le permet pas
- Les plugins suivent désormais le thème de l'application, clair compris
- Barre de navigation modernisée : état actif en pastille sobre, navigation au clavier visible
- Confirmations : plus aucune boîte de dialogue système muette sur macOS
- Notifications de mise à jour : correction d'un enchaînement qui pouvait laisser macOS et Windows sans annonce alors qu'une version était disponible
- macOS : « Ouvrir l'App Store » ouvre réellement la fiche Tentacle TV — le lien vers le store était bloqué silencieusement par la liste d'autorisations d'ouverture d'URL
- macOS : la notification de mise à jour n'apparaît plus avant que la version soit réellement en ligne sur l'App Store
### EN
- Light, dark or automatic theme: the app follows your system setting live, on Windows and macOS alike — pick yours in Settings, Appearance section
- Settings redesigned with side navigation (Appearance, Security, Playback): password, paired devices and server switching are finally grouped under Security
- Administration redesigned on the same model: every section one click away, no scrolling, each with its own icon — and without the redundant buttons
- Home banners and detail pages: in light theme, a progressive blur replaces the veils — artwork keeps its colors, text stays readable
- Liquid Glass effect available in Appearance: refraction on translucent surfaces, automatic fallback to the classic glass effect when the engine cannot render it
- Plugins now follow the app theme, light included
- Modernized navigation bar: sober pill active state, visible keyboard navigation
- Confirmations: no more silent system dialogs on macOS
- Update notifications: fixed a sequence that could leave macOS and Windows unannounced while a version was available
- macOS: "Open the App Store" really opens the Tentacle TV page — the store link was silently blocked by the URL-opening allowlist
- macOS: the update notification no longer shows before the version is actually live on the App Store

## [1.13.1]
### FR
- Corrections mineures de l'interface

### EN
- Minor UI bug fixes

## [1.13.0]
### FR
- Lecture : les sous-titres s'affichent de nouveau pendant le transcodage, avec leur mise en forme complète (identique à la lecture directe)
- Watch Together : le chat ne disparaît plus pendant qu'on l'utilise — survol, saisie, émojis en rafale, défilement des GIFs et redimensionnement le gardent visible ; sans interaction, il s'estompe avec les contrôles comme avant
- macOS : « Ouvrir l'App Store » ouvre désormais la fiche Tentacle TV sans fermer l'application — cliquez sur « Mettre à jour » dans l'App Store, il s'occupe du reste
- Windows : les nouveautés s'affichent enfin dans la fenêtre de mise à jour, comme sur macOS et Linux
- La fenêtre de mise à jour suit le thème de l'application (bouton principal blanc)
- Les descriptions de films, séries et épisodes interprètent leur mise en forme (gras, italique, retours à la ligne) au lieu d'afficher le code brut
- Bannière d'accueil : bouton « Reprendre S2 · E5 » compact (numéro de saison/épisode sur le bouton, plus de titre d'épisode qui déborde) — harmonisé sur toutes les fiches
### EN
- Playback: subtitles show up again while transcoding, with their full styling (identical to direct play)
- Watch Together: the chat no longer vanishes while you're using it — hovering, typing, rapid-fire emojis, GIF scrolling and resizing keep it visible; when idle it still fades with the controls
- macOS: "Open the App Store" now opens the Tentacle TV page without closing the app — click "Update" in the App Store and it handles the rest
- Windows: release notes finally show in the update window, just like on macOS and Linux
- The update window follows the app theme (white primary button)
- Movie, series and episode descriptions render their formatting (bold, italics, line breaks) instead of showing raw markup
- Home banner: compact "Resume S2 · E5" button (season/episode number on the button, no more overflowing episode title) — harmonized across all detail pages

## [1.12.2]
### FR
- Watch Together : nouveau sélecteur de réactions dans le chat — ~470 emojis en 8 catégories, envoi en un clic, spam bienvenu (le sélecteur reste ouvert)
- Watch Together : GIFs dans le chat (recherche + tendances, propulsés par KLIPY) — un clic et le GIF s'anime à l'écran pour tout le groupe (nécessite un serveur 1.6.0+)
- Watch Together : panneau de chat redimensionnable (poignée en haut à gauche, taille mémorisée)
- Windows : correction d'un gel de l'application pendant la lecture (interblocage du moteur vidéo)
- À propos : la version affichée pouvait rester bloquée sur un numéro antérieur (Windows et développement) — corrigé
### EN
- Watch Together: new reaction picker in the chat — ~470 emojis across 8 categories, one-click send, spam-friendly (the picker stays open)
- Watch Together: GIFs in the chat (search + trending, powered by KLIPY) — one click and the GIF animates on screen for the whole group (requires a 1.6.0+ server)
- Watch Together: resizable chat panel (top-left handle, size remembered)
- Windows: fixed an application freeze during playback (video engine deadlock)
- About: the displayed version could stay stuck on an older number (Windows and development builds) — fixed

## [1.12.1]
### FR
- Watch Together : correction du démarrage de l'épisode suivant à ~1/3 au lieu du début (la position de reprise du premier épisode ne fuit plus vers les suivants)
### EN
- Watch Together: fixed the next episode starting at ~1/3 instead of the beginning (the first episode's resume position no longer leaks into subsequent episodes)

## [1.12.0]
### FR
- Versions unifiées : macOS, Windows et Linux partagent désormais le même numéro de version et sortent ensemble
### EN
- Unified versions: macOS, Windows and Linux now share the same version number and ship together

---
