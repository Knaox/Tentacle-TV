import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { QualityKey } from "@tentacle-tv/core/generated/QualityKey";
import type { QualityDropText } from "@tentacle-tv/core/generated/QualityDropText";
import { OptionRow } from "@/kit";
import type { PlayerSession } from "../../session/playerSession";
import type { SessionView } from "../../session/sessionView";
import { bitrateText, sourceText } from "./qualityWords";
import { PanelChoices, PlayerPanel } from "./PlayerPanel";

interface Props {
  visible: boolean;
  onClose: () => void;
  session: PlayerSession;
  view: SessionView;
  /** Pourquoi la qualité baisse, en mots : sous « Automatique », tant que cela dure. */
  why: QualityDropText | null;
}

/** La qualité : l'original, l'automatique, puis les paliers que le serveur sait servir. */
export const QualityPanel = memo(function QualityPanel({ visible, onClose, session, view, why }: Props) {
  const { t, i18n } = useTranslation("player");
  const quality = view.state?.quality;
  if (!quality) return null;
  const { ladder, auto, bitrate, source } = quality;
  const pick = (key: QualityKey) => { onClose(); session.gesture({ kind: "quality", key }); };
  const original = ladder.find((preset) => preset.key === "original");
  return (
    <PlayerPanel visible={visible} onClose={onClose} title={t("panels.quality")}>
      <PanelChoices>
        {original ? <OptionRow title={t("original")} note={sourceText(source) || undefined} on={!auto && bitrate === null} onPress={() => pick("original")} /> : null}
        <OptionRow
          title={t("mobile.auto")} note={why && quality.drop ? t(why.menuKey, why.values) : t("mobile.autoNote")} on={auto}
          onPress={() => { onClose(); session.gesture({ kind: "autoQuality" }); }}
        />
        {ladder.filter((preset) => preset.key !== "original").map((preset) => (
          <OptionRow
            key={preset.key} title={t(preset.key)} note={preset.bitrate !== null ? bitrateText(preset.bitrate, i18n.language) : undefined}
            on={!auto && preset.bitrate === bitrate} onPress={() => pick(preset.key)}
          />
        ))}
      </PanelChoices>
    </PlayerPanel>
  );
});
