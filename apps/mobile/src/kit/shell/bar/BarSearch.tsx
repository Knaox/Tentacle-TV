/** La loupe : un rond, ou le champ de recherche de l'app quand on y est. */
import { memo, useEffect, useRef } from "react";
import { StyleSheet, TextInput, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon } from "../../icons/Icon";
import { Press } from "../../components/Press";
import { glassInks } from "../../components/glassTint";
import { TYPE } from "../../text/type";
import { useSettledColor, useSkin } from "../../theme";
import { TIME } from "../../motion";
import { BAR } from "../barGeometry";
import { setShell, useShell } from "../shellStore";

// Animé pour l'encre de la peau : un champ ordinaire ne lit pas un style animé, le texte tapé restait noir.
const AnimatedInput = Animated.createAnimatedComponent(TextInput);

interface BarSearchProps {
  open: boolean;
  onOpen: () => void;
  label: string;
  /** Ce qu'on peut chercher : « Titre, acteur, genre ». */
  hint: string;
  /** On est sur une recherche qui a son propre champ : la loupe est allumée. */
  on?: boolean;
}

export const BarSearch = memo(function BarSearch({ open, onOpen, label, hint, on = false }: BarSearchProps) {
  const { styles, mode } = useSkin();
  const grey = useSettledColor(glassInks(mode).quiet);
  const caret = useSettledColor("key");
  const { t } = useTranslation("search");
  const query = useShell((s) => s.query);
  const input = useRef<TextInput>(null);
  // Le clavier monte quand le champ a fini de s'étirer : les deux ensemble se gênent.
  useEffect(() => {
    if (!open || query) return undefined;
    const timer = setTimeout(() => input.current?.focus(), 260);
    return () => clearTimeout(timer);
    // À l'ouverture seulement : effacer le texte ne reprend pas le clavier de lui-même.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  if (!open) {
    return (
      <Press role="search" label={label} state={{ selected: on }} onPress={onOpen} scale={0.92} style={st.round}>
        <Icon name={on ? "magnifying_glass-fill" : "magnifying_glass-regular"} size={22} tone={on ? glassInks(mode).lit : "ink"} />
      </Press>
    );
  }
  return (
    <View style={st.field}>
      <View style={st.lead}><Icon name="magnifying_glass-regular" size={22} tone="ink2" /></View>
      {/* L'entrée est sur l'enveloppe : le champ peut déjà recevoir des lettres pendant qu'elle se joue. */}
      <Animated.View entering={FadeIn.duration(TIME.tab).delay(80)} style={st.words}>
        <AnimatedInput
          ref={input}
          value={query}
          onChangeText={(text) => setShell({ query: text })}
          placeholder={hint}
          placeholderTextColor={grey}
          selectionColor={caret}
          keyboardAppearance={mode}
          accessibilityLabel={label}
          returnKeyType="search"
          autoCapitalize="none"
          autoCorrect={false}
          maxFontSizeMultiplier={1.2}
          style={[TYPE.field, st.input, styles.text.ink]}
        />
      </Animated.View>
      {query ? (
        <Animated.View entering={FadeIn.duration(TIME.press)} exiting={FadeOut.duration(120)}>
          <Press label={t("clear")} onPress={() => { setShell({ query: "" }); input.current?.focus(); }} style={st.clear}>
            <Icon name="x-bold" size={16} tone={glassInks(mode).quiet} />
          </Press>
        </Animated.View>
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  round: { width: BAR.height, height: BAR.height, alignItems: "center", justifyContent: "center" },
  field: { flex: 1, flexDirection: "row", alignItems: "center", overflow: "hidden", borderRadius: BAR.height / 2 },
  lead: { width: 54, alignItems: "center" },
  words: { flex: 1 },
  input: { flex: 1, height: BAR.height, padding: 0, lineHeight: undefined },
  clear: { width: 52, height: BAR.height, alignItems: "center", justifyContent: "center" },
});
