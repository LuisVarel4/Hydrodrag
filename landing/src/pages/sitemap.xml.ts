// /sitemap.xml: every page in every language, each with its translations. Built
// from SITE_PATHS and LOCALES, with the same URLs as the canonical links in Base.astro.
import type { APIRoute } from "astro";
import { LOCALES, SITE_PATHS, localePath } from "../i18n";

export const GET: APIRoute = ({ site }) => {
  const urls = SITE_PATHS.flatMap((path) => {
    const alternates = [
      ...LOCALES.map((l) => ({ hreflang: l as string, href: new URL(localePath(l, path), site).href })),
      { hreflang: "x-default", href: new URL(path, site).href },
    ]
      .map((a) => `    <xhtml:link rel="alternate" hreflang="${a.hreflang}" href="${a.href}"/>\n`)
      .join("");
    return LOCALES.map((l) => `  <url>\n    <loc>${new URL(localePath(l, path), site)}</loc>\n${alternates}  </url>\n`);
  });
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls.join("")}</urlset>\n`,
    { headers: { "Content-Type": "application/xml" } },
  );
};
