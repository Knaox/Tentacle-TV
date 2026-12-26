import { memo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";

import { TentacleLogo } from "@/components/TentacleLogo";
import { Icon, type IconName } from "../icons/Icon";
import { GiantTitle } from "../text/Title";
import { Txt } from "../text/Txt";
import { useContentWidth, useKitSize } from "../theme";
import { Glass } from "./Glass";

export interface MessageProps {
  title: string;
  /** Ce qui se passe, et quoi faire : jamais un code d'erreur seul. */
  text?: string;
  /** `mascot` : la pieuvre ; `sad` : elle pleure (panne). Ou une icône, pour une petite place. Ou rien. */
  art?: "mascot" | "sad" | { icon: IconName };
  /** Les gestes, l'un sous l'autre : le premier est le principal. */
  children?: ReactNode;
  style?: StyleProp<ViewStyle>;
}

/**
 * Une page qui n'a rien à montrer : vide, en panne, introuvable. Une phrase, une explication, une sortie. Sur tablette, la
 * mascotte se met d'un côté et la phrase de l'autre.
 */
export const Message = memo(function Message({ title, text, art, children, style }: MessageProps) {
  const { pad, wide } = useKitSize();
  const width = useContentWidth();
  const beside = wide && (art === "mascot" || art === "sad");
  const picture = art === "mascot" || art === "sad"
    ? <TentacleLogo size={pad ? 300 : 190} crying={art === "sad"} />
    : art ? <Icon name={art.icon} size={44} tone="ink3" /> : null;
  const room = Math.min(beside ? width * 0.52 : width, 560);
  return (
    <View style={[st.message, beside && st.beside, style]}>
      {picture ? <View style={beside ? st.artBeside : typeof art === "string" ? st.artAbove : st.artSmall} accessible={false} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">{picture}</View> : null}
      <View style={beside ? { width: room } : null}>
        <GiantTitle size="page" lines={3} width={room}>{title}</GiantTitle>
        {text ? <Txt tone="ink2" style={st.text}>{text}</Txt> : null}
        {children ? <View style={[st.actions, { maxWidth: 460 }]}>{children}</View> : null}
      </View>
    </View>
  );
});

/** Une rangée ou une liste vide DANS une page : deux lignes, sans dessin ni bruit. */
export const EmptyLine = memo(function EmptyLine({ title, text }: { title: string; text?: string }) {
  return (
    <View style={st.line}>
      <Txt kind="strong" tone="ink2">{title}</Txt>
      {text ? <Txt kind="note" tone="ink3">{text}</Txt> : null}
    </View>
  );
});

export interface NoticeProps {
  text: string;
  icon?: IconName;
}

/** Le contenu d'un avis : une pilule de verre. Sa place, son arrivée et son départ sont à `kit/shell`, jamais sur une commande. */
export const Notice = memo(function Notice({ text, icon = "check-bold" }: NoticeProps) {
  const { pad } = useKitSize();
  return (
    <View style={[st.notice, { maxWidth: pad ? 520 : 350 }]} accessible accessibilityRole="alert" accessibilityLiveRegion="polite" accessibilityLabel={text}>
      <Glass radius={22} />
      <Icon name={icon} size={16} />
      <Txt kind="buttonSmall" lines={2} style={st.noticeText}>{text}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  message: { gap: 22 },
  beside: { flexDirection: "row-reverse", alignItems: "center", justifyContent: "space-between" },
  artAbove: { alignItems: "center", paddingVertical: 12 },
  artBeside: { alignItems: "center", justifyContent: "center", flex: 1 },
  artSmall: { alignItems: "flex-start" },
  text: { marginTop: 12 },
  actions: { marginTop: 24, gap: 10 },
  line: { gap: 3, paddingVertical: 8 },
  notice: { flexDirection: "row", alignItems: "center", gap: 9, minHeight: 44, paddingHorizontal: 18, paddingVertical: 10, alignSelf: "center" },
  noticeText: { flexShrink: 1 },
});
