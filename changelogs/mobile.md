# Changelog — Mobile (iOS + Android)

Blocs `## [X.Y.Z]` avec sous-sections `### FR` / `### EN`. Lu par
`.github/workflows/mobile.yml` : App Store Connect iOS (max 4000 caractères),
Google Play (max 500). UN seul bloc sert iOS ET Android, sauf si un bloc
`## [ios-X.Y.Z]` existe : l'App Store le prend. Renommer `[Unreleased]`
en `[X.Y.Z]` au moment d'envoyer (la version vient de `versions.json` → `mobile`).

## [ios-1.55.0]
<!-- Notes de l'App Store seules (canal `ios`), 4000 caractères. Fin du moteur Rust sur mobile, vagues A, B et C. Aucun nom d'extension. Jamais le mot « téléchargement ». Ne jamais nommer Android. -->
### FR
- Partager un titre depuis Shazam lance bien la musique, même quand Tentacle était fermé, et avec tous les titres
- Le nouveau moteur est complet : lecteur, musique, hors ligne, bibliothèques et réglages passent tous par lui
- Lecteur vidéo : l'écran verrouillé répond aussitôt, et la position se garde même quand l'app dort
- Casque débranché ou appel reçu : le film se met en pause, comme la musique
- AirPlay : le bouton du lecteur ouvre de nouveau la liste des appareils, au lieu de fermer l'app
- Octave : un titre coupé reprend tout seul, et « Lecture » repart de là où vous étiez
- Hors ligne, Octave s'ouvre en entier : pages déjà vues, playlists, titres likés et leurs pochettes
- « Wi-Fi seulement » est respecté, même quand l'app est fermée
- « Annuler » un titre retiré d'une playlist gardée ne fait plus rien repasser par le réseau
- Un droit, un réglage ou une playlist changés ailleurs arrivent en direct
- En connexion directe à Jellyfin : messages de l'administrateur et télécommande
- De nombreux correctifs

### EN
- Sharing a song from Shazam now starts the music, even when Tentacle was closed
- The new engine is complete: player, music, offline, libraries and settings all run on it
- Video player: the Lock Screen responds instantly, and your position is kept even while the app sleeps
- Headphones unplugged or a call coming in: the movie pauses, just like music
- AirPlay: the player button opens the device list again instead of closing the app
- Octave: an interrupted track resumes on its own, and Play picks up where you left off
- Offline, all of Octave opens: pages you've seen, playlists, liked songs and their covers
- "Wi-Fi only" is respected, even when the app is closed
- Undoing a track removed from a kept playlist no longer goes through the network again
- A permission, a setting or a playlist changed elsewhere arrives live
- Connected directly to Jellyfin: administrator messages and remote control
- Many fixes

## [1.55.0]
<!-- Bloc nu : Google Play (500 caractères) ; l'App Store lit `[ios-1.55.0]`. Aucun nom d'extension. Jamais le mot « téléchargement ». -->
### FR
- Partager un titre depuis Shazam lance bien la musique, même app fermée
- Nouveau moteur complet : lecteur, musique, hors ligne, réglages
- Petite fenêtre : « Pause » arrête le film tout de suite
- Casque débranché : le film se met en pause
- Octave : un titre coupé reprend tout seul, au même endroit
- Hors ligne, Octave s'ouvre en entier
- Les transferts se suivent dans la notification, app fermée
- Réglages et playlists changés ailleurs arrivent en direct

### EN
- Sharing a song from Shazam starts the music, even with the app closed
- New engine complete: player, music, offline, settings
- Picture-in-picture: Pause stops the movie right away
- Headphones unplugged: the movie pauses
- Octave: an interrupted track resumes on its own, in place
- Offline, all of Octave opens
- Follow transfers in the notification, app closed
- Settings and playlists changed elsewhere arrive live

## [ios-1.50.0]
<!-- Notes de l'App Store seules (canal `ios`) : le texte de Google Play, plus bas, dit un correctif propre à Android, qu'Apple refuserait de voir nommé. La refonte « Mue », vagues 1 à 4. Aucun nom d'extension, aucune demande de film. Jamais le mot « téléchargement ». -->
### FR
- Une app redessinée, aux couleurs de ce que vous regardez, en clair comme en sombre
- Un nouveau moteur : environ 80 % est déjà réécrit en Rust, la suite arrive dans une prochaine mise à jour
- Les extensions de votre serveur s'intègrent complètement : leurs pages sont dessinées par l'app, avec les mêmes composants que le reste
- Accueil : choisissez une reprise d'un appui, lancez-la du suivant ; vos réglages d'accueil s'appliquent aussitôt
- Bibliothèques rangées par couleur, prêtes dès l'ouverture
- Octave : widgets d'écran d'accueil, « Lire ensuite » ou « Ajouter à la file » en glissant un titre
- La musique vous suit partout, et se tait quand une autre app joue un son
- À plusieurs : les messages arrivent partout dans l'app, réponse en un appui
- Un serveur lent ou coupé ne vide plus l'écran : vos pages restent là, puis l'app passe hors ligne
- Réglages plus simples, et une app à l'aise sur iPad
- De nombreux correctifs : lecteur, notifications, calendrier, listes et favoris

### EN
- A redesigned app that takes on the colors of what you watch, in light and dark
- A new engine: about 80% is already rewritten in Rust, with the rest coming in a future update
- Your server's extensions are now fully integrated: the app draws their pages with the same components as everything else
- Home: tap once to pick what to resume, tap again to play it; your home settings apply right away
- Libraries sorted by color, ready the moment you open them
- Octave: Home Screen widgets, swipe a track for "Play next" or "Add to queue"
- Music follows you everywhere, and goes quiet when another app plays sound
- Watching together: messages reach you anywhere in the app, reply in one tap
- A slow or unreachable server no longer empties the screen: your pages stay, then the app goes offline
- Simpler settings, and an app that feels at home on iPad
- Many fixes: player, notifications, calendar, lists and favorites

## [1.50.0]
<!-- Bloc nu : Google Play (500 caractères) ; l'App Store lit `[ios-1.50.0]`. Le correctif de sécurité ne concerne qu'Android (mpv et expo-image écrivaient des adresses avec leur jeton). Aucun nom d'extension. Jamais le mot « téléchargement ». -->
### FR
- Sécurité : votre session n'apparaît plus dans le journal de l'appareil
- App redessinée, aux couleurs de ce que vous regardez
- Moteur réécrit à environ 80 % en Rust, la suite dans une prochaine mise à jour
- Extensions intégrées : leurs pages utilisent les composants de l'app
- Octave : widget, « Lire ensuite » ou « Ajouter à la file » en glissant
- La musique se tait quand une autre app joue un son
- Serveur lent : vos pages restent affichées
- Nombreux correctifs

### EN
- Security: your session no longer appears in the device log
- Redesigned app that takes on the colors of what you watch
- Engine about 80% rewritten in Rust, the rest in a future update
- Integrated extensions: their pages use the app's own components
- Octave: widget, swipe for "Play next" or "Add to queue"
- Music goes quiet when another app plays sound
- Slow server: your pages stay on screen
- Many fixes

## [1.40.1]
<!-- Bloc nu : Google Play (500 caractères) ET iOS. Correctifs des 11 et 12/12 : photos (profil Famille, membres de Watch Together), playlist partagée, import refusé. Jamais le mot « téléchargement ». -->
### FR
- La photo d'un profil Famille suit ses changements, même après un redémarrage
- Watch Together : la photo de chaque membre suit ses changements (serveur Tentacle 1.52)
- Octave : un titre ajouté à une playlist partagée entre en tête, comme dans vos propres playlists (serveur Tentacle 1.52)
- Octave : un import refusé le dit, au lieu d'annoncer que le serveur ne répond pas

### EN
- A Family profile's picture follows its changes, even after a restart
- Watch Together: each member's picture follows their changes (Tentacle server 1.52)
- Octave: a track added to a shared playlist goes to the top, as in your own playlists (Tentacle server 1.52)
- Octave: a refused import says so, instead of claiming the server is not responding

## [1.40.0]
<!-- Bloc nu : Google Play (500 caractères) ET iOS. Vague 4M et lot S1205 : lecture continue, Enrichir, rubrique de suggestions, connexion rapide par QR ; correctif du 10/12 : le titre qui entre dans la bibliothèque reste dans la playlist gardée. Ces fonctions ne paraissent que face à un serveur qui les déclare (1.50). Jamais le mot « téléchargement ». -->
### FR
- Octave : à la fin d'une playlist, 5 titres suggérés s'enchaînent, puis 5 autres, à part, sous la playlist (serveur Tentacle 1.50)
- Enrichir une playlist : touchez l'étincelle, des titres à votre goût s'y glissent sans la modifier
- La répétition et l'aléatoire sont retenus d'un lancement à l'autre
- Connexion rapide : visez avec votre téléphone le QR code affiché par l'app de bureau pour la connecter à votre compte
- Octave : un titre entré dans la bibliothèque reste dans sa playlist gardée

