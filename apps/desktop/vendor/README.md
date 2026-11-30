# Copies RETOUCHÉES de crates publiées (bureau GPUI)

Chaque dossier est la copie EXACTE d'une crate de crates.io, prise par `[patch.crates-io]` dans
`desktop/Cargo.toml`, puis retouchée — chaque retouche est listée ici, avec son commit. Une montée de
GPUI recopie la crate neuve et REJOUE les retouches (elles tiennent dans des fichiers à elles autant
que possible, et dans quelques lignes marquées `TENTACLE:` ailleurs).

## `gpui-pre-apple` 0.3.11 (rendu Metal de GPUI, `zed@f816e1f`)

Copie : `~/.cargo/registry/src/*/gpui-pre-apple-0.3.11/` (sans `.cargo-ok`), licence Apache-2.0
(`LICENSE-APACHE`, conservée).

| N° | Retouche | Où |
|---|---|---|
| 1 | **Verre natif** : la scène se DÉCOUPE en couches — la page, puis les vrais `NSGlassEffectView` (classe publique d'AppKit, posés par la coquille), puis le CONTENU de chaque verre dans une couche Metal au-dessus. Les verres se déclarent dans la scène par des quads sentinelles (`glass_split::SENTINEL_*`) que le rendu retire ; sans sentinelle, rien ne change. Une couche « dessus » a la taille de son contenu, ne se redessine pas inchangée, et se présente dans la transaction pendant un redimensionnement. **Tant qu'un verre vit, la page, la pose des verres et les couches « dessus » se présentent dans la transaction Core Animation IMPLICITE du tour de boucle, actions implicites coupées** (D-29, `glass_split/sync.rs` ; `TENTACLE_GLASS_SYNC=off` : le chemin d'avant) — sinon un cadre changé arrive une image avant son contenu (l'ancienne image étirée). Jamais de `begin`/`commit` explicites : la validation la plus extérieure lance le cycle d'affichage d'AppKit, qui rappelle GPUI verrou tenu (interblocage vu au banc). Banc : `TENTACLE_GLASS_TRACE=<fichier>` (heure d'affichage de chaque image, `glass_split/trace.rs`), `TENTACLE_METAL_LINK=off` (source d'images classique, `display_link.rs`). **H-19 (vague 4H)** : la page d'un `CAMetalDisplayLink` arrive une ou deux trames APRÈS les couches « dessus » quand leur cadre change (le « glitch de V-Sync » entre deux menus de l'en-tête, mesuré) : là où le verre natif peut vivre, la coquille REFUSE le lien avant d'ouvrir la fenêtre (`display_link::refuse_metal_link`) ; `TENTACLE_METAL_LINK=on` le rend. Une capture (`render_to_image`) retire les sentinelles. **I-3 (vague 4I)** : PARFOIS le nouveau cadre d'une couche « dessus » s'affichait une trame AVANT sa nouvelle image (l'ancienne étirée : l'en-tête agrandi en fantôme, l'avatar écrasé) — mesuré image par image (`apps/desktop/bench/winrec.swift`) ; `nextDrawable`, appelé après la pose des cadres, peut valider la transaction en cours : toutes les images (page, couches) sont donc PRISES et RENDUES avant la pose, puis présentées (`glass_split/present.rs`, `layer.rs`) ; sans image libre, une couche garde son cadre ET son image d'avant. `TENTACLE_GLASS_ORDER=old` : l'ordre d'avant (banc). | `src/metal_renderer/glass_split.rs` et `glass_split/` (`assign`, `overlay`, `layer`, `present`, `local`, `same`, `sample`, `ink`, `sync`, `trace`), `metal_renderer.rs` (lignes `TENTACLE`), `display_link.rs` (`metal_link_wanted`) — commits `804f8d911`, `45cf5eef3`, `f02f1d974`, `e1ebecca3`, `65c22dd1e`, `510bf120d` |

**Rejouer la retouche sur une copie neuve** : recopier les quatre fichiers de `src/metal_renderer/glass_split*`,
puis dans `metal_renderer.rs` : `pub mod glass_split;` (avant `pub type Context`), le champ `glass:
glass_split::GlassState` et son `Default::default()`, les champs `glass_sync` (faux par défaut, remis à faux sans verre) que `draw_page` lit pour présenter dans la transaction et `glass_frame` (trace du banc), `draw` qui appelle `glass_split::draw_split` avant le `draw`
d'origine renommé `draw_page` (en deux temps : `prepare_page` rend, `present_page` présente), et les deux captures (`render_to_image`, `render_scene_to_image`) qui passent par
`glass_split::without_glass`. Le contrat des sentinelles est recopié dans `tentacle-gpui-kit/src/glass/sentinel.rs`
(un essai de la coquille compare les constantes).
