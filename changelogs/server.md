# Changelog — Serveur (backend + web, image Docker)

Blocs `## [X.Y.Z]` avec `### FR` / `### EN`. Lu par `.github/workflows/server.yml`
au cran store, le seul qui publie : la Release GitHub `server-vX.Y.Z` porte le
bloc de la version, exigé par le pré-vol avant le moindre build. Un push ne
publie plus rien.

Le client des téléviseurs LG, servi sous `/tv` par la même image, n'est PLUS
livré par ce workflow : une livraison serveur reprend celui de l'image en
service. Il ne change que par `webos.yml`, qui reconstruit alors l'image — ses
notes vont dans `changelogs/server-webos.md`, pas ici.

## [1.63.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Rien sur les extensions. -->
### FR
- Musique : enchaîner les recherches et les écoutes ne fait plus attendre un titre jusqu'à 45 secondes ; ce que vous demandez passe toujours avant le travail de fond du serveur

### EN
- Music: searching and playing several tracks in a row no longer makes one wait up to 45 seconds; what you ask for always comes before the server's background work

## [1.61.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Rien sur les extensions. -->
### FR
- Moins de trafic pendant un film : vos autres appareils rafraîchissent leur accueil toutes les trente secondes, au lieu de toutes les cinq à dix ; un arrêt ou un « vu » se voient toujours en quelques secondes
- Recommandations : quand elles sont coupées ou pas encore prêtes, leur page ne se recalcule plus à chaque lecture
- Connexion rapide : le serveur sait connecter un téléphone depuis un ordinateur déjà connecté, par QR code ou par six chiffres ; l'option arrivera avec une prochaine version de l'application de bureau

### EN
- Less traffic during a movie: your other devices refresh their home screen every thirty seconds instead of every five to ten; stopping or marking as watched still shows within seconds
- Recommendations: when they are turned off or not ready yet, their page is no longer recomputed on every read
- Quick Connect: the server can sign in a phone from a computer that is already connected, with a QR code or six digits; the option will come with a future version of the desktop app

## [1.60.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Rien sur les extensions. -->
### FR
- De meilleures recommandations : « Pour vous » sait maintenant pourquoi on aime un titre, et propose moins de titres à côté ; tout se calcule sur votre serveur
- Ma liste peut se trier par recommandation (application de bureau 1.60)
- Watch Together : la personne qui rejoint une salle voit le titre qui attend, selon ses droits
- Le moteur de recommandation prend environ trois fois moins de mémoire

### EN
- Better recommendations: "For you" now knows why a title is loved and suggests fewer titles that miss the mark; everything is computed on your own server
- My list can be sorted by recommendation (desktop app 1.60)
- Watch Together: whoever joins a room sees the title that is waiting, depending on their rights
- The recommendation engine uses about three times less memory

## [1.52.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Retours du 11/12 et du 12/12. Rien sur les extensions. -->
### FR
- Octave : l'import d'une playlist (Spotify, Apple Music, Deezer, liste collée) fonctionne aussi en « voir en tant que », comme la création d'une playlist : elle est créée au nom du compte regardé
- Octave : un import refusé le dit, au lieu d'annoncer que le serveur ne répond pas
- Octave : un titre ajouté à une playlist partagée entre en tête, comme dans une playlist à soi, ou au bout si elle est réglée « Nouveaux titres : en bas » ; ce réglage est désormais offert au propriétaire d'une playlist partagée
- Watch Together : la photo de chaque membre suit ses changements, dans la salle comme dans les invitations

### EN
- Octave: importing a playlist (Spotify, Apple Music, Deezer, pasted list) also works in "View as", like creating a playlist: it is created for the viewed account
- Octave: a refused import says so, instead of claiming the server is not responding
- Octave: a track added to a shared playlist goes to the top, as in your own playlists, or to the bottom when it is set to "New tracks: at the bottom"; the owner of a shared playlist can now change this setting
- Watch Together: each member's picture follows their changes, in the room and in invitations

## [1.51.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Lot du 10/12 : l'analyse de code soldée et les dépendances à jour, sans faille connue. Rien sur les extensions. -->
### FR
- **Sécurité** — toutes les alertes de l'analyse de code sont corrigées : les appels vers Jellyfin, TMDB et les liens de partage valident ce qu'ils reçoivent, une requête ne peut plus falsifier les journaux, et aucun chemin de fichier ne vient plus d'une requête
- **Dépendances à jour** — Fastify, React Router, i18next et toutes les bibliothèques du serveur et du client web, sans aucune faille connue
- L'adresse de Jellyfin saisie dans l'administration doit être une adresse simple : identifiants, paramètres et fragment y sont refusés

### EN
- **Security** — every code-scanning alert is fixed: calls to Jellyfin, TMDB and share links validate what they receive, a request can no longer forge the logs, and no file path comes from a request anymore
- **Up-to-date dependencies** — Fastify, React Router, i18next and every library of the server and web client, with no known vulnerability
- The Jellyfin address entered in administration must be a plain address: credentials, parameters and fragment are refused

## [1.50.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Tout ce que le serveur gagne depuis la 1.43.0 (relevé du 30/11 : git log 088361928..dev) : la refonte de l'interface web, Watch Together, le hors ligne, des corrections. Rien sur les extensions ni sur les demandes de titres ; pas de connexion rapide (ce serveur ne l'a pas). -->
### FR
- **Une interface web refaite de bout en bout** — barre du haut, accueil et bannière, fiches, saisons et épisodes, bibliothèques et filtres, recherche, pages des personnes, Ma liste, Favoris, réglages, administration, assistant d'installation, connexion et « Qui regarde ? » : nouvelles polices, nouvelles icônes, un bouton Retour sur chaque page, et Octave aux mêmes couleurs
- **Thème clair plus lisible** — contrastes renforcés ; les fiches et la bannière ne se voilent plus de gris
- **Un lecteur web repensé** — commandes en capsules, menus des pistes et de la qualité plus clairs, et « Appliquer à cette série » l'emporte enfin sur le choix d'un épisode ou d'une saison ; un passage illisible de la vidéo relance la source au lieu de tourner sans fin
- **Watch Together** — un chat refait, aux messages regroupés ; depuis Sessions, l'administrateur écrit au groupe dans le chat de la salle et peut l'arrêter pour tous
- **Hors ligne** — « Garder hors ligne » et « Sur cet appareil » refaits : l'épisode qu'une série va lancer, un fichier encore en préparation sur le serveur ; l'avancement ne repart plus à zéro, une série vue ailleurs ne reprend plus à l'épisode 1
- Vu, favori et Ma liste changent dès le clic, partout ; marquer une saison entière répond
- Les aperçus des bandes-annonces ne repartent plus de zéro et ne démarrent plus sous un bouton
- Une page qui tarde à s'ouvrir le dit, par une barre fine en haut de l'écran

### EN
- **A web interface redone from end to end** — top bar, home and banner, title pages, seasons and episodes, libraries and filters, search, people pages, My List, Favorites, settings, administration, setup wizard, sign-in and "Who's watching?": new fonts, new icons, a Back button on every page, and Octave in the same colors
- **An easier-to-read light theme** — stronger contrast; title pages and the banner no longer turn grey
- **A rethought web player** — controls in capsules, clearer track and quality menus, and "Apply to this series" now wins over an episode or season choice; an unreadable part of the video reloads the source instead of spinning forever
- **Watch Together** — a redone chat with grouped messages; from Sessions, the administrator writes to the group in the room's chat and can stop it for everyone
- **Offline** — "Keep offline" and "On this device" redone: the episode a series will start, a file still being prepared on the server; progress no longer resets, a series watched elsewhere no longer restarts at episode 1
- Watched, favorite and My List change as soon as you click, everywhere; marking a whole season responds
- Trailer previews no longer restart from zero and no longer start under a button
- A page that is slow to open says so, with a thin bar at the top of the screen

## [1.43.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Lot « pg » (playlists géantes). Rien sur les extensions. -->
### FR
- **Octave : importez des playlists géantes** — plus de limite à 1 000 titres : une playlist Deezer, une liste ou un fichier CSV de plusieurs milliers de titres arrive en entier
- Chaque titre importé garde la pochette, l'album et la mention « explicite » de la playlist d'origine
- Une playlist importée de plusieurs milliers de titres s'ouvre aussitôt, et l'import la compare près de trois fois plus vite à votre bibliothèque

### EN
- **Octave: import huge playlists** — no more 1,000-song limit: a Deezer playlist, a list or a CSV file of several thousand songs comes in whole
- Each imported song keeps the cover, album and "explicit" tag of the original playlist
- An imported playlist of several thousand songs opens right away, and the import matches it against your library almost three times faster

## [1.42.1]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Lot « bat » : le serveur et le client web. -->
### FR
- **Octave consomme moins de batterie sur le téléphone** : le serveur ne sollicite plus un appareil qui lui parle déjà, et l'écoute en arrière-plan échange bien moins souvent avec lui
- Octave sur le web et le bureau : le lecteur travaille moins pendant l'écoute et plus du tout en pause

### EN
- **Octave uses less battery on your phone**: the server no longer pings a device that is already talking to it, and background listening exchanges with it far less often
- Octave on the web and desktop: the player does less work while listening, and none at all when paused

## [1.42.0]
<!-- Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Des recommandations qui suivent ce que vous regardez** : un film ou un épisode arrêté au générique compte comme vu, un visionnage partiel compte en partie, et ce que vous regardez pèse autant qu'un « J'aime » — plus besoin de tout noter pour être bien conseillé
- **Fini les faux refus** : un titre ouvert par erreur n'est plus pris pour un abandon, et une série entamée compte une seule fois
- **Une page « Pour vous » qui change** : chaque jour un nouveau tirage parmi ce qui vous correspond le mieux, et un titre montré plusieurs jours sans vous intéresser laisse sa place, puis revient plus tard
- **Plus de variété** : deux titres au plus d'un même réalisateur, acteur ou saga par rangée
- **Un pourcentage de correspondance plus honnête** tant que le serveur vous connaît peu, et une série regardée sans interruption suffit à personnaliser la page
- Les titres que vous avez déjà commencés ne sont plus recommandés (ils sont dans « Reprendre »)
- **Octave** : les applications disent tout de suite qu'un titre ne peut pas être lu, et pourquoi — il reste ajoutable à une playlist ou aux favoris ; l'ordre d'une playlist changé hors ligne est repris au retour d'Internet

### EN
- **Recommendations that follow what you watch**: a movie or episode stopped at the credits counts as watched, a partial viewing counts in part, and what you watch weighs as much as a "Like" — no need to rate everything to get good suggestions
- **No more false rejections**: a title opened by mistake is no longer taken as abandoned, and a started series counts only once
- **A "For you" page that changes**: a fresh daily pick among your best matches, and a title shown for several days without catching your interest makes room, then comes back later
- **More variety**: at most two titles from the same director, actor or saga per row
- **A more honest match percentage** while the server barely knows you, and a single binge-watched series is enough to personalize the page
- Titles you have already started are no longer recommended (they are in "Continue watching")
- **Octave**: apps show right away that a song can't be played, and why — it can still be added to a playlist or your favorites; a playlist order changed offline is picked up once back online

## [1.40.0]
<!-- Pas encore publié : la 1.40 est en aperçu restreint (serveur de développement privé, testeurs autorisés). Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). Rien sur les extensions ni sur leur source de musique. -->
### FR
- **Octave, le mode musique de Tentacle** : le serveur sert la musique de votre bibliothèque aux applications — albums, artistes, playlists, titres aimés, recherche —, et les applications de bureau, web et mobiles (iPhone, iPad, Android) l'ouvrent dans leur mode musique
- **Partage de playlist** : un lien que le destinataire importe sur son propre serveur Tentacle, ses titres retrouvés dans sa bibliothèque
- **La description d'un album** (crédits, licence) s'affiche sur sa page
- **Droits de la musique** : dans la fiche d'un utilisateur, une rubrique « Musique · Octave » rassemble l'accès aux bibliothèques de musique, la conversion du son et le nouveau droit « Accès à Octave », allumé d'office
- **Sessions en cours** : une écoute s'affiche avec sa pochette, son artiste et son album, et se met en pause ou s'arrête depuis l'administration
- **Accueil et « Pour vous »** : les images déjà vues ne clignotent plus au retour sur la page
- Octave et ses réglages n'apparaissent qu'avec un serveur 1.40 : un serveur d'avant garde exactement ce qu'il montrait

### EN
- **Octave, Tentacle's music mode**: the server serves your library's music to the apps — albums, artists, playlists, liked songs, search —, and the desktop, web and mobile apps (iPhone, iPad, Android) open it in their music mode
- **Playlist sharing**: a link the recipient imports on their own Tentacle server, its songs matched in their library
- **An album's description** (credits, license) shows on its page
- **Music permissions**: in a user's profile, a "Music · Octave" section gathers access to music libraries, audio conversion and the new "Octave access" permission, on by default
- **Now playing**: a listening session shows its cover, artist and album, and can be paused or stopped from the administration
- **Home and "For you"**: images you have already seen no longer flicker when you come back to the page
- Octave and its settings only appear with a 1.40 server: an older server keeps exactly what it showed

## [1.31.4]
<!-- Version de sécurité, aucune capacité nouvelle. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Mise à jour de sécurité, recommandée pour tous les serveurs**
- **Validation des requêtes** : la bibliothèque qui vérifie chaque requête reçue par le serveur passe à sa version corrigée ; une requête démesurée ne peut plus saturer sa mémoire
- Aucun autre changement : réglages, comptes et bibliothèques restent tels quels

### EN
- **Security update, recommended for every server**
- **Request validation**: the library that checks every request the server receives moves to its fixed version; an oversized request can no longer exhaust its memory
- No other change: settings, accounts and libraries stay as they are

## [1.31.3]
<!-- Version de sécurité, aucune capacité nouvelle. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Mise à jour de sécurité, recommandée pour tous les serveurs**
- **Node.js 24.22.1** pour Tentacle Server pour Windows : corrige les failles publiées le 21 octobre 2026 (décompression Brotli, vérification des certificats TLS, résolution DNS). L'image Docker l'avait déjà depuis la 1.31.2
- **Requêtes surdimensionnées** : le serveur refuse les listes démesurées au lieu de saturer sa mémoire, et le module réseau undici passe à sa version corrigée
- Aucun autre changement : réglages, comptes et bibliothèques restent tels quels

### EN
- **Security update, recommended for every server**
- **Node.js 24.22.1** for Tentacle Server for Windows: fixes the vulnerabilities published on October 21, 2026 (Brotli decompression, TLS certificate checks, DNS resolution). The Docker image already had it since 1.31.2
- **Oversized requests**: the server rejects oversized lists instead of exhausting its memory, and the undici network module moves to its fixed version
- No other change: settings, accounts and libraries stay as they are

## [1.31.2]
<!-- Version de sécurité, aucune capacité nouvelle. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Mise à jour de sécurité, recommandée pour tous les serveurs**
- **Appareils jumelés** : une TV ou un profil ne pouvait pas seulement regarder — certaines adresses lui ouvraient des réglages de Jellyfin réservés à l'administration. C'est fermé. Si votre serveur est joignable depuis Internet, renouvelez par précaution la clé d'API de Jellyfin utilisée par Tentacle (Jellyfin › Tableau de bord › Clés d'API, puis Administration › Services)
- **Profils de la Famille** : les limites d'un profil (enfant, invité) s'appliquent quelle que soit la façon d'écrire une adresse
- **Connexion et jumelage** : les plafonds d'essais valent aussi en IPv6 et pour l'attente d'un code de jumelage
- **Dépendances à jour** : Fastify, Prisma et les modules du serveur montent aux versions corrigées ; l'image ne contient plus aucune vulnérabilité connue corrigeable
- **Image Docker plus sûre** : bases épinglées, aucun script d'installation exécuté, image signée (cosign) avec sa liste de composants (SBOM)

### EN
- **Security update, recommended for every server**
- **Paired devices**: a TV or a profile could do more than watch — some addresses gave it access to Jellyfin settings reserved for administrators. This is closed. If your server is reachable from the Internet, renew the Jellyfin API key used by Tentacle as a precaution (Jellyfin › Dashboard › API Keys, then Administration › Services)
- **Family profiles**: a profile's limits (child, guest) now apply however an address is written
- **Sign-in and pairing**: attempt caps now also hold over IPv6 and while waiting for a pairing code
- **Up-to-date dependencies**: Fastify, Prisma and the server modules move to their fixed versions; the image no longer contains any known fixable vulnerability
- **Safer Docker image**: pinned base images, no install scripts run, image signed (cosign) with its component list (SBOM)

## [1.31.1]
<!-- Capacités 1.31.1 : watchTogether.deviceMembership, readyGate, typing ; family.mobileProfiles, family.webProfiles ; rights.live, offline.verdicts, account.abilities ; notifications.pushSync ; offline.serverPrepare. Un client d'avant n'en voit rien. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Watch Together pour le mobile** : l'app pour téléphone et tablette rejoint les séances du web et de l'ordinateur. Une séance appartient désormais à l'APPAREIL qui l'a rejointe, plus au compte : un autre appareil du même compte n'y entre plus, propose seulement « Rejoindre ici »
- **Aucun saut d'intro avant que toute la séance soit prête**, et des sauts rapides qui ne se perdent plus ; chat sans frein et « … est en train d'écrire »
- **« Qui regarde ? » sur le mobile et dans le navigateur**, comme sur l'ordinateur : profils de la famille, code PIN vérifié par le serveur. Dans le navigateur, le jeton du compte reste en réserve côté serveur pendant un profil
- **Les droits s'appliquent partout, tout de suite** : un droit changé dans l'administration ou la Famille s'annonce aux appareils du compte ; un titre gardé hors ligne puis retiré des droits ne se lit plus ; un compte désactivé ou hors de ses heures est coupé proprement
- **Notifications du téléphone synchronisées** : lue ou balayée sur un appareil, lue partout, pastille de l'icône à jour
- **Garder hors ligne va au bout, application quittée** : le serveur prépare le fichier lui-même et le téléphone le reprend là où il en était après une coupure
- **Administration › Famille** : ce que les comptes peuvent faire et « Qui regarde ? » à l'ouverture, plateforme par plateforme
- **Interface web** : Famille complète dans le navigateur, et sur téléphone ou tablette les mêmes réglages que l'app mobile

### EN
- **Watch Together for mobile**: the phone and tablet app joins web and computer sessions. A session now belongs to the DEVICE that joined it, no longer to the account: another device of the same account no longer enters it and only offers "Join here"
- **No intro skip before the whole session is ready**, and quick skips that are no longer lost; unthrottled chat and "… is typing"
- **"Who's watching?" on mobile and in the browser**, like on the computer: family profiles, PIN checked by the server. In the browser, the account token stays in reserve on the server while a profile is open
- **Rights apply everywhere, right away**: a right changed in administration or Family is announced to the account's devices; a title kept offline then removed from the rights no longer plays; a disabled account or one outside its hours is signed out cleanly
- **Phone notifications in sync**: read or swiped away on one device, read everywhere, app badge up to date
- **Keeping offline finishes even with the app closed**: the server prepares the file itself and the phone resumes where it left off after a drop
- **Administration › Family**: what accounts can do, and "Who's watching?" at launch, platform by platform
- **Web interface**: full Family in the browser, and on phone or tablet the same settings as the mobile app

## [1.31.0]
<!-- « Tendances actuelles » : capacité reco.trending (1.31.0) ; un client d'avant n'en voit rien. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **« Tendances actuelles » en tête de « Pour vous »** : ce qui se regarde le plus cette semaine, films et séries, sans tenir compte des goûts du compte. Allumée par défaut, elle se coupe dans les réglages des recommandations
- **Les bonnes bandes-annonces** : le serveur vise la bande-annonce officielle du titre exact, dans votre langue d'abord (VF, puis VOSTFR), la principale avant les suivantes, les teasers après. Plus jamais d'interview, de coulisses, d'extrait ni de vidéo d'un homonyme ; sans bande-annonce sûre, rien
- **Interface web, une fiche qui arrive d’un seul geste** : décor, affiche, logo, textes et bouton « Bande-annonce » ensemble, sans image qui surgit après l'ouverture, même sur une connexion lente

### EN
- **“Trending now” at the top of “For you”**: what everyone is watching this week, movies and shows, regardless of the account's tastes. On by default, it can be turned off in the recommendation settings
- **The right trailers**: the server aims for the official trailer of the exact title, in your language first (dubbed, then subtitled), the main one before the next, teasers after. No more interviews, behind-the-scenes, clips or videos of a same-name title; without a reliable trailer, nothing is shown
- **Web interface, a detail page that arrives in one motion**: backdrop, poster, logo, text and the “Trailer” button together, with no image popping in after it opens, even on a slow connection

## [1.30.0]
<!-- Aperçus et « Qui regarde ? » : capacités trailers.preview et family.desktopProfiles (1.30.0) ; un client d'avant n'en voit rien. Ce bloc est aussi le texte de Tentacle Server pour Windows (Microsoft Store, 1 500 caractères par langue). -->
### FR
- **Aperçus de bande-annonce au survol** : sur le web et dans l'application de bureau 1.30.0, laissez le pointeur sur une affiche, sa bande-annonce démarre dans une mini-carte, avec le son. Le serveur la choisit dans votre langue, la vérifie et la diffuse lui-même ; sans bande-annonce lisible, rien ne s'affiche
- **Les aperçus ménagent YouTube** : balayer une rangée ne demande rien, un titre déjà vu ne coûte plus d'extraction, et ils se suspendent d'eux-mêmes si YouTube demande une vérification — les bandes-annonces des téléviseurs passent toujours avant
- **Des aperçus plus légers** : la vidéo part à la taille de la mini-carte (720p au plus) et chaque morceau ne se télécharge qu'une fois
- **« Qui regarde ? » dans l'application de bureau 1.30.0** : chacun ouvre son profil, derrière son code PIN s'il en a un, et « Changer de profil », en tête d'un menu de l'avatar simplifié, y ramène à tout moment ; proposé à l'ouverture par défaut, réglé par chaque ordinateur. L'administration le coupe ou le règle, ordinateurs et téléviseurs à part. Un profil ouvert sur un ordinateur regarde ; seule la Famille s'y gère, par le propriétaire ou un membre, depuis son propre profil — ordinateur ou téléviseur —, derrière son code PIN et avec ses droits
- **Famille et lecture** : le code PIN proposé en rejoignant une famille, puis recommandé tant qu'il manque ; « Vous regardez encore ? » met en pause une lecture laissée sans geste, réglable pour tout le compte
- **Bandes-annonces relayées** : le serveur ne compresse plus une seconde fois la vidéo qu'il relaie — moins de calcul pour rien — et son journal ne compte plus comme une erreur un lecteur qui s'en va
- **Photos de profil** : 36 personnages à choisir dans le client web, et une photo pour chaque invité de la Famille
- **Interface web** : « Vider le cache et réinitialiser » dit ce qu'il efface vraiment — les réglages de l'appareil, les recherches récentes et le cache, jamais la session
- **Des notifications qui mènent au bon endroit** : un clic ouvre la fiche du titre ou la page exacte d'une extension, et chacune dit l'état de ce dont elle parle
- **Droits et contrôle parental** : tous les droits Jellyfin d'un compte se règlent dans l'administration, et chaque invité de la Famille a son contrôle parental, jamais au-delà de son créateur
- **Analyse audio retirée** : la détection des passages par l'écoute disparaît de l'administration et de l'installation. Intro Skipper, SkipMe.db et TheIntroDB restent, et l'analyse automatique d'Intro Skipper reste coupée, sans rien à faire de votre côté
- **Le contrôle parental de Jellyfin tient partout** : un titre interdit à un compte (note, étiquettes, bibliothèques, plages horaires) ne lui parvient par aucun chemin — recherche, recommandations, notifications, Watch Together, téléviseurs, lecture ; les titres hors bibliothèque suivent leur classification
- **« Pour vous » mieux ordonné** : chaque rangée s'ouvre sur le titre le plus recommandé, et l'ordre suit le pourcentage affiché
- **Le bandeau principal peut montrer vos meilleures recommandations**, en films ou en séries
- **Sans clé TMDB, les recommandations sont désactivées** : « Pour vous » le dit simplement, et mène l'administrateur droit au champ de la clé

