import { memo, useCallback, useEffect, useState } from "react";
import { Share, StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Bone, Button, OptionRow, Txt } from "@/kit";
import { TenStars } from "@/components/rating/TenStars";
import { useWords } from "@/components/collection/useWords";
import { SeasonPickBody } from "@/components/seasons/SeasonPickBody";
import { SeasonGapsRow } from "@/components/seasons/SeasonGapsRow";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { closeTitleSheet, type LibraryTitle } from "@/title/titleSheetStore";
import { useKeepOffline } from "@/title/useKeepOffline";
import { useTitleGestures } from "@/title/useTitleGestures";
import { useWatchTogetherTitle } from "@/watchTogether/entry/useWatchTogetherTitle";
import { DeleteConfirm } from "./DeleteConfirm";
import { SheetHead } from "./SheetHead";
import { TitleGesturesRow } from "./TitleGesturesRow";
import { WhyRow } from "./WhyRow";

/** Ce qui se note : la place des étoiles se garde tant que le moteur n'a pas dit si ce titre a une note. */
const RATED = new Set(["Movie", "Series", "Episode"]);

/**
 * La hauteur de la dernière feuille remplie. Le moteur tarde (un réseau lent) : la suivante part à cette taille et se remplit sur
 * place. Partie courte, elle montait une deuxième fois quand ses lignes arrivaient.
 */
let usual = 590;
const remember = (event: LayoutChangeEvent) => { usual = Math.round(event.nativeEvent.layout.height); };
/** La place de ce qui n'est pas encore là : « Regarder ensemble », « Partager ». */
const COMING = ["62%", "44%", "52%"] as const;

/**
 * LA FEUILLE D'UN TITRE de la bibliothèque : lire ou reprendre, les quatre gestes ronds, la note, puis ce qui mène
 * ailleurs. Une ligne n'existe que si elle mène quelque part ; les ronds et les étoiles gardent leur place pendant la
 * demande, la feuille ne saute pas.
 */
export const LibraryTitleSheet = memo(function LibraryTitleSheet({ ask, onPoster }: { ask: LibraryTitle; onPoster?: (found: { name: string; poster: string }) => void }) {
  const { t } = useTranslation("titleMobile");
  const router = useRouter();
  const words = useWords();
  const [deleting, setDeleting] = useState(false);
  /** La série dont on choisit les saisons manquantes (« tv:1399 »). */
  const [picking, setPicking] = useState<string | null>(null);
  const { view, states, failed, reload, setList, setFavorite, setWatched, rate } = useTitleGestures(ask.id);
  const lent = ask.poster ? null : view?.posterUrl;
  useEffect(() => { if (lent) onPoster?.({ name: ask.id, poster: lent }); }, [lent, ask.id, onPoster]);
  const keep = useKeepOffline(view ?? null);
  const together = useWatchTogetherTitle(view ?? null);
  const offline = useOfflineMode();

  const leave = useCallback((go: () => void) => { closeTitleSheet(); go(); }, []);
  const openTitle = (id: string) => leave(() => (ask.open ? ask.open(id) : router.push(`/media/${id}`)));
  const playTitle = (itemId: string, fromStart?: boolean) => leave(() => {
    if (ask.play && !fromStart) ask.play(itemId);
    else openPlayer(fromStart ? { itemId, startSeconds: 0 } : itemId);
  });

  if (deleting && view) {
    return <DeleteConfirm view={view} onCancel={() => setDeleting(false)} onDeleted={() => { closeTitleSheet(); ask.onDeleted?.(); }} />;
  }
  if (picking) return <SeasonPickBody titleKey={picking} name={ask.title} seriesId={ask.id} onDone={closeTitleSheet} />;
  const play = view?.play ?? null;
  // Hors ligne, il n'y a pas de page à partager.
  const shareUrl = offline ? null : view?.shareUrl;
  return (
    <View style={view || failed ? null : { minHeight: usual }} onLayout={view ? remember : undefined}>
      <SheetHead title={ask.title} note={ask.note ?? (view ? view.note.map(words).join(", ") : " ")} poster={ask.poster ?? view?.posterUrl} />
      {ask.why ? <WhyRow>{ask.why}</WhyRow> : null}
      {failed ? (
        <View style={st.failed}>
          <Txt tone="ink2">{t("loadFailed")}</Txt>
          <Button size="small" onPress={() => void reload()}>{t("retry")}</Button>
        </View>
      ) : null}
      {!view || play ? (
        <Button
          kind="action" icon="play-fill" wide disabled={!play}
          onPressIn={play ? () => aimPlayer(play.itemId) : undefined} onPress={play ? () => playTitle(play.itemId) : undefined}
        >
          {play ? words(play.label) : t("play")}
        </Button>
      ) : null}
      {failed ? null : <View style={st.gestures}>
        <TitleGesturesRow
          states={states} known={view !== undefined}
          canList={view?.canList} onList={setList} onFavorite={setFavorite} onWatched={setWatched} keep={keep} beforeKeep={closeTitleSheet}
        />
      </View>}
      {(!view && !failed) || (view?.rating && RATED.has(view.kind)) ? (
        <View style={st.rate}>
          <Txt kind="strong">{t("yourRating")}</Txt>
          {view ? <TenStars score={view.rating?.score ?? null} onRate={rate} /> : <Bone width={150} height={22} radius={11} rank={1} />}
        </View>
      ) : null}
      {play?.verb === "resume" ? <OptionRow title={t("restart")} icon="arrow_counter_clockwise-regular" onPress={() => playTitle(play.itemId, true)} /> : null}
      {ask.onFiche ? null : <OptionRow title={t("openTitle")} icon="info-regular" onPress={() => openTitle(ask.id)} />}
      {view || failed ? null : COMING.map((width, rank) => <View key={width} style={st.coming}><Bone width={width} height={14} radius={7} rank={rank} /></View>)}
      {view?.kind === "Episode" && view.seriesId ? <OptionRow title={t("openSeries")} icon="television-regular" onPress={() => openTitle(view.seriesId!)} /> : null}
      {view?.kind === "Series" ? <SeasonGapsRow view={view} onPick={setPicking} /> : null}
      {together ? <OptionRow title={together.label} icon="users_three-regular" disabled={together.busy} onPress={() => leave(together.run)} /> : null}
      {shareUrl ? <OptionRow title={t("share")} icon="share_network-regular" onPress={() => void Share.share({ message: `${ask.title}\n${shareUrl}` }).catch(() => undefined)} /> : null}
      {ask.onDismiss ? <OptionRow title={t("dismiss")} icon="prohibit-regular" onPress={() => leave(ask.onDismiss!)} /> : null}
      {view?.canDelete ? <OptionRow title={t("delete")} icon="trash-regular" danger onPress={() => setDeleting(true)} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  gestures: { marginTop: 18 },
  coming: { height: 54, justifyContent: "center" },
  rate: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", minHeight: 44, marginTop: 14, marginBottom: 6 },
  failed: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 12, marginBottom: 14 },
});
