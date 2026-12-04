# Zone « Famille, profils (« Qui regarde ? »), code PIN, comptes » — audit bureau GPUI contre `core/`

Dépôt W = `/Users/damienrouge/Desktop/Projet - local/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55` (tête `47181a2f2`).
Lecture seule : aucun `cargo`, aucune compilation, aucune écriture dans le dépôt. Chemins depuis W ; abréviations :
`ACC` = `apps/desktop/crates/tentacle-gpui-accounts/src`, `ADM` = `apps/desktop/crates/tentacle-gpui-admin/src`,
`SH` = `apps/desktop/crates/tentacle-gpui-shell/src`, `CORE` = `core/crates/tentacle-core/src`.

Impression d'ensemble : la zone passe presque partout par `ask(Intent) → Answer` (aucun `reqwest`, aucune socket, aucun
`tentacle_core::` direct). Ce qui décide encore dans le bureau tient en quatre familles : (1) « Qui regarde ? » — la vue
RECALCULE ce que le moteur rend (profil en cours, cadenas, « Gérer », « Changer de profil »), tient la machine de
l'ouverture et la table refus → effet ; (2) la Famille des Réglages — la vue écrit le NOM de route et la FORME du corps
JSON de chaque geste (`ServerCall`) et relit du JSON brut ; (3) des DOUBLONS de constantes et de règles que le moteur a
déjà (plafonds, quatre chiffres, longueur des codes, retour au compte hors ligne, couleur du visage) — dont deux qui
donnent déjà un résultat FAUX ; (4) la session : la liste des clés secrètes et la langue vivent dans l'hôte.

## 1. Couverture

**Lus en entier** : `ACC/profiles/` : `mod.rs`, `model.rs`, `clock.rs`, `keys.rs`, `stay.rs`, `fallback.rs`, `exits.rs`,
`opening.rs`, `switch.rs`, `ops.rs`, `offer.rs`, `screen.rs` ; `ACC/pair/expiry.rs` ; `SH/secure.rs`, `SH/store.rs`,
`SH/engine_boot.rs`.

**Lus en entier moins les lignes de pur style** (filtre : chaînes `.px(…)`, `div()`, parenthèses fermantes) :
`ACC/profiles/{unreachable,octave_slot,face,avatar}.rs`, `ACC/guard.rs`, `ACC/wake.rs`, `ACC/avatars/{invite,mod,gallery,assets}.rs`,
`ACC/family_invite/mod.rs`, `ACC/auth/{language,account_language}.rs`, `ACC/connect/{mod,quick_connect,rapid_code,expired,refusal,choose}.rs`,
`SH/{account_face,account_menu,account_menu_rows,account_sign_out}.rs`, `SH/vault.rs` (lignes 1-105 ; le reste — Trousseau — parcouru).

**Lus par extraits ciblés + `rg`** (lignes de décision : `ask(`, constantes, seuils, filtres, minuteries, comparaisons de chaînes) :
`ACC/profiles/curtain.rs` (14-30, 58-90), `ACC/connect/{direct,direct_form,server_login,register,forgot}.rs`,
`ACC/pair/{mod,rapid,admin,provisioning}.rs`, `ACC/family_invite/poster.rs` (20-45, 70-84),
`ACC/settings/{family_card,family_locked,own_pin,family_view,family_gestures,guest_dialog}.rs` (passages cités),
`ACC/settings/{family_direct,family_direct_gestures,family_rights,family_roles,invite_dialog,own_pin_line,mod}.rs`,
`ADM/family/*`, `ADM/users/**`, `ADM/invites/**`, `ADM/people.rs`.

**Non lus** (seulement `rg` sur `Duration` / clés / réseau, rien trouvé qui décide) : `ACC/profiles/{pin_pad,view,tile,motion}.rs`,
`ACC/avatars/{foot,tile,view}.rs`, `ACC/auth/{alert,button,field,layout,mascot,secret,mod}.rs`,
`ACC/pair/{view,rapid_view,provisioning_view}.rs`, `ACC/settings/family_direct_view.rs`, `ACC/settings/libraries_dialog.rs`,
`ACC/settings/parental/*` (12 lectures de JSON brut repérées dans `parental/mod.rs`, non analysées), `SH/vault.rs` 106-184.

