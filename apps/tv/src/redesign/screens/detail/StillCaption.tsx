import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/** La hauteur exacte de l'artefact, interlignes fractionnaires compris : la rangée suivante ne glisse pas d'un point. */
const CAPTION = { short: 73, whole: 149.2 } as const;

/** Sous une vignette 16:9 : son titre, ce qu'on en sait, et deux lignes de résumé (artefact « Mue TV », `.wide`). */
export const StillCaption = memo(function StillCaption({ title, detail, overview }: { title: string; detail?: string; overview?: string }) {
  const { ink, ink2, ink3 } = useSkin();
  return (
    <View style={[styles.caption, { height: overview === undefined ? CAPTION.short : CAPTION.whole }]}>
      <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{title}</Text>
      {detail ? <Text style={[styles.detail, { color: ink3 }]} numberOfLines={1}>{detail}</Text> : null}
      {overview ? <Text style={[styles.overview, { color: ink2 }]} numberOfLines={2}>{overview}</Text> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  // Dans l'artefact, 20 ; iOS pose le texte un demi-point plus bas.
  caption: { marginTop: 19.4 },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: 38 },
  detail: { ...fonts.text[500], fontSize: 24, lineHeight: 34, fontVariant: ["tabular-nums"] },
  overview: { ...fonts.text[500], fontSize: 24, lineHeight: 34, marginTop: 8 },
});
