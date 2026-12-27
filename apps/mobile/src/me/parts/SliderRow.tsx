import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Slider, Txt } from "@/kit";
import { NoPull } from "@/kit/navigation";

interface SliderRowProps {
  title: string;
  note?: string;
  value: number;
  min: number;
  max: number;
  step: number;
  /** La valeur, dite : « 110 % ». */
  say: (value: number) => string;
  /** Les deux bouts : « Haut », « Bas ». */
  ends?: readonly [string, string];
  /** Le doigt est levé : c'est là qu'on écrit. */
  onDone: (value: number) => void;
}

/** Une ligne à curseur : le nombre suit le doigt, le réglage s'écrit quand il se lève. */
export function SliderRow({ title, note, value, min, max, step, say, ends, onDone }: SliderRowProps) {
  const [live, setLive] = useState(value);
  useEffect(() => setLive(value), [value]);
  return (
    <View style={st.row}>
      <View style={st.head}>
        <Txt kind="row" style={st.grow}>{title}</Txt>
        <Txt kind="meta" tone="ink3" num>{say(live)}</Txt>
      </View>
      {note ? <Txt kind="note" tone="ink3">{note}</Txt> : null}
      <NoPull><Slider value={value} min={min} max={max} step={step} label={title} spoken={say(live)} onChange={setLive} onDone={onDone} /></NoPull>
      {ends ? <View style={st.ends}>{ends.map((end) => <Txt key={end} kind="note" tone="ink3">{end}</Txt>)}</View> : null}
    </View>
  );
}

const st = StyleSheet.create({
  row: { paddingTop: 14, paddingBottom: 8, gap: 2 },
  head: { flexDirection: "row", gap: 12 },
  grow: { flex: 1 },
  ends: { flexDirection: "row", justifyContent: "space-between", marginTop: -6, marginBottom: 6 },
});