**Moteur** : lus `CORE/accounts/avatars/invite.rs` (1-140), `CORE/accounts/pair_entry.rs` (1-100), `CORE/family/picker_launch.rs`,
`CORE/family/picker_setting.rs` (1-58), `CORE/family/pin_reminder.rs` (1-60), `CORE/accounts/direct/model.rs` (1-61),
`CORE/offline/rights/offline_owner.rs` (34-123, 140-185), `CORE/family/client/offers.rs` (180-200) ; le reste par `rg`
(constantes de `family/`, `accounts/`, `session/`). **TypeScript** : `familyLimits.ts`, `familyPickerContract.ts`,
`quickConnectContract.ts`, `usePairingAutoSubmit.ts`, `avatarInviteSubject.ts`, `pickerUnreachable.ts`, `menuItems.tsx`,
`useProfileMenuItems.tsx`, `main.tsx` (84-150), `profileEntrance.ts`, `RNStorageAdapter.ts` (94) — par extraits.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|---|---|---|---|---|---|
| A1 | `ACC/profiles/mod.rs:44` et `:77-85` ; `ACC/connect/server_login.rs:128` ; `ACC/connect/direct.rs:195` ; `ACC/profiles/screen.rs:225` ; `ACC/profiles/unreachable.rs:136` | « Qui regarde ? » à l'ouverture ne se demande qu'UNE fois par processus et seulement pour une session RELUE (un drapeau statique `DECIDED`, que chaque écran de connexion pose à la main) | non (`CORE/family/picker_launch.rs:58` décide picker/resume/personal, sans la notion « session relue / déjà ouverte par ce processus ») | `family/picker_launch` : le moteur sait si la session vient de `Restore` ou d'un `Login…` | moyen |
| A2 | `ACC/profiles/model.rs:96-115` | Le profil EN COURS est celui de la session de l'app, pas `currentProfileId` du serveur ; en découlent cadenas, « Gérer », « Annuler » | CONTRAIRE : `CORE/family/picker_launch.rs:25` (`current_picker_profile` = d'après le serveur) et `PickerTile.current` (`CORE/family/picker_tiles.rs:31`) que la vue écrase | `family/picker_door` : `PickerProfilesView` rendue POUR la session (tuiles déjà justes) | petit |
| A3 | `ACC/profiles/model.rs:128-147` | À l'ouverture : aucun profil « en cours », tous les cadenas fermés, `manager` = le profil personnel, jamais « Annuler » | non | `family/picker_door` (paramètre `at_launch`) | petit |
| A4 | `ACC/profiles/model.rs:80` et `:186-187` | Cadenas d'une tuile = `has_pin && !current` (direct : `signed_in && has_pin && !current`) | DOUBLON de `CORE/family/picker_launch.rs:82` (`picker_shows_pin_lock`, parité `pinLock`) — même chose pour le cas simple, le moteur prend en plus la liste `opens_without_pin` | rendre `needs_pin` dans `PickerTile` / `DirectProfile` | petit |
| A5 | `ACC/profiles/model.rs:152-158` | « Gérer les profils » offert seulement en session personnelle (« le moteur ne le dit pas encore ») — une séance de profil qui gère (PIN, 1.30.0) ne l'a donc jamais | non (`manageTarget` du TS) | `family/client` | petit |
| A6 | `ACC/profiles/model.rs:167-174` | Légende d'un compte direct : « jamais connu ici » si `last_used_at == 0`, « Se reconnecter » si déconnecté, « Invité » | non (les faits viennent de `CORE/accounts/direct/picker.rs`, la table est ici ; testée `model.rs:245`) | `accounts/direct/picker` (un état `caption`) | petit |
| A7 | `ACC/profiles/offer.rs:178`, `:194`, `:210-213` | « Changer de profil » = `picker_required && tuiles ≥ 2` ; en direct `asked`/`can_switch` dès 2 comptes, `proposes = !stay` | partiel : `CORE/family/picker_setting.rs:24-25` dit « avec deux tuiles au moins » sans le calculer ; `CORE/accounts/settings_catalog/rules.rs:24` ajoute `!offline` | `family/picker_setting` (`can_switch` rendu, hors ligne compris) | petit |
| A8 | `ACC/profiles/offer.rs:203` et `:223` | Rond coloré si séance de profil OU `picker_required` (direct : ≥ 2 comptes) | DOUBLON de `CORE/family/client/offers.rs:190` (`face_color_of`, parité `faceColor`) — PAS la même : le moteur a un 3e repli (la famille ≥ 2 profils lue dans l'aperçu) | utiliser la règle du moteur | petit |
| A9 | `ACC/profiles/offer.rs:124` et `:160` ; `ACC/avatars/invite.rs:20-27` | Invitation de la galerie : jamais en séance de profil ; `eligible: true`, `online: true`, `can_change_photo: true` écrits EN DUR ; « occupé » = modale, « Qui regarde ? », nouveautés pas tranchées | DOUBLON non utilisé : `CORE/accounts/avatars/invite.rs:178` (`avatar_invite_subject`, parité `subject`) dit qu'un profil habillable (`devicePhoto`) EST un sujet ; `:44` exige `online` vrai | appeler `avatar_invite_subject` ; `online` lu de la connectivité du moteur | petit |
| A10 | `ACC/profiles/ops.rs:114-130` | En direct, si la question se pose à l'ouverture, la vue referme d'abord la session (`DirectLeave`) puis relit | non (séquence écrite dans la vue) | `accounts/direct` : une intention « ouverture » qui fait les deux | petit |
| A11 | `ACC/profiles/ops.rs:183-229` et `:256-273` | Table refus → effet : pavé rouvert, avis, liste relue, fin de session ; TOUTE erreur de `ask` vaut « hors ligne » (`:185-188`) ; code `"family.guests_disabled"` comparé en dur (`:219`) ; clé i18n différente serveur (`profilePicker:pin.wrong`, `:202`) et direct (`familyTv:pin.wrong`, `:266`) | partiel : `CORE/family/profile_refusal.rs`, `pin_entry.rs` (`PinRefused`) rendent le refus et le pavé, pas l'effet | `family/picker_door` : `PickOutcome` qui porte l'effet (pavé / avis / relire / fin) et la clé du message | moyen |
| A12 | `ACC/profiles/screen.rs:60-75`, `:118-143`, `:177`, `:233` | Machine de l'ouverture : miroir d'abord puis serveur en fond ; la liste fraîche ne remplace jamais pendant un pavé ou une ouverture ; un refus = l'app s'ouvre ; tuile protégée OU bloquée → pavé ; compte des refus | partiel : `CORE/family/picker_mirror.rs:33` rend le miroir ; états et transitions sont dans la vue (`launchDecision.ts` côté web) | `family/picker_door` (état + évènements « liste », « ouverture ») | moyen |
| A13 | `ACC/profiles/unreachable.rs:33-44` | « Le compte garde un titre complet » = au moins une entrée `Complete` dans TOUTE la liste hors ligne, filtrée dans la vue | non (pas d'intention ; la règle `pickerUnreachableExits` reçoit `has_content` tout fait) | `offline/rights` : le moteur calcule `has_content` lui-même | petit |
| A14 | `ACC/profiles/unreachable.rs:49-51` | Droit hors ligne passé `Unknown` EN DUR (« pas relu ici ») | CONTRAIRE : `CORE/offline/rights/offline_owner.rs:80` (`keep_right_of`) existe ; un compte REFUSÉ se voit offrir « Continuer hors ligne » | l'intention lit le droit retenu (`tentacle_offline_keep_right`) | petit |
| A15 | `ACC/profiles/unreachable.rs:113-115` | Écran « sans serveur » = mode serveur ET hors ligne de lui-même ET aucune ouverture en cours (en direct : jamais) | non | `family/picker_door` (avec A12) | petit |
| A16 | `ACC/profiles/fallback.rs:49` et `:56-74` | Retour au compte : séance de profil ET hors ligne ET pas manuel ; sinon le moteur est interrogé une fois par passage hors ligne | DOUBLON de `CORE/offline/rights/offline_owner.rs:164` (`offline_session_fallback`, parité `rights.sessionFallback`) — PAS la même : le moteur a `CancelManual` (hors ligne manuel annulé en séance de profil) et `Stranded` ; ici rien pour le manuel | le moteur le fait SEUL au passage hors ligne et l'annonce par évènement | moyen |
| A17 | `ACC/profiles/opening.rs:14` | « Ouverture de Léa… » seulement après 500 ms | non ; TS : `packages/tv-core/src/session/profileEntrance.ts:9` (500, même valeur) | `family/picker_door` (constante exportée) | petit |
| A18 | `ACC/family_invite/mod.rs:81-86` et `:94-104` | Ordre des recouvrements du lancement (« Qui regarde ? » → affiche d'invitation → nouveautés → galerie) ; l'affiche attend sur `/watch*`, `/pair*`, pages publiques, modale, rideau ; rien hors ligne | non (le mobile a son registre TS `apps/mobile/src/startup/`) | un domaine `startup` (registre `pending/active/quiet`) | moyen |
| A19 | `ACC/family_invite/mod.rs:116-125` ; `ACC/settings/family_view.rs:101-109` | Invitations « répondables » filtrées sur le JSON brut `overview["incoming"]` (deux copies) | partiel : `answerable_invitations` et `pick_poster_invitation` viennent du moteur, la jointure est ici | `family/client` : rendre les invitations répondables typées | petit |
| A20 | `ACC/family_invite/poster.rs:28-32` | Fermer l'affiche sans répondre envoie `snoozeInvite` | non | `family/client` (geste « plus tard ») | petit |
| A21 | `ACC/settings/own_pin.rs:101-108` et `:128-133` ; `ACC/settings/family_locked.rs:119-124` ; `ACC/settings/guest_dialog.rs:80-85` ; `ACC/settings/family_rights.rs:122-131` ; `ACC/settings/invite_dialog.rs:80` et `:102` ; `ACC/family_invite/poster.rs:78` | La VUE écrit le nom de route (`setOwnPin`, `setGuestPin`, `tvManageUnlock`, `createGuest`, `setMemberRights`, `setGuestRights`, `candidates`, `invite`, `acceptInvite`, `declineInvite`, `snoozeInvite`) et la FORME du corps (`{pin, currentPin}`, `{name, color}`, `{userId}`) par l'intention générique `FamilyServerIntent::ServerCall` ; elle relit `overview[...]` en JSON brut (`family_card.rs:193-201`, `:236-241` ; `family_gestures.rs:67-75` ; `family_rights.rs:19-25`) | partiel : `CORE/family/routes/` et `CORE/family/client/` ont le contrat et des types ; aucun geste typé n'est offert à la porte | `family/server` : une intention typée par geste, une vue typée de la famille | gros |
| A22 | `ACC/settings/family_card.rs:15-16`, `:212`, `:215` | « x / 6 profils · y / 3 invités » : plafonds EN DUR | DOUBLON de `CORE/family/limits.rs:8` et `:13` — et FAUX depuis `family.profilesLimit` : la limite en vigueur est `CORE/family/client/types.rs:148` (`max_profiles()`) | lire `max_profiles()` (et `max_guests`) dans la vue rendue | petit |
| A23 | `ACC/settings/guest_dialog.rs:19`, `:21`, `:65` | Les 8 couleurs d'un invité, 20 caractères au plus, nom coupé puis envoyé | DOUBLON de `CORE/family/contract.rs:15` et `CORE/family/limits.rs:35` (mêmes valeurs) | exporter par la façade | petit |
| A24 | `ACC/settings/own_pin.rs:44-45`, `:91-92`, `:195-198` ; `ACC/settings/family_locked.rs:105` | Quatre chiffres, confirmation égale, « l'actuel exigé si un code existe et pas pour un invité » | DOUBLON de `CORE/family/limits.rs:27` et de `isValidPin` (`CORE/family/rules/pin.rs`, parité `rules`) ; la règle « actuel exigé » n'est qu'ici | `family/rules/pin` (validation d'un changement de code) | petit |
| A25 | `ACC/settings/family_gestures.rs:67-71` | « Code PIN » d'un profil : invité ET `actions.pin` ; « Bibliothèques » : membre mineur ET session personnelle | partiel (`reading.actions`, `role_actions` du moteur ; la combinaison est ici) | `family/client/actions` | petit |
| A26 | `ACC/settings/invite_dialog.rs:49` | Recherche des candidats 300 ms après la dernière touche | non | `family/candidates` (ou constante partagée) | petit |
| A27 | `SH/account_menu.rs:98-100` | Ce qu'une séance de profil tait au menu : `admin`, `pair`, `onDevice`, `goOffline` (+ `help` pour un invité) | non ; TS : `apps/web/src/components/userMenu/menuItems.tsx:141-142` (la même liste PLUS `logout`) | `accounts` (menu du compte) ou `family/profile_session` | petit |
| A28 | `SH/account_menu.rs:126`, `:145`, `:155`, `:165`, `:175`, `:200` | Conditions de chaque entrée du menu (en ligne, admin, route connue, fonction disponible) | non ; TS `buildUserMenuItems` (même fichier, 146-161) | `accounts` (une règle pure du menu) | petit |
| A29 | `SH/account_menu.rs:59` et `:61-83` | « Oublier ce serveur » offert seulement avec un serveur et hors séance de profil ; séquence `Logout` puis `ChangeServer` ; l'avis « famille gardée » d'après `DirectFamily` relue avant | non | `session` (une intention `sign_out { forget }` qui rend ce qu'il faut dire) | petit |
| A30 | `SH/account_menu.rs:179-189` ; `ACC/pair/mod.rs:104-116` | Fournisseur de `account.pairTv` / `account.quickConnect` relu dans la liste des fonctions (deux copies) avant `pair_entry_with` | partiel (`CORE/accounts/pair_entry.rs` décide, la recherche est ici) | `accounts/pair_entry` : `pair_entry()` sans argument | petit |
| A31 | `ACC/pair/mod.rs:167` | Longueur du code : 6 en direct, 4 sinon, EN DUR | DOUBLON de `CORE/accounts/pair_entry.rs:54` (`code_length`), mêmes valeurs — alors que l'en-tête du fichier dit « jamais d'ici » | lire `entry.code_length` | petit |
| A32 | `ACC/pair/mod.rs:171-179` | Alphabet du code : chiffres (direct) ou alphanumérique en capitales | DOUBLON de `CORE/accounts/pair_server.rs:118` et `CORE/accounts/approve_code.rs:116` | fonction `accept_char` du moteur | petit |
| A33 | `ACC/pair/mod.rs:181-199` et `:233-236` | Le dernier caractère tapé (ou un code collé) lance le jumelage — SANS la garde « pas déjà tenté pour ce code » | non ; TS : `packages/api-client/src/hooks/usePairingAutoSubmit.ts:13-15` (pure, avec `lastTried`) | `accounts/pair_server` (état de saisie + envoi) | petit |
| A34 | `ACC/pair/mod.rs:120-121` et `:142-162` | Qui voit quoi sur la page : admin hors direct → tous les appareils + code de provisionnement ; sinon mes appareils ; direct → rien | non | `accounts/pair_admin` | petit |
| A35 | `ACC/pair/rapid.rs:36-39` | Un code est « complet » à 6 chiffres ou 8 signes (espaces et tirets ôtés) : c'est là qu'on cherche | DOUBLON de `CORE/session/rapid/codes.rs:21-22` (6 / 8) | `session/rapid/codes` (`is_complete`) | petit |
| A36 | `ACC/connect/rapid_code.rs:43-58` | Écriture d'un code : « 482 913 », « K7QF-2M9H » (testée) | non (rien trouvé non plus dans `packages/shared/src/quickConnect`) | `session/rapid/codes` | petit (A ? : mise en forme d'un texte décidé, mais chaque plateforme la referait) |
| A37 | `ACC/connect/choose.rs:123-129` et `:144` | Serveurs proposés : les Tentacle du réseau d'abord, puis les Jellyfin, 5 au plus | non (le moteur borne ailleurs : `MAX_SERVERS` 8 `CORE/session/rapid/discover.rs:36`, `MAX_URLS` 5 `CORE/accounts/direct/servers.rs:14`) | `session/discovery` : une liste fusionnée | petit |
| A38 | `ACC/connect/refusal.rs:7-20`, `:30-51`, `:55-65` | Code de refus → mots : listes fermées, ordre des cas, mots neutres si la connexion directe existe (pure, testée en partie) | non ; TS `problemFromError` / `describeProblem` | un module `problems` (clé i18n rendue par le moteur) | petit |
| A39 | `ACC/connect/direct.rs:176-200` | Après une connexion directe réussie, la VUE fait retenir le compte (`DirectRemember`) puis pose la session | CONTRAIRE à l'intention écrite : `CORE/accounts/direct/model.rs:12-13` (« c'est la SESSION qui le pose, jamais un écran ») | `session/direct` : `LoginDirect` retient seul | petit |
| A40 | `ACC/connect/register.rs:124-126` | Inscription : champs requis, confirmation égale (l'écart ne se dit qu'après un flou ou à longueur atteinte) | non | `accounts/signup` | petit (A ? : validation de formulaire) |
| A41 | `ACC/auth/language.rs:24-36` ; `ACC/auth/account_language.rs:17-28` et `:45-48` ; `SH/engine_boot.rs:107-110` | Langue : la vue écrit `tentacle_language` et le document `language` ; la langue du COMPTE est reprise une fois par lancement sauf `tentacle_language_pending` ; jamais réglée = français (aucune détection du système). Les deux fichiers se contredisent : `engine_boot.rs:105-106` dit « ne se relit PAS », `account_language.rs` la relit | non | `accounts/prefs` (langue d'interface : lecture, écriture, mise en attente, défaut) | moyen |
| A42 | `SH/secure.rs:22-27` | QUELLES clés sont des secrets (4) : c'est l'hôte qui le sait | non : le moteur écrit `tentacle_token`, `tentacle_credentials`, `tentacle_account_session`, `tentacle_admin_token` par le stockage ORDINAIRE (`CORE/session/store.rs:26` et `:35`, `CORE/family/profile_session.rs:19`, `CORE/session/impersonation.rs:28`) et ne passe par son `vault` que pour les jetons des comptes directs (`CORE/accounts/direct/session_link.rs:72`) | `host` : le moteur écrit ses secrets par `vault`, ou exporte la liste | petit |
| A43 | `SH/engine_boot.rs:60-78` | Séquence de démarrage `Configure` → `Restore` → `Features`, délai d'une tentative 12 000 ms passé par l'hôte | non | `session` : une intention `boot` (le délai reste un paramètre de plateforme) | petit (A ?) |
| A44 | `ACC/avatars/assets.rs:92-102` ; `ACC/avatars/gallery.rs:117-120` et `:169-173` | Photo importée : JPEG, PNG ou WebP d'après l'EXTENSION ; un personnage part en `image/webp` ; après l'envoi la vue fait relire le compte direct (`DirectRefresh`) | DOUBLON partiel de `CORE/family/limits.rs:41` (mêmes trois types, pour les invités) | `accounts/avatars/upload` | petit |
| AB1 | `ACC/profiles/clock.rs:43-46` | Hors Unix (Windows), « Réessayez à HH:MM » s'écrit en UTC — alors que le kit a `device::tz_offset_minutes()` (`ACC/pair/provisioning.rs:73`) | — | A-bureau : pure, testée pour l'UTC seulement ; défaut réel sous Windows | petit |
| AB2 | `ACC/guard.rs:18-47` | Gardes de route : pages publiques, `?redirect=` (jamais `//…`), retour après connexion | — | A-bureau : pure, 3 essais | — |
| AB3 | `SH/vault.rs:48-74` | Où vit le coffre (Trousseau si macOS empaqueté, fichier sinon, `TENTACLE_VAULT`) | — | A-bureau : pure, testée | — |
| AB4 | `ACC/pair/expiry.rs:62` et `:74` | Date d'expiration du code de provisionnement : saisie à l'heure de l'appareil ↔ ISO UTC (calendrier écrit à la main) | — | A-bureau : pure, 2 essais (le web a un `datetime-local`) | — |
| AB5 | `ACC/profiles/exits.rs:29-33` et `:60-71` ; `ACC/profiles/keys.rs:14-44` | Où mener après un profil (« Gérer » à l'ouverture passe par SON profil et son code) ; clavier de l'écran | — | A-bureau : dans la vue, NON testé | petit |
| AB6 | `ACC/profiles/curtain.rs:23-26` et `:67-80` | Le rideau d'arrivée attend le calme du réseau 650 ms au plus, la sortie de page 1 600 ms au plus | — | A ? / A-bureau : attente de présentation, non testée (tv-core range `HOME_ARRIVAL_QUIET_MS` dans ses règles) | petit |
| AB7 | `ACC/wake.rs:13-14` | Réveil de la fenêtre : sondage 50 ms, 200 fois (contournement de la coquille) | — | A-bureau, non testé ; à retirer avec la correction de la coquille | — |
| AB8 | `ACC/profiles/octave_slot.rs:53-57` | Bloc « Profils » d'Octave : rien hors ligne, rien sans `can_switch` | suit A7 | A-bureau, non testé | — |
| AB9 | `ADM/users/sheet/extras.rs:55-59` ; `ADM/users/sheet/devices.rs:104-107` ; `ADM/invites/mod.rs:120` | L'administration écrit des chemins HTTP dans la vue (`/api/admin/family/accounts/:id`, `/api/admin/users/:id/octave`, `/api/pair/devices/:id`, `/api/invites/:id`) par `AdminIntent::Call` | non | A-bureau (l'administration n'existe ni sur TV ni sur mobile) : des intentions typées dans `admin` | moyen |
| AB10 | `ADM/invites/dialog.rs:21-22` ; `ADM/invites/mod.rs:210` ; `ADM/invites/card.rs:15` ; `ADM/users/sheet/numbers.rs:152-157` ; `ADM/users/sheet/tags.rs:19` | Préréglages d'une invitation (1, 5, 10 personnes ; 1, 3, 7, 30 jours) ; filtre par statut ; 6 utilisations montrées ; bornes d'un droit numérique ; 6 suggestions | partiel (`admin.inviteDraft`, `USER_RIGHTS_FIELDS` au moteur) | A-bureau : dans les vues ; seuls `numbers.rs` a des essais (2) | petit |

Compte : **44 A** (1 gros : A21 ; 6 moyens : A1, A11, A12, A16, A18, A41 ; 37 petits, dont 3 « A ? » : A36, A40, A43) et
**10 A-bureau** (AB1 à AB10, dont AB1 qui est un défaut réel sous Windows).

Réponses aux questions posées :
- **« Qui regarde ? » au lancement** : le moteur décide si la question se pose (`shows_at_launch`, `DirectLaunch::Picker`) ; le
  bureau décide QUAND la poser (A1), comment l'attendre (A12) et recalcule l'état des tuiles (A2-A5). Pas de délai d'expiration.
- **Saisie du PIN** : tentatives, blocage et paliers sont au serveur et au moteur (`FAMILY_PIN_MAX_FAILURES` 5,
  `FAMILY_PIN_LOCK_STEPS_MS`) ; le bureau n'a aucune minuterie, il montre `attempts_left` et l'heure de fin (A11, AB1).
- **Rappel « code PIN conseillé »** : le moteur a la règle (`CORE/family/pin_reminder.rs`, rappel du COMPTE `familyPin`) ; le
  bureau ne l'affiche NULLE PART (aucun usage de `PinReminder` dans `apps/desktop/crates` ; `family_invite/mod.rs:7-8` le dit en « écart »).
- **Gestion derrière son code (10 min glissantes)** : le serveur compte ; le bureau lit le refus `family.manage_locked` et envoie
  `tvManageUnlock` (A21, A24). Aucune minuterie locale.
- **Retour au compte hors ligne** : A16 (doublon incomplet du moteur) ; A13-A14 pour « Continuer hors ligne ».
- **Invitation d'avatar** : la clé `tentacle_avatar_invite_seen` est tenue par le moteur ; les faits d'entrée sont faux ou figés dans la vue (A9).
- **Connexion** : découverte, validation d'adresse, Quick Connect, connexion rapide et jumelage sont au moteur (périodes de sondage
  comprises) ; restent A31-A39. **Session** : A42, A43.

## 3. Appels hors de la porte

Aucun `reqwest`, aucune socket, aucun `tentacle_core::…` dans la zone. Restent :

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `SH/store.rs:22`, `:35`, `:80-81` | lit / écrit `tentacle-store.json` (0600, écriture atomique) | C |
| `SH/vault.rs:93`, `:98`, `:109-130` | coffre : `tentacle-vault.json` ou Trousseau (`tv.tentacle.desktop`) | C (la règle `:48-74` est AB3) |
| `SH/engine_boot.rs:29`, `:36` | crée le dossier de données, donne `tentacle-core.db` au moteur | C |
| `SH/engine_boot.rs:108` ; `ACC/auth/language.rs:26` ; `ACC/auth/account_language.rs:26` et `:47` | la VUE lit / écrit le stockage de l'app (`device::get/set`) sans passer par une intention | A (A41) |
| `ACC/avatars/gallery.rs:128-143` | sélecteur de fichiers du système puis `std::fs::read` | C |
| `ACC/avatars/assets.rs:12-23` | `include_bytes!` des 36 portraits de `apps/web/public/avatars/` | C (aucun essai ne lie `PORTRAITS` au catalogue du moteur `CORE/accounts/avatars/catalog.rs:45`, seulement le nombre 36) |
| `ACC/avatars/assets.rs:106-122` | base64 écrite à la main | C |
| `ACC/profiles/clock.rs:28-34` | `localtime_r` (FFI libc) | C (défaut : AB1) |
| `ACC/pair/mod.rs:207-211` | presse-papiers (coller un code) | C |
| `ACC/settings/*` (voir A21), `ACC/family_invite/poster.rs:31`, `:78` | `FamilyServerIntent::ServerCall` : par la porte, mais route et corps écrits par la vue | A (A21) |
| `ADM/users/sheet/extras.rs:90`, `:124` ; `ADM/users/sheet/devices.rs:104` ; `ADM/invites/mod.rs:124` | `AdminIntent::Call { method, path, body }` : par la porte, chemin HTTP écrit par la vue | A-bureau (AB9) |
| `SH/account_menu.rs:189` ; `ACC/pair/mod.rs:95`, `:115` ; `ACC/family_invite/mod.rs:127` ; `SH/account_sign_out.rs:32` ; `ACC/connect/rapid_code.rs:63` | fonctions PURES du moteur appelées par la façade (`pair_entry_with`, `quick_connect_outcome_key`, `pick_poster_invitation`, `server_address_label`, `RAPID_QR_QUIET_ZONE`) | conforme |

## 4. Clés de stockage

| clé | où (bureau) | format | TypeScript : même clé, même format ? |
|---|---|---|---|
| `tentacle_token` | `SH/secure.rs:23` (routage au coffre ; écrite par le moteur `CORE/session/store.rs:26`) | jeton brut | oui pour la clé (`apps/mobile/src/storage/RNStorageAdapter.ts:94`, `apps/web/src/main.tsx:142`) ; format non comparé à l'octet |
| `tentacle_credentials` | `SH/secure.rs:24` (moteur `CORE/session/store.rs:35`) | `{"username","password"}` d'après le moteur | clé connue (`packages/api-client/src/hooks/useAuth.ts`, `apps/mobile/src/auth/credentialManager.ts`) ; format non comparé |
| `tentacle_account_session` | `SH/secure.rs:25` (moteur `CORE/family/profile_session.rs:19`) | JSON (session du compte mise de côté) | clé connue (`apps/web/src/auth/profileSession.ts`, mobile) ; parité `family/session.cases.json` (`sessionRead`) |
| `tentacle_admin_token` | `SH/secure.rs:26` (moteur `CORE/session/impersonation.rs:28`) | jeton brut | clé connue du web (`apps/web/src/lib/impersonation.ts`) ; PAS dans `SECURE_KEYS` du mobile (3 clés) — sans effet, le mobile n'a pas « voir en tant que » |
| `tentacle_language` | `ACC/auth/language.rs:26`, `ACC/auth/account_language.rs:47`, `SH/engine_boot.rs:108` | `fr` ou `en` | oui (`apps/web/src/main.tsx:86` et `:146`), même format |
| `tentacle_language_pending` | `ACC/auth/account_language.rs:26` (LUE, présence seule ; jamais écrite dans la zone) | présence | oui (`apps/web/src/main.tsx:139`, `apps/web/src/offline/pendingPrefs.ts`) ; je n'ai pas trouvé qui l'écrit côté bureau |
| `tentacle_avatar_invite_seen` | citée `ACC/avatars/invite.rs:3` ; tenue par le moteur (`CORE/accounts/avatars/invite.rs:14`) | tableau JSON d'identifiants, 20 au plus | oui (`packages/shared/src/family/familyPromptsReset.ts`, `packages/tv-core/src/avatars/avatarOffer.ts`) ; parité `accounts/avatars.cases.json` (`parseInvited`) |
| `tentacle_profile_launch_stay`, `tentacle_profile_launch_ask` | moteur seul (`CORE/family/picker_device_store.rs:15-16`), par `PickerSetLaunch` | non lu ici | oui (`apps/web/src/profiles/launch/stayOnDevice.ts`) ; parité `family/picker.cases.json` (`stay`, `device`) |
| `tentacle_profile_picker_mirror` | moteur seul (`CORE/family/picker_mirror.rs:23`) | non lu | INCONNUE du TypeScript (aucune occurrence) |
| `tentacle_device_accounts` ; `tentacle_account_token:<serveur>:<compte>` (coffre) | moteur seul (`CORE/accounts/direct/model.rs:34`, `:61`) | document v1, sans jeton | INCONNUES du TypeScript (le mode direct n'existe qu'en Rust) |
| fichiers | `tentacle-store.json` (`SH/store.rs`), `tentacle-vault.json` (`SH/vault.rs:98`), `tentacle-core.db` (`SH/engine_boot.rs:36`) | JSON à plat `{clé: texte}` | sans objet |

Aucune autre clé n'est lue ou écrite par les crates de la zone. Variables d'environnement lues : `TENTACLE_VAULT`
(`SH/vault.rs:86`), `TENTACLE_LANG` (`ACC/auth/account_language.rs:25`).

## 5. B et C — une ligne par module

- `ACC/profiles/{view,tile,pin_pad,motion,stay,switch,avatar,face}.rs` : présentation (B) — fondus 150-260 ms, tuiles, pavé, case.
- `ACC/profiles/opening.rs:12` (anneau après 150 ms), `:16` : présentation (B) ; `:14` est A17.
- `ACC/profiles/curtain.rs` : présentation (B), sauf ses deux attentes (AB6).
- `ACC/auth/{alert,button,field,layout,mascot,secret}.rs` : présentation (B) — non lus.
- `ACC/avatars/{view,tile,foot}.rs` : présentation (B) — non lus ; `gallery.rs:22` (troupe gardée 3 600 s en mémoire) : B.
- `ACC/connect/{mod,quick_connect,expired,direct_form,forgot,server_login}.rs` : navigation d'écran et mise en forme d'états du moteur (B).
- `ACC/connect/rapid_code.rs:120` et `:133-141` : décompte affiché à la seconde d'après `expires_in` du moteur (B ; l'expiration réelle arrive par évènement).
- `ACC/pair/{view,rapid_view,provisioning_view,admin}.rs` : présentation (B) — non lus pour les trois premiers.
- `ACC/settings/{family_view,family_roles,family_direct*,own_pin_line}.rs` : présentation d'états du moteur (B), hors A19, A21, A25.
- `ADM/people.rs`, `ADM/users/{grid,controls,mod}.rs`, `ADM/users/sheet/{parts,rows,rights,bodies,schedules,parental,octave,family}.rs`, `ADM/family/{mod,launch,limit}.rs`, `ADM/invites/{card,dialog/*}.rs` : présentation de pages rendues par `admin.*` (B) ; minuteries 2 s et 2,6 s de `ADM/invites/mod.rs:83`, `:100` : retours visuels (B).
- `SH/account_face.rs`, `SH/account_menu_rows.rs`, `SH/account_sign_out.rs` : présentation (B).
- `SH/store.rs`, `SH/vault.rs` (Trousseau), `SH/engine_boot.rs` (exécuteur, pont) : adaptateurs (C).

## 6. Rust ≠ TypeScript

**Égalités constatées** (valeurs relues des deux côtés) :
- Limites de la Famille : `CORE/family/limits.rs:8-41` = `packages/shared/src/family/familyLimits.ts:13-52` (6, 2, 3, 7 j, 7 j, 10, 10, 6, 24 h, 4, 5, paliers 15 min / 1 h / 4 h / 24 h, 10 min, 20, 2, trois types d'image).
- Plateformes de « Qui regarde ? » : `CORE/family/picker.rs:15-23` = `packages/shared/src/family/familyPickerContract.ts:49-143`. Couleurs : `CORE/family/contract.rs:15` = `familyContract.ts:47`.
- Connexion rapide : `CORE/session/rapid/start.rs:25-27` (300 s, 120 s, 2 s) = `packages/shared/src/quickConnect/quickConnectContract.ts:46-48` ; `CORE/session/rapid/codes.rs:21-24` (6, 8, alphabet) = `:51-55`.
- Jumelage : sondage 3 000 ms (`CORE/session/pairing.rs:31` = `packages/api-client/src/hooks/usePairing.ts:107`) ; code de 4 (`CORE/accounts/pair_server.rs:23` = `usePairingAutoSubmit.ts:4`).
- « Ouverture de … » : 500 ms des deux côtés (`ACC/profiles/opening.rs:14`, `packages/tv-core/src/session/profileEntrance.ts:9`) — mais la valeur n'est pas dans `core/`.

**Écarts** :

| n° | Rust | TypeScript | ce qui diffère | ce que l'utilisateur verrait |
|---|---|---|---|---|
| E1 | `SH/account_menu.rs:99` (`core/` n'a aucune règle) | `apps/web/src/components/userMenu/menuItems.tsx:142` | le TS tait aussi `logout` en séance de profil ; le bureau non (voulu d'après `CORE/accounts/direct/model.rs:20-21`, « D-27 ») | « Se déconnecter » offert en séance de profil sur le bureau GPUI, absent du web |
| E2 | `ACC/pair/mod.rs:186-198` (`core/` n'a aucune règle) | `packages/api-client/src/hooks/usePairingAutoSubmit.ts:13-15` | le TS n'envoie qu'UNE fois un même code complet (`code !== lastTried`) | sur le bureau, après un refus, une touche de plus remet au repos puis renvoie le MÊME code |
| E3 | `SH/engine_boot.rs:107-110` + `Lang` par défaut `Fr` (`apps/desktop/crates/tentacle-gpui-kit/src/i18n/mod.rs:21-22`) | `apps/web/src/main.tsx:86` + `packages/shared/src/i18n/index.ts:72` | le TS détecte la langue du système quand rien n'est réglé ; le bureau prend le français | un appareil en anglais ouvre le bureau GPUI en français au premier lancement |
| E4 | `ACC/settings/family_card.rs:212` (le moteur est juste : `CORE/family/client/types.rs:148`) | `packages/shared/src/family/familyClient.ts:95` | le TS et le moteur lisent `limits.maxProfiles` ; le bureau écrit 6 | « 3 / 6 profils » alors que l'administration a fixé 4 |
| E5 | `ACC/profiles/unreachable.rs:51` (le moteur est juste : `CORE/offline/rights/offline_owner.rs:80`) | `packages/offline-core/src/rights/pickerUnreachable.ts:33-36` (essai `pickerUnreachable.test.ts:20-22`) | le TS passe le droit retenu ; le bureau passe `Unknown` | un compte à qui le serveur refuse le hors ligne voit « Continuer hors ligne » |
| E6 | `ACC/profiles/offer.rs:124`, `:160` ; `ACC/avatars/invite.rs:21-24` (le moteur est juste : `CORE/accounts/avatars/invite.rs:178`) | `packages/shared/src/avatars/avatarInviteSubject.ts:39-45` | le TS invite aussi le PROFIL habillable d'une séance de profil et sait « hors ligne » ; le bureau l'écarte et dit toujours « en ligne » | un invité sans photo n'est jamais invité à la galerie sur le bureau |
| E7 | `ACC/profiles/fallback.rs:49` contre `CORE/offline/rights/offline_owner.rs:164` | même règle que le moteur (parité `rights.sessionFallback`) | le bureau n'a pas `CancelManual` | hors ligne MANUEL en séance de profil : le moteur dit « annuler », le bureau ne fait rien (l'entrée du menu est tue par A27, les autres portes non vérifiées) |
| E8 | `ACC/profiles/offer.rs:203` contre `CORE/family/client/offers.rs:190` | même règle que le moteur (parité `faceColor`) | le bureau n'a pas le 3e repli (couleur lue dans la famille ≥ 2 profils) | rond neutre au lieu de la couleur du compte quand « Qui regarde ? » n'est pas requis (cas non reproduit) |
| E9 | `CORE/family/picker_launch.rs:25` (profil en cours = `currentProfileId` du serveur) contre `ACC/profiles/model.rs:93-96` | `useActiveProfile` (session de l'app) d'après le commentaire du bureau | le moteur rend `tile.current` d'après le serveur ; le bureau le corrige | une TV ou un mobile branchés sur `core/` montreraient « Profil actuel » sur le dernier profil choisi, même revenu au compte |
| E10 | `SH/secure.rs:22-27` (4 clés) | `apps/mobile/src/storage/RNStorageAdapter.ts:94` (3 clés) | `tentacle_admin_token` en plus sur le bureau | rien aujourd'hui ; deux listes à tenir à la main (A42) |

**Règles de la zone que `core/` a et qu'aucun cas de parité ne prouve** (dossiers `core/parity/{family,accounts,session}`) :
`family/pin_reminder.rs` (le mot n'apparaît que dans `parentalSimple.cases.json`), `family/picker_setting.rs`,
`family/picker_mirror.rs` (Rust seul), `accounts/pair_entry.rs`, `accounts/pair_server.rs` et `approve_code.rs` (formes des
codes), `session/pairing.rs` (300 s, 3 s, 4 s), `session/quick_connect.rs` (5 s, 10 min — pas de pendant TS trouvé),
`session/store.rs` (noms et formats des clés), `session/impersonation.rs`, les constantes de `family/limits.rs` (égales à la
main, sans cas), tout `accounts/direct/` (Rust seul). `accounts/hints.rs` est couvert par `accounts/hints.cases.json` ; je
n'ai pas recomparé sa liste de onze rappels à la main.

## 7. Ce qui ne passe par aucune règle testée

Essais présents dans la zone (compte de `#[test]`) : `profiles/model.rs` 3, `profiles/clock.rs` 1, `profiles/pin_pad.rs` 1,
`guard.rs` 3, `pair/expiry.rs` 2, `pair/rapid.rs` 1, `pair/rapid_view.rs` 1, `connect/rapid_code.rs` 1, `connect/refusal.rs` 1,
`avatars/assets.rs` 3, `avatars/tile.rs` 1, `auth/account_language.rs` 1, `auth/mascot.rs` 2, `SH/secure.rs` 5, `SH/vault.rs` 3,
`SH/store.rs` 1, `SH/account_face.rs` 1, `ADM/users/sheet/numbers.rs` 2. Tout le reste est sans essai, notamment :

- l'offre de « Qui regarde ? » (`ACC/profiles/offer.rs:169-229` : `can_switch`, `asked`, `proposes`, couleur) — A7, A8 ;
- la table refus → effet et l'ouverture en direct (`ACC/profiles/ops.rs`) — A10, A11 ;
- la machine de l'ouverture et l'écran sans serveur (`ACC/profiles/screen.rs`, `unreachable.rs`) — A12 à A15 ;
- le retour au compte hors ligne (`ACC/profiles/fallback.rs`) — A16 ;
- la question posée une fois par processus (`ACC/profiles/mod.rs`) — A1 ;
- l'invitation de la galerie (`ACC/avatars/invite.rs`) et l'hôte de l'affiche d'invitation (`ACC/family_invite/mod.rs`, dit
  « NON ÉPROUVÉ » dans son en-tête) — A9, A18 à A20 ;
- tous les gestes de la Famille des Réglages (`ACC/settings/family_*.rs`, `own_pin.rs`, `guest_dialog.rs`, `invite_dialog.rs` ;
  `family_roles.rs` se dit « NON ÉPROUVÉ ») — A21 à A26 ;
- le menu du compte et la déconnexion (`SH/account_menu.rs`) — A27 à A30 ;
- la saisie et l'envoi du code de jumelage (`ACC/pair/mod.rs` : `accept`, `type_text`, `submit`) — A31 à A34 ;
- le choix du serveur (`ACC/connect/choose.rs` : ordre, 5 au plus) et la mémorisation du compte direct (`connect/direct.rs`) — A37, A39 ;
- la langue (`ACC/auth/language.rs` ; `account_language.rs` ne teste que la lecture du document) — A41 ;
- la séquence de démarrage (`SH/engine_boot.rs`) — A43 ;
- `address_failure_text` (`ACC/connect/refusal.rs:30-51`) : l'essai du fichier ne couvre que les deux autres fonctions.
