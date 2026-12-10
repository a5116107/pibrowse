// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

import { useState } from "react";
import { api } from "../api";
import { dictionary, useI18n } from "../i18n";

type Result = Awaited<ReturnType<typeof api.importProxies>>;

/** A supplier's block, pasted or fetched by an explicit extraction request.
 *
 *  Two hundred proxies arrive as text, in whichever shape the supplier prefers,
 *  and typing them one at a time is not a thing anyone does. The parser lives in
 *  Rust so the launcher, the agent and the CLI all read a line the same way —
 *  three parsers would be two of them being separately wrong.
 *
 *  What this screen owes the operator is the READING it took. `host:port:user:pass`
 *  and `user:pass:host:port` produce rows that look identical and exits that are
 *  not, so every saved line shows which shape matched, and every refused line
 *  shows its number and what was wrong with it. A silent drop is how someone
 *  later finds profiles pointing at nothing. */
export function ProxyPaste({
  onClose,
  onSaved,
}: {
  onClose: () => void;
  onSaved: () => void;
}) {
  const { t, say } = useI18n();
  const dict = dictionary();
  const [mode, setMode] = useState<"paste" | "api">("paste");
  const [text, setText] = useState("");
  const [prefix, setPrefix] = useState("");
  const [provider, setProvider] = useState<"1024proxy" | "bestgo">("1024proxy");
  const [region, setRegion] = useState("Rand");
  const [count, setCount] = useState(1);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<Result | null>(null);

  const lines = text.split("\n").filter((l) => {
    const s = l.trim();
    return s !== "" && !s.startsWith("#") && !s.startsWith("//");
  }).length;
  const validRegion = (provider === "1024proxy" && region.trim().toLowerCase() === "rand")
    || /^[a-z]{2}$/i.test(region.trim());
  const validCount = Number.isInteger(count) && count >= 1 && count <= 200;

  return (
    <div className="scrim" onMouseDown={(e) => !busy && e.target === e.currentTarget && onClose()}>
      <div className="modal" style={{ height: "auto", maxHeight: "88vh" }} role="dialog" aria-modal="true">
        <div className="modalHead">
          <h2>{t("pp.title")}</h2>
        </div>

        <div className="form" style={{ paddingTop: "var(--s-5)", overflowY: "auto" }}>
          {!result && (
            <div className="segmented" role="group" aria-label={t("pp.modeLabel")}>
              <button disabled={busy} aria-pressed={mode === "paste"} onClick={() => setMode("paste")}>{t("pp.modePaste")}</button>
              <button disabled={busy} aria-pressed={mode === "api"} onClick={() => setMode("api")}>{t("pp.modeApi")}</button>
            </div>
          )}
          {!result && (
            <>
              {mode === "paste" ? (
                <>
                  <div className="field">
                    <label htmlFor="pp-text">{t("pp.list")}</label>
                    <div>
                      <textarea
                        id="pp-text"
                        value={text}
                        autoFocus
                        spellCheck={false}
                        rows={10}
                        style={{ width: "100%", fontFamily: "var(--mono)", fontSize: 12 }}
                        placeholder={"1.2.3.4:8080:user:pass\nsocks5://user:pass@gw.provider.net:1080\n5.6.7.8:3128"}
                        onChange={(e) => setText(e.target.value)}
                      />
                      <p className="hint">{t("pp.formats")}</p>
                    </div>
                  </div>

                  {/* Said before the click, not after: someone pasting a list from a
                      supplier reasonably expects the proxies to have been tried. */}
                  <p className="hint">{t("pp.noCheck")}</p>
                </>
              ) : (
                <>
                  <div className="field">
                    <label htmlFor="pp-provider">{t("pp.provider")}</label>
                    <div>
                      <select
                        id="pp-provider"
                        value={provider}
                        disabled={busy}
                        onChange={(e) => {
                          const next = e.target.value as "1024proxy" | "bestgo";
                          setProvider(next);
                          setRegion(next === "1024proxy" ? "Rand" : "US");
                        }}
                      >
                        <option value="1024proxy">1024Proxy</option>
                        <option value="bestgo">BestGo</option>
                      </select>
                    </div>
                  </div>
                  <div className="field">
                    <label htmlFor="pp-region">{t("pp.region")}</label>
                    <div>
                      <input id="pp-region" value={region} maxLength={4} disabled={busy}
                        placeholder={provider === "1024proxy" ? "Rand / US / SG" : "US / SG / AL"}
                        onChange={(e) => setRegion(e.target.value)} />
                    </div>
                  </div>
                  <div className="field">
                    <label htmlFor="pp-count">{t("pp.count")}</label>
                    <div>
                      <input id="pp-count" type="number" min={1} max={200} step={1} value={count} disabled={busy}
                        onChange={(e) => setCount(Number(e.target.value))} />
                    </div>
                  </div>
                  {(!validRegion || !validCount) && <p className="warn">{t("pp.providerInput")}</p>}
                  <p className="hint">{t("pp.providerHint")}</p>
                  {provider === "bestgo" && <p className="warn">{t("pp.httpWarning")}</p>}
                </>
              )}

              <div className="field">
                <label htmlFor="pp-prefix">{t("pp.prefix")}</label>
                <div>
                  <input
                    id="pp-prefix"
                    value={prefix}
                    placeholder={t("pp.prefixPlaceholder")}
                    maxLength={128}
                    disabled={busy}
                    onChange={(e) => setPrefix(e.target.value)}
                  />
                  <p className="hint">{t("pp.prefixHint")}</p>
                </div>
              </div>
            </>
          )}

          {result && (
            <>
              <p>{t("pp.saved", { n: result.saved.length })}</p>
              {result.saved.length > 0 && (
                <table className="grid">
                  <thead>
                    <tr>
                      <th>{t("pp.line")}</th>
                      <th>{t("pp.address")}</th>
                      <th>{t("pp.readAs")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {result.saved.map((s) => (
                      <tr key={s.id}>
                        <td className="muted">{s.line}</td>
                        <td className="mono">
                          {s.host}:{s.port}
                        </td>
                        <td className="muted small">{t(`pp.shape.${s.shape}` as never)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {result.rejected.length > 0 && (
                <div className="settingsGroup">
                  <h2>{t("pp.rejected", { n: result.rejected.length })}</h2>
                  <ul className="hint" style={{ paddingLeft: "1.2em", lineHeight: 1.7 }}>
                    {result.rejected.map((r) => (
                      <li key={r.line}>
                        {/* The code is the parser's own name for the reason;
                            the English sentence it also sends is the fallback
                            for a reason nobody has translated yet. */}
                        {t("pp.lineN", { n: r.line })}:{" "}
                        {r.code && `pp.why.${r.code}` in dict
                          ? t(`pp.why.${r.code}` as never)
                          : r.error}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </>
          )}

          {error && <p className="error">{error}</p>}
        </div>

        <div className="modalFoot">
          <div className="spacer" />
          {result ? (
            <button
              className="primary"
              onClick={() => {
                onSaved();
                onClose();
              }}
            >
              {t("ui.done")}
            </button>
          ) : (
            <>
              <button disabled={busy} onClick={onClose}>{t("ui.cancel")}</button>
              <button
                className="primary"
                disabled={busy || (mode === "paste" ? lines === 0 : !validRegion || !validCount)}
                onClick={async () => {
                  setBusy(true);
                  setError(null);
                  try {
                    setResult(mode === "paste"
                      ? await api.importProxies(text, prefix.trim())
                      : await api.extractProxyProvider(provider, region, count, prefix.trim()));
                  } catch (e) {
                    setError(say(e));
                  } finally {
                    setBusy(false);
                  }
                }}
              >
                {busy ? t(mode === "paste" ? "pp.importing" : "pp.fetching")
                  : t(mode === "paste" ? "pp.import" : "pp.fetch", { n: mode === "paste" ? lines : count })}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
