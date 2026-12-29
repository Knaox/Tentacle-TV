# octave-audio — le son d'Octave sur iPhone, iPad et Android

Le module natif qui JOUE la musique. Il ne décide de rien : la file, le titre suivant, la source, la durée du fondu, le gain, la
reprise d'un titre coupé, ce qui met la musique en pause, ce qui la fait repartir et ce qui l'arrête sont au moteur Tentacle (`core/crates/tentacle-core/src/octave`).
**Le moteur et le son se parlent en natif**, JavaScript endormi ou non : sur Android, React Native gèle ses minuteurs dès que
l'app est derrière, et une musique menée par la page s'arrêtait au bout d'un moment.

| | iOS | Android |
|---|---|---|
| le son | mpv (MPVKit, déjà dans l'app) : lit l'Opus en WebM de Sillon, qu'AVPlayer ne lit pas | Media3 / ExoPlayer, déjà dans l'app |
| arrière-plan | `AVAudioSession` `.playback`, jamais mixable | `MediaSessionService`, service de premier plan `mediaPlayback` |
| le lien au moteur | `EngineLink.swift` | `EngineLink.kt` |

## Le lien

- **Le moteur → le son** : ses évènements `{"domain":"octave","type":"engine","command":{…}}` (`OctaveEngineCommand`). Le
  module s'abonne une fois (`attach`), ne décode que les messages qui commencent ainsi, et les exécute dans l'ordre sur sa
  file. `configure` d'abord (le rythme des rapports, la réserve, la patience du réseau : `octave/player/phone_limits.rs`), puis
  `play`, `setNext`, `pause`, `resume`, `seek`, `setVolume`, `setMuted`, `swapSource`, `stop`, et `handOver` : une vidéo
  prend l'écran verrouillé, la musique se tait et n'y touche plus jusqu'au prochain « Lecture ».
- **Le son → le moteur** : l'intention sans réponse `octave.playerNews` porte un `OctaveEngineReport` : `attach` (dit
  `absoluteSources: true, scope: "app"` — la musique est de toute l'app), `state`, `advanced` (le suivant est devenu le
  courant ; après une fin, où l'autre s'est tu), `needSource` (le suivant préparé ne s'ouvre pas), `swapped`, `remote` (écran
  verrouillé, casque, montre, notification), `seekTo` (leur barre), `sound` (le système coupe ou rend le son), `appClosed`
  (app balayée). Une fin, une erreur ne se disent qu'une fois : le moteur y répond, et sa réponse est en route.
- **La page** n'a plus que ceci (`index.ts`) : `attachOctaveAudio()`, l'évènement `onPosition` (quatre fois par seconde, app
  devant seulement), `octaveAudioLevel()` pour la vague. Ses gestes vont au moteur, jamais ici.

Les ordres portent des adresses et des en-têtes AVEC un jeton : ils ne se journalisent jamais, même en développement.

## Les sources

Le moteur les donne prêtes : adresse absolue, ses en-têtes, et `meta` (titre, artiste, album, pochette) pour l'écran
verrouillé. Une copie gardée (`kept.localUri`, `file://…`) passe avant tout.

- Un **flux direct** (`open: "direct"`, un titre d'extension résolu par ce téléphone) s'ouvre SANS en-tête, en https
  seulement. Au premier échec le moteur le fait relire par le serveur, à la même position.
- mpv partage ses en-têtes entre les titres de sa liste : une adresse sans en-tête ne s'y ajoute donc jamais, elle s'ouvre sur
  la platine arrière et passe devant, net, à la fin du courant.
- `gain` : le gain linéaire du titre (ReplayGain), calculé par le moteur (`octave/player/phone_sources.rs`) comme celui du
  volume. ExoPlayer plafonne à 1 : sur Android, un gain positif ne monte pas le son au-delà du volume réglé.

## Enchaîner

Deux platines. Sans fondu, le suivant est préchargé dans la liste de celle de devant : aucun blanc. Avec un fondu, il est
ouvert en pause sur celle de derrière et démarre à `durée − fondu` ; les gains suivent `cos` et `sin` (puissance constante) ;
à la moitié, il passe devant (`advanced`). Un geste coupe tout fondu net. Un titre interrompu en plein milieu (flux rompu,
fichier tronqué) est repris au lieu de passer au suivant : le natif dit où il s'est tu, le moteur décide d'où il repart
(`octave/player/recovery.rs`). Un saut pendant un fondu dit dans quel titre il va : le sortant reste seul, ou l'entrant.

## La batterie

- Au repos rien ne tourne : ni horloge, ni requête, ni réveil. L'horloge du son ne bat que quand la position doit avancer.
- Un changement d'état part au moteur aussitôt. La position : quatre fois par seconde devant (la page en est servie du même
  coup), toutes les 5 s derrière, et la page n'en reçoit plus rien ; l'écran verrouillé avance tout seul.