### EN
- Octave: at the end of a playlist, 5 suggested tracks play on, then 5 more; they show separately, below the playlist (Tentacle server 1.50)
- Enrich a playlist: tap the sparkle and tracks you'll like slip in without changing it
- Repeat and shuffle are remembered between launches
- Quick Connect: aim your phone at the QR code shown by the desktop app to sign it in to your account
- Octave: a track that joins your library stays in the playlist kept on this device

## [1.34.0]
<!-- Bloc nu : Google Play (500 caractères) ET iOS. Lot « pg » (playlists géantes). Aucun serveur exigé : avant 1.43, l'import garde ses anciennes limites. Jamais le mot « téléchargement ». -->
### FR
- Octave : importez des playlists de plusieurs milliers de titres, sans limite (serveur Tentacle 1.43)
- Chaque titre importé garde sa pochette et son album
- Les grandes playlists importées s'affichent bien plus vite

### EN
- Octave: import playlists of several thousand songs, with no limit (Tentacle server 1.43)
- Each imported song keeps its cover and album
- Large imported playlists show up much faster

## [1.33.0]
<!-- Bloc nu : Google Play (500 caractères) ET iOS. Lot « bat » (batterie d'Octave). Aucun serveur exigé : le ping espacé du serveur ne fait qu'ajouter au gain. Jamais le mot « téléchargement ». -->
### FR
- Octave consomme bien moins de batterie pendant l'écoute
- Écran éteint, moins d'échanges avec le serveur
- Les animations s'arrêtent dès qu'elles ne sont plus à l'écran
- En pause, plus rien ne tourne en arrière-plan

### EN
- Octave uses much less battery while you listen
- With the screen off, fewer exchanges with the server
- Animations stop as soon as they are off screen
- When paused, nothing keeps running in the background

## [1.32.0]
<!-- Bloc nu : Google Play (500 caractères) ET iOS. Lot « ol » d'Octave. Jamais le mot « téléchargement », rien sur les extensions ni leur source. -->
### FR
- Octave hors ligne : vos playlists dans le dernier ordre choisi en ligne
- Réordonnées hors ligne, elles sont mises à jour sur le serveur au retour d'Internet
- Un titre qui ne peut pas être lu est grisé partout, et le toucher dit pourquoi
- Il reste ajoutable à une playlist ou aux favoris (serveur 1.42)

### EN
- Octave offline: your playlists in the last order chosen online
- Reordered offline, they are updated on the server once you are back online
- A song that can't be played is greyed out everywhere, and tapping it says why
- It can still be added to a playlist or your favorites (server 1.42)

## [1.31.0]
<!-- Bloc nu : Google Play (500 caractères) ET iOS (aucun bloc [ios-1.31.0]). Lot « fl » d'Octave. Jamais le mot « téléchargement ». -->
### FR
- Octave : playlists et file d'attente se réordonnent du doigt, fluides même longues
- Playlists favorites en tête, dans votre ordre, et proposées d'abord à l'ajout
- Un titre indisponible reste grisé et n'est jamais joué
- Recherches récentes partagées avec l'ordinateur (serveur 1.41)
- Un onglet « Hors ligne » pour retrouver ce qui est sur le téléphone
- Une vague qui suit la musique en plein écran
- Fondu de 5 s, et plus de pause au retour dans l'app

### EN
- Octave: playlists and the queue reorder with a finger, smooth even when long
- Favorite playlists on top, in your order, and offered first when adding
- An unavailable song stays greyed out and is never played
- Recent searches shared with your computer (server 1.41)
- An "Offline" tab to find what is on your phone
- A wave that follows the music in full screen
- 5 s crossfade, and no more pause when coming back to the app

## [1.30.0]
<!-- Bloc nu : Google Play (500 caractères). Octave exige le serveur 1.40.0 (capacités) : face à un serveur plus ancien, ou sans accès à la musique, rien d'Octave ne s'affiche. Octave = la bibliothèque musicale PERSONNELLE du serveur Jellyfin : jamais « gratuit », jamais un catalogue, ni YouTube, ni extension. Jamais le mot « téléchargement ». -->
### FR
- **Octave, le mode musique** : votre bibliothèque musicale personnelle, celle de votre serveur
- Accueil, recherche, albums, artistes, titres aimés
- **Playlists** à créer, réordonner du doigt et partager par un lien
- Écoute en arrière-plan, commandes sur l'écran verrouillé
- Transition douce réglable dans le lecteur
- Playlists gardées hors ligne et tenues à jour
- Demande un serveur Tentacle 1.40

### EN
- **Octave, the music mode**: your personal music library, the one on your server
- Home, search, albums, artists, liked songs
- **Playlists** to create, reorder with a finger and share with a link
- Background listening, controls on the lock screen
- Adjustable crossfade in the player
- Playlists kept offline and kept up to date
- Needs a Tentacle 1.40 server

## [ios-1.30.0]
<!-- Bloc iOS (App Store Connect, 4000 caractères). Même règle que le bloc nu : la bibliothèque PERSONNELLE, serveur 1.40 exigé, aucun catalogue. -->
### FR
- **Octave, le mode musique de Tentacle, arrive sur l'iPhone et l'iPad** : la musique de votre bibliothèque personnelle, celle de votre serveur Jellyfin, dans une app qui lui est dédiée. Une bascule l'ouvre aussitôt, et l'app peut s'y rouvrir directement
- **Tout comme sur l'ordinateur** : un accueil selon vos envies (ambiances, albums et artistes récents, déjà écoutés), une recherche instantanée, vos albums, vos artistes et vos titres aimés, avec les mêmes données sur tous vos appareils
- **Des playlists faites pour le doigt** : créez-les, renommez-les, ajoutez et retirez des titres, triez-les ou réordonnez-les en les faisant glisser ; une modification faite sur l'ordinateur se voit aussitôt sur l'iPhone, et inversement
- **Partagez une playlist par un lien** : un ami qui a son propre serveur Tentacle l'importe chez lui, et ses titres sont retrouvés dans sa bibliothèque
- **La musique continue** : écran verrouillé, autre app ouverte, le lecteur garde la main ; pochette et commandes sur l'écran verrouillé, dans le Centre de contrôle et sur les écouteurs
- **Transition douce entre les titres**, allumée d'office et réglable directement dans le lecteur
- **Hors ligne** : gardez une playlist ou vos titres aimés sur l'iPhone ; ils restent à jour d'eux-mêmes, et un titre qui arrive en meilleure qualité sur le serveur remplace l'ancien
- **Liquid Glass sur iOS 26**, une vraie mise en page sur l'iPad, et des animations soignées
- Octave demande un serveur Tentacle 1.40 et l'accès à la musique sur votre compte : sans eux, rien ne change dans l'application

### EN
- **Octave, Tentacle's music mode, comes to iPhone and iPad**: the music of your personal library, the one on your Jellyfin server, in an app of its own. A switch opens it at once, and the app can reopen straight into it
- **Just like on the computer**: a home that follows your mood (moods, recent albums and artists, recently played), instant search, your albums, your artists and your liked songs, with the same data on all your devices
- **Playlists made for your finger**: create and rename them, add and remove songs, sort them or reorder them by dragging; a change made on the computer shows up at once on the iPhone, and the other way round
- **Share a playlist with a link**: a friend with their own Tentacle server imports it, and its songs are matched in their library
- **The music keeps playing**: locked screen, another app open, the player stays in charge; artwork and controls on the Lock Screen, in Control Center and on your headphones
- **Smooth transition between songs**, on by default and adjustable right in the player
- **Offline**: keep a playlist or your liked songs on the iPhone; they stay up to date by themselves, and a song that arrives in better quality on the server replaces the old one
- **Liquid Glass on iOS 26**, a real iPad layout, and polished animations
- Octave needs a Tentacle 1.40 server and music access on your account: without them, nothing changes in the app

## [1.20.0]
<!-- Bloc nu : Google Play (500 caractères). Le Watch Together, « Qui regarde ? » et la synchro des notifications exigent le serveur 1.31.1 (capacités) : face à un serveur plus ancien, rien ne s'affiche. -->
### FR
- **Watch Together** sur téléphone et tablette : groupes, affinité, chat
- **« Qui regarde ? »**, code PIN, accueil et photo au 1er lancement
- **Réglages** réorganisés : Compte ou Cet appareil
- **Notifications** en plein écran, lues partout
- **Image dans l'image** et diffusion vers la TV
- **Hors ligne** qui continue app fermée
- Lecteur repensé, heure et batterie
- Ouverture animée, erreurs claires

### EN
- **Watch Together** on phone and tablet: groups, affinity, chat
- **"Who's watching?"**, PIN, home and photo at first launch
- **Settings** reorganized: Account or This device
- **Notifications** full screen, read everywhere
- **Picture-in-picture** and casting to a TV
- **Offline** that carries on with the app closed
- Redesigned player, time and battery
- Animated opening, clear error messages

## [ios-1.20.0]
<!-- Bloc iOS (App Store Connect, 4000 caractères). Pas de diffusion Google Cast sur iOS : AirPlay. -->
### FR
- **Watch Together arrive sur l'iPhone et l'iPad** : créez une séance ou rejoignez celle d'un ami, en groupe ou en mode affinité, parfaitement synchronisés avec le web, l'ordinateur et les autres téléphones, même quand l'un d'entre vous regarde en qualité réduite. Le chat suit le rythme : émojis, réactions et GIF à volonté, et « … est en train d'écrire » (serveur 1.31.1)
- **Une séance reste sur l'appareil qui l'a rejointe** : vos autres appareils ne se lancent plus tout seuls ; ils proposent seulement de rejoindre ici
- **Personne ne passe l'intro avant que tout le monde soit là**
- **« Qui regarde ? » dès l'ouverture** quand la famille compte plusieurs profils, avec le code PIN si le profil en a un ; à chaque ouverture, sauf si vous cochez « Ne plus proposer au démarrage » sur cet appareil. Puis, une seule fois : poser un code, choisir les rangées de l'accueil, choisir sa photo parmi 36 personnages ou la vôtre
- **Les invitations de la famille vous attendent à l'ouverture**, à accepter ou refuser d'un geste
- **Réglages réorganisés** : Compte, Lecture et apparence, TV et appareils, Hors ligne, Notifications, Aide. Chaque réglage dit s'il suit votre compte sur tous vos appareils ou s'il reste sur cet appareil ; les réglages les plus fins restent sur l'app pour ordinateur
- **Vos droits partout** : vous ne voyez que ce que vous avez le droit de regarder et de faire, et un changement fait sur l'ordinateur s'applique aussitôt
- **Notifications repensées** : un centre qui s'ouvre en plein écran, et une notification lue ou balayée ici est lue partout
- **Garder hors ligne, même app fermée** : la préparation et le transfert continuent seuls, téléphone verrouillé compris (serveur 1.31.1), avec le suivi en direct et son pourcentage sur l'écran verrouillé et la Dynamic Island, puis « Prêt à regarder ». Le hors ligne appartient au compte connecté sur l'iPhone
- **Lecteur repensé** : réglages, sous-titres et épisodes dans des panneaux clairs façon Apple, l'heure et la batterie avec les commandes, bouton image dans l'image, AirPlay, et « Vous regardez encore ? » qui met en pause comme sur l'ordinateur
- **Une ouverture animée** : le logo s'assemble, appuie sur lecture et vous ouvre l'app
- **Des erreurs claires** : chaque problème dit sa cause et ce que l'on peut faire
- **Sous-titres plus grands par défaut**, nouvel en-tête de « Pour vous », boutons plus sobres

### EN
- **Watch Together comes to iPhone and iPad**: start a session or join a friend's, as a group or in affinity mode, perfectly in sync with the web, the computer and other phones, even when one of you watches at reduced quality. The chat keeps up: emoji, reactions and GIFs at will, and "… is typing" (server 1.31.1)
- **A session stays on the device that joined it**: your other devices no longer start on their own; they only offer to join here
- **Nobody skips the intro before everyone is there**
- **"Who's watching?" at launch** when the family has several profiles, with the PIN if the profile has one; at every launch, unless you tick "Don't ask at startup" on this device. Then, just once: set a PIN, pick the home rows, choose your photo among 36 characters or your own
- **Family invitations wait for you at launch**, to accept or decline in one tap
- **Settings reorganized**: Account, Playback and appearance, TVs and devices, Offline, Notifications, Help. Each setting says whether it follows your account on all your devices or stays on this device; the finest settings stay in the computer app
- **Your rights everywhere**: you only see what you are allowed to watch and do, and a change made on the computer applies at once
- **Notifications redesigned**: a center that opens full screen, and a notification read or swiped away here is read everywhere
- **Keep offline, even with the app closed**: preparing and transferring carry on by themselves, locked phone included (server 1.31.1), with live tracking and its percentage on the Lock Screen and the Dynamic Island, then "Ready to watch". Offline belongs to the account signed in on the iPhone
- **Redesigned player**: settings, subtitles and episodes in clear Apple-style panels, time and battery with the controls, picture-in-picture button, AirPlay, and "Still watching?" that pauses like on the computer
- **An animated opening**: the logo assembles, presses play and opens the app for you
- **Clear errors**: every problem says its cause and what you can do
- **Larger subtitles by default**, new "For you" header, calmer buttons

## [1.11.0]
<!-- Bloc nu : Google Play (500 caractères), qui a la 1.10.3 depuis le 04/10. -->
### FR
- **Appareils et TV** dans le Profil : jumelage dès le dernier caractère
- **Lecture fluide** : 120 Hz pour un film à 24 i/s
- **Jellyfin redémarre ?** La lecture continue (serveur 1.24.0)
- **Qualité réduite plus fine** (HEVC), son d'origine gardé
- Famille en vert, TV déjumelée retirée aussitôt
- **Hors ligne** direct : un message dit la cause
- Serveur ancien : rien ne casse
- « Là où vous en étiez » pour les titres entamés
- Le clavier ne recouvre plus les champs
- « Vous regardez encore ? », PIN conseillé

### EN
- **Devices and TVs** in Profile: pairing on the code's last character
- **Smooth playback**: 120 Hz for 24 fps films
- **Jellyfin restarting?** Playback continues (server 1.24.0)
- **Sharper reduced quality** (HEVC), original audio kept
- Family in green, unpaired TV removed at once
- **Offline** right away: a message says why
- Older server: nothing breaks, new features wait
- "Where you left off" for in-progress titles
- The keyboard no longer covers text fields
- “Still watching?”, suggested PIN

## [ios-1.11.0]
<!-- Bloc iOS (App Store Connect, 4000 caractères) : l'App Store part de la 1.10.3, soumise le 04/10. La cadence de l'écran est propre à Android : absente ici. -->
### FR
- **« Appareils et TV » a sa place dans le Profil, juste sous Compte** : un appui, et l'on saisit le code de la TV ; les appareils jumelés suivent, prêts à être révoqués
- **Le jumelage part dès le dernier caractère du code**, accepte aussi le code d'une TV configurée à la main, et « Jumeler une autre TV » repart sans quitter l'écran ; une TV déjumelée quitte aussitôt la liste
- **Jellyfin redémarre pendant un film ?** Avec le serveur 1.24.0, la lecture continue sur ce qui est déjà chargé, sans rechargement à son retour ; le message est temporaire, et l'écran « serveur injoignable » ne recouvre plus le lecteur
- **Qualité réduite plus fine** (HEVC quand le serveur l'autorise), et le son d'origine gardé avec le lecteur avancé
- **L'épisode suivant revérifie la connexion** avant de choisir sa qualité
- **Famille** : rejoindre une famille ou changer son code PIN s'annonce par une coche verte, et non plus par un triangle rouge
- **Hors ligne** : l'application y passe directement, sans fenêtre bloquante ; un message temporaire dit si l'appareil n'a pas de réseau, si le serveur Tentacle est hors ligne ou si Jellyfin est injoignable
- La rangée des titres entamés s'appelle désormais « Là où vous en étiez »
- **Les nouveaux ajouts arrivent en direct** sur l'accueil, et les rangées se mettent à jour sans recharger toutes leurs affiches
- Nouvel écran Crédits › Licences : la licence de l'app et le texte complet de chaque composant, même hors ligne
- **« Vous regardez encore ? »** : après une heure et demie de lecture sans un geste, la question paraît en bas à droite, puis la lecture se met en pause ; réglable dans Lecture, pour tous vos appareils, hors ligne compris (serveur 1.30.0)
- **Famille** : rejoindre une famille propose aussitôt un code PIN, en expliquant pourquoi, et un profil sans code reçoit une « Action recommandée » (serveur 1.30.0)

### EN
- **"Devices and TVs" now has its own spot in Profile, right under Account**: one tap and you type the TV's code; your paired devices follow, ready to revoke
- **Pairing starts as soon as the last character of the code is typed**, also accepts the code of a manually configured TV, and "Pair another TV" starts again without leaving the screen; an unpaired TV leaves the list right away
- **Jellyfin restarts during a movie?** With server 1.24.0, playback continues from what is already loaded, with no reload when it comes back; the message is temporary, and the "server unreachable" screen no longer covers the player
- **Sharper reduced quality** (HEVC when the server allows it), and original audio kept with the advanced player
- **The next episode re-checks the connection** before picking its quality
- **Family**: joining a family or changing your PIN now shows a green check, no longer a red triangle
- The in-progress row is now called "Where you left off"
- **Offline**: the app goes straight to offline mode, with no blocking screen; a short message says whether the device has no network, the Tentacle server is offline, or Jellyfin can't be reached
- **New additions arrive live** on Home, and rows update without reloading all their posters
- New Credits › Licenses screen: the app's license and the full text of every component, even offline
- **“Are you still watching?”**: after an hour and a half of playback without a gesture, the question shows up at the bottom right, then playback pauses; adjustable in Playback, for all your devices, offline included (server 1.30.0)
- **Family**: joining a family suggests a PIN right away, explaining why, and a profile without one gets a “Recommended action” (server 1.30.0)

## [1.10.3]
<!-- Bloc nu : Google Play (500 caractères), qui a déjà la 1.10.2. L'App Store, resté à la 1.8.2, a son bloc ios-. -->
### FR
- **Famille** : invitations, profils invités et PIN pour vos Apple TV
- **Profil rangé en six rubriques**
- **Des erreurs claires**, et pourquoi la qualité baisse
- **Plus d'image en blocs** dans l'action
- L'accueil et les extensions ne se bloquent plus au retour
- Barre d'onglets lisible, navigation plus fluide

### EN
- **Family**: invitations, guest profiles and PIN for your Apple TVs
- **Profile organized in six sections**
- **Clear errors**, and why quality drops
- **No more blocky picture** in action scenes
- Home and extensions no longer get stuck when you come back
- Clearer tab bar, smoother navigation

## [ios-1.10.3]
<!-- Bloc iOS (App Store Connect, 4000 caractères) : l'App Store en est resté à la 1.8.2 (les 1.10.x n'y ont pas été publiées) — tout depuis. -->
### FR
- **Famille** : créez votre famille, invitez des comptes du serveur ou ajoutez des profils invités pour vos Apple TV, avec un code PIN facultatif ; une invitation s'affiche à l'ouverture de l'app, en direct, ou depuis sa notification
- **Le profil se range en six rubriques claires** (Compte, Lecture, Apparence, Notifications, Serveur, Aide), avec deux colonnes sur iPad ; le thème se choisit sur des aperçus et la langue en un geste
- **Qualité réduite : le lecteur dit pourquoi** (réseau, limite Internet fixée sur Jellyfin, ou vidéo convertie par le serveur) ; sauter pendant une vidéo convertie montre un chargement, et plusieurs sauts rapides ne relancent la conversion qu'une fois
- **La grande carte de l'accueil reste à sa place** au retour d'un autre onglet, et une page d'extension restée longtemps en arrière-plan se recharge d'elle-même
- **Quand une lecture ou une page échoue, l'app dit pourquoi** et propose quoi faire : Réessayer, Qualité réduite, Autre version, Sans sous-titres. Serveur injoignable, connexion perdue, fichier introuvable, session expirée : chaque cause a ses mots, et les détails techniques restent repliés
- **Vos statistiques** : temps devant l'écran, genres, films et acteurs préférés, records, « VF ou VO ? » — à partager par un lien public, révocable à tout moment
- **La saga d'un film** sur sa fiche, et **des saisons bien plus rapides** : la saison en cours s'ouvre d'emblée
- **Bande-annonce** : un bouton sur la fiche, les bandes-annonces de saison, les bonus, et un guide dans Aide › Bandes-annonces
- **Un appui long, les mêmes actions partout** : cartes, recherche, Ma liste, épisodes ; « Sur cet appareil » pour ce que vous gardez hors ligne
- **Hors ligne** : un titre gardé s'ouvre dans la nouvelle fiche, et l'accueil hors ligne propose Reprendre, À suivre et la place utilisée
- **Avec Jellyfin 12** : le choix de la version, « Fait partie de », les filtres par langue et la VO parmi vos langues préférées
- **Les vidéos HEVC « hev1 » ont une image** sur iPhone et iPad
- **Plus d'image en blocs dans les scènes d'action quand la qualité baisse**, et la qualité automatique suit enfin le vrai débit du réseau
- **La reprise au bon endroit**, même quand Jellyfin 12.1 écrit la position en retard ; la lecture directe tient pendant une panne du serveur et marche dès l'ouverture de l'app
- **Une barre d'onglets plus lisible** sur tous les fonds, et le bouton principal des bannières aux couleurs de Tentacle
- **Les avertissements d'administration s'effacent seuls** et se masquent pour de bon
- **Navigation plus fluide**, surtout sur iPad ; la vibration ne vient plus qu'à l'action validée
- Réinstaller l'app ouvre bien l'écran de connexion, et l'app s'ouvre directement sur l'adresse du serveur

### EN
- **Family**: create your family, invite server accounts or add guest profiles for your Apple TVs, with an optional PIN; an invitation appears when you open the app, in real time, or from its notification
- **Your profile is now organized into six clear sections** (Account, Playback, Appearance, Notifications, Server, Help), with two columns on iPad; pick your theme from live previews and your language in one tap
- **Quality lowered: the player now says why** (network, an Internet limit set on Jellyfin, or video converted by the server); skipping in converted video shows loading, and several quick skips restart the conversion only once
- **The large home card stays in place** when you come back from another tab, and an extension page left in the background for a long time reloads by itself
- **When playback or a page fails, the app says why** and what to do: Retry, Lower quality, Other version, No subtitles. Server unreachable, connection lost, file not found, session expired: each cause has its own words, and technical details stay folded away
- **Your stats**: screen time, genres, favorite movies and actors, records, "Dubbed or original?" — shareable through a public link, revocable at any time
- **A movie's saga** on its page, and **much faster seasons**: the current season opens right away
- **Trailer**: a button on the title page, season trailers, extras, and a guide in Help › Trailers
- **One long press, the same actions everywhere**: cards, search, My list, episodes; "On this device" for what you keep offline
- **Offline**: a kept title opens in the new title page, and the offline home offers Resume, Up next and the space used
- **With Jellyfin 12**: version choice, "Part of", language filters and original language among your preferred ones
- **"hev1" HEVC videos have a picture** on iPhone and iPad
- **No more blocky picture in action scenes when quality drops**, and automatic quality finally follows the real network bandwidth
- **Resume at the right spot**, even when Jellyfin 12.1 writes the position late; direct streaming holds through a server outage and works as soon as the app opens
- **A clearer tab bar** on any background, and the main banner button in Tentacle colors
- **Admin warnings fade on their own** and can be hidden for good
- **Smoother navigation**, especially on iPad; vibration now only comes when an action is confirmed
- Reinstalling the app now shows the sign-in screen, and the app opens straight on the server address

## [1.10.2]
### FR
- **La qualité automatique suit enfin le vrai débit** : la mesure du réseau était fausse, la qualité ne baissait jamais sur une connexion lente
- **La lecture directe marche dès l'ouverture de l'app**, sans attendre un retour au premier plan
- **Demander les saisons qui manquent** à une série depuis la recherche, par l'appui long
- Corrections et stabilité

### EN
- **Automatic quality finally follows the real bandwidth**: the network measurement was wrong, so quality never dropped on a slow connection
- **Direct streaming works as soon as the app opens**, without waiting to come back to the foreground
- **Request the seasons a series is missing** from search, with a long press
- Fixes and stability

## [1.10.1]
<!-- Bloc nu : Google Play, 500 caractères. Le bloc ios- ajoute le HEVC « hev1 », qu'Android lisait déjà. -->
### FR
- **La reprise au bon endroit** : la fiche montre la position quittée dès la sortie du lecteur, même quand Jellyfin 12.1 l'écrit en retard
- **La lecture directe tient** pendant une panne du serveur
- **Le logo des films et des séries** dans la bannière d'accueil ; s'il ne se charge pas, le titre reprend sa place
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture »

### EN
- **Resume at the right spot**: the title page shows the position you left as soon as you leave the player, even when Jellyfin 12.1 writes it late
- **Direct streaming holds** through a server outage
- **The logo of movies and series** in the home banner; if it fails to load, the title takes its place back
- A title already watched, played again then left partway, comes back in "Continue watching"

## [ios-1.10.1]
<!-- Bloc iOS (App Store Connect, 4000 caractères) : la version complète. -->
### FR
- **Les vidéos HEVC « hev1 » ont une image sur iPhone et iPad** : ces fichiers MP4 s'affichaient en noir, le son seul, sans la moindre erreur. Ils passent désormais par le lecteur avancé ; avec le lecteur système (AirPlay, ou le réglage qui l'impose), le serveur les remuxe, l'image copiée, jamais réencodée
- **La fiche montre la position quittée dès la sortie du lecteur**, même quand Jellyfin 12.1 l'écrit en retard ou la perd : « Reprendre » repart du bon endroit, avec une seule réécriture si la position manque encore 20 s plus tard
- **La lecture directe tient pendant une panne** : une coupure passagère du serveur Tentacle ou de Jellyfin la coupait jusqu'au redémarrage de l'app ; elle reprend désormais dès que le serveur répond
- **Le bon logo dans la bannière d'accueil et à l'ouverture du lecteur** : celui du film ou de la série, celui de la série sur un épisode ; un logo qui ne se charge pas laisse la place au titre
- Un titre déjà vu, relancé puis quitté en cours de route, revient dans « Reprendre la lecture », même quand la lecture passe par le serveur Tentacle

