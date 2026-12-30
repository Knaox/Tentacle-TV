import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { MANAGE_SHEET_GROUP } from "@tentacle-tv/tv-core";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { DisplayTitle } from "../../text/DisplayTitle";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import type { ManageSheetView } from "./manageTypes";
import { NoticeLine } from "./NoticeLine";

/**
 * La FICHE d'un profil dans « Gérer les profils » (TV) : son nom et son rôle,
 * puis ce que la session peut y faire, une ligne par geste, de haut en bas — la
 * photo, le code PIN, les réglages oui/non (« Activé » à la couleur vive), le
 * contrôle parental, puis, en rouge, le geste qui retire. À double appui :
 * armée, la ligne dit ce qui va se passer. Son portrait tient la droite ; sous
 * son nom, ce que le dernier geste a donné.
 *
 * Clés : celles des lignes (tv-core `manageSheetKey`) ; groupe `manage:sheet`.
 */
export const ProfileSheet = memo(function ProfileSheet({ sheet, onRow, onRowBlur }: {
  sheet: ManageSheetView;
  onRow?: (key: string) => void;
  onRowBlur?: (key: string) => void;
}) {
  const { t } = useTranslation("preferences");
  return (
    <>
    <DuoStage top={120} subject={{ id: sheet.id, name: sheet.name, color: sheet.color, uri: sheet.avatarUri }}>
      <DisplayTitle max={116} width={DUO_WIDTH} lines={1}>{sheet.name}</DisplayTitle>
      <NoticeLine notice={sheet.notice} idle={sheet.detail} style={styles.line} />
      <FocusSection focusKey={MANAGE_SHEET_GROUP} list>
        {sheet.rows.map((row) => {
          const toggle = row.kind === "toggle";
          const state = toggle ? t(row.value ? "reglageActive" : "reglageDesactive") : row.state;
          return (
            <ListRow
              key={row.key}
              focusKey={row.key}
              icon={row.icon}
              title={row.title}
              note={row.description}
              value={state}
              valueActive={toggle && row.value === true}
              // Un état et un chevron ne se disputent pas la droite : ce qui dit déjà quelque chose n'en porte pas.
              chevron={row.opens && state === undefined}
              danger={row.tone === "danger" || row.armed}
              accessibilityLabel={[row.title, state, row.description].filter(Boolean).join(", ")}
              onPress={onRow ? () => onRow(row.key) : undefined}
              onFocusChange={(focused) => {
                if (!focused && !toggle) onRowBlur?.(row.key);
              }}
            />
          );
        })}
      </FocusSection>
    </DuoStage>
    {/* Tous ses gestes retirés pendant qu'elle est ouverte : Retour recule quand même. */}
    {sheet.rows.length === 0 ? <FocusAnchor /> : null}
    </>
  );
});

const styles = StyleSheet.create({
  line: { marginTop: 14, marginBottom: 30 },
});
