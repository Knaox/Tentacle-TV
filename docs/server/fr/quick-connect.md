# Connexion rapide : connecter un appareil par un code

À partir de la version du serveur qui apporte cette page, tout appareil — une TV, un téléphone, un ordinateur — se
connecte à un serveur Tentacle sans taper de mot de passe : le nouvel appareil **affiche un code** (et un QR code),
un appareil déjà connecté **le valide**. C'est le geste du Quick Connect de Jellyfin, sous son nom, pour un serveur
Tentacle.

- Une **TV** reçoit ce que le jumelage lui a toujours donné : une session d'appareil, pour regarder.
- Un **téléphone ou un ordinateur** reçoit une **session de compte** complète, celle d'un mot de passe.

Rien ne change pour les TV déjà jumelées ni pour les applications déjà installées : les codes et les routes du
jumelage d'avant ne bougent pas.

## Comment un appareil trouve le serveur

1. **Sur votre réseau, tout seul.** Le serveur répond à une question de détection sur le **port UDP 7360**. Derrière
   le réseau en pont de Docker — les deux piles officielles —, une question *diffusée* arrive au conteneur mais sa
   réponse ne revient pas (mesuré avec Docker 29.2) ; une question envoyée *directement* à la machine, si. Les
   applications font donc les deux, et les piles publient le port :

   ```yaml
   ports:
     - "${TENTACLE_DISCOVERY_PORT:-7360}:7360/udp"
   ```

   Une pile copiée avant cette version n'a pas cette ligne : ajoutez-la (et gardez 7360 — les applications
   demandent sur ce port), sinon l'appareil passe par les deux voies ci-dessous. `TENTACLE_DISCOVERY: "off"` dans
   l'`environment` du service coupe la réponse. Le serveur ne répond qu'aux adresses privées et ne dit jamais d'adresse à lui :
   seulement le port où il est publié — l'appareil le joint à l'adresse d'où la réponse lui vient, puis vérifie que
   c'est bien ce serveur.
2. **D'ailleurs, par le relais.** Un appareil qui ne trouve aucun serveur affiche un code plus long (8 caractères).
   Quand vous le validez, votre serveur donne au relais **son adresse, et rien d'autre** ; l'appareil se connecte
   ensuite directement à votre serveur et y retire sa session. Aucun jeton ni nom de compte ne passe par le relais.
   Hors de chez vous, il faut une adresse joignable : voir [remote-access.md](remote-access.md).
3. **En tapant l'adresse**, toujours possible.

## Valider un code

Réglages › **Connexion rapide**, sur un appareil connecté avec **votre propre compte** : tapez le code (ou visez le
QR code avec l'appareil photo du téléphone). Une confirmation dit de quel appareil il s'agit, si la demande vient de
votre réseau ou d'ailleurs, et ce que l'appareil va recevoir. Puis **Connecter** — ou **Ce n'est pas moi**.

Seule une session personnelle valide : une TV jumelée, une session de profil et « voir en tant que » sont refusées
par le serveur. On valide toujours pour son propre compte.

**Ne validez jamais un code que vous n'avez pas sous les yeux.** Quelqu'un qui vous demande de « taper ce code pour
lui » vous demande votre compte.

## Ce que le serveur garantit

- **Le code ne fait que désigner la demande.** Retirer la session exige un secret tiré par l'appareil lui-même ; le
  serveur n'en garde que l'empreinte, en mémoire, cinq minutes. Une session ne se remet qu'une fois.
- **Une session de compte est un vrai jeton Jellyfin frappé pour cet appareil**, par le Quick Connect de Jellyfin,
  approuvé avec le jeton de la personne qui valide — jamais la clé d'administration, jamais la copie du jeton d'un
  autre appareil. Elle se révoque seule.
- **Avec le QR code, la session est scellée** pour une clé que l'appareil a tirée et montrée à l'écran : ni le
  relais ni une machine placée au milieu ne peuvent la lire.
- **Les sessions ouvertes par code sont listées** sous Connexion rapide (les vôtres ; toutes pour un
  administrateur), chacune avec son bouton *Déconnecter*, et le compte est prévenu à chaque ouverture.
- Les journaux portent une ligne `[quick-connect]` par étape — jamais un code, un secret, un jeton ni une adresse.

## Réglages

Administration (une session personnelle d'administrateur) : la connexion rapide elle-même, les sessions de compte
par code (les TV seulement si c'est coupé), et le relais — tout est allumé d'office. Les sessions de compte par code
demandent aussi que **Quick Connect soit activé dans Jellyfin** (Tableau de bord › Général) ; coupé là-bas, un
téléphone ou un ordinateur se connecte par mot de passe, et les TV marchent comme avant.

| Limite de débit | |
|---|---|
| Demandes | 10 par heure et 5 en attente par adresse, 200 en attente en tout |
| Validations | 10 par minute et 30 par heure, par compte |
