import { Platform, StyleSheet, TextInput } from "react-native";
import Animated from "react-native-reanimated";
import { TYPE, useSkin, type TextRole } from "@/kit";

const AnimatedInput = Animated.createAnimatedComponent(TextInput);

/**
 * Un texte dont le système offre TOUT : copier, chercher, traduire. Sur iOS, un `Text` sélectionnable n'a que « Copier » ; une zone de
 * lecture seule a le menu entier. Sur Android, le `Text` ouvre déjà la barre du système.
 */
export function SelectableText({ children, tone }: { children: string; tone: TextRole }) {
  const { styles } = useSkin();
  if (Platform.OS === "ios") {
    return (
      <AnimatedInput
        key={tone} value={children} editable={false} multiline scrollEnabled={false} dataDetectorTypes="link" accessibilityLabel={children}
        style={[TYPE.body, st.bare, styles.text[tone]]}
      />
    );
  }
  return <Animated.Text key={tone} selectable style={[TYPE.body, styles.text[tone]]}>{children}</Animated.Text>;
}

const st = StyleSheet.create({ bare: { padding: 0, margin: 0, paddingTop: 0 } });
