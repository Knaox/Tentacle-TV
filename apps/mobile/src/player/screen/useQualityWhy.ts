import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { QualityDrop } from "@tentacle-tv/core/generated/QualityDrop";
import type { QualityDropText } from "@tentacle-tv/core/generated/QualityDropText";

/** Pourquoi la qualité baisse, en mots : la ligne sous « Automatique », même quand l'avis a été masqué. */
export function useQualityWhy(drop: QualityDrop | null): QualityDropText | null {
  const { i18n } = useTranslation();
  const [text, setText] = useState<QualityDropText | null>(null);
  const key = drop ? JSON.stringify(drop) : null;
  useEffect(() => {
    const door = readyCoreDoor();
    if (!key || !door) return setText(null);
    let left = false;
    void askCore(door, { domain: "playback", type: "qualityDropText", drop: JSON.parse(key) as QualityDrop, locale: i18n.language })
      .then((reply) => { if (!left) setText(reply.ok ? reply.data : null); });
    return () => { left = true; };
  }, [key, i18n.language]);
  return text;
}
