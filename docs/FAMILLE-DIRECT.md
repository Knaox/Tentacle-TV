# La Famille sans serveur Tentacle — carnet

Décision de Damien du 13/11 au soir : « tout ce qui est profil de connexion, mode Famille… ça devra fonctionner même
sans serveur Tentacle, c'est hyper important ». Elle REMPLACE l'option A du 12/11 (« rien en direct »). Ce carnet dit
où vit chaque donnée, qui peut la lire et l'écrire, et — noir sur blanc — ce qui ne peut pas tenir sans serveur.
Le pendant avec serveur reste `docs/FAMILLE.md` : mêmes écrans, mêmes mots, mêmes limites (6 profils, 3 invités).

Tout se décide dans le moteur (`core/crates/tentacle-core/src/family/direct/`) ; les écrans (mobile, TV, bureau)
lisent ses modèles. Jamais une clé d'administration : chaque geste part avec le jeton UTILISATEUR d'un compte que
l'appareil garde au coffre (`tentacle_account_token:<serveur>:<compte>`).

## Où vit chaque chose

| Quoi | Où | Écrit par | Lu par |
|---|---|---|---|
| La famille : propriétaire, membres (rôle, droits), invités (créateur, droits), réglages | préférences d'affichage Jellyfin du PROPRIÉTAIRE : `DisplayPreferences/tentacle`, client `tentacle`, document `tentacle.family` | le jeton du propriétaire, ou celui d'un administrateur de Jellyfin | idem (Jellyfin refuse à un compte ordinaire les préférences d'un autre) |
| L'appartenance d'une personne : « je fais partie de la famille de X », et une COPIE de la composition | ses propres préférences, document `tentacle.family-link` | son propre jeton | ses appareils |
| Le code PIN d'un profil | ses propres préférences, document `tentacle.pin` (empreinte scrypt salée, date) | le jeton du profil (un invité : par le jeton que l'appareil tient pour lui) | tout appareil qui tient le jeton du profil ; recopié dans le document des comptes de l'appareil pour vérifier hors ligne |
| Les essais ratés d'un PIN | l'appareil (`tentacle_device_accounts`) | l'appareil | l'appareil |
| Les jetons des profils | le coffre de chaque appareil | l'appareil | l'appareil |
| La dernière composition lue | l'appareil (`tentacle_direct_family`) : « Qui regarde ? » s'ouvre hors ligne | l'appareil | l'appareil |

## Les rôles, sans serveur

- **Propriétaire** : le compte qui FONDE la famille sur un appareil (« Créer ma famille »). N'importe quel compte
  Jellyfin. Lui seul ajoute ou retire un membre, règle les droits, nomme un parent, dissout.
- **Membre** : un compte Jellyfin EXISTANT qui entre dans la famille en se CONNECTANT sur un appareil où le
  propriétaire est ouvert (« Ajouter un membre » : Quick Connect ou mot de passe), puis en acceptant. Se connecter
  prouve qui il est ; accepter est son consentement. Pas d'invitation à distance : il n'y a pas de serveur pour la
  porter (dit à l'écran).
- **Invité** : un compte Jellyfin CACHÉ créé par le moteur — seulement si le compte qui le crée est
  **administrateur de Jellyfin** (Jellyfin réserve la création de comptes à ses administrateurs). Sinon, pas
  d'invités, et l'écran le dit (« Les invités demandent un compte administrateur de Jellyfin »). Mêmes règles qu'avec
  serveur : mot de passe fort, aléatoire, jamais gardé ; caché ; jamais administrateur ; ni suppression, ni
  téléchargement, ni gestion ; bibliothèques et restrictions recopiées de son créateur ; nom « Lea - invite de
  Damien ». Son jeton s'obtient à sa création (le mot de passe jetable, aussitôt oublié) ; sur un AUTRE appareil,
  par **Quick Connect autorisé au nom de l'invité** par un administrateur de Jellyfin connecté sur cet appareil
  (`/QuickConnect/Authorize?userId=…`, refusé à un compte simple). Il dort au coffre de l'appareil.

## Ce qu'un appareil montre

« Qui regarde ? » = les comptes de l'appareil ∪ la famille (lue avec le jeton du propriétaire ou d'un
administrateur présent sur l'appareil, sinon la copie de `tentacle.family-link`, sinon la dernière composition
gardée). Une personne de la famille dont l'appareil n'a pas le jeton paraît « à connecter » : la choisir mène à la
connexion (Quick Connect en tête). Un invité dont l'appareil n'a pas le jeton s'ouvre si un administrateur de la
famille est connecté sur l'appareil (le jeton se fabrique), sinon il paraît indisponible.

