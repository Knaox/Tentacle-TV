# Le moteur de « Pour vous » — ce qu'il fait, ses règles, et comment le mesurer

Ce carnet décrit le MOTEUR (backend, `apps/backend/src/services/reco/`) : d'où
viennent les titres, comment ils sont notés, ce qui les écarte, comment la page
est assemblée. Ce qui sort de « Pour vous » après un geste (retrait au lâcher,
potentiels de Ma liste) est dans `docs/RECO-POUR-VOUS.md`. Le contrat de la page
(raisons `why`, correspondance `match`, titre « à la une ») est
`packages/shared/src/reco/recoPageTypes.ts`, recopié octet pour octet dans le
backend (test miroir).

Le principe : **le goût d'un compte se lit sur ce qu'il ADORE et ce qu'il
REFUSE, titre par titre** — jamais sur la popularité seule. Le grand public
reste servi à qui le regarde (la calibration le dit), il n'est imposé à
personne.

## 1. Le chemin d'une génération

```
signaux ─► ancres ─► profil ─► graines + voisins + parentés ─► sources ─► score ─► enrichissement ─► pool (1000)
                                       ▲                                    ▲                          │
                                       └──────── savoir figé des titres ────┘                          │
                                     page servie ◄─ instantané de page ◄─ rangées ◄────────────────────┘
```

1. **Ancres** (`anchors.ts`, `anchorSignals.ts`, `viewingSignals.ts`) : un
   titre par signal fort — favori, j'aime, note, visionnage (heures), refus
   « Ne plus me proposer » (poids négatif). Un titre seulement dans Ma liste
   n'est PAS une ancre (cf. potentiels). Ce que disent les visionnages : voir
   ci-dessous.
2. **Profil** (`profileCompute.ts`) : facettes TF-IDF pondérées (genres,
   mots-clés, auteurs, acteurs, studios, décennie, langue, univers, saga), et
   sa **confiance** (`signalCount`, `profileConfidence.ts`).
3. **Graines** (`seedPicker.ts` ; repli sans ancres `candidates/seeds.ts`) :
   les ancres aimées les plus DISTINCTIVES, interrogées sur TMDB
   (recommandations, similaires) ; les voisins collaboratifs des ancres
   viennent du cache.
4. **Sources** (`poolSources.ts`), dans cet ordre (le plafond d'assemblage
   coupe les dernières) : bibliothèque non vue, graines, **parentés**
   (`knowledgeSource`, § 2 bis), voisins, animés (`animeSource`), personnes
   aimées, **auteurs** (`creatorSource`), **Vigie** (`vigieDiscover` +
   `vigieSource`), découverte TMDB. Le plafond compte le hors bibliothèque À PART
   (`OUTSIDE_LIBRARY_MAX`) : une bibliothèque de trois mille titres remplissait le
   panier à elle seule, et plus aucune autre source n'y entrait.
5. **Score** (`scoring/tasteStrategy.ts`, termes purs dans `tasteTerms.ts`,
   lecture des titres aimés et refusés dans `anchorEvidence.ts`),
   puis enrichissement du haut (`poolEnrichment.ts` : fiches TMDB, 60 appels au
   plus par génération), re-score, filtres, et la **correspondance** par rang.
   Changer le classement, c'est changer sa version (`STRATEGY_ID`) : au démarrage, les
   pools classés par une version antérieure se refont (`fanout.ts`).
6. **Rangées** (`rowBuilder.ts`, filtres purs dans `rowFilters.ts`) et **page**
   (`pageBuilder.ts`, `pageRows.ts`, servie par `pageService.ts`).

### Ce que disent les visionnages

Jellyfin ne marque « vu » qu'à 92 % (`MaxResumePct`) et tient pour « en cours »
un épisode ouvert à 0 % (`MinResumePct`) : le moteur lit donc la POSITION des
entamés (`viewingSignals.ts`, seuils dans `anchorSignals.ts`).

- **Entamé à ≥ 80 %** : vu. Un film arrêté au générique est un « completed » ;
  un épisode compte dans les heures ET le nombre d'épisodes de sa série.
- **Entre 25 et 80 %** : partiel, au prorata — un film à 60 % pèse 60 % d'un
  film vu (`partial`), un épisode ajoute ses heures sans compter l'épisode.
