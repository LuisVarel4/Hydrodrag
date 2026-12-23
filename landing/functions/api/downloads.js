// GET /api/downloads -> { "total": 123 }
//
// Cloudflare Pages Function: total downloads of the app over every GitHub
// release. Runs on the server, so visitors' browsers never contact GitHub.
//
// Optional settings (Cloudflare: project > Settings > Variables and Secrets):
//   GITHUB_TOKEN        secret; raises GitHub's rate limit. Needs no permissions.
//   PUBLIC_GITHUB_REPO  "owner/repo", if it isn't the default below.

const DEFAULT_REPO = "LuisVarel4/Hydrodrag";
const FRESH_S = 60 * 60;
/** After a failed request, wait this long before asking GitHub again. */
const RETRY_S = 5 * 60;
/** The last good total is kept this long, to serve while GitHub doesn't answer. */
const KEEP_S = 30 * 24 * 60 * 60;

async function fetchPage(repo, page, token) {
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "hydrodrag-landing" };
  if (token) headers.Authorization = `Bearer ${token}`;
  const url = `https://api.github.com/repos/${repo}/releases?per_page=100&page=${page}`;
  const res = await fetch(url, { headers, signal: AbortSignal.timeout(8000) });
  // An expired token shouldn't break the counter: try again without it.
  if (res.status === 401 && token) return fetchPage(repo, page, "");
  if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
  return res.json();
}

async function countDownloads(repo, token) {
  let total = 0;
  for (let page = 1; page <= 10; page++) {
    const releases = await fetchPage(repo, page, token);
    for (const release of releases) {
      for (const asset of release.assets) {
        // App files only, not SHA256SUMS.txt.
        if (asset.name.startsWith("hydrodrag-")) total += asset.download_count;
      }
    }
    if (releases.length < 100) break;
  }
  return total;
}

const reply = (body, maxAge, status = 200) =>
  new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "Cache-Control": maxAge ? `public, max-age=${maxAge}` : "no-store",
    },
  });

export async function onRequestGet({ request, env, waitUntil }) {
  const cache = caches.default;
  // Fixed keys, so a query string can't get around the cache.
  const freshKey = new Request(new URL("/api/downloads", request.url));
  const lastGoodKey = new Request(new URL("/api/downloads/last-good", request.url));

  const cached = await cache.match(freshKey);
  if (cached) return cached;

  try {
    const total = await countDownloads(env.PUBLIC_GITHUB_REPO || DEFAULT_REPO, env.GITHUB_TOKEN);
    const res = reply({ total }, FRESH_S);
    waitUntil(Promise.all([cache.put(freshKey, res.clone()), cache.put(lastGoodKey, reply({ total }, KEEP_S))]));
    return res;
  } catch (err) {
    console.error("downloads:", err.message);
    const lastGood = await cache.match(lastGoodKey);
    if (!lastGood) return reply({ error: "unavailable" }, 0, 503);
    const res = reply(await lastGood.json(), RETRY_S);
    waitUntil(cache.put(freshKey, res.clone()));
    return res;
  }
}