Réglages › Famille (mobile, bureau) et « Gérer les profils » (TV, depuis Réglages › Compte) montrent la MÊME vue du
moteur (`family/directFamily`) : les personnes dans l'ordre de la famille, leur couleur (celle CHOISIE à la création
d'un invité, gardée dans le document ; sinon celle de l'identifiant), et pour chacune les gestes de SA fiche
(`family/direct/sheet.rs`, la forme des fiches de la TV avec serveur) — un invité : son code, le supprimer ; un
membre, pour le propriétaire : parent, « Peut créer des invités », le retirer. Sur la TV comme avec serveur,
quitter et dissoudre restent au mobile et au bureau ; fonder et rejoindre s'y font (le compte ouvert est la session
personnelle de la TV).

## Sécurité — ce qui tient, ce qui ne tient pas

Ce qui TIENT (Jellyfin le garantit ; points 1-3 et Quick Connect mesurés au banc, Jellyfin 10.11.11, 13/11) :
- chaque profil regarde avec SON jeton : ses bibliothèques, son contrôle parental, ses droits sont ceux que Jellyfin
  lui applique — un invité ne voit jamais plus que son créateur (politique écrite chez Jellyfin) ;
- personne ne modifie la famille sans le jeton du propriétaire ou d'un administrateur de Jellyfin ;
- personne ne pose le PIN d'un autre sans le jeton de ce profil ;
- aucun mot de passe n'est gardé (ni celui d'un membre, ni celui d'un invité) ; aucun jeton dans une adresse ou un
  journal.

Ce qui NE TIENT PAS sans serveur (dit à Damien, assumé) :
1. **Le code PIN est un rideau d'interface.** Son empreinte vit dans les préférences du profil : tout
   administrateur de Jellyfin la lit, et un code à 4 chiffres se retrouve hors ligne en quelques secondes quel
   que soit le hachage. Le PIN protège un profil sur un appareil PARTAGÉ (la TV du salon), pas contre un
   administrateur de Jellyfin ni contre quelqu'un qui possède déjà l'appareil et son coffre.
2. **Les essais se comptent par appareil.** Sans serveur, pas de compteur commun : cinq essais ratés bloquent CET
   appareil (15 min, 1 h, 4 h, 24 h) ; un autre appareil recommence à zéro.
3. **Les droits de la famille (créer des invités, parent) sont des règles d'interface** pour un membre
   administrateur de Jellyfin : il peut tout faire chez Jellyfin de toute façon. Pour un membre ordinaire, ils
   tiennent (il n'a pas le jeton qui écrit la famille).
4. **Deux appareils qui écrivent la famille au même instant** : le dernier l'emporte (Jellyfin n'a pas de verrou).
   Les gestes sont rares et le moteur relit avant d'écrire ; un ajout perdu se refait.
5. **Retirer un membre** l'ôte de la famille, pas de ses appareils : ses jetons y restent tant qu'il ne se
   déconnecte pas (le serveur, lui, coupe ses sessions de profil). Le moteur efface son lien et, sur l'appareil qui
   fait le geste, son jeton.
6. **Ouvrir un invité sur un nouvel appareil demande Quick Connect OUVERT dans Jellyfin** et un administrateur de
   Jellyfin connecté sur cet appareil. Jamais un mot de passe reposé : mesuré au banc (Jellyfin 10.11.11, 13/11),
   un mot de passe changé par l'administrateur RÉVOQUE aussitôt tous les jetons du compte — l'invité tomberait sur
   ses autres appareils. Quick Connect fermé : refus `family.direct_quick_connect_off`, dit à l'écran.
7. **Pas d'invitation à distance, pas de cloche, pas de push** : un membre entre en se connectant sur un appareil
   de la famille.
8. **Pas de « peut demander des films »** pour un invité : les extensions (Vigie…) n'existent qu'avec un serveur.

## Deux gardes posées après l'audit de sécurité (14/11)