- **Abandon** : UNE fois par titre, après un vrai départ (≥ 5 min ou ≥ 5 % ;
  une ouverture à 0-1 % n'est rien), sous 25 %, laissé un mois, et rien vu de
  la série depuis. Une série suivie (trois épisodes vus) n'est jamais abandonnée.
- **Série longue lâchée tôt** (20 épisodes et plus dans la bibliothèque, au plus
  huit vus et moins d'un cinquième, rien depuis 30 jours) : TIÈDE — jugée, sans
  poids, jamais « suivie ».
- **Poids** : un film vu en entier (0,7) pèse à peu près un cœur (0,8) ; le cœur
  départage, il ne fait pas tout. Une série pèse ses heures (0,45 → 1,1).
- **Adoré sans geste** (`AnchorTrait`, lu par `isLoved`) : revu (mesuré sur deux
  jours), série finie ou presque (85 % des épisodes), dévorée (10 h en 14
  jours), film fini d'une traite il y a moins de 45 jours. Personnes aimées,
  auteurs, barre de qualité et plancher d'animé s'allument ainsi pour un compte
  qui ne met jamais de cœur.
- **Confiance** (`profileConfidence.ts`) : les signaux de chaque titre plus un
  par tranche de trois heures regardées. Les seuils du service restent < 5
  froid, < 15 tiède : vingt heures d'une série en binge ne sont jamais froides.
- **Graines** (`seedPicker.ts`) : quota films/séries au NOMBRE de titres (pas
  aux heures) ; à force égale, le plus récent, puis le plus regardé, puis le
  noté — jamais l'id TMDB ; 60 % des places au rang, le reste tiré chaque jour
  (`pickDaily`, compte et jour UTC) dans un vivier deux fois plus large.

## 2. Les sources, et pourquoi

| Source | Ce qu'elle apporte | Pourquoi |
|---|---|---|
| Bibliothèque | tout le non-vu (3000 au plus) | la seule source sans TMDB ni Vigie |
| Graines | recommandations TMDB des titres aimés les plus distinctifs | la parenté « vue par les spectateurs » |
| **Parentés** | le catalogue DÉCRIT parcouru en entier pour ce compte (700 au plus) | les listes TMDB d'un titre aimé n'atteignent qu'un tiers de ce qu'un bon conseiller proposerait |
| Voisins | recommandations en cache des ancres | dès la passe rapide, sans réseau |
| Animés | découverte TMDB de l'univers, si le compte en regarde | l'animé récent n'est pas dans les recommandations des classiques |
| Personnes | autres titres des acteurs aimés (explicitement ou trois titres adorés) | les rangées « Avec … » |
| **Auteurs** | œuvres des créateurs de séries et réalisateurs de ce qu'il adore, **dès un titre** | une série adorée mène aux autres séries de ses créateurs (Fargo → Legion, Noah Hawley), que TMDB ne recommande pas toujours |
| **Découverte de Vigie** | `/discover` de Jellyseerr RÉGLÉ PAR LE GOÛT : mots-clés, animé récent (langue d'origine), genres par monde dans son époque, chaînes, studios, votes et note minimaux — seize requêtes au plus, en cache six heures | deux pages de popularité ne montraient jamais ce qui lui ressemble ; Jellyseerr applique ses filtres hors bibliothèque, et le cœur ne lit jamais les tables de l'extension |
| Découverte TMDB | genres et décennies du profil | le reste du monde, en dernier |

Vigie absente (plugin non installé, table manquante) : ses sources rendent une
liste vide, sans erreur. Un auteur muet, une liste TMDB en échec : la source
suivante continue.

## 2 bis. Le savoir figé des titres

TMDB dit de quoi un titre PARLE (genres, mots-clés, générique) ; il ne dit pas
pourquoi on l'AIME. Avec lui seul, le moteur proposait *InuYasha* à qui aime *Stranger
Things* et *La Ligne verte* à qui aime *Before Sunrise*. Le serveur embarque donc un
savoir général, écrit une fois (`services/reco/knowledge/data/*.ts`, 1 Mo) :
**6 913 titres décrits** — ce qu'ils promettent et leur ton (étiquettes d'une liste fermée, de
la plus importante à la moins importante), leur exigence (0 jetable → 4 cinéma d'auteur),
leur rythme, leur public — et **53 900 parentés** : ce qu'on conseillerait à qui les a adorés.

- **Rien ne sort du serveur** : une table en mémoire (21 Mo, lue une fois), aucun appel,
  aucun historique envoyé, aucun modèle de langage au moment de conseiller.
- **La parenté** (`knowledge/kinship.ts`, 0..1 entre un candidat et CHAQUE titre du compte)
  réunit des preuves qui s'ajoutent sans se dépasser : cité parmi les parents du titre aimé (ou
  l'inverse), des parents en commun, la même promesse et le même ton — à exigence et public
  comparables —, et la ressemblance de contenu (TF-IDF) en simple appoint. Quand l'un des deux titres
  n'est pas décrit, cette ressemblance est la seule preuve : elle pèse alors plein (`contentAlone`), sinon
  un cinéma que le savoir ignore passait tout entier derrière celui qu'il connaît.
- **Un titre non décrit** (trop récent, confidentiel) garde un profil DÉDUIT de ses mots-clés
  TMDB : `data/keywords.ts` dit, pour 2 991 mots-clés, les étiquettes qu'ils annoncent, appris des
  titres décrits. Il compte moins (`trust` ≤ 0,75), et peut aussi être cité comme parent.
- **La source « parentés »** (`candidates/knowledgeSource.ts`) parcourt tout le catalogue décrit
  et en garde les plus proches. Une fiche TMDB manquante se paie (40 par génération au
  plus) ou part au crawler (`wanted`) : la génération suivante la propose.
- **Il vieillit bien, mais il vieillit** : un titre sorti après lui se classe par déduction et par les
  recommandations de TMDB. Mesuré : sans lui, le choix des titres ne vaut pas mieux que celui du
  moteur d'avant (3,7 bons conseils dans les dix premiers, contre 3,8) ; avec la moitié, environ 5,8 ;
  entier, 6,6. C'est lui qui fait le gain. Le refaire une fois l'an suffit.
- **Chaque cinéma a sa part** : au seul nombre de votes de TMDB, il comptait deux films hindis, et un
  amateur de cinéma indien était moins bien servi qu'avant. Vingt langues ont donc leurs titres.

**Le refaire** : `scripts/reco-knowledge/`. `titles.ts` relève les titres les plus votés de TMDB par
familles et par langues (critère public, le goût de personne) ; `CONSIGNE.md` dit comment les décrire et
`TACHE.md` comment confier un lot de 260 titres à un agent — un titre mal connu reste `?`, on ne
l'invente pas ; `build.ts` vérifie les étiquettes, relie chaque parent à TMDB par son titre ET son
année (98 % reliés, le reste tombe) et écrit les trois fichiers. Ils ne se retouchent pas à la main.

## 3. Le score d'un titre

`total = 1,2 proximité + 0,1 graines + 0,15 profil + 0,25 qualité
+ 0,2 récence × appétit + 0,15 calibration + 0,2 personnes adorées
+ 0,08 déjà en bibliothèque − 0,45 refus − 0,45 aversion (univers ou format)
− 0,5 thèmes évités − 0,35 sous la barre − 0,4 hors du registre
− 0,4 d'un autre cinéma`

Chaque composante est saturée sur le panier du compte (quantile 90) : les
poids disent ce qu'ils pèsent. L'échelle de la proximité est élargie
(`relevanceSpan`) : sinon des dizaines de titres étaient « à fond » et c'est
leur notoriété qui les départageait.

- **Proximité** : parenté aux titres aimés, UN PAR UN (les cinq
  plus proches, § 2 bis), pas au profil moyen — un fan d'un thriller allemand et d'une comédie animée
  n'aime pas leur moyenne. Chaque ancre citée porte sa `similarity` (la
  parenté, sans son poids).
- **Refus** (`anchorEvidence.ts`) : parenté aux titres refusés (« Ne plus me proposer »),
  pesée par ce qui EXPLIQUE le refus (`refusalShare` : même saga, entière ;
  autre format, moitié ; autre décennie, trois quarts, deux et plus : moitié), et **par
  contraste** (`contrastShare`) : à parenté égale avec un titre aimé il compte à moitié, et plus
  du tout si l'aimé est nettement plus proche. Qui adore trois shōnens courts et refuse deux
  feuilletons ne refuse pas le shōnen.
- **Registre** (`knowledge/register.ts`) : l'exigence et le public de ce qu'il aime. Le creux
  chez un cinéphile, l'austère chez qui veut du spectacle, le dessin animé d'enfants chez un
  adulte sont hors de son registre (`misfit`). Sous quatre titres décrits, aucun avis.
- **Fidélité à un cinéma** (`languageLoyalty.ts`) : qui ne regarde presque que des séries
  coréennes ou des comédies françaises a choisi un monde. Dès que les deux tiers de ce qu'il aime (cinq
  titres au moins) sont d'une même langue, un titre d'ailleurs est retenu à la mesure de cette
  fidélité, et ne remplit aucune rangée (`worthFilling`). L'anglais n'est pas un choix : c'est le
  défaut des catalogues.
- **Déjà en bibliothèque** : à goût égal, ce qu'on peut lancer ce soir passe devant.
- **Calibration** (`calibration.ts`) : la notoriété et l'époque de ce que le
  compte regarde, dans les deux sens — remplace la popularité brute.
- **Aversion d'univers** (`aversion.ts`) : un univers très offert par la
  bibliothèque mais jamais regardé (animé, animation familiale, franchises)
  est évité ; un refus compte contre son univers. Un titre prend l'aversion de
  son MONDE le plus regardé (un Ghibli familial chez une famille : 0) ; la
  franchise ne compte que hors de tout monde. L'animation familiale se
  reconnaît au genre « Famille » ou à son studio (DreamWorks, Pixar, Disney… :
  TMDB ne pose pas toujours le genre sur les séries), et dès la liste.
- **Aversion de FORMAT** (`formatAversion`) : un feuilleton-fleuve (cent
  épisodes et plus, ou dix ans d'antenne : `format:long-running`, cf.
  `universes.ts`) n'est pénalisé que si le compte en a REFUSÉ au moins deux ;
  ce qu'il en adore la tempère : quatre refusés contre deux adorés valent
  4 / 7. La facette ne rapproche rien (multiplicateur nul).
- **Thèmes évités** (`themeAversion.ts`) : un thème dense jamais regardé
  (l'isekai d'une saison) ne pénalise qu'un titre peu voté.
- **Barre de qualité** (`lovedTaste.ts`) : le quart le moins bien noté de ce
  qu'il adore (geste ou visionnage, cf. « Adoré sans geste »), moins 0,3 ; l'univers animé a la sienne : les votes, et
  l'ÉPOQUE — le quantile 0,15 des années des animés qu'il regarde et adore
  (jamais le seul plus ancien), écart graduel plein quatre ans avant.
- **Personnes adorées** : un acteur dans trois titres adorés, un auteur dans
  deux — et **dans leur registre** : la personne ne compte que si deux titres
  adorés au moins partagent un genre avec le candidat (trois films d'action adorés ne
  font pas aimer le drame romantique du même acteur). **Une voix d'animation n'est pas un
  rôle** : un dessin animé adoré ne fait pas aimer qui y prête sa voix.

## 4. Ce qui écarte un titre

- **Contenu pour adultes** (`universes.ts`, `isExplicitMeta`,
  `isBlockedExplicit`) : seule la pornographie explicite est bloquée — le
  drapeau « adult » de TMDB, les mots-clés « hentai » et « pornography », et une
  liste FERMÉE de titres X que TMDB ne marque pas (`EXPLICIT_TITLES` : Redo of
  Healer) —, et seulement HORS bibliothèque.
  Le contenu sexuel n'est pas filtré (ecchi, drames qui montrent des
  violences) ; la bibliothèque ne se filtre jamais (l'administrateur l'a
  choisie) ; Jellyseerr applique ses propres filtres à ce qu'il propose.
  « Vos acteurs » écarte toujours les personnes marquées « adult ».
