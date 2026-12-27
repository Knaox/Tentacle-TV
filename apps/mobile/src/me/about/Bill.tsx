import { StyleSheet, View } from "react-native";
import { Title, Txt } from "@/kit";

/** Le bas d'une affiche : les rôles en petit, les noms en condensée, d'un seul tenant. Un rôle ne quitte pas le nom qui le suit. */
export function Bill({ rows }: { rows: readonly { role: string; names: readonly string[] }[] }) {
  return (
    <View style={st.bill} accessible accessibilityLabel={rows.map(({ role, names }) => `${role} : ${names.join(", ")}`).join(". ")}>
      {rows.flatMap(({ role, names }) => names.map((name, i) => (
        <View key={`${role} ${name}`} style={st.pair}>
          {i === 0 ? <Txt kind="note" tone="ink3">{role}</Txt> : null}
          <Title size="section">{name}</Title>
        </View>
      )))}
    </View>
  );
}

const st = StyleSheet.create({
  bill: { flexDirection: "row", flexWrap: "wrap", justifyContent: "center", columnGap: 10, rowGap: 2, marginTop: 6, marginBottom: 26 },
  pair: { flexDirection: "row", alignItems: "baseline", gap: 6 },
});