- **Une session relue ne dispense de rien (S-02).** Rechoisir sur « Qui regarde ? » le compte déjà ouvert le
  rouvre sans son code — seulement si CE processus l'a ouvert (connexion, choix). Au redémarrage, la session du
  dernier compte est relue du stockage : elle n'a rien prouvé, son code est exigé comme pour tout autre
  (`accounts/direct/opened_here.rs`). Le serveur fait de même (`checkProfilePin` à chaque choix). À l'ouverture,
  quand la question se pose (`launch: picker`) : la feuille du mobile ne se referme pas par Retour ; le bureau
  referme la session relue (`directLeave`) et ouvre « Qui regarde ? ».
  **Ce qui reste vrai** (décision de Damien du 14/11) : avec UN seul compte sur l'appareil, pas de « Qui
  regarde ? » (comme un serveur à un seul profil) — il s'ouvre seul au lancement, code ou non : son code le protège
  une fois qu'on en est SORTI (« Changer de profil »), pas laissé ouvert. La TV en direct, elle, ne rouvre plus son
  dernier compte avant le cœur : voir « Ce qu'une TV oublie, et quand », plus bas.
- **Un administrateur n'agit que pour un VRAI invité (S-03).** Le document de famille vient des préférences d'un
  compte (le propriétaire, la copie d'un membre, le cache de l'appareil) : il peut ranger n'importe quel
  identifiant parmi les invités. Avant d'autoriser un Quick Connect au nom d'un « invité » ou de supprimer son
  compte, l'administrateur relit ce compte chez Jellyfin (`guest_standing`) : caché, jamais administrateur, sans
  téléchargement, ET au nom que la famille lui connaît. Sinon `family.direct_guest_unverified`, et aucune requête
  d'autorisation ni de suppression ne part ; la dissolution emporte la famille, jamais ce compte.

## Ce qu'une TV oublie, et quand (14/11)

Le document des comptes (`tentacle_device_accounts`) et la dernière composition lue (`tentacle_direct_family`) sont
du niveau du JUMELAGE (tv-core `ACCOUNT_STORAGE_KEYS`), jamais de la session d'un profil :

- **« Changer de profil »** (`accounts/directLeave`) ne retire que la session ouverte ; les comptes retenus, leurs
  jetons au coffre et leurs codes restent — c'est « Qui regarde ? ».
- **« Déjumeler cet appareil » / « Changer de serveur »** : le cœur oublie tout (`accounts/directForgetAll`) — le
  coffre, le document et la session D'ABORD, puis l'adieu à chaque Jellyfin (son jeton meurt chez lui), sans plus
  rien écrire ; borné à 8 s (`DIRECT_FORGET_TIMEOUT_MS`), puis le déjumelage commun purge ce qui reste, même si le
  cœur n'a pas répondu. Un Jellyfin muet garde son jeton valide chez lui (plus sur la TV) jusqu'à sa révocation
  là-bas. Jamais une boucle d'oublis serveur par serveur avant une purge : chacun réécrit le document (S-15).
- **Le jeton du compte OUVERT refusé par Jellyfin** : le cœur tranche (`session/validate`, deux refus) ; fermé, CE
  compte est déconnecté (`accounts/directSignOut` : sa tuile reste, le rouvrir redemande de se connecter) et la TV
  revient à « Qui regarde ? ». Les autres comptes ne bougent pas — une session directe n'est jamais soldée comme
  une session « à moitié écrite » (tv-core `serverlessSessionKind`).

- **Au démarrage à froid** (S-02) : la session du dernier compte, relue du stockage, n'a rien prouvé. La TV
  arrive sur « Qui regarde ? » (`initialRouteOf`, `auth/directLaunch`) et applique le `launch` du cœur : `resume`
  → l'accueil ; sinon la session se referme (`directLeave`) avant la rangée, et le profil redemande son code. Le
  cœur dit `resume` pour un compte SEUL sur l'appareil (code ou non : règle gardée, décision de Damien du 14/11 —
  une règle resserrée a été essayée puis annulée le jour même) et pour le compte retenu par « Ne plus proposer à
  l'ouverture » ; dès deux comptes, `picker` (`direct_launch_with`).

## Passer à un serveur Tentacle (ou en revenir)

Choix par défaut (posé à Damien, réversible) : comme pour les préférences (N5), **le serveur l'emporte et rien
n'est recopié** — la famille du serveur est la sienne (`/api/family`), la famille directe reste chez Jellyfin et
revit si l'on revient en direct. Les invités directs restent des comptes cachés de Jellyfin.
