/** L'onglet Bibliothèque : celle d'où l'on vient, et ses voisines à un glissement de doigt. */
import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { useStoredUser } from "@/auth/useStoredUser";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { lastLibrary, rememberFor, setLastLibrary } from "@/components/library/libraryMemory";
import { LibraryPager } from "@/components/library/LibraryPager";
import { Bone, Gutter, Message, SkinProvider, useGrid } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";

export function LibrariesScreen() {
  const { t } = useTranslation("library");
  rememberFor(useStoredUser()?.Id ?? null);
  const libraries = useCoreQuery({ domain: "library", type: "libraries" });
  const [chosen, setChosen] = useState(lastLibrary);
  const shelves = useMemo(() => (libraries.data ?? []).map((one) => ({ id: one.Id, name: one.Name, kind: one.CollectionType })), [libraries.data]);
  const pick = useCallback((index: number) => {
    const { id } = shelves[index];
    setLastLibrary(id);
    setChosen(id);
  }, [shelves]);
  if (shelves.length > 0) return <LibraryPager libraries={shelves} chosen={Math.max(0, shelves.findIndex((one) => one.id === chosen))} onPick={pick} />;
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

/** La page avant qu'on sache quelles bibliothèques ce compte a : ses noms, ses filtres, son mur. */
function Waiting() {
  const grid = useGrid();
  return (
    <>
      <Bone width="62%" height={42} radius={14} style={{ marginTop: 8, marginBottom: 12 }} />
      <Bone width={220} height={36} radius={18} rank={1} style={{ marginBottom: 16 }} />
      <WallWaiting grid={grid} />
    </>
  );
}
