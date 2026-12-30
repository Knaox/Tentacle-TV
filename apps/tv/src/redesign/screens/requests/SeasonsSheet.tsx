import { memo, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { SEASONS_ALL_KEY, seasonFocusKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon, type IconName } from "../../icons/Icon";
import { LIST_ROW, ListRow } from "../../list/ListRow";
import { SidePanel } from "../../panel/SidePanel";
import type { ArrivalModel } from "../../requests/arrivalTypes";
import { useArrivalPercent } from "../../requests/useArrivalPercent";
import { alpha, type Skin } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";

/**
 * Demander des SAISONS (artefact « Mue TV », page 38) : le volet, dans les
 * couleurs de la série (`skin`), une ligne par saison. Celles qui se demandent
 * se cochent — en tête, dès deux, « Toutes les saisons manquantes » les coche
 * toutes ; les autres disent où elles en sont, en retrait, et ne prennent pas le
 * focus. En bas, « Demander 2 saisons » au dégradé de lecture ; rien de coché,
 * « Fermer ». Lecture/Pause demande aussi, sans le dire.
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
  all?: { label: string; selected: boolean };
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
const VISIBLE_ROWS = 7;
const LIST_HEIGHT = 700;

/** Le signe d'une saison qui ne se coche pas : jamais l'opacité seule. */
const STATUS_ICON: Record<SeasonStatusTone, IconName> = { pending: "hourglass", ready: "check", neutral: "lock" };

/** Le retrait d'une ligne qui ne se coche pas, dans ses couleurs : une opacité sur la ligne entière coûterait une surface par saison. */
const ASIDE = 0.5;

/** Une ligne qui se lit sans se cocher : le gabarit de `ListRow`, en retrait et sans cible — son nom, où elle en est, son signe. */
function ReadRow({ label, status, sign }: { label: string; status?: string; sign: ReactNode }) {
  const { ink, ink3 } = useSkin();
  return (
    <View style={styles.settled}>
      <View style={styles.settledTexts}>
        <Text style={[styles.settledLabel, { color: alpha(ink, ASIDE) }]} numberOfLines={1}>{label}</Text>
        {status ? <Text style={[styles.settledStatus, { color: alpha(ink3, ASIDE) }]} numberOfLines={1}>{status}</Text> : null}
      </View>
      {sign}
    </View>
  );
}

/** Une saison de la demande du compte : son mot, son avancement à l'instant. */
function ArrivingRow({ row, arrival, label }: { row: SeasonRowModel; arrival: ArrivalModel; label: string }) {
  const { t } = useTranslation();
  const { ink2 } = useSkin();
  const percent = useArrivalPercent(arrival);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return <ReadRow label={row.label} status={label} sign={value ? <Text style={[styles.value, { color: alpha(ink2, ASIDE) }]}>{value}</Text> : <Icon name="hourglass" size={30} color={alpha(ink2, ASIDE)} />} />;
}

/** Une saison qui ne se coche pas : son nom, et où elle en est. */
function SettledRow({ row }: { row: SeasonRowModel }) {
  const { ink2 } = useSkin();
  if (row.status?.arrival) return <ArrivingRow row={row} arrival={row.status.arrival} label={row.status.label} />;
  return <ReadRow label={row.label} status={row.status?.label} sign={<Icon name={STATUS_ICON[row.status?.tone ?? "neutral"]} size={30} color={alpha(ink2, ASIDE)} />} />;
}

export const SeasonsSheet = memo(function SeasonsSheet({
  sheet,
  skin,
  onToggle,
  onToggleAll,
  onSubmit,
  onClose,
}: {
  sheet: SeasonsSheetModel;
  /** La couleur de la série ; sans elle, celle de la page. */
  skin?: Skin;
  onToggle?: (number: number) => void;
  onToggleAll?: () => void;
  onSubmit?: () => void;
  onClose?: () => void;
}) {
  const request = sheet.submit.kind === "request";
  const seasons = sheet.seasons ?? [];
  const scrolls = seasons.length + (sheet.all ? 1 : 0) > VISIBLE_ROWS;
  const rows = [
    sheet.message ? <Message key="message">{sheet.message}</Message> : null,
    sheet.all ? <ListRow key="all" focusKey={SEASONS_ALL_KEY} title={sheet.all.label} checked={sheet.all.selected} onPress={onToggleAll} /> : null,
    ...seasons.map((row) =>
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
    ),
  ];
  const footer = (
    // Sur toute la largeur du volet : BAS y mène depuis n'importe quelle ligne.
    <FocusGroup key="footer" focusKey="sheet:footer" style={styles.footer}>
      <PillButton
        variant={request ? "brand" : "glass"}
        icon={request ? "plus" : undefined}
        label={sheet.submit.label}
        focusKey="sheet:apply"
        onPress={request ? onSubmit : onClose}
      />
    </FocusGroup>
  );
  // Une liste qui tient : ses lignes et son bouton arrivent l'un après l'autre (`SidePanel`). Une longue défile, son bouton reste au pied.
  return (
    <SidePanel title={sheet.title} note={sheet.subtitle} skin={skin}>
      {scrolls ? (
        <>
          <ScrollView style={styles.scroll} showsVerticalScrollIndicator={false}>{rows}</ScrollView>
          {footer}
        </>
      ) : (
        <ScrollView showsVerticalScrollIndicator={false}>{[...rows, footer]}</ScrollView>
      )}
    </SidePanel>
  );
});

function Message({ children }: { children: string }) {
  const { ink2 } = useSkin();
  return <Text style={[styles.message, { color: ink2 }]}>{children}</Text>;
}

const styles = StyleSheet.create({
  scroll: { height: LIST_HEIGHT },
  message: { ...text.body, paddingHorizontal: 20, marginBottom: 14 },
  settled: { minHeight: LIST_ROW.noteHeight, flexDirection: "row", alignItems: "center", gap: 22, paddingVertical: 14, paddingHorizontal: LIST_ROW.padX },
  settledTexts: { flex: 1, paddingBottom: 1 },
  settledLabel: { ...fonts.text[600], fontSize: 28, lineHeight: 38 },
  settledStatus: { ...fonts.text[500], fontSize: 23, lineHeight: 31, marginTop: 3 },
  value: { ...fonts.text[600], fontSize: 25, lineHeight: 34, fontVariant: ["tabular-nums"] },
  footer: { flexDirection: "row", marginTop: 34, paddingHorizontal: 20 },
});
