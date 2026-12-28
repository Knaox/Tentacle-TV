import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import type { TitlePlay } from "@tentacle-tv/core/generated/TitlePlay";
import { Button, ButtonRow, RoundButton, ToggleButton, Txt } from "@/kit";
import { TitleGesturesRow } from "@/components/cards/sheet/TitleGesturesRow";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { lengthText, playLabel } from "@/title/titleWords";
import type { KeepOffline } from "@/title/useKeepOffline";
import type { TitleGestures } from "@/title/useTitleGestures";
import { useWatchTogetherTitle } from "@/watchTogether/entry/useWatchTogetherTitle";
import type { FicheTrailer } from "./useFicheTrailer";

export interface FicheActionsProps {
  view: LibraryFicheView;
  gestures: TitleGestures;
  keep: KeepOffline | null;
  trailer: FicheTrailer;
  /** La version choisie ; `null` : celle que Jellyfin lirait. Elle ne vaut que pour CE titre, pas pour l'épisode d'une série. */
  version: string | null;
}

/** Ce que « Lire » lance : la vue des gestes, ou en l'attendant ce que la fiche d'un film dit déjà d'elle-même. */
function playOf({ view, gestures }: Pick<FicheActionsProps, "view" | "gestures">): TitlePlay | null | undefined {
  if (gestures.view) return gestures.view.play;
  if (view.kind === "Series") return undefined;
  if (view.kind === "BoxSet" || view.kind === "Season") return null;
  const { resume, userData } = view;
  return { itemId: view.id, verb: resume ? "resume" : "play", at: resume ? userData.resumeAt : null, resume, seasonNumber: null, episodeNumber: null };
}

const useFichePlay = (props: FicheActionsProps) => {
  const { t } = useTranslation("titleMobile");
  const play = playOf(props);
  const itemId = play?.itemId;
  const version = itemId === props.view.id ? props.version : null;
  return {
    /** `undefined` : on ne sait pas encore ; `null` : rien ne se lance. */
    play,
    label: play ? playLabel(play, props.view.seasonCount, t) : t("play"),
    left: play?.resume?.remainingMinutes ? t("remaining", { time: lengthText(play.resume.remainingMinutes, t) }) : null,
    aim: useCallback(() => { if (itemId) aimPlayer({ itemId, version }); }, [itemId, version]),
    open: useCallback(() => { if (itemId) openPlayer({ itemId, version }); }, [itemId, version]),
  };
};

/** Sous l'image d'un téléphone : lire, les quatre ronds. */
export const PhoneActions = memo(function PhoneActions(props: FicheActionsProps) {
  const { gestures, keep } = props;
  const { view } = gestures;
  const { play, label, left, aim, open } = useFichePlay(props);
  return (
    <>
      {play !== null ? <Button kind="action" size="big" wide icon="play-fill" disabled={!play} onPressIn={aim} onPress={open}>{label}</Button> : null}
      {left ? <Txt kind="note" tone="ink3" center style={st.left}>{left}</Txt> : null}
      <View style={st.four}>
        <TitleGesturesRow
          states={gestures.states} known={view !== undefined}
          canList={view?.canList ?? !gestures.failed} onList={gestures.setList} onFavorite={gestures.setFavorite} onWatched={gestures.setWatched} keep={keep}
        />
      </View>
    </>
  );
});

/** Sous le résumé d'un téléphone : la bande-annonce, regarder ensemble. Aucun des deux : aucune place. */
export const PhoneMore = memo(function PhoneMore({ view, trailer }: Pick<FicheActionsProps, "view" | "trailer">) {
  const { t } = useTranslation("titleMobile");
  const together = useWatchTogetherTitle(view);
  if (!trailer.open && !together) return null;
  return (
    <ButtonRow style={st.pair}>
      {trailer.open ? <Button icon="monitor_play-regular" onPress={trailer.open}>{t("trailer")}</Button> : null}
      {together ? <Button icon="users_three-regular" busy={together.busy} label={together.label} onPress={together.run}>{t("together")}</Button> : null}
    </ButtonRow>
  );
});

/** Sur tablette, tout tient dans l'image, sur une rangée qui se replie. */
export const PadActions = memo(function PadActions(props: FicheActionsProps) {
  const { t } = useTranslation("titleMobile");
  const { view, gestures, keep, trailer } = props;
  const { play, label, left, aim, open } = useFichePlay(props);
  const together = useWatchTogetherTitle(view);
  const { states } = gestures;
  // Refusée, la réponse ne viendra pas : pas de rond qui attend pour rien.
  const listed = gestures.view?.canList ?? !gestures.failed;
  return (
    <>
      <View style={st.pad}>
        {play !== null ? <Button kind="action" icon="play-fill" disabled={!play} onPressIn={aim} onPress={open}>{label}</Button> : null}
        {trailer.open ? <Button kind="glass" icon="monitor_play-regular" onPress={trailer.open}>{t("trailer")}</Button> : null}
        {together ? <Button kind="glass" icon="users_three-regular" busy={together.busy} label={together.label} onPress={together.run}>{t("together")}</Button> : null}
        {/* D'un bloc : trop étroit, les ronds passent ensemble à la ligne, jamais un seul. */}
        <View style={st.rounds}>
          {listed ? <ToggleButton kind="glass" icon="bookmark_simple" label={t("list")} on={states.watchlist ?? null} onChange={gestures.setList} /> : null}
          {listed ? <ToggleButton kind="glass" icon="heart" label={t("favorite")} on={states.favorite ?? null} onChange={gestures.setFavorite} /> : null}
          <ToggleButton kind="glass" icon="check_circle" label={t("watched")} on={states.played ?? null} onChange={gestures.setWatched} />
          {keep ? (
            <RoundButton
              kind="glass" label={keep.label} busy={keep.state === "active"} onPress={keep.open}
              icon={keep.state === "kept" ? "check-bold" : "arrow_line_down-regular"}
            />
          ) : null}
        </View>
      </View>
      {left ? <Txt kind="note" tone="ink2" style={st.leftPad}>{left}</Txt> : null}
    </>
  );
});

const st = StyleSheet.create({
  left: { marginTop: 8 },
  four: { marginTop: 18, marginBottom: 20 },
  pair: { marginTop: 18 },
  pad: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 20 },
  rounds: { flexDirection: "row", gap: 8 },
  leftPad: { marginTop: 10 },
});
