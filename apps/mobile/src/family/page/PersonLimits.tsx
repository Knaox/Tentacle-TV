import { useCallback } from "react";
import { View } from "react-native";
import type { FamilyAges } from "@tentacle-tv/core/generated/FamilyAges";
import type { FamilyPersonSheet } from "@tentacle-tv/core/generated/FamilyPersonSheet";
import type { ParentalLibraryRow } from "@tentacle-tv/core/generated/ParentalLibraryRow";
import { Caption, Lines, OptionRow, Row, Txt } from "@/kit";
import type { FamilyIntent } from "../askFamily";
import { useFamilyWords } from "./familyWords";
import { useFamilyGesture } from "./useFamilyGesture";

type AgeIntent = Extract<FamilyIntent, { type: "familySetAge" }>;
type LibraryIntent = Extract<FamilyIntent, { type: "familyToggleLibrary" }>;

/** L'âge maximal, en paliers. Un réglage posé au bureau hors palier se lit, et ne s'écrase pas en silence. */
export function PersonAges({ userId, ages }: { userId: string; ages: FamilyAges }) {
  const { t } = useFamilyWords();
  const { run } = useFamilyGesture<AgeIntent>({
    show: ({ key }, cache) => cache.patch({ domain: "family", type: "familyPerson", userId }, (view) => (
      view?.ages ? { ...view, ages: { ...view.ages, rows: view.ages.rows.map((row) => ({ ...row, selected: row.key === key })) } } : view
    )),
  });
  return (
    <>
      <Caption>{t("parentalTv:age.title")}</Caption>
      <Lines>
        {ages.rows.map((row) => (
          <OptionRow
            key={row.key} on={row.selected} disabled={!row.selectable}
            title={row.names.length > 0 ? `${t(row.labelKey)}, ${row.names.join(", ")}` : t(row.labelKey, { age: row.age ?? undefined })}
            onPress={() => { if (!row.selected) void run({ domain: "family", type: "familySetAge", userId, key: row.key }); }}
          />
        ))}
      </Lines>
      {ages.ceilingKey ? <Txt kind="note" tone="ink3" style={NOTE}>{t(ages.ceilingKey, { names: ages.ceilingNames.join(", ") })}</Txt> : null}
    </>
  );
}

/** Une case par bibliothèque ; la dernière ne se décoche pas, et le moteur le dit. */
export function PersonLibraries({ userId, libraries }: { userId: string; libraries: readonly ParentalLibraryRow[] }) {
  const { t } = useFamilyWords();
  const { run } = useFamilyGesture<LibraryIntent>({
    show: ({ libraryId }, cache) => cache.patch({ domain: "family", type: "familyPerson", userId }, (view) => (
      view?.libraries ? { ...view, libraries: view.libraries.map((row) => (row.id === libraryId ? { ...row, checked: !row.checked } : row)) } : view
    )),
  });
  const toggle = useCallback((libraryId: string) => void run({ domain: "family", type: "familyToggleLibrary", userId, libraryId }), [run, userId]);
  return (
    <>
      <Caption>{t("parentalTv:libraries.title")}</Caption>
      {libraries.length === 0 ? <Txt kind="note" tone="ink3">{t("parentalTv:libraries.empty")}</Txt> : (
        <Lines>{libraries.map((row) => <OptionRow key={row.id} title={row.name} on={row.checked} onPress={() => toggle(row.id)} />)}</Lines>
      )}
    </>
  );
}

/** Ses autres droits, en lecture : ils se règlent au bureau ou sur le web. */
export function PersonSummary({ sheet }: { sheet: FamilyPersonSheet }) {
  const { t } = useFamilyWords();
  if (sheet.summary.length === 0 && !sheet.moreElsewhere) return null;
  const partly = sheet.rights.length > 0 || sheet.ages !== null || sheet.libraries !== null;
  return (
    <View>
      {sheet.summary.length > 0 ? (
        <>
          <Caption>{t(partly ? "familyRightsSummary:otherTitle" : "familyRightsSummary:title")}</Caption>
          <Lines>{sheet.summary.map((line) => <Row key={`${line.kind}:${line.key}`} title={t(`familyRightsSummary:${line.key}`, line.params)} />)}</Lines>
        </>
      ) : null}
      {sheet.moreElsewhere ? <Txt kind="note" tone="ink3" style={NOTE}>{t(partly ? "familyRightsSummary:moreHint" : "familyRightsSummary:editHint")}</Txt> : null}
    </View>
  );
}

const NOTE = { marginTop: 10, marginHorizontal: 4 };
