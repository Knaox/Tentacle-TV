import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { SHEET_CLOSE_KEY, SHEET_HEADER_GROUP } from "@tentacle-tv/tv-core";
import { BACK_BUTTON_SIZE, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { SIDE_PANEL_INNER } from "../../panel/SidePanel";
import { ArrivalArtwork } from "../../requests/ArrivalArtwork";
import type { ArrivalModel } from "../../requests/arrivalTypes";
import { useArrivalPercent } from "../../requests/useArrivalPercent";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import type { SheetHeaderModel } from "./sheetTypes";

/**
 * L'en-tête du volet : la croix Retour dans son coin — la règle de toute la
 * refonte (`controls/BackButton`) —, puis l'image de la carte — sa forme,
 * affiche ou vignette —, son titre en condensée et sa ligne de contexte, ce
 * que le voile vient de recouvrir. Menu ferme aussi.
 *
 * Un titre que le compte a demandé (`header.arrival`) : son affiche arrive
 * comme sur sa carte (`ArrivalArtwork`), et la ligne de contexte dit
 * l'avancement à la même seconde que le camembert.
 *
 * Focus (câblage) : groupe `sheet:header`, sur TOUTE la largeur du volet —
 * la croix, dans son coin, n'est au-dessus ni du cran visé ni des gestes ; le
 * groupe, si. Croix : `sheet:close`.
 */

const ART = { poster: { width: 104, height: 156 }, landscape: { width: 208, height: 117 } };
const GAP = 24;
/** Le retrait du texte du volet : la croix s'y aligne. */
const PAD = 20;
/** Ce qui reste au texte, une fois la croix et l'image posées. */
const textWidthOf = (shape: SheetHeaderModel["shape"]) => SIDE_PANEL_INNER - 2 * PAD - BACK_BUTTON_SIZE - ART[shape].width - 2 * GAP;
/** Le camembert au centre de l'affiche de l'en-tête. */
const SIGN = 44;

export const SheetHeader = memo(function SheetHeader({ header, onClose }: { header: SheetHeaderModel; onClose?: () => void }) {
  return (
    <FocusGroup focusKey={SHEET_HEADER_GROUP} style={styles.header}>
      <View style={styles.back}>
        <BackButton focusKey={SHEET_CLOSE_KEY} onPress={onClose} />
      </View>
      {header.arrival ? <Arriving header={header} arrival={header.arrival} /> : <Still header={header} />}
    </FocusGroup>
  );
});

function Texts({ header, extra }: { header: SheetHeaderModel; extra?: string | null }) {
  const skin = useSkin();
  const subtitle = [header.subtitle, extra].filter(Boolean).join(" · ");
  return (
    <View style={styles.text}>
      <DisplayTitle width={textWidthOf(header.shape)} max={62} lines={2}>{header.title}</DisplayTitle>
      {subtitle ? <Text style={[styles.subtitle, { color: skin.ink3 }]} numberOfLines={2}>{subtitle}</Text> : null}
    </View>
  );
}

function Still({ header }: { header: SheetHeaderModel }) {
  const skin = useSkin();
  return (
    <>
      <View style={[styles.art, ART[header.shape], { backgroundColor: skin.fill }]}>
        {header.imageUri ? (
          <Image source={{ uri: header.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
        ) : null}
      </View>
      <Texts header={header} />
    </>
  );
}

function Arriving({ header, arrival }: { header: SheetHeaderModel; arrival: ArrivalModel }) {
  const { t } = useTranslation();
  const art = ART[header.shape];
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return (
    <>
      <View style={[styles.art, art]}>
        <ArrivalArtwork uri={header.imageUri} width={art.width} height={art.height} arrival={arrival} percent={percent} signSize={SIGN} />
      </View>
      <Texts header={header} extra={value} />
    </>
  );
}

const styles = StyleSheet.create({
  header: { flexDirection: "row", alignItems: "center", gap: GAP, paddingHorizontal: PAD, marginBottom: 30 },
  // Dans le coin : calée en haut de l'en-tête, quelle que soit la forme de l'image.
  back: { alignSelf: "flex-start" },
  art: { borderRadius: 14, overflow: "hidden" },
  text: { flex: 1, gap: 10 },
  subtitle: { ...fonts.medium, fontSize: 24, lineHeight: 32, fontVariant: ["tabular-nums"] },
});
