/**
 * Revenir, sur une page poussée : le verre rond d'une fiche, et le nom de la page une fois son titre passé. Sur une
 * tablette, la bibliothèque et les listes sont des pages de la colonne : seule une page sans entrée (`always`) en a un.
 */
import { memo } from "react";
import { FicheBar } from "@/components/detail/FicheBar";
import { useKitSize, type SkinFace } from "@/kit";
import { HEADER } from "@/kit/shell/useShellInsets";
import { PAD_HEAD } from "./WallScroll";

/** Sur une tablette, la page ne laisse pas de place à un en-tête : celle que prend le retour. */
export const PAD_BACK_ROOM = HEADER.height + 6 - PAD_HEAD;

interface PageBackProps {
  title: string;
  face?: SkinFace;
  always?: boolean;
}

export const PageBack = memo(function PageBack({ title, face, always = false }: PageBackProps) {
  const { pad } = useKitSize();
  return pad && !always ? null : <FicheBar title={title} face={face} />;
});
