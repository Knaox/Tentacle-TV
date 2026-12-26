import { memo, useCallback, useState } from "react";
import { type NativeSyntheticEvent, type StyleProp, type TextLayoutEventData, type ViewStyle, View } from "react-native";
import { useTranslation } from "react-i18next";
import { TextLink, Txt } from "@/kit";

/** Le résumé : quelques lignes, et la suite d'un geste — seulement s'il y en a une. */
export const Overview = memo(function Overview({ text, lines, style }: { text: string; lines: number; style?: StyleProp<ViewStyle> }) {
  const { t } = useTranslation("titleMobile");
  const [open, setOpen] = useState(false);
  const [cut, setCut] = useState(false);
  const measure = useCallback((event: NativeSyntheticEvent<TextLayoutEventData>) => {
    if (open) return;
    const shown = event.nativeEvent.lines;
    // Autant de lignes que permis, et moins de lettres que le texte n'en a : il en manque.
    setCut(shown.length >= lines && shown.reduce((total, line) => total + line.text.trimEnd().length, 0) < text.trimEnd().length - lines);
  }, [open, lines, text]);
  return (
    <View style={style}>
      <Txt kind="lead" tone="ink2" lines={open ? undefined : lines} onTextLayout={measure}>{text}</Txt>
      {cut || open ? <TextLink onPress={() => setOpen(!open)} label={open ? t("readLess") : t("readMore")}>{open ? t("readLess") : t("readMore")}</TextLink> : null}
    </View>
  );
});
