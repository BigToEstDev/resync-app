import { describe, expect, it } from "vitest";

import { resources } from "./resources";

// Every language has the same namespaces and the same keys as English - a string added to one file only
// fails here, not on the screen of a user
describe("locales", () => {
  const english = resources.en;

  for (const [language, namespaces] of Object.entries(resources)) {
    it(`${language} has the namespaces of en`, () => {
      expect(Object.keys(namespaces).sort()).toEqual(Object.keys(english).sort());
    });

    for (const [namespace, strings] of Object.entries(english)) {
      it(`${language}/${namespace} has the keys of en, none empty`, () => {
        const translated = (namespaces as Record<string, Record<string, string>>)[namespace];
        expect(Object.keys(translated).sort()).toEqual(Object.keys(strings).sort());
        Object.values(translated).forEach((text) => expect(text.trim()).not.toBe(""));
      });
    }
  }
});