### EN
- **"hev1" HEVC videos have a picture on iPhone and iPad**: these MP4 files showed black, sound only, without any error. They now go to the Advanced player; with the System player (AirPlay, or the setting that forces it), the server remuxes them, the picture copied, never re-encoded
- **The title page shows the position you left as soon as you leave the player**, even when Jellyfin 12.1 writes it late or loses it: "Resume" starts from the right spot, with a single rewrite if the position is still missing 20 s later
- **Direct streaming holds through an outage**: a brief Tentacle server or Jellyfin outage turned it off until the app was restarted; it now comes back as soon as the server answers
- **The right logo in the home banner and when the player opens**: the movie's or the series', the series' on an episode; a logo that fails to load leaves room for the title
- A title already watched, played again then left partway, comes back in "Continue watching", even when playback goes through the Tentacle server

## [1.10.0]
<!-- Bloc nu : Google Play, 500 caractères. Le bloc ios- porte la version complète. -->
### FR
- **Vos statistiques** : temps passé, genres, records, « VF ou VO ? », à partager par un lien
- **La saga d'un film** sur sa fiche
- **Saisons plus rapides**, la saison en cours d'emblée
- **Bande-annonce** : un bouton sur la fiche, les bonus, et un guide dans l'Aide
- **Un appui long** ouvre les mêmes actions sur toutes les cartes
- **Hors ligne** : la nouvelle fiche et un accueil repensé
- **Avec Jellyfin 12** : choix de la version, filtres de langue, VO
- **Premier lancement** dans la langue du téléphone

