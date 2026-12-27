/** Un réglage à plusieurs choix : sa ligne dit la valeur, la feuille les montre tous. Choisir ferme. */
import { useCallback, useState } from "react";
import { StyleSheet } from "react-native";
import { OptionRow, Row, Title, Txt, type IconName } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

export interface SheetChoice<K extends string> {
  key: K;
  label: string;
  note?: string;
  icon?: IconName;
}

interface ChoiceRowProps<K extends string> {
  title: string;
  note?: string;
  options: readonly SheetChoice<K>[];
  value: K | null;
  onChange: (key: K) => void;
  /** Sous le titre de la feuille : ce qu'on choisit. */
  lead?: string;
  disabled?: boolean;
}

export function ChoiceRow<K extends string>({ title, note, options, value, onChange, lead, disabled }: ChoiceRowProps<K>) {
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);
  return (
    <>
      <Row title={title} note={note} value={options.find((one) => one.key === value)?.label} disabled={disabled} onPress={() => setOpen(true)} />
      <Sheet visible={open} onClose={close} label={title}>
        <SheetScroll>
          <Title size="card" style={st.title}>{title}</Title>
          {lead ? <Txt kind="note" tone="ink2" style={st.lead}>{lead}</Txt> : null}
          {options.map((one) => (
            <OptionRow key={one.key} title={one.label} note={one.note} icon={one.icon} on={one.key === value} onPress={() => { onChange(one.key); close(); }} />
          ))}
        </SheetScroll>
      </Sheet>
    </>
  );
}

const st = StyleSheet.create({ title: { marginBottom: 8 }, lead: { marginBottom: 8 } });
