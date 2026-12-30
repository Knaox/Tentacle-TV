import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MANAGE_ACTIONS_GROUP, MANAGE_CREATE_KEY, MANAGE_INVITE_KEY, MANAGE_ROWS_GROUP, manageRowKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import type { ManageNotice, ManageRowView } from "./manageTypes";
import { NoticeLine } from "./NoticeLine";
import { ProfileAvatar } from "./ProfileAvatar";
import { StaticRow } from "./StaticRow";

/**
 * La liste de « Gérer les profils » : chaque profil et chaque invitation en
 * attente, puis les deux gestes qui AJOUTENT (créer un invité, inviter un membre
 * — absents quand la famille ne le permet plus, et une ligne dit pourquoi). Le
 * portrait de droite est celui de la ligne qui a le focus.
 *
 * Un profil que la session gère ouvre sa FICHE ; soi-même, son compte. Ce que
 * la session ne gère pas se lit sans prendre le focus. Une invitation s'annule
 * sur place, à double appui : armée, la ligne passe au rouge et dit ce qui va se
 * passer ; la quitter désarme.
 *
 * Clés : `manage:createGuest`, `manage:invite`, `manage:row:<i>` ; groupes
 * `manage:actions`, `manage:rows`.
 */
export const ManageList = memo(function ManageList({ subtitle, rows, entryId = null, canCreateGuest, canInvite, blocked, armedId, notice, onCreateGuest, onInvite, onRowAction, onRowBlur }: {
  subtitle: string;
  rows: ManageRowView[];
  entryId?: string | null;
  canCreateGuest: boolean;
  canInvite: boolean;
  blocked: string | null;
  armedId: string | null;
  notice: ManageNotice | null;
  onCreateGuest?: () => void;
  onInvite?: () => void;
  onRowAction?: (id: string) => void;
  onRowBlur?: (id: string) => void;
}) {
  const { t } = useTranslation("familyTv");
  const skin = useSkin();
  const [shownId, setShownId] = useState(entryId);
  const shown = rows.find((row) => row.id === shownId) ?? rows[0];
  const adds = canCreateGuest || canInvite;
  // Rien qu'on puisse choisir : que Retour recule quand même.
  const bare = !adds && !rows.some((row) => row.opens || row.action);
  return (
    <>
    <DuoStage top={120} subject={shown ? { id: shown.id, name: shown.name, color: shown.color, uri: shown.avatarUri } : null}>
      <DisplayTitle key="title" max={116} width={DUO_WIDTH} lines={1}>{t("manage.title")}</DisplayTitle>
      <NoticeLine key="line" notice={notice} idle={subtitle} style={styles.line} />
      <FocusSection key="rows" focusKey={MANAGE_ROWS_GROUP} list>
        {rows.map((row, index) => (
          <Row key={row.id} row={row} index={index} armed={row.id === armedId} onAction={onRowAction} onShow={setShownId} onBlur={onRowBlur} />
        ))}
      </FocusSection>
      {adds ? (
        <FocusSection key="adds" focusKey={MANAGE_ACTIONS_GROUP} style={styles.actions}>
          {canCreateGuest ? <PillButton label={t("manage.createGuest")} icon="userPlus" focusKey={MANAGE_CREATE_KEY} onPress={onCreateGuest} /> : null}
          {canInvite ? <PillButton label={t("manage.inviteMember")} icon="envelope" focusKey={MANAGE_INVITE_KEY} onPress={onInvite} /> : null}
        </FocusSection>
      ) : null}
      {blocked && !(canCreateGuest && canInvite) ? <Text key="blocked" style={[styles.blocked, { color: skin.ink3 }]} numberOfLines={1}>{blocked}</Text> : null}
    </DuoStage>
    {bare ? <FocusAnchor /> : null}
    </>
  );
});

const AVATAR = 64;

const Row = memo(function Row({ row, index, armed, onAction, onShow, onBlur }: {
  row: ManageRowView;
  index: number;
  armed: boolean;
  onAction?: (id: string) => void;
  onShow: (id: string) => void;
  onBlur?: (id: string) => void;
}) {
  const { t } = useTranslation("familyTv");
  const avatar = (
    <View style={row.invitation ? styles.pending : null}>
      <ProfileAvatar name={row.name} color={row.color} uri={row.avatarUri} size={AVATAR} />
    </View>
  );
  if (!row.opens && !row.action) return <StaticRow leading={avatar} title={row.name} note={row.detail} />;
  const cancel = t(armed ? "manage.cancelConfirm" : "manage.cancelInvite");
  return (
    <ListRow
      focusKey={manageRowKey(index)}
      leading={avatar}
      title={row.name}
      note={armed && row.action ? row.action.hint : row.detail}
      value={row.action ? cancel : undefined}
      danger={armed}
      chevron={row.opens}
      accessibilityLabel={[row.name, row.detail, row.action ? cancel : null].filter(Boolean).join(", ")}
      onPress={onAction ? () => onAction(row.id) : undefined}
      onFocusChange={(focused) => (focused ? onShow(row.id) : onBlur?.(row.id))}
    />
  );
});

const styles = StyleSheet.create({
  line: { marginTop: 14, marginBottom: 30 },
  actions: { flexDirection: "row", gap: 16, marginTop: 30 },
  blocked: { ...fonts.medium, fontSize: 24, lineHeight: 34.08, marginTop: 24 },
  pending: { opacity: 0.55 },
});
