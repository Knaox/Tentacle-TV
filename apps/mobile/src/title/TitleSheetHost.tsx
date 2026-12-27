import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { usePathname } from "expo-router";
import { useCorePrefetch, useRecoCardHold } from "@tentacle-tv/api-client";
import { knownLook, useLook } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { FicheFaceProvider } from "@/components/detail/ficheFace";
import { AbsentTitleSheet } from "@/components/cards/sheet/AbsentTitleSheet";
import { KeptTitleSheet } from "@/components/cards/sheet/KeptTitleSheet";
import { LibraryTitleSheet } from "@/components/cards/sheet/LibraryTitleSheet";
import { titleSheetIntent } from "./useTitleGestures";
import { closeTitleSheet, isAbsent, isKept, useTitleSheetAsk, type TitleSheetAsk } from "./titleSheetStore";

/** Ce qu'on attend, au plus, que le moteur dise les gestes d'un titre avant de montrer sa feuille. */
const PATIENCE = 160;

/**
 * La feuille part ENTIÈRE : ses lignes viennent du moteur, et arrivées pendant la montée elles la font monter une deuxième fois.
 * Le doigt tient encore la carte, enfoncée, pendant cette courte attente ; déjà connues, il n'y en a pas.
 */
function useReadyToRise(ask: TitleSheetAsk | null): boolean {
  const prefetch = useCorePrefetch();
  const [ready, setReady] = useState<TitleSheetAsk | null>(null);
  useEffect(() => {
    if (!ask || isAbsent(ask) || isKept(ask)) { setReady(ask); return undefined; }
    const go = () => setReady(ask);
    const timer = setTimeout(go, PATIENCE);
    let live = true;
    void prefetch(titleSheetIntent(ask.id)).then(() => { if (live) { clearTimeout(timer); go(); } });
    return () => { live = false; clearTimeout(timer); };
  }, [ask, prefetch]);
  return ask !== null && ready === ask;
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
  // Le doigt posé sur la carte a déjà demandé les couleurs de sa fiche : la feuille naît dedans, sans fondu pendant qu'elle monte.
  const aimed = useMemo(() => (ask && !ask.skin && !isAbsent(ask) ? knownLook(ask.id) : undefined), [ask]);
  const worn = useRef(aimed);
  if (ask) worn.current = aimed;
  const given = body?.skin ?? worn.current;
  const look = useLook({ id: body && !given && poster ? `sheet:${nameOf(body)}` : "", pictures: poster && !given ? [poster] : [] });
  const face = given ?? look;
  // Une page arrive dessous (un lien, une notification) : la feuille était à la précédente.
  const path = usePathname();
  const ready = useReadyToRise(ask);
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
