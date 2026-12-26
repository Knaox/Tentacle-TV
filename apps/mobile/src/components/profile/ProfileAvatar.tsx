import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { StyleSheet, View } from "react-native";
import { Icon, Press, SkinProvider } from "@/kit";
import { useStoredUser } from "@/auth/useStoredUser";
import { MyFace } from "@/family/face/ProfileFace";
import { useOfflineMode } from "@/offline/useOfflineMode";

const SIZE = 76;

/** Le portrait du compte ouvert ; le toucher mène à « Votre photo ». Hors ligne, il ne se change pas. */
export function ProfileAvatar() {
  return <SkinProvider><Portrait /></SkinProvider>;
}

function Portrait() {
  const { t } = useTranslation("profile");
  const router = useRouter();
  const user = useStoredUser();
  const offline = useOfflineMode();
  return (
    <Press label={t("changePhoto")} disabled={!user || offline} pales={false} onPress={() => router.push("/avatars" as never)}>
      <MyFace size={SIZE} />
      <View style={st.badge}><Icon name="camera-regular" size={14} color="#ffffff" /></View>
    </Press>
  );
}

const st = StyleSheet.create({
  badge: {
    position: "absolute", right: -2, bottom: -2, width: 26, height: 26, borderRadius: 13, alignItems: "center", justifyContent: "center",
    backgroundColor: "rgba(18, 18, 18, 0.72)",
  },
});
