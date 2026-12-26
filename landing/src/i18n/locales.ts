// Languages the site is published in. English lives at the root (/license),
// the others under a prefix (/es/license). Pages pick one at build time; the
// inline script in Base.astro sends first-time visitors to their browser's language.

export const LOCALES = ["en", "es", "de", "fr", "it"] as const;
export type Lang = (typeof LOCALES)[number];
export const DEFAULT_LANG: Lang = "en";

/** Each language named in itself, for the language menu. */
export const LANG_NAMES: Record<Lang, string> = {
  en: "English",
  es: "Español",
  de: "Deutsch",
  fr: "Français",
  it: "Italiano",
};

/** Open Graph locale codes (language_TERRITORY). */
export const OG_LOCALES: Record<Lang, string> = {
  en: "en_US",
  es: "es_ES",
  de: "de_DE",
  fr: "fr_FR",
  it: "it_IT",
};

/** Key the visitor's explicit choice is kept under in localStorage. */
export const LANG_STORAGE_KEY = "hydrodrag-lang";

/** Site paths that exist in every language. The sitemap lists all of them. */
export const SITE_PATHS = ["/", "/license", "/term-and-conditions"] as const;
export type SitePath = (typeof SITE_PATHS)[number];

/** The URL of `path` in `lang`: "/license" -> "/es/license", "/" -> "/es". */
export function localePath(lang: Lang, path: SitePath): string {
  if (lang === DEFAULT_LANG) return path;
  return path === "/" ? `/${lang}` : `/${lang}${path}`;
}

/** getStaticPaths for the prefixed (non-default) languages. */
export function prefixedPaths() {
  return LOCALES.filter((l) => l !== DEFAULT_LANG).map((lang) => ({ params: { lang } }));
}

/** A number in the language's own format: 0.6 -> "0,6" in Spanish. */
export function num(lang: Lang, value: number, digits = 1): string {
  return new Intl.NumberFormat(lang, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);
}

/** A whole percentage in the language's format: 18 -> "18 %" in French. */
export function pct(lang: Lang, percent: number): string {
  return new Intl.NumberFormat(lang, { style: "percent", maximumFractionDigits: 0 }).format(percent / 100);
}

/** A signed whole percentage in the language's format: 18 -> "+18 %" in French. */
export function signedPct(lang: Lang, percent: number): string {
  return new Intl.NumberFormat(lang, { style: "percent", signDisplay: "always", maximumFractionDigits: 0 }).format(
    percent / 100,
  );
}
