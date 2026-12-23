# Copies RETOUCHÉES de crates publiées (bureau GPUI)

Chaque dossier est la copie EXACTE d'une crate de crates.io, prise par `[patch.crates-io]` dans
`desktop/Cargo.toml`, puis retouchée — chaque retouche est listée ici, avec son commit. Une montée de
GPUI recopie la crate neuve et REJOUE les retouches (elles tiennent dans des fichiers à elles autant
que possible, et dans quelques lignes marquées `TENTACLE:` ailleurs).

## `gpui-pre` 0.3.11 (le cœur de GPUI : scène, fenêtre, éléments)

Copie : `~/.cargo/registry/src/*/gpui-pre-0.3.11/` (sans `.cargo-ok`, `examples/`, `benches/` ni `tests/`, et sans leurs
entrées `[[example]]` et `[[test]]` de `Cargo.toml`), licence Apache-2.0 (`LICENSE-APACHE`, conservée). Prise le
23/12/2026 (chantier « Mue », l'ouverture du bureau).

| N° | Retouche | Où |
|---|---|---|
| 1 | **La scène à l'échelle** — `Window::set_scene_zoom(Option<SceneZoom<Pixels>>)` : ce qui se peint ENSUITE est montré à un facteur unique, déplacé et rogné (l'app dans l'écran de la mascotte, `tentacle-gpui-shell/src/opening/`). GPUI n'a pas de transformation d'arbre ; ici les PRIMITIVES sont multipliées à leur entrée dans la scène (bornes, découpes, rayons, traits, sommets, pivots des sprites tournés), les textures gardent leur taille. Ni la mise en page, ni la souris n'en savent rien ; aucun rendu (Metal, wgpu, DirectX), aucun nuanceur n'est touché : le même code sert les trois systèmes. L'opération gardée pour les vues en cache est l'ORIGINALE : rejouée sous un autre zoom, ou sans, elle est juste. `hidden` : peinte (ses images montent), pas montrée. Sans zoom (toujours, hors de l'ouverture) : un test par primitive. | `src/scene/zoom.rs` (neuf) ; `src/scene.rs` : `mod zoom;`, le champ `zoom`, `clear`, `push_layer`, `insert_primitive` (lignes `TENTACLE`) ; `src/window.rs` : `set_scene_zoom` |

**Rejouer la retouche sur une copie neuve** : recopier `src/scene/zoom.rs`, puis les lignes `TENTACLE` de `scene.rs` et de
`window.rs` (`diff` contre la crate publiée : une cinquantaine de lignes).

## `gpui-pre-linux` 0.3.11 (plateforme Linux de GPUI : Wayland et X11)

Copie : `~/.cargo/registry/src/*/gpui-pre-linux-0.3.11/` (sans `.cargo-ok`), licence Apache-2.0
(`LICENSE-APACHE`, conservée). Prise le 06/12/2026 (chantier « retours du 05/12 », axe `x11-ui`).

| N° | Retouche | Où |
|---|---|---|
| 1 | **X11 : la taille minimale à l'échelle de l'écran** — GPUI posait `WM_NORMAL_HINTS` (taille minimale) avec les POINTS de `window_min_size`, que le gestionnaire lit en pixels de l'écran : à l'échelle 2 (`Xft.dpi: 192`), la fenêtre de 960 × 600 points se réduisait à 480 × 300 (relevé sur le banc `apps/desktop/bench/x11/`). La taille passe par `to_device_pixels(scale_factor)`, comme les bornes de la fenêtre. | `src/linux/x11/window.rs`, une ligne `TENTACLE:` dans `X11WindowState::new` |

**Rejouer la retouche sur une copie neuve** : dans `X11WindowState::new`, `size_hints.min_size` reçoit
`size.to_device_pixels(scale_factor)` au lieu des points bruts (chercher `TENTACLE:`).

## `gpui-pre-apple` 0.3.11 (rendu Metal de GPUI, `zed@f816e1f`)

Copie : `~/.cargo/registry/src/*/gpui-pre-apple-0.3.11/` (sans `.cargo-ok`), licence Apache-2.0
(`LICENSE-APACHE`, conservée).

