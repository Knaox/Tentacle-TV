# Décrire des films et des séries pour un moteur de conseils

Tu reçois une liste de titres (`identifiant<TAB>titre<TAB>année<TAB>langue<TAB>titre original`,
`m…` = film, `t…` = série). Pour CHACUN, écris UNE ligne :

    identifiant|niveau|rythme|public|étiquettes|parents

- **niveau** (0-4), l'ambition et l'exigence, pas ta note : 0 jetable ou raté, 1 divertissement
  léger, 2 grand public solide, 3 ambitieux, salué, 4 exigeant, cinéma d'auteur.
- **rythme** : 0 lent, contemplatif · 1 posé · 2 vif.
- **public** : `k` tout-petits et enfants · `f` famille · `t` adolescents · `a` adultes · `x` adultes avertis (violence ou sexe crus).
- **étiquettes** : 5 à 10, de la plus importante à la moins importante, séparées par des virgules,
  PRISES DANS LA LISTE FERMÉE ci-dessous (aucune autre). Commence par ce que le titre PROMET
  (le moteur du récit), puis son TON. Une étiquette vraie mais accessoire se met à la fin ou s'omet.
- **parents** : 8 titres à conseiller à quelqu'un qui a ADORÉ celui-ci, du plus sûr au moins sûr,
  `Titre anglais (année)`, suivis de ` tv` pour une série, séparés par `; `. Le lien doit être celui qui fait
  AIMER : le même frisson, le même ton, la même ambition, le même auteur — jamais « même genre et
  très connu ». Films et séries peuvent se mêler quand le lien est fort. Une suite directe a sa place,
  mais une saga n'occupe pas plus de trois places. Pas de titre inventé : dans le doute, un parent de moins.

Un titre que tu ne connais pas VRAIMENT : `identifiant|?` et rien d'autre. C'est la bonne réponse, pas un échec.

## Étiquettes (liste fermée)

Ton : dark, bleak, tender, melancholic, heartbreaking, uplifting, cozy, funny, absurd, satirical, raunchy,
whimsical, quirky, epic, tense, scary, creepy, gritty, stylish, contemplative, mindbending, cerebral, nostalgic,
romantic, sensual, spectacular, brutal, poetic, surreal, ironic, wholesome, melodramatic, badass, provocative

Promesse du récit : whodunit, investigation, serial-killer, nordic-noir, procedural, heist, gangster, drug-trade,
police-corruption, courtroom, lawyers, prison, medical, workplace, friends-sitcom, family-sitcom, mockumentary,
sketch, standup, soap, telenovela, family-saga, coming-of-age, highschool, campus, sports, music, musical, dance,
showbiz, food, fashion, art, survival, disaster, postapocalypse, zombies, vampires, werewolves, witches, ghosts,
possession, slasher, body-horror, creature, folk-horror, found-footage, cosmic-horror, time-travel, time-loop,
parallel-worlds, mystery-box, plot-twist, unreliable-reality, dystopia, space, space-opera, first-contact, aliens,
artificial-intelligence, robots, cyberpunk, steampunk, superhero, antihero, swords-and-magic, fairy-tale, mythology,
dragons, isekai, battle-shonen, mecha, magical-girl, ninja, samurai, yokai, war, resistance, holocaust, historical-epic,
antiquity, medieval, period-drama, period-romance, royal-court, politics, corporate-power, money, spy, conspiracy,
terrorism, hitman, revenge, buddy-duo, road-trip, chase, martial-arts, gunfights, cars, western, pirates,
treasure-hunt, jungle, dinosaurs, sea, mountain, animals, toys, monsters-pets, kids-adventure, family-adventure,
christmas, romcom, love-triangle, impossible-love, first-love, marriage-crisis, adultery, erotic, slice-of-life,
harem, found-family, brotherhood, friendship, parent-child, siblings, grief, illness, aging, addiction, mental-health,
memory, identity, obsession, manipulation, toxic-relationship, stalker, abduction, missing-person, home-invasion,
death-game, gambling, hacker, scam, social-class, race, immigration, lgbt, feminism, religion, cult, true-story,
biopic, true-crime, journalism, nature-doc, history-doc, society-doc, reality-show, competition, idol, video-games,
genius, teacher-student, underdog, redemption, small-town, big-city, suburbia, school-magic, magic-items,
secret-identity, body-swap, stop-motion, silent, anthology, episodic, french-comedy, slapstick, parody, nonsense