### EN
- **Trailer previews on hover**: on the web and in desktop app 1.30.0, rest the pointer on a poster and its trailer starts in a mini card, with sound. The server picks it in your language, checks it and streams it itself; with no playable trailer, nothing shows
- **Previews go easy on YouTube**: sweeping across a row asks for nothing, a title already seen costs no new extraction, and they pause by themselves when YouTube asks for verification — the TVs' trailers always come first
- **Lighter previews**: the video starts at the mini card's size (720p at most) and each chunk downloads only once
- **“Who's watching?” in desktop app 1.30.0**: everyone opens their own profile, behind their PIN if they have one, and “Switch profile”, at the top of a simpler avatar menu, brings it back at any time; shown at startup by default, set by each computer. Administrators can turn it off or set it, computers and TVs apart. A profile opened on a computer only watches; only the Family can be managed there, by the owner or a member, from their own profile — computer or TV —, behind their PIN and with their rights
- **Family and playback**: the PIN suggested when joining a family, then recommended while it's missing; “Are you still watching?” pauses playback left without a gesture, adjustable for the whole account
- **Relayed trailers**: the server no longer compresses the video it relays a second time — less work for nothing — and its log no longer counts a player that leaves as an error
- **Profile pictures**: 36 characters to pick from in the web client, and a picture for every Family guest
- **Web interface**: “Clear cache and reset” now says what it really clears — this device's settings, recent searches and the cache, never the session
- **Notifications that take you to the right place**: a click opens the title's page or the exact page of an extension, and each one shows the state of what it is about
- **Rights and parental controls**: all of an account's Jellyfin rights are set from the admin, and every Family guest gets parental controls, never beyond their creator
- **Audio analysis removed**: listening-based segment detection is gone from the admin and the setup. Intro Skipper, SkipMe.db and TheIntroDB stay, and Intro Skipper's automatic analysis stays off — nothing to do on your side
- **Jellyfin's parental controls hold everywhere**: a title an account may not see (rating, tags, libraries, access hours) reaches it by no path — search, recommendations, notifications, Watch Together, TVs, playback; titles outside the library follow their rating
- **Better-ordered “For you”**: every row opens with the most recommended title, and the order follows the match shown
- **The main banner can show your best recommendations**, movies or shows
- **Without a TMDB key, recommendations are off**: “For you” says so plainly, and takes the administrator straight to the key field

## [1.27.1]
### FR
- **« Pour vous » refaite** : « À la une ce soir » met en avant le titre qui vous correspond le mieux, chaque titre dit pourquoi il vous est proposé, et de nouvelles rangées arrivent — « Films pour vous », les acteurs et les réalisateurs que vous aimez
- **Des recommandations qui suivent VOTRE goût** : elles ne reprennent plus les goûts des autres comptes du serveur, chaque « Ne plus me proposer » apprend ce que vous évitez (une saga, un format, une époque), et les grands classiques que vous avez déjà vus ne reviennent plus
- **Une page qui reste en place** : elle ne se régénère plus sous vos yeux, et un titre que vous venez de juger ne quitte la rangée qu'une fois la carte lâchée
- **« Vu » sur une série entière** : une série se marque vue d'un seul geste
- **Correctifs** : « Vos acteurs » ne propose plus de personnes issues de contenus pour adultes, et la migration d'une base MySQL vers SQLite aboutit

### EN
- **“For you” redesigned**: “Tonight's pick” highlights the title that suits you best, every title says why it is suggested, and new rows arrive — “Movies for you”, the actors and directors you love
- **Recommendations that follow YOUR taste**: they no longer borrow the tastes of other accounts on the server, every “Not for me” teaches what you avoid (a saga, a format, an era), and the big classics you have already seen stop coming back
- **A page that stays put**: it no longer regenerates before your eyes, and a title you just judged only leaves its row once you let go of the card
- **“Watched” for a whole series**: mark an entire series as watched in one gesture
- **Fixes**: “Your actors” no longer suggests people from adult content, and migrating a MySQL database to SQLite now completes

## [1.27.0]
### FR
- **Tentacle Server pour Windows** : le serveur de cette version est aussi celui de la nouvelle application du Microsoft Store, qui l'installe sur un PC sans Docker
- **Assistant d'installation repensé** : il occupe toute la page, une étape par écran, avec moins de défilement ; sous Windows, il propose d'installer Jellyfin et suit son installation jusqu'au démarrage
- **Un titre sans images ni résumé s'ouvre normalement** : sa fiche ne reste plus vide, une affiche de remplacement s'affiche et la lecture est possible tout de suite
- **« Réanalyser maintenant »** : un message explique que les métadonnées viennent de Jellyfin, et l'administrateur peut relancer une vraie analyse du titre ou des bibliothèques ; la fiche se met à jour seule
- **Quitter une vidéo l'arrête vraiment** : le son et l'image ne continuent plus en fond sur la fiche, et le bouton « Lecture » répond à tous les coups
- Une série dont les épisodes n'ont pas de numéro de saison garde son bouton « Lecture »

### EN
- **Tentacle Server for Windows**: this server release is also the one inside the new Microsoft Store app, which installs it on a PC without Docker
- **Redesigned setup wizard**: it fills the whole page, one step per screen, with less scrolling; on Windows, it offers to install Jellyfin and follows its installation until it starts
- **A title without images or overview opens normally**: its page no longer stays blank, a placeholder poster shows and playback works right away
- **“Rescan now”**: a message explains that metadata comes from Jellyfin, and the administrator can run a real scan of the title or the libraries; the page updates by itself
- **Leaving a video really stops it**: sound and picture no longer keep playing behind the details page, and the “Play” button always responds
- A series whose episodes have no season number keeps its “Play” button

## [1.26.0]
### FR
- **Bandes-annonces sur Apple TV et Android TV : qualité et sous-titres.** Le serveur propose désormais chaque définition de la bande-annonce (de 360p à 1080p) et ses sous-titres, relayés comme la vidéo : les téléviseurs à jour (TV 1.10.2) les offrent dans leur nouveau lecteur simplifié. Les sous-titres sont ceux de YouTube : la piste posée par la chaîne, sinon la transcription automatique de la langue d'origine — jamais une traduction automatique, que YouTube refuse à un serveur
- Une TV d'avant ne voit rien changer ; une TV à jour face à un serveur plus ancien garde avancer, reculer et pause, sans qualité ni sous-titres

### EN
- **Trailers on Apple TV and Android TV: quality and subtitles.** The server now offers every resolution of a trailer (360p to 1080p) and its subtitles, relayed like the video: up-to-date TVs (TV 1.10.2) offer them in their new simplified player. Subtitles are YouTube's: the track set by the channel, otherwise the automatic transcript in the original language — never an automatic translation, which YouTube refuses to servers
- An older TV sees no change; an up-to-date TV on an older server keeps forward, back and pause, without quality or subtitles

## [1.25.1]
### FR
- **Bandes-annonces de l'application de bureau** : sur un serveur dont l'interface web est coupée (`TENTACLE_WEB_UI=off`), une bande-annonce s'ouvrait sur une page blanche. Elle se lit de nouveau : la page qui relaie le lecteur YouTube aux applications reste servie, interface web coupée ou non
- **Invitations, interface web coupée** : le lien d'invitation menait à une page introuvable. Il ouvre désormais une petite page d'inscription du serveur, en français ou en anglais : l'invité y crée son compte, puis se connecte depuis les applications, avec l'adresse du serveur qu'elle lui donne
- **Inscription** : un nom d'utilisateur déjà pris, ou refusé par Jellyfin, est dit comme tel au lieu d'une erreur du serveur ; les espaces au début ou à la fin du nom sont retirés
- **Sécurité** : si Jellyfin ne prend pas le mot de passe d'un nouveau compte, le compte est retiré au lieu de rester ouvert sans mot de passe
- **Navigation** : les pages se quittent en fondu au lieu de disparaître d'un coup
- **Accueil** : « Vu » se coche dès le clic sur une carte, qui ne quitte sa rangée qu'une fois la souris partie
- **Podman sans root** : un Jellyfin sur la même machine se joint de nouveau par `http://host.docker.internal:8096` (l'assistant refusait l'adresse que Podman donne à ce nom) et la découverte le trouve. L'assistant y demande désormais toujours son code : le relais de ports de Podman cache l'adresse du navigateur, et laissait passer Internet pour le réseau local

### EN
- **Trailers in the desktop app**: on a server whose web interface is turned off (`TENTACLE_WEB_UI=off`), a trailer opened on a blank page. It plays again: the page that relays the YouTube player to the apps stays served, web interface on or off
- **Invitations, web interface turned off**: the invitation link led to a "not found" page. It now opens a small sign-up page of the server, in English or French: the guest creates their account there, then signs in from the apps, with the server address the page gives them
- **Sign-up**: a username that is already taken, or refused by Jellyfin, is said as such instead of a server error; spaces at the start or end of the name are removed
- **Security**: if Jellyfin does not take the password of a new account, the account is removed instead of staying open without a password
- **Navigation**: pages now fade out instead of vanishing at once
- **Home**: “Watched” checks the moment you click it on a card, which only leaves its row once your mouse moves away
- **Rootless Podman**: a Jellyfin on the same machine is reachable again at `http://host.docker.internal:8096` (the wizard refused the address Podman gives that name) and discovery finds it. The wizard now always asks for its code there: Podman's port forwarder hides the browser's address, and let the Internet pass for the home network

## [1.25.0]
### FR
- **Plus aucune base de données à installer** : Tentacle garde toutes ses données dans un seul fichier SQLite, `data/tentacle.db`, dans son volume de données. Un conteneur de moins, et une sauvegarde, c'est copier un fichier
- **Deux piles Docker** : `tentacle-full` (Tentacle et Jellyfin) et `tentacle-only` (Tentacle seul), sans base ni mot de passe. L'ancienne pile `tentacle-db` et les `docker-compose.yml` de la racine du dépôt sont retirés : votre copie continue de marcher
- **Migration automatique depuis MariaDB ou MySQL** : au premier démarrage, Tentacle recopie l'ancienne base en lecture seule — elle n'est jamais modifiée — et vérifie tout (lignes, sommes de contrôle, relecture) avant de basculer. Pendant ces quelques secondes, les applications à jour affichent « Migration de la base de données en cours » avec l'avancement ; les autres voient seulement le serveur redémarrer. Le cache des fiches TMDB suit en fond, sans un appel à TMDB
- **Mettez à jour l'image sans toucher à votre fichier compose** : le tableau de bord dit ensuite « MariaDB n'est plus nécessaire », avec la marche à suivre pour votre installation, ligne par ligne
- **Si la migration n'aboutit pas**, rien n'est basculé et l'ancienne base reste intacte : un écran sobre dit pourquoi, Tentacle réessaie seul, et `tentacle db migrate` relance tout de suite avec un rapport lisible. Revenir à l'image 1.24 marche toujours ; si l'ancienne base a changé entre-temps, le tableau de bord le dit et propose « Migrer à nouveau »
- **Une base retirée trop tôt n'est jamais remplacée par une base vide** : Tentacle garde l'assistant fermé et attend qu'on la lui rende, le temps de la migration
- Les extensions migrent leurs données avec le reste ; une extension pas encore prête pour SQLite reste arrêtée, avec un message clair, jusqu'à sa mise à jour
- `tentacle db query` lit la base en lecture seule, depuis la console du conteneur
- **Interface web coupée** (`TENTACLE_WEB_UI=off`) : une page refusée affiche la vraie page « introuvable » du navigateur, au lieu d'un texte « Not found » brut

### EN
- **No database to install any more**: Tentacle keeps all its data in a single SQLite file, `data/tentacle.db`, in its data volume. One container less, and a backup is a file copy
- **Two Docker stacks**: `tentacle-full` (Tentacle and Jellyfin) and `tentacle-only` (Tentacle alone), with no database and no password. The old `tentacle-db` stack and the `docker-compose.yml` files at the repository root are gone: your copy keeps working
- **Automatic migration from MariaDB or MySQL**: on its first start, Tentacle copies the old database read-only — it is never modified — and checks everything (rows, checksums, a read-back) before switching. During those few seconds, up-to-date apps show "Database migration in progress" with the progress; older ones only see the server restarting. The TMDB title cache follows in the background, without a single call to TMDB
- **Update the image without touching your compose file**: the dashboard then says "MariaDB is no longer needed", with the steps for your installation, line by line
- **If the migration does not complete**, nothing is switched and the old database stays intact: a plain screen says why, Tentacle retries by itself, and `tentacle db migrate` retries at once with a readable report. Going back to the 1.24 image always works; if the old database changed meanwhile, the dashboard says so and offers "Migrate again"
- **A database removed too early is never replaced by an empty one**: Tentacle keeps the setup wizard closed and waits for it to come back, for the migration
- Extensions migrate their data with the rest; an extension not ready for SQLite yet stays stopped, with a clear message, until it is updated
- `tentacle db query` reads the database read-only, from the container's console
- **Web interface turned off** (`TENTACLE_WEB_UI=off`): a refused page shows the browser's own "not found" page, instead of a raw "Not found" text

## [1.24.0]
### FR
- **Nouvel assistant d'installation** : une question par écran. Depuis votre réseau local, il s'ouvre sans code ; le code à usage unique, lu dans le journal du conteneur, n'est plus exigé qu'ailleurs. La langue des métadonnées se choisit avec le compte
- **Choisir son Jellyfin** : l'assistant liste tous les Jellyfin trouvés (neufs ou déjà configurés : nom, adresse, port, version) et ne saute jamais ce choix, même quand une installation précédente en avait retenu un. Il n'en coche aucun à votre place : celui qu'il conseille porte un badge. Les applications reçoivent la bonne adresse de Jellyfin pour la lecture directe, modifiable avant la fin
- **Un parcours par Jellyfin, tenu par le serveur** : avec un Jellyfin NEUF, vous créez son compte administrateur puis de vraies bibliothèques Jellyfin ; avec un Jellyfin DÉJÀ configuré, l'assistant vous connecte à son compte existant et propose des réglages conseillés, tous facultatifs (seul ce que vous cochez est appliqué) — il ne crée ni compte ni bibliothèque, et le serveur s'y refuse. Le retour en arrière ne mène qu'aux étapes du parcours en cours, le Jellyfin choisi reste rappelé en tête de chaque écran, et le numéro d'étape est juste. L'assistant se mène dans un navigateur : les applications de bureau d'avant 1.27.0 ne le peuvent plus
- **Le tableau de bord conseille l'encodage HEVC** aux serveurs équipés d'un encodeur matériel
- **Trois piles Docker prêtes à copier** : complète (Tentacle, base et Jellyfin), avec base, ou Tentacle seul. Aucun mot de passe écrit en clair, jamais le socket Docker ; une image plus légère, qui tourne sans droits root et surveille sa propre santé
- **Accès à distance** : une section d'administration claire — l'état en un coup d'œil, puis vos adresses, reprises telles quelles (lien public, adresses de Jellyfin, lecture directe), désormais réglées là plutôt que dans Services. Tentacle inscrit lui-même ses adresses dans les hôtes CORS de Jellyfin : plus d'erreur CORS à régler à la main. Mandataire (Jellyfin sous un chemin comme /jellyfin compris), ports et guides des box, repliés dans « En savoir plus »
- **Le serveur dit ce qu'il sait faire** : les applications n'affichent que les fonctions qu'il propose. Face à un serveur plus ancien, une nouveauté qui exige un serveur récent reste cachée au lieu d'échouer, et l'administrateur est invité à mettre à jour
- **Détection des passages** (intro, résumé, générique) : l'assistant installe et règle Intro Skipper, TheIntroDB et SkipMe.db dans Jellyfin, redémarrage compris. Sur un serveur déjà installé : « Installer / réparer la détection des passages », dans Services ; le tableau de bord le recommande s'il manque un greffon
- **L'analyse audio des passages est désactivée par défaut**, y compris sur les serveurs existants (une seule fois) ; elle se rallume dans Services
- **Panne de Jellyfin** : le serveur suit son état et le dit aux lecteurs. Le tableau de bord dit « Jellyfin redémarre » plutôt qu'une erreur, et au retour de Jellyfin, une fois vraiment prêt, les lectures en cours lui sont redites aussitôt, position comprise
- **Lecteur web** : pendant un redémarrage de Jellyfin, la lecture continue sur ce qui est déjà chargé, sans rechargement à son retour ; le message est temporaire, avec un compte à rebours, et l'écran « serveur injoignable » ne recouvre plus la vidéo
- **Lecteur web, qualité réduite plus fidèle** : le son d'origine est gardé, le Dolby Vision et le HDR restent intacts quand seul le conteneur change, la vidéo passe en HEVC quand Jellyfin l'autorise, et le chargement s'affiche dès le choix d'une qualité
- **L'épisode suivant** revérifie la connexion et revient en lecture directe quand elle le permet ; il ne reprend plus la piste audio ni la position du précédent, et la piste choisie ne revient plus à celle par défaut en cours de lecture
- **Sessions du tableau de bord** : « direct » quand rien n'est converti, « En analyse » tant qu'une conversion n'est pas décrite, la limite de débit de l'appareil indiquée, et l'épisode suivant n'est plus étiqueté « Transcodage » à tort
- **Jumelage** : le code d'une TV saisi en entier lance le jumelage ; déjumeler une TV ne peut plus échouer, et elle quitte aussitôt la liste
- **Sécurité** : seules les adresses transmises par un mandataire voisin sont crues, les jetons sont masqués dans les journaux, et l'assistant se ferme pour de bon une fois l'installation finie
- **Accueil** : une carte marquée vue, ou retirée de Ma liste ou des favoris, reste en place tant que le pointeur est sur sa rangée ; « Afficher le synopsis » d'Affiner répond de nouveau au clic
- La rangée des titres entamés s'appelle désormais « Là où vous en étiez »
- La version minimale exigée des clients reste 1.23.0
- **Un favori, « vu » ou Ma liste coché depuis une carte de l'accueil ne se décoche plus tout seul** un instant après
- **La grande bannière de l'accueil ne reste plus noire** quand le titre choisi pour elle a disparu de Jellyfin : elle montre vos reprises ou la sélection du serveur. Un titre sans image de fond en reçoit une autre du même film ou de la même série — sur TMDB si la clé est configurée, sinon parmi les images de Jellyfin — avant l'affiche
- **Quand le serveur ne répond pas**, l'écran dit le vrai cas : pas de réseau, serveur Tentacle hors ligne, ou Jellyfin injoignable — plus de « ce n'est pas votre faute »
- **Les nouveaux films et épisodes apparaissent dans « Derniers ajouts » en quelques secondes**, sur tous les écrans, sans changer de page ; un titre ajouté se trouve aussitôt par la recherche ; nouveau réglage conseillé « Annoncer les ajouts en 5 s » ; page Services plus lisible, le détail sur demande
- Tentacle TV passe sous licence AGPL-3.0 ; la page Crédits donne chaque composant et le texte complet de sa licence
- Une TV n'apparaît dans Appareils qu'une fois réellement jumelée : un code faux ou une TV qui ne récupère jamais son jeton n'ajoutent rien

### EN
- **New setup wizard**: one question per screen. From your home network it opens without a code; the one-time code, read in the container log, is only asked from elsewhere. The metadata language is chosen with the account
- **Pick your Jellyfin**: the wizard lists every Jellyfin server it finds (new or already set up: name, address, port, version) and never skips this choice, even when an earlier setup had kept one. It picks none for you: the one it recommends has a badge. Apps get the right Jellyfin address for direct play, editable before finishing
- **One path per Jellyfin, enforced by the server**: with a NEW Jellyfin, you create its administrator account, then real Jellyfin libraries; with an already set up Jellyfin, the wizard signs you in with its existing account and offers recommended settings, all optional (only what you tick is applied) — it creates no account and no library, and the server refuses to. Going back only leads to the steps of the current path, the chosen Jellyfin stays shown at the top of each screen, and the step number is right. Run the wizard in a browser: desktop apps older than 1.27.0 can no longer drive it
- **The dashboard recommends HEVC encoding** on servers with a hardware encoder
- **Three ready-to-copy Docker stacks**: full (Tentacle, database and Jellyfin), with database, or Tentacle only. No password written in plain text, never the Docker socket; a lighter image that runs without root and checks its own health
- **Remote access**: a clear admin section — the state at a glance, then your addresses, kept as they were (public link, Jellyfin addresses, direct play), now set there instead of in Services. Tentacle adds its own addresses to Jellyfin's CORS hosts: no more CORS errors to fix by hand. Reverse proxy (Jellyfin under a path such as /jellyfin included), ports and router guides, folded under "Learn more"
- **The server says what it can do**: apps only show the features it offers. With an older server, a new feature that needs a recent server stays hidden instead of failing, and the administrator is invited to update
- **Skip detection** (intro, recap, credits): the wizard installs and configures Intro Skipper, TheIntroDB and SkipMe.db in Jellyfin, restart included. On an existing server: "Install / repair skip detection" in Services; the dashboard recommends it when a plugin is missing
- **Audio analysis for skip detection is now off by default**, including on existing servers (once); turn it back on in Services
- **Jellyfin outage**: the server tracks its state and tells the players. The dashboard says "Jellyfin is restarting" instead of an error, and when Jellyfin is truly back, ongoing playbacks are reported to it again right away, position included
- **Web player**: while Jellyfin restarts, playback continues from what is already loaded, with no reload when it comes back; the message is temporary, with a countdown, and the "server unreachable" screen no longer covers the video
- **Web player, more faithful reduced quality**: original audio is kept, Dolby Vision and HDR stay intact when only the container changes, video switches to HEVC when Jellyfin allows it, and loading shows as soon as you pick a quality
- **The next episode** re-checks the connection and returns to direct play when it allows; it no longer inherits the previous episode's audio track or position, and your chosen track no longer switches back to the default during playback
- **Dashboard sessions**: "direct" when nothing is converted, "Analysing" while a conversion is not yet described, the device's bitrate limit shown, and the next episode no longer mislabeled "Transcoding"
- **Pairing**: typing a TV's full code starts pairing; unpairing a TV can no longer fail, and it leaves the list right away
- **Security**: forwarded addresses are trusted only from neighboring proxies, tokens are masked in logs, and the wizard closes for good once setup is done
- **Home**: a card you mark as watched, or remove from My List or Favorites, stays put while the pointer is on its row; Refine's "Show synopsis" responds to clicks again
- The in-progress row is now called "Where you left off"
- The minimum server version required by clients stays 1.23.0
- **Marking a title as favourite, watched or in My List from a home card no longer undoes itself** a moment later
- **The large home banner no longer stays black** when the title picked for it is gone from Jellyfin: it shows your titles to resume or the server's picks. A title with no background image gets another one of the same movie or series — from TMDB when a key is set, otherwise among Jellyfin's images — before the poster
- **When the server doesn't answer**, the screen tells the actual case: no network, Tentacle server offline, or Jellyfin unreachable
- **New movies and episodes show up in "Recently added" within seconds**, on every screen, without changing page; a newly added title is searchable right away; new recommended setting "Announce additions within 5 s"; clearer Services page, details on demand
- Tentacle TV is now licensed under the AGPL-3.0; the Credits page lists every component and the full text of its license
- A TV only appears under Devices once it is really paired — a wrong code or a TV that never picks up its token adds nothing

