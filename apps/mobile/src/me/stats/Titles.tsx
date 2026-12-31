/** Les titres et les visages qu'on a le plus regardés. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { SheetPerson } from "@tentacle-tv/core/generated/SheetPerson";
import type { SheetTitle } from "@tentacle-tv/core/generated/SheetTitle";
import type { SheetTitles } from "@tentacle-tv/core/generated/SheetTitles";
import { PersonCard, PosterCard, Rail, Txt, useKitSize } from "@/kit";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useSay } from "@/utils/said";
import { useTitleOpener } from "./useTitleOpener";
import { Block } from "./parts";

/** Une rangée d'affiches. Un titre que la bibliothèque n'a pas : la feuille dit ce qu'on peut en faire. */
export const TitleRow = memo(function TitleRow({ titles }: { titles: readonly SheetTitle[] }) {
  const { sayAll } = useSay();
  const { pad } = useKitSize();
  const { open, hold } = useTitleOpener();
  const render = useCallback(({ key, id, name, poster, note }: SheetTitle) => {
    const ask = () => openTitleSheet({ key, title: name, poster });
    return <PosterCard title={name} note={sayAll(note, ", ")} picture={poster} origin={id ? `media:${id}` : undefined} onPress={id ? () => open(id) : ask} onLongPress={id ? () => hold(id, name, poster) : ask} />;
  }, [sayAll, open, hold]);
  return <Rail items={titles} keyOf={(title) => title.key} render={render} itemWidth={pad ? 150 : 122} />;
});

export function Titles({ section: { title, note, titles } }: { section: SheetTitles }) {
  const { say } = useSay();
  return <Block title={say(title)} note={say(note)}><TitleRow titles={titles} /></Block>;
}

export function People({ actors, directors }: { actors: readonly SheetPerson[]; directors: readonly SheetPerson[] }) {
  const { t } = useTranslation("stats");
  if (actors.length + directors.length === 0) return null;
  return (
    <Block title={t("peopleTitle")} note={t("peopleHint")}>
      <View style={st.people}>
        {actors.length > 0 ? <PeopleRow title={t("actorsTitle")} people={actors} /> : null}
        {directors.length > 0 ? <PeopleRow title={t("directorsTitle")} people={directors} /> : null}
      </View>
    </Block>
  );
}

function PeopleRow({ title, people }: { title: string; people: readonly SheetPerson[] }) {
  const { say } = useSay();
  const router = useRouter();
  const { pad } = useKitSize();
  const render = useCallback(({ name, note, portrait }: SheetPerson) => (
    <PersonCard name={name} note={say(note)} picture={portrait} onPress={() => router.push({ pathname: "/search", params: { q: name } })} />
  ), [say, router]);
  return (
    <View style={st.row}>
      <Txt kind="caption" tone="ink3">{title}</Txt>
      <Rail items={people} keyOf={(person) => person.key} render={render} itemWidth={pad ? 112 : 92} />
    </View>
  );
}

const st = StyleSheet.create({ people: { gap: 20 }, row: { gap: 8 } });
