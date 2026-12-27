import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { PlaybackTrickplayFrame } from "@tentacle-tv/core/generated/PlaybackTrickplayFrame";
import type { PlaybackWatchChapter } from "@tentacle-tv/core/generated/PlaybackWatchChapter";
import { Txt } from "@/kit";
import { clockText } from "../filmTime";

export const PREVIEW_WIDTH = { phone: 148, pad: 216 } as const;

/** Au-dessus du doigt : l'image du film à cet endroit, son chapitre, l'instant. Sans vignettes, l'instant seul. */
export const Preview = memo(function Preview({ frame, seconds, chapter, width }: {
  frame: PlaybackTrickplayFrame | null; seconds: number; chapter: PlaybackWatchChapter | null; width: number;
}) {
  const { t } = useTranslation("player");
  const scale = frame && frame.width > 0 ? width / frame.width : 1;
  return (
    <View style={[st.preview, { width }]}>
      {frame ? (
        <View style={[st.picture, { width, height: Math.round(frame.height * scale) }]}>
          <Image
            source={frame.url} recyclingKey={frame.url} contentFit="fill" accessible={false}
            style={{ position: "absolute", width: frame.sheetWidth * scale, height: frame.sheetHeight * scale, left: -frame.x * scale, top: -frame.y * scale }}
          />
        </View>
      ) : null}
      {chapter ? <Txt kind="cardNote" color="rgba(255, 255, 255, 0.8)" lines={1} center style={st.text}>{chapter.name ?? t("chrome.chapter", { number: chapter.rank })}</Txt> : null}
      <Txt kind="chip" num color="#ffffff" center style={st.text}>{clockText(seconds)}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  preview: { alignItems: "center", gap: 3 },
  picture: { overflow: "hidden", borderRadius: 10, borderWidth: 1.5, borderColor: "rgba(255, 255, 255, 0.5)", backgroundColor: "#000", marginBottom: 3 },
  text: { textShadowColor: "rgba(0, 0, 0, 0.9)", textShadowRadius: 5, textShadowOffset: { width: 0, height: 0 } },
});
