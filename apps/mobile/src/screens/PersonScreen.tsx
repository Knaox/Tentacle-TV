/**
 * UNE PERSONNE : qui elle est, sa filmographie dans la bibliothèque racontée dans l'ordre, sa biographie, et ce que les
 * extensions connaissent d'autre. `role` : le crédit par lequel on arrive ; il présélectionne le filtre.
 */
import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { PAD_BACK_ROOM, PageBack } from "@/components/catalog/PageBack";
import { WallScroll } from "@/components/catalog/WallScroll";
import { PageTrouble } from "@/components/catalog/WallStates";
import { PersonHead } from "@/components/person/PersonHead";
import { PersonStory } from "@/components/person/PersonStory";
import { PersonTimeline } from "@/components/person/PersonTimeline";
import { BeyondSections } from "@/components/search/Beyond";
import { useBeyondPerson } from "@/components/search/useBeyond";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { Bone, Chip, EmptyLine, Gutter, SkinProvider, useKitSize, useLook } from "@/kit";
import { AfterOpen, useScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { Refresh } from "./lists/WatchlistScreen";
import { useCounts } from "@/hooks/useCounts";

const NONE: never[] = [];

export function PersonScreen({ personId, role: arrived }: { personId: string; role: string | null }) {
  const { t } = useTranslation("media");
  const { written } = useCounts();
  const insets = useShellInsets();
  const { pad } = useKitSize();
  const scroll = useScreenScroll();
  const asked = useCoreQuery({ domain: "library", type: "personView", personId });
  const person = asked.data;
  const [kind, setKind] = useState<"Movie" | "Series" | null>(null);
  const [role, setRole] = useState<string | null | undefined>(undefined);
  const facets = person?.facets;
  // Le crédit d'où l'on vient ne filtre que s'il départage quelque chose.
  const guessed = facets && facets.roles.length > 1 && facets.roles.some((one) => one.role === arrived) ? arrived : null;
  const chosen = role === undefined ? guessed : role;
  const titles = useMemo(() => (person ? person.timeline.map((rank) => person.titles[rank]) : NONE)
    .filter((one) => (kind === null || one.card.kind === kind) && (chosen === null || one.role === chosen)), [person, kind, chosen]);
  const library = useMemo(() => (person?.titles ?? NONE).map(({ card }) => ({ name: card.name, ...(card.year !== null ? { year: card.year } : {}) })), [person]);
  const who = useMemo(() => (person ? { name: person.name, tmdbId: person.tmdbId, ...(arrived ? { role: arrived } : {}) } : null), [person, arrived]);
  const beyond = useBeyondPerson(who, library);

  // La page prend les couleurs de son film le mieux noté, à défaut de son premier.
  const pictures = [person?.backdropUrl, person?.titles.find((one) => one.card.imageUrl)?.card.imageUrl].filter((url): url is string => Boolean(url));
  const face = useLook({ id: pictures.length > 0 ? `person:${personId}` : "", pictures });
  const pull = usePullToRefresh(asked.reload);
  const kinds = facets && facets.movies > 0 && facets.series > 0;
  const roles = facets && facets.roles.length > 1 ? facets.roles : NONE;

  return (
    <SkinProvider face={face}>
      <WallScroll scroll={scroll} refreshControl={<Refresh pull={pull} top={insets.top} />}>
        <Gutter style={pad ? st.back : undefined}>
          {person ? <PersonHead person={person} /> : asked.status === "refused" ? <PageTrouble onRetry={() => void asked.reload()} /> : <Waiting />}
          {kinds || roles.length > 0 ? (
            <View style={st.filters}>
              {kinds ? (
                <>
                  <Chip on={kind === "Movie"} onPress={() => setKind(kind === "Movie" ? null : "Movie")}>{`${t("personFilterMovies")} ${written(facets.movies)}`}</Chip>
                  <Chip on={kind === "Series"} onPress={() => setKind(kind === "Series" ? null : "Series")}>{`${t("personFilterSeries")} ${written(facets.series)}`}</Chip>
                </>
              ) : null}
              {roles.map((one) => (
                <Chip key={one.role} on={chosen === one.role} onPress={() => setRole(chosen === one.role ? null : one.role)}>{`${t(`role${one.role}` as "roleActor")} ${written(one.count)}`}</Chip>
              ))}
            </View>
          ) : null}
          {person && person.titles.length === 0 ? <View style={st.none}><EmptyLine title={t("personLibraryEmpty")} /></View> : null}
          {person && person.titles.length > 0 && titles.length === 0 ? <View style={st.none}><EmptyLine title={t("personFilterEmpty")} /></View> : null}
          {titles.length > 0 ? <View style={st.above} /> : null}
        </Gutter>
        {titles.length > 0 ? <PersonTimeline titles={titles} scrollY={scroll.scrollY} /> : null}
        {person ? (
          <AfterOpen height={240}>
            <Gutter>
              <PersonStory profile={person.profile} />
              <BeyondSections beyond={beyond} grid />
            </Gutter>
          </AfterOpen>
        ) : null}
      </WallScroll>
      <PageBack always title={person?.name ?? ""} face={face} />
    </SkinProvider>
  );
}

function Waiting() {
  const { pad } = useKitSize();
  const face = pad ? 148 : 104;
  return (
    <>
      <Bone width={face} height={face} radius={face / 2} style={st.bone} />
      <Bone width="82%" height={76} radius={16} rank={1} style={st.bone} />
      <Bone width="60%" height={18} radius={9} rank={2} style={st.bone} />
      {[0, 1].map((i) => <Bone key={i} width={104} height={156} rank={3 + i} style={st.bone} />)}
    </>
  );
}

const st = StyleSheet.create({
  back: { paddingTop: PAD_BACK_ROOM },
  filters: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 26 },
  none: { marginTop: 26 },
  above: { height: 34 },
  bone: { marginBottom: 18 },
});
