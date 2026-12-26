import { StyleSheet, View } from "react-native";

import { Bone, Button, Caption, EmptyLine, Gutter, Message, Panel, Spinner, WaitingRail, useKitSize } from "../..";

export function StatesPage() {
  const { pad } = useKitSize();
  const width = pad ? 150 : 122;
  return (
    <Gutter>
      <Message art="sad" title="Le large ne répond plus." text="Le serveur est injoignable. Nous réessayons toutes les dix secondes. En attendant, quatre titres sont sur cet appareil.">
        <Button kind="action" wide icon="device_mobile-regular">Voir ce qui est ici</Button>
        <Button wide icon="arrow_clockwise-bold">Réessayer</Button>
      </Message>
      <Caption>Rien encore</Caption>
      <Message art={{ icon: "bookmark_simple-regular" }} title="Votre liste est vide" text="Touchez le marque-page d’un film pour le retrouver ici.">
        <Button>Parcourir la bibliothèque</Button>
      </Message>
      <Caption>Une rangée vide</Caption>
      <EmptyLine title="Aucun épisode à venir" text="Les prochains s’afficheront ici dès qu’ils sont annoncés." />
      <Caption>L’attente</Caption>
      <WaitingRail width={width} height={width * 1.5} count={pad ? 6 : 4} />
      <Panel loose style={st.panel}><Bone height={18} width="46%" radius={8} /><Bone height={12} width="80%" radius={6} rank={1} /><Bone height={12} width="64%" radius={6} rank={2} /></Panel>
      <View style={st.panel}><Spinner /></View>
    </Gutter>
  );
}

const st = StyleSheet.create({ panel: { marginTop: 16, gap: 12 } });
