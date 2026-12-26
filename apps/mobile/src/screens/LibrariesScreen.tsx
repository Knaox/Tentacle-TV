/** L'onglet Bibliothèque : la dernière ouverte, et les puces qui passent de l'une à l'autre. */
import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { LibraryView } from "@/components/library/LibraryView";
import { Bone, Gutter, Message, SkinProvider, useGrid, useKitSize } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";

/** La bibliothèque choisie survit au changement d'onglet, le temps d'un lancement. */
let lastLibrary: string | null = null;

export function LibrariesScreen() {
  const { t } = useTranslation("library");
  const libraries = useCoreQuery({ domain: "library", type: "libraries" });
  const [chosen, setChosen] = useState(lastLibrary);
  const pick = useCallback((id: string) => {
    lastLibrary = id;
    setChosen(id);
  }, []);
  const shelves = useMemo(() => (libraries.data ?? []).map((one) => ({ id: one.Id, name: one.Name, kind: one.CollectionType })), [libraries.data]);
  const library = shelves.find((one) => one.id === chosen) ?? shelves[0];
  // Une clé par bibliothèque : la nouvelle s'ouvre en haut, avec son tri à elle.
  if (library) return <LibraryView key={library.id} library={library} libraries={shelves} onPick={pick} />;
  return (
    <SkinProvider>
      <ScreenScroll belowHeader>
        <Gutter>
          {libraries.status === "loading" ? <Waiting /> : libraries.status === "refused"
            ? <PageTrouble onRetry={() => void libraries.reload()} />
            : <Message art="mascot" title={t("noLibraries")} text={t("noLibrariesHint")} />}
        </Gutter>
      </ScreenScroll>
    </SkinProvider>
  );
}

/** La page avant qu'on sache quelles bibliothèques ce compte a : ses puces, son titre, son mur. */
function Waiting() {
  const { unit } = useKitSize();
  const grid = useGrid();
  return (
    <>
      <Bone width={220} height={36} radius={18} style={{ marginBottom: 18 }} />
      <Bone width="70%" height={Math.round(92 * unit)} rank={1} style={{ marginBottom: 14 }} />
      <Bone width={180} height={18} radius={9} rank={2} style={{ marginBottom: 74 }} />
      <WallWaiting grid={grid} />
    </>
  );
}
