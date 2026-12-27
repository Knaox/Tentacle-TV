/** Une vue en feuille : choisir, préciser, répondre. Elle garde ce qu'elle montre le temps de descendre. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Bone, Title, Txt } from "@/kit";
import { SheetScroll } from "@/kit/shell";
import { ViewTrouble } from "../pages/ViewTrouble";
import { ViewHost } from "../pages/ViewHost";
import { Nodes } from "../nodes/Nodes";
import type { ViewAddress } from "../types";
import { useView } from "../view/useView";

export const ViewSheetBody = memo(function ViewSheetBody({ address, close }: { address: ViewAddress | null; close: (done: boolean) => void }) {
  const [shown, setShown] = useState(address);
  useEffect(() => { if (address) setShown(address); }, [address]);
  const now = address ?? shown;
  if (!now) return null;
  return <Body key={JSON.stringify(now)} address={now} close={close} />;
});

function Body({ address, close }: { address: ViewAddress; close: (done: boolean) => void }) {
  const view = useView(address);
  const { doc, code } = view;
  return (
    <ViewHost address={address} view={view} place="sheet" close={close}>
      <SheetScroll>
        {doc ? (
          <>
            <Title size="card" lines={3}>{doc.title}</Title>
            {doc.subtitle ? <Txt tone="ink2" style={st.note}>{doc.subtitle}</Txt> : null}
            <View style={st.body}><Nodes nodes={doc.body} at="n" /></View>
          </>
        ) : code ? <ViewTrouble code={code} onRetry={view.retry} /> : (
          <View style={st.wait}><Bone width="60%" height={30} radius={10} /><Bone height={54} radius={16} rank={1} /><Bone height={54} radius={16} rank={2} /></View>
        )}
      </SheetScroll>
    </ViewHost>
  );
}

const st = StyleSheet.create({ note: { marginTop: 6 }, body: { marginTop: 20 }, wait: { gap: 14, paddingBottom: 20 } });
