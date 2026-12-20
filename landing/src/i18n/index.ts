import { en, type Dict } from "./en";
import { es } from "./es";
import { de } from "./de";
import { fr } from "./fr";
import { it } from "./it";
import type { Lang } from "./locales";

export * from "./locales";
export type { Dict };

const DICTS: Record<Lang, Dict> = { en, es, de, fr, it };

/** The strings for a language. */
export const useT = (lang: Lang): Dict => DICTS[lang];
