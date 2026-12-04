import { useDeferredValue, useId, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useAdminFamilyCandidates } from "@tentacle-tv/api-client";
import type { AdminFamilyCandidateDto } from "@tentacle-tv/shared";
import { cls } from "../../../../pages/adminUtils";
import { UserAvatar } from "../../../ui/UserAvatar";

/**
 * Le champ de recherche des comptes que l'administration peut placer, et leur liste. Chaque
 * ligne : l'avatar, le nom, sa place actuelle (un compte déjà dans une famille est dit tel, et
 * n'est pas sélectionnable), puis ce que l'appelant y met (`renderControls` : cases, rôle).
 */
interface CandidateSearchProps {
  renderControls: (candidate: AdminFamilyCandidateDto, nameId: string) => ReactNode;
  /** Une ligne mise en avant (cochée). */
  isPicked?: (userId: string) => boolean;
}

export function CandidateSearch({ renderControls, isPicked }: CandidateSearchProps) {
  const { t } = useTranslation("familyAdmin");
  const fieldId = useId();
  const [query, setQuery] = useState("");
  const deferred = useDeferredValue(query);
  const candidates = useAdminFamilyCandidates(deferred);

  return (
    <div>
      <label htmlFor={fieldId} className={cls.lbl}>{t("search")}</label>
      <input
        id={fieldId}
        type="search"
        className={cls.inp}
        value={query}
        placeholder={t("searchPlaceholder")}
        autoComplete="off"
        onChange={(event) => setQuery(event.target.value)}
      />
      <div className="mt-3 max-h-[46vh] overflow-y-auto rounded-tile border border-edge-subtle" aria-busy={candidates.isFetching}>
        {candidates.isError ? (
          <p role="alert" className="p-4 text-sm text-status-error-fg">{t("candidatesError")}</p>
        ) : !candidates.data ? (
          <div aria-hidden="true" className="skeleton-shimmer m-3 h-32 rounded-tile" />
        ) : candidates.data.length === 0 ? (
          <p className="p-4 text-sm text-content-tertiary">{t("noCandidate")}</p>
        ) : (
          <ul className="divide-y divide-edge-subtle">
            {candidates.data.map((candidate) => (
              <CandidateRow key={candidate.userId} candidate={candidate} picked={isPicked?.(candidate.userId) ?? false} renderControls={renderControls} />
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

function CandidateRow({ candidate, picked, renderControls }: { candidate: AdminFamilyCandidateDto; picked: boolean } & Pick<CandidateSearchProps, "renderControls">) {
  const { t } = useTranslation("familyAdmin");
  const nameId = useId();
  const place = candidate.family
    ? candidate.family.role === "owner"
      ? t("inFamily_owner")
      : t("inFamily_member", { name: candidate.family.ownerName })
    : candidate.isAdministrator
      ? t("administrator")
      : null;
  return (
    <li className={`flex flex-wrap items-center gap-3 px-3 py-2.5 ${picked ? "bg-accent/10" : ""} ${candidate.family ? "opacity-60" : ""}`}>
      <UserAvatar userId={candidate.userId} name={candidate.name} hasAvatar={candidate.imageTag !== null} imageTag={candidate.imageTag} size={32} />
      <div className="min-w-0 flex-1">
        <p id={nameId} className="truncate text-sm font-medium text-content-primary">{candidate.name}</p>
        {place && <p className="truncate text-xs text-content-tertiary">{place}</p>}
      </div>
      {renderControls(candidate, nameId)}
    </li>
  );
}