## [1.23.0]
### FR
- **Famille** : une famille partagée par tous ses membres — jusqu'à six profils, dont trois invités créés par le serveur, sur l'Apple TV de chacun ; des invitations entre comptes du serveur (push, cloche et affiche au lancement), un code PIN facultatif par profil. Le propriétaire invite et retire, et décide qui peut ajouter des invités ; un invité peut, s'il y est autorisé, demander des films à son propre nom — tout se décide sur le serveur, en HTTP comme en HTTPS
- **La Famille sur le web** : créez votre famille, invitez des comptes du serveur, tous listés, ou ajoutez des profils invités, chacun avec son code PIN ; une invitation s'affiche à l'ouverture et en direct, et se garde dans la cloche. Interrupteurs « Familles » et « Profils invités » dans Administration › Utilisateurs
- **Les profils invités n'apparaissent dans aucune liste** — seulement dans les sessions en cours, étiquetés « Invité · famille de … »
- **Sécurité** : les téléviseurs jumelés ne peuvent plus modifier la bibliothèque, seulement leurs propres données de lecture
- **Qualité réduite** : le lecteur web dit pourquoi (réseau mesuré, limite Internet fixée sur Jellyfin, ou vidéo convertie par le serveur), et la raison se relit dans le menu Qualité
- **Sauter pendant une vidéo convertie** : un chargement visible dès l'appui, et plusieurs sauts rapides ne relancent la conversion qu'une fois
- Quick Connect réactivé sur Jellyfin est reconnu en une vingtaine de secondes, au lieu de dix minutes
- La version minimale exigée des clients passe à 1.23.0

### EN
- **Family**: one family shared by all its members — up to six profiles, including three server-created guests, on everyone's Apple TV; invitations between server accounts (push, notification bell and a card at launch), an optional PIN per profile. The owner invites and removes, and decides who may add guests; a guest can, if allowed, request titles in their own name — all enforced by the server, over HTTP as over HTTPS
- **Family on the web**: create your family, invite server accounts, all listed, or add guest profiles, each with its own PIN; an invitation shows up at launch and in real time, and stays in the notification bell. "Families" and "Guest profiles" switches in Administration › Users
- **Guest profiles never appear in any list** — only in active sessions, labeled "Guest · …'s family"
- **Security**: paired TVs can no longer change the library, only their own playback data
- **Quality lowered**: the web player now says why (measured network, an Internet limit set on Jellyfin, or video converted by the server), and the reason stays in the Quality menu
- **Skipping in converted video**: loading shows right away, and several quick skips restart the conversion only once
- Quick Connect turned back on in Jellyfin is now noticed within about twenty seconds, instead of ten minutes
- The minimum server version required by clients is now 1.23.0

## [1.22.3]
### FR
- **Plus d'image en blocs dans les scènes d'action quand la qualité baisse** (lecteur web) : une qualité réduite, choisie ou automatique, garde désormais une définition que son débit peut tenir — 1080p, 720p, 540p ou 360p. Avant, un « 1080p » pouvait sortir en 540p, ou en 720p à 1,2 Mb/s, et partir en blocs dès que l'image bougeait. Au banc, les pires images d'une scène d'action passent d'un VMAF de 21 à 59, sans perte au calme
- **La limite de débit Internet de Jellyfin ne pixellise plus l'action** : quand elle plafonne une lecture à distance, le lecteur web choisit lui aussi une définition qui tient dans la limite, au lieu d'un 1080p affamé
- **Notifications Android en bandeau** : le serveur les envoie en priorité haute, sans canal nommé — elles s'affichent en haut de l'écran sur toutes les versions de l'app, anciennes comprises
- **Un tableau de bord qui dit l'essentiel** : en tête, « Tout fonctionne » ou « 1 point à régler · 3 recommandations » ; ce qui est cassé d'abord, puis les recommandations (HTTPS, clé TMDB, réglages Jellyfin, lecture directe), chacune masquable pour votre compte et retrouvable sous « N masquées ». Quand Jellyfin est injoignable, une seule entrée le dit, au lieu d'une pile d'avertissements ; la liste complète des réglages Jellyfin conseillés passe dans Services
- **La carte « Serveur Tentacle »** montre la version en service, la dernière publiée et ses nouveautés, dit si la mise à jour est conseillée ou obligatoire, donne la commande Docker à copier, et voit d'elle-même le serveur revenu à jour
- **Les sessions disent pourquoi elles transcodent** : lecture directe, remux ou transcodage, la raison en clair (conteneur, codec, sous-titres incrustés, limite de débit…), ce qui change (HEVC → H.264, HDR → SDR, 1080p → 720p) et l'encodeur. Un épisode s'affiche « Série — S1 E1 · Titre »
- **Les messages envoyés aux sessions** restent visibles quand la vidéo est en plein écran (lecteur web), et un message sans titre n'affiche plus « Message from Server »
- **Le lecteur web et les pages disent pourquoi ils échouent**, et quoi faire — Réessayer, Qualité réduite, Autre version —, les détails techniques repliés
- **Les avertissements d'administration** (clé d'administration Jellyfin, serveur à mettre à jour, clé TMDB) : un seul à la fois, qui s'efface seul après quelques secondes et se masque pour de bon depuis le compte — « jusqu'à la prochaine mise à jour obligatoire » pour celui du serveur. Ils se taisent sur le tableau de bord, qui les montre déjà
- **Le bouton principal des bannières** prend le dégradé violet → rose de Tentacle
- **Plus de mention légale au premier lancement** : l'application s'ouvre directement sur l'adresse du serveur
- La version minimale exigée des clients passe à 1.22.3

### EN
- **No more blocky picture in action scenes when quality drops** (web player): a reduced quality, chosen or automatic, now keeps a resolution its bitrate can hold — 1080p, 720p, 540p or 360p. Before, a "1080p" could come out as 540p, or 720p at 1.2 Mb/s, and break into blocks as soon as the picture moved. On the bench, the worst frames of an action scene go from a VMAF of 21 to 59, with no loss in calm scenes
- **Jellyfin's internet bitrate limit no longer pixelates action**: when it caps a remote playback, the web player also picks a resolution that fits the limit, instead of a starved 1080p
- **Android notifications as banners**: the server sends them with high priority, without a named channel — they show at the top of the screen on every version of the app, older ones included
- **A dashboard that says what matters**: "Everything works" or "1 thing to fix · 3 recommendations" at the top; what's broken first, then recommendations (HTTPS, TMDB key, Jellyfin settings, direct play), each hideable for your account and found again under "N hidden". When Jellyfin can't be reached, a single entry says so instead of a pile of warnings; the full list of recommended Jellyfin settings moves to Services
- **The "Tentacle server" card** shows the running version, the latest release and what's new, says whether updating is recommended or required, gives the Docker command to copy, and notices by itself when the server is back up to date
- **Sessions say why they transcode**: direct play, remux or transcode, the reason in plain words (container, codec, burned-in subtitles, bitrate limit…), what changes (HEVC → H.264, HDR → SDR, 1080p → 720p) and the encoder. An episode reads "Series — S1 E1 · Title"
- **Messages sent to sessions** stay visible when the video is full screen (web player), and an untitled message no longer shows "Message from Server"
- **The web player and pages say why they fail**, and what to do — Retry, Lower quality, Other version — with technical details folded away
- **Admin warnings** (Jellyfin admin key, server to update, TMDB key): one at a time, fading on its own after a few seconds and hideable for good from the account — "until the next required update" for the server one. They stay quiet on the dashboard, which already shows them
- **The main banner button** takes Tentacle's purple → pink gradient
- **No more legal notice at first launch**: the app opens straight on the server address
- The minimum required client version moves to 1.22.3

