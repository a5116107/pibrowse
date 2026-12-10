import assert from "node:assert/strict";
import test from "node:test";
import { dictionary, languages, loadDictionary } from "../src/i18n.ts";

test("loads a requested language once and returns its translated dictionary", async () => {
  const [first, concurrent] = await Promise.all([
    loadDictionary("zh"),
    loadDictionary("zh"),
  ]);

  assert.strictEqual(first, concurrent);
  assert.equal(first["app.settings"], "设置");
  assert.equal((await loadDictionary("zh")), first);
  assert.equal(dictionary()["app.settings"], "Settings");
});

test("every supported interface language has a usable settings label", async () => {
  const choices = languages.filter((language) => language !== "system");
  const loaded = await Promise.all(choices.map((language) => loadDictionary(language)));

  assert.equal(loaded.length, choices.length);
  for (const [index, translations] of loaded.entries()) {
    assert.equal(typeof translations["app.settings"], "string");
    assert.ok(translations["app.settings"].trim().length > 0);
    if (choices[index] !== "en") {
      assert.notEqual(translations["app.settings"], "Settings", `${choices[index]} loaded English fallback`);
    }
  }
});