- **Sans note ou moins de 50 votes** (`hasEvidence`) : ne remplit aucune
  rangée. Seul un titre de la bibliothèque sans fiche TMDB, noté par
  Jellyfin, passe.
- **Inaffichable** : sans titre ni image.
- **Déjà vu, refusé, demandé** : exclusions de service (`candidates/exclusions.ts`).
- **Entamé** : une série commencée, et un FILM commencé (≥ 1 % lu,
  `STARTED_MOVIE_MIN_PCT` de `libraryIndex.ts` ; en deçà, une ouverture par
  erreur) — il vit dans « Reprendre », jamais dans une rangée.
- **Abandonné** : un titre dont l'ancre porte « abandon » (`abandonedKeys`) sort
  du pool ET de toute rangée de la page, globales comprises (`prepareBuildBase`) :
  un abandon pèse d'abord sur SON titre.
- **Compte supprimé de Jellyfin** (`accountPurge.ts`) : absent de deux relevés de
  `/Users` à 50 min d'intervalle, ses profil, pool, pages, réglages et affiché sont
  purgés (jamais `__global__`, jamais sur une liste vide) — plus rien ne se génère
  pour lui.

## 5. La correspondance (`match`)

Le rang dans le pool du compte (95 en tête, 50 en queue), **plafonné par la
proximité aux goûts** : `min(rang, 60 + 35 × min(1, proximité / 0,5))`. Un
titre classé haut par sa seule notoriété (une procédurale du catalogue) ne
s'annonce plus à 88 %. « À la une » exige 70 et un visuel large
(`poolMatch.ts`).

