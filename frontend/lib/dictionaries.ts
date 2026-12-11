// Server-side dictionary loading. Every user-facing string lives in dictionaries/*.json.
import type en from "@/dictionaries/en.json";
import type { Locale } from "./i18n";

export type Dictionary = typeof en;

// pt-BR is typed against en, so a key missing from it fails the build.
const dictionaries: Record<Locale, () => Promise<Dictionary>> = {
  en: () => import("@/dictionaries/en.json").then((module) => module.default),
  "pt-BR": () => import("@/dictionaries/pt-BR.json").then((module) => module.default),
};

export function getDictionary(locale: Locale): Promise<Dictionary> {
  return dictionaries[locale]();
}
