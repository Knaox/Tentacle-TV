import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import {
  DB_MIGRATION_COPY, DB_MIGRATION_REASON_KEYS, dbMigrationEta, dbMigrationRetryClock, type DatabaseMigrationView,
} from "@tentacle-tv/shared";
import { ProgressBar } from "../../controls/ProgressBar";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { NEUTRAL_SKIN } from "../../skin/skin";
import { useSkinColors } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { BlockingPage } from "./BlockingPage";

/**
 * La base du serveur change de moteur (1.25) : l'écran d'attente, plein
 * écran, SANS RIEN de focalisable — il n'y a rien à décider, il se met à jour
 * et s'efface seul. La mascotte à droite (elle ne pleure pas : rien
 * n'est cassé), le titre, une phrase, la progression au dégradé,
 * le temps restant ; en échec, le motif, le prochain essai et le retour
 * possible à la version d'avant. Mots partagés (`errors`, `dbMigration*`).
 *
 * Contrat : monté par l'intégration quand la décision de tv-core
 * (`decideMigrationScreen`) dit `show`, au-dessus des écrans qu'elle a passés
 * sans vue native. Aucune clé de focus.
 */
export const MigrationOverlay = memo(function MigrationOverlay({ view }: { view: DatabaseMigrationView }) {
  const { t } = useTranslation("errors");
  return <BlockingPage>{view.kind === "migrating" ? <Migrating view={view} t={t} /> : <Failed view={view} t={t} />}</BlockingPage>;
});

type T = (key: string, options?: Record<string, unknown>) => string;

function Migrating({ view, t }: { view: Extract<DatabaseMigrationView, { kind: "migrating" }>; t: T }) {
  const eta = dbMigrationEta(view.etaSeconds);
  const { ink, ink2, ink3 } = useSkinColors(NEUTRAL_SKIN);
  return (
    <StatePage
      title={t(DB_MIGRATION_COPY.title)}
      note={t(DB_MIGRATION_COPY.body)}
      inset={STATE_BARE_INSET}
      details={
        <View style={styles.progress}>
          <ProgressBar value={Math.max(2, view.percent) / 100} height={12} />
          <View style={styles.row}>
            <Text style={[styles.percent, { color: ink }]}>{view.percent} %</Text>
            {view.total > 0 ? <Text style={[text.meta, styles.digits, { color: ink2 }]}>{t(DB_MIGRATION_COPY.tables, { done: view.done, total: view.total })}</Text> : null}
          </View>
          <Text style={[styles.eta, { color: ink }]}>{t(eta.key, { minutes: eta.minutes })}</Text>
        </View>
      }
      footer={<Text style={[text.small, { color: ink3 }]}>{t(DB_MIGRATION_COPY.footer)}</Text>}
    />
  );
}

function Failed({ view, t }: { view: Extract<DatabaseMigrationView, { kind: "failed" }>; t: T }) {
  const { ink, ink2, ink3 } = useSkinColors(NEUTRAL_SKIN);
  return (
    <StatePage
      title={t(DB_MIGRATION_COPY.failedTitle)}
      note={t(DB_MIGRATION_COPY.failedBody)}
      crying
      inset={STATE_BARE_INSET}
      details={
        <View style={styles.progress}>
          <Text style={[text.body, { color: ink2 }]}>{t(DB_MIGRATION_REASON_KEYS[view.reason])}</Text>
          {/* Sans nouvel essai automatique (`retryInSeconds: null`), rien n'en est dit. */}
          {view.retryInSeconds !== null ? (
            <Text style={[styles.eta, { color: ink }]}>
              {view.retryInSeconds > 0
                ? t(DB_MIGRATION_COPY.retryIn, { time: dbMigrationRetryClock(view.retryInSeconds) })
                : t(DB_MIGRATION_COPY.retryNow)}
            </Text>
          ) : null}
        </View>
      }
      footer={<Text style={[text.small, { color: ink3 }]}>{t(DB_MIGRATION_COPY.rollback)}</Text>}
    />
  );
}

const styles = StyleSheet.create({
  progress: { width: 760, gap: 16 },
  row: { flexDirection: "row", justifyContent: "space-between" },
  digits: { fontVariant: ["tabular-nums"] },
  percent: { ...fonts.bold, fontSize: 28, fontVariant: ["tabular-nums"] },
  eta: { ...fonts.semibold, fontSize: 28, lineHeight: 38 },
});
