/** Une page d'extension que le serveur n'a pas encore dite : l'attente d'une page, puis ce qui ne va pas, avec de quoi réessayer. */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { FicheBar } from "@/components/detail/FicheBar";
import { Gutter, SkinProvider } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { useViewLanguage } from "../view/client";
import { askPagesAgain } from "./askPagesAgain";
import { PageWaiting } from "./PageBody";
import { ViewTrouble } from "./ViewTrouble";

interface PagePendingProps {
  /** Pourquoi elle ne vient pas ; `null` : on l'attend. */
  code: string | null;
  chrome: "tab" | "stacked";
}

export const PagePending = memo(function PagePending({ code, chrome }: PagePendingProps) {
  const client = useQueryClient();
  const lang = useViewLanguage();
  const [trying, setTrying] = useState(false);
  const retry = useCallback(() => {
    setTrying(true);
    void askPagesAgain(client, lang).finally(() => setTrying(false));
  }, [client, lang]);
  return (
    <SkinProvider>
      <View style={st.fill}>
        {code === null || trying ? <PageWaiting /> : <ScreenScroll belowHeader><Gutter style={st.trouble}><ViewTrouble code={code} onRetry={retry} /></Gutter></ScreenScroll>}
      </View>
      {chrome === "stacked" ? <FicheBar title="" face={undefined} /> : null}
    </SkinProvider>
  );
});

const st = StyleSheet.create({ fill: { flex: 1 }, trouble: { paddingTop: 24 } });
