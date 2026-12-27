import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { LinkedAccounts } from "@tentacle-tv/core/generated/LinkedAccounts";
import { Button, Caption, Panel, Row } from "@/kit";
import { useRefused } from "../parts/useRefused";

const HOME = { domain: "accounts", type: "handheldHome" } as const;

/** Où partent les notes, et sous quelle identité : une session invitée, anonyme. Sans clé sur le serveur, la ligne le dit au lieu d'offrir un geste qui échouerait. */
export function LinkedAccountsPanel({ accounts }: { accounts: LinkedAccounts }) {
  const { t } = useTranslation("preferences");
  const refused = useRefused();
  const link = useCoreGesture({
    ask: (on: boolean) => ({ domain: "accounts", type: "linkTmdb", link: on }), refused,
    show: (on, cache) => cache.patch(HOME, (view) => ({ ...view, linked: view.linked && { ...view.linked, tmdbLinked: on } })),
  });
  const resync = useCoreGesture({ ask: () => ({ domain: "accounts", type: "resyncRatings" }), refused });
  const { tmdbConfigured, tmdbLinked, synced, pending, failed } = accounts;
  return (
    <>
      <Caption>{t("persoAccountsTitle")}</Caption>
      <Panel>
        <Row
          title={t("persoTmdbTitle")} note={tmdbConfigured ? (tmdbLinked ? `${t("persoTmdbLinked")}. ${t("persoTmdbHint")}` : t("persoTmdbHint")) : t("persoTmdbUnavailable")}
          right={tmdbConfigured ? <Button size="small" busy={link.pending} onPress={() => void link.run(!tmdbLinked)}>{t(tmdbLinked ? "persoUnlink" : "persoTmdbCreate")}</Button> : undefined}
        />
        <Row
          title={t("persoSyncTitle")} note={[t("persoSyncCounts", { synced, pending, failed }), failed > 0 ? t("persoSyncFailedHint") : null].filter(Boolean).join("\n")}
        />
        <Row title={t("persoSyncNow")} plain busy={resync.pending} onPress={() => void resync.run(undefined)} />
      </Panel>
    </>
  );
}
