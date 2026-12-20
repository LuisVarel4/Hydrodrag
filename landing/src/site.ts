// Build-time site constants. Only import this from .astro frontmatter (it reads files).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

/** GitHub "owner/repo". Set PUBLIC_GITHUB_REPO when building; CI does it automatically. */
export const REPO: string = import.meta.env.PUBLIC_GITHUB_REPO || "LuisVarel4/Hydrodrag";
export const REPO_URL = `https://github.com/${REPO}`;
export const RELEASES_URL = `${REPO_URL}/releases`;
export const INSTALLER_URL = `${RELEASES_URL}/latest/download/hydrodrag-setup-windows-x64.exe`;
export const ZIP_URL = `${RELEASES_URL}/latest/download/hydrodrag-windows-x64.zip`;
export const LICENSE_URL = `${REPO_URL}/blob/main/LICENSE`;

export const CONTACT = {
  // Split so the address isn't sitting in the HTML for scrapers; joined by a script.
  emailUser: "luisvarela2002",
  emailDomain: "gmail.com",
  github: "https://github.com/LuisVarel4",
  linkedin: "https://www.linkedin.com/in/luisvare-la/",
};

/** App version, read from the Rust workspace so the page never goes stale. */
export const VERSION: string = (() => {
  try {
    const toml = readFileSync(resolve(process.cwd(), "../Cargo.toml"), "utf8");
    return toml.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "";
  } catch {
    return "";
  }
})();
