import { StyleSheet, Text, View } from "react-native";
import { AmbientBackdrop } from "../../../src/redesign/background/AmbientBackdrop";
import { NEUTRAL_PALETTE } from "../../../src/redesign/color/artworkPalette";
import { Chip } from "../../../src/redesign/controls/Chip";
import { KeyHint } from "../../../src/redesign/controls/KeyHint";
import { PillButton } from "../../../src/redesign/controls/PillButton";
import { ProgressBar } from "../../../src/redesign/controls/ProgressBar";
import { RoundButton } from "../../../src/redesign/controls/RoundButton";
import { FocusFrame } from "../../../src/redesign/focus/FocusFrame";
import { Icon, type IconName } from "../../../src/redesign/icons/Icon";
import { DRAWN, GLYPHS } from "../../../src/redesign/icons/iconPaths";
import { ListRow } from "../../../src/redesign/list/ListRow";
import { SidePanel } from "../../../src/redesign/panel/SidePanel";
import { SceneArt } from "../../../src/redesign/scene/SceneArt";
import { skinOfPalette } from "../../../src/redesign/skin/artworkSkin";
import { BRAND_SKIN, GRAPHITE_SKIN, NEUTRAL_SKIN, type Skin } from "../../../src/redesign/skin/skin";
import { skinColors } from "@tentacle-tv/theme";
import { SkinProvider, useSkin } from "../../../src/redesign/skin/SkinProvider";
import { StatePage } from "../../../src/redesign/state/StatePage";
import { DisplayTitle } from "../../../src/redesign/text/DisplayTitle";
import { text } from "../../../src/redesign/theme/tokens";
import type { BenchData } from "../data/benchData";
import { cardOf } from "../data/models";
import type { BenchScene } from "./types";
import { ENCRE } from "../data/encre";

/**
 * Le SOCLE de la « Mue » : la peau, les lignes, le volet, la scène, les états
 * et les pictogrammes, sur de vraies images. À regarder à côté de l'artefact
 * (`css/tv.css`) quand on touche à une brique.
 */

const HOLD = [{ key: "Maintenir OK", label: "plus d’options" }];

/** Une page de film : l'image, son voile, un titre géant et ses boutons, à la peau du titre. */
function Scene({ data, at, poster = false }: { data: BenchData; at: number; poster?: boolean }) {
  const movie = data.list("movies")[at];
  const palette = cardOf(data, movie).palette ?? NEUTRAL_PALETTE;
  const skin = skinOfPalette(palette);
  return (
    <SkinProvider skin={skin}>
      <View style={styles.fill}>
        <AmbientBackdrop palette={palette} />
        <SceneArt uri={poster ? undefined : data.image(movie.Id, "Backdrop")} posterUri={data.image(movie.Id, "Primary")} skin={skin} />
        <View style={styles.scene}>
          <DisplayTitle width={1100}>{movie.Name}</DisplayTitle>
          <Text style={[text.body, { color: ENCRE.ink2 }, styles.synopsis]} numberOfLines={2}>{movie.Overview ?? ""}</Text>
          <View style={styles.line}>
            <PillButton variant="brand" icon="play" label="Reprendre" focusKey="scene:play" />
            <PillButton icon="trailer" label="Bande-annonce" focusKey="scene:trailer" />
            <RoundButton icon="bookmark" label="Ma liste" active focusKey="scene:list" />
            <RoundButton icon="heart" label="Favori" focusKey="scene:fav" />
            <KeyHint hints={HOLD} style={styles.hint} />
          </View>
        </View>
      </View>
    </SkinProvider>
  );
}

function Rows() {
  return (
    <View style={[styles.fill, styles.ground]}>
      <View style={styles.columns}>
        <View style={styles.column}>
          <Text style={[text.d1, { color: ENCRE.ink }, styles.headline]}>Lecture</Text>
          <ListRow title="Sauts et enchaînement" note="Génériques, résumés, épisode suivant." value="Par défaut" focusKey="ligne:valeur" />
          <ListRow title="Aperçus au focus" note="Restez un instant sur une carte : sa bande-annonce se lance." value="Activé" valueActive focusKey="ligne:active" />
          <ListRow title="Changer de profil" icon="users" chevron focusKey="ligne:chevron" />
          <ListRow title="Films" icon="film" checked focusKey="ligne:coche" />
          <ListRow title="Séries" icon="tv" checked={false} focusKey="ligne:vide" />
          <ListRow title="Français (Dolby Digital 5.1)" trailingIcon="check" focusKey="ligne:unique" />
          <ListRow title="Déjumeler cet appareil" icon="logout" danger note="Cette TV oubliera sa famille." focusKey="ligne:danger" />
          <ListRow title="Désactivée" icon="lock" disabled focusKey="ligne:non" />
        </View>
        <View style={styles.column}>
          <Text style={[text.d2, { color: ENCRE.ink }, styles.headline]}>Réglages</Text>
          <ListRow title="Compte" icon="user" focusKey="onglet:compte" />
          <ListRow title="Lecture" icon="play" selected focusKey="onglet:lecture" />
          <View style={styles.line}>
            <Chip label="Genres" detail="3" trailingIcon="chevronDown" focusKey="puce:genres" />
            <Chip label="Drame" selected trailingIcon="close" focusKey="puce:drame" />
            <Chip label="Saison 4" absent focusKey="puce:absente" />
          </View>
          <View style={styles.bars}>
            <ProgressBar value={0.41} />
            <ProgressBar value={0.72} height={12} />
          </View>
          <View style={styles.framed}>
            <View style={styles.image} />
            <FocusFrame radius={16} focused />
          </View>
        </View>
      </View>
    </View>
  );
}

