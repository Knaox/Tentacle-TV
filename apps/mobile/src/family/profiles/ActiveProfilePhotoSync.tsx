import { useEffect } from "react";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { setAccountPhoto } from "@/session/engineSession";
import { listedPhotoToAdopt } from "./listedProfilePhoto";
import { useActiveProfile } from "./profileSessionState";
import { usePickerListing } from "./usePickerListing";

/**
 * Pendant une session de PROFIL, la photo du profil en cours suit celle que
 * « Qui regarde ? » rapporte (`adoptListedProfilePhoto`) : la puce de
 * l'en-tête, la page Profil et l'avatar d'Octave changent avec elle. Ne rend
 * rien, et n'ajoute aucune requête : la liste est déjà tenue par les hôtes de
 * la Famille, relue à l'ouverture, au retour au premier plan (`focusManager`)
 * et en direct (`family:update`). En session personnelle, rien : `/Users/Me`
 * fait foi (`OfflineRuntimeSync`).
 */
export function ActiveProfilePhotoSync() {
  const { storage } = useTentacleConfig();
  const active = useActiveProfile();
  const { data } = usePickerListing();
  useEffect(() => {
    if (active === null || data === undefined) return;
    const photo = listedPhotoToAdopt(storage, data);
    if (photo) void setAccountPhoto(photo.tag);
  }, [storage, active, data]);
  return null;
}