## [1.22.2]
### FR
- **Les bandes-annonces de l'Apple TV passent par le serveur** : elles échouaient presque toujours (2 lectures sur 20 au banc), car le serveur demandait à YouTube un flux où image et son sont mêlés, qu'il ne sert presque plus, et le repli se coupait après un mégaoctet. Il choisit désormais le flux HLS que YouTube destine à visionOS (H.264 jusqu'en 1080p) et le relaie lui-même. Avec l'Apple TV 1.10.0, qui la prépare dès l'ouverture de la fiche : 32 lectures sur 32 au banc, la première image en 0,3 s en médiane. Les Apple TV déjà installées lisent le relais sans mise à jour
- **Une extraction plus rapide, qui tient son temps** : yt-dlp reste chargé entre deux bandes-annonces (1 à 1,5 s par extraction au lieu de 2,3 à 3,2 s), toutes les tentatives tiennent en 40 s même sur une machine saturée, et un délai dépassé n'empêche plus la tentative suivante
- **Le relais ne prive plus le téléviseur du reste** : les cent à deux cent cinquante listes et segments d'une bande-annonce comptent avec les images, et non plus dans la limite des appels d'API — quelques lancements d'affilée l'auraient épuisée, et tout le téléviseur serait tombé en erreur 429
- **Administrateurs** : le journal du serveur dit chaque lecture de bande-annonce de l'Apple TV, avec le délai de la première image ou la raison de l'échec (lignes `[trailers]`) ; les clients YouTube interrogés se règlent par `TENTACLE_TRAILER_CLIENTS`
- **« Derniers ajouts » reste varié** : les épisodes et saisons d'une même série arrivés ensemble ne forment plus qu'une carte, celle de la série, avec le nombre de nouveaux épisodes (20 cartes au plus)
- La version minimale exigée des clients reste 1.22.1

### EN
- **Apple TV trailers go through the server**: they failed almost every time (2 plays out of 20 on the bench), because the server asked YouTube for a stream with picture and sound combined, which it hardly serves anymore, and the fallback cut off after one megabyte. It now picks the HLS stream YouTube intends for visionOS (H.264 up to 1080p) and relays it itself. With Apple TV 1.10.0, which prepares it as soon as the title page opens: 32 plays out of 32 on the bench, first frame in 0.3 s at the median. Apple TVs already installed read the relay without an update
- **Faster extraction that keeps to its time**: yt-dlp stays loaded between trailers (1 to 1.5 s per extraction instead of 2.3 to 3.2 s), all attempts fit within 40 s even on a saturated machine, and an exceeded delay no longer blocks the next attempt
- **The relay no longer starves the TV of everything else**: the one to two hundred and fifty playlists and segments of a trailer count with images, no longer within the API call limit — a few launches in a row would have used it up, and the whole TV would have fallen into 429 errors
- **Administrators**: the server log reports every Apple TV trailer playback, with the delay to the first frame or the reason for the failure (`[trailers]` lines); the YouTube clients queried are set with `TENTACLE_TRAILER_CLIENTS`
- **"Recently added" stays varied**: episodes and seasons of the same series that arrived together now form a single card, the series', with the number of new episodes (up to 20 cards)
- The minimum required client version stays 1.22.1

## [1.22.1]
### FR
- **Un téléviseur déjumelé est refusé partout** : un appareil révoqué gardait l'accès aux fiches, aux images et aux flux de son compte, et pour toujours, par le proxy Jellyfin et les vignettes de la frise. Chaque porte le refuse désormais — proxy, images, flux, vignettes, connexion en direct —, une TV éteinte pendant qu'on la déjumelait l'apprend dès sa reconnexion, et chaque requête d'une TV ne coûte plus un aller-retour chez Jellyfin
- **Chaque téléviseur a son propre jeton Jellyfin** : une TV jumelée recevait la copie du jeton du téléphone qui confirmait le jumelage, ou celui d'un autre appareil du compte — impossible à révoquer sans déconnecter cet appareil, et toujours valide après le déjumelage. Le serveur obtient désormais un jeton propre à chaque TV, par Quick Connect ; les TV déjà jumelées l'adoptent d'elles-mêmes. Si Quick Connect est désactivé dans Jellyfin (il est actif par défaut), la TV lit par le serveur Tentacle
- **Le déjumelage est complet** — depuis la TV elle-même, les appareils du compte, l'administration ou la suppression du compte : la session Jellyfin de la TV se ferme, sa position de lecture gardée, son appareil disparaît de Jellyfin et elle est prévenue sur-le-champ. Une étape interrompue par un redémarrage du serveur reprend au démarrage suivant
- **Bandes-annonces YouTube sur Apple TV** : un flux qui se coupe après son premier mégaoctet est reconnu, et la bande-annonce se dit indisponible tout de suite, au lieu d'une lecture vouée à l'échec et relancée à chaque appui
- **La fiche montre la position quittée dès la sortie du lecteur**, même quand Jellyfin 12.1 l'écrit en retard ou la perd, avec une seule réécriture si elle manque encore 20 s plus tard (web, bureau, mobile, TV)
- **La lecture directe tient pendant une panne** : une coupure passagère du serveur Tentacle l'éteignait, et Jellyfin injoignable un instant la verrouillait — tout passait ensuite par le serveur Tentacle, rapports de lecture compris, jusqu'au redémarrage de l'application. Elle reprend désormais dès que le serveur répond
- **Safari lit les MP4 HEVC « hev1 »** (Mac, iPhone, iPad) : la lecture n'y démarrait pas, sans message ni repli. Jellyfin les lui remuxe désormais, l'image copiée, jamais réencodée
- **La bannière d'accueil montre le logo des films et des séries**, et celui de la série sur un épisode ; une série sans logo affiche son titre au lieu d'une image cassée
- La fiche d'une série d'une seule saison dit « 1 saison », et non plus « 1 saisons »
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture », même quand la lecture passe par le serveur Tentacle
- **Le schéma de la base évolue au démarrage** (`paired_devices.jellyfinDeviceId`, table `paired_device_cleanups`)
- **Les clients 1.25.3 (bureau), 1.10.1 (mobile) et 1.10.0 (Apple TV) demandent ce serveur** : la version minimale exigée passe à 1.22.1

### EN
- **An unpaired TV is refused everywhere**: a revoked device kept access to its account's titles, images and streams, forever, through the Jellyfin proxy and the timeline thumbnails. Every door now refuses it — proxy, images, streams, thumbnails, live connection —, a TV that was off while being unpaired learns it as soon as it reconnects, and each request from a TV no longer costs a round trip to Jellyfin
- **Each TV gets its own Jellyfin token**: a paired TV received a copy of the token of the phone that confirmed the pairing, or the token of another device on the account — impossible to revoke without signing that device out, and still valid after unpairing. The server now obtains a token of its own for each TV, through Quick Connect; TVs already paired adopt it by themselves. If Quick Connect is turned off in Jellyfin (it is on by default), the TV plays through the Tentacle server
- **Unpairing is complete** — from the TV itself, the account's devices, the administration or account deletion: the TV's Jellyfin session closes, its playback position kept, its device disappears from Jellyfin and the TV is told right away. A step interrupted by a server restart resumes at the next startup
- **YouTube trailers on Apple TV**: a stream that cuts off after its first megabyte is recognised, and the trailer reports itself unavailable right away, instead of a playback doomed to fail and retried at every press
- **The title page shows the position you left as soon as you leave the player**, even when Jellyfin 12.1 writes it late or loses it, with a single rewrite if it is still missing 20 s later (web, desktop, mobile, TV)
- **Direct streaming holds through an outage**: a brief Tentacle server outage turned it off, and Jellyfin being unreachable for a moment locked it — everything then went through the Tentacle server, playback reports included, until the app was restarted. It now comes back as soon as the server answers
- **Safari plays "hev1" HEVC MP4 files** (Mac, iPhone, iPad): playback did not start, with no message and no fallback. Jellyfin now remuxes them for it, the picture copied, never re-encoded
- **The home banner shows the logo of movies and series**, and the series' logo on an episode; a series without a logo shows its title instead of a broken image
- A series with a single season says "1 season", no longer "1 seasons"
- A title already watched, played again then left partway, comes back in "Continue watching", even when playback goes through the Tentacle server
- **The database schema evolves at startup** (`paired_devices.jellyfinDeviceId`, `paired_device_cleanups` table)
- **Desktop 1.25.3, mobile 1.10.1 and Apple TV 1.10.0 require this server**: the minimum required version moves to 1.22.1

## [1.22.0]
### FR
- ⚠️ **Mettez à jour ce serveur AVANT de passer Jellyfin en 12** : Jellyfin 12 refuse l'ancienne méthode de connexion, et un serveur Tentacle plus ancien n'affiche plus rien. Celui-ci ne parle plus à Jellyfin que par la forme d'authentification que la 12 garde, et traduit au passage les requêtes des clients plus anciens pour qu'ils gardent la lecture
- **Jellyfin 12.1 pris en charge**, sans rien perdre sur les versions précédentes (testé sur 12.1.0, 10.11.8 et 10.10.7 ; minimum 10.10.0). Ses nouveautés arrivent sur le web, le bureau, le mobile et les téléviseurs LG : le choix de la version d'un film ou d'un épisode, « Fait partie de » sur la fiche, le filtre des bibliothèques par langue audio ou de sous-titres, et la VO parmi les langues audio préférées
- **Administrateurs : la vue d'ensemble** dit si votre Jellyfin et sa dernière version publiée sont testés, incomplets ou incompatibles ; elle montre l'état réel des réglages Jellyfin conseillés et les applique d'un clic quand c'est sûr ; elle compte les titres qui ont une bande-annonce, et dit pourquoi les autres n'en ont pas. Services dit si chaque greffon de détection des passages est actif, installé ou absent
- **Administrateurs : « Accès au serveur »** dans la vue d'ensemble — le lien public et la lecture directe, chacun avec son état réellement vérifié depuis le serveur, ce que chaque adresse a répondu, pourquoi il compte et où le régler. L'assistant d'installation gagne une étape « Accès », facultative, aux adresses pré-remplies quand elles se devinent
- **La lecture directe fonctionne depuis Internet** : enregistrée depuis la maison, elle n'autorisait dans Jellyfin que l'adresse locale, et un navigateur venu du lien public était refusé
- **Bandes-annonces** : celles des saisons, les bonus et les bandes-annonces locales s'affichent enfin sur la fiche, bouton « Bande-annonce » du téléphone compris. Un guide (`/help/trailers`, avec sa partie administrateur) explique comment les obtenir, et un lien discret apparaît sur la fiche quand le serveur n'est pas réglé ; chaque compte peut le masquer pour de bon, sur tous ses appareils
- **Bandes-annonces YouTube réparées sur Apple TV** : l'image Docker embarque un yt-dlp qui suit YouTube, mis à jour au démarrage puis toutes les 24 h (`TENTACLE_YTDLP_AUTOUPDATE=0` le coupe)
- **Vos statistiques** : une page dit le temps devant l'écran, les genres, les films et acteurs préférés, le rythme et les records, « VF ou VO ? » (la langue de la piste audio réellement lue, relevée à partir de cette version) et l'origine des titres. Un lien public les partage, sans compte ni lecture possible, et se révoque à tout moment
- **Watch Together : le mode Affinité** — le groupe swipe ensemble les films, séries ou animés de la bibliothèque ; quand tout le monde aime le même titre, « C'est un match ! » propose de le regarder ensemble
- **La saga d'un film** sur sa fiche, tirée de TMDB : les volets dans l'ordre, ceux qui sont vus et celui qui vient ensuite
- **Des cartes plus claires** : plus de gros bouton Lecture au milieu des affiches, le même survol partout, un seul marqueur « vu » ; les films trouvés par la recherche portent leur signet Ma liste
- **Saisons et épisodes bien plus rapides** : la saison en cours d'emblée, une grosse saison six fois plus vite, 77 requêtes ramenées à 31 à l'ouverture d'une série sur le web, 67 à 24 sur les téléviseurs LG
- **Recommandations** : un « j'aime » d'Affiner met le cœur au titre dans Jellyfin, tout de suite ou à l'arrivée du titre ; au premier démarrage, les « j'aime » déjà donnés reçoivent le leur, une seule fois. Un même « j'aime » ne compte qu'une fois, un titre seulement dans Ma liste ne pèse plus sur les goûts, et un titre ajouté à Ma liste, aimé, vu ou noté quitte « Pour vous » une fois le geste fini
- **Affiner** : glisser vers le bas passe le titre, et la carte jugée ne tremble plus
- **Téléviseurs LG** : le focus tient lieu de survol et l'appui long ouvre les actions d'une carte, la saga et les saisons refaites
- La mention légale du premier lancement s'ouvre dans la langue affichée
- **Le schéma de la base évolue au démarrage** (`share_links.options`, `watchlist_pending.flag`, `taste_profiles.potentials`, `watch_segments.audioLang`)
- **Les clients 1.25.0 (bureau), 1.10.0 (mobile) et 1.4.0 (TV) demandent ce serveur** : la version minimale exigée passe à 1.22.0

### EN
- ⚠️ **Update this server BEFORE moving Jellyfin to 12**: Jellyfin 12 rejects the old sign-in method, and an older Tentacle server shows nothing anymore. This one talks to Jellyfin only through the authentication form 12 keeps, and translates older clients' requests on the way so they keep playing
- **Jellyfin 12.1 supported**, losing nothing on earlier versions (tested on 12.1.0, 10.11.8 and 10.10.7; minimum 10.10.0). Its new features reach the web, desktop, mobile and LG TVs: pick the version of a movie or an episode, "Part of" on the title page, filter libraries by audio or subtitle language, and original language among preferred audio languages
- **Administrators: the overview** tells whether your Jellyfin and its latest published version are tested, incomplete or incompatible; it shows the real state of the recommended Jellyfin settings and applies them in one click when it is safe; it counts the titles that have a trailer, and says why the others do not. Services tells whether each segment-detection plugin is active, installed or missing
- **Administrators: "Server access"** in the overview — the public link and direct streaming, each with its state actually checked from the server, what each address answered, why it matters and where to set it. The setup wizard gains an optional "Access" step, with addresses pre-filled when they can be guessed
- **Direct streaming works from the Internet**: saved from home, it only allowed the local address in Jellyfin, and a browser coming through the public link was refused
- **Trailers**: season trailers, extras and local trailers finally show on the title page, the phone's "Trailer" button included. A guide (`/help/trailers`, with its administrator part) explains how to get them, and a discreet link appears on the title page when the server is not set up; each account can hide it for good, on all its devices
- **YouTube trailers fixed on Apple TV**: the Docker image ships a yt-dlp that keeps up with YouTube, updated at startup then every 24 h (`TENTACLE_YTDLP_AUTOUPDATE=0` turns it off)
- **Your stats**: a page shows screen time, genres, favorite movies and actors, pace and records, "Dubbed or original?" (the language of the audio track actually played, recorded from this version on) and where titles come from. A public link shares them, with no account and nothing playable, and can be revoked at any time
- **Watch Together: Affinity mode** — the group swipes the library's movies, series or anime together; when everyone likes the same title, "It's a match!" offers to watch it together
- **A movie's saga** on its page, drawn from TMDB: installments in order, the ones watched and the one that comes next
- **Clearer cards**: no more big Play button in the middle of posters, the same hover everywhere, a single "watched" marker; movies found by search carry their My list bookmark
- **Much faster seasons and episodes**: the current season right away, a large season six times faster, 77 requests down to 31 when opening a series on the web, 67 down to 24 on LG TVs
- **Recommendations**: a "like" in Refine hearts the title in Jellyfin, right away or when the title arrives; on first startup, likes already given receive theirs, once. A single "like" counts only once, a title that is only in My list no longer weighs on taste, and a title added to My list, liked, watched or rated leaves "For you" once the gesture is over
- **Refine**: dragging down skips the title, and the judged card no longer shakes
- **LG TVs**: focus stands in for hover and a long press opens a card's actions, the saga and redesigned seasons
- The first-launch legal notice opens in the displayed language
- **The database schema evolves at startup** (`share_links.options`, `watchlist_pending.flag`, `taste_profiles.potentials`, `watch_segments.audioLang`)
- **Desktop 1.25.0, mobile 1.10.0 and TV 1.4.0 require this server**: the minimum required version moves to 1.22.0

## [1.21.0]
### FR
- **Affiner vos recommandations** : une pile de titres à juger, de votre bibliothèque et au-delà, dans Recommandations ; j'aime, coup de cœur et pas pour moi pèsent vraiment dans ce que le moteur vous propose, et un « pas pour moi » éloigne aussi ce qui lui ressemble. Il faut une clé TMDB pour proposer des titres hors bibliothèque ; sans elle, la pile s'en tient à la bibliothèque
- **Une fiche média refaite** sur le web : décor plein écran, logo, note en grand et marqueurs, temps restant, images en plein écran
- **La page d'une personne** : un clic sur un acteur ou un membre de l'équipe ouvre sa biographie et ses titres présents sur le serveur
- **Des affiches qui en disent plus** : note du public et la vôtre, Ma liste, favori et déjà vu, sur le web comme sur les téléviseurs LG ; nouveau survol avec la lecture au centre
- **Bibliothèque, Ma liste et Mes favoris refaits** sur le web, téléphone et tablette compris ; le bouton Partager se voit enfin
- **Un seul retour** pour sortir d'une suite de titres similaires
- **Connexion, inscription et mot de passe oublié refaits** ; après une inscription par invitation, on revient sur la liste partagée qu'on regardait
- **Listes et fiches partagées refaites** : ce qui est partagé, par qui, et comment rejoindre le serveur
- **Les clients 1.24.0 (bureau), 1.9.0 (mobile) et 1.3.1 (TV) demandent ce serveur**

### EN
- **Refine your recommendations**: a stack of titles to judge, from your library and beyond, in Recommendations; like, love and not for me truly weigh on what the engine offers you, and a "not for me" also pushes away what looks like it. A TMDB key is needed to suggest titles outside the library; without one, the stack sticks to the library
- **A redesigned title page** on the web: full-screen backdrop, logo, large rating and markers, time left, full-screen images
- **A person's page**: clicking an actor or a crew member opens their biography and their titles on the server
- **Posters that say more**: audience rating and yours, My list, favorite and watched, on the web as well as on LG TVs; a new hover with play in the center
- **Library, My list and My favorites redesigned** on the web, phones and tablets included; the Share button is finally visible
- **One back** to leave a chain of similar titles
- **Sign in, sign up and forgotten password redesigned**; after signing up with an invitation, you come back to the shared list you were looking at
- **Shared lists and title pages redesigned**: what is shared, by whom, and how to join the server
- **Desktop 1.24.0, mobile 1.9.0 and TV 1.3.1 require this server**

## [1.20.0]
### FR
- **Des recommandations vraiment personnelles** — le moteur proposait à peu près la même chose à tout le monde : les sorties récentes et bien notées, 34 titres communs sur 50 entre deux comptes. Il compare désormais chaque titre à chacun de ceux que vous avez aimés, un par un, et suit ce que les spectateurs de ces titres ont aimé ensuite. Entre deux comptes, les 50 premiers n'ont plus que 4 titres en commun, et un titre aimé qu'on lui cache est retrouvé trois fois plus souvent
- **Chaque recommandation dit pourquoi** : « Parce que vous avez aimé Dark »
- **Les séries pèsent le temps que vous leur donnez** : un compte qui passe les trois quarts de son temps sur des séries était vu comme un amateur de films, et 128 épisodes de deux minutes pesaient autant que Game of Thrones
- **Ce que vous écartez compte** : « Ne plus me proposer » et les abandons éloignent aussi les titres qui leur ressemblent
- **Toute votre bibliothèque est prise en compte**, avec sa description complète (300 titres au plus jusqu'ici, comparés sur leur seule décennie)
- **Les lectures d'essai ne passent plus pour des revisionnages**, et un historique marqué « vu » en masse n'est plus daté du jour du marquage
- **Les animés gardent leur juste part** dans les rangées mixtes
- **« Sortir de votre zone de confort » propose du nouveau qui vous ressemble**, au lieu de ce qui vous ressemble le moins
- **Tendances et « Ce que les utilisateurs de Tentacle regardent » s'ordonnent selon vos goûts**
- **Ce qui est déjà dans Ma liste ou dans vos titres likés n'est plus proposé** : un ajout à Ma liste sort des recommandations en quelques secondes
- **La fin des films et des épisodes, lue à l'image et au son** — à la première lecture de chaque film et de chaque épisode, le serveur lit sa fin : les vignettes montrent où défile le générique, l'audio distingue la musique des dialogues. Il en tire le début du générique et les scènes qui le suivent, mi-génériques comme post-génériques : chaque générique suivi d'une scène a son bouton pour y aller, et un film à deux scènes (« Avengers ») en a deux. Le générique illustré qui ouvre la fin des films à scènes (Marvel, Pixar) est reconnu : la scène mi-générique qui le suit a son bouton (« Spider-Man : Homecoming », « Captain Marvel »)
- **Des génériques corrigés, même quand Jellyfin en donnait un** : un générique qui avalait la scène mi-générique s'arrête désormais avant elle (« Avengers : L'Ère d'Ultron », « Fast & Furious 9 », « Spider-Man : New Generation », « Rick et Morty »), un repère posé dans la dernière scène du film ne coupe plus sa fin (« Deadpool »), et une scène de nuit presque noire n'est plus prise pour un générique — « Les Gardiens de la Galaxie Vol. 3 » perdait cinquante secondes de film quand le passage automatique des génériques était actif. Un repère posé en pleine fin de film ou d'épisode est démenti, même sans scène à la clé (« Baby Driver », « Les Indestructibles », One Piece)
- **Plus de fausses scènes post-génériques** : l'aperçu du prochain épisode des animés (One Piece, « Bleach », « Fullmetal Alchemist »), les logos de fin (château Disney, lampe Pixar, même en bruitages), les cartons muets et les photos glissées dans le générique ne font plus apparaître de bouton vers une scène qui n'existe pas
- **Les épisodes sans repères** gagnent leur générique et leur scène d'après (« Rick et Morty ») ; la chanson d'un ending n'est pas prise pour une scène
- **Rien n'est enregistré quand l'analyse ne trouve rien** — ni pour la fin des médias, ni pour l'audio des épisodes voisins : ce « rien » reste en mémoire un jour. Les empreintes audio des épisodes ne sont plus gardées en base : leur table est supprimée au démarrage, avec les anciennes lignes « rien trouvé »
- **Téléviseur LG : fini l'écran noir en ouvrant une fiche ou une bibliothèque** — quand un écran ne peut pas s'afficher (serveur qui redémarre pendant une mise à jour, connexion qui hoquette, fiche que Jellyfin ne rend pas), le téléviseur le dit, avec « Réessayer » et « Retour », au lieu de s'éteindre jusqu'au redémarrage de l'application. Après une mise à jour du serveur, il se recharge de lui-même dès que le serveur répond — et plus jamais en pleine navigation parce qu'un préchargement a échoué
- **Téléviseurs LG de 2020 à 2022 (webOS 5, 6 et 22) : les bibliothèques s'ouvrent de nouveau** — elles tombaient sur un écran noir à chaque ouverture
- **Une fiche qui ne se charge pas le dit** : sur le web aussi, une fiche dont Jellyfin ne rend pas les informations propose de réessayer, au lieu d'un chargement sans fin
- L'image Docker nomme ffmpeg explicitement (il y était déjà, tiré par yt-dlp)

### EN
- **Truly personal recommendations** — the engine suggested roughly the same thing to everyone: recent, well-rated releases, with 34 titles out of 50 in common between two accounts. It now compares each title with every one you liked, one by one, and follows what the viewers of those titles went on to like. Between two accounts, the top 50 now share only 4 titles, and a liked title hidden from it is found three times as often
- **Every recommendation says why**: "Because you liked Dark"
- **Series weigh the time you give them**: an account spending three quarters of its time on series was seen as a movie fan, and 128 two-minute episodes weighed as much as Game of Thrones
- **What you dismiss counts**: "Not for me" and abandoned titles also push away the titles that look like them
- **Your whole library is considered**, with its full description (at most 300 titles until now, compared on their decade alone)
- **Test playbacks no longer pass for rewatches**, and a history marked as watched in bulk is no longer dated to the day it was marked
- **Anime keeps its fair share** of mixed rows
- **"Step outside your comfort zone" suggests something new that suits you**, instead of what suits you least
- **Trending and "What Tentacle users are watching" are ordered by your taste**
- **What is already in My List or liked is no longer suggested**: adding a title to My List takes it out of your recommendations within seconds
- **The end of movies and episodes, read from picture and sound** — on the first play of every movie and episode, the server reads its ending: thumbnails show where the credits roll, the audio tells music from dialogue. From them it finds where the credits start and every scene that follows, mid-credits and post-credits alike: each credits segment followed by a scene gets its button to jump to it, and a movie with two scenes ("The Avengers") gets two. The designed title sequence that opens the ending of movies with scenes (Marvel, Pixar) is recognised: the mid-credits scene after it gets its button ("Spider-Man: Homecoming", "Captain Marvel")
- **Credits corrected, even when Jellyfin had some**: credits that swallowed a mid-credits scene now stop before it ("Avengers: Age of Ultron", "F9", "Spider-Man: Into the Spider-Verse", "Rick and Morty"), a marker placed in the film's last scene no longer cuts its ending ("Deadpool"), and an almost black night scene is no longer taken for credits — "Guardians of the Galaxy Vol. 3" lost fifty seconds of film when automatic credits skipping was on. A marker placed deep in the ending of a movie or an episode is overruled, even with no scene at stake ("Baby Driver", "The Incredibles", One Piece)
- **No more fake post-credits scenes**: the next-episode preview of anime (One Piece, "Bleach", "Fullmetal Alchemist"), end logos (Disney castle, Pixar lamp, even with sound effects), silent cards and photos slipped into the credits no longer show a button to a scene that does not exist
- **Episodes without markers** get their credits and their after-credits scene ("Rick and Morty"); an ending's song is not taken for a scene
- **Nothing is saved when the analysis finds nothing** — neither for media endings nor for season-neighbour audio: that "nothing" stays in memory for a day. Episode audio fingerprints are no longer kept in the database: their table is dropped at startup, along with old "nothing found" rows
- **LG TV: no more black screen when opening a title or a library** — when a screen cannot be shown (server restarting during an update, flaky connection, a title Jellyfin fails to return), the TV now says so, with "Retry" and "Back", instead of going dark until the app is restarted. After a server update it reloads by itself as soon as the server responds — and never again in the middle of browsing because a preload failed
- **LG TVs from 2020 to 2022 (webOS 5, 6 and 22): libraries open again** — they went to a black screen every time they were opened
- **A title page that fails to load says so**: on the web too, a title page whose details Jellyfin does not return offers to retry instead of loading forever
- The Docker image names ffmpeg explicitly (it was already there, pulled in by yt-dlp)

## [1.19.3]
### FR
- **Administration : une vue d'ensemble** — `/admin` ne s'ouvre plus sur un panneau vide : l'état de Jellyfin et de la base de données, les sessions en direct, les tickets ouverts, les mises à jour de plugins, les comptes, les invitations actives et les comptes autorisés à télécharger, d'un coup d'œil ; chaque tuile mène à sa section, et trois raccourcis ouvrent les gestes courants (inviter, jumeler un téléviseur, voir l'app comme un utilisateur)
- **Administration : un menu rangé en trois groupes** — Activité, Comptes, Serveur — qui reste à l'écran quand on fait défiler, et des pages en pleine largeur, toutes sous le même en-tête
- **Des contours, survols et anneaux de focus s'affichent enfin** dans tout le client web : épisode ou saison sélectionnés, onglets et cartes des tickets, champs de connexion, d'inscription et de mot de passe, boutons et filtres de l'administration, bandeau de clé Jellyfin
- **Profil sur téléphone** : les raccourcis « Invitations » et « Tickets de support » ouvraient une page vide ; quitter « Voir en tant que » ramène à la liste des comptes
- **Administration : les invitations refaites** — « Nouvelle invitation » propose 1, 5 ou 10 personnes et 1 à 30 jours (ou une durée libre), puis donne le lien, prêt à copier ou à partager — la copie marche aussi sur une page ouverte en http:// sur le réseau local, où le bouton ne copiait rien. Le lien est bâti sur l'URL publique du serveur, et un lien qui ne sortirait pas du réseau local est signalé. Chaque invitation dit son statut, ce qu'il en reste, son échéance, qui l'a créée et quels comptes elle a ouverts
- **Administration : la page Services refaite** — l'état de chaque service d'un regard en tête de page (Jellyfin, base de données, adresse publique, lecture directe, analyse audio), puis une section par service ; ce qui n'est pas enregistré se voit et s'annule :
  - Jellyfin se teste et se modifie sans ressortir la clé d'administration, et un échec dit pourquoi : serveur muet, clé refusée, adresse qui n'est pas un Jellyfin
  - la base de données est vraiment sondée, version de MariaDB comprise ; la connexion affichée est celle en service, et quand c'est le docker-compose qui la fixe, la page le dit au lieu d'offrir un formulaire sans effet
  - l'essai de la lecture directe se lit d'un coup d'œil (version de Jellyfin, CORS autorisé ou absent), les compteurs de l'analyse audio aussi
  - la réinitialisation du serveur a sa zone de danger, et demande de taper « réinitialiser »
  - « Configurer maintenant » (jumelage TV) et « Renseigner une nouvelle clé » mènent droit au bon champ
- **Le bandeau « Clé Jellyfin hors service » s'affiche de nouveau** : il ne se montrait plus depuis la 1.14.0, même avec une clé révoquée
- **Administration : la page Utilisateurs refaite** — chaque compte avec sa photo, en grille sur toute la largeur ; un résumé (comptes, actifs sur 7 jours, appareils jumelés) ; recherche, filtre, et tri par nom, activité récente ou rôle ; « actif il y a 3 heures » plutôt qu'une date. Un compte s'ouvre en fiche : dernière activité et dernière connexion, droits de téléchargement, appareils jumelés à révoquer, et « Voir en tant que ». Un Jellyfin non configuré ou injoignable est dit comme tel, avec le chemin vers Services
- **Les photos des comptes restent en cache** : dans l'administration et l'application mobile, une photo de profil n'est plus redemandée à Jellyfin à chaque affichage, tant qu'elle ne change pas
- **Administration : la page Métadonnées refaite** — elle ne reste plus blanche au chargement ni quand la lecture échoue, et chaque carte s'enregistre seule :
  - la clé TMDB se lit d'un coup d'œil (configurée, provenance, quatre derniers caractères), se teste sans être enregistrée, se remplace, et son retrait demande confirmation : il éteint les recommandations de tous les comptes
  - un refus dit d'où il vient — TMDB qui rejette la clé (souvent le jeton v4 collé à la place de la clé v3, que la saisie repère) ou TMDB injoignable depuis le serveur — au lieu d'accuser la clé dans tous les cas
  - le calcul des recommandations qu'une nouvelle clé déclenche se suit en direct (« 5 sur 12 comptes »), puis son bilan reste affiché, échecs compris
  - la région se choisit dans une liste de pays — drapeaux, recherche, nom dans la langue de l'interface — limitée à ceux où TMDB référence des plateformes, avec l'aperçu de leurs plateformes avant d'enregistrer
- **Administration : la page Plugins refaite** — les plugins installés en cartes : icône, version, état (actif, mise à jour disponible, module serveur qui tourne, en échec ou qui attend un redémarrage) ; chaque geste a son propre état, et un échec se dit en clair sous la carte concernée. Le marketplace se cherche et se filtre par catégorie, signale ce qui est officiel, installé ou à mettre à jour, et ouvre une fiche par plugin (description, notes de la version publiée, dépôt). Chaque source dit ce que son registre a donné (plugins publiés, dernière lecture, erreur) ; l'ajout se fait dans un volet, le retrait se confirme. L'onglet ouvert reste dans l'adresse
- **Un redémarrage du serveur annoncé et suivi** : installer, mettre à jour ou désinstaller un plugin qui porte un module serveur redémarre le serveur — la page le dit avant, suit le serveur jusqu'à son retour, puis signale un module qui n'a pas démarré. Activer ou désactiver un tel plugin ne s'appliquait qu'au redémarrage suivant, sans rien en dire : la page le signale et propose de redémarrer au moment choisi. Une installation en cours n'est plus coupée par le redémarrage qu'en provoque une autre
- **Des mises à jour de plugins fiables** : une version plus ancienne que celle installée n'est plus proposée comme « mise à jour », un plugin publié par deux sources suit celle d'où il a été installé, et une version que la source ne publie plus n'enregistre plus un plugin sans fichiers
- **Un registre qui hoquette ne vide plus le catalogue** : sa dernière lecture réussie reste proposée, et un échec se retente au bout de cinq minutes au lieu de six heures. « Actualiser le catalogue » relit toutes les sources sur-le-champ
- **Une demande qui part se dit sur le téléphone** : avec Vigie 1.17.0, « « Titre » est en route » arrive en notification dès que Sonarr ou Radarr prend le titre — sous le même réglage que « Contenu demandé disponible », rien à activer
- **Le site web sur téléphone et sur iPad ressemble enfin à l'application** : mêmes onglets en bas (Accueil, Pour vous, Bibliothèque, extensions, Profil), même en-tête, même accueil avec sa bannière en carte, mêmes fiches, même recherche, même lecteur tactile (−10 s / +30 s, épisodes, pistes). Sur iPad à l'horizontale, la navigation passe dans un rail à gauche et le Profil s'ouvre en deux colonnes. Un appui long sur une affiche ouvre ses actions (favori, Ma liste, vu). Sur ordinateur, rien ne change

### EN
- **Administration: an overview** — `/admin` no longer opens on an empty panel: Jellyfin and database health, live sessions, open tickets, plugin updates, accounts, active invitations and accounts allowed to download, at a glance; every tile leads to its section, and three shortcuts open everyday actions (invite someone, pair a TV, see the app as a user)
- **Administration: a menu sorted into three groups** — Activity, Accounts, Server — that stays on screen while scrolling, and full-width pages, all under the same header
- **Outlines, hover states and focus rings finally show up** across the web client: selected episode or season, ticket tabs and cards, sign-in, sign-up and password fields, administration buttons and filters, the Jellyfin key banner
- **Profile on phones**: the "Invitations" and "Support tickets" shortcuts opened an empty page; leaving "View as" takes you back to the account list
- **Administration: invitations redesigned** — "New invitation" offers 1, 5 or 10 people and 1 to 30 days (or a custom duration), then hands you the link, ready to copy or share — copying also works on a page opened over http:// on the local network, where the button copied nothing. The link is built on the server's public URL, and a link that would not leave the local network is flagged. Each invitation shows its status, what is left, when it expires, who created it and which accounts it opened
- **Administration: the Services page redesigned** — every service's state at a glance at the top (Jellyfin, database, public address, direct play, audio analysis), then one section per service; unsaved changes show and can be cancelled:
  - Jellyfin can be tested and changed without digging out the admin key again, and a failure says why: server not responding, key rejected, address that is not a Jellyfin server
  - the database is really probed, MariaDB version included; the connection shown is the one in service, and when docker-compose sets it, the page says so instead of offering a form that would have no effect
  - the direct play test reads at a glance (Jellyfin version, CORS allowed or missing), and so do the audio analysis counters
  - resetting the server has its own danger zone and asks you to type "reset"
  - "Configure now" (TV pairing) and "Enter a new key" lead straight to the right field
- **The "Jellyfin key out of service" banner shows again**: it had stopped appearing since 1.14.0, even with a revoked key
- **Administration: the Users page redesigned** — every account with its photo, in a full-width grid; a summary (accounts, active in the last 7 days, paired devices); search, a filter, and sorting by name, recent activity or role; "active 3 hours ago" rather than a date. An account opens into a sheet: last activity and last sign-in, download rights, paired devices to revoke, and "View as". Jellyfin not set up or unreachable is said as such, with the way to Services
- **Account photos stay cached**: in the administration and the mobile app, a profile photo is no longer fetched from Jellyfin again on every display, as long as it does not change
- **Administration: the Metadata page redesigned** — it no longer stays blank while loading or when reading fails, and each card saves on its own:
  - the TMDB key reads at a glance (configured, where it comes from, last four characters), can be tested without saving, replaced, and removing it asks for confirmation: it turns recommendations off for every account
  - a rejection says where it comes from — TMDB refusing the key (often the v4 token pasted instead of the v3 key, which the field now spots) or TMDB unreachable from the server — instead of blaming the key every time
  - the recommendation run a new key starts can be followed live ("5 of 12 accounts"), then its summary stays on screen, failures included
  - the region is picked from a list of countries — flags, search, names in the interface language — limited to those where TMDB lists platforms, with a preview of their platforms before saving
- **Administration: the Plugins page redesigned** — installed plugins as cards: icon, version, state (enabled, update available, server module running, failed or waiting for a restart); every action has its own state, and a failure is spelled out under the card it concerns. The marketplace can be searched and filtered by category, shows what is official, installed or out of date, and opens a sheet per plugin (description, release notes of the published version, repository). Every source tells what its registry returned (plugins published, last read, error); adding one happens in a side sheet, removing one asks for confirmation. The open tab stays in the address
- **A server restart announced and followed**: installing, updating or uninstalling a plugin that carries a server module restarts the server — the page says so beforehand, follows the server until it is back, then flags a module that failed to start. Enabling or disabling such a plugin only took effect at the next restart, silently: the page now says so and offers to restart when you choose. An installation in progress is no longer cut short by a restart another one triggers
- **Reliable plugin updates**: a version older than the installed one is no longer offered as an "update", a plugin published by two sources follows the one it was installed from, and a version the source no longer publishes no longer registers a plugin without files
- **A hiccuping registry no longer empties the catalog**: its last successful read stays on offer, and a failure is retried after five minutes instead of six hours. "Refresh catalog" reads every source right away
- **A request on its way now reaches your phone**: with Vigie 1.17.0, "“Title” is on its way" arrives as a notification as soon as Sonarr or Radarr picks the title up — under the same setting as "Requested content available", nothing to turn on
- **The website on phones and iPads finally looks like the app**: the same tabs at the bottom (Home, For you, Library, extensions, Profile), the same header, the same home screen with its card-style banner, the same detail pages, the same search, the same touch player (−10 s / +30 s, episodes, tracks). On an iPad held sideways, navigation moves to a rail on the left and Profile opens in two columns. A long press on a poster opens its actions (favourite, My list, watched). Nothing changes on a computer

## [1.19.2]
### FR
- **Mise à jour pour les téléviseurs LG (webOS)** — le client LG est servi par le serveur, ces corrections arrivent avec lui :
  - l'avance rapide ne rame plus : le curseur avance en continu, va aussi loin qu'on veut et se referme seul
  - un film ne revient plus trois fois en arrière au démarrage
  - plus d'écran noir en ouvrant le lecteur, une bibliothèque ou une fiche après une mise à jour du serveur : la page se recharge d'elle-même
  - « Passer l'intro » garde le focus en sortant de l'avance rapide, et « Masquer » disparaît une fois pressé
  - la note d'une carte s'efface quand ses informations qualité et langues s'affichent
  - recherche : Retour depuis un acteur ou un genre ramène à la barre, le rail reste accessible ; le retour d'une fiche retrouve sa place dans la bibliothèque
- **Web** : la note d'une affiche cède la place aux informations qualité et langues au survol
- **Les téléviseurs se pilotent depuis les tableaux de bord** de Jellyfin et de Tentacle : une TV jumelée — Apple TV, Android TV, LG — s'y présente sous son nom et son appareil, et obéit à la pause, à la reprise, à l'arrêt et aux messages
- **TV LG : la recherche de Tentacle et la page « Pour vous »**, avec le client servi par le serveur
- **Une TV jumelée ne lit plus au nom d'un autre compte** : un jeton Jellyfin égaré d'un autre utilisateur est écarté, la progression s'enregistre sur le bon compte
- **L'identifiant d'une TV jumelée lui est donné même lecture directe coupée**
### EN
- **Update for LG TVs (webOS)** — the LG client is served by the server, these fixes ship with it:
  - fast-forward no longer stutters: the cursor moves smoothly, goes as far as you want and closes by itself
  - a film no longer jumps back three times when it starts
  - no more black screen opening the player, a library or a detail page after a server update: the page reloads by itself
  - "Skip intro" keeps focus when leaving fast-forward, and "Hide" goes away once pressed
  - a card's rating steps aside when its quality and language details show
  - search: Back from an actor or genre returns to the bar, the rail stays reachable; coming back from a detail page lands where you were in the library
- **Web**: a poster's rating makes way for its quality and language details on hover
- **TVs can be controlled from the dashboards** of Jellyfin and Tentacle: a paired TV — Apple TV, Android TV, LG — shows up under its own name and device, and obeys pause, resume, stop and messages
- **LG TV: Tentacle search and the "For You" page**, with the client served by the server
- **A paired TV no longer plays on another account's behalf**: a stray Jellyfin token of another user is discarded, progress is saved to the right account
- **A paired TV gets its device identifier even with direct play off**

## [1.19.1]
### FR
- **Une arrivée s'annonce dès que Jellyfin l'a** : qui a demandé un film ou une série reçoit « Votre demande est disponible » à l'arrivée réelle du contenu dans la bibliothèque — il n'attend plus que Jellyseerr la voie (son scan périodique, puis la synchronisation de Vigie). Les abonnés à « Ajouts en bibliothèque » la reçoivent aussi, demandes des autres comprises : elles leur étaient cachées
- **« Contenu demandé disponible » est activé par défaut** : qui fait une demande veut savoir quand elle arrive. Les réglages déjà enregistrés sont conservés
- **Des annonces justes** : une saison rangée en plusieurs vagues part en une seule annonce ; un fichier remplacé (mise à niveau Radarr ou Sonarr, déplacement) ou une seconde version n'est plus annoncé comme une nouveauté ; les épisodes d'une série en cours de diffusion s'annoncent chaque semaine (seul le premier de la saison l'était) ; deux séries homonymes ne se confondent plus ; plus de « The Bear est sortie » quand un seul épisode est là ; le texte suit la langue de l'utilisateur. Au premier démarrage, le serveur passe une fois la bibliothèque en revue pour reconnaître ce qu'elle contient déjà
- **Taper l'annonce ouvre la fiche** du film ou de la série (application mobile, à partir de sa prochaine version)
- **Une demande ne pousse plus que sa disponibilité** : « en cours », refus et échecs restent dans la cloche
- **La cloche se purge** : une notification de plus de 30 jours est supprimée de la base, lue ou non
- **Serveur de développement** : il n'envoie plus aucun push — il lit souvent le même Jellyfin que la production, et chaque ajout partait vers de vrais téléphones. Le bouton « notification de test » passe toujours ; `TENTACLE_DEV_PUSH=1` rouvre l'envoi

