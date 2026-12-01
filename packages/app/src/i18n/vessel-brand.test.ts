import { describe, expect, it } from "vitest";
import { ar } from "./resources/ar";
import { en } from "./resources/en";
import { es } from "./resources/es";
import { fr } from "./resources/fr";
import { ja } from "./resources/ja";
import { ko } from "./resources/ko";
import { ptBR } from "./resources/pt-BR";
import { ru } from "./resources/ru";
import { zhCN } from "./resources/zh-CN";

// Vessel fork (docs/vessel/adr-0001-fork-paseo.md): the UI says "Vessel". Upstream merges
// bring new strings that say "Paseo"; this test names them so the merge rebrands them.
// Only the About attribution row may say Paseo (Apache-2.0 credit).
const ATTRIBUTION_KEYS = new Set(["settings.about.basedOn", "settings.about.basedOnHint"]);
// Identifiers shared with Paseo installs (project config file, script env var) stay.
const SHARED_IDENTIFIERS = /paseo\.json|\$PASEO_[A-Z_]+/g;

function flattenStrings(value: unknown, prefix = ""): [string, string][] {
  if (typeof value === "string") {
    return [[prefix, value]];
  }
  if (typeof value !== "object" || value === null) {
    return [];
  }
  return Object.entries(value).flatMap(([key, child]) =>
    flattenStrings(child, prefix ? `${prefix}.${key}` : key),
  );
}

const locales = { ar, en, es, fr, ja, ko, ptBR, ru, zhCN };

function namesPaseoOutsideAttribution([key, text]: [string, string]): boolean {
  return !ATTRIBUTION_KEYS.has(key) && /paseo/i.test(text.replace(SHARED_IDENTIFIERS, ""));
}

function localeOffenders(locale: string, resources: unknown): string[] {
  return flattenStrings(resources)
    .filter(namesPaseoOutsideAttribution)
    .map(([key, text]) => `${locale}.${key}: ${text}`);
}

describe("Vessel brand in translation resources", () => {
  it("names Paseo only in the attribution row", () => {
    const offenders = Object.entries(locales).flatMap(([locale, resources]) =>
      localeOffenders(locale, resources),
    );
    expect(offenders).toEqual([]);
  });

  it("keeps the attribution row in every language", () => {
    for (const resources of Object.values(locales)) {
      expect(resources.settings.about.basedOn).toContain("Paseo");
      expect(resources.settings.about.basedOnHint).toContain("Apache-2.0");
    }
  });
});
