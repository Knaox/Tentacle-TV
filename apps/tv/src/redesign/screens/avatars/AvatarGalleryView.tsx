import { memo, useCallback, useMemo, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { AVATAR_GALLERY_LATER_KEY, AVATAR_GALLERY_LATER_ROW, avatarRowKey, avatarRowsShown, avatarTileKey, type AvatarGalleryPhase } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusSection } from "../../focus/FocusSection";
import { Rise, RiseGroup } from "../../motion/rise";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { DUO_LEFT } from "../profiles/DuoStage";
import { NoticeLine } from "../profiles/NoticeLine";
import { PageArrival } from "../shared/PageArrival";
import { AvatarPortrait } from "./AvatarPortrait";
import { AvatarTile, type AvatarTileState } from "./AvatarTile";
import type { AvatarGalleryCharacter, AvatarGalleryViewProps } from "./avatarGalleryTypes";

export type { AvatarGalleryCharacter, AvatarGalleryModel, AvatarGalleryViewProps } from "./avatarGalleryTypes";

/**
 * La GALERIE DES AVATARS (Apple TV, Android TV) — « Votre photo » : la troupe
 * en lignes de cinq à gauche, « Plus tard » au bout de la troisième ; à droite,
 * plein cadre, le personnage que le focus désigne, son nom et son histoire. Le
 * focus sur la troisième ligne découvre dessous le reste de la troupe
 * (`avatarRowsShown`), et la page y glisse en descendant. OK prend le personnage
 * comme photo ; « Plus tard » (et Retour, décidé par l'intégration) sort sans
 * rien changer. La phrase sous le titre dit ce que devient le choix.
 *
 * Pas de barre de navigation : la page est une étape (première entrée dans un
 * profil) ou un détour des réglages.
 *
 * Clés : `avatarGallery:tile:<id>`, `avatarGallery:later` ; une section par
 * ligne, `avatarGallery:row:<n>` (tv-core `avatars/avatarGallery`).
 */
export const AvatarGalleryView = memo(function AvatarGalleryView({ model, onPick, onLater }: AvatarGalleryViewProps) {
  const { rows, entryId, phase, guestName } = model;
  const { t } = useTranslation("avatars");
  const skin = useSkin();
  const [focusedId, setFocusedId] = useState(entryId);
  // La plus basse ligne atteinte ; remonter ne referme rien.
  const [reached, setReached] = useState(0);
  const onReach = useCallback((at: number, id?: string) => {
    setReached((lowest) => Math.max(lowest, at));
    if (id) setFocusedId(id);
  }, []);
  const byId = useMemo(() => new Map(rows.flat().map((character) => [character.id, character])), [rows]);

  // Pendant l'envoi et sa confirmation, le portrait garde le personnage choisi ;
  // sinon, le dernier désigné — par défaut le premier, celui de l'entrée.
  const shownId = phase.kind === "browsing" ? focusedId : phase.id;
  const shown = (shownId ? byId.get(shownId) : undefined) ?? rows[0]?.[0] ?? null;

  const count = avatarRowsShown(reached, rows.length);
  const line = (row: AvatarGalleryCharacter[], at: number) => <Line row={row} at={at} phase={phase} onPick={onPick} onLater={onLater} onReach={onReach} />;

  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      <PageArrival>
        <AvatarPortrait character={shown} />
        <ScrollView style={styles.column} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
          <RiseGroup>
            <Rise index={0}><DisplayTitle max={116} width={COLUMN} lines={1}>{guestName ? t("guest.title", { name: guestName }) : t("yourPhoto")}</DisplayTitle></Rise>
            <Rise index={1}><NoticeLine notice={noticeOf(phase, shown, guestName, t)} idle={guestName ? t("tv.subtitleGuest") : t("tv.subtitle")} style={styles.line} /></Rise>
            {rows.slice(0, OPENED).map((row, at) => <Rise key={at} index={2 + at}>{line(row, at)}</Rise>)}
          </RiseGroup>
          {count > OPENED ? (
            <RiseGroup delayMs={0} dy={22} stepMs={36}>
              {rows.slice(OPENED, count).map((row, at) => <Rise key={at} index={at}>{line(row, OPENED + at)}</Rise>)}
            </RiseGroup>
          ) : null}
        </ScrollView>
      </PageArrival>
    </View>
  );
});

/** Une ligne de la troupe. */
const Line = memo(function Line({ row, at, phase, onPick, onLater, onReach }: {
  row: AvatarGalleryCharacter[];
  at: number;
  phase: AvatarGalleryPhase;
  onPick?: (id: string) => void;
  onLater?: () => void;
  onReach: (at: number, id?: string) => void;
}) {
  const { t } = useTranslation("avatars");
  const onTile = useCallback((id: string, focused: boolean) => {
    if (focused) onReach(at, id);
  }, [onReach, at]);
  const onLaterFocus = useCallback((focused: boolean) => {
    if (focused) onReach(at);
  }, [onReach, at]);
  return (
    <FocusSection focusKey={avatarRowKey(at)} reveal={REVEAL} style={styles.row}>
      {row.map((character) => (
        <AvatarTile
          key={character.id}
          character={character}
          focusKey={avatarTileKey(character.id)}
          label={t(`characters.${character.id}.name`)}
          state={tileState(phase, character.id)}
          onPick={onPick}
          onFocusChange={onTile}
        />
      ))}
      {at === AVATAR_GALLERY_LATER_ROW ? <PillButton label={t("tv.later")} focusKey={AVATAR_GALLERY_LATER_KEY} onPress={onLater} onFocusChange={onLaterFocus} /> : null}
    </FocusSection>
  );
});

/** Ce que l'envoi en cours fait paraître sur la tuile d'un personnage. */
function tileState(phase: AvatarGalleryPhase, id: string): AvatarTileState {
  if (phase.kind === "browsing") return phase.failedId === id ? "failed" : "idle";
  if (phase.id !== id) return "idle";
  return phase.kind === "sending" ? "sending" : "done";
}

/** Ce que devient le choix, sous le titre : l'attente, la réussite ou l'échec. */
function noticeOf(phase: AvatarGalleryPhase, character: AvatarGalleryCharacter | null, guest: string | null, t: TFunction) {
  if (phase.kind === "browsing") return phase.failedId === null ? null : { tone: "error" as const, text: t("tv.failed") };
  if (phase.kind === "sending") return { tone: "progress" as const, text: t("applying") };
  const name = character ? t(`characters.${character.id}.name`) : "";
  return { tone: "success" as const, text: guest ? t("tv.doneGuest", { name, guest }) : t("tv.done", { name }) };
}

/** Les lignes d'emblée : celles de la page posée. */
const OPENED = AVATAR_GALLERY_LATER_ROW + 1;

const COLUMN = 860;
/** La marge où une tuile focalisée grandit, son cadre compris, sans être coupée par le bord du défilement. */
const ROOM = 24;
/** Une ligne se montre entière, à 146 points des bords : les trois premières ne font rien glisser. */
const REVEAL = { mode: "nearest", margin: 146 } as const;

const styles = StyleSheet.create({
  root: { flex: 1 },
  column: { position: "absolute", left: DUO_LEFT - ROOM, top: 0, bottom: 0, width: COLUMN + 2 * ROOM },
  content: { paddingTop: 84, paddingBottom: 146, paddingHorizontal: ROOM },
  line: { marginTop: 14, marginBottom: 34 },
  row: { flexDirection: "row", alignItems: "center", gap: 22, marginBottom: 22 },
});
