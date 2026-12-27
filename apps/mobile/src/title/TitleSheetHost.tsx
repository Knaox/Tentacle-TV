import { memo, useCallback, useEffect, useRef, useState } from "react";
import { usePathname } from "expo-router";
import { useRecoCardHold } from "@tentacle-tv/api-client";
import { useLook } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { FicheFaceProvider } from "@/components/detail/ficheFace";
import { AbsentTitleSheet } from "@/components/cards/sheet/AbsentTitleSheet";
import { KeptTitleSheet } from "@/components/cards/sheet/KeptTitleSheet";
import { LibraryTitleSheet } from "@/components/cards/sheet/LibraryTitleSheet";
import { closeTitleSheet, isAbsent, isKept, useTitleSheetAsk, type TitleSheetAsk } from "./titleSheetStore";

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
  const look = useLook({ id: body && !body.skin ? `sheet:${nameOf(body)}` : "", pictures: body?.poster && !body.skin ? [body.poster] : [] });
  const face = body?.skin ?? look;
  // Une page arrive dessous (un lien, une notification) : la feuille était à la précédente.
  const path = usePathname();
  useEffect(() => closeTitleSheet, [path]);
  const closed = useCallback(() => {
    setShown(null);
    held.current?.onClosed?.();
    held.current = null;
  }, []);
  return (
    <Sheet visible={ask !== null} onClose={closeTitleSheet} onClosed={closed} face={face} label={body?.title}>
      {/* « Garder hors ligne » s'ouvre d'ici aussi : la feuille suivante garde ces couleurs. */}
      <FicheFaceProvider value={face}>
        <SheetScroll>{body ? <Body key={nameOf(body)} ask={body} /> : null}</SheetScroll>
      </FicheFaceProvider>
    </Sheet>
  );
});

function Body({ ask }: { ask: TitleSheetAsk }) {
  if (isAbsent(ask)) return <AbsentTitleSheet ask={ask} />;
  if (isKept(ask)) return <KeptTitleSheet ask={ask} />;
  return <LibraryTitleSheet ask={ask} />;
}
