/** Ce qu'on regarde, en parts du temps : genres, formats, décennies, langues, pays, écrans. Une section par réponse du moteur. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { SheetShares } from "@tentacle-tv/core/generated/SheetShares";
import { Title, Txt } from "@/kit";
import { useSay } from "@/utils/said";
import { Bars, Block } from "./parts";

export const Shares = memo(function Shares({ section: { title, note, versions, bars, foot } }: { section: SheetShares }) {
  const { say } = useSay();
  // Rien à mesurer encore : seulement depuis quand on écoute.
  if (bars.length === 0 && versions.length === 0) return <Block title={say(title)}>{foot ? <Txt tone="ink2">{say(foot)}</Txt> : null}</Block>;
  return (
    <Block title={say(title)} note={note ? say(note) : undefined}>
      {versions.length > 0 ? (
        <View style={st.versions}>
          {versions.map(({ key, label, value }) => (
            <View key={key} style={st.version} accessible accessibilityLabel={`${say(label)}, ${value}`}>
              <Title size="card">{value}</Title><Txt kind="note" tone="ink3">{say(label)}</Txt>
            </View>
          ))}
        </View>
      ) : null}
      <Bars items={bars.map(({ key, label, share, value, aside }) => ({ key, label: say(label), share, value, aside: aside ?? undefined }))} />
      {foot ? <Txt kind="note" tone="ink3" style={st.base}>{say(foot)}</Txt> : null}
    </Block>
  );
});

const st = StyleSheet.create({ versions: { flexDirection: "row", flexWrap: "wrap", gap: 28, marginBottom: 18 }, version: { gap: 0 }, base: { marginTop: 12 } });