| N° | Retouche | Où |
|---|---|---|
| 1 | **Verre natif** : la scène se DÉCOUPE en couches — la page, puis les vrais `NSGlassEffectView` (classe publique d'AppKit, posés par la coquille), puis le CONTENU de chaque verre dans une couche Metal au-dessus. Les verres se déclarent dans la scène par des quads sentinelles (`glass_split::SENTINEL_*`) que le rendu retire ; sans sentinelle, rien ne change. Une couche « dessus » a la taille de son contenu, ne se redessine pas inchangée, et se présente dans la transaction pendant un redimensionnement. **Tant qu'un verre vit, la page, la pose des verres et les couches « dessus » se présentent dans la transaction Core Animation IMPLICITE du tour de boucle, actions implicites coupées** (D-29, `glass_split/sync.rs` ; `TENTACLE_GLASS_SYNC=off` : le chemin d'avant) — sinon un cadre changé arrive une image avant son contenu (l'ancienne image étirée). Jamais de `begin`/`commit` explicites : la validation la plus extérieure lance le cycle d'affichage d'AppKit, qui rappelle GPUI verrou tenu (interblocage vu au banc). Banc : `TENTACLE_GLASS_TRACE=<fichier>` (heure d'affichage de chaque image, `glass_split/trace.rs`), `TENTACLE_METAL_LINK=off` (source d'images classique, `display_link.rs`). **H-19 (vague 4H)** : la page d'un `CAMetalDisplayLink` arrive une ou deux trames APRÈS les couches « dessus » quand leur cadre change (le « glitch de V-Sync » entre deux menus de l'en-tête, mesuré) : là où le verre natif peut vivre, la coquille REFUSE le lien avant d'ouvrir la fenêtre (`display_link::refuse_metal_link`) ; `TENTACLE_METAL_LINK=on` le rend. Une capture (`render_to_image`) retire les sentinelles. **I-3 (vague 4I)** : PARFOIS le nouveau cadre d'une couche « dessus » s'affichait une trame AVANT sa nouvelle image (l'ancienne étirée : l'en-tête agrandi en fantôme, l'avatar écrasé) — mesuré image par image (`apps/desktop/bench/winrec.swift`) ; `nextDrawable`, appelé après la pose des cadres, peut valider la transaction en cours : toutes les images (page, couches) sont donc PRISES et RENDUES avant la pose, puis présentées (`glass_split/present.rs`, `layer.rs`) ; sans image libre, une couche garde son cadre ET son image d'avant. `TENTACLE_GLASS_ORDER=old` : l'ordre d'avant (banc). | `src/metal_renderer/glass_split.rs` et `glass_split/` (`assign`, `overlay`, `layer`, `present`, `local`, `same`, `sample`, `ink`, `sync`, `trace`), `metal_renderer.rs` (lignes `TENTACLE`), `display_link.rs` (`metal_link_wanted`) — commits `804f8d911`, `45cf5eef3`, `f02f1d974`, `e1ebecca3`, `65c22dd1e`, `510bf120d` |
| 2 | **Texture des tracés à la demande** (L-6, vague 4L) : la texture intermédiaire des chemins (BGRA, à la taille de la page : 20,7 Mo pour 1440 × 900 points à l'échelle 2) ne naît plus à la première image mais à la première qui porte un chemin, et se rend 5 s après la dernière (`path_on_demand::decide`, règle pure et testée). Mesuré : page d'Octave au repos, `IOAccelerator (graphics)` 54 → 29 Mo. | `src/metal_renderer/path_on_demand.rs` ; dans `metal_renderer.rs` : `mod path_on_demand;`, le champ `path_last_used`, `update_drawable_size` (ne redimensionne qu'une texture qui existe) et le début de `render_frame` (la décision remplace l'allocation d'office) |
| 3 | **Réserve d'images rendue au repos** (M-10, vague 4M) : une `CAMetalLayer` garde sa réserve d'images (trois, à la taille de la couche : 20,7 Mo chacune pour 1440 × 900 points à l'échelle 2) tant qu'elle vit — 62 Mo pour la page, autant par couche « dessus », que Linux ne compte pas (mémoire de la carte) et macOS si. Trois secondes après la dernière image d'une couche — et à chaque tranche de trois secondes pour une couche qui se redessine encore de loin en loin (moins de vingt images par seconde : une barre de lecture, un curseur qui clignote ; jamais une animation en cours) —, sa taille est changée puis remise d'un trait : les images libres partent (0,13 ms), celle de l'écran reste, la réserve se refait à la demande (0,5 ms). Règle pure et testée (`drawable_rest/pace.rs`). Au repos de toutes les couches, la réserve des tampons d'instances retombe à UN tampon (2 Mo chacun). Mesuré : accueil au repos, « IOSurface » 62 → 21 Mo. `TENTACLE_DRAWABLE_REST=off` : le témoin d'une mesure ; `=trace` : chaque rendu est dit. | `src/metal_renderer/drawable_rest.rs` et `drawable_rest/pace.rs` ; `metal_renderer.rs` : `mod drawable_rest;` ; `glass_split/present.rs` : une ligne dans `Prepared::present` (toute image présentée, page et couches « dessus », y passe) ; `InstanceBufferPool::rest` et `drawable_rest::watch_pool` (une ligne dans `new_internal`) |
| 4 | **Une page identique ne se redessine pas** (M-10, vague 4M) : GPUI ne compare pas ses scènes — toute vue qui se réveille fait rendre et présenter la page entière. Le lecteur réveille la sienne 6,8 fois par seconde pendant tout un film, commandes cachées (peintes à l'opacité zéro). La page présentée est gardée (ses primitives VISIBLES, en octets, la taille de la couche, le compte des entrées et sorties de l'atlas) ; une page demandée ensuite qui a les mêmes n'est ni rendue ni présentée. Jamais épargnées : un chemin visible, une surface vidéo, une image d'une rafale (moins de 100 ms après la précédente : GPUI représente exprès pendant une seconde après un geste), une image avec du verre vivant, toute image après un changement d'atlas, de taille ou de transparence. `TENTACLE_SAME_PAGE=off` : le témoin ; `=trace` : le compte. | `src/metal_renderer/same_page.rs` et `same_page/rule.rs` (règle pure, 4 essais) ; `metal_renderer.rs` : `mod same_page;`, le champ `same_page`, `draw` (oubli avec du verre), `draw_page`, `update_transparency` ; `metal_atlas.rs` : le champ `epoch`, compté dans `insert` et `remove`, lu par `MetalAtlas::epoch` |
| 5 | **La sonde du banc** (« Mue », vitesse) : éteinte d'office (un booléen lu par image) ; allumée par le canal de banc (`frames`, `play`, `census`), elle relève le temps de rendu de chaque tampon de commandes (`GPUStartTime`, `GPUEndTime`), l'heure d'arrivée de chaque image (`presentedTime`), l'attente d'une image libre, et recense les primitives d'une page. | `src/metal_renderer/gpu_probe.rs` ; `metal_renderer.rs` : `pub mod gpu_probe;`, une ligne dans `draw`, trois dans `prepare_page` ; `glass_split/present.rs` : l'appel à `watch` dans `present` |

Les règles pures des retouches n° 2 à 4 (`path_on_demand.rs`, `drawable_rest/pace.rs`, `same_page/rule.rs`) se jouent par `rustc --edition 2024 --test <fichier>` : la crate retouchée ne compile pas ses essais seule.

**Rejouer la retouche sur une copie neuve** : recopier les quatre fichiers de `src/metal_renderer/glass_split*`,
puis dans `metal_renderer.rs` : `pub mod glass_split;` (avant `pub type Context`), le champ `glass:
glass_split::GlassState` et son `Default::default()`, les champs `glass_sync` (faux par défaut, remis à faux sans verre) que `draw_page` lit pour présenter dans la transaction et `glass_frame` (trace du banc), `draw` qui appelle `glass_split::draw_split` avant le `draw`
d'origine renommé `draw_page` (en deux temps : `prepare_page` rend, `present_page` présente), et les deux captures (`render_to_image`, `render_scene_to_image`) qui passent par
`glass_split::without_glass`. Le contrat des sentinelles est recopié dans `tentacle-gpui-kit/src/glass/sentinel.rs`
(un essai de la coquille compare les constantes).
