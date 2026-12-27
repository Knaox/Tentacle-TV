import { useCallback } from "react";
import { useRouter } from "expo-router";
import { openTitleSheet } from "@/title/titleSheetStore";

/** Un appui ouvre la fiche, un appui long la feuille : les mêmes gestes que partout. */
export function useTitleOpener() {
  const router = useRouter();
  const open = useCallback((id: string) => router.push(`/media/${id}`), [router]);
  const hold = useCallback((id: string, title: string, poster: string | null) => openTitleSheet({ id, title, poster }), []);
  return { open, hold };
}