**La confiance du profil borne l'échelle** (`matchCeilingOf`) : la tête d'un
profil à peine sorti du froid (5 signaux) s'annonce à 72 %, ~83 % à 15, ~91 % à
30, 95 % au-delà de 60. L'échelle est comprimée au-dessus de la queue (50) :
l'ordre ne change pas, un profil maigre ne dit plus « 94 % » d'un dessin animé.

**L'ordre visible suit la correspondance affichée.** Le plafond rend la
correspondance non monotone avec le rang : un titre classé premier par sa
qualité, sa calibration ou ses graines, mais loin des goûts, s'annonce à 63 %.
La sélection d'une rangée (MMR, quota d'animés, exploration) choisit donc
QUELS titres entrent ; leur PLACE, c'est la correspondance décroissante
(`rowSelection.inDisplayOrder`, tri stable : à égalité, l'ordre de la sélection
départage). La tête d'une rangée est son titre le mieux annoncé, sur toutes
les plateformes — les clients gardent l'ordre servi. Les rangées globales
font de même (`gateGlobalRow`), sauf « Les mieux notés de la bibliothèque »,
rangée par ses notes. Invariant tenu par `rowOrder.test.ts`.

**Une liste donnée se note aussi** (`POST /api/reco/titles`, `titleMatches.ts`, capacité `reco.titles`) :
Ma liste se trie par recommandation. Ses titres sont justement ÉCARTÉS du pool (déjà choisis) : la même
stratégie les note, avec l'étalonnage que le pool a gardé (`scales`), et chacun reçoit la correspondance du rang
qu'il y prendrait (`matchAgainst`). Un titre encore au pool garde la note de la page. Cinq cents références au plus
(identifiant Jellyfin ou clé TMDB) ; les fiches viennent du cache, douze au plus de TMDB, le reste du crawler :
`match: null` jusque-là. Les titres que le compte ne peut pas voir sont absents. Rien ne s'écrit : ni pool, ni page,
ni mémoire de l'affiché. Vérifié au banc : un titre du pool renoté par ce chemin retrouve la note de la page (écart médian
nul, 9 points au pire), 97 titres en 13 ms ; sans l'étalonnage gardé (un pool d'avant), 7 à 8 points d'écart.

