import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";

import { Txt } from "../text/Txt";
import type { TextRole } from "../theme";
import { Press } from "./Press";

export interface TextLinkProps {
  children: string;
  onPress?: () => void;
  tone?: TextRole;
  /** Ce que lit VoiceOver, quand le texte seul ne dit pas où il mène (« Tout voir : Pour vous »). */
  label?: string;
  hint?: string;
  style?: StyleProp<ViewStyle>;
}

/**
 * Un texte qui mène quelque part : « Mot de passe oublié ? », « Tout voir ». Il n'occupe que sa ligne dans la page, et 44
 * points sous le doigt : la pièce est haute, ses marges négatives la rendent à la mise en page.
 */
export const TextLink = memo(function TextLink({ children, onPress, tone = "ink3", label, hint, style }: TextLinkProps) {
  return (
    <Press role="link" label={label ?? children} hint={hint} onPress={onPress} hitSlop={SIDES} style={[st.link, style]}>
      <Txt kind="note" tone={tone}>{children}</Txt>
    </Press>
  );
});

const SIDES = { left: 10, right: 10 };
const st = StyleSheet.create({ link: { minHeight: 44, justifyContent: "center", marginVertical: -12 } });
