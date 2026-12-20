// Reads the repository's LICENSE at build time and turns it into HTML, so the
// /license page can never drift from the file that actually governs the code.
// Only import this from .astro frontmatter (it reads files).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const raw = readFileSync(resolve(process.cwd(), "../LICENSE"), "utf8").replace(/\r\n/g, "\n");

// The file is: a short plain-English preamble, a "---" line, then the PolyForm text.
// The page writes its own (translated) preamble, so only the parts below are used.
const [preamble, body = ""] = raw.split(/\n---\n/);

/** "Copyright (c) 2026 ..." from the "Required Notice:" line. */
export const REQUIRED_NOTICE: string = preamble.match(/^Required Notice:\s*(.+)$/m)?.[1]?.trim() ?? "";

const escape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

/** The small subset of Markdown the PolyForm text uses. */
function inline(text: string): string {
  return escape(text)
    .replace(/&lt;(https?:\/\/[^&\s]+)&gt;/g, '<a href="$1" rel="noopener">$1</a>')
    .replace(/\[([^\]]+)\]\((#[a-z0-9-]+)\)/g, '<a href="$2">$1</a>')
    .replace(/\*\*\*(.+?)\*\*\*/g, "<strong><em>$1</em></strong>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/`([^`]+)`/g, "<code>$1</code>");
}

/** The PolyForm license text as HTML. Section ids match its own #anchors. */
export const LICENSE_HTML: string = body
  .trim()
  .split(/\n{2,}/)
  .map((block) => {
    const b = block.trim();
    if (b.startsWith("## ")) {
      const title = b.slice(3);
      return `<h3 id="${slug(title)}">${inline(title)}</h3>`;
    }
    if (b.startsWith("# ")) return `<h2>${inline(b.slice(2))}</h2>`;
    if (b.startsWith("> ")) return `<blockquote><p>${inline(b.replace(/^> ?/gm, ""))}</p></blockquote>`;
    return `<p>${inline(b.replace(/\n/g, " "))}</p>`;
  })
  .join("\n");