## 6. Les rangées

- **Pour vous**, **Dans votre bibliothèque**, **Animés pour vous** (part
  d'animé ≥ seuil), **À découvrir** (Vigie).
- **Films pour vous** (`forYouMovies`, capacité `reco.moviesRow`) : les
  meilleurs films, deuxième rangée, à thème (`?themes=1`) — sans aucun titre de
  « Pour vous » ; au service, les rangées suivantes perdent ses films.
- **Parce que vous avez aimé X** (`isRealKin`) : les titres dont X est parmi
  les titres aimés qui portent le score, avec une parenté réelle à X (≥ 0,35 si X
  est un des deux premiers, ≥ 0,5 sinon), les plus proches de X d'abord, du même
  monde (animé, animation, prises de vues réelles — jamais WALL·E
  derrière un film en prises de vues réelles), deux titres d'une saga au plus, trois d'une
  franchise. La raison de chaque carte cite X en premier (`citeFirst`). Une graine dont les
  parents sont surtout des franchises ne fait pas de rangée. Tirage quotidien pondéré par
  la force des graines.
- **Avec / De {personne}** (rangées à thème, `?themes=1`) : les personnes
  adorées, titres de leur registre seulement.
- **Exploration** : un pas de côté DEPUIS ce qu'on aime (le dixième du panier le plus proche
  des goûts, la nouveauté ne comptant que pour un quart), jamais une saga que le profil ne suit pas.
- **Une rangée ne se remplit pas** (`worthFilling`) de ce qui ne ressemble pas au compte, est hors
  de son registre ou d'un univers évité : plus courte, plutôt que des titres qu'il ne verra jamais.
