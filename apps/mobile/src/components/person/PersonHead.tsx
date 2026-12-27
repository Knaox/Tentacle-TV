/** Une personne : son portrait, son nom en géant, sa vie en quelques lignes, et le cœur qui la suit. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreGesture, useCoreQuery, useDayTexts } from "@tentacle-tv/api-client";
import type { LibraryCalendarDate } from "@tentacle-tv/core/generated/LibraryCalendarDate";
import type { LibraryPersonView } from "@tentacle-tv/core/generated/LibraryPersonView";
import { Button, Face, GiantTitle, Txt, useContentWidth, useKitSize } from "@/kit";
import { toast } from "@/kit/shell";
import { useCounts } from "@/hooks/useCounts";

const two = (value: number) => String(value).padStart(2, "0");
const dayOf = (date: LibraryCalendarDate) => `${String(date.year).padStart(4, "0")}-${two(date.month)}-${two(date.day)}`;
/** Les métiers dits sous le nom : au-delà, ce n'est plus une phrase. */
const ROLES = 3;

export const PersonHead = memo(function PersonHead({ person }: { person: LibraryPersonView }) {
  const { t } = useTranslation("media");
  const { counted } = useCounts();
  const { pad } = useKitSize();
  const width = useContentWidth();
  const { life } = person.profile;
  const { born, died } = life;
  const dates = useDayTexts([...(born ? [{ day: dayOf(born), style: "dayLong" as const }] : []), ...(died ? [{ day: dayOf(died), style: "dayLong" as const }] : [])]);
  const birth = born ? dates[0] : undefined;
  const death = died ? dates[born ? 1 : 0] : undefined;
  const age = life.age !== null ? t("personAge", { count: life.age }) : null;
  const roles = person.facets.roles.filter((one) => one.role !== "Other").slice(0, ROLES).map((one) => t(`role${one.role}` as "roleActor"));
  const lines = [
    // « Interprétation, réalisation » : une phrase, pas une suite de titres.
    roles.map((role, i) => (i === 0 ? role : role.toLocaleLowerCase())).join(", "),
    birth || life.birthPlace ? `${t("personBorn")} : ${[birth, life.birthPlace, died ? null : age].filter(Boolean).join(", ")}` : "",
    death ? `${t("personDied")} : ${[death, age].filter(Boolean).join(", ")}` : "",
    person.total > 0 ? t("personInLibrary", counted(person.total)) : "",
  ].filter(Boolean);
  const face = pad ? 148 : 104;
  const beside = pad ? width - face - 34 : width;
  return (
    <View style={pad ? st.beside : null}>
      <Face picture={person.imageUrl} name={person.name} size={face} origin={`person:${person.id}`} style={pad ? null : st.face} />
      <View style={pad ? { width: beside } : null}>
        <GiantTitle size="film" lines={3} max={96} width={beside}>{person.name}</GiantTitle>
        <View style={st.life}>{lines.map((line) => <Txt key={line} tone="ink2" num>{line}</Txt>)}</View>
        <Follow name={person.name} tmdbId={person.tmdbId} />
      </View>
    </View>
  );
});

/** Suivre une personne nourrit les recommandations : absent là où il n'y en a pas. */
function Follow({ name, tmdbId }: { name: string; tmdbId: string | null }) {
  const { t } = useTranslation(["media", "common", "library"]);
  const here = useCoreFeature("discovery.forYou");
  const intent = { domain: "discovery", type: "personLiked", name } as const;
  const liked = useCoreQuery(here && name ? intent : null);
  const id = liked.data ?? null;
  const tmdb = Number(tmdbId);
  const known = Number.isInteger(tmdb) && tmdb > 0 ? tmdb : null;
  const refused = () => toast({ text: t("common:contentErrorTitle"), icon: "warning_circle-regular" });
  const like = useCoreGesture({
    ask: () => ({ domain: "discovery", type: "likePerson", name, ...(known !== null ? { personId: known } : {}) }) as const,
    show: (_, cache) => { if (known !== null) cache.patch(intent, () => known); },
    refused,
  });
  const unlike = useCoreGesture({
    ask: (personId: number) => ({ domain: "discovery", type: "unlikePerson", personId }) as const,
    show: (_, cache) => cache.patch(intent, () => null),
    refused,
  });
  if (!here || liked.status !== "ready") return null;
  const on = id !== null;
  return (
    <Button
      kind={on ? "plain" : "action"} icon={on ? "heart-fill" : "heart-regular"} style={st.follow} busy={like.pending || unlike.pending}
      label={t(on ? "media:unlikeActor" : "media:likeActor", { name })} onPress={() => void (id !== null ? unlike.run(id) : like.run(undefined))}
    >
      {t(on ? "library:followed" : "library:follow")}
    </Button>
  );
}

const st = StyleSheet.create({
  beside: { flexDirection: "row", alignItems: "center", gap: 34 },
  face: { marginBottom: 18 },
  life: { marginTop: 16, gap: 2 },
  follow: { alignSelf: "flex-start", marginTop: 20 },
});
