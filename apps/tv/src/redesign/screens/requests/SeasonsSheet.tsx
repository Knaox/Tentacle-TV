import { memo } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { SEASONS_ALL_KEY, seasonFocusKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon, type IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import { SidePanel } from "../../panel/SidePanel";
import { ArrivalSign } from "../../requests/ArrivalSign";
import type { ArrivalModel, ArrivalState } from "../../requests/arrivalTypes";
import { useArrivalPercent } from "../../requests/useArrivalPercent";
import type { SkinColors } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts, text } from "../../theme/tokens";

/**
 * La feuille des SAISONS d'une série à demander : le volet de droite
 * (`SidePanel`), une ligne par saison. Celles qui se demandent encore se
 * cochent (`ListRow`, le nombre d'épisodes dessous) — en tête, dès deux, « Toutes les saisons manquantes » (`all`), qui
 * les coche toutes ; les autres disent où elles en sont (« Disponible »,
 * « Demandée ») et ne prennent pas le focus — celles de la demande du compte,
 * son camembert et son avancement à l'instant (`status.arrival`). En bas,
 * « Demander N saisons » au dégradé de la marque dès qu'une saison est cochée
 * — avant, « Fermer », en verre —, et dessous le RACCOURCI, lisible de loin
 * (`shortcut` : la touche Lecture/Pause, « demander »).
 *
 * Vue pure. Clés de focus (tv-core `titles/seasonsSheet`) : `sheet:season:all`,
 * `sheet:season:<numéro>`, puis `sheet:apply` (groupe `sheet:footer`).
 */

export type SeasonStatusTone = "pending" | "ready" | "neutral";

export interface SeasonRowModel {
  number: number;
  /** « Saison 1 », « Épisodes spéciaux ». */
  label: string;
  /** « 10 épisodes ». */
  detail?: string;
  /** Pas à cocher : où elle en est — et, saison de la demande du compte, son arrivée. */
  status?: { label: string; tone: SeasonStatusTone; arrival?: ArrivalModel };
  selected: boolean;
}

export interface SeasonsSheetModel {
  /** Le nom de la série. */
  title: string;
  /** « Toutes les saisons manquantes », dès deux saisons à cocher ; cochée quand elles le sont toutes. */
  all?: { label: string; detail?: string; selected: boolean };
  /** « Lecture/Pause : demander », tant qu'une saison se demande. */
  shortcut?: string;
  /** « Cochez les saisons à demander. » */
  subtitle: string;
  /** `null` : elles se lisent encore. */
  seasons: SeasonRowModel[] | null;
  /** À la place des saisons : leur lecture, un échec, ou rien à demander. */
  message?: string;
  /** La pilule du pied : « Demander 2 saisons » dès qu'une saison est cochée,
   *  sinon « Fermer » — jamais un bouton qui ne ferait rien. */
  submit: { label: string; kind: "request" | "close" };
}

/** Au-delà, la liste défile dans sa hauteur : le pied du volet ne bouge pas. */
const VISIBLE_ROWS = 6;
const LIST_HEIGHT = 624;
const ROW_HEIGHT = 84;
const ROW_GAP = 4;

/** Le signe d'une saison qui ne se coche pas, et sa couleur : jamais la couleur seule. */
const STATUS_ICON: Record<SeasonStatusTone, IconName> = { pending: "clock", ready: "check", neutral: "lock" };

function statusColor(tone: SeasonStatusTone, skin: SkinColors): string {
  if (tone === "pending") return skin.key;
  return tone === "ready" ? colors.successFg : skin.ink3;
}

function arrivalColor(state: ArrivalState, skin: SkinColors): string {
  if (state === "blocked") return colors.warningFg;
  if (state === "arrived") return colors.successFg;
  return state === "arriving" ? skin.ink : skin.key;
}

/** Une saison de la demande du compte : son camembert, son mot, son avancement à l'instant. */
function ArrivingRow({ row, arrival, label }: { row: SeasonRowModel; arrival: ArrivalModel; label: string }) {
  const { t } = useTranslation();
  const skin = useSkin();
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return (
    <View style={styles.settled}>
      <ArrivalSign state={arrival.state} percent={percent} size={28} disc={false} />
      <Text style={[styles.settledLabel, { color: skin.ink2 }]} numberOfLines={1}>{row.label}</Text>
      <Text style={[styles.settledStatus, styles.tabular, { color: arrivalColor(arrival.state, skin) }]}>{value ? `${label} · ${value}` : label}</Text>
    </View>
  );
}

