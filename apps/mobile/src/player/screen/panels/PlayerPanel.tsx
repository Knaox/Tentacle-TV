import type { ReactNode } from "react";
import { StyleSheet } from "react-native";
import { Lines, Title } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

/** Un panneau du lecteur : au bord droit quand l'écran est couché ou grand, au pouce sinon. Le film reste visible. */
export function PlayerPanel({ visible, onClose, title, children }: { visible: boolean; onClose: () => void; title: string; children: ReactNode }) {
  return (
    <Sheet visible={visible} onClose={onClose} placement="side" label={title}>
      <SheetScroll>
        <PanelTitle>{title}</PanelTitle>
        {children}
      </SheetScroll>
    </Sheet>
  );
}

/** Les choix d'un groupe, un trait entre chacun. */
export function PanelChoices({ children }: { children: ReactNode }) {
  return <Lines>{children}</Lines>;
}

export function PanelTitle({ children, later }: { children: string; later?: boolean }) {
  return <Title size="section" style={[st.title, later && st.later]}>{children}</Title>;
}

const st = StyleSheet.create({
  title: { marginBottom: 8 },
  later: { marginTop: 24 },
});