### EN
- **Your stats**: time spent, genres, records, "Dubbed or original?", shareable through a link
- **A movie's saga** on its page
- **Faster seasons**, the current season right away
- **Trailer**: a button on the title page, extras, and a guide in Help
- **A long press** opens the same actions on every card
- **Offline**: the new title page and a redesigned home
- **With Jellyfin 12**: version choice, language filters, original language
- **First launch** in your phone's language

## [ios-1.10.0]
<!-- Bloc iOS (App Store Connect, 4000 caractères) : la version complète. -->
### FR
- **Vos statistiques** : un nouvel écran dit votre temps devant l'écran, vos genres, vos films préférés et vos acteurs favoris, vos records, ce que vous écoutez vraiment (« VF ou VO ? ») et l'origine des titres. Un lien public les partage, sans compte ni lecture possible, et se révoque à tout moment
- **La saga d'un film** sur sa fiche : tous les volets dans l'ordre, ceux que vous avez vus et celui qui vient ensuite
- **Saisons et épisodes bien plus rapides** : la saison en cours s'ouvre d'emblée, et les pastilles de saison se lisent sur n'importe quelle image
- **Bande-annonce** : un bouton sur la fiche, et les bandes-annonces de saison, les bonus et les bandes-annonces locales enfin visibles. Un guide dans Aide › Bandes-annonces, et un rappel discret sur la fiche quand le serveur n'est pas réglé ; on peut le masquer pour de bon, sur tous ses appareils
- **Un appui long, les mêmes actions partout** : sur toutes les cartes, dans la recherche, Ma liste et les lignes d'épisodes. Un seul marqueur « vu », et « Sur cet appareil » pour ce que vous gardez hors ligne
- **Hors ligne** : un titre gardé s'ouvre dans la nouvelle fiche, et l'accueil hors ligne propose Reprendre, À suivre et la place utilisée sur le téléphone
- **Recommandations** : un « j'aime » dans Affiner met le cœur au titre, même s'il n'arrive dans la bibliothèque que plus tard ; un titre ajouté à Ma liste, aimé, vu ou noté quitte « Pour vous » quand vous refermez sa feuille ; un titre seulement dans Ma liste ne fausse plus vos goûts
- **Affiner** : glisser vers le bas passe le titre, et la carte jugée part proprement, au-dessus de la suivante
- **Avec Jellyfin 12** : le choix de la version d'un film ou d'un épisode, « Fait partie de » sur la fiche, le filtre des bibliothèques par langue audio ou de sous-titres, et la VO parmi vos langues audio préférées
- **La fiche se lit sur les images claires**, et les pastilles des affiches dans les deux thèmes
- Une saison contenant un épisode très court ne fait plus planter la liste des épisodes
- **Au premier lancement, l'app parle la langue du téléphone**, mention légale comprise

