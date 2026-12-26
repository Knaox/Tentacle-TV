import { useRouter } from "expo-router";
import { ServerSetupScreen } from "@/screens/ServerSetupScreen";
import { chooseServer } from "@/session/engineSession";

export default function ServerSetupRoute() {
  const router = useRouter();

  const handleServerValidated = async (url: string) => {
    await chooseServer(url);
    router.replace("/(auth)/login");
  };

  return <ServerSetupScreen onServerValidated={handleServerValidated} />;
}
