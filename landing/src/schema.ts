// Schema.org structured data for the home page. Everything here repeats what
// the page says, from the same strings, so the two can't drift apart.
import { CONTACT, OSES, RELEASES_URL, REPO_URL, VERSION } from "./site";
import { localePath, useT, type Lang } from "./i18n";

export function homeSchema(lang: Lang, faq: { q: string; a: string }[], site: URL): object[] {
  const t = useT(lang);
  const abs = (path: string) => new URL(path, site).href;
  const page = abs(localePath(lang, "/"));
  const author = { "@id": abs("/#author") };

  return [
    {
      "@type": "WebSite",
      "@id": abs("/#website"),
      name: "Hydrodrag",
      url: abs("/"),
      publisher: author,
    },
    {
      "@type": "Person",
      "@id": author["@id"],
      name: "Luis Varela",
      url: CONTACT.web,
      sameAs: [CONTACT.github, CONTACT.linkedin],
    },
    {
      "@type": "SoftwareApplication",
      "@id": abs("/#app"),
      name: "Hydrodrag",
      description: t.meta.description,
      url: page,
      applicationCategory: "SportsApplication",
      operatingSystem: "Windows 10, Windows 11, Linux, macOS 11 or later",
      ...(VERSION && { softwareVersion: VERSION }),
      // The app's own interface, not this page.
      inLanguage: "en",
      featureList: t.appShot.notes.map((n) => `${n.title}: ${n.text}`),
      image: abs("/og-image.png"),
      screenshot: abs("/screenshot.png"),
      downloadUrl: `${RELEASES_URL}/latest`,
      installUrl: `${page}#download`,
      softwareRequirements: OSES.map((os) => t.download.systems[os]).join("; "),
      isAccessibleForFree: true,
      offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
      license: abs(localePath(lang, "/license")),
      sameAs: REPO_URL,
      author,
    },
    {
      "@type": "FAQPage",
      "@id": `${page}#faq`,
      url: page,
      inLanguage: lang,
      mainEntity: faq.map((f) => ({
        "@type": "Question",
        name: f.q,
        acceptedAnswer: { "@type": "Answer", text: f.a },
      })),
    },
  ];
}
