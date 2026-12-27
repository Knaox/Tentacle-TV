/** Octave (mobile) — la page d'ATTENTE d'un écran pas encore branché dans le registre : la vraie page autour, un mot sobre. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../layout/useOctavePageScroll";
import { MusicPage, MusicScroll } from "../pages/ui/MusicPage";
import { EmptyState } from "../pages/ui/ViewStates";

export const OctavePlaceholder = memo(function OctavePlaceholder({ title }: { title: string }) {
  const { t } = useTranslation("octaveShell");
  const page = useOctavePageScroll();
  return (
    <MusicPage>
      <MusicScroll page={page}><EmptyState icon="music_notes-regular" title={title} hint={t("mobile.soon")} /></MusicScroll>
      <PageHead title={title} scrollY={page.scrollY} />
    </MusicPage>
  );
});
