import { forwardRef, memo, useCallback, useState, type ReactNode } from "react";
import { StyleSheet, TextInput, View, type StyleProp, type TextInputProps, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { Icon } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { TYPE } from "../text/type";
import { useSettledColor, useSkin } from "../theme";
import { Glass } from "./Glass";
import { glassInks } from "./glassInks";
import { Press } from "./Press";

const AnimatedInput = Animated.createAnimatedComponent(TextInput);

type Native = Omit<TextInputProps, "style" | "value" | "onChange" | "onChangeText" | "placeholder" | "secureTextEntry" | "multiline">;

export interface FieldProps extends Native {
  /** Toujours visible au-dessus : un texte grisé dans le champ ne remplace pas son nom. */
  label: string;
  value: string;
  onChange: (text: string) => void;
  placeholder?: string;
  /** Une aide sous le champ. */
  help?: string;
  /** Ce qui ne va pas, et quoi faire : remplace l'aide, et se dit à voix haute. */
  error?: string | null;
  /** Un mot de passe : caché, avec un œil pour le voir. Les deux noms du bouton. */
  secret?: { show: string; hide: string };
  multiline?: boolean;
  after?: ReactNode;
}

/** Un champ : son nom, sa boîte de 54 points, son aide ou son erreur. */
export const Field = memo(forwardRef<TextInput, FieldProps>(function Field(
  { label, value, onChange, placeholder, help, error, secret, multiline, after, onFocus, onBlur, ...native }, ref,
) {
  const { styles, mode } = useSkin();
  const grey = useSettledColor("ink3");
  const caret = useSettledColor("key");
  const [focused, setFocused] = useState(false);
  const [shown, setShown] = useState(false);
  const focus = useCallback((event: Parameters<NonNullable<Native["onFocus"]>>[0]) => { setFocused(true); onFocus?.(event); }, [onFocus]);
  const blur = useCallback((event: Parameters<NonNullable<Native["onBlur"]>>[0]) => { setFocused(false); onBlur?.(event); }, [onBlur]);
  const edge = error ? (mode === "light" ? styles.edge.bad : st.wrong) : focused ? styles.edge.key : styles.edge.line;
  return (
    <View style={st.field}>
      <Txt kind="chip" tone="ink2">{label}</Txt>
      <View style={[st.inside, multiline && st.tall]}>
        {/* Le fond est un frère du champ, pas son parent : son liseré se remonte (`key`), le champ garde le clavier. */}
        <Animated.View key={error ? "wrong" : String(focused)} style={[st.box, (focused || !!error) && st.thick, styles.fill.fill, edge]} />
        <AnimatedInput
          {...native}
          ref={ref as never}
          value={value}
          onChangeText={onChange}
          placeholder={placeholder}
          placeholderTextColor={grey}
          selectionColor={caret}
          secureTextEntry={!!secret && !shown}
          multiline={multiline}
          onFocus={focus}
          onBlur={blur}
          accessibilityLabel={label}
          accessibilityHint={error ?? help}
          maxFontSizeMultiplier={1.2}
          style={[TYPE.field, st.input, multiline && st.area, styles.text.ink]}
        />
        {secret ? (
          <Press label={shown ? secret.hide : secret.show} onPress={() => setShown((was) => !was)} style={st.eye}>
            <Icon name={shown ? "eye_slash-regular" : "eye-regular"} size={20} tone="ink3" />
          </Press>
        ) : after}
      </View>
      {error || help ? (
        <View accessibilityLiveRegion={error ? "polite" : "none"} accessibilityRole={error ? "alert" : undefined}>
          <Txt kind="note" tone={error ? "bad" : "ink3"}>{error ?? help}</Txt>
        </View>
      ) : null}
    </View>
  );
}));

export interface SearchFieldProps extends Native {
  value: string;
  onChange: (text: string) => void;
  placeholder: string;
  /** Le nom de la croix qui vide le champ. */
  clearLabel: string;
  style?: StyleProp<ViewStyle>;
}

/** Le champ de recherche : une pilule de verre, une loupe, une croix quand il y a à vider. */
export const SearchField = memo(forwardRef<TextInput, SearchFieldProps>(function SearchField(
  { value, onChange, placeholder, clearLabel, style, ...native }, ref,
) {
  const { styles, mode } = useSkin();
  const { quiet } = glassInks(mode);
  const grey = useSettledColor(quiet);
  const caret = useSettledColor("key");
  return (
    <View style={[st.search, style]}>
      <Glass radius={28} />
      <Icon name="magnifying_glass-regular" size={20} tone={quiet} />
      <AnimatedInput
        {...native}
        ref={ref as never}
        value={value}
        onChangeText={onChange}
        placeholder={placeholder}
        placeholderTextColor={grey}
        selectionColor={caret}
        accessibilityLabel={placeholder}
        returnKeyType="search"
        autoCorrect={false}
        maxFontSizeMultiplier={1.2}
        style={[TYPE.field, st.searchInput, styles.text.ink]}
      />
      {value ? <Press label={clearLabel} onPress={() => onChange("")} style={st.clear}><Icon name="x-bold" size={15} tone={quiet} /></Press> : null}
    </View>
  );
}));

const HEIGHT = 54;

const st = StyleSheet.create({
  field: { gap: 7 },
  box: { ...StyleSheet.absoluteFillObject, borderRadius: 16, borderWidth: 1 },
  thick: { borderWidth: 2 },
  wrong: { borderColor: "#f0645c" },
  inside: { height: HEIGHT, flexDirection: "row", alignItems: "center" },
  tall: { height: 130 },
  input: { flex: 1, height: "100%", paddingHorizontal: 18, paddingVertical: 0 },
  area: { paddingVertical: 14, textAlignVertical: "top" },
  eye: { width: 48, height: HEIGHT, alignItems: "center", justifyContent: "center" },
  search: { flexDirection: "row", alignItems: "center", gap: 12, height: 56, paddingLeft: 20, paddingRight: 6 },
  searchInput: { flex: 1, height: "100%", fontSize: 18, paddingVertical: 0 },
  clear: { width: 44, height: 44, alignItems: "center", justifyContent: "center" },
});
