// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

import { useEffect, useState } from "react";
import { api, type Profile, type SiteVisit } from "../api";
import { useI18n } from "../i18n";

export function ProfileHistory({ profile, onClose }: { profile: Profile; onClose: () => void }) {
  const { t, say, resolved } = useI18n();
  const [visits, setVisits] = useState<SiteVisit[] | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<unknown>(null);
  const [attempt, setAttempt] = useState(0);
  const [confirming, setConfirming] = useState<string | null>(null);
  const [clearing, setClearing] = useState<string | null>(null);
  const [clearedOrigins, setClearedOrigins] = useState<Set<string>>(() => new Set());
  const [clearErrors, setClearErrors] = useState<Record<string, string>>({});

  useEffect(() => {
    let active = true;
    setBusy(true);
    setError(null);
    void api.profileHistory(profile.id, profile.origin).then(
      (result) => { if (active) setVisits(result); },
      (reason) => { if (active) setError(reason ?? new Error("The history request failed.")); },
    ).finally(() => { if (active) setBusy(false); });
    return () => { active = false; };
  }, [profile.id, attempt]);

  const clearSiteData = async (origin: string) => {
    setClearing(origin);
    setClearErrors((previous) => ({ ...previous, [origin]: "" }));
    try {
      await api.clearSiteData(profile.id, origin, profile.origin);
      setClearedOrigins((previous) => new Set(previous).add(origin));
      setConfirming(null);
    } catch (reason) {
      setClearErrors((previous) => ({ ...previous, [origin]: say(reason) }));
    } finally {
      setClearing(null);
    }
  };

  return (
    <div className="scrim" onMouseDown={(event) => !clearing && event.target === event.currentTarget && onClose()}>
      <div className="modal profileHistoryModal" role="dialog" aria-modal="true" aria-labelledby="profile-history-title">
        <div className="modalHead">
          <h2 id="profile-history-title">{t("history.title", { name: profile.name })}</h2>
        </div>
        <div className="profileHistoryBody">
          <p className="hint">{t("history.hint")}</p>
          <p className="hint small">{t("history.launchHint")}</p>
          {profile.origin === "team" && <p className="hint small">{t("history.teamSyncHint")}</p>}
          {busy && <p role="status">{t("ck.working")}</p>}
          {!busy && error !== null && (
            <div className="profileHistoryError" role="alert">
              <p>{t("history.error")}</p>
              <p className="muted small">{say(error)}</p>
              <button onClick={() => setAttempt((value) => value + 1)}>{t("history.retry")}</button>
            </div>
          )}
          {!busy && error === null && visits?.length === 0 && <p className="empty">{t("history.empty")}</p>}
          {!busy && error === null && visits && visits.length > 0 && (
            <div className="profileHistoryList" role="list" aria-label={t("history.title", { name: profile.name })}>
              {visits.map((visit, index) => (
                <article className="profileHistoryRow" key={`${visit.origin}-${visit.last_visit_ms}-${index}`} role="listitem">
                  <div className="profileHistoryMain">
                    <a href={visit.origin} target="_blank" rel="noreferrer" title={visit.origin}>{visit.origin}</a>
                    {visit.title && <span className="muted small profileHistoryPageTitle">{visit.title}</span>}
                  </div>
                  <div className="profileHistoryMeta muted small">
                    <span>{t("history.visits", { n: visit.visit_count })}</span>
                    <time dateTime={new Date(visit.last_visit_ms).toISOString()}>
                      {new Intl.DateTimeFormat(resolved, { dateStyle: "medium", timeStyle: "short" }).format(visit.last_visit_ms)}
                    </time>
                  </div>
                  <div className="profileHistoryActions">
                    <button
                      className="ghost danger"
                      disabled={busy || clearing !== null}
                      onClick={() => {
                        setClearErrors((previous) => ({ ...previous, [visit.origin]: "" }));
                        setConfirming(confirming === visit.origin ? null : visit.origin);
                      }}
                    >
                      {t("history.clear")}
                    </button>
                  </div>
                  {confirming === visit.origin && (
                    <div className="profileHistoryConfirm" role="group" aria-label={t("history.confirmTitle", { origin: visit.origin })}>
                      <strong>{t("history.confirmTitle", { origin: visit.origin })}</strong>
                      <p>{t("history.confirmBody")}</p>
                      <p className="hint small">{t("history.cacheNote")}</p>
                      {clearErrors[visit.origin] && (
                        <p className="error" role="alert">{t("history.clearError")}: {clearErrors[visit.origin]}</p>
                      )}
                      <div className="profileHistoryConfirmActions">
                        <button disabled={clearing !== null} onClick={() => setConfirming(null)}>{t("history.cancel")}</button>
                        <button
                          className="danger"
                          disabled={clearing !== null}
                          onClick={() => void clearSiteData(visit.origin)}
                        >
                          {clearing === visit.origin ? t("ck.working") : t("history.confirm")}
                        </button>
                      </div>
                    </div>
                  )}
                  {clearedOrigins.has(visit.origin) && confirming !== visit.origin && (
                    <p className="profileHistoryCleared" role="status">{t("history.cleared")}</p>
                  )}
                </article>
              ))}
            </div>
          )}
        </div>
        <div className="modalFoot">
          <span className="spacer" />
          <button disabled={clearing !== null} onClick={onClose}>{t("ui.close")}</button>
        </div>
      </div>
    </div>
  );
}