### EN
- **Your stats**: a new screen shows your screen time, your genres, your favorite movies and actors, your records, what you really listen to ("Dubbed or original?") and where your titles come from. A public link shares them, with no account and nothing playable, and can be revoked at any time
- **A movie's saga** on its page: every installment in order, the ones you have watched and the one that comes next
- **Much faster seasons and episodes**: the current season opens right away, and season pills read on any image
- **Trailer**: a button on the title page, and season trailers, extras and local trailers finally visible. A guide in Help › Trailers, and a discreet reminder on the title page when the server is not set up; it can be hidden for good, on all your devices
- **One long press, the same actions everywhere**: on every card, in search, My list and episode rows. A single "watched" marker, and "On this device" for what you keep offline
- **Offline**: a kept title opens in the new title page, and the offline home offers Resume, Up next and the space used on the phone
- **Recommendations**: a "like" in Refine hearts the title, even if it only reaches the library later; a title added to My list, liked, watched or rated leaves "For you" when you close its sheet; a title that is only in My list no longer skews your taste
- **Refine**: swiping down skips the title, and the judged card leaves cleanly, above the next one
- **With Jellyfin 12**: pick the version of a movie or an episode, "Part of" on the title page, filter libraries by audio or subtitle language, and original language among your preferred audio languages
- **The title page reads on light images**, and poster badges in both themes
- A season with a very short episode no longer crashes the episode list
- **On first launch, the app speaks your phone's language**, legal notice included

## [1.9.0]
### FR
- **Une fiche refaite** : l'image en grand, le logo, la note et vos marqueurs, et les images en plein écran
- **Notez vos titres** depuis la fiche ou d'un appui long
- **Affiner**, dans Pour vous : jugez des titres d'un glissement pour affiner vos recommandations
- **Bibliothèque, Ma liste et Mes favoris refaits**
- **Un seul retour** après une suite de titres similaires
- **La page d'un acteur**, en touchant son portrait
- **Connexion et inscription refaites**
- **Les titres gardés hors ligne** : un bilan clair, la bascule du mode hors ligne et « Réessayer »
- **Partagez vos titres likés** depuis le téléphone

### EN
- **A redesigned title page**: a large image, the logo, the rating and your markers, and full-screen images
- **Rate your titles** from the title page or with a long press
- **Refine**, in For You: judge titles with a swipe to fine-tune your recommendations
- **Library, My list and My favorites redesigned**
- **One back** after a chain of similar titles
- **An actor's page**, by tapping their portrait
- **Sign in and sign up redesigned**
- **Titles kept offline**: a clear summary, the offline mode switch and "Retry"
- **Share your liked titles** from your phone

## [1.8.2]
### FR
- **Une photo de profil à jour** : changée, ajoutée ou retirée depuis un autre appareil, elle se met à jour dès l'ouverture de l'app, et quand on y revient
- **Changer sa photo depuis l'app** n'affiche plus d'erreur alors que la photo était bien envoyée
- **Un profil refait** : thème et langue se choisissent sur place, chaque page de réglages est plus claire, et la tablette affiche la liste et le réglage côte à côte

