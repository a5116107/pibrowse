// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

import { useEffect, useMemo, useState } from "react";
import { api, type BrowserProfile, type BrowserSource } from "../api";
import { useI18n } from "../i18n";
import { hostOs } from "./ProfileDialog";
import { copyBrowserProfiles } from "../browserImportFlow";

export type BrowserImportBridge = Pick<
  typeof api,
  "browserSources" | "profiles" | "personas" | "saveProfile" | "importBrowser"
>;

type ImportRow = {
  name: string;
  created: boolean;
  ok: boolean;
  files?: number;
  bytes?: number;
  cookiesSkipped?: number;
  error?: string;
};

function size(bytes: number): string {
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  const mb = bytes / (1024 * 1024);
  return `${mb < 10 ? mb.toFixed(1) : Math.round(mb)} MB`;
}

/** Import portable Chromium data into new local profiles.
 *
 * Source profiles are never modified. Cookies and saved passwords stay out of
 * the copy because Chromium encrypts them with the source browser's OS key;
 * the agent returns the skipped count so the result is visible next to the
 * created profile instead of becoming a silent signed-out import.
 */
export function BrowserImport({
  projectId,
  onDone,
  onClose,
  bridge = api,
}: {
  projectId: string | null;
  onDone: (created: number) => void;
  onClose: () => void;
  bridge?: BrowserImportBridge;
}) {
  const { t, say } = useI18n();
  const c = {
    title: t("browserImport.button"),
    why: t("browserImport.why"),
    browser: t("browserImport.browser"),
    profile: t("csv.f.name"),
    scan: t("bar.refresh"),
    none: t("browserImport.empty"),
    all: t("browserImport.all"),
    go: t("browserImport.go"),
    done: t("csv.done"),
    skipped: t("browserImport.skipped"),
    cancel: t("ui.cancel"),
    close: t("ui.close"),
  };

  const [sources, setSources] = useState<BrowserSource[]>([]);
  const [sourceKind, setSourceKind] = useState("");
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [progress, setProgress] = useState<{ done: number; total: number } | null>(null);
  const [rows, setRows] = useState<ImportRow[] | null>(null);

  const source = sources.find((x) => x.kind === sourceKind) ?? sources[0] ?? null;
  const profiles = source?.profiles ?? [];
  const selected = useMemo(() => profiles.filter((p) => picked.has(p.path)), [profiles, picked]);

  const scan = async () => {
    setBusy(true);
    setError(null);
    setRows(null);
    try {
      const got = await bridge.browserSources();
      setSources(got);
      const next = got.find((x) => x.kind === sourceKind) ?? got[0];
      setSourceKind(next?.kind ?? "");
      setPicked(new Set((next?.profiles ?? []).map((p) => p.path)));
    } catch (e) {
      setError(say(e));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    void scan();
  }, []);

  const chooseSource = (kind: string) => {
    setSourceKind(kind);
    const next = sources.find((x) => x.kind === kind);
    setPicked(new Set((next?.profiles ?? []).map((p) => p.path)));
    setRows(null);
  };

  const toggle = (profile: BrowserProfile) => {
    setPicked((old) => {
      const next = new Set(old);
      if (next.has(profile.path)) next.delete(profile.path);
      else next.add(profile.path);
      return next;
    });
  };

  const run = async () => {
    if (selected.length === 0) return;
    setBusy(true);
    setError(null);
    setRows(null);
    setProgress({ done: 0, total: selected.length });
    let createdCount = 0;
    try {
      const [existing, availablePersonas] = await Promise.all([
        bridge.profiles(undefined, "local"),
        bridge.personas(),
      ]);
      const result = await copyBrowserProfiles(
        selected,
        source?.label ?? "Chromium",
        projectId,
        existing,
        availablePersonas,
        hostOs(),
        bridge,
        (done, total) => setProgress({ done, total }),
        say,
      );
      createdCount = result.filter((row) => row.created).length;
      setRows(result.map((row) => ({
        name: row.name,
        created: row.created,
        ok: row.ok,
        files: row.report?.files,
        bytes: row.report?.bytes,
        cookiesSkipped: row.report?.cookies_skipped,
        error: row.error,
      })));
    } catch (e) {
      setError(say(e));
    }
    setBusy(false);
    if (createdCount > 0) onDone(createdCount);
  };

  const allSelected = profiles.length > 0 && profiles.every((p) => picked.has(p.path));
  const created = rows?.filter((x) => x.created).length ?? 0;
  const skipped = rows?.reduce((n, x) => n + (x.cookiesSkipped ?? 0), 0) ?? 0;

  return (
    <div className="scrim" onMouseDown={(e) => e.target === e.currentTarget && !busy && onClose()}>
      <div className="modal" style={{ height: "auto", maxHeight: "90vh", width: 760, maxWidth: "calc(100vw - 24px)" }} role="dialog" aria-modal="true">
        <div className="modalHead"><h2>{c.title}</h2></div>
        <div className="form" style={{ paddingTop: "var(--s-5)", overflowY: "auto" }}>
          <p className="hint">{c.why}</p>
          <div className="field">
            <label htmlFor="browser-import-source">{c.browser}</label>
            <div>
              {sources.length > 0 && (
                <select id="browser-import-source" disabled={busy} value={source?.kind ?? ""} onChange={(e) => chooseSource(e.target.value)}>
                  {sources.map((item) => <option key={item.kind} value={item.kind}>{item.label} ({item.profiles.length})</option>)}
                </select>
              )}
              <button className="ghost" disabled={busy} onClick={() => void scan()}>{c.scan}</button>
            </div>
          </div>
          {busy && !progress && sources.length === 0 && <p className="hint">{t("bp.working")}</p>}
          {sources.length === 0 && !busy && <p className="hint">{c.none}</p>}
          {profiles.length > 0 && (
            <div className="field">
              <label>{c.profile}</label>
              <div className="tableWrap" style={{ maxHeight: 300 }}>
                <table className="grid">
                  <thead><tr><th><input aria-label={c.all} type="checkbox" disabled={busy} checked={allSelected} onChange={() => setPicked(allSelected ? new Set() : new Set(profiles.map((p) => p.path)))} /></th><th>{c.profile}</th></tr></thead>
                  <tbody>{profiles.map((item) => <tr key={item.path}>
                    <td><input type="checkbox" aria-label={item.name} disabled={busy} checked={picked.has(item.path)} onChange={() => toggle(item)} /></td>
                    <td>{item.name}<div className="muted small mono">{item.dir}</div></td>
                  </tr>)}</tbody>
                </table>
              </div>
            </div>
          )}
          {progress && busy && <p className="hint">{t("csv.progress", { done: progress.done, total: progress.total })}</p>}
          {rows && (
            <div className="notice" style={{ display: "block" }}>
              {c.done.replace("{n}", String(created))}
              {skipped > 0 && <p className="hint">{c.skipped.replace("{n}", String(skipped))}</p>}
              <ul className="small" style={{ margin: "var(--s-2) 0 0", paddingLeft: 18 }}>
                {rows.map((row, i) => <li key={`${row.name}-${i}`}>
                  {row.ok ? `${row.name}: ${t("browserImport.copied", { n: row.files ?? 0, size: size(row.bytes ?? 0) })}` : `${row.name}: ${t("browserImport.failed", { error: row.error ?? "" })}`}
                </li>)}
              </ul>
            </div>
          )}
          {error && <p className="error">{error}</p>}
        </div>
        <div className="modalFoot">
          <div className="spacer" />
          <button className="ghost" disabled={busy} onClick={onClose}>{rows ? c.close : c.cancel}</button>
          {!rows && <button className="primary" disabled={busy || selected.length === 0} onClick={() => void run()}>{c.go.replace("{n}", String(selected.length))}</button>}
        </div>
      </div>
    </div>
  );
}