const SKINS: [string, Skin][] = [["Marque", BRAND_SKIN], ["Neutre", NEUTRAL_SKIN], ["Graphite", GRAPHITE_SKIN]];

function Swatch({ name }: { name: string }) {
  const skin = useSkin();
  return (
    <View style={[styles.swatch, { backgroundColor: skin.bg }]}>
      <Text style={[text.d3, { color: skin.ink }]} numberOfLines={1}>{name}</Text>
      <Text style={[text.small, { color: skin.ink2 }]}>Le texte courant</Text>
      <Text style={[text.small, { color: skin.ink3 }]}>Le texte en retrait</Text>
      <Text style={[text.kicker, { color: skin.key }]}>La couleur vive</Text>
      <View style={styles.dots}>
        {[skin.bg1, skin.bg2, skin.bg3, skin.fill, skin.fill2, skin.soft, skin.key].map((color, i) => (
          <View key={i} style={[styles.dot, { backgroundColor: color }]} />
        ))}
      </View>
      <PillButton variant="brand" size="md" icon="play" label="Lire" />
    </View>
  );
}

/** Les trois peaux fixes, puis celles que donnent les vrais titres du compte. */
function Skins({ data }: { data: BenchData }) {
  const films = data.list("movies", 12).map((movie): [string, Skin] => [movie.Name, skinOfPalette(cardOf(data, movie).palette)]);
  return (
    <View style={[styles.fill, styles.skins]}>
      {[...SKINS, ...films].map(([name, skin]) => (
        <SkinProvider key={name} skin={skin}><Swatch name={name} /></SkinProvider>
      ))}
    </View>
  );
}

function Panel({ data }: { data: BenchData }) {
  return (
    <View style={styles.fill}>
      <Scene data={data} at={2} />
      <SidePanel title="Trier par" note="La grille suit aussitôt.">
        <ListRow title="Titre" trailingIcon="check" focusKey="volet:titre" />
        <ListRow title="Date d’ajout" focusKey="volet:date" />
        <ListRow title="Note" focusKey="volet:note" />
        <ListRow title="Année" focusKey="volet:annee" />
      </SidePanel>
    </View>
  );
}

function Icons() {
  const names = [...Object.keys(GLYPHS), ...Object.keys(DRAWN)] as IconName[];
  return (
    <View style={[styles.fill, styles.ground, styles.icons]}>
      {names.map((name) => (
        <View key={name} style={styles.icon}>
          <View style={styles.pair}>
            <Icon name={name} size={44} color={ENCRE.ink} />
            <Icon name={name} size={44} color={ENCRE.key} filled />
          </View>
          <Text style={styles.iconName} numberOfLines={1}>{name}</Text>
        </View>
      ))}
    </View>
  );
}

const group = "Mue · socle";

export const MUE_SCENES: BenchScene[] = [
  { id: "mue/lignes", group, label: "Lignes, pastilles, barres, cadre", focusKeys: ["ligne:active", "ligne:coche", "ligne:danger", "onglet:lecture", "puce:drame"], render: () => <Rows /> },
  { id: "mue/peaux", group, label: "Les peaux, fixes et tirées des titres", render: (data) => <Skins data={data} /> },
  { id: "mue/scene", group, label: "Une scène de film", focusKeys: ["scene:play", "scene:list"], settleMs: 1700, render: (data) => <Scene data={data} at={0} /> },
  { id: "mue/scene-affiche", group, label: "Une scène sans image large", focusKeys: ["scene:trailer"], settleMs: 1700, render: (data) => <Scene data={data} at={1} poster /> },
  { id: "mue/volet", group, label: "Le volet", focusKeys: ["volet:date"], settleMs: 1700, render: (data) => <Panel data={data} /> },
  { id: "mue/icones", group, label: "Les pictogrammes", render: () => <Icons /> },
  {
    id: "mue/etat",
    group,
    label: "Une liste vide",
    focusKeys: ["etat:accueil"],
    render: () => (
      <View style={[styles.fill, styles.ground]}>
        <StatePage title="Votre liste est vide" note="Gardez ici les films et les séries que vous voulez voir. Maintenir OK sur une carte les y ajoute.">
          <PillButton label="Explorer l’accueil" focusKey="etat:accueil" />
          <PillButton label="Chercher un titre" icon="search" focusKey="etat:chercher" />
        </StatePage>
      </View>
    ),
  },
];

const styles = StyleSheet.create({
  fill: { flex: 1 },
  ground: { backgroundColor: skinColors(BRAND_SKIN).bg },
  scene: { position: "absolute", left: 168, bottom: 150, width: 1500 },
  synopsis: { width: 900, marginTop: 24 },
  line: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 34 },
  hint: { marginLeft: 20 },
  columns: { flexDirection: "row", gap: 72, paddingHorizontal: 96, paddingTop: 84 },
  column: { flex: 1 },
  headline: { marginLeft: 26, marginBottom: 26 },
  bars: { gap: 24, marginTop: 40, width: 500 },
  framed: { width: 312, height: 176, marginTop: 50, marginLeft: 10 },
  image: { flex: 1, borderRadius: 16, backgroundColor: ENCRE.bg3 },
  skins: { flexDirection: "row", flexWrap: "wrap" },
  swatch: { width: 384, height: 360, padding: 26, gap: 8, alignItems: "flex-start" },
  dots: { flexDirection: "row", gap: 8, marginVertical: 8 },
  dot: { width: 36, height: 36, borderRadius: 10 },
  icons: { flexDirection: "row", flexWrap: "wrap", padding: 54 },
  icon: { width: 150, height: 122, alignItems: "center", gap: 8 },
  pair: { flexDirection: "row", gap: 10 },
  iconName: { ...text.small, color: ENCRE.ink3, fontSize: 18, lineHeight: 24 },
});
