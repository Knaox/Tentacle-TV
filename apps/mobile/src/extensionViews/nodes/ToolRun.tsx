/** Une rangée d'outils : le choix en entier, une ligne de puces qui glisse (recherche, choix repliés, filtres), les états. */
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Icon, Press, SearchField, Segmented, Title, Txt, reach, useGutters, useSkin, type IconName } from "@/kit";
import { Menu, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { iconOf } from "../act/looks";
import { useViewScope, useWanted } from "../act/ViewScope";
import { FieldView } from "../fields/FieldView";
import { boolOf, textOf } from "../fields/values";
import { ScopedSheet } from "../sheets/ScopedSheet";
import type { NodeOf, ViewValue } from "../types";
import { planTools, type FilterChipSpec, type SearchFieldOf, type Tool } from "./plan";

export const ToolRun = memo(function ToolRun({ tools }: { tools: readonly Tool[] }) {
  const { main, folded, pills, search, chips } = useMemo(() => planTools(tools), [tools]);
  const strip = folded.length + chips.length > 0;
  const [searching, setSearching] = useState(false);
  const open = searching || (search !== null && textOf(search.value) !== "");
  return (
    <View style={st.run}>
      {main ? <MainChoice node={main} /> : null}
      {search && (!strip || open) ? <LiveSearch field={search} autoFocus={searching} /> : null}
      {strip ? (
        <Strip>
          {search && !open ? <OpenChip icon="magnifying_glass-regular" label={search.label} bare onPress={() => setSearching(true)} /> : null}
          {folded.map((node) => <FoldedChoice key={node.param} node={node} />)}
          {chips.map((chip) => <FilterChip key={chip.key} chip={chip} />)}
          <ClearChip chips={chips} />
        </Strip>
      ) : null}
      {pills.map((node) => <Pills key={node.param} node={node} />)}
    </View>
  );
});

/** Une ligne de puces qui glisse d'un bord à l'autre de l'écran. */
export function Strip({ children }: { children: React.ReactNode }) {
  const { left, right } = useGutters();
  return (
    <ScrollView
      horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled"
      style={[st.strip, { marginLeft: -left, marginRight: -right }]} contentContainerStyle={{ gap: 8, paddingLeft: left, paddingRight: right }}
    >
      {children}
    </ScrollView>
  );
}

function useChoice(node: NodeOf<"tabs">): [string, (value: string) => void] {
  const { restate } = useViewScope();
  const value = useWanted(node.param, node.selected) || node.selected || node.tabs[0]?.value || "";
  return [value, useCallback((next: string) => restate({ [node.param]: next }), [restate, node.param])];
}

const FEW = 4;
const LETTERS = 34;

function MainChoice({ node }: { node: NodeOf<"tabs"> }) {
  const [value, choose] = useChoice(node);
  const { tabs } = node;
  // Trop de mots pour une ligne partagée : des puces qui glissent, aucun libellé coupé.
  if (tabs.length > FEW || tabs.reduce((sum, { label }) => sum + label.length, 0) > LETTERS) return <Pills node={node} />;
  return <Segmented options={tabs.map((tab) => ({ key: tab.value, label: tab.label }))} value={value} onChange={choose} />;
}

/** Les états d'une liste, leur compte à côté. */
function Pills({ node }: { node: NodeOf<"tabs"> }) {
  const [value, choose] = useChoice(node);
  return (
    <Strip>
      {node.tabs.map((tab) => (
        <OpenChip key={tab.value} label={tab.label} count={tab.badge?.label} icon={iconOf(tab.icon)} on={tab.value === value} onPress={() => { if (tab.value !== value) choose(tab.value); }} />
      ))}
    </Strip>
  );
}

function FoldedChoice({ node }: { node: NodeOf<"tabs"> }) {
  const [value, choose] = useChoice(node);
  const { t } = useTranslation("extensionViews");
  const shown = node.tabs.find((tab) => tab.value === value) ?? node.tabs[0];
  const lines = node.tabs.map((tab) => ({ value: tab.value, title: tab.label, icon: iconOf(tab.icon) }));
  return <ChoiceChip label={shown?.label ?? ""} name={t("choose")} on={value !== node.tabs[0]?.value} value={value} lines={lines} onChoose={choose} />;
}

interface ChoiceChipProps {
  label: string;
  /** Ce que le menu demande, pour VoiceOver. */
  name: string;
  on: boolean;
  value: string;
  lines: readonly { value: string; title: string; icon?: IconName; note?: string; disabled?: boolean }[];
  onChoose: (value: string) => void;
}

/** Un choix parmi quelques-uns : le menu sort de sa puce et y retourne. */
function ChoiceChip({ label, name, on, value, lines, onChoose }: ChoiceChipProps) {
  const anchor = useRef<View>(null);
  const [open, setOpen] = useState(false);
  return (
    <>
      <View ref={anchor} collapsable={false} style={st.anchor}><OpenChip label={label} opens on={on} onPress={() => setOpen(true)} /></View>
      <Menu
        anchor={anchor} visible={open} onClose={() => setOpen(false)} label={name}
        items={lines.map((line) => ({ key: line.value || "none", icon: line.icon, title: line.title, note: line.note, disabled: line.disabled, on: line.value === value, onPress: () => { if (line.value !== value) onChoose(line.value); } }))}
      />
    </>
  );
}

interface OpenChipProps {
  label: string;
  /** L'icône seule : le mot se dit à VoiceOver. */
  bare?: boolean;
  icon?: IconName;
  count?: string;
  on?: boolean;
  /** Elle s'ouvre sur un choix. */
  opens?: boolean;
  onPress: () => void;
}

/** La puce du kit, avec ce qu'il lui faut ici : un compte, un chevron. */
export const OpenChip = memo(function OpenChip({ label, bare, icon, count, on = false, opens, onPress }: OpenChipProps) {
  const { styles } = useSkin();
  const ink = on ? "bg" : "ink2";
  return (
    <Press role={opens || bare ? "button" : "tab"} state={{ selected: on }} label={[label, count].filter(Boolean).join(", ")} hitSlop={reach(36)} onPress={() => { haptic("select"); onPress(); }}>
      <Animated.View key={String(on)} style={[st.chip, bare && st.bare, on ? styles.fill.ink : styles.fill.fill]}>
        {icon ? <Icon name={icon} size={bare ? 17 : 15} tone={ink} /> : null}
        {bare ? null : <Txt kind="chip" tone={ink} lines={1}>{label}</Txt>}
        {count ? <Txt kind="chip" tone={on ? "bg" : "ink3"} num>{count}</Txt> : null}
        {opens ? <Icon name="caret_down-bold" size={11} tone={ink} /> : null}
      </Animated.View>
    </Press>
  );
});

function FilterChip({ chip }: { chip: FilterChipSpec }) {
  const { restate } = useViewScope();
  const [open, setOpen] = useState(false);
  const { title, summary, posed, fields } = chip;
  const [only] = fields;
  // Un seul oui ou non : la puce EST l'interrupteur.
  if (fields.length === 1 && only.kind === "toggle") return <OpenChip label={title} on={boolOf(only.value)} onPress={() => restate({}, { [only.key]: !boolOf(only.value) })} />;
  const picked = fields.length === 1 && only.kind === "select";
  const label = summary && (posed || picked && title === only.label) ? summary : title;
  // Un seul choix, appliqué tout de suite : un menu. Des images, une aide longue ou plusieurs champs : une feuille.
  if (picked && chip.live && !only.hint && only.options.every(({ image }) => image === null)) {
    const lines = only.options.map((one) => ({ value: one.value, title: one.label, note: one.hint ?? undefined, disabled: one.disabled }));
    return <ChoiceChip label={label} name={title} on={posed} value={textOf(only.value)} lines={lines} onChoose={(next) => restate({}, { [only.key]: next })} />;
  }
  return (
    <>
      <OpenChip label={label} on={posed} opens onPress={() => setOpen(true)} />
      <ScopedSheet visible={open} onClose={() => setOpen(false)} label={title}><FilterSheet chip={chip} close={() => setOpen(false)} open={open} /></ScopedSheet>
    </>
  );
}

/** Les champs d'une puce. Chaque choix relit la vue derrière ; sinon c'est le bouton qui applique. */
function FilterSheet({ chip, open, close }: { chip: FilterChipSpec; open: boolean; close: () => void }) {
  const { restate } = useViewScope();
  const { t, i18n } = useTranslation("extensionViews");
  const [edited, setEdited] = useState<Record<string, ViewValue>>({});
  useEffect(() => { if (open) setEdited({}); }, [open]);
  const { title, fields, live, count } = chip;
  const put = (key: string, value: ViewValue) => setEdited((was) => ({ ...was, [key]: value }));
  const settle = (key: string, value: ViewValue) => { put(key, value); if (live) restate({}, { [key]: value }); };
  const apply = () => { if (!live && Object.keys(edited).length > 0) restate({}, edited); close(); };
  const counted = live && count !== null;
  return (
    <SheetScroll contentContainerStyle={st.sheet}>
      <Title size="card" lines={2} style={st.title}>{title}</Title>
      {fields.map((field) => (
        <FieldView
          key={field.key} field={field} value={field.key in edited ? edited[field.key] : field.value} bare={fields.length === 1}
          onChange={(value) => put(field.key, value)} onDone={(value) => settle(field.key, value)}
        />
      ))}
      <Button kind="action" wide onPress={apply} style={st.apply}>
        {counted ? t("results", { count, n: count.toLocaleString(i18n.language) }) : t(live ? "done" : "apply")}
      </Button>
    </SheetScroll>
  );
}

/** « Effacer » : seulement quand un filtre est posé. Les vider rend à la vue ses valeurs de repos. */
function ClearChip({ chips }: { chips: readonly FilterChipSpec[] }) {
  const { restate } = useViewScope();
  const { t } = useTranslation("extensionViews");
  if (!chips.some(({ posed }) => posed)) return null;
  return <OpenChip icon="x-bold" label={t("clear")} onPress={() => restate(Object.fromEntries(chips.flatMap(({ fields }) => fields.map(({ key }) => [key, ""]))))} />;
}

/** Une recherche qui relit la vue pendant qu'on tape. Ce qu'on tape n'attend jamais la réponse. */
export function LiveSearch({ field, autoFocus }: { field: SearchFieldOf; autoFocus?: boolean }) {
  const { restate } = useViewScope();
  const { t } = useTranslation("extensionViews");
  const served = textOf(field.value);
  const [text, setText] = useState(served);
  const sent = useRef(served);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  // La vue revient avec une autre recherche que la nôtre (« Effacer », un autre onglet) : elle l'emporte.
  useEffect(() => { if (served !== sent.current) { sent.current = served; setText(served); } }, [served]);
  useEffect(() => () => clearTimeout(timer.current), []);
  const change = (next: string) => {
    setText(next);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => { sent.current = next.trim(); restate({ [field.key]: next.trim() }); }, field.debounceMs ?? 250);
  };
  return <SearchField value={text} onChange={change} autoFocus={autoFocus} placeholder={field.placeholder ?? field.label} clearLabel={t("clear")} style={st.search} />;
}

const st = StyleSheet.create({
  run: { gap: 12 },
  strip: { flexGrow: 0 },
  anchor: { flexShrink: 0 },
  chip: { flexDirection: "row", flexShrink: 0, alignItems: "center", gap: 7, height: 36, paddingHorizontal: 15, borderRadius: 18 },
  bare: { width: 44, paddingHorizontal: 0, justifyContent: "center" },
  sheet: { paddingBottom: 30 },
  title: { marginBottom: 18 },
  apply: { marginTop: 26 },
  search: { height: 50 },
});
