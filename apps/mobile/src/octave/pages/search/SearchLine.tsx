/** Octave mobile — une ligne de la recherche : une image ou une icône, un nom, ce qui le précise, et un geste au bout. */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Icon, Press, Txt, type IconName } from "@/kit";

interface SearchLineProps {
  title: string;
  note?: string | null;
  icon?: IconName;
  art?: ReactNode;
  label?: string;
  faded?: boolean;
  onPress?: () => void;
  /** Le geste du bout : oublier, compléter la recherche. */
  side?: { icon: IconName; label: string; onPress: () => void };
}

export const SearchLine = memo(function SearchLine({ title, note, icon, art, label, faded, onPress, side }: SearchLineProps) {
  return (
    <View style={st.line}>
      <Press label={label ?? [title, note].filter(Boolean).join(", ")} disabled={!onPress} pales={false} scale={0.985} onPress={onPress} style={st.open}>
        {art ?? (icon ? <View style={st.icon}><Icon name={icon} size={19} tone="ink3" /></View> : null)}
        <View style={st.words}>
          <Txt kind="row" tone={faded ? "ink2" : "ink"} lines={1}>{title}</Txt>
          {note ? <Txt kind="cardNote" tone="ink3" lines={1}>{note}</Txt> : null}
        </View>
      </Press>
      {side ? <Press label={side.label} onPress={side.onPress} scale={0.9} style={st.side}><Icon name={side.icon} size={16} tone="ink3" /></Press> : null}
    </View>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center" },
  open: { flex: 1, minHeight: 56, flexDirection: "row", alignItems: "center", gap: 13 },
  icon: { width: 24, alignItems: "center" },
  words: { flex: 1, minWidth: 0, gap: 2 },
  side: { width: 44, height: 44, marginRight: -12, alignItems: "center", justifyContent: "center" },
});
