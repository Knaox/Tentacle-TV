import { memo, useCallback, useDeferredValue, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { ActorBubble } from "@tentacle-tv/core/generated/ActorBubble";
import { Icon, PersonCard, Rail, SearchField, Section, Txt, useSkin, type FromPicture } from "@/kit";
import { useSettled } from "./useSettled";

interface Turn {
  actor: ActorBubble;
  on: boolean;
}

/**
 * « Vos acteurs » : ceux qu'on aime, puis des visages connus, ou ce que trouve la recherche. Un appui aime ou n'aime plus ;
 * chaque goût fait naître une rangée « Avec … » plus haut dans la page.
 */
export const LikedActors = memo(function LikedActors() {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const query = useSettled(typed.trim(), 300);
  const panel = useCoreQuery({ domain: "discovery", type: "recoActorsPanel", query });
  const turn = useCoreGesture({
    ask: ({ actor, on }: Turn) => (on
      ? { domain: "discovery", type: "likePerson", name: actor.name, personId: actor.personId }
      : { domain: "discovery", type: "unlikePerson", personId: actor.personId }),
    done: (_data, { on }) => { if (on) setTyped(""); },
  });
  const { run } = turn;
  const data = useDeferredValue(panel.data);
  const people = data ? [...(data.searching ? [] : data.liked.map((actor) => ({ actor, on: true }))), ...data.shown.map((actor) => ({ actor, on: false }))] : [];
  const render = useCallback(({ actor, on }: Turn) => <Actor actor={actor} on={on} onTurn={run} />, [run]);
  if (panel.status === "refused" && !typed) return null;
  return (
    <Section title={t("reco:actorsTitle")} note={t("reco:actorsHint")}>
      <SearchField value={typed} onChange={setTyped} placeholder={t("reco:actorsSearchPlaceholder")} clearLabel={t("homeMobile:clear")} autoCorrect={false} autoCapitalize="words" style={st.field} />
      {people.length > 0
        ? <Rail items={people} keyOf={keyOf} render={render} gap={14} />
        : data?.searching ? <Txt kind="note" tone="ink3">{t("reco:actorsNoResult")}</Txt> : null}
    </Section>
  );
});

const keyOf = ({ actor }: Turn) => String(actor.personId);

const Actor = memo(function Actor({ actor, on, onTurn }: Turn & { onTurn: (turn: Turn) => unknown }) {
  const { t } = useTranslation();
  const { styles } = useSkin();
  const press = useCallback((_from: FromPicture) => void onTurn({ actor, on: !on }), [actor, on, onTurn]);
  return (
    <View>
      <PersonCard name={actor.name} note={on ? undefined : actor.knownFor ?? undefined} picture={actor.profileUrl} onPress={press} hint={t(on ? "reco:actorsRemove" : "reco:actorsLike", { name: actor.name })} />
      {on ? <Animated.View pointerEvents="none" style={[st.heart, styles.fill.key]}><Icon name="heart-fill" size={13} tone="onKey" /></Animated.View> : null}
    </View>
  );
});

const st = StyleSheet.create({
  field: { marginBottom: 18 },
  heart: { position: "absolute", right: 2, top: 2, width: 28, height: 28, borderRadius: 14, alignItems: "center", justifyContent: "center" },
});
