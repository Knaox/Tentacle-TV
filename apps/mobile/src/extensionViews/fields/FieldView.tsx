/** UN CHAMP d'une vue, avec les pièces de l'app : une saisie, un interrupteur, un curseur, des choix. */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip, Field, Lines, OptionRow, Panel, SearchField, Slider, Switch, SwitchRow, TextLink, Txt } from "@/kit";
import type { ViewField, ViewValue } from "../types";
import { CheckLine } from "./CheckLine";
import { boolOf, boundsOf, listOf, rangeOf, shownNumber, textOf } from "./values";

export interface FieldViewProps {
  field: ViewField;
  value: ViewValue;
  onChange: (value: ViewValue) => void;
  /** Le geste est fini (le doigt lève un curseur) : c'est là qu'on relit. Absent : `onChange` suffit. */
  onDone?: (value: ViewValue) => void;
  /** Le titre au-dessus dit déjà son nom. */
  bare?: boolean;
  /** Dans une ligne ou une cellule : pas de panneau à lui. */
  inline?: boolean;
}

export const FieldView = memo(function FieldView(props: FieldViewProps) {
  const { field } = props;
  switch (field.kind) {
    case "toggle": return <Toggle {...props} />;
    case "select": case "multiselect": return <Choices {...props} />;
    case "slider": case "range": return <Amount {...props} />;
    case "search": return <Searching {...props} />;
    default: return <Typing {...props} />;
  }
});

function Toggle({ field, value, onChange, onDone, bare, inline }: FieldViewProps) {
  const on = boolOf(value);
  const flip = onDone ?? onChange;
  if (bare) return <Switch on={on} onChange={flip} label={field.label} />;
  const row = <SwitchRow title={field.label} note={field.hint ?? undefined} on={on} onChange={flip} />;
  return inline ? row : <Panel>{row}</Panel>;
}

function Searching({ field, value, onChange, onDone }: FieldViewProps) {
  const { t } = useTranslation("extensionViews");
  return <SearchField value={textOf(value)} onChange={onChange} placeholder={field.placeholder ?? field.label} clearLabel={t("clear")} onEndEditing={onDone ? () => onDone(value) : undefined} />;
}

function Typing({ field, value, onChange, onDone }: FieldViewProps) {
  const { t } = useTranslation(["extensionViews", "auth"]);
  const { kind } = field;
  const help = [field.secretSet ? t("secretSet") : null, field.hint].filter(Boolean).join(" ") || undefined;
  return (
    <Field
      label={field.required ? `${field.label} *` : field.label} value={textOf(value)} onChange={onChange} placeholder={field.placeholder ?? undefined} help={help}
      multiline={kind === "textarea"} secret={kind === "secret" ? { show: t("auth:showPassword"), hide: t("auth:hidePassword") } : undefined}
      keyboardType={kind === "number" ? "decimal-pad" : kind === "url" ? "url" : "default"}
      autoCapitalize={kind === "url" || kind === "secret" ? "none" : "sentences"} autoCorrect={kind === "text" || kind === "textarea"}
      onEndEditing={onDone ? () => onDone(value) : undefined}
    />
  );
}

/** Le nom du champ, sa valeur en face. */
function Head({ field, bare, said }: { field: ViewField; bare?: boolean; said?: string }) {
  if (bare && !said) return null;
  return (
    <View style={st.head}>
      {bare ? <View style={st.grow} /> : <Txt kind="chip" tone="ink2" style={st.grow}>{field.label}</Txt>}
      {said ? <Txt kind="strong" num>{said}</Txt> : null}
    </View>
  );
}

function Amount({ field, value, onChange, onDone, bare }: FieldViewProps) {
  const { t, i18n } = useTranslation("extensionViews");
  const bounds = boundsOf(field);
  const say = (one: number) => shownNumber(one, i18n.language);
  const range = field.kind === "range";
  const [held, setHeld] = useState<[number, number] | null>(null);
  const [low, high] = held ?? (range ? rangeOf(value, bounds) : [Number(textOf(value) || bounds.min), bounds.max]);
  const write = (next: [number, number]): ViewValue => (range ? next : next[0]);
  const move = (next: [number, number]) => { setHeld(next); onChange(write(next)); };
  const done = (next: [number, number]) => { setHeld(null); (onDone ?? onChange)(write(next)); };
  return (
    <View>
      <Head field={field} bare={bare} said={range ? t("from", { low: say(low), high: say(high) }) : say(low)} />
      <Slider value={low} {...bounds} label={field.label} spoken={say(low)} onChange={(one) => move([Math.min(one, range ? high : one), high])} onDone={(one) => done([Math.min(one, range ? high : one), high])} />
      {range ? <Slider value={high} {...bounds} label={field.label} spoken={say(high)} onChange={(one) => move([low, Math.max(one, low)])} onDone={(one) => done([low, Math.max(one, low)])} style={st.second} /> : null}
      {field.hint ? <Txt kind="note" tone="ink3" style={st.hint}>{field.hint}</Txt> : null}
    </View>
  );
}

/** Peu de choix courts : des puces. Une aide, une image, ou un seul choix parmi beaucoup : des lignes. */
const FEW = 5;
const SHORT = 22;

function Choices({ field, value, onChange, onDone, bare }: FieldViewProps) {
  const { t } = useTranslation("extensionViews");
  const many = field.kind === "multiselect";
  const chosen = many ? listOf(value) : [textOf(value) || (value === null || value === "" ? field.options.find((one) => one.value === "")?.value ?? "" : "")];
  const send = onDone ?? onChange;
  const pick = useCallback((one: string) => {
    send(many ? (chosen.includes(one) ? chosen.filter((other) => other !== one) : [...chosen, one]) : one);
    // `chosen` naît à chaque rendu ; sa valeur suffit.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [many, send, chosen.join("\u0001")]);
  const helped = field.options.some(({ hint }) => hint !== null);
  const chips = !helped && field.options.every(({ label }) => label.length <= SHORT) && (many || field.options.length <= FEW);
  const free = field.options.filter(({ disabled }) => !disabled).map((one) => one.value);
  const all = free.every((one) => chosen.includes(one));
  return (
    <View>
      <Head field={field} bare={bare} />
      {chips ? (
        <View style={st.chips} accessibilityLabel={field.label}>
          {field.options.map((one) => <Chip key={one.value} on={chosen.includes(one.value)} onPress={one.disabled ? undefined : () => pick(one.value)}>{one.label}</Chip>)}
        </View>
      ) : (
        <>
          {many && free.length >= 3 ? <TextLink tone="key" onPress={() => send(all ? [] : free)}>{t("selectAllFree", { count: free.length })}</TextLink> : null}
          <Lines>
            {field.options.map((one) => (many
              ? <CheckLine key={one.value} title={one.label} note={one.hint} on={chosen.includes(one.value)} said={one.disabled ? one.hint : null} locked={one.disabled} onPress={() => pick(one.value)} />
              : <OptionRow key={one.value} title={one.label} note={one.hint ?? undefined} on={chosen.includes(one.value)} disabled={one.disabled} onPress={() => pick(one.value)} />))}
          </Lines>
        </>
      )}
      {field.hint ? <Txt kind="note" tone="ink3" style={st.hint}>{field.hint}</Txt> : null}
    </View>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 10 },
  grow: { flex: 1, minWidth: 0 },
  hint: { marginTop: 10 },
  second: { marginTop: 6 },
  chips: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
});
