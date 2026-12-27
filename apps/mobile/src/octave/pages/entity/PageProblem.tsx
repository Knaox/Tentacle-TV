/** Octave mobile — une page dont le contenu ne vient pas : ce qui se passe, réessayer, et toujours le retour. */
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { MusicPage, MusicScroll } from "../ui/MusicPage";
import { ErrorState } from "../ui/ViewStates";

export function PageProblem({ message, onRetry }: { message?: string; onRetry: () => void }) {
  const page = useOctavePageScroll();
  return (
    <MusicPage>
      <MusicScroll page={page}><ErrorState message={message} onRetry={onRetry} /></MusicScroll>
      <PageHead title="" scrollY={page.scrollY} />
    </MusicPage>
  );
}