### EN
- **An up-to-date profile picture**: changed, added or removed from another device, it updates as soon as the app opens, and whenever you come back to it
- **Changing your picture from the app** no longer shows an error when the picture was actually sent
- **A redesigned profile**: theme and language are picked in place, every settings page is clearer, and tablets show the list and the setting side by side

## [ios-1.8.1]
<!-- Bloc iOS (App Store Connect, 4000 caractères) : la version complète. Le
     bloc nu, lu par Google Play, tient dans 500 caractères. -->
### FR
- **Une recherche qui propose** : le moteur de Tentacle répond à chaque lettre, corrige les fautes (« Résultats pour … ») et complète le titre en gris. Toutes les barres, celles des bibliothèques, de Ma liste et de Mes favoris comprises, proposent pendant la frappe des suggestions et les meilleurs résultats
- **La filmographie d'un acteur** s'ouvre d'un toucher sur sa photo, dans la fiche d'un titre
- **Une nouvelle Bibliothèque** : on arrive directement dans la dernière ouverte, et une capsule passe de Films à Séries à Animés d'un geste
- **Extensions** : l'onglet ouvre un menu de toutes les extensions et de leurs pages ; une seule extension installée donne son nom à l'onglet, qui y mène directement
- **Un écran de chargement plein écran** au lancement d'un film, avec son affiche, qu'on peut quitter sans attendre
- **Le tableau de bord de Jellyfin pilote l'application** : pause, reprise, arrêt, pistes. Les messages de l'administrateur s'affichent même en pleine lecture, avec leur compte à rebours
- **Administrateurs : « Sessions en direct »** dans le profil : qui regarde quoi et comment le média arrive (lecture directe, remux, transcodage audio ou transcodage, et pourquoi). Pause, arrêt et message, pour une personne ou tout un groupe Watch Together, chaque commande suivie jusqu'à son effet
- **Quitter la lecture arrête vraiment tout** : toucher ensuite une notification ne fait plus réapparaître le lecteur, et l'app ne se croit plus en lecture en arrière-plan
- **L'accueil à l'affiche** : sur téléphone, la carte à la une montre l'affiche du titre, cadrée en entier, et le liseré clair de ses bords a disparu
- **Un en-tête allégé** : Ma liste, Mes favoris et Sur cet appareil se retrouvent sous « Mes contenus », à côté de la recherche et des notifications
- **Trier et filtrer, en un seul endroit** : dans les bibliothèques, Ma liste et Mes favoris, une seule rangée au-dessus des titres, et tout le reste — tri, visionnage, genres, années — dans un panneau ; les filtres posés se retirent d'un toucher. Le tri et les genres des filtres avancés agissent enfin sur la grille
- **Revenir en haut** d'une bibliothèque d'un toucher, après un long défilement
- **Des notifications plus lisibles**, avec « Sélectionner » et « Tout marquer lu » à portée de doigt
- **iPad** : en paysage, le menu du rail n'est plus caché sous l'en-tête
- **Profil** : les réglages regroupés, les appareils ensemble
- Nécessite un serveur 1.19.0 ou plus

### EN
- **Search that suggests**: Tentacle's engine answers with every letter, fixes typos ("Results for …") and completes the title in grey. Every bar, including the libraries, My List and My Favorites, suggests while you type: suggestions and top results
- **An actor's filmography** opens with one tap on their photo from a title's page
- **A new Library**: you land straight in the last one you opened, and a capsule switches between Movies, Shows and Anime in one swipe
- **Extensions**: the tab opens a menu with every extension and its pages; with a single extension installed, the tab takes its name and leads straight to it
- **A full-screen loading screen** when a film starts, with its poster, that you can leave without waiting
- **Jellyfin's dashboard controls the app**: pause, resume, stop, tracks. Administrator messages show up even during playback, with their countdown
- **Administrators: "Live sessions"** in your profile: who is watching what and how the media gets there (direct play, remux, audio transcode or transcoding, and why). Pause, stop and message, for one person or a whole Watch Together group, each command tracked until it takes effect
- **Leaving playback really stops everything**: tapping a notification afterwards no longer brings the player back, and the app no longer thinks it is still playing in the background
- **A poster-first home**: on phones, the featured card shows the title's poster, framed in full, and the light line along its edges is gone
- **A lighter header**: My List, My Favorites and On this device now sit under "My content", next to search and notifications
- **Sort and filter in one place**: in libraries, My List and My Favorites, a single row above the titles and everything else — sort, watch status, genres, years — in one panel; active filters are removed with one tap. Sorting and genres from the advanced filters finally apply to the grid
- **Back to top** of a library in one tap, after a long scroll
- **Clearer notifications**, with "Select" and "Mark all as read" within reach
- **iPad**: in landscape, the rail menu is no longer hidden under the header
- **Profile**: settings regrouped, devices together
- Requires a server on 1.19.0 or newer

## [1.8.1]
### FR
- **Une recherche qui propose** : le moteur de Tentacle à chaque lettre, fautes corrigées, suggestions et meilleurs résultats dans toutes les barres
- **Bibliothèque** : Films, Séries, Animés d'un geste, tri et filtres réunis
- **L'accueil à l'affiche**, un en-tête allégé
- **La filmographie d'un acteur** d'un toucher
- **Chargement plein écran**, qu'on peut quitter
- **Messages de l'administrateur**, même en lecture
- **Administrateurs : « Sessions en direct »**
- Nécessite un serveur 1.19.0 ou plus

### EN
- **Search that suggests**: Tentacle's engine with every letter, typos fixed, suggestions and top results in every bar
- **Library**: Movies, Shows, Anime in one swipe, sorting and filters together
- **A poster-first home**, a lighter header
- **An actor's filmography** in one tap
- **Full-screen loading** you can leave
- **Administrator messages**, even during playback
- **Administrators: "Live sessions"**
- Requires a server on 1.19.0 or newer

## [1.8.0]
### FR
- **Tout se lit tel quel** : un lecteur avancé prend ce que le lecteur du système refuse — MKV, DTS, TrueHD, HEVC 10 bits, AVI, sous-titres ASS et PGS. Plus de conversion par le serveur
- **Changer de langue ou de sous-titre ne relance plus rien**
- **AirPlay en cours de lecture**, et retour au lecteur avancé dès qu'il s'arrête
- **Hors ligne avec toutes les pistes** du fichier, langues et sous-titres compris
- **Réglages › Lecture** : choix du moteur, sous-titres stylés, taille et position

### EN
- **Everything plays as it is**: an advanced player takes what the system player refuses — MKV, DTS, TrueHD, 10-bit HEVC, AVI, ASS and PGS subtitles. No more server conversion
- **Switching language or subtitle no longer restarts anything**
- **AirPlay during playback**, and back to the advanced player as soon as it stops
- **Offline with every track** of the file, languages and subtitles included
- **Settings › Playback**: engine choice, styled subtitles, size and position

## [1.7.1]
### FR
- **Sans connexion utilisable, l'application passe d'elle-même sur ce qui est sur l'appareil** : Wi-Fi coupé, mode avion, réseau sans données ou serveur qui ne répond pas à temps — le catalogue local s'affiche, avec la cause, même s'il est vide, et l'accueil revient de lui-même dès que le serveur répond à nouveau
- **Le voile « le serveur fait une pause » n'accuse plus le serveur quand c'est la connexion qui manque** : il ne s'affiche que si le serveur (ou Jellyfin) est réellement en cause, et propose alors « Passer hors ligne »
- **Réduire la taille d'un titre redevient possible** : le choix 1080p / 720p / 480p était parti, et il disparaissait entièrement dès qu'un fichier devait être réemballé pour l'appareil — c'est-à-dire sur presque tous les MKV
- **Un compte sans « mode allégé » garde quand même ses titres** : le réemballage ne recompresse rien, il n'a donc plus à demander ce droit-là ; seules les options de réduction de qualité disparaissent
- **Jamais un titre sans le son** : une piste que le format d'arrivée refusait était abandonnée en silence, et le titre s'annonçait prêt ; il est maintenant refusé, avec la raison. Un titre dont le serveur ne peut pas convertir l'audio n'est plus proposé au réemballage
- **Une pause ou un abandon ne repart plus tout seul** : arrêté depuis la notification ou depuis la fiche, un transfert était pris pour une panne et relancé cinq secondes plus tard — et une application fermée dans la foulée le retrouvait relancé au démarrage suivant
- **Deux avertissements cessent de mentir** : « vous perdez de la qualité » ne s'affiche plus quand une version sans perte existe à côté, et « une seule piste audio est conservée » disparaît quand le titre n'en a aucune
- Nécessite un serveur 1.17.2 ou plus