/** Une saison qui ne se coche pas : son nom, et où elle en est. */
function SettledRow({ row }: { row: SeasonRowModel }) {
  const skin = useSkin();
  if (row.status?.arrival) return <ArrivingRow row={row} arrival={row.status.arrival} label={row.status.label} />;
  const tone = row.status?.tone ?? "neutral";
  const color = statusColor(tone, skin);
  return (
    <View style={styles.settled}>
      <Icon name={STATUS_ICON[tone]} size={28} color={color} />
      <Text style={[styles.settledLabel, { color: skin.ink3 }]} numberOfLines={1}>{row.label}</Text>
      {row.status ? <Text style={[styles.settledStatus, { color }]}>{row.status.label}</Text> : null}
    </View>
  );
}

/** Le raccourci, au pied du volet : la touche Lecture/Pause dessinée, et ce qu'elle fait. */
function ShortcutHint({ label }: { label: string }) {
  const { ink, ink2, fill2 } = useSkin();
  return (
    <View style={styles.hint}>
      <View style={[styles.hintKey, { backgroundColor: fill2 }]}>
        <Icon name="play" size={18} color={ink} filled />
        <Icon name="pause" size={18} color={ink} filled />
      </View>
      <Text style={[styles.hintText, { color: ink2 }]} numberOfLines={1}>{label}</Text>
    </View>
  );
}

export const SeasonsSheet = memo(function SeasonsSheet({
  sheet,
  onToggle,
  onToggleAll,
  onSubmit,
  onClose,
}: {
  sheet: SeasonsSheetModel;
  onToggle?: (number: number) => void;
  onToggleAll?: () => void;
  onSubmit?: () => void;
  onClose?: () => void;
}) {
  const { ink2 } = useSkin();
  const request = sheet.submit.kind === "request";
  const seasons = sheet.seasons ?? [];
  const scrolls = seasons.length + (sheet.all ? 1 : 0) > VISIBLE_ROWS;
  const list = (
    <View style={styles.list}>
      {sheet.all ? (
        <ListRow focusKey={SEASONS_ALL_KEY} title={sheet.all.label} note={sheet.all.detail} checked={sheet.all.selected} onPress={onToggleAll} />
      ) : null}
      {seasons.map((row) =>
        row.status ? (
          <SettledRow key={row.number} row={row} />
        ) : (
          <ListRow
            key={row.number}
            focusKey={seasonFocusKey(row.number)}
            title={row.label}
            note={row.detail}
            checked={row.selected}
            onPress={onToggle ? () => onToggle(row.number) : undefined}
          />
        ),
      )}
    </View>
  );
  return (
    <SidePanel title={sheet.title} note={sheet.subtitle}>
      {sheet.message ? <Text style={[styles.message, { color: ink2 }]}>{sheet.message}</Text> : null}
      {seasons.length === 0 ? null : scrolls ? (
        <ScrollView style={styles.scroll} showsVerticalScrollIndicator={false}>
          {list}
        </ScrollView>
      ) : (
        list
      )}
      {/* Sur toute la largeur du volet : BAS y mène depuis n'importe quelle ligne. */}
      <FocusGroup focusKey="sheet:footer" style={styles.footer}>
        <PillButton
          variant={request ? "brand" : "glass"}
          icon={request ? "plus" : "close"}
          label={sheet.submit.label}
          focusKey="sheet:apply"
          onPress={request ? onSubmit : onClose}
        />
      </FocusGroup>
      {sheet.shortcut ? <ShortcutHint label={sheet.shortcut} /> : null}
    </SidePanel>
  );
});

const styles = StyleSheet.create({
  list: { gap: ROW_GAP },
  scroll: { height: LIST_HEIGHT },
  message: { ...text.body, paddingHorizontal: 20 },
  settled: { minHeight: ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: 26 },
  settledLabel: { ...fonts.text[600], fontSize: 28, flexShrink: 1, flexGrow: 1 },
  settledStatus: { ...fonts.text[600], fontSize: 24 },
  footer: { flexDirection: "row", marginTop: 34, paddingHorizontal: 20 },
  hint: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 26, paddingHorizontal: 20 },
  hintKey: { flexDirection: "row", alignItems: "center", gap: 2, height: 38, paddingHorizontal: 14, borderRadius: 12 },
  hintText: { ...fonts.text[500], fontSize: 24 },
  tabular: { fontVariant: ["tabular-nums"] },
});
