import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { TentacleLogo } from "@/components/TentacleLogo";
import { Button, Field, GiantTitle, Gutter, TextLink, Txt, useKitSize } from "../..";

const EYE = { show: "Montrer le mot de passe", hide: "Cacher le mot de passe" };

export function LoginPage() {
  const { pad, wide } = useKitSize();
  const [name, setName] = useState("Nora");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const form = (
    <View style={pad ? st.pad : null}>
      <GiantTitle size="page">Bon retour</GiantTitle>
      <Txt tone="ink2" style={st.lead}>Connectez-vous à votre serveur multimédia.</Txt>
      <View style={st.form}>
        <Field label="Nom d’utilisateur" value={name} onChange={setName} autoCapitalize="none" textContentType="username" />
        <Field label="Mot de passe" value={password} onChange={(text) => { setPassword(text); setError(null); }} placeholder="Votre mot de passe" secret={EYE} textContentType="password" error={error} />
        <Button kind="action" wide disabled={!name || !password} onPress={() => setError("Mot de passe refusé. Vérifiez les majuscules, ou demandez-en un nouveau.")}>Se connecter</Button>
      </View>
      <View style={st.links}>
        <TextLink>Mot de passe oublié ?</TextLink>
        <TextLink>Créer un compte</TextLink>
      </View>
      <TextLink style={st.server}>Changer de serveur</TextLink>
    </View>
  );
  return (
    <Gutter style={wide ? st.wide : null}>
      <View style={wide ? st.artWide : st.art}><TentacleLogo size={pad ? 340 : 200} /></View>
      {form}
    </Gutter>
  );
}

const st = StyleSheet.create({
  wide: { flexDirection: "row-reverse", alignItems: "center", justifyContent: "space-around", paddingTop: 80 },
  pad: { width: 460 },
  art: { alignItems: "center", paddingVertical: 16 },
  artWide: { alignItems: "center" },
  lead: { marginTop: 10, marginBottom: 20 },
  form: { gap: 16 },
  links: { flexDirection: "row", justifyContent: "space-between", marginTop: 28 },
  server: { alignSelf: "center", marginTop: 14 },
});