### EN
- **Without a usable connection, the app switches on its own to what is on the device**: Wi-Fi off, airplane mode, a network without data or a server that does not answer in time — the local catalog shows up, with the cause, even when empty, and the home comes back on its own once the server answers again
- **The "server is taking a break" veil no longer blames the server when the connection is missing**: it only shows when the server (or Jellyfin) really is at fault, and then offers "Go offline"
- **Shrinking a title is possible again**: the 1080p / 720p / 480p choice had gone, and it vanished entirely as soon as a file had to be repackaged for the device — that is, on almost every MKV
- **An account without "light mode" still keeps its titles**: repackaging recompresses nothing, so it no longer asks for that right; only the quality-reduction options disappear
- **Never a title without sound**: a track the target format refused was dropped in silence and the title announced itself ready; it is now refused, with the reason. A title whose audio the server cannot convert is no longer offered for repackaging
- **A pause or an abort never restarts on its own**: stopped from the notification or from the list, a transfer was taken for a failure and retried five seconds later — and an app closed right after found it running again on the next launch
- **Two warnings stop lying**: "you lose quality" no longer shows when a lossless version sits next to it, and "only one audio track is kept" disappears when the title has none
- Requires a server on 1.17.2 or newer

## [1.7.0]
### FR
- **Rien n'est gardé en moins bien** : un titre que l'appareil sait lire est gardé tel quel, sinon réemballé sans retoucher l'image ; la version recompressée n'arrive plus qu'en dernier recours, et le dit
- **Depuis un épisode, on garde ce qu'on veut** : cet épisode, sa saison ou toute la série, épisode par épisode ou saison par saison, avec la place occupée avant de se décider
- **Une saison entière tient l'écran verrouillé** : elle ne s'arrête plus au premier épisode quand le téléphone se met en veille, et ce qui est arrivé pendant ce temps n'est pas redemandé
- **Android : la notification montre l'avance** et permet de tout mettre en pause sans rouvrir l'application ; le même bouton existe dans « Sur cet appareil »
- **« Marquer comme vu » ne marque plus que ce qu'on désigne** — un épisode reste un épisode, et le bouton change de couleur tout de suite
- **« Prochains épisodes » suit vos gestes** : revenir sur un épisode marqué vu le remet en tête, au lieu de rester sur le suivant
- **Une saison n'apparaît plus deux fois** dans la liste des saisons à garder
- **Une affiche qui manquait revient** : celle de la série s'affiche pour un épisode sans vignette, et une image refusée est redemandée au lieu de laisser une case grise
- **Le dialogue dit qu'il continue plus bas**, au lieu de couper son contenu sans prévenir
- **Plus d'écran figé** après « Garder l'épisode » depuis un appui long
- **Le réglage « supprimer après visionnage » d'un titre répond** depuis sa fiche d'actions
- **Les titres se préparent un par un**, sans se disputer la connexion : le suivant attend son tour au lieu de ralentir le premier
- **Un titre dont la finalisation échoue n'est plus perdu** : elle se retente seule, sans reprendre le transfert depuis le début, et jusqu'à trois relances automatiques suivent une erreur passagère
- **« Sur cet appareil » dit la vérité** : taille réelle, débit et temps restant, étape en cours (transfert puis finalisation), cause exacte d'une erreur et délai avant la prochaine tentative ; l'espace occupé se recale sur ce qui est réellement sur le téléphone
- **Une coupure ne fait plus tout recommencer sur iPhone** : le transfert reprend là où il s'était arrêté
- **L'application explique sa bascule hors ligne** au lieu de basculer en silence, et distingue « aucun réseau sur cet appareil » d'un serveur qui ne répond pas
- **Le hors ligne arrive sur le téléphone** : « Garder hors ligne » depuis la fiche d'un film, d'un épisode, d'une saison ou de toute une série — sans perte de qualité, pistes et sous-titres compris ; les titres se lisent sans réseau, avec leurs aperçus, leurs sous-titres et l'épisode suivant
- **Un accueil hors ligne à part entière** : bandeau cinématique avec le logo du titre et la reprise, résumé de l'appareil, recherche, filtre par bibliothèque (Films, Séries, Animés…), fiches de série et de titre avec synopsis, casting et épisodes — aussi accessible en ligne depuis « Sur cet appareil »
- **Lecture locale sans une seule requête**, même en ligne : les vrais noms des pistes audio et des sous-titres, vos préférences de langue (du titre, de la bibliothèque, puis du compte Jellyfin), le saut d'intro et de générique ; la progression et les titres vus se synchronisent dans les deux sens au retour en ligne
- **Transferts en arrière-plan** (réglable, activé par défaut), Wi-Fi seulement respecté jusqu'au retour du Wi-Fi, notification quand un titre est prêt, suppression automatique après visionnage, espace occupé dans les réglages
- **Bascule hors ligne immédiate** quand le réseau tombe, pastille dans l'en-tête et retour en ligne d'un geste dès que le serveur répond ; un titre absent de l'appareil le dit tout de suite ; mode Économie de données automatique en cellulaire
- **Adapté à la tablette**, portrait comme paysage
- **Un onglet « Pour vous »** : vos recommandations, avec un carrousel, les raisons sous chaque affiche, un filtre par plateforme et vos acteurs
- **Un seul onglet « Extensions »** réunit toutes les pages de vos plugins, le nom du plugin en tête
- **Personnalisation depuis le mobile** : bandeau, rangées, densité, recommandations — et vos réglages suivent en direct sur vos autres appareils
- **Barre d'onglets refaite** : sélection qui glisse, rebond à l'appui, contrôles aux couleurs du web
- **L'accueil suit votre compte** : les rangées et leur ordre choisis dans les réglages du web s'appliquent ici tels quels — « Mes favoris » et « Déjà visionné » compris
- **Les recommandations arrivent sur l'accueil** : « Pour vous » et les autres rangées, les mêmes que sur le web ; un titre hors bibliothèque s'ouvre dans le catalogue Vigie
- **Le filtre de plateformes** du compte s'applique ; une puce à côté du titre le montre et le retire d'une croix, partout
- Les administrateurs voient un bandeau tant que la clé TMDB manque sur le serveur
- **Ma liste suit vos visionnages, pas vos clics** : un titre n'en sort plus parce qu'on a ouvert son lecteur, ni parce qu'on l'a marqué vu à la main — seulement une fois réellement regardé jusqu'au bout, un film ou le dernier épisode disponible d'une série, même en cours de diffusion ; une série sortie ainsi y revient d'elle-même dès qu'un nouvel épisode arrive, jamais si vous l'avez retirée vous-même
- **Les tickets vous suivent sur le téléphone** : un push pour chaque réponse, chaque changement de statut et — pour les administrateurs — chaque nouveau ticket ; un tap ouvre directement le ticket ; réglage dans Réglages → Notifications, activé par défaut
- **Les administrateurs gèrent les tickets depuis le mobile** : tous les tickets, l'auteur sur chaque carte, le statut se change depuis la fiche ; et chacun peut fermer son ticket en disant pourquoi
### EN
- **Nothing is kept in a lesser form**: a title this device can play is kept as it is, otherwise repackaged without touching the picture; the re-encoded version now only appears as a last resort, and says so
- **From an episode, keep what you want**: this episode, its season or the whole show, episode by episode or season by season, with the space it takes before you decide
- **A whole season survives a locked screen**: it no longer stops after the first episode when the phone sleeps, and what arrived meanwhile is not asked for again
- **Android: the notification shows the progress** and lets you pause everything without reopening the app; the same button lives in "On this device"
- **"Mark as watched" only marks what you point at** — an episode stays an episode, and the button changes colour right away
- **"Next episodes" follows what you do**: unmarking an episode brings it back to the front, instead of staying on the next one
- **A season no longer appears twice** in the list of seasons to keep
- **A missing poster comes back**: the show's poster stands in for an episode without a still, and a refused image is asked for again instead of leaving a grey tile
- **The dialog says it continues below**, instead of cutting its content without warning
- **No more frozen screen** after "Keep this episode" from a long press
- **A title's "delete after watching" setting responds** from its actions sheet
- **Titles are prepared one at a time**, without competing for the connection: the next one waits its turn instead of slowing the first
- **A title whose finalizing fails is no longer lost**: it retries on its own, without restarting the transfer, and up to three automatic retries follow a transient error
- **"On this device" tells the truth**: real size, speed and time left, current step (transfer then finalizing), the exact cause of an error and the delay before the next attempt; space used is realigned with what is actually on the phone
- **An outage no longer restarts everything on iPhone**: the transfer resumes where it stopped
- **The app explains why it went offline** instead of switching silently, and tells "no network on this device" apart from a server that does not answer
- **Offline arrives on the phone**: "Keep offline" from a movie, an episode, a season or a whole show — without losing quality, tracks and subtitles included; titles play without a network, with their previews, subtitles and the next episode
- **A full offline home**: cinematic banner with the title's logo and resume point, device summary, search, a filter by library (Movies, Shows, Anime…), series and title pages with synopsis, cast and episodes — also reachable online from "On this device"
- **Local playback without a single request**, even online: the real names of audio and subtitle tracks, your language preferences (title, library, then Jellyfin account), intro and credits skipping; progress and watched titles sync both ways when you are back online
- **Background transfers** (adjustable, on by default), Wi-Fi only honored until Wi-Fi is back, a notification when a title is ready, automatic deletion after watching, space used in the settings
- **Immediate offline switch** when the network drops, a pill in the header and one-tap return online as soon as the server answers; a title missing from the device says so right away; automatic Data saver mode on cellular
- **Tablet ready**, portrait and landscape
- **A "For you" tab**: your recommendations, with a carousel, the reasons under each poster, a platform filter and your favorite actors
- **A single "Extensions" tab** gathers every page of your plugins, with the plugin's name ahead of its pages
- **Personalization from your phone**: banner, row order, density and recommendation settings — and your settings reach your other devices live
- **Rebuilt tab bar**: sliding selection, bounce on tap, readable labels, controls in the web's colors
- **The home follows your account**: the rows and their order chosen in the web settings apply here as they are — "My favorites" and "Already watched" included
- **Recommendations reach the home**: "For you" and the other rows, the same as on the web; a title outside your library opens in the Vigie catalog
- **The account's platform filter** applies; a chip next to the title shows it and removes it with a cross, everywhere
- Administrators see a banner while the TMDB key is missing on the server
- **My List follows what you watch, not what you click**: a title no longer leaves it because its player was opened, nor because it was marked watched by hand — only once actually watched to the end, a movie or a series' last available episode, even one still airing; a series that left this way comes back on its own as soon as a new episode arrives, never if you removed it yourself
- **Tickets follow you on the phone**: a push for every reply, every status change and — for administrators — every new ticket; a tap opens the ticket directly; setting under Settings → Notifications, on by default
- **Administrators manage tickets from the phone**: every ticket, the author on each card, the status changes from the ticket view; and anyone can close their own ticket, saying why

