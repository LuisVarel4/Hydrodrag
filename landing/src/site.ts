// Build-time site constants. Only import this from .astro frontmatter (it reads files).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

/** GitHub "owner/repo". Set PUBLIC_GITHUB_REPO when building; CI does it automatically. */
export const REPO: string = import.meta.env.PUBLIC_GITHUB_REPO || "LuisVarel4/Hydrodrag";
export const REPO_URL = `https://github.com/${REPO}`;
export const RELEASES_URL = `${REPO_URL}/releases`;
/** A file from the newest release. GitHub redirects this to the latest tag's asset. */
export const latestDownload = (asset: string) => `${RELEASES_URL}/latest/download/${asset}`;

/** The desktop systems Hydrodrag ships for, in the order the page lists them. */
export const OSES = ["windows", "linux", "macos"] as const;
export type Os = (typeof OSES)[number];
export const OS_NAMES: Record<Os, string> = { windows: "Windows", linux: "Linux", macos: "macOS" };

/**
 * Release file names, fixed by .github/workflows/release.yml. `main` is what the
 * big button downloads; `alt` is the other format, if there is one.
 */
export const ASSETS = {
  windows: { main: "hydrodrag-setup-windows-x64.exe", alt: "hydrodrag-windows-x64.zip" },
  linux: { main: "hydrodrag-linux-x86_64.AppImage", alt: "hydrodrag-linux-x64.tar.gz" },
  macos: { main: "hydrodrag-macos-universal.dmg", alt: null },
} as const satisfies Record<Os, { main: string; alt: string | null }>;

export const CONTACT = {
  // Split so the address isn't sitting in the HTML for scrapers; joined by a script.
  emailUser: "luisvarela2002",
  emailDomain: "gmail.com",
  github: "https://github.com/LuisVarel4",
  linkedin: "https://www.linkedin.com/in/luisvare-la/",
  web: "https://web.luisvarela.dev",
};

/** The download counter stays hidden until the app has this many downloads. */
export const MIN_DOWNLOADS_SHOWN = 100;

/** App version, read from the Rust workspace so the page never goes stale. */
export const VERSION: string = (() => {
  try {
    const toml = readFileSync(resolve(process.cwd(), "../Cargo.toml"), "utf8");
    return toml.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "";
  } catch {
    return "";
  }
})();
