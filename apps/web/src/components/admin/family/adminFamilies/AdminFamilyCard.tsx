import { memo } from "react";
import { useTranslation } from "react-i18next";
import { ADMIN_FAMILY_MEMBER_ROLES, type AdminFamilyDto, type AdminFamilyMemberRole, type FamilyProfileDto } from "@tentacle-tv/shared";
import { cls } from "../../../../pages/adminUtils";
import { UserAvatar } from "../../../ui/UserAvatar";
import { CHECKBOX } from "../../../parental/fieldStyles";
import { StatusPill } from "../../kit";

/**
 * Une famille du serveur, vue par l'administration : le propriétaire en tête (fixe), chaque
 * membre avec son rôle et « peut créer des invités » réglables, « Nommer propriétaire » et « Retirer », les profils
 * invités en lecture seule, le code PIN de chacun dit en mots (jamais par la couleur seule).
 * « Ajouter un compte » au pied, « Dissoudre » à part, en rouge. Les gestes remontent
 * (`onSetMember`…) : la carte affiche la famille que le serveur a RÉPONDUE.
 */
interface AdminFamilyCardProps {
  family: AdminFamilyDto;
  maxProfiles: number;
  busy: boolean;
  onSetMember: (userId: string, patch: { role?: AdminFamilyMemberRole; createGuests?: boolean }) => void;
  onRemoveMember: (profile: FamilyProfileDto) => void;
  onMakeOwner: (profile: FamilyProfileDto) => void;
  onAdd: () => void;
  onDissolve: () => void;
}

export const AdminFamilyCard = memo(function AdminFamilyCard({ family, maxProfiles, busy, onSetMember, onRemoveMember, onMakeOwner, onAdd, onDissolve }: AdminFamilyCardProps) {
  const { t } = useTranslation("familyAdmin");
  const [owner, ...others] = family.profiles;
  const members = others.filter((profile) => profile.kind === "member");
  const guests = others.filter((profile) => profile.kind === "guest");
  const used = family.profiles.length + family.pendingInvitations.length;

  return (
    <article className="ui-tile p-4" aria-labelledby={`family-${family.id}`} aria-busy={busy}>
      <header className="flex flex-wrap items-center gap-3">
        <UserAvatar userId={owner.userId} name={owner.name} hasAvatar={owner.imageTag !== null} imageTag={owner.imageTag} size={40} />
        <div className="min-w-0 flex-1">
          <h3 id={`family-${family.id}`} className="truncate text-base font-semibold text-content-primary">{owner.name}</h3>
          <p className="text-xs text-content-tertiary">
            {t("ownerLabel")} · {t("profiles", { count: used, max: maxProfiles })}
            {family.pendingInvitations.length > 0 && <> · {t("pendingInvitations", { count: family.pendingInvitations.length })}</>}
          </p>
        </div>
        <PinPill profile={owner} />
      </header>

      {members.length > 0 && (
        <ul className="mt-4 divide-y divide-edge-subtle border-t border-edge-subtle">
          {members.map((profile) => (
            <li key={profile.userId} className="flex flex-wrap items-center gap-3 py-2.5">
              <UserAvatar userId={profile.userId} name={profile.name} hasAvatar={profile.imageTag !== null} imageTag={profile.imageTag} size={32} />
              <div className="flex min-w-[9rem] flex-1 items-center gap-2">
                <span className="min-w-0 truncate text-sm font-medium text-content-primary">{profile.name}</span>
                <PinPill profile={profile} />
              </div>
              {/* Les commandes vont ENSEMBLE : à l'étroit, elles passent sous le nom d'un bloc. */}
              <div className="flex flex-wrap items-center gap-2">
                <select className={`${cls.inp} !w-auto py-1 text-xs`} disabled={busy} value={profile.parent ? "parent" : "member"}
                  aria-label={t("roleLabel", { name: profile.name })}
                  onChange={(event) => onSetMember(profile.userId, { role: event.target.value as AdminFamilyMemberRole })}>
                  {ADMIN_FAMILY_MEMBER_ROLES.map((role) => <option key={role} value={role}>{t(`role_${role}`)}</option>)}
                </select>
                <label className="flex items-center gap-1.5 text-xs text-content-secondary">
                  <input type="checkbox" className={CHECKBOX} disabled={busy} checked={profile.rights?.createGuests === true}
                    aria-label={t("createGuestsOf", { name: profile.name })}
                    onChange={(event) => onSetMember(profile.userId, { createGuests: event.target.checked })} />
                  <span aria-hidden="true">{t("createGuests")}</span>
                </label>
                <button type="button" className={`${cls.bs} !px-3 !py-1 text-xs`} disabled={busy} onClick={() => onMakeOwner(profile)}>
                  {t("makeOwnerAction")}<span className="sr-only"> : {profile.name}</span>
                </button>
                <button type="button" className={`${cls.bs} !px-3 !py-1 text-xs`} disabled={busy} onClick={() => onRemoveMember(profile)}>
                  {t("remove")}<span className="sr-only"> {profile.name}</span>
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      <div className="mt-3 border-t border-edge-subtle pt-3">
        <p className="text-xs font-semibold text-content-tertiary">{t("guestsTitle")}</p>
        {guests.length === 0 ? (
          <p className="mt-1 text-xs text-content-tertiary">{t("guestsNone")}</p>
        ) : (
          <ul className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-xs text-content-secondary">
            {guests.map((guest) => (
              <li key={guest.userId}>{guest.name}{guest.createdByName && <span className="text-content-tertiary"> · {t("guestBy", { name: guest.createdByName })}</span>}</li>
            ))}
          </ul>
        )}
      </div>

      <footer className="mt-4 flex flex-wrap items-center gap-2">
        <button type="button" className={cls.bs} disabled={busy || used >= maxProfiles} onClick={onAdd}>{t("addMember")}</button>
        <button type="button" className={`${cls.bd} ml-auto`} disabled={busy} onClick={onDissolve}>{t("dissolve")}</button>
      </footer>
    </article>
  );
});

function PinPill({ profile }: { profile: FamilyProfileDto }) {
  const { t } = useTranslation("familyAdmin");
  return <StatusPill tone={profile.hasPin ? "success" : "neutral"} size="sm">{profile.hasPin ? t("pinSet") : t("pinMissing")}</StatusPill>;
}
