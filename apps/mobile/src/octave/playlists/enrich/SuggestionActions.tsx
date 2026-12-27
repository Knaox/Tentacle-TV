/** Octave mobile — les gestes d'un titre suggéré : l'ajouter à la playlist, ou ne plus le proposer. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { RoundButton } from "@/kit";

export const SuggestionActions = memo(function SuggestionActions({ title, onAdd, onBlock }: { title: string; onAdd: (() => void) | null; onBlock: () => void }) {
  const { t } = useTranslation("music");
  return (
    <>
      {onAdd ? <RoundButton kind="quiet" size={40} icon="plus-bold" label={`${t("suggestions.enrich.add")} : ${title}`} onPress={onAdd} /> : null}
      <RoundButton kind="quiet" size={40} icon="eye_slash-regular" label={`${t("suggestions.enrich.block")} : ${title}`} onPress={onBlock} />
    </>
  );
});
