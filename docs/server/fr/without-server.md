# Avec ou sans serveur Tentacle

*English version: [../without-server.md](../without-server.md).*

**Sur téléphone, tablette ou ordinateur, l'app Tentacle marche avec votre seul serveur Jellyfin.** Le serveur Tentacle y
est facultatif. Il est nécessaire pour l'app web et, pour l'instant, pour les apps TV.

| Votre appareil | Directement à Jellyfin | Avec un serveur Tentacle |
|---|---|---|
| iPhone, iPad, Android (app 1.50 ou plus récente) | Oui | Oui |
| macOS, Windows, Linux (app 1.52 ou plus récente) | Oui | Oui |
| Apple TV, Android TV | Pas encore, bientôt | Oui, nécessaire aujourd'hui |
| Navigateur web | Non : c'est le serveur Tentacle qui sert l'app web | Oui |

## Se connecter directement à Jellyfin

Il faut un serveur Jellyfin en version 10.10 ou plus récente, et un compte Jellyfin.

1. Installez l'app et ouvrez-la. Le premier écran demande l'**adresse du serveur Jellyfin ou Tentacle**.
2. Saisissez l'adresse de votre serveur **Jellyfin**, port compris : `192.168.1.20:8096` à la maison, ou son adresse
   publique, comme `https://jellyfin.exemple.fr`. Un serveur trouvé sur votre réseau est proposé sous le champ :
   choisissez-le.
3. Connectez-vous avec votre nom et votre mot de passe Jellyfin, ou choisissez **Se connecter avec Quick Connect** et
   approuvez le code depuis une session Jellyfin déjà ouverte. Quick Connect doit être activé dans Jellyfin
   (Tableau de bord › Général).

Rien à installer côté Jellyfin : ni greffon, ni clé d'API. L'app se sert de votre propre compte, avec les droits que
Jellyfin lui donne.

**Hors de chez vous**, votre serveur Jellyfin doit être joignable depuis Internet, de préférence en HTTPS. Sans serveur
Tentacle, rien ne le relaie.

## Ce que chaque mode permet

Ce qu'un mode ne sait pas faire n'apparaît pas : ni bouton, ni erreur.

| | Directement à Jellyfin | Avec un serveur Tentacle |
|---|---|---|
| Bibliothèques, recherche, lecture, reprise, vu, favoris, notes personnelles | Oui | Oui |
| Lecture directe, Dolby Vision, HDR10, Atmos | Oui | Oui |
| Recommandations « Pour vous » | Oui, dans votre bibliothèque | Oui, plus les tendances et des titres hors de votre bibliothèque |
| Bandes-annonces, et aperçus au survol | Oui | Oui |
| Passer l'intro et le générique | Oui, quand Jellyfin connaît les passages | Oui ; le serveur installe et règle les greffons qui les trouvent |
| Titres gardés hors ligne | Oui, le fichier d'origine | Oui, plus une version allégée préparée par le serveur |
| Regarder ensemble | Lecture synchronisée et invitations, par le SyncPlay de Jellyfin | Plus la discussion, les réactions et l'affinité |
| Profils de la famille et codes PIN | Oui, gardés chez Jellyfin | Oui, codes vérifiés par le serveur et invitations à distance |
| Octave, le mode musique | Sur ordinateur | Sur ordinateur, téléphone, tablette et web, plus l'import et le partage de playlists |
| App web | Non | Oui |
| Apple TV, Android TV | Bientôt | Oui |
| Invitations de comptes, notifications, statistiques, tickets de support | Non | Oui |
| Greffons | Non | Oui |
| Administration dans l'app (droits, sessions en cours, accès à distance) | Non : le tableau de bord de Jellyfin | Oui |

La liste vient du moteur partagé par les apps : [`core/FEATURES.md`](../../../core/FEATURES.md) dit, pour chaque
fonction, qui la rend.

## Le code PIN, sans serveur

Sans serveur Tentacle, le code PIN d'un profil est un rideau, pas un coffre : il protège un profil sur un appareil
partagé, pas contre la personne qui administre le serveur Jellyfin. Avec un serveur Tentacle, c'est lui qui vérifie le
code et compte les essais.

## Passer plus tard à un serveur Tentacle

[Installez le serveur](install.md) à côté de votre Jellyfin (la pile `tentacle-only`), puis changez de serveur
dans l'app et saisissez **son** adresse. Vos films, vos reprises et vos favoris restent chez Jellyfin : vous les
retrouvez tels quels. Une famille créée sans serveur n'est pas recopiée : vous la recréez sur le serveur, et la
première revient si vous repassez en connexion directe.