- Ce que le moteur dit au serveur a son propre rythme : 15 s devant, 60 s derrière (`octave/player/pace.rs`).

## Ce qu'il ne faut pas défaire (iOS)

- Chaque fermeture d'une sortie mpv DÉSACTIVE la session audio, même si l'autre platine joue : la musique s'arrêtait en
  quittant l'app. Donc une sortie au format fixe (48 kHz, stéréo, flottant), et une platine libérée est GARÉE (20 ms de
  silence, en pause), jamais arrêtée ; `stop` seulement quand plus rien ne doit sonner.
- mpv pose `MixWithOthers` sans `audio-exclusive=yes` : une app mixable n'est jamais « À l'écoute » pour le système.
- La session s'active quand le son part, pas à l'ouverture d'Octave : l'ouvrir ne coupe pas la musique d'une autre app.
- `OctaveOutputMeter.c` : le MPVKit embarqué n'a pas d'`astats` ; le niveau se mesure sur la sortie elle-même, recalé sur la
  latence de la route.

## Interruptions et fermeture

Le natif coupe tout de suite et dit les FAITS (`sound`) ; le moteur décide de la reprise (`core/…/sound/`, la même règle que
pour un film).

- **Une autre app joue un son** (Instagram, YouTube) : pause, et la musique attend un « Lecture » (demande de Damien, 28/12) —
  ces apps rendent le son entre deux vidéos, et la musique repartait toute seule. **Un appel, une alarme, Siri** : pause, puis
  reprise si le système la propose et qu'on jouait. Casque débranché : pause.
- Aucun des deux systèmes ne dit qui coupe. iOS (`OctaveAudioEngine+Interruption.swift` dit où l'on est) : Tentacle devant, ou téléphone
  verrouillé, c'est le système ; sinon, dans le doute, une autre app — un appel reçu pendant qu'on est dans une autre app ne
  relance donc pas la musique. Android (`OtherMedia.kt`) : l'usage de ce qui sonne pendant la coupure (média ou jeu = une app).
- App balayée : la musique s'arrête, l'écran verrouillé se vide, et rien ne reprend au lancement suivant. Android :
  `onTaskRemoved` ; les transferts hors ligne, eux, ont leur propre service et continuent. iOS : `willTerminateNotification`.

## Les widgets (iPhone, iPad)

Deux, dans l'extension `TransferLiveActivity` : le mini-lecteur et les playlists. L'app leur laisse dans le groupe
`group.com.tentacle.mobile` de quoi dessiner (`OctaveWidgetData.swift`, recopié octet pour octet dans l'extension) : titres,
identifiants, images réduites. **Jamais un jeton, jamais une adresse de serveur.**

- Ce qu'ils montrent vient du moteur, par un évènement à eux (`octave.widget`, `octave/listening/widget.rs`), écouté dès le
  lancement (`OctaveWidgetLink.swift`, `OctaveWidget.kt`) et seulement quand ça change. Le système ne compte pas ces relectures
  tant que l'app joue ou qu'elle est devant.
- Les boutons (`OctaveWidgetIntents.swift`, compilé dans l'app ET l'extension) s'exécutent dans le processus de l'app, par une
  notification interne que ce module écoute. Ils n'existent que tant que l'app tient le titre (`until`) ; ensuite « Lecture » est
  un lien, `tentacle://octave-resume`, qui ouvre l'app et reprend (`src/octave/widget/`). Un bouton qui ne ferait rien ne s'affiche pas.
- Les playlists arrivent Octave ouvert ; leurs images se lisent une fois, se réduisent, et seules elles sont gardées.
- Un autre compte, une déconnexion : tout est effacé, musique ouverte ou non.
- La dernière écoute, que « Reprendre » relance app fermée : le carnet du moteur (`octave/listening/last.rs`).

## Bancs

iOS, en développement : `octaveAudioDebug.state()` rend ce que l'écran verrouillé affiche ; `octaveAudioDebug.remote("next")`
rejoue un de ses boutons par le chemin du système.