- **Rangées globales** (tendances, pouls du serveur, meilleurs de la
  bibliothèque, communauté) : filtrées par le goût (`gateGlobalRow`).

**Les cinq rangées personnelles** (Pour vous, Films pour vous, Animés, Dans la
bibliothèque, À découvrir) — les autres gardent leur logique propre :

- **Plafonds** (`rowCaps.ts`) : deux titres au plus par réalisateur ou créateur,
  par acteur mis en avant, par saga (`director:`, `actor:`, `collection:`) ; une
  même ancre (le titre aimé que cite la raison) ne justifie pas plus d'un tiers
  de la rangée. Le classement est plafonné AVANT la sélection, qui ne fait que
  choisir parmi lui. Une rangée que le plafond d'ancre laisserait courte (profil
  maigre : deux ancres portent tout) se complète hors ce seul plafond.
- **Tirage du jour** (`rowDraw.ts`) : dans le haut du classement plafonné (trois
  fois la rangée), un tirage pondéré sans remise, déterministe pour (compte,
  rangée, jour UTC), de une fois et demie la rangée — poids croissant avec le
  carré du score : les plus forts restent majoritaires. La sélection (MMR, quota
  d'univers) choisit parmi ces titres-là ; l'ordre affiché reste la correspondance.
- **Mémoire de l'affiché** (`impressions.ts`, table `reco_impressions`) : le
  service de page note les titres servis par les rangées tirées du pool, une fois
  par compte, titre et jour (mémoire, puis écriture groupée une minute plus tard,
  hors requête). Un titre montré N jours se LASSE — ×0,82 à deux jours, ×0,30 à
  sept, au plus bas ×0,35 — et cette lassitude multiplie son score au tirage : il
  cède sa place aux suivants, **mais seulement parmi les dignes de la rangée** (quatre
  fois sa taille, `DRAW_WORTHY_FACTOR`). Sans cette borne, deux semaines d'affichage chassaient tout
  le haut du classement : au quatorzième jour, un titre servi sur quatre était à côté. Elle s'efface à mesure qu'il se
  repose et tout à fait en 30 jours ; le jour même ne compte pas (une page
  reconstruite dans la journée tire comme celle du matin). Les lignes sans
  affichage depuis 60 jours sont purgées. Toucher un titre (le lire, le noter,
  l'aimer, le mettre de côté) le sort des rangées : aucune lassitude à gérer.

**La page** (`pageBuilder.ts`) : un titre n'apparaît qu'UNE fois. Les rangées
à thème se construisent en dernier, à leur place, sans reprendre aucun titre
déjà montré : servies ou non, la page n'a ni doublon ni trou. Une rangée de
moins de six titres n'est pas servie.

## 7. La langue des titres

Les titres hors bibliothèque suivent la langue des métadonnées de Jellyfin
(`titleLanguage.ts` : `PreferredMetadataLanguage` + `MetadataCountryCode`,
relue au plus toutes les six heures). Toutes les listes TMDB du moteur la
demandent ; le catalogue de Vigie fournit ses titres traduits ; à la fusion de
deux sources, le titre localisé l'emporte (`titleLocalized`). Une fiche TMDB
en cache reste en anglais : un titre qui n'arrive QUE par elle peut le rester.

## 8. Le banc

Hors ligne, rejouable, jamais lancé par `pnpm test` :

```bash
cd apps/backend
pnpm bench:reco bibliotheque                       # compose une grande bibliothèque neutre depuis les listes de TMDB
pnpm bench:reco etalon <étiquette> [options]       # le moteur face à l'étalon ; rapports : data/reco-bench/etalon/<étiquette>/
pnpm bench:reco bilan <étiquette> [<référence>]    # le tableau, et l'écart à une référence
pnpm bench:reco juger preparer|noter <dossier> <avant> <après>   # le jugement à l'aveugle
pnpm bench:reco duree                              # durée d'une génération et mémoire, grande bibliothèque
pnpm bench:reco run <étiquette> [persona…]         # le rapport détaillé d'un persona (rangées, raisons, ordre)
pnpm bench:reco find <texte>                       # où est un titre de la bibliothèque
```

**L'étalon** (`test/reco-bench/etalon/`) est la mesure : ce qu'un bon conseiller proposerait, et ce
qu'il ne proposerait jamais, à vingt-cinq profils inventés et pour cent titres (« il a aimé X,
alors… »), écrit AVANT de lire le moteur, puis figé. Un tiers est **gardé à part**
(`profils-a-part*.txt`, une ligne de `titres.txt` sur trois) et ne sert qu'au verdict : on ne règle rien
dessus, et un gain qui n'y tient pas ne se garde pas. Un profil à part qui a servi à comprendre une
faiblesse n'est plus une preuve : on en écrit un neuf, avant de corriger.

- Le VRAI moteur (profil, pool, page) sert chaque profil **quatorze jours de suite**, mémoire de l'affiché
  comprise : c'est ce que voit un compte qui revient, pas seulement la première page.
- Options d'`etalon` : `--part reglage|a-part|a-part-2|a-part-3|titres|titres-a-part|prive`, `--shard 1/3` (plusieurs processus se
  partagent les profils), `--warm` (le serveur a fini d'apprendre les fiches de son vivier), `--grande`
  (3 300 titres au lieu de la moitié), `--bibliotheque-seule` (sans Vigie), `--savoir 0.5` (la moitié du savoir figé
  cachée).
- Chaque rapport dit, conseil par conseil, POURQUOI il manque : hors du vivier, mal noté, plafonné, écarté par le
  tirage.
- **Le juge à l'aveugle** : l'étalon ne connaît que ses trente conseils par profil ; une page peut en servir d'aussi
  bons. `juger preparer` mêle et bat les titres de deux moteurs sans dire d'où ils viennent, un juge les note de 0
  à 3 au vu du seul historique, `juger noter` rend ses notes à chacun.
- **Profils privés** : le goût réel d'une personne ne se publie pas. `--prive <dossier>` lit des profils du même
  format HORS du dépôt, et y laisse leurs rapports ; `run` a son `--personas <dossier>`.
- **Vigie** est émulée par la MÊME découverte réglée par le goût (`vigieDiscoverQueries`), demandée à TMDB sous ses
  noms (`tmdbDiscoverParams`, Jellyseerr relaie TMDB), plus les listes de popularité qu'il met en avant.
- Le pouls du serveur et la communauté se calculent sur la POPULATION des personas, jamais sur de vrais comptes.
- TMDB est rejoué depuis une bande (`data/reco-bench/tmdb-tape`, `--offline` n'en sort pas) et l'horloge part du jour
  du banc (`clock.ts`) : deux passages se comparent.

**Mesuré le 24/12/2026**, moteur d'avant → moteur à parentés :

| Jugé à l'aveugle | profils | bons conseils | « jamais » |
|---|---|---|---|
| « Pour vous », 1er jour | 14 de réglage | 60 → 92 % | 17 → 0 % |
| | 12 à part | 53 → 91 % | 17 → 0 % |
| « Pour vous », 14e jour | 14 de réglage | 44 → 91 % | 25 → 1 % |
| | 12 à part | 45 → 88 % | 26 → 1 % |
| tête des autres rangées | 14 de réglage | 56 → 79 % | 16 → 4 % |
| | 12 à part | 51 → 82 % | 21 → 2 % |

| Face à l'étalon | réglage | à part (8) | à part (4 ajoutés) |
|---|---|---|---|
| conseils au vivier | 74 → 95 % | 70 → 92 % | 63 → 78 % |
| conseils dans les 10 premiers | 3,8 → 6,6 | 4,0 → 7,3 | 2,8 → 6,1 |
| conseils dans les 30 | 6,2 → 11,6 | 5,9 → 12,9 | 5,2 → 10,8 |
| « il a aimé X » (67 et 33 titres), dans les 10 | 2,1 → 5,3 | 2,3 → 5,3 | |

Aucun profil ne recule sur « Pour vous ». Dans les autres rangées, deux restent à peu près à égalité (animés,
sitcoms). Les juges sont le même modèle que l'auteur de l'étalon et du savoir : leur accord est une borne haute.

Coût sur 3 323 titres et des fiches TMDB entières : la même durée au bruit près (3,0 à 4,2 s de processeur par
génération, contre 3,6), alors que le vivier est plus large ; et environ trois fois moins de mémoire au plus haut
(560 à 640 Mo contre 1 370 à 1 840) — les fiches se lisent désormais réduites aux champs utiles
(`tmdb/cachedTitles.ts`).

Un réglage ne se garde que si le banc le confirme sur TOUS les profils : un
gain pour un compte exigeant qui coûte à une famille n'est pas un gain.
