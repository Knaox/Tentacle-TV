import { Fragment } from "react";
import { StyleSheet, Text } from "react-native";
import Animated from "react-native-reanimated";
import { TYPE, useSkin } from "@/kit";
import { TITLE_FAMILY } from "@/kit/text/type";

/** Le bas d'une affiche : les rôles en petit, les noms en condensée, d'un seul tenant. */
export function Bill({ rows }: { rows: readonly { role: string; names: readonly string[] }[] }) {
  const { styles } = useSkin();
  return (
    <Text style={st.bill} accessibilityLabel={rows.map(({ role, names }) => `${role} : ${names.join(", ")}`).join(". ")}>
      {rows.map(({ role, names }) => (
        <Fragment key={role}>
          <Animated.Text style={[TYPE.note, styles.text.ink3]}>{role} </Animated.Text>
          {/* Un nom ne se coupe pas : ses mots sont liés. */}
          {names.map((name) => <Animated.Text key={name} style={[st.name, styles.text.ink]}>{name.replace(/ /g, "\u00a0")} </Animated.Text>)}
        </Fragment>
      ))}
    </Text>
  );
}

const st = StyleSheet.create({
  bill: { textAlign: "center", marginTop: 6, marginBottom: 26, lineHeight: 33 },
  name: { fontFamily: TITLE_FAMILY.text, fontSize: 27, lineHeight: 33 },
});