## [1.6.0]
### FR
- L'interface rejoint celle du bureau : boutons en pilule blanche, dégradés violet → rose partout — barres de progression, lecture, sélections
- La bannière d'accueil devient une carte au halo de lumière, son texte entre en cascade
- La navigation s'efface en défilant, revient d'un geste
- Pendant le générique, une carte discrète propose la suite — la vidéo reste visible ; l'affiche de fin n'occupe l'écran qu'à la vraie fin
- La liste des épisodes s'ouvre SUR l'épisode en cours
- En paysage, les commandes s'écartent de la caméra
- « Réessayer » hors ligne montre enfin qu'il essaie
- Un épisode qui refusait de se lire (son Dolby copié) se lit
### EN
- The interface joins the desktop: white pill buttons, violet → pink gradients everywhere — progress bars, playback, selections
- The home banner becomes a card with a glow of light, its text cascades in
- The navigation slips away as you scroll, returns with a gesture
- During credits, a discreet card offers what's next — the video stays visible; the end poster only takes the screen at the very end
- The episode list opens ON the current episode
- In landscape, controls move clear of the camera
- The offline "Retry" finally shows it is trying
- An episode that refused to play (its Dolby audio copied) now plays

## [1.5.2]
### FR
- L'épisode qu'on vient de terminer est enfin coché sur la fiche de la série : rien ne rafraîchissait la liste en sortant du lecteur
- L'épisode suivant est celui d'APRÈS celui que vous venez de regarder : commencer une saison par son épisode 6 proposait le 1, et remettre un épisode en « non lu » le faisait revenir en tête
- Les quatre passages d'un épisode ont leur bouton : générique de début, résumé, générique de fin, aperçu du suivant. Un seul bouton, qui compte et se refuse d'une croix — celle-ci ne paraît que sur l'image nue, l'habillage affiché le bouton reste là
- Des réglages de lecture, enfin : pour chaque passage, proposer un bouton, passer tout seul ou ne rien faire — avec le délai du saut automatique
- Ces réglages suivent votre compte : posés sur le téléphone, ils valent sur la télévision et l'ordinateur
- Un écran de fin à la fin d'un épisode, au lieu d'un retour sec à la fiche
- Le bouton « Passer l'intro » ne disparaît plus avec les commandes au bout de quatre secondes
### EN
- The episode you have just finished is at last ticked on the series page: nothing refreshed the list when leaving the player
- The next episode is the one AFTER what you just watched: starting a season at episode 6 used to offer episode 1, and marking an episode unwatched brought it back to the front
- All four passages within an episode get a button: opening titles, recap, closing credits, preview of the next. One button, which counts down and can be refused with a cross — the cross only appears over the bare picture; with the controls up, the button stays
- Playback settings, at last: for each passage, offer a button, skip on its own or do nothing — with the automatic skip delay
- Those settings follow your account: set on the phone, they apply on the television and the computer
- An end screen when an episode finishes, instead of dropping straight back to the details page
- The "Skip intro" button no longer vanishes with the controls after four seconds

## [1.5.1]
### FR
- Le serveur libère enfin la conversion vidéo dans tous les cas : changement de qualité ou de piste, sortie pendant le chargement, mise en veille prolongée, application fermée d'un coup. Plus de fichiers temporaires laissés derrière
- Les pages de plugins ne se terminent plus derrière la barre d'onglets : elle flotte au-dessus d'elles, et l'application lui indique de combien s'écarter
### EN
- The server now releases the video conversion in every case: quality or track change, leaving while it loads, a long spell in the background, a force-close. No leftover temporary files
- Plugin pages no longer end up behind the tab bar: it floats above them, and the app now tells them how far to stay clear

## [1.5.0]
### FR
- Notifications push : soyez prévenu des nouveaux ajouts à la bibliothèque, et — si le plugin Seer est configuré — quand un contenu que vous avez demandé devient disponible (réglages dans Profil › Préférences › Notifications)
- Liquid Glass natif sur iOS 26 : véritables effets de verre du système sur toute l'interface (barre du haut, onglets, cartes)
- Thème clair premium repensé, avec le mode automatique par défaut (suit votre système)
- Profil et réglages réorganisés en un hub clair avec écrans dédiés
### EN
- Push notifications: get notified about new library additions, and — when the Seer plugin is set up — when content you requested becomes available (settings in Profile › Preferences › Notifications)
- Native Liquid Glass on iOS 26: true system glass effects across the whole interface (top bar, tabs, cards)
- Redesigned premium light theme, with automatic mode as the default (follows your system)
- Profile and settings reorganized into a clear hub with dedicated screens

## [1.4.0]
### FR
- Thème clair, sombre ou automatique (suit le réglage du système), sur iPhone, iPad et tablettes Android
- Effets de verre Liquid Glass sur iOS 26 (activables dans Apparence)
- Réglages réorganisés : compte, apparence, lecture, mot de passe et appareils dans des écrans dédiés
- Correction : la liste des appareils jumelés s'affiche de nouveau correctement
- Alerte quand votre serveur Tentacle TV doit être mis à jour
### EN
- Light, dark or automatic theme (follows the system setting), on iPhone, iPad and Android tablets
- Liquid Glass effects on iOS 26 (toggle in Appearance)
- Reorganized settings: account, appearance, playback, password and devices in dedicated screens
- Fix: the paired devices list shows correctly again
- Heads-up when your Tentacle TV server needs updating

## [1.3.1]
### FR
- Sous-titres : le formatage est respecté — gras, italique et position à l'écran (panneaux en haut) au lieu de tags affichés en code brut
- Sous-titres : ils s'affichent désormais aussi en lecture directe sur iPhone/iPad (ils pouvaient manquer selon le mode de lecture)
### EN
- Subtitles: formatting is honored — bold, italics and on-screen position (top signs) instead of raw tags showing as text
- Subtitles: now also displayed during direct play on iPhone/iPad (they could be missing depending on the playback mode)

---
