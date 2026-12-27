import { memo, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import type { OfflineKeepTitle } from "@tentacle-tv/core/generated/OfflineKeepTitle";
import { Icon, Panel, Press, Row, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import type { Say } from "../parts/words";
import { seasonsOf } from "./keepWords";

interface Props {
  sheet: OfflineKeepSheet;
  /** Les titres laissés de côté. */
  left: ReadonlySet<string>;
  onToggle: (itemIds: readonly string[]) => void;
}

/**
 * Ce qui part d'une saison ou d'une série : combien, et de quoi en écarter. Une série se choisit par saisons, une saison par
 * épisodes. Ce qui est déjà ici se dit, et ne repart pas.
 */
export const KeepTitles = memo(function KeepTitles({ sheet, left, onToggle }: Props) {
  const { t } = useTranslation("offline");
  const [open, setOpen] = useState(false);
  const free = sheet.titles.filter((title) => !title.taken);
  const taken = sheet.titles.length - free.length;
  const count = free.filter((title) => !left.has(title.itemId)).length;
  const bySeason = sheet.scope === "series";
  const seasons = useMemo(() => (bySeason ? seasonsOf(sheet.titles, t as Say) : []), [bySeason, sheet.titles, t]);
  const name = t(bySeason ? "sheetPickSeasons" : "sheetPickEpisodes");
  return (
    <>
      <Panel style={st.panel}>
        <Row title={t("sheetEpisodes", { count })} note={taken > 0 ? t("alreadyOnDevice", { count: taken }) : undefined} value={name} onPress={() => setOpen(true)} />
      </Panel>
      <Sheet visible={open} onClose={() => setOpen(false)} label={name}>
        <SheetScroll>
          <Title size="card">{name}</Title>
          {bySeason
            ? seasons.map((season) => <Tick key={season.key} name={season.name} titles={season.titles} left={left} onToggle={onToggle} count />)
            : sheet.titles.map((title) => <Tick key={title.itemId} name={title.episode === null ? title.name : `${title.episode}. ${title.name}`} titles={[title]} left={left} onToggle={onToggle} />)}
        </SheetScroll>
      </Sheet>
    </>
  );
});

function Tick({ name, titles, left, onToggle, count }: { name: string; titles: readonly OfflineKeepTitle[]; left: ReadonlySet<string>; onToggle: Props["onToggle"]; count?: boolean }) {
  const { t } = useTranslation("offline");
  const free = titles.filter((title) => !title.taken);
  const here = titles.length - free.length;
  const on = free.length > 0 && free.every((title) => !left.has(title.itemId));
  const some = !on && free.some((title) => !left.has(title.itemId));
  const note = [count ? t("sheetEpisodes", { count: titles.length }) : null, here > 0 ? (count ? t("alreadyOnDevice", { count: here }) : t("stateOnDevice")) : null].filter(Boolean).join(", ");
  return (
    <Press
      role="checkbox" label={note ? `${name}, ${note}` : name} state={{ checked: some ? "mixed" : on }} disabled={free.length === 0} scale={0.985}
      onPress={() => onToggle(free.map((title) => title.itemId))} style={st.tick}
    >
      <View style={st.words}>
        <Txt kind="row" lines={2}>{name}</Txt>
        {note ? <Txt kind="note" tone="ink3">{note}</Txt> : null}
      </View>
      <Icon name={on || free.length === 0 ? "check_circle-fill" : some ? "minus_circle-regular" : "circle_dashed-regular"} size={24} tone={on || some ? "key" : "ink3"} />
    </Press>
  );
}

const st = StyleSheet.create({
  panel: { marginTop: 16 },
  tick: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 56, paddingVertical: 8 },
  words: { flex: 1 },
});
