// SPDX-License-Identifier: AGPL-3.0-or-later
import { test } from "node:test";
import assert from "node:assert/strict";
import { copyBrowserProfiles, type BrowserImportPort } from "../src/browserImportFlow.ts";
import type { BrowserProfile, BrowserImportReport, Persona, Profile } from "../src/api.ts";

const source = (name: string, dir: string): BrowserProfile => ({
  name,
  dir,
  path: `C:/Browser/User Data/${dir}`,
});

const personas = [
  { id: "win-a", os: "Windows 11", weight: 0.7 },
  { id: "mac-a", os: "macOS 15", weight: 0.3 },
] as Persona[];

test("imports to fresh local profiles, avoids name collisions and keeps the host OS", async () => {
  const saved: Record<string, unknown>[] = [];
  const copied: string[] = [];
  const progress: [number, number][] = [];
  const report: BrowserImportReport = { files: 12, bytes: 4096, cookies_skipped: 2 };
  const port: BrowserImportPort = {
    saveProfile: async (profile, origin) => {
      assert.equal(origin, "local");
      saved.push(profile as Record<string, unknown>);
      return { id: `new-${saved.length}` };
    },
    importBrowser: async (id, path) => {
      copied.push(`${id}:${path}`);
      return report;
    },
  };

  const result = await copyBrowserProfiles(
    [source("Work", "Default"), source("Work", "Profile 1")],
    "Google Chrome",
    "project-1",
    [{ id: "old", name: "Work" } as Profile],
    personas,
    "Windows",
    port,
    (done, total) => progress.push([done, total]),
    String,
    () => 0.99,
  );

  assert.deepEqual(saved.map((p) => p.name), ["Work (2)", "Work (3)"]);
  assert.ok(saved.every((p) => p.project_id === "project-1"));
  assert.ok(saved.every((p) => p.persona_id === "win-a"));
  assert.ok(saved.every((p) => p.fp_seed === 0 && p.proxy === null));
  assert.deepEqual(copied, [
    "new-1:C:/Browser/User Data/Default",
    "new-2:C:/Browser/User Data/Profile 1",
  ]);
  assert.deepEqual(progress, [[1, 2], [2, 2]]);
  assert.ok(result.every((row) => row.created && row.ok && row.report?.cookies_skipped === 2));
});

test("reports a partial profile and continues with the rest after a copy failure", async () => {
  let saved = 0;
  const port: BrowserImportPort = {
    saveProfile: async () => ({ id: `new-${++saved}` }),
    importBrowser: async (id) => {
      if (id === "new-1") throw new Error("source is locked");
      return { files: 1, bytes: 5, cookies_skipped: 0 };
    },
  };
  const result = await copyBrowserProfiles(
    [source("One", "Default"), source("Two", "Profile 1")],
    "Edge",
    null,
    [],
    personas,
    "Windows",
    port,
    () => {},
    (error) => (error as Error).message,
    () => 0,
  );

  assert.deepEqual(result.map((row) => [row.created, row.ok, row.error]), [
    [true, false, "source is locked"],
    [true, true, undefined],
  ]);
  assert.equal(saved, 2);
});

test("refuses an empty persona catalogue before creating profiles", async () => {
  let called = false;
  const port: BrowserImportPort = {
    saveProfile: async () => { called = true; return { id: "unused" }; },
    importBrowser: async () => ({ files: 0, bytes: 0, cookies_skipped: 0 }),
  };
  await assert.rejects(
    copyBrowserProfiles([source("Default", "Default")], "Chrome", null, [], [], "Windows", port, () => {}, String),
    /No fingerprint devices/,
  );
  assert.equal(called, false);
});
