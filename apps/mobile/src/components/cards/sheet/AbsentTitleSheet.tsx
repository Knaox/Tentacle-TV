import { memo, useState } from "react";
import { Share, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtTone } from "@tentacle-tv/core/generated/ExtTone";
import type { LibraryAbsentSheet } from "@tentacle-tv/core/generated/LibraryAbsentSheet";
import { ActionRow, Bone, Button, NamedAction, OptionRow, Tag, ToggleButton, Txt, type TagTone } from "@/kit";
import { toast } from "@/kit/shell";
import { TenStars } from "@/components/rating/TenStars";
import { SeasonPickBody } from "@/components/seasons/SeasonPickBody";
import { useOpenExtensionPage } from "@/title/useOpenExtensionPage";
import { closeTitleSheet, type AbsentTitle } from "@/title/titleSheetStore";
import { SheetHead } from "./SheetHead";
import { WhyRow } from "./WhyRow";

const TONES: Record<ExtTone, TagTone> = { neutral: "plain", info: "key", success: "ok", warning: "warn" };

/**
 * LA FEUILLE D'UN TITRE ABSENT de la bibliothèque : le demander, dans les mots de l'extension qui sait le faire ; le
 * mettre de côté pour son arrivée ; le noter. Ce que ce serveur ne sait pas faire n'y paraît pas.
 */
export const AbsentTitleSheet = memo(function AbsentTitleSheet({ ask }: { ask: AbsentTitle }) {
  const { t, i18n } = useTranslation(["titleMobile", "cards"]);
  const lang = i18n.language.slice(0, 2);
  const intent = { domain: "library", type: "absentSheet", key: ask.key, lang } as const;
  const { data: sheet, status } = useCoreQuery(intent);
  const [picking, setPicking] = useState(false);
  const openPage = useOpenExtensionPage();
  const refused = () => toast({ text: t("gestureFailed"), icon: "warning_circle-bold" });
  const patch = (change: Partial<LibraryAbsentSheet>) => (shown: LibraryAbsentSheet) => ({ ...shown, ...change });

  const request = useCoreGesture({
    ask: () => ({ domain: "extensions", type: "titleRequest", key: ask.key, lang }) as const,
    done: (outcome) => {
      if (outcome?.kind === "open") { closeTitleSheet(); openPage(outcome.href); return; }
      toast({ text: outcome?.message ?? t(outcome?.ok ? "cards:requestSent" : "cards:requestFailed"), icon: outcome?.ok ? "check-bold" : "warning_circle-bold" });
    },
    refused: () => toast({ text: t("cards:requestFailed"), icon: "warning_circle-bold" }),
  });
  const face = { key: ask.key, title: ask.title, year: ask.year ?? null, posterUrl: ask.poster ?? null, backdropUrl: null, vote: null, genres: [], runtimeMinutes: null };
  const mark = useCoreGesture({
    ask: ({ kind, on }: { kind: "watchlist" | "like"; on: boolean }) => ({ domain: "library", type: "absentMark", face, kind, on }) as const,
    show: ({ kind, on }, cache) => cache.patch(intent, patch(kind === "like" ? { favorite: on } : { watchlist: on })),
    refused,
  });
  const identity = sheet?.rating?.identity;
  const put = useCoreGesture({
    ask: (score: number) => ({ domain: "library", type: "rateItem", identity: identity!, score }) as const,
    show: (score, cache) => cache.patch(intent, (shown) => ({ ...shown, rating: shown.rating && { ...shown.rating, score } })),
    refused,
  });
  const drop = useCoreGesture({
    ask: () => ({ domain: "library", type: "deleteRating", identity: identity! }) as const,
    show: (_: null, cache) => cache.patch(intent, (shown) => ({ ...shown, rating: shown.rating && { ...shown.rating, score: null } })),
    refused,
  });

  if (picking) return <SeasonPickBody titleKey={ask.key} name={ask.title} onDone={closeTitleSheet} />;
  const offer = sheet?.request;
  const onRequest = () => {
    if (sheet?.picksSeasons) setPicking(true);
    else if (offer?.mode === "open" && offer.href) { closeTitleSheet(); openPage(offer.href); }
    else void request.run(null);
  };
  const note = [ask.year, t(ask.key.startsWith("tv:") ? "series" : "movie")].filter(Boolean).join(", ");
  const marks = [
    { kind: "watchlist", icon: "bookmark_simple", name: t("absentList"), on: sheet?.watchlist },
    { kind: "like", icon: "heart", name: t("absentFavorite"), on: sheet?.favorite },
  ] as const;
  const known = marks.filter(({ on }) => typeof on === "boolean");
  return (
    <>
      <SheetHead title={ask.title} note={ask.note ?? note} poster={ask.poster}>
        {sheet?.badge ? <View style={st.badge}><Tag tone={TONES[sheet.badge.tone]}>{sheet.badge.label}</Tag></View> : null}
      </SheetHead>
      {ask.why ? <WhyRow>{ask.why}</WhyRow> : null}
      {sheet?.overview ? <Txt tone="ink2" lines={4} style={st.story}>{sheet.overview}</Txt> : null}
      {/* Pas encore su : sa place, sans dire « Demander » d'un titre peut-être déjà demandé. */}
      {offer ? <Button kind="action" icon="plus-bold" wide busy={request.pending} onPress={onRequest}>{offer.label}</Button> : status === "loading" ? <Bone height={50} radius={25} /> : null}
      {known.length > 0 ? (
        <View style={st.marks}>
          <ActionRow>
            {known.map(({ kind, icon, name, on }) => (
              <NamedAction key={kind} name={name}>
                <ToggleButton size={54} icon={icon} label={name} on={on === true} onChange={(next) => void mark.run({ kind, on: next })} />
              </NamedAction>
            ))}
          </ActionRow>
        </View>
      ) : null}
      {sheet?.rating ? (
        <View style={st.rate}>
          <Txt kind="strong">{t("yourRating")}</Txt>
          <TenStars score={sheet.rating.score} onRate={(score) => void (score === null ? drop.run(null) : put.run(score))} />
        </View>
      ) : null}
      {sheet ? <OptionRow title={t("share")} icon="share_network-regular" onPress={() => void Share.share({ message: `${ask.title}\n${sheet.shareUrl}` }).catch(() => undefined)} /> : null}
      {ask.onDismiss ? <OptionRow title={t("dismiss")} icon="prohibit-regular" onPress={() => { closeTitleSheet(); ask.onDismiss!(); }} /> : null}
    </>
  );
});

const st = StyleSheet.create({
  badge: { flexDirection: "row" },
  story: { marginBottom: 16 },
  marks: { marginTop: 18, paddingHorizontal: 34 },
  rate: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", minHeight: 44, marginTop: 14, marginBottom: 6 },
});
