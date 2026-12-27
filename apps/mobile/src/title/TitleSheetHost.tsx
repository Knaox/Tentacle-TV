import { memo, useCallback, useEffect, useRef, useState } from "react";
import { usePathname } from "expo-router";
import { useCorePrefetch, useRecoCardHold } from "@tentacle-tv/api-client";
import { useLook } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { FicheFaceProvider } from "@/components/detail/ficheFace";
import { AbsentTitleSheet } from "@/components/cards/sheet/AbsentTitleSheet";
import { KeptTitleSheet } from "@/components/cards/sheet/KeptTitleSheet";
import { LibraryTitleSheet } from "@/components/cards/sheet/LibraryTitleSheet";
import { sheetLook } from "./useAimTitle";
import { titleSheetIntent } from "./useTitleGestures";
import { closeTitleSheet, isAbsent, isKept, useTitleSheetAsk, type TitleSheetAsk } from "./titleSheetStore";

/** Ce qu'on attend, au plus, avant de montrer la feuille d'un titre. */
const PATIENCE = 160;

/**
 * La feuille part ENTIÈRE : ses lignes et son affiche viennent du moteur, et arrivées pendant la montée elles la feraient monter
 * une deuxième fois, ou changer de couleur en route. Le doigt tient encore la carte, enfoncée, pendant cette courte attente ;
 * déjà connues, il n'y en a pas. Rend ce que le moteur a dit : `null`, rien encore ; `late`, on n'attend plus.
 */
function useServed(ask: TitleSheetAsk | null, onPoster: (found: { name: string; poster: string }) => void): "served" | "late" | null {
  const prefetch = useCorePrefetch();
  const [told, setTold] = useState<{ ask: TitleSheetAsk; stage: "served" | "late" } | null>(null);
  useEffect(() => {
    if (!ask) return undefined;
    if (isAbsent(ask) || isKept(ask)) { setTold({ ask, stage: "late" }); return undefined; }
    let live = true;
    const timer = setTimeout(() => setTold({ ask, stage: "late" }), PATIENCE);
    void prefetch(titleSheetIntent(ask.id)).then((view) => {
      if (!live) return;
      if (!ask.poster && view?.posterUrl) onPoster({ name: ask.id, poster: view.posterUrl });
      setTold((now) => (now?.ask === ask ? now : { ask, stage: "served" }));
    });
    return () => { live = false; clearTimeout(timer); };
  }, [ask, prefetch, onPoster]);
  return ask && told?.ask === ask ? told.stage : null;
}

const nameOf = (ask: TitleSheetAsk) => (isAbsent(ask) ? ask.key : ask.id);

/**
 * La feuille d'appui long, montée UNE fois pour toute l'app, au-dessus de tous les écrans. Elle porte les couleurs du
 * titre qu'elle tient, comme sa fiche. Elle garde ce qu'elle montre le temps de descendre.
 */
export const TitleSheetHost = memo(function TitleSheetHost() {
  const ask = useTitleSheetAsk();
  const [shown, setShown] = useState(ask);
  const held = useRef(ask);
  useEffect(() => {
    if (!ask) return;
    held.current = ask;
    setShown(ask);
  }, [ask]);
  const body = ask ?? shown;
  // Un titre jugé ne quitte sa rangée qu'une fois la feuille refermée (« Pour vous » d'aujourd'hui).
  useRecoCardHold(ask ? nameOf(ask) : null);
  // Sans affiche sur la carte, celle que le moteur trouve pour la feuille : elle en porte alors les couleurs.
  const [found, setFound] = useState<{ name: string; poster: string } | null>(null);
  const poster = body ? body.poster ?? (found?.name === nameOf(body) ? found.poster : null) : null;
  // Les couleurs de l'affiche qu'elle MONTRE, pas celles du décor de la fiche : un bouton bleu à côté d'une affiche rouge ne dit
  // rien (Damien, 27/12). Le doigt posé sur la carte les a déjà demandées (`useAimTitle`) : la feuille naît dedans.
  const look = useLook(body && !body.skin && poster ? sheetLook(nameOf(body), poster) : { id: "", pictures: [] });
  const face = body?.skin ?? look;
  // Une page arrive dessous (un lien, une notification) : la feuille était à la précédente.
  const path = usePathname();
  const served = useServed(ask, setFound);
  const ready = served === "late" || (served === "served" && (!poster || face !== undefined));
  useEffect(() => closeTitleSheet, [path]);
  const closed = useCallback(() => {
    setShown(null);
    held.current?.onClosed?.();
    held.current = null;
  }, []);
  return (
    <Sheet visible={ready} onClose={closeTitleSheet} onClosed={closed} face={face} label={body?.title}>
      {/* « Garder hors ligne » s'ouvre d'ici aussi : la feuille suivante garde ces couleurs. */}
      <FicheFaceProvider value={face}>
        <SheetScroll>{body ? <Body key={nameOf(body)} ask={body} onPoster={setFound} /> : null}</SheetScroll>
      </FicheFaceProvider>
    </Sheet>
  );
});

function Body({ ask, onPoster }: { ask: TitleSheetAsk; onPoster: (found: { name: string; poster: string }) => void }) {
  if (isAbsent(ask)) return <AbsentTitleSheet ask={ask} />;
  if (isKept(ask)) return <KeptTitleSheet ask={ask} />;
  return <LibraryTitleSheet ask={ask} onPoster={onPoster} />;
}
