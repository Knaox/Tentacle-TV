import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Svg, { ClipPath, Defs, Image as SvgImage, Rect } from "react-native-svg";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { Icon } from "../../icons/Icon";
import { SIDE_PANEL_INNER } from "../../panel/SidePanel";
import { ArrivalArtwork } from "../../requests/ArrivalArtwork";
import type { ArrivalModel } from "../../requests/arrivalTypes";
import { useArrivalPercent } from "../../requests/useArrivalPercent";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import type { SheetHeaderModel } from "./sheetTypes";

/**
 * L'en-tête du volet (artefact « Mue TV », `panneau`) : l'affiche, le titre en
 * condensée et sa ligne (« 2019 · 8 min »). Rien à y focaliser : Retour ferme.
 *
 * Un titre que le compte a demandé (`header.arrival`) : son affiche arrive
 * comme sur sa carte (`ArrivalArtwork`), et la ligne dit l'avancement à la même
 * seconde que le camembert.
 */

/** L'affiche : l'intégration demande son image à cette taille. */
export const SHEET_POSTER = { width: 104, height: 156, radius: 14 } as const;
const GAP = 26;
const PAD = 20;
const TEXT_WIDTH = SIDE_PANEL_INNER - 2 * PAD - SHEET_POSTER.width - GAP;
/** Le camembert au centre de l'affiche. */
const SIGN = 42;

export const SheetHeader = memo(function SheetHeader({ header }: { header: SheetHeaderModel }) {
  return header.arrival ? <Arriving header={header} arrival={header.arrival} /> : <Still header={header} />;
});

function Texts({ header, extra }: { header: SheetHeaderModel; extra?: string | null }) {
  const { ink3 } = useSkin();
  const subtitle = [header.subtitle, extra].filter(Boolean).join(" · ");
  return (
    <View style={styles.text}>
      <DisplayTitle width={TEXT_WIDTH} max={62} lines={2}>{header.title}</DisplayTitle>
      {subtitle ? <Text style={[styles.subtitle, { color: ink3 }]} numberOfLines={2}>{subtitle}</Text> : null}
    </View>
  );
}

/** L'affiche, ses coins compris, en UN dessin : rognée par une vue, elle demanderait au rendu une surface de
 *  plus, et le verre derrière elle n'a pas de couleur à peindre dans ses coins (`CornerCover`). */
function Poster({ uri }: { uri: string }) {
  const { width, height, radius } = SHEET_POSTER;
  return (
    <Svg width={width} height={height}>
      <Defs>
        <ClipPath id="poster"><Rect width={width} height={height} rx={radius} /></ClipPath>
      </Defs>
      <SvgImage href={{ uri }} width={width} height={height} preserveAspectRatio="xMidYMid slice" clipPath="url(#poster)" />
    </Svg>
  );
}

function Still({ header }: { header: SheetHeaderModel }) {
  const { fill, ink3 } = useSkin();
  return (
    <View style={styles.header}>
      {header.imageUri ? <Poster uri={header.imageUri} /> : <View style={[styles.art, styles.bare, { backgroundColor: fill }]}><Icon name="film" size={40} color={ink3} /></View>}
      <Texts header={header} />
    </View>
  );
}

function Arriving({ header, arrival }: { header: SheetHeaderModel; arrival: ArrivalModel }) {
  const { t } = useTranslation();
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return (
    <View style={styles.header}>
      <View style={[styles.art, styles.clip]}>
        <ArrivalArtwork uri={header.imageUri} width={SHEET_POSTER.width} height={SHEET_POSTER.height} arrival={arrival} percent={percent} signSize={SIGN} />
      </View>
      <Texts header={header} extra={value} />
    </View>
  );
}

const styles = StyleSheet.create({
  header: { flexDirection: "row", alignItems: "center", gap: GAP, paddingHorizontal: PAD, marginBottom: 26 },
  art: { width: SHEET_POSTER.width, height: SHEET_POSTER.height, borderRadius: SHEET_POSTER.radius, borderCurve: "circular" },
  clip: { overflow: "hidden" },
  bare: { alignItems: "center", justifyContent: "center" },
  // iOS pose un texte un point plus bas que l'artefact, à position égale.
  text: { flex: 1, top: -1 },
  subtitle: { ...fonts.text[500], fontSize: 24, lineHeight: 34, marginTop: 8 },
});
