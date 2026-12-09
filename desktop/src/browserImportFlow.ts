// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

import type { BrowserImportReport, BrowserProfile, Origin, Persona, Profile } from "./api";

export type BrowserImportResult = {
  name: string;
  created: boolean;
  ok: boolean;
  report?: BrowserImportReport;
  error?: string;
};

export interface BrowserImportPort {
  saveProfile(profile: unknown, origin: Origin): Promise<{ id: string }>;
  importBrowser(profileId: string, path: string): Promise<BrowserImportReport>;
}

function nextName(sourceName: string, used: Set<string>): string {
  const base = sourceName.trim() || "Imported profile";
  let candidate = base;
  for (let suffix = 2; used.has(candidate.toLowerCase()); suffix++) {
    candidate = `${base} (${suffix})`;
  }
  used.add(candidate.toLowerCase());
  return candidate;
}

function pickPersona(personas: Persona[], hostOs: string | null, random: () => number): string {
  const compatible = hostOs ? personas.filter((p) => p.os.startsWith(hostOs)) : [];
  const pool = compatible.length > 0 ? compatible : personas;
  const total = pool.reduce((sum, p) => sum + p.weight, 0);
  let draw = random() * total;
  for (const persona of pool) {
    draw -= persona.weight;
    if (draw <= 0) return persona.id;
  }
  return pool[pool.length - 1]?.id ?? "";
}

/** Create one fresh local profile per source and copy only data that travels. */
export async function copyBrowserProfiles(
  profiles: BrowserProfile[],
  sourceLabel: string,
  projectId: string | null,
  existing: Profile[],
  personas: Persona[],
  hostOs: string | null,
  port: BrowserImportPort,
  onProgress: (done: number, total: number) => void,
  describeError: (error: unknown) => string,
  random: () => number = Math.random,
): Promise<BrowserImportResult[]> {
  if (personas.length === 0) throw new Error("No fingerprint devices are available on this computer.");

  const usedNames = new Set(existing.map((p) => p.name.trim().toLowerCase()));
  const rows: BrowserImportResult[] = [];
  for (let i = 0; i < profiles.length; i++) {
    const source = profiles[i];
    const name = nextName(source.name || source.dir, usedNames);
    let created = false;
    try {
      const profile = await port.saveProfile({
        id: "",
        project_id: projectId,
        name,
        notes: `Imported from ${sourceLabel}`,
        status: "",
        tags: [],
        persona_id: pickPersona(personas, hostOs, random),
        fp_seed: 0,
        proxy: null,
        proxy_id: null,
        timezone: null,
        languages: null,
        start_urls: [],
        blocklists: [],
      }, "local");
      created = true;
      const report = await port.importBrowser(profile.id, source.path);
      rows.push({ name, created: true, ok: true, report });
    } catch (error) {
      rows.push({ name, created, ok: false, error: describeError(error) });
    }
    onProgress(i + 1, profiles.length);
  }
  return rows;
}
