import { setOwnFamilyPin, useTentacleConfig } from "@tentacle-tv/api-client";
import { readProfileRecord, writeProfileRecord } from "@tentacle-tv/tv-core";
import { refusalOfError } from "../../auth/profileOpening";
import type { OwnPinPort } from "./ownPinPort";
import { profileAvatarUri } from "./profilesModel";

/** SON code PIN sur une TV passée aux profils (Famille) : le serveur juge ; enregistré, le profil retenu suit (`hasPin`). */
export function useFamilyOwnPin(): OwnPinPort {
  const { storage } = useTentacleConfig();
  const record = readProfileRecord(storage);
  const serverUrl = storage.getItem("tentacle_server_url");
  return {
    who: record && {
      id: record.profileId, name: record.name, color: record.color, hasPin: record.hasPin, avatarUri: profileAvatarUri(serverUrl, record.profileId, record.imageTag),
    },
    save: async (submit) => {
      try {
        const { hasPin } = await setOwnFamilyPin(submit);
        const current = readProfileRecord(storage);
        if (current) writeProfileRecord(storage, { ...current, hasPin });
        return null;
      } catch (error) {
        return refusalOfError(error);
      }
    },
  };
}
