/** Octave mobile — des fichiers du téléphone vers une playlist : la leur (à nommer), ou celle d'où l'on vient. */
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Field, Txt } from "@/kit";
import { showNotice } from "../../../pages/env/notices";
import { PickedFiles } from "../../../releases/PickedFiles";
import { pickPhoneAudio, type PhonePick } from "../../../releases/phoneReleaseFiles";

export function FilesChoice({ into, onStart }: { into: boolean; onStart: (pick: PhonePick, name: string) => void }) {
  const { t } = useTranslation("musicImport");
  const [picked, setPicked] = useState<PhonePick | null>(null);
  const [name, setName] = useState("");
  const files = picked?.files ?? [];
  const choose = () => {
    void pickPhoneAudio().then((pick) => pick && setPicked(pick)).catch(() => showNotice("error", t("intoFailure.failed"), { title: t("title") }));
  };
  return (
    <>
      <Txt tone="ink2">{t("filesIntro")}</Txt>
      <PickedFiles files={files} choose={t("filesChoose")} change={t("filesChange")} said={(count, size) => t("filesPicked", { count, size })} onChoose={choose} onClear={() => setPicked(null)} />
      {picked && picked.ignored > 0 ? <Txt kind="note" tone="warn">{t("filesIgnored", { count: picked.ignored })}</Txt> : null}
      {into ? null : <Field label={t("nameLabel")} value={name} onChange={setName} maxLength={200} placeholder={t("namePlaceholder")} />}
      <Button kind="action" size="big" wide disabled={files.length === 0} onPress={() => picked && onStart(picked, name.trim())}>{t("filesStart")}</Button>
    </>
  );
}