### EN
- **An arrival is announced as soon as Jellyfin has it**: whoever requested a movie or a show gets "Your request is now on Tentacle TV" when the content actually lands in the library — no more waiting for Jellyseerr to notice (its periodic scan, then Vigie's sync). Subscribers to "Library additions" get it too, other people's requests included: they used to be hidden from them
- **"Requested content available" is now on by default**: whoever makes a request wants to know when it arrives. Settings already saved are kept
- **Accurate announcements**: a season stored in several waves goes out as one announcement; a replaced file (Radarr or Sonarr upgrade, move) or a second version is no longer announced as new; episodes of an airing show are announced every week (only the first of the season used to be); two shows with the same name are no longer mixed up; no more "The Bear is out" when only one episode is there; the text follows the user's language. On first start, the server goes through the library once to recognize what it already holds
- **Tapping the announcement opens the movie or show page** (mobile app, from its next version)
- **A request now only pushes its availability**: in progress, declined and failed stay in the bell
- **The bell cleans itself up**: a notification older than 30 days is deleted from the database, read or not
- **Development server**: it no longer sends any push — it often reads the same Jellyfin as production, and every addition went out to real phones. The "test notification" button still works; `TENTACLE_DEV_PUSH=1` turns sending back on

## [1.19.0]
### FR
- **La recherche Tentacle** : un moteur tenu par le serveur pour le web et le bureau (`/api/search`). Le catalogue est indexé en mémoire, tenu à jour à chaque ajout ou suppression dans Jellyfin, et chaque réponse respecte les bibliothèques de l'utilisateur. Il répond en quelques millisecondes, corrige les fautes de frappe (une lettre en trop, en moins ou inversée), comprend les titres sans accents ni ponctuation, et trouve aussi les personnes, les genres et les studios — les épisodes, eux, sont cherchés chez Jellyfin
- **Web : l'omnibox (⌘K ou Ctrl+K) et une page de résultats** : des résultats à chaque lettre, la correction affichée, la suite du titre proposée en gris, un meilleur résultat qu'on lance d'un clic, et une page par acteur, genre ou studio
- **Web : une nouvelle barre de navigation** : une capsule qui flotte au-dessus du contenu, un onglet par bibliothèque, « Plus » pour le reste. Elle se personnalise : un clic droit retire un onglet — bibliothèques comprises —, et « Personnaliser la barre » réordonne en glissant, épingle listes et extensions, rend la barre d'origine
- **Web : les recherches des bibliothèques, de Ma liste et de Mes favoris** : effacer d'un clic, le nombre de titres trouvés, et quand rien ne répond, l'orthographe proposée par le moteur de Tentacle et la recherche dans tout le serveur
- **Web : Watch Together** : créer un groupe ne lance plus l'invitation d'office — on arrive sur le groupe (au programme, membres), puis on invite une ou plusieurs personnes, dont les invitations restent affichées « en attente » jusqu'à la réponse
- **Web : « Retour » dès l'écran de chargement du lecteur** : un film qui tarde à démarrer se quitte d'un clic ou d'Échap
- **Seules les bibliothèques de films et de séries s'affichent** : Tentacle ne lit que des films et des séries, mais toutes les bibliothèques de Jellyfin apparaissaient — musique, livres, photos, vidéos personnelles, clips, collections, listes de lecture, TV en direct, chaînes d'extension —, chacune avec son onglet, sa rangée et une page vide. Le serveur les écarte désormais de la liste qu'il rend à toutes les applications : restent les films, les séries (animés compris) et les bibliothèques mixtes. Web, bureau, mobile et TV en profitent sans mise à jour ; l'adresse d'une bibliothèque écartée ouvre la page introuvable
- **Fermer un onglet, le navigateur ou l'application arrête la lecture sur le serveur — même après un plantage** : le serveur Tentacle suit désormais chaque lecture du web et du bureau sur la connexion qu'il tient déjà avec eux. Quand un lecteur disparaît (onglet fermé, navigateur quitté, plantage, fin forcée, réseau coupé), il annonce lui-même l'arrêt à Jellyfin, à la dernière position reçue, en quelques secondes — au lieu des cinq minutes de lecture fantôme d'avant
- **Beaucoup moins de requêtes vers Jellyfin** : les lecteurs ne lui envoient plus leur position toutes les dix secondes. Le serveur ne transmet que ce qui change — début, pause, reprise, saut, pistes, fin — et un signe de vie toutes les quatre minutes, le seuil que Jellyfin impose ; en pause sur un flux transcodé, un ping toutes les 40 s garde l'encodage au chaud
- **Le tableau de bord de Jellyfin pilote les lecteurs Tentacle** : pour chaque appareil, le serveur tient une connexion Jellyfin et déclare ce que le lecteur sait faire — pause, reprise, arrêt, saut, pistes audio et sous-titres, et messages, qui s'affichent dans l'application, même en pleine lecture ; un message temporaire affiche son compte à rebours
- **« Sessions en direct » dans l'administration** : la vue du tableau de bord de Jellyfin, dédiée à Tentacle — qui regarde quoi, où il en est à la seconde, comment le média arrive (lecture directe, remux, transcodage audio ou transcodage — distingués sur ce que le serveur calcule vraiment : source, flux envoyé, accélération matérielle, raisons), avec pause, reprise, arrêt et message, chaque commande suivie de l'envoi à l'effet constaté. Chaque appareil affiche son application et sa version (« Tentacle Desktop 1.22.0 », « Tentacle Mobile 1.6.0 · iOS ») : on voit d'un coup d'œil qui n'est pas à jour. Les salles Watch Together ont leur section : membres, écart au rythme de la salle, qui transcode quoi — et un message ou un arrêt pour tout le groupe. La liste vient de ce que le serveur reçoit déjà de Jellyfin : la regarder ne lui coûte aucune requête
- **Aucune session ne peut être détournée** : le serveur ne présente jamais à Jellyfin un identifiant d'appareil venu d'un client, seulement le jeton de l'utilisateur, dont Jellyfin tire lui-même l'appareil. `TENTACLE_SESSION_CHANNEL=off` coupe le canal : les lecteurs reprennent alors leurs reports d'avant
- **Mise à jour requise** : la version minimale de serveur exigée par les applications passe à 1.19.0 (bureau 1.22.0). Les applications qui trouvent un serveur plus ancien le disent par leur bandeau de compatibilité

### EN
- **Tentacle search**: an engine run by the server for the web and desktop apps (`/api/search`). The catalogue is indexed in memory, kept up to date with every addition or removal in Jellyfin, and every answer respects the user's libraries. It answers in a few milliseconds, corrects typos (a letter too many, missing or swapped), understands titles without accents or punctuation, and also finds people, genres and studios — episodes are searched in Jellyfin
- **Web: the omnibox (⌘K or Ctrl+K) and a results page**: results with every letter, the correction shown, the rest of the title suggested in grey, a top result that plays in one click, and a page per actor, genre or studio
- **Web: a new navigation bar**: a capsule floating above the content, one tab per library, "More" for the rest. It is yours to arrange: right-click removes a tab — libraries included — and "Customize the bar" reorders by dragging, pins lists and extensions, and restores the original bar
- **Web: library, My List and My Favorites search**: clear in one click, the number of titles found, and when nothing matches, the spelling suggested by Tentacle's engine and a search across the whole server
- **Web: Watch Together**: creating a group no longer jumps straight to invitations — you land on the group (what is playing, members), then invite one or more people, whose invites stay listed as "waiting" until they get an answer
- **Web: "Back" right from the player's loading screen**: a film that is slow to start can be left with a click or Esc
- **Only movie and TV show libraries are shown**: Tentacle only plays movies and shows, yet every Jellyfin library used to appear — music, books, photos, home videos, music videos, collections, playlists, live TV, plugin channels — each with its tab, its row and an empty page. The server now leaves them out of the list it gives every app: movies, shows (anime included) and mixed libraries remain. Web, desktop, mobile and TV get it without an update; the address of a left-out library opens the not-found page
- **Closing a tab, the browser or the app stops playback on the server — even after a crash**: the Tentacle server now tracks every web and desktop playback over the connection it already holds with them. When a player disappears (tab closed, browser quit, crash, forced quit, network lost), it tells Jellyfin itself that playback stopped, at the last position received, within seconds — instead of the five minutes of ghost playback before
- **Far fewer requests to Jellyfin**: players no longer send it their position every ten seconds. The server only forwards what changes — start, pause, resume, seek, tracks, end — plus a sign of life every four minutes, the threshold Jellyfin enforces; while paused on a transcoded stream, a ping every 40 s keeps the encoder warm
- **Jellyfin's dashboard controls Tentacle players**: for each device, the server holds a Jellyfin connection and declares what the player can do — pause, resume, stop, seek, audio and subtitle tracks, and messages, which show up in the app, even during playback; a temporary message shows its countdown
- **"Live sessions" in the administration**: Jellyfin's dashboard view, dedicated to Tentacle — who is watching what, where they are to the second, how the media gets there (direct play, remux, audio transcode or transcoding — told apart by what the server actually computes: source, stream sent, hardware acceleration, reasons), with pause, resume, stop and message, every command tracked from sending to its observed effect. Every device shows its app and version ("Tentacle Desktop 1.22.0", "Tentacle Mobile 1.6.0 · iOS"): you see at a glance who is not up to date. Watch Together rooms have their own section: members, offset from the room, who transcodes what — and a message or a stop for the whole group. The list comes from what the server already receives from Jellyfin: looking at it costs Jellyfin no request
- **No session can be hijacked**: the server never presents a device identifier coming from a client to Jellyfin, only the user's token, from which Jellyfin derives the device itself. `TENTACLE_SESSION_CHANNEL=off` turns the channel off: players then go back to their previous reports
- **Update required**: the minimum server version required by the apps rises to 1.19.0 (desktop 1.22.0). Apps that find an older server say so through their compatibility banner

## [1.18.1]
### FR
- **Mise à jour requise pour le lecteur avancé du mobile** : la version minimale de serveur exigée par les applications passe à 1.18.1. L'application mobile 1.8.0 lit désormais les fichiers tels quels, sans transcodage (lecteur avancé, libmpv) — sans cette mise à jour du serveur, cette lecture est impossible. Les applications qui trouvent un serveur plus ancien le disent par leur bandeau de compatibilité

### EN
- **Update required for the mobile advanced player**: the minimum server version required by the apps rises to 1.18.1. The mobile app 1.8.0 now plays files as they are, without transcoding (advanced player, libmpv) — without this server update, that playback is impossible. Apps that find an older server say so through their compatibility banner

## [1.18.0]
### FR
- **Les intros et les génériques des épisodes se trouvent à l'oreille** : pour un épisode qu'aucun greffon ni chapitre ne décrit, le serveur écoute le début et la fin de l'épisode et de ses voisins de saison — ce qui se répète d'un épisode à l'autre est l'opening ou l'ending, retrouvé à quelques secondes près. Une seule analyse par épisode, à sa première lecture, jamais de passe de fond : Jellyfin transcode deux courts extraits audio (5 à 10 minutes chacun, en qualité voix), coupés net dès qu'on a assez entendu ; les voisins déjà écoutés sont réutilisés, et une saison de douze épisodes ne demande qu'une quinzaine d'extraits. Rien ne part pendant qu'un autre spectateur transcode une vidéo, un serveur trop lent met la fonction au repos une heure, les fichiers de plus de 25 Mbit/s sont laissés de côté, et le lecteur n'attend jamais : la réponse arrive une minute plus tard, bien avant le générique. Une scène qui continue après le générique est reconnue comme telle quand les deux voisins la confirment ; au moindre doute rien n'est posé, et les greffons gardent toujours raison
- **Un interrupteur et un compteur dans Services** : l'analyse audio est active par défaut ; l'administrateur peut la couper, voit l'outil d'empreinte trouvé sur le serveur et ce que la fonction a coûté depuis le démarrage (extraits transcodés, mégaoctets, secondes, verdicts)
- **Image Docker** : le paquet `chromaprint` (fpcalc) rejoint l'image, à côté de yt-dlp — un binaire LGPL invoqué, jamais lié. Hors Docker, un ffmpeg compilé avec chromaprint fait le même travail ; sans l'un ni l'autre, l'analyse se désactive et le dit une fois dans le journal

### EN
- **Episode intros and credits are found by ear**: for an episode no plugin or chapter describes, the server listens to the start and the end of the episode and of its season neighbours — what repeats from one episode to the next is the opening or the ending, found within a few seconds. One analysis per episode, on its first playback, never a background pass: Jellyfin transcodes two short audio excerpts (5 to 10 minutes each, voice quality), cut short as soon as enough has been heard; neighbours already heard are reused, and a twelve-episode season needs about fifteen excerpts. Nothing starts while another viewer is transcoding a video, a server that is too slow puts the feature to rest for an hour, files above 25 Mbit/s are left aside, and the player never waits: the answer arrives a minute later, long before the credits. A scene that goes on after the credits is recognized as such when both neighbours confirm it; at the slightest doubt nothing is set, and plugins always keep the last word
- **A switch and a counter in Services**: audio analysis is on by default; the administrator can turn it off, sees the fingerprint tool found on the server and what the feature has cost since startup (excerpts transcoded, megabytes, seconds, verdicts)
- **Docker image**: the `chromaprint` package (fpcalc) joins the image, next to yt-dlp — an LGPL binary invoked, never linked. Outside Docker, an ffmpeg built with chromaprint does the same job; with neither, the analysis disables itself and says so once in the log

## [1.17.3]
### FR
- **Regarder ensemble, vraiment ensemble** : la synchronisation du visionnage de groupe est refondue. La reprise après une pause est PLANIFIÉE — le serveur fixe l'instant, chaque lecteur s'y cale et démarre en avance de sa propre latence, au lieu de repartir à la réception du message, avec l'écart de réseau et de démarrage de chacun. Après un saut, la salle attend que chacun soit POSÉ sur l'image visée avant de repartir, au même instant — plus de membre qui rattrape pendant dix secondes. La dérive se corrige en continu, cinq fois par seconde, par une variation de vitesse proportionnelle et inaudible (±5 % au plus, hauteur préservée) ; un décalage franc se recale d'un seul saut. La position de chaque lecteur est lue à l'instant même, plus 250 ms plus tôt
- **Le compte à rebours d'un saut est celui de la salle** : quand un membre entre dans un passage que les réglages de l'HÔTE sautent tout seuls, c'est le serveur qui arme UN décompte pour tout le monde — en position de film, une pause le fige — et l'exécute par un saut commun. Chacun voit le même chiffre ; un clic saute tout de suite, une croix l'éteint pour tous, et rembobiner avant le passage le redemande. Un hôte sans réglages enregistrés impose les défauts
- **Les réglages de l'hôte s'appliquent enfin à la salle** : sauts de passages et enchaînement d'épisode gouvernent la séance comme prévu — ils n'arrivaient jamais aux membres, à la création du groupe comme au transfert d'hôte ou quand l'hôte les modifiait
- **L'écart de chaque membre est visible** dans le panneau du groupe : chaque lecteur envoie une balise toutes les cinq secondes, le serveur en tire son avance ou son retard sur la salle (vert sous 50 ms, ambre sous 200 ms, rouge au-delà)
- **Compatible avec les applications d'avant** : un lecteur qui ne connaît pas la nouvelle synchronisation reçoit les mêmes états et se recale comme avant ; il n'est jamais attendu dans une barrière
- **L'image du lecteur web ne se fige plus en transcodage** : revenir en arrière dans une session d'encodage faisait servir par le serveur les fichiers d'une passe précédente à côté de la nouvelle, et le décodeur s'arrêtait à leur frontière — image figée, son maintenu. Un tel saut ouvre désormais une session neuve, le passage de la lecture directe au transcodage se fait sur un élément vidéo neuf, et un décodeur qui s'arrête sans rien dire est relancé d'une recherche
- **Le lecteur web ne coupe plus le son de lui-même** : quand le navigateur refusait de lancer la lecture avec le son, le lecteur relançait en muet et posait un bouton « Appuyer pour le son » — la lecture démarrait silencieuse, parfois sans qu'on comprenne pourquoi. Désormais un refus affiche le bouton de lecture, et le geste lance la lecture avec le son ; le mode muet ne change que lorsque vous le choisissez

### EN
- **Watching together, truly together**: group-watch synchronization is rebuilt. Resuming after a pause is SCHEDULED — the server sets the instant, every player lines up on it and starts early by its own latency, instead of restarting when the message arrives, with everyone's network and start-up lag. After a seek, the room waits until everyone is SETTLED on the target frame before restarting, at the same instant — no more member catching up for ten seconds. Drift is corrected continuously, five times a second, by a proportional and inaudible speed change (±5 % at most, pitch preserved); a large gap is fixed with a single jump. Each player's position is read at that very instant, no longer 250 ms earlier
- **The skip countdown belongs to the room**: when a member enters a segment that the HOST's settings skip automatically, the server arms ONE countdown for everyone — in film position, a pause freezes it — and performs it as a shared jump. Everyone sees the same number; a click skips at once, a cross turns it off for all, and rewinding before the segment asks again. A host without saved settings imposes the defaults
- **The host's settings finally apply to the room**: segment skips and next-episode autoplay govern the session as intended — they never reached the members, at group creation, on host transfer or when the host changed them
- **Each member's offset is visible** in the group panel: every player sends a beacon every five seconds, and the server derives its lead or lag on the room (green under 50 ms, amber under 200 ms, red beyond)
- **Compatible with earlier apps**: a player that does not know the new synchronization receives the same states and realigns as before; it is never waited for in a barrier
- **The web player's picture no longer freezes while transcoding**: seeking backwards within an encoding session made the server serve files from a previous pass next to the new one, and the decoder stopped at their boundary — frozen picture, sound going on. Such a seek now opens a fresh session, switching from direct play to transcoding happens on a fresh video element, and a decoder that stops without a word is nudged by a seek
- **The web player no longer mutes itself**: when the browser refused to start playback with sound, the player retried muted and showed a "Tap for sound" button — playback started silent, sometimes without an obvious reason. A refusal now shows the play button, and the tap starts playback with sound; mute only changes when you choose it

## [1.17.2]
### FR
- **Un plafond de débit pour les téléchargements** : dans la page Téléchargements de l'administration, le serveur se voit fixer la bande passante qu'il consacre aux transferts hors ligne — un plafond pour les clients extérieurs, un autre pour le réseau local (même distinction que la lecture directe, plus une liste d'adresses à traiter comme locales, plafond ou non), chacun pouvant rester illimité. Le débit est partagé équitablement entre les comptes qui téléchargent (6 Mio/s pour deux comptes, c'est 3 Mio/s chacun ; ce qu'un compte lent n'utilise pas revient aux autres, et un compte à deux transferts partage sa part entre eux), et un changement s'applique aussitôt aux transferts en cours, sans redémarrage
- **Le réemballage en MP4 ne demande plus le droit de conversion de média** : il recopie l'image sans la recompresser, seuls les droits de transcodage de lecture le concernent — un compte sans « mode Allégé » peut désormais garder un MKV sur iPhone. Les capacités annoncent `remuxDownloads` et `audioConversion` à part, et la garde de `/api/downloads/light` suit le palier demandé
- **Qualité d'origine en MP4 pour le hors ligne mobile** : un nouveau palier `pmax` du mode Allégé copie la vidéo telle quelle (H.264/HEVC, 10 bits et HDR compris) dans un MP4 classique lisible par iPhone et iPad, et ne convertit l'audio en AAC que s'il est incompatible ; les paliers disponibles sont annoncés dans `/api/downloads/capabilities` (`lightPresets`), et un client peut choisir sa session de transcodage pour l'arrêter proprement
- **Vos réglages voyagent en direct** : la mise en page de l'accueil et les réglages de recommandation enregistrés sur un appareil arrivent aussitôt sur les autres (message `preferences:update`), sans jamais écraser ce qu'un autre appareil vient de changer
- **Sans le plugin Vigie**, le réglage « inclure les titres hors bibliothèque » est ignoré et l'interrupteur disparaît des réglages : plus de titres impossibles à ouvrir, plus de bascule sans effet — y compris quand le plugin est allumé mais que son service n'est pas encore configuré
- **Le refus d'un saut atteint tous vos appareils en visionnage de groupe** : le serveur ne transmettait pas « garder l'intro » (ni « masquer l'épisode suivant ») aux autres appareils connectés avec le même compte ; un second appareil laissait son compte à rebours partir et faisait sauter l'intro à toute la salle. Le lecteur web embarqué reçoit les mêmes correctifs que le bureau 1.21.1

### EN
- **A speed cap for downloads**: in the admin Downloads page, the server gets a bandwidth budget for offline transfers — one cap for external clients, another for the local network (same distinction as direct streaming, plus a list of addresses to treat as local, cap or not), each of which may stay unlimited. The rate is shared fairly between the accounts downloading (6 MiB/s for two accounts is 3 MiB/s each; whatever a slow account does not use goes to the others, and an account with two transfers splits its share between them), and changes apply at once to transfers in progress, with no restart
- **MP4 repackaging no longer requires the media-conversion right**: it copies the video without recompressing it, so only playback transcoding rights apply — an account without "Light mode" can now keep an MKV on iPhone. Capabilities advertise `remuxDownloads` and `audioConversion` separately, and the `/api/downloads/light` guard follows the requested tier
- **Original quality as MP4 for mobile offline**: a new `pmax` tier of the Light mode copies the video stream as is (H.264/HEVC, 10-bit and HDR included) into a regular MP4 that iPhone and iPad can play, converting audio to AAC only when incompatible; available tiers are advertised in `/api/downloads/capabilities` (`lightPresets`), and a client may pick its own transcoding session to stop it cleanly
- **Your settings travel live**: the home layout and recommendation settings saved on one device reach the others at once (`preferences:update` message), never overwriting what another device just changed
- **Without the Vigie plugin**, the "include titles outside your library" setting is ignored and its switch disappears from the settings: no more titles that cannot be opened, no more switch without effect — including when the plugin is on but its service is not configured yet
- **A skip refusal reaches all your devices in group watching**: the server did not pass "keep the intro" (nor "hide next episode") to the other devices signed in with the same account; a second device then let its countdown run and skipped the intro for the whole room. The embedded web player gets the same fixes as desktop 1.21.1

## [1.17.1]
### FR
- **Vos notes pèsent selon l'échelle des étoiles, plus selon votre moyenne** : 6,5 est le point neutre (« j'aime bien, sans plus »), un 7 n'est plus un reproche pour qui note généreusement, un 8 vaut un favori et un 10 en vaut deux et demi ; la grille de démarrage façonne enfin le profil — ses cinq titres aimés s'annulaient entre eux, aucun ne faisait graine

### EN
- **Your ratings weigh by the star scale, no longer by your average**: 6.5 is the neutral point ("liked it, nothing more"), a 7 is no longer a reproach for generous raters, an 8 is worth a favorite and a 10 two and a half; the onboarding grid finally shapes the profile — its five liked titles used to cancel each other out, none of them seeding recommendations

## [1.17.0]
### FR
- **La page Recommandations s'affiche instantanément.** Le serveur précalcule votre page en arrière-plan (une page par compte et par filtre) et la sert en une seule requête ; l'application la garde sur l'appareil et la rend d'un coup, puis la rafraîchit en silence dès que le serveur l'a reconstruite — plus de carrousels qui arrivent un par un, plus de squelette hors de la toute première visite
- **Plus jamais de page qui se vide** : un pool de recommandations passé sa fraîcheur est servi tel quel pendant qu'il se régénère, l'index de bibliothèque se remplace en fond au lieu de tomber dans une requête, et une relance en échec ne repart plus à chaque appel
- **Le filtre par plateforme est fiable** : c'est le serveur qui filtre, strictement — un titre dont la disponibilité est inconnue n'apparaît plus sous « Crunchyroll » ; les rangées se construisent depuis les titres disponibles, le carrousel suit le filtre, et un crawler de fond apprend en continu les plateformes de vos recommandations
- **Le filtre suit votre compte** d'un appareil à l'autre, et sa page est précalculée
- **Changer de filtre est instantané** : chaque plateforme a sa page précalculée en arrière-plan, le survol d'une plateforme la précharge, et l'échange n'a lieu qu'une fois les premières affiches décodées — plus de cases vides qui se remplissent
- **Chaque plateforme a son logo** : l'annuaire mondial TMDB (persisté) fournit les logos de toutes les familles — Crunchyroll et son canal Amazon ne font qu'un, OCS et Arte retrouvent les bons identifiants, Apple TV et HBO Max leurs nouveaux noms
- **La recherche d'acteurs ne fait plus la queue** derrière une génération de recommandations : les appels interactifs à TMDB passent devant ceux du fond
- **Chaque épisode se note** : étoiles dans la liste Saisons & Épisodes de la fiche et sur la fiche de l'épisode, note TMDB de l'épisode à côté (Jellyfin à défaut), et vos notes visibles dans la liste des épisodes du lecteur. Valider une note fait jaillir quelques confettis, partout où l'on note
- **La bannière repart au premier geste** : après vingt secondes sans souris ni clavier elle se fige pour laisser le GPU redescendre ; au moindre geste ou défilement, la diapositive suivante arrive aussitôt avec son fondu et son zoom
- **Une rangée ne reste plus vide après un défilement rapide** : les observateurs d'intersection ne lisaient que la première entrée de leur salve — il fallait remonter tout en haut ou recharger
- **La note reste visible au survol des cartes** de recommandation, à côté de la raison et des étoiles
- **La fiche s'ouvre depuis les recommandations et leur bannière avec sa transition**, comme depuis toute autre carte
- **Les cartes de recommandation se lancent** : au survol d'un titre présent en bibliothèque, un bouton Lecture reprend là où vous en étiez ou démarre l'épisode 1, avec la qualité (4K, HDR…) et les langues (VF, VOSTFR…) de ce qui va être lu ; les titres « à la demande » restent tels quels
- **Ma liste suit vos visionnages, pas vos clics** : marquer un titre comme vu à la main ne le retire plus de Ma liste ; il n'en sort qu'une fois réellement regardé jusqu'au bout — un film, ou le dernier épisode disponible d'une série, même encore en cours de diffusion, et quel que soit l'endroit d'où la lecture est partie. Une série sortie ainsi y revient d'elle-même dès qu'un nouvel épisode arrive, jamais si vous l'avez retirée vous-même — le serveur mémorise ces sorties et remet la série à l'arrivée d'un épisode
- **« Pour vous » est le même sur l'accueil et sur la page Recommandations** : l'accueil lit la page de votre filtre de plateformes — le carrousel « Sélectionné pour vous » aussi — et la rangée est entière des deux côtés : le carrousel ne lui prend plus ses premiers titres, il en tire cinq au hasard, d'autres à chaque visite
- **Seuls les titres sortis sont recommandés** : un film au moins en salles, une série déjà diffusée — plus de titres annoncés dans les rangées, le carrousel ou les tendances
- **Le filtre de plateformes vaut aussi pour l'accueil** : une puce à côté du titre de la première rangée de recommandations montre les plateformes actives et le retire d'une croix — du compte, donc aussi sur la page Recommandations et les autres appareils
- **« Rangées de l'accueil » propose tout** : « Mes favoris » et chaque rangée permanente de recommandation — Tendances, « Ce que les utilisateurs de Tentacle regardent », « Les mieux notés de votre bibliothèque » comprises — et seulement celles que ce serveur sait servir ; l'ordre et les rangées choisis s'appliquent sur toutes les plateformes, mobile et téléviseur compris
- **Sans clé TMDB, l'accueil garde des recommandations** — le pouls des utilisateurs et les mieux notés de la bibliothèque prennent la place de « Pour vous » — et l'admin voit un bandeau sur toutes les pages jusqu'à la clé posée ; les autres comptes ne voient rien
- **« Les mieux notés de votre bibliothèque » ferme la page Recommandations** de tous les profils, riches compris
- **Les tickets de support deviennent un tableau** : une colonne par statut, la fiche en volet latéral, un lien direct depuis chaque notification ; l'admin déplace les cartes d'une colonne à l'autre et supprime un ou plusieurs tickets ; l'auteur peut fermer le sien en disant pourquoi
- **Toute la vie d'un ticket notifie** : nouveau ticket, réponse ou fermeture par l'auteur pour les administrateurs ; réponse et changement de statut pour l'auteur — la cloche se met à jour à l'instant, sur toutes les pages, et le téléphone reçoit un push
- **Les tickets vivent sept jours** : un ticket résolu sans nouvelle passe en fermé au bout d'une semaine, un ticket fermé quitte le tableau une semaine plus tard
- **La page Thème de l'admin disparaît** : plus de thèmes saisonniers, de couleurs de marque ni de CSS personnalisé — l'apparence vit dans l'application
- **Plus d'interrupteur serveur d'auto-play** : les réglages de lecture de chaque compte décident seuls
- Compatibilité : les clients ne se mettent à jour que si le serveur est en 1.17.0 ou plus (les anciennes routes restent servies depuis la page précalculée)

### EN
- **The Recommendations page shows up instantly.** The server precomputes your page in the background (one per account and per filter) and serves it in a single request; the app keeps it on the device, renders it at once, then refreshes it silently as soon as the server has rebuilt it — no more rows arriving one by one, no skeleton beyond the very first visit
- **The page never empties anymore**: a recommendation pool past its freshness is served as is while it regenerates, the library index is replaced in the background instead of falling into a request, and a failed relaunch no longer restarts on every call
- **The platform filter is reliable**: the server filters, strictly — a title with unknown availability no longer shows up under "Crunchyroll"; rows are built from the available titles, the billboard follows the filter, and a background crawler keeps learning the platforms of your recommendations
- **The filter follows your account** across devices, and its page is precomputed
- **Switching filters is instant**: every platform gets its page precomputed in the background, hovering a platform prefetches it, and the swap only happens once the first posters are decoded — no more empty cards filling in
- **Every platform has its logo**: the persisted worldwide TMDB directory provides logos for every family — Crunchyroll and its Amazon channel are one, OCS and Arte get their right ids back, Apple TV and HBO Max their new names
- **Actor search no longer queues** behind a recommendation generation: interactive TMDB calls go first
- **Every episode can be rated**: stars in the Seasons & Episodes list of the detail page and on the episode page, the TMDB episode score next to them (Jellyfin as a fallback), and your ratings shown in the player's episode list. Validating a rating throws a few confetti, wherever you rate
- **The banner resumes at the first gesture**: after twenty seconds without mouse or keyboard it freezes to let the GPU rest; at the slightest gesture or scroll, the next slide arrives at once with its fade and zoom
- **A row no longer stays empty after a fast scroll**: intersection observers only read the first entry of their batch — you had to scroll back to the top or reload
- **The rating stays visible while hovering** recommendation cards, next to the reason and the stars
- **The details page opens from recommendations and their banner with its transition**, as from any other card
- **Recommendation cards can be played**: hovering a title in your library shows a Play button that resumes where you left off or starts episode 1, with the quality (4K, HDR…) and languages (VF, VOSTFR…) of what will play; "on demand" titles are unchanged
- **My List follows what you watch, not what you click**: marking a title watched by hand no longer removes it from My List; it only leaves once actually watched to the end — a movie, or the last available episode of a series, even one still airing, wherever playback was started from. A series that left this way comes back on its own as soon as a new episode arrives, never if you removed it yourself — the server remembers those exits and puts the series back when an episode arrives
- **"For you" is the same on the home and on the Recommendations page**: the home reads the page of your platform filter — the "Picked for you" billboard too — and the row is complete on both sides: the billboard no longer takes its first titles, it draws five at random, different ones on every visit
- **Only released titles are recommended**: a movie at least in theaters, a series already aired — no more announced titles in the rows, the billboard or the trends
- **The platform filter also applies to the home**: a chip next to the title of the first recommendation row shows the active platforms and removes the filter with a cross — from the account, hence on the Recommendations page and the other devices as well
- **"Home rows" offers everything**: "My favorites" and every permanent recommendation row — Trending, "What Tentacle users are watching", "Top rated in your library" included — and only those this server can serve; the chosen order and rows apply on every platform, mobile and TV included
- **Without a TMDB key, the home keeps recommendations** — the users' pulse and the library's top rated take the place of "For you" — and the admin sees a banner on every page until the key is set; other accounts see nothing
- **"Top rated in your library" closes the Recommendations page** for every profile, rich ones included
- **Support tickets become a board**: one column per status, the ticket in a side panel, a direct link from every notification; the admin drags cards between columns and deletes one or several tickets; the author can close their own, saying why
- **A ticket's whole life notifies**: new ticket, reply or closing by the author for administrators; reply and status change for the author — the bell updates instantly, on every page, and the phone gets a push
- **Tickets live seven days**: a resolved ticket without news becomes closed after a week, a closed ticket leaves the board a week later
- **The admin Theme page is gone**: no more seasonal themes, brand colors or custom CSS — the look lives in the app
- **No more server-side auto-play switch**: each account's playback settings decide alone
- Compatibility: clients require server 1.17.0 or newer (the old routes are still served from the precomputed page)

## [1.16.0]
### FR
- **Les recommandations arrivent.** Un moteur complet construit votre profil de goût sur vos vus, vos favoris et vos notes, et sert des rangées à votre goût : « Pour vous », « Disponible dans votre bibliothèque », « À découvrir », « Parce que vous avez aimé… », « Avec {acteur} », « Les utilisateurs de Tentacle regardent aussi », « Sortir de votre zone de confort »
- **Les animés comptent enfin** : les séries suivies pèsent selon leurs épisodes et deviennent des graines, une rangée « Animés pour vous » et une part d'animés dans « Pour vous » pour ceux qui en regardent — rien ne change pour les autres
- **L'accueil assume la personnalisation** : la bannière « Sélectionné pour vous » et la rangée « Pour vous » sont actives d'entrée — et tant que la reco n'a rien à montrer, la bannière de reprise garde sa place
- **La page Recommandations n'est plus jamais vide** : les Tendances, « Ce que les utilisateurs de Tentacle regardent » et les mieux notés de votre bibliothèque tiennent la scène pendant que votre profil se calcule — un bandeau dit toujours ce qui se passe
- **La clé TMDB active tout** : posée dans Admin → Métadonnées, elle déclenche le calcul des recommandations de tous les comptes en arrière-plan ; absente, la page reste utile — contenu général, et l'admin voit où poser sa clé
- **Dites-nous ce que vous aimez** : à la première visite, une grille de titres de votre bibliothèque amorce votre profil en cinq choix — elle ne s'impose qu'une seule fois
- **Noter, partout** : des étoiles au survol de n'importe quelle affiche, la note globale sur les cartes, vos notes synchronisées vers TMDB — et l'affiche de fin d'épisode se note désormais, le décompte s'interrompt le temps du geste
- **Vos acteurs** : aimez un acteur ou un réalisateur, des rangées « Avec … » naissent de vos choix — gérées au contact des rangées, portraits compris
- **Filtres par plateforme** : un menu avec les logos de vos services (l'annuaire complet de votre région, Crunchyroll et ADN compris) filtre les recommandations selon vos abonnements
- **La qualité « Auto »** : l'app mesure le débit réel vers le serveur — si la connexion ne porte pas le fichier, un palier adapté prend le relais, badge « Auto » au sélecteur et message discret ; votre choix manuel prime toujours
- **La barre de navigation montre son débordement** : fondu de bord, flèches discrètes et molette quand la fenêtre est étroite — plus d'entrée inatteignable
- **Partagez vos coups de cœur** : la page Favoris fabrique un lien public de vos titres likés
- **« L'Étreinte »** : le nouveau logo enlace l'écran — mascotte, splash et favicon suivent
- **La liste d'épisodes du lecteur s'ouvre sur l'épisode courant**
- **Lecture : plus de piste Dolby copiée vers le HLS fMP4** — l'initialisation sortait sans codec et la lecture échouait
- **Réglages → Personnalisation** : l'accueil se compose (rangées, bandeau principal), l'équilibre entre valeurs sûres et découvertes se règle, ainsi que l'inclusion des titres hors bibliothèque (Vigie), les recommandations communautaires et le partage de votre historique (opt-out), les acteurs favoris et la remise à zéro du profil
- **Admin → Métadonnées** : clé TMDB validée avant d'être stockée et région des plateformes se règlent depuis l'admin — plus seulement par variables d'environnement
- **Noter ou écarter un titre le retire aussitôt des rangées**, et la raison « En anglais » disparaît (elle désignait la langue originale TMDB, trompeuse en VF)
- **Vos favoris et vos séries entamées ne sont plus recommandés** : un favori reste une graine, une série entamée vit dans « Reprendre » ; les graines des rangées « Parce que vous avez aimé » tournent chaque jour
- **Un compte avec un historique ne subit plus la grille de démarrage** — réservée aux comptes vierges, avec 60 titres répartis par genre au lieu de 30 triés par note
- **« Bibliothèque seule » tient parole** : Vigie désactivée, aucune rangée ne sert de titre hors bibliothèque, et changer ce réglage recalcule le pool
- **Un lien de partage public n'expose plus l'historique du propriétaire** : la fiche publique d'un titre renvoyait l'objet Jellyfin brut, dates de visionnage et position de lecture comprises
- **Le recalcul communautaire immédiat devient une action admin** : n'importe quel compte pouvait relancer ce chantier en boucle
- Sur l'accueil par défaut, vos bibliothèques passent avant « Déjà visionné » ; hors ligne, « Réessayer » montre qu'il essaie

### EN
- **Recommendations are here.** A full engine builds your taste profile from what you watch, favorite and rate, and serves rows to match: "For you", "Available in your library", "Worth discovering", "Because you liked…", "With {actor}", "Tentacle users also watch", "Step outside your comfort zone"
- **Anime finally counts**: followed series weigh by episodes watched and become seeds, an "Anime for you" row and a share of anime in "For you" for those who watch it — nothing changes for anyone else
- **The home screen embraces personalization**: the "Picked for you" banner and the "For you" row are on by default — and while recommendations have nothing to show, the resume banner keeps its place
- **The Recommendations page is never empty again**: Trending, "What Tentacle users are watching" and your library's top rated hold the stage while your profile is computed — a banner always says what's happening
- **The TMDB key switches everything on**: set in Admin → Metadata, it triggers background computation for every account; without it the page stays useful — general content, and the admin sees where to add the key
- **Tell us what you like**: on your first visit, a grid of titles from your library seeds your profile in five picks — it only imposes itself once
- **Rate anywhere**: stars on hover over any poster, the global rating on cards, your ratings synced to TMDB — and the end-of-episode poster can now be rated, the countdown pauses for the gesture
- **Your actors**: like an actor or a director and "With …" rows grow from your picks — managed right next to the rows, portraits included
- **Platform filters**: a menu with your services' logos (the full directory for your region, Crunchyroll and ADN included) filters recommendations by your subscriptions
- **"Auto" quality**: the app measures the real bandwidth to your server — when the connection can't carry the file, a suitable tier takes over, with an "Auto" badge in the selector and a discreet message; your manual choice always wins
- **The navigation bar shows its overflow**: edge fade, discreet arrows and mouse-wheel scrolling in narrow windows — no more unreachable entries
- **Share your favorites**: the Favorites page builds a public link of your liked titles
- **"The Embrace"**: the new logo hugs the screen — mascot, splash and favicon follow
- **The player's episode list opens on the current episode**
- **Playback: no more Dolby track copied into HLS fMP4** — the init segment came out without a codec and playback failed
- **Settings → Personalization**: compose your home (rows, main banner), set the balance between safe bets and discoveries, whether to include titles outside your library (Vigie), community recommendations and the sharing of your history (opt-out), favorite actors and a profile reset
- **Admin → Metadata**: the TMDB key (validated before being stored) and the platform region are set from the admin — no longer only through environment variables
- **Rating or dismissing a title removes it from the rows at once**, and the "In English" reason is gone (it named the TMDB original language, misleading for a dubbed copy)
- **Your favorites and started series are no longer recommended**: a favorite stays a seed, a started series lives in "Resume"; the seeds of the "Because you liked" rows rotate daily
- **An account with a history no longer gets the onboarding grid** — reserved for fresh accounts, with 60 titles spread by genre instead of 30 sorted by rating
- **"Library only" keeps its word**: with Vigie off, no row serves a title outside the library, and changing the setting recomputes the pool
- **A public share link no longer exposes the owner's history**: the public page of a title returned the raw Jellyfin object, watch dates and playback position included
- **The immediate community recompute becomes an admin action**: any account could hammer that job in a loop
- On the default home, your libraries come before "Already watched"; offline, "Retry" shows that it is trying

## [1.15.1]
### FR
- **L'affiche de fin d'épisode a été redessinée** : la même pastille blanche que les boutons du lecteur, le temps restant montré dans le geste « Lire maintenant », un fond en dégradés qui laisse respirer la bannière de la série
- **Écarter la fiche « à suivre » pendant le générique ne supprime plus l'affiche de fin.** À la toute fin de l'épisode, elle paraît avec un décompte neuf — refuser une vignette sur l'image n'a jamais voulu dire renoncer à la suite
- **La fin d'une lecture ne laisse plus d'image figée.** Fermer l'affiche ramène à la fiche du média — et un film ou un dernier épisode y retournent tout seuls
- **Sauter jusqu'à la fin vaut la fin.** Un +30 s qui dépasse le générique — ou la poignée relâchée sur le bord — termine la lecture et fait paraître l'affiche de fin
- **L'affiche de fin se règle**, dans Réglages > Lecture > À la fin d'un épisode : sa bascule, son aperçu vivant — et le serveur conserve ce choix avec les autres réglages du compte
- **En séance Watch Together, un refus n'éteint plus l'écran des autres** : le décompte de la salle s'annule, l'affiche reste une proposition, et chacun peut encore lancer la suite

### EN
- **The end-of-episode poster has been redesigned**: the same white pill as the player buttons, the time left shown inside the "Play now" gesture, a background of gradients that lets the series banner breathe
- **Dismissing the "up next" card during the credits no longer removes the end poster.** At the very end of the episode it appears with a fresh countdown — refusing a thumbnail on the picture never meant giving up on what's next
- **The end of playback no longer leaves a frozen frame.** Closing the poster returns to the details page — and a film or a final episode goes back there on its own
- **Skipping to the end IS the end.** A +30s that overshoots the credits — or the handle released on the edge — ends playback and brings up the end poster
- **The end poster is now yours to set**, under Settings > Playback > At the end of an episode: its own switch, a live preview — and the server keeps that choice with the account's other playback settings
- **In a Watch Together session, one refusal no longer clears everyone's screen**: the room's countdown is cancelled, the poster stays as an offer, and anyone can still start what's next

## [1.15.0]
### FR
- **Le saut vers la scène post-générique tombe juste.** Il arrivait jusqu'à dix secondes APRÈS le début de la scène — les premières secondes étaient perdues. Il atterrit désormais sur la dernière image du générique : on ne rate plus rien
- **Les fausses détections ne font plus de fausses promesses.** Un bouton « post-générique » pouvait paraître alors que l'épisode continue sous les crédits, un « Passer l'intro » se poser sur l'épilogue quand l'opening y est rejoué, un défilement de cast très dense passer pour une scène (« Avatar : la voie de l'eau ») — et la scène très sombre d'« Iron Man », elle, n'était jamais trouvée. Chaque cas est réglé, sur relevés réels : un passage n'est une scène que s'il en porte la preuve, et le stinger collé à la fin du fichier se repêche
- **Le bouton paraît dès les cartes illustrées sombres d'un générique** (« Captain America : Brave New World »), plus seulement à l'arrivée du défilement noir
- **« Reprendre la lecture » montre l'image exacte où vous vous êtes arrêté** — la même sur tous vos appareils — au lieu de l'affiche de l'épisode
- **Un film n'affiche plus « Terminer la lecture ».** Un bouton ne paraît que s'il y a une scène post-générique à rejoindre ; sinon le générique se joue, et l'écran de fin arrive tout seul
- **Les panneaux du lecteur passent au-dessus des boutons de saut** : le choix des pistes s'ouvrait SOUS la pilule « Passer l'intro » quand les deux se montraient ensemble
- **La section d'administration dit ce que Tentacle détecte lui-même** — générique de fin et scène post-générique, lus dans les vignettes — au lieu d'affirmer qu'il ne détecte rien
- **Le client du téléviseur LG ne devient plus muet après un build interrompu** : un répertoire de build vide masquait jusqu'à la page de diagnostic

### EN
- **The jump to the post-credit scene lands on the mark.** It used to arrive up to ten seconds AFTER the scene had started — its first seconds were lost. It now lands on the last frame of the credits: nothing is missed any more
- **False detections no longer make false promises.** A “post-credit scene” button could appear while the episode carries on under the credits, a “Skip intro” could sit on the epilogue when the opening theme is replayed there, an unusually dense cast crawl could pass for a scene (“Avatar: The Way of Water”) — and Iron Man's very dark scene was never found at all. Each case is fixed, against real measurements: a passage only counts as a scene when it carries proof of one, and a stinger glued to the end of the file is salvaged
- **The button now shows from the dark illustrated title cards of the credits** (“Captain America: Brave New World”), not only once the black crawl arrives
- **“Continue watching” shows the exact frame where you stopped** — the same on all your devices — instead of the episode artwork
- **A film no longer shows “End playback”.** A button only appears when there is a post-credit scene to reach; otherwise the credits play out, and the end screen arrives on its own
- **The player panels now sit above the skip buttons**: the track picker used to open UNDER the “Skip intro” pill when both were on screen
- **The admin section now says what Tentacle detects on its own** — closing credits and post-credit scenes, read from the thumbnails — instead of claiming it detects nothing
- **The LG TV client no longer goes silent after an interrupted build**: an empty build directory used to hide even the diagnostic page

## [1.14.0]
### FR
- **L'épisode qu'on vient de terminer est enfin coché sur la fiche de la série.** On finissait un épisode, on ouvrait la fiche, et il y restait marqué non vu — la liste ne se rafraîchissait qu'au bout de plusieurs minutes
- **Le menu de vitesse de lecture a une croix pour se fermer**, et ne s'ouvre plus par-dessus la liste des épisodes ou le choix des pistes : un seul panneau à la fois
- **Le carrousel « Prochains épisodes » ne propose plus un épisode situé EN ARRIÈRE de votre dernière lecture.** Quand le serveur en désigne un, la suite réelle est recalculée
- **L'épisode suivant est celui d'APRÈS celui que vous venez de regarder.** Commencer une saison par son épisode 6 proposait « suivant : épisode 1 », parce que tout épisode non vu comptait comme un trou à combler ; et remettre un épisode en « non lu » le faisait revenir en tête. La fiche, le carrousel « Prochains épisodes » et le lecteur suivent désormais la même règle — votre dernière lecture — et la fin d'une saison enchaîne sur le premier épisode de la suivante
- **Une invitation à regarder ensemble s'ouvre d'elle-même quand vous êtes à l'accueil** : il ne reste qu'à accepter. Ailleurs elle ne vous interrompt pas — le logo Watch Together porte désormais le NOMBRE d'invitations en attente
- **L'habillage du lecteur ne se pose plus sur l'écran de chargement** : la barre de commandes s'affichait pendant l'attente, invisible mais cliquable, avec une progression à zéro qui ne mesurait rien
- **Plusieurs surbrillances ne se peignaient plus** : la vitesse de lecture sélectionnée, la piste audio ou de sous-titres choisie, l'épisode en cours dans la liste, l'anneau des vignettes d'acteur. Un défaut d'assemblage des couleurs du thème les effaçait en silence
- **Les passages d'un épisode sont désormais résolus par le SERVEUR**, une fois pour toutes les applications : générique de début, résumé, générique de fin, aperçu. Il lit `MediaSegments`, les greffons de détection et, à défaut, vos chapitres nommés — le client ne devine plus rien
- **Les réglages de lecture suivent le COMPTE** et non l'appareil : ce que vous posez sur l'ordinateur vaut sur le téléphone et devant la télévision. Vos anciens réglages d'appareil sont repris automatiquement la première fois
- **Chaque passage se règle** dans Réglages > Lecture : proposer un bouton, passer tout seul, ou ne rien faire, avec le délai du saut automatique et l'affichage du décompte
- **Trois réglages de fin d'épisode, vraiment indépendants** : afficher la fiche « à suivre », afficher son décompte, enchaîner tout seul. Couper le décompte ne fait plus disparaître la fiche
- **Un écran de fin sur le web**, qui n'en avait aucun
- **Une nouvelle section d'administration** liste les greffons de détection des passages : sans l'un d'eux, aucun bouton de saut ne peut apparaître, et rien ne le disait
- **En séance partagée**, refuser un saut se propage avec le passage concerné : refuser le résumé n'éteint plus le décompte d'intro de vos invités
### EN
- **The episode you have just finished is at last ticked on the series page.** You finished an episode, opened the page, and it still showed as unwatched — the list only refreshed after several minutes
- **The playback speed menu has a cross to close it**, and no longer opens on top of the episode list or the track picker: one panel at a time
- **The "Up next" carousel no longer offers an episode that sits BEHIND your last viewing.** When the server points at one, the real successor is worked out instead
- **The next episode is the one AFTER what you just watched.** Starting a season at episode 6 used to offer "next: episode 1", because every unwatched episode counted as a gap to fill; and marking an episode unwatched brought it back to the front. The details page, the "Up next" carousel and the player now follow the same rule — your last viewing — and the end of a season carries on to the first episode of the next
- **A Watch Together invitation opens on its own when you are on the home screen**: all that is left is to accept. Elsewhere it does not interrupt you — the Watch Together icon now carries the NUMBER of pending invitations
- **The player controls no longer sit on top of the loading screen**: the control bar showed during the wait, invisible but clickable, with a progress bar at zero that measured nothing
- **Several highlights had stopped being painted**: the selected playback speed, the chosen audio or subtitle track, the current episode in the list, the ring on cast portraits. A flaw in how theme colours were assembled was silently dropping them
- **Passages within an episode are now resolved by the SERVER**, once for every app: opening titles, recap, closing credits, preview. It reads `MediaSegments`, the detection plugins and, failing that, your named chapters — the client no longer guesses anything
- **Playback settings follow the ACCOUNT** rather than the device: what you set on the computer applies on the phone and in front of the television. Your previous per-device settings are carried over the first time
- **Every passage can be set** under Settings > Playback: offer a button, skip on its own, or do nothing, with the automatic skip delay and the countdown display
- **Three end-of-episode settings, genuinely independent**: show the “up next” card, show its countdown, play the next episode on its own. Turning the countdown off no longer hides the card
- **An end screen on the web**, which had none
- **A new administration section** lists the passage-detection plugins: without one of them no skip button can ever appear, and nothing said so
- **In a shared session**, refusing a skip now travels with the passage concerned: refusing a recap no longer cancels your guests' intro countdown

## [1.13.0]
### FR
- **Deux nouveaux réglages de fin d'épisode**, dans Réglages > Lecture, sur le web comme sur le téléviseur LG. « Proposer l'épisode suivant » gouverne la petite fiche du générique ; « Enchaîner tout seul » gouverne le compte à rebours, sur la fiche comme sur l'écran de fin. Coupez le second et rien ne démarre sans vous : la fiche et l'écran de fin restent affichés, simplement sans décompte. Les deux valent par appareil, et fonctionnent hors ligne comme en séance partagée
- **« Passer l'intro automatiquement » est désormais activé d'origine.** Si vous l'aviez éteint, il le reste
- **Le saut d'intro ne part plus pendant le chargement.** La pilule « Passer l'intro » apparaissait par-dessus l'écran de chargement et le saut se déclenchait à l'instant du lancement, sur une vidéo qui n'avait pas encore d'image
- **La conversion vidéo est libérée même si vous quittez pendant le chargement.** Le serveur gardait un encodage vivant — et ses fichiers temporaires — quand on ressortait d'une vidéo avant sa première image
- **Sur le téléviseur LG, on voit enfin quel réglage est actif.** Les boutons de la page Lecture — langue de l'interface comprise — ne se distinguaient qu'au focus : rien n'indiquait lequel des deux choix était en vigueur
### EN
- **Two new end-of-episode settings**, under Settings > Playback, on the web and on the LG television alike. "Offer the next episode" governs the small card shown over the closing credits; "Play the next episode on its own" governs the countdown, on the card and on the end screen alike. Turn the second off and nothing starts without you: the card and the end screen still appear, simply without a countdown. Both are per device, and work offline as well as in a shared session
- **"Skip the intro automatically" is now on out of the box.** If you had turned it off, it stays off
- **Intro skipping no longer fires during loading.** The "Skip intro" pill used to appear over the loading screen and the skip triggered the moment playback was launched, on a video that had no picture yet
- **The video conversion is released even if you leave while it loads.** The server used to keep an encoding alive — and its temporary files — when you left a video before its first frame
- **On the LG television, you can finally see which setting is active.** The buttons on the Playback page — interface language included — were only distinguishable by focus: nothing showed which of the two choices was in force

## [1.12.9]
### FR
- **Tous les téléviseurs redemandent leur code de jumelage.** La mise à jour qui arrive sur Android TV, Apple TV et LG repart d'un jumelage neuf : chaque téléviseur revient de lui-même sur l'écran de code, sans qu'il faille aller le révoquer un par un. Le serveur porte désormais une « époque de jumelage » qu'il suffira d'incrémenter pour redemander la même chose lors d'une prochaine mise à jour
- **Vos téléviseurs portent enfin leur nom.** Dans Réglages > Sécurité, la liste des appareils jumelés affichait « TV », « TV », « TV » — impossible de savoir lequel révoquer. Elle affiche maintenant « LG TV », « Apple TV » ou « Android TV », et numérote les homonymes quand deux téléviseurs de la même marque sont sur le même compte. Rien à faire : le nom se remplit au premier écran affiché après le jumelage
- **Le lecteur peut passer l'intro tout seul.** Nouveau réglage dans Réglages > Lecture, éteint par défaut : quand une série signale son générique de début, il est passé au bout de trois secondes. Une croix discrète, pendant le décompte, garde l'intro sur l'épisode en cours

### EN
- **Every television asks for its pairing code again.** The update landing on Android TV, Apple TV and LG starts from a fresh pairing: each television returns to the code screen on its own, with no need to revoke them one by one. The server now carries a "pairing epoch" that only needs incrementing to ask the same again on a future update
- **Your televisions finally carry their name.** Under Settings > Security, the list of paired devices read "TV", "TV", "TV" — there was no telling which one to revoke. It now reads "LG TV", "Apple TV" or "Android TV", and numbers duplicates when two televisions of the same make sit on one account. Nothing to do: the name fills in on the first screen shown after pairing
- **The player can skip the intro on its own.** A new setting under Settings > Playback, off by default: when a series marks its opening titles, they are skipped after three seconds. A discreet cross, during the countdown, keeps the intro on the episode you are watching

## [1.12.8]
### FR
- **Ouvrir un film depuis le catalogue d'un plugin ne fait plus clignoter sa fiche.** Le bouton « Regarder » d'une fiche Vigie amenait bien sur la page du média, mais celle-ci rejouait toute son animation d'ouverture — fondu de la bannière, dézoom, montée du texte — par-dessus un écran qui venait de se vider : l'image apparaissait, disparaissait, revenait. Une page de plugin vit dans un cadre isolé, elle ne peut pas passer le relais à l'animation d'ouverture comme le fait une vignette de l'application ; la fiche se pose donc d'emblée dans son état final, exactement comme au retour du lecteur
- **Et la barre du haut reste utilisable en arrivant.** Une fiche de plugin assombrit et floute le bandeau de Tentacle le temps de son affichage. Il n'était jamais remis au net quand on quittait le plugin depuis cette fiche : la barre restait floue et ne répondait plus au clic — jusqu'au rechargement complet de la page

### EN
- **Opening a film from a plugin's catalogue no longer makes its detail page flicker.** The "Watch" button on a Vigie sheet did take you to the media page, but that page replayed its whole opening animation — banner fade, zoom-out, text rising — over a screen that had just emptied: the image appeared, vanished, came back. A plugin page lives in an isolated frame and cannot hand over to the opening animation the way an in-app thumbnail does; the detail page now lands straight in its final state, exactly as it does when returning from the player
- **And the top bar stays usable on arrival.** A plugin sheet dims and blurs the Tentacle bar while it is shown. It was never restored when you left the plugin from that sheet: the bar stayed blurred and stopped responding to clicks — until a full page reload

## [1.12.7]
### FR
- **Changer de piste audio fonctionne enfin sur le téléviseur LG.** En lecture directe, choisir une piste que la dalle ne sait pas ouvrir — un TrueHD Atmos, par exemple — ne faisait strictement rien : ni bascule, ni message, le film restait dans la langue précédente. Le lecteur demande désormais la piste au serveur quand il ne peut pas la fournir lui-même
- **Et l'image y garde son Dolby Vision.** Le remux qui apporte la nouvelle piste audio passe par un conteneur qui préserve les métadonnées Dolby ; l'image reste copiée telle quelle, seul l'audio est converti — en E-AC3, le format que les barres de son reçoivent en Dolby plutôt qu'en son décodé
- **Le texte ne se chevauche plus sur le téléviseur.** Les titres des bandes-annonces d'une fiche débordaient de leur vignette sur les deux voisines — dix-huit chevauchements sur une seule page. Un bouton se dispose maintenant comme n'importe quelle autre boîte, ce qui rend leur effet aux coupures de texte
- **Les rangées d'une bibliothèque respirent.** Elles se recouvraient de onze pixels sur le téléviseur : la hauteur d'une rangée était supposée au lieu d'être mesurée, et toute typographie plus grande la démentait. Le même défaut apparaissait sur le web dès qu'un titre passait sur deux lignes
- La bannière d'une bibliothèque emprunte exactement le même rendu que celle de l'accueil : mêmes voiles, même qualité d'image, un dégradé de moins. Les deux avaient dérivé l'une de l'autre, et l'écart se voyait surtout sur les dalles plus anciennes
- **On peut défiler à la télécommande à pointeur.** Viser le bas ou le côté de l'écran fait défiler la page, doucement en effleurant le bord, vite en s'y collant — comme le fait webOS lui-même. Le curseur ne vole plus le focus pendant le défilement
- Les tailles de texte ne dépendent plus de la génération du téléviseur : elles sont calculées une fois pour toutes, à la construction
- **Se déconnecter du site web ne coupe plus les téléviseurs.** Le jeton de lecture était partagé entre le navigateur qui avait jumelé la TV et la TV elle-même : une simple déconnexion web privait tous les téléviseurs du compte de leur lecture directe et de leur sauvegarde de progression
- **Le jumelage survit à tout, sauf à sa révocation.** Le secret qui signe les jumelages ne peut plus être régénéré par accident au démarrage du serveur (ce qui invalidait tous les appareils d'un coup), un refus passager du serveur ne déconnecte plus un téléviseur, et la révocation volontaire d'un appareil est désormais poussée en direct — le téléviseur webOS se coupe immédiatement, même en pleine lecture
- Le téléviseur LG dit désormais quand une vidéo est illisible (message éphémère) au lieu d'échouer en silence, choisir une qualité y force réellement le palier demandé, la qualité se réduit d'elle-même quand le débit mesuré ne porte pas le fichier, et l'écran ne se met plus en veille pendant une lecture

### EN
- **Switching the audio track finally works on the LG TV.** In direct play, picking a track the panel cannot open — a TrueHD Atmos, for instance — did nothing at all: no switch, no message, the film stayed in the previous language. The player now asks the server for the track when it cannot supply it itself
- **And the picture keeps its Dolby Vision.** The remux that brings the new audio track goes through a container that preserves the Dolby metadata; the picture is still copied as-is, only the audio is converted — to E-AC3, the format soundbars receive as Dolby rather than as decoded sound
- **Text no longer overlaps on the TV.** Trailer titles on a detail page spilled out of their thumbnail onto both neighbours — eighteen overlaps on a single page. A button now lays out like any other box, which gives text truncation its effect back
- **Library rows have room to breathe.** They overlapped by eleven pixels on the TV: row height was assumed rather than measured, and any larger typography proved it wrong. The same flaw showed on the web as soon as a title wrapped to two lines
- A library banner now renders exactly like the home one: same veils, same image quality, one gradient fewer. The two had drifted apart, and the gap showed most on older panels
- **You can scroll with a pointer remote.** Aiming at the bottom or side of the screen scrolls the page, slowly when grazing the edge and fast when hugging it — the way webOS itself does. The cursor no longer steals focus while scrolling
- Text sizes no longer depend on the TV generation: they are computed once and for all, at build time
- **Signing out of the website no longer cuts TVs off.** The playback token was shared between the browser that paired the TV and the TV itself: a simple web sign-out deprived every TV on the account of direct streaming and progress saving
- **Pairing survives everything except its revocation.** The secret that signs pairings can no longer be regenerated by accident at server startup (which invalidated every device at once), a transient server refusal no longer disconnects a TV, and deliberately revoking a device is now pushed live — the webOS TV cuts off immediately, even mid-playback
- The LG TV now says when a video can't be played (ephemeral message) instead of failing silently, picking a quality there actually enforces the chosen preset, quality lowers itself when the measured throughput can't carry the file, and the screen no longer sleeps during playback

## [1.12.6]
### FR
- Les pages ouvertes par un plugin s'affichent enfin dans la police de l'application. Elles tournaient en police système, ce qui les faisait détonner sur chaque écran
- Les pages apportées par un plugin peuvent être retirées de la barre de navigation depuis le menu « Bibliothèques » — elles y figurent par défaut
- Le raccourci de recherche affiche ⌘K sur Mac au lieu de « Ctrl+K » ; les deux fonctionnaient déjà, seul l'affichage était faux
- Une page de plugin reçoit le clavier dès son ouverture : ⌘K y ouvre sa propre recherche au lieu de la recherche globale
- Le README indique clairement que Tentacle TV n'est pas affilié au projet Jellyfin
- **La recherche retrouve les titres ponctués.** « Spider Man » ne rendait rien du tout, alors que « Spider-Man » rendait sept films : le serveur compare le terme au titre en ignorant la casse et les accents, mais pas les tirets ni les apostrophes. La recherche réessaie désormais d'elle-même quand une saisie ne donne rien, puis reclasse les résultats sur ce qui a réellement été tapé — « destin dun heros » ne rend que son film, pas tout ce qui contient « destin ». Une recherche qui aboutissait déjà part toujours en une seule requête et ressort dans le même ordre qu'avant
- La même correction s'applique aux listes que l'on filtre en tapant : utilisateurs de l'administration, invitations, genres d'une bibliothèque et catalogue hors ligne. « jean luc » y retrouve « Jean-Luc »
- **Une affiche absente n'est plus tenue pour définitivement absente.** Quatre bannières masquaient l'image en écrivant directement dans la page, hors du contrôle de l'application : celle qui suivait héritait du masquage, et une affiche récupérée entre-temps ne réapparaissait jamais. Même défaut sur les cartes, recyclées au défilement — un simple ralentissement du serveur condamnait des affiches parfaitement valides
- Les hubs de l'accueil mémorisés pour un démarrage instantané ne réaffichent plus leurs cases vides sans rien redemander : une réponse à trous est affichée tout de suite, puis rafraîchie dans la foulée. Le fond d'une bibliothèque interrogée pendant une coupure n'est plus figé pour toute la session
- Le champ de recherche du panneau d'assistance interrogeait le serveur à chaque caractère tapé

### EN
- Pages opened by a plugin finally use the app's font. They were running on the system font, which made them stand out on every screen
- Plugin pages can be removed from the navigation bar from the Libraries menu — they are pinned by default
- The search shortcut hint shows ⌘K on Mac instead of "Ctrl+K"; both already worked, only the label was wrong
- A plugin page receives the keyboard as soon as it opens: ⌘K opens its own search instead of the global one
- The README now states clearly that Tentacle TV is not affiliated with the Jellyfin project
- **Search now finds punctuated titles.** "Spider Man" returned nothing at all while "Spider-Man" returned seven films: the server compares the term to the title ignoring case and accents, but not hyphens or apostrophes. Search now retries on its own when a query comes back empty, then reranks results against what was actually typed — "destin dun heros" returns only its film, not everything containing "destin". A search that already worked still goes out as a single request and comes back in the same order as before
- The same fix applies to lists filtered by typing: admin users, invitations, library genres and the offline catalog. "jean luc" now finds "Jean-Luc"
- **A missing poster is no longer treated as permanently missing.** Four banners hid the image by writing straight into the page, outside the app's control: the next one inherited the hiding, and a poster fetched in the meantime never came back. Same flaw on cards, which are recycled while scrolling — a brief server slowdown condemned perfectly valid posters
- Home hubs kept for an instant cold start no longer redisplay their empty slots without asking again: a response with gaps is shown immediately, then refreshed right after. A library backdrop requested during an outage is no longer frozen for the whole session
- The support panel's search field was querying the server on every keystroke

## [1.12.5]
### FR
- Vos choix de piste audio et de sous-titres, retenus contenu par contenu, sont de nouveau enregistrés. La table qui les conserve n'avait jamais été créée sur les serveurs installés : chaque démarrage d'une application se soldait par une erreur, et la copie consultée hors ligne restait vide. Elle est créée automatiquement au redémarrage du serveur, sans rien effacer d'existant
### EN
- Your audio and subtitle choices, remembered per title, are saved again. The table holding them had never been created on installed servers: every app launch ended in an error, and the copy used offline stayed empty. It is now created automatically when the server restarts, without erasing anything

## [1.12.4]
### FR
- Regarder une vidéo depuis le navigateur ne compte plus pour deux appareils. Une seule lecture ouvrait deux sessions sur le serveur multimédia : l'une nourrie par la vidéo elle-même, l'autre par les informations de progression. Les deux se présentaient sous une identité différente, si bien que le tableau de bord affichait le même épisode en double, avec quelques secondes d'écart. Il faut se déconnecter puis se reconnecter une fois pour que les sessions déjà ouvertes se rejoignent
- Changer de qualité ou de piste audio en cours de lecture ne laisse plus de conversion à l'abandon. L'ancienne continuait de tourner sur le serveur jusqu'à ce qu'un minuteur l'arrête, une minute plus tard — du travail payé plein pot pour un flux que plus personne ne regardait. Elle est désormais arrêtée dès qu'une autre prend sa place, ce qui vaut aussi pour les sous-titres incrustés et les changements automatiques de mode de lecture
### EN
- Watching from the browser no longer counts as two devices. A single playback opened two sessions on the media server: one fed by the video itself, the other by progress reporting. Each presented a different identity, so the dashboard showed the same episode twice, a few seconds apart. Sign out and back in once for already-open sessions to merge
- Switching quality or audio track mid-playback no longer strands a conversion. The old one kept running on the server until a timer stopped it a minute later — full cost for a stream nobody was watching. It is now stopped as soon as another takes its place, which also covers burned-in subtitles and automatic playback-mode changes

## [1.12.3]
### FR
- Parcourir une bibliothèque rapidement ne coupe plus l'application. Les vignettes et les appels de données se partageaient la même limite de débit : quelques secondes de défilement suffisaient à l'épuiser, et tout tombait d'un coup — notifications, épisodes, catalogue — alors qu'il ne manquait que des affiches. Les images ont désormais leur propre compte
- Une requête refusée pour cause de débit n'est plus retentée : la retenter doublait la facture au pire moment et prolongeait d'autant la minute de disette
- Les affiches sont demandées quand elles approchent de l'écran, plus très en avance : défiler vite ne réclame plus les vignettes de rangées jamais regardées
### EN
- Browsing a library quickly no longer takes the app down. Artwork and data calls shared a single rate limit: a few seconds of scrolling drained it and everything failed at once — notifications, episodes, catalogue — when all that was missing were posters. Images now have a budget of their own
- A request turned down for rate limiting is no longer retried: retrying doubled the bill at the worst possible moment and dragged the lean minute out further
- Posters are requested as they approach the screen rather than far ahead: scrolling fast no longer asks for the artwork of rows you never looked at

## [1.12.2]
### FR
- L'identité d'un appareil est désormais scellée par le serveur. Depuis la 1.12.1 elle était fournie par l'application : un utilisateur du serveur qui connaissait l'appareil d'un autre pouvait s'en servir pour le déconnecter. Aucun accès à son compte n'était possible, mais la gêne était réelle
- Renforcement au passage de la construction des en-têtes envoyés au serveur multimédia
- Vos sessions en cours ne sont pas interrompues par cette mise à jour
### EN
- A device's identity is now sealed by the server. Since 1.12.1 it was supplied by the app: a user of your server who knew someone else's device could use it to sign them out. No access to their account was possible, but the nuisance was real
- Hardened header construction towards the media server along the way
- Your current sessions are not interrupted by this update

## [1.12.1]
### FR
- Deux serveurs Tentacle branchés sur la même médiathèque Jellyfin ne se déconnectent plus l'un l'autre. Se connecter au second ne coupait pas seulement la session du premier : il fallait s'y reconnecter à chaque aller-retour
- Se déconnecter d'un appareil ne ferme plus la session des autres. Chaque navigateur, chaque ordinateur a désormais sa propre session, visible et révocable individuellement depuis Jellyfin
- Une session expirée ramène à l'écran de connexion en expliquant pourquoi. L'application restait jusqu'ici « connectée » devant des pages qui ne chargeaient jamais, sans rien dire
- La session est revérifiée au retour sur l'onglet, et repart pour un tour : elle ne s'éteint pas tant que vous revenez de temps en temps
- Un serveur multimédia qui redémarre ne déconnecte toujours pas : seul un refus explicite met fin à une session
- Quand rien ne se charge alors que le serveur répond, la page le dit et propose de réessayer, au lieu de rester vide
### EN
- Two Tentacle servers pointing at the same Jellyfin library no longer sign each other out. Signing in to the second didn't just end the first one's session: you had to sign in again on every switch
- Signing out on one device no longer ends the session on the others. Every browser and every computer now has its own session, individually visible and revocable from Jellyfin
- An expired session takes you back to the sign-in screen and says why. Until now the app stayed "signed in" in front of pages that never loaded, without a word
- The session is rechecked when you return to the tab, and renewed on the spot: it won't lapse as long as you come back now and then
- A media server restarting still doesn't sign you out: only an explicit refusal ends a session
- When nothing loads although the server is responding, the page says so and offers to retry, instead of staying blank

## [1.12.0]
### FR
- Vitesse de lecture réglable, de 0,5× à 4× : un bouton compteur dans la barre du lecteur, sur le web comme sur l'application de bureau
- Les sous-titres n'affichent plus leur code de mise en forme. Un texte prévu en haut de l'image y est réellement placé, au lieu d'apparaître précédé de « {\an8} »
- L'image n'est plus recompressée quand votre appareil sait déjà la lire : les fichiers 4K HDR et Dolby Vision sont transmis tels quels, et le serveur cesse de les ré-encoder en permanence
- Les fichiers MKV se lisent directement dans le navigateur, sans conversion préalable — l'essentiel d'une médiathèque était jusqu'ici converti sans raison
- Disparition d'un plafond de débit de 42 Mb/s qui n'aurait jamais dû exister : un disque Blu-ray 4K n'est plus converti au seul motif qu'il est trop détaillé
- Le démarrage d'une vidéo ne passe plus par un écran noir ni par un bouton Lecture à cliquer : une seule attente, puis l'image
- Les sous-titres image sont dessinés par l'application. Le serveur n'a plus à ré-encoder le film entier pour les incruster, ce qu'un simple changement de piste suffisait à déclencher
- Les paliers de qualité proposés sont calculés d'après le fichier lu : plus de « 1080p 30 Mb/s » offert sur une source qui n'en fait que 12
- Une préférence de langue que le serveur ne parvient pas à enregistrer ne dégrade plus la qualité de la lecture
- Version serveur minimale requise par les clients portée à 1.12.0
### EN
- Adjustable playback speed, from 0.5× to 4×: a speedometer button in the player bar, on the web and in the desktop app
- Subtitles no longer show their formatting codes. Text meant for the top of the picture is actually placed there, instead of appearing prefixed with "{\an8}"
- The picture is no longer re-compressed when your device can already play it: 4K HDR and Dolby Vision files are passed through as-is, and the server stops re-encoding them permanently
- MKV files play directly in the browser, with no prior conversion — until now most of a library was being converted for no reason
- A 42 Mb/s bitrate ceiling that should never have existed is gone: a 4K Blu-ray disc is no longer converted purely for being too detailed
- Starting a video no longer goes through a black screen or a Play button to click: one wait, then the picture
- Image-based subtitles are drawn by the app. The server no longer has to re-encode the whole film to burn them in, which merely switching track was enough to trigger
- The quality steps on offer are worked out from the file being played: no more "1080p 30 Mb/s" offered on a source that only runs at 12
- A language preference the server fails to save no longer degrades playback quality
- Minimum server version required by clients raised to 1.12.0

## [1.11.0]
### FR
- Correctifs de sécurité
### EN
- Security fixes

## [1.10.0]
### FR
- Refonte de l'interface web : bannière d'accueil retravaillée (dégradé diagonal teinté, rail de marque, bouton « Plus d'infos »), affiches au liseré dégradé et halo qui suit le curseur
- Aperçu au survol des vignettes d'épisode : un volet se déplie sous la vignette avec lecture, résumé, note, durée, qualité et progression. L'image reste à sa place et à sa taille, seul le volet s'ouvre
- Le bouton Lecture d'une affiche de série lance l'épisode à reprendre, ou le premier épisode si la série n'a pas été commencée
- Ouverture animée d'une fiche média : le visuel cliqué rejoint la place exacte qu'il occupera sur la fiche, dont le code est préchargé au survol
- Fiche média : le visuel suit le format du média (image large pour un épisode, affiche verticale sinon), actions en pilules avec état de marque, barre de progression. La page s'ouvre sur la bannière — elle sautait jusqu'ici directement à la liste des épisodes
- « Reprendre » ne s'affiche plus à côté de « 100 % visionné » : le seuil passe à 99 %, un média vu jusqu'au générique est considéré comme terminé
- Filtres de bibliothèque : le mur de pastilles de genres et le panneau latéral plein écran laissent place à des menus ancrés (tri, genres cherchables, année, note, plateformes). La grille reste visible pendant qu'on filtre
- Page bibliothèque : en-tête illustré reprenant la grammaire de la bannière d'accueil
- Thème clair : les dégradés des flèches de carrousel viraient au noir sur fond clair, avec un chevron blanc illisible
### EN
- Web interface redesign: reworked home banner (tinted diagonal gradient, brand rail, "More info" button), posters with a gradient edge and a highlight that follows the cursor
- Episode thumbnail hover preview: a panel unfolds below the thumbnail with playback, synopsis, rating, runtime, quality and progress. The image stays in place and at its size — only the panel opens
- A series poster's Play button starts the episode to resume, or the first episode if the series has not been started
- Animated media page opening: the artwork you clicked travels to the exact place it will occupy on the page, whose code preloads on hover
- Media page: the artwork follows the media format (wide image for an episode, portrait poster otherwise), pill-shaped actions with brand state, progress bar. The page now opens on the banner — it used to jump straight to the episode list
- "Resume" no longer appears next to "100% watched": the threshold moves to 99%, so a media watched through the credits counts as finished
- Library filters: the wall of genre chips and the full-screen side panel give way to anchored menus (sort, searchable genres, year, rating, platforms). The grid stays visible while filtering
- Library page: illustrated header matching the home banner's design language
- Light theme: carousel arrow gradients turned black on light backgrounds, with an unreadable white chevron

## [1.9.0]
### FR
- Mode économie de données : l'application mesure la latence de ses sondes et détecte les connexions lentes. Elle allège alors les images, ne charge l'accueil qu'au fil du défilement et réduit les quotas des carrousels. Réglable dans Réglages › Données (automatique / toujours / jamais), avec une pastille dans la barre du haut quand il est actif
- Affiches et backdrops mis en cache par le navigateur (24 h fermes, une semaine de revalidation en arrière-plan) : ils repartaient du serveur à chaque lancement, alors que les tuiles de trickplay étaient déjà cachées un an
- Cache de l'accueil : au-delà du plafond de taille, les données les plus récentes sont conservées au lieu que tout soit abandonné. Le cache ne s'écrivait plus du tout dès que les carrousels dépassaient 2 Mo — donc plus aucun affichage instantané au démarrage
- Rangées de bibliothèque chargées à l'approche de l'écran : leurs données étaient récupérées même hors champ
- Démarrage du client desktop : plus d'attente bloquante sur la vérification d'installation (jusqu'à 4 s d'écran figé sur une connexion lente ou coupée), elle se fait maintenant en arrière-plan
- Lecture d'un fichier local : la position est transmise en début et en fin de session plutôt qu'à intervalle régulier lorsque le mode économie est actif — 720 requêtes de moins sur deux heures. Elle reste enregistrée localement et se resynchronise au lancement suivant après un arrêt brutal
- Nouvelles routes `/api/downloads` réservées au client desktop : capacités par utilisateur revérifiées EN DIRECT auprès de la policy Jellyfin à chaque démarrage (droits et périmètre de bibliothèques) ; tout refus est un 404 générique, sans divulgation
- Admin : droits par utilisateur écrits directement dans la policy Jellyfin — lecture complète, fusion, écriture, relecture de vérification ; aucune copie locale divergente
- Proxy : route moderne `UserItems/{id}/UserData` autorisée (resynchronisation de la progression enregistrée localement)
- minServer relevé à 1.9.0
### EN
- Data saver mode: the app measures its probe latency and detects slow connections. It then serves lighter images, loads the home as you scroll and reduces carousel quotas. Configurable under Settings › Data (automatic / always / never), with a chip in the top bar when active
- Posters and backdrops are now cached by the browser (24 h firm, one week of background revalidation): they came back from the server on every launch, while trickplay tiles were already cached for a year
- Home cache: past the size ceiling, the freshest entries are kept instead of the whole save being dropped. The cache stopped being written entirely once carousels exceeded 2 MB — so the instant startup never actually happened
- Library rows load as they approach the viewport: their data was fetched even off-screen
- Desktop client startup: no longer blocks on the install check (up to 4 s of frozen screen on a slow or dead connection), it now runs in the background
- Local file playback: position is sent at session start and end rather than at a regular interval while data saver is active — 720 fewer requests over two hours. It is still recorded locally and resyncs on next launch after a hard stop
- New `/api/downloads` routes, reserved for the desktop client: per-user capabilities re-checked LIVE against the Jellyfin policy on every start (rights and library scope); any refusal is a generic 404, no disclosure
- Admin: per-user rights written directly into the Jellyfin policy — full read, merge, write, verification re-read; no diverging local copy
- Proxy: modern `UserItems/{id}/UserData` route allowed (resync of locally recorded progress)
- minServer raised to 1.9.0

## [1.8.0]
<!-- Jamais publiée sur GitHub (la dernière Release serveur était la 1.7.1) :
     ces notes ont été reprises dans le bloc 1.9.0 ci-dessus. Archive. -->
### FR
- Téléchargements desktop : nouvelles routes /api/downloads (capacités par utilisateur, fichier original avec reprise par plages, variante Allégée en MP4 fragmenté transcodé par Jellyfin) — chaque démarrage revérifie EN DIRECT la policy Jellyfin (droit de téléchargement + périmètre de bibliothèques) ; refus en 404 générique, sans divulgation
- Admin > Téléchargements : droits par utilisateur (Téléchargement, Mode Allégé) écrits directement dans la policy Jellyfin — lecture complète, fusion, écriture, relecture de vérification ; aucune copie locale divergente
- Proxy : route moderne UserItems/{id}/UserData autorisée (resynchronisation de la progression regardée hors ligne)
- minServer relevé à 1.8.0 : le desktop 1.16.0 requiert ce serveur
### EN
- Desktop downloads: new /api/downloads routes (per-user capabilities, original file with range resume, Light variant as Jellyfin-transcoded fragmented MP4) — every start re-checks the Jellyfin policy LIVE (download right + library scope); refusals are generic 404s, no disclosure
- Admin > Downloads: per-user rights (Download, Light mode) written directly into the Jellyfin policy — full read, merge, write, verification re-read; no diverging local copy
- Proxy: modern UserItems/{id}/UserData route allowed (resync of progress watched offline)
- minServer raised to 1.8.0: desktop 1.16.0 requires this server

## [1.7.1]
### FR
- Web : thème clair refondu sur les bannières et les fiches — l'affiche reste vive (plus de voile nacré ni de flou), le texte posé sur l'image est blanc dans les deux thèmes, adossé à un dégradé sombre qui garantit la lisibilité même sur une affiche claire (même recette que le mobile)
- Web : micro-interactions raffinées — boutons à ressort, pastille de navigation qui glisse entre les onglets, entrée en cascade de la bannière, survol des affiches avec élévation douce, remplissage de l'indicateur au rythme du carrousel ; le tout respecte « réduire les animations »
- Web : ombres des cartes et liseré de la barre de navigation passés aux tokens du thème (fini les noirs et blancs figés, illisibles en clair)
- Web : l'espace excessif entre les rangées de l'accueil est resserré
- Plugins : les tokens « texte sur média » (blanc constant + assise sombre) sont désormais fournis à l'iframe des plugins
### EN
- Web: light theme reworked on banners and detail pages — artwork stays vivid (no more pearly veil or blur), on-image text is white in both themes, backed by a dark gradient that keeps it readable even over a bright poster (same recipe as mobile)
- Web: refined micro-interactions — springy buttons, navigation pill sliding between tabs, cascading banner entrance, soft card hover lift, carousel indicator fill synced to rotation; all honoring "reduce motion"
- Web: card shadows and navigation bar border now use theme tokens (no more fixed blacks and whites, unreadable in light mode)
- Web: excessive spacing between home rows tightened
- Plugins: "on-media" text tokens (constant white + dark backing) are now provided to the plugin iframe

## [1.7.0]
### FR
- Web : thème clair, sombre ou automatique — l'interface suit le réglage du système en direct ; choix dans Réglages, section Apparence
- Web : Réglages et Administration repensés en navigation latérale ; mot de passe, appareils jumelés et changement de serveur regroupés dans une section Sécurité
- Web : bannières et fiches en thème clair avec flou progressif — l'affiche garde ses couleurs, le texte reste lisible ; effet Liquid Glass activable
- Web : les plugins suivent le thème de l'application, clair compris
- Thème (admin) : les remplissages, surfaces verre, textes sur média et surfaces destructives deviennent surchargeables — l'éditeur passe de 104 à 121 tokens
- Thème (admin) : un changement de couleurs se propage désormais aux utilisateurs web au retour sur l'onglet, sans rechargement de page
### EN
- Web: light, dark or automatic theme — the interface follows the system setting live; pick yours in Settings, Appearance section
- Web: Settings and Administration redesigned with side navigation; password, paired devices and server switching grouped under a Security section
- Web: banners and detail pages in light theme use a progressive blur — artwork keeps its colors, text stays readable; Liquid Glass effect available
- Web: plugins follow the app theme, light included
- Theme (admin): fills, glass surfaces, on-media text and destructive surfaces become overridable — the editor grows from 104 to 121 tokens
- Theme (admin): color changes now reach web users when they return to the tab, without a page reload

## [1.6.2]
### FR
- Notifications Seer : fini les fausses annonces « est sorti(e) sur Tentacle TV » — le serveur vérifie désormais la présence RÉELLE du film ou des saisons dans la bibliothèque Jellyfin avant chaque envoi ; si le contenu n'y est pas (statut Jellyseerr périmé, ex. après une suppression), l'envoi est différé jusqu'à son arrivée réelle — une demande fraîchement créée ne peut plus déclencher une annonce de disponibilité mensongère
- Notifications Seer : disponibilité par saison — chaque saison est annoncée quand ELLE arrive (« Saison 1 est sortie », puis « Saison 2 est sortie » à son tour) ; l'annonce groupée n'est utilisée que si tout est disponible en même temps
- Les contenus arrivant via une demande Seer ne sont annoncés qu'à leur demandeur : la notification « ajouts bibliothèque » des autres utilisateurs ne se déclenche plus quand la demande de quelqu'un d'autre atterrit dans la bibliothèque — fini le « est sorti » reçu par tout le monde dès le premier épisode téléchargé
- Anti-doublon renforcé entre Seer et les ajouts bibliothèque : le contenu d'une notification Seer est identifié par son TMDB (retrouvé via la demande d'origine) même quand la revendication temporaire a expiré — les notifications de demandes restent, comme avant, strictement personnelles (chacun ne reçoit que SES demandes)
- Installation des plugins réparée sur un serveur Windows : l'extraction employait une option GNU tar (« --force-local ») inconnue du tar de Windows, faisant échouer toute installation depuis le marketplace — l'extraction passe par des chemins relatifs, compatibles avec les deux variantes de tar
- Version serveur minimale requise par les clients portée à 1.6.2
### EN
- Seer notifications: no more false “released on Tentacle TV” announcements — the server now verifies the movie or seasons are ACTUALLY present in the Jellyfin library before every push; if the content isn't there (stale Jellyseerr status, e.g. after a deletion), delivery is deferred until it really lands — a freshly created request can no longer trigger a lying availability announcement
- Seer notifications: per-season availability — each season is announced when IT arrives (“Season 1 released”, then “Season 2 released” in turn); the grouped announcement is only used when everything is available at once
- Content arriving through a Seer request is announced to its requester only: other users' “library additions” notification no longer fires when someone else's request lands in the library — no more “released” received by everyone as soon as the first episode is downloaded
- Stronger Seer ↔ library-addition deduplication: the content of a Seer notification is identified by its TMDB id (recovered from the original request) even when the temporary claim has expired — request notifications remain, as before, strictly personal (everyone only receives THEIR own requests)
- Plugin installation fixed on Windows servers: extraction used a GNU-tar-only option (“--force-local”) unknown to the Windows tar, making every marketplace install fail — extraction now uses relative paths, compatible with both tar flavors
- Minimum server version required by the clients raised to 1.6.2

## [1.6.1]
### FR
- Notifications : plus jamais de doublon — un contenu annoncé à un utilisateur ne l'est plus une deuxième fois, même après un redémarrage du serveur, un changement de préférences ou entre Seer et les ajouts bibliothèque (registre persistant consulté avant chaque envoi, alias TMDB + titre enregistrés ensemble pour neutraliser la résolution TMDB tardive)
- Notifications : toujours 1 notification par ajout (une série multi-épisodes = une seule notification groupée par saison), sans jamais retarder l'envoi — si les métadonnées ne sont pas prêtes, le nom brut est utilisé comme avant
- La notification de test devient un outil de diagnostic réservé au développement (invisible en production, même pour les administrateurs)
### EN
- Notifications: duplicates are gone for good — content announced to a user is never announced twice, even after a server restart, a preference change, or across Seer and library additions (persistent registry checked before every push, TMDB + title aliases recorded together to neutralize late TMDB resolution)
- Notifications: always 1 notification per addition (a multi-episode series = a single season-grouped notification), without ever delaying delivery — when metadata isn't ready the raw name is used, as before
- The test notification becomes a development-only diagnostic tool (invisible in production, even for administrators)

## [1.6.0]
### FR
- Watch Together : GIFs dans le chat de groupe — tendances et recherche (propulsées par KLIPY), envoi en un clic, animation à l'écran chez tous les membres. Aucune configuration : la clé est intégrée à l'application.
- Watch Together : réactions emoji plus fluides en rafale (limite anti-spam serveur assouplie) et nouveau canal temps réel dédié aux GIFs
- Sécurité : les URLs de GIFs partagées sont validées côté serveur (domaines KLIPY uniquement, HTTPS)
### EN
- Watch Together: GIFs in the group chat — trending and search (powered by KLIPY), one-click send, animated on screen for every member. Zero configuration: the key ships with the application.
- Watch Together: smoother rapid-fire emoji reactions (relaxed server anti-spam limit) and a new dedicated realtime channel for GIFs
- Security: shared GIF URLs are validated server-side (KLIPY domains only, HTTPS)

## [1.5.6]
### FR
- Notifications d'ajout : fini le doublon quand une saison arrive épisode par épisode — une seule notification « Série — Saison N » est envoyée par ajout, même si Jellyfin importe les épisodes en plusieurs vagues.
- Anti-doublon Seer/bibliothèque plus fiable : un contenu demandé via Seer est reconnu par son identifiant TMDB (et non plus par son titre), y compris pour les épisodes (via la série) et les films — plus de notification « ajout bibliothèque » en double quand le titre Jellyfin diffère du titre Seer (langue), ou quand le film vient d'être importé.
### EN
- Library-addition notifications: no more duplicate when a season arrives episode by episode — a single “Series — Season N” notification is sent per addition, even if Jellyfin imports the episodes in several waves.
- More reliable Seer/library deduplication: content requested through Seer is matched by its TMDB id (no longer by title), including for episodes (via the series) and movies — no more duplicate “library added” notification when the Jellyfin title differs from the Seer title (language), or when the movie was just imported.

## [1.5.5]
### FR
- Anti-doublon : un contenu demandé via le plugin Seer ne déclenche plus qu'UNE notification (celle de Seer, « … est sortie ») au lieu de deux (Seer + « ajout bibliothèque »). Les autres utilisateurs reçoivent toujours leur notification d'ajout.
- Les notifications d'ajout survivent au redémarrage : les contenus ajoutés pendant que le serveur était éteint sont notifiés au redémarrage (instantané persistant, plus « avalés » par la baseline).
- Notifications d'ajout : on attend que Jellyfin ait fini d'indexer un contenu avant de notifier — fini les titres en « nom de fichier » brut et les épisodes non regroupés quand les métadonnées (série, saison, numéro) n'étaient pas encore récupérées.
### EN
- Deduplication: content requested via the Seer plugin now triggers only ONE notification (Seer's “… is now on Tentacle TV”) instead of two (Seer + “library added”). Other users still get their library-addition notification.
- Library-addition notifications survive restarts: content added while the server was down is notified on restart (persistent snapshot, no longer swallowed by the baseline).
- Library-addition notifications: wait until Jellyfin has finished indexing an item before notifying — no more raw "filename" titles or ungrouped episodes when metadata (series, season, number) hadn't been fetched yet.

## [1.5.4]
### FR
- Notifications d'ajouts en bibliothèque : formulation « <contenu> est sorti·e sur Tentacle TV » avec accord grammatical (film/épisode/série/saison). Quand plusieurs épisodes d'une même saison arrivent ensemble, ils sont regroupés en « Série — Saison N (X épisodes) » au lieu d'être listés un par un.
- Le média est désormais nommé de façon fiable même quand Jellyfin date les fichiers par leur date d'origine (l'item n'apparaissait pas comme « récent ») — fini la notification générique « Nouveau sur Tentacle TV » sans titre.
### EN
- Library-addition notifications: new wording “<content> is now on Tentacle TV” with correct French grammatical agreement. When several episodes of the same season arrive together, they are grouped as “Series — Season N (X episodes)” instead of being listed one by one.
- The media is now reliably named even when Jellyfin dates files by their original date (the item didn't show up as “recent”) — no more generic “New on Tentacle TV” notification without a title.

## [1.5.3]
### FR
- Notifications d'ajouts en bibliothèque : la notification affiche désormais le titre exact du contenu (film, série, saison, ou épisode au format SxxExx) au lieu d'un libellé générique.
### EN
- Library-addition notifications: the notification now shows the exact title of the added content (movie, series, season, or episode in SxxExx format) instead of a generic label.

## [1.5.2]
### FR
- Notifications d'ajouts en bibliothèque : détection basée sur le nombre total d'items (fiable même quand Jellyfin date les contenus selon le fichier et non la date d'ajout), avec le titre récupéré quand c'est possible.
### EN
- Library-addition notifications: detection based on the total item count (reliable even when Jellyfin dates content by file date rather than add date), with the title fetched when available.

## [1.5.1]
### FR
- Notifications d'ajouts en bibliothèque : détection fiabilisée par interrogation périodique de Jellyfin (ne dépend plus uniquement de l'événement temps réel, qui pouvait être manqué) — les nouveaux contenus déclenchent désormais la notification de façon robuste.
### EN
- Library-addition notifications: detection made reliable via periodic polling of Jellyfin (no longer relying solely on the real-time event, which could be missed) — new content now triggers the notification reliably.

## [1.5.0]
### FR
- **Notifications push mobile** : l'app peut désormais recevoir des notifications même fermée. Deux réglages (Profil › Préférences › Notifications, opt-in) : nouveaux **ajouts en bibliothèque**, et — si le plugin Seer est actif — **contenu demandé disponible** (uniquement ses propres demandes). Nouveaux endpoints serveur `/api/push` (enregistrement du jeton Expo, préférences, notification de test réservée aux admins). Livraison via Expo Push → APNs (iOS) / FCM (Android).
### EN
- **Mobile push notifications**: the app can now receive notifications even when closed. Two opt-in settings (Profile › Preferences › Notifications): new **library additions**, and — when the Seer plugin is active — **requested content available** (your own requests only). New server `/api/push` endpoints (Expo token registration, preferences, admin-only test notification). Delivery via Expo Push → APNs (iOS) / FCM (Android).

## [1.4.1]
### FR
- Jumelage : un appareil (Android TV / Apple TV) dont le jumelage est révoqué est désormais déconnecté immédiatement et renvoyé à l'écran de jumelage — auparavant il pouvait rester connecté jusqu'à un échec d'authentification ultérieur (voire indéfiniment s'il restait inactif).
### EN
- Pairing: a device (Android TV / Apple TV) whose pairing is revoked is now disconnected immediately and sent back to the pairing screen — previously it could stay connected until a later authentication failure (or indefinitely if left idle).

## [1.4.0]
### FR
- Streaming direct : le serveur re-fournit automatiquement un jeton Jellyfin valide (repris d'un autre appareil du compte) quand celui d'un appareil jumelé est expiré ou absent — au jumelage et via `/api/config/streaming`. Requis par l'app TV pour la récupération automatique après une erreur de lecture.
### EN
- Direct streaming: the server now automatically re-provisions a valid Jellyfin token (borrowed from another device on the account) when a paired device's token is expired or missing — at pairing time and via `/api/config/streaming`. Required by the TV app for automatic recovery after a playback error.

## [1.3.0]
### FR
- Version courante du serveur (historique antérieur : voir CHANGELOG.md racine)
### EN
- Current server version (older history: see root CHANGELOG.md)

---
