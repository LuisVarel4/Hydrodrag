# Hydrodrag

See where a swimmer's drag comes from. Pose a 3D body in the water, set speed and depth, and a live heatmap shows which body parts create the most resistance. Or play a whole stroke and watch drag and propulsion change through the cycle.

- **Stroke cycles**: freestyle, backstroke, breaststroke, butterfly and the underwater dolphin kick, animated, with a timeline (play, scrub, 0.25×–1×) and drag and propulsion plotted through the cycle
- **Propulsion** shown in its own colour on the body, with cycle averages, peak drag and the cost of the recovery and breathing
- **Edit strokes**: move a joint slider to set a keyframe at the playhead, drag keyframes along the timeline, save and share strokes as JSON
- **Optional physics**: hand lift (sculling), added mass, and free speed (the swimmer speeds up and slows down through the cycle)
- **Compare two strokes**: pin one cycle and overlay it
- **Live drag heatmap** on the body surface, or coloured per segment
- **16-segment body** with anatomical joint limits (neck, upper and lower back, shoulders, elbows, wrists, hips, knees, ankles), mirror mode
- **Drag breakdown** per body part: form (pressure), wave, skin friction
- **Depth and wave drag**, swim speed with pace per 100 m, pitch / roll / yaw
- **Pin a reference** and compare every change in N and %
- **Your body**: height, mass and limb-length multipliers
- Drag-vs-speed curve, frontal area, CdA, power, lift and pitch moment
- Save / load scenarios as JSON

## Download

From [hydrodrag.luisvarela.dev](https://hydrodrag.luisvarela.dev) or the [latest release](../../releases/latest):

- **`hydrodrag-setup-windows-x64.exe`** (recommended): installs for your user only, with no admin rights needed. It adds Hydrodrag to the Start menu, so Windows search finds it, and can add a desktop shortcut. Uninstall from *Settings → Apps*.
- **`hydrodrag-windows-x64.zip`**: portable. Extract it anywhere and run `hydrodrag.exe`.
- **`hydrodrag-linux-x86_64.AppImage`** (Linux): one file that runs on most distros (glibc 2.35 or newer, so Ubuntu 22.04, Debian 12, Fedora 36 and later). Make it executable and run it: `chmod +x hydrodrag-linux-x86_64.AppImage && ./hydrodrag-linux-x86_64.AppImage`. Tools like Gear Lever or AppImageLauncher add it to your app menu.
- **`hydrodrag-linux-x64.tar.gz`** (Linux): the plain binary, with a `.desktop` file and icon if you want to install it yourself.
- **`hydrodrag-macos-universal.dmg`** (macOS 11 or newer, Apple silicon and Intel): open it and drag Hydrodrag into Applications.

The app isn't code-signed yet:

- **Windows**: SmartScreen may warn the first time. Click **More info → Run anyway**.
- **macOS**: the first time, right-click the app and choose **Open**, then **Open** again. Or try to open it, then go to *System Settings → Privacy & Security* and click **Open Anyway**.

Saved scenarios and strokes go to `%APPDATA%\Hydrodrag` on Windows, `~/.config/Hydrodrag` on Linux and `~/Library/Application Support/Hydrodrag` on macOS.

## Build from source

Requires [Rust](https://rustup.rs) (stable). On Windows you also need the Visual Studio C++ build tools. On macOS, the Xcode command line tools (`xcode-select --install`). On Linux, a C compiler and these libraries (Ubuntu / Debian names):

```sh
sudo apt install build-essential pkg-config libudev-dev libwayland-dev libxkbcommon-dev
```

Run these from the repository folder (the one with `Cargo.toml`), not its parent:

```sh
cd Hydrodrag
cargo run -p hydro_app --release      # the app
cargo test -p hydro_core --release    # physics tests
cargo run -p hydro_core --release --example bench   # solver timing + reference numbers
```

### Build the installer locally

Needs [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`):

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1
```

It writes `dist\hydrodrag-setup-windows-x64.exe` and `dist\hydrodrag-windows-x64.zip`.

### Build the Linux and macOS packages

```sh
bash packaging/linux/build-appimage.sh   # on Linux: dist/hydrodrag-linux-x86_64.AppImage and .tar.gz
bash packaging/macos/build-dmg.sh        # on a Mac: dist/hydrodrag-macos-universal.dmg
```

The Linux script downloads a pinned `appimagetool` and checks its hash. Build on the oldest distro you want to support: the binary needs its glibc or newer. The macOS script builds for Apple silicon and Intel, merges them with `lipo`, wraps the result in `Hydrodrag.app` and ad-hoc signs it.

To change the icon, edit and run `python packaging/make_icon.py`. It regenerates the `.ico` embedded in the exe, the window icon, the website favicon, the Linux `.png` and the macOS `.icns`.

## Controls

| Action | Input |
|---|---|
| Orbit | Left-drag in the 3D view |
| Pan | Right- or middle-drag |
| Zoom | Mouse wheel over the 3D view |
| Hide / show a side panel | The arrow button at its top edge, or H for both |
| Highlight a body part | Hover its row in *Where the drag comes from*, or a joint slider |
| Play / pause a stroke | Space, or the button under the 3D view |
| Step through the cycle | ← / → (Shift: bigger steps), or click and drag on the chart |
| Select / move a keyframe | Click / drag its diamond under the chart |
| Edit a keyframe | Move any joint or body-position slider while the playhead is on it (or anywhere: a keyframe is added there) |

`--stroke "Freestyle"` starts the app in stroke mode with that preset playing.

## The drag model

A real-time engineering estimate, **not CFD**. It's built for comparing poses; absolute values are approximate.

| Term | Model |
|---|---|
| Form (pressure) drag | Newtonian impact pressure `Cp = cos²θ` on windward surface the flow reaches, wake suction `−0.5·cos²θ` on exposed leeward surface. Shielding comes from a triangle-rasterized depth buffer along the flow. |
| Skin friction | ITTC-57 line `Cf = 0.075 / (log10 Re − 2)²` × (1 + k) form factor, on the tangential flow over the wetted area |
| Wave drag | Pressure drag × a Froude-number bump peaking near hull speed (Fr ≈ 0.45) × `exp(−depth / 0.2 m)` |
| Body | Segment lengths and masses from height and mass (Winter; de Leva 1996), at 1000 kg/m³ |

Calibration: a 1.85 m, 78 kg swimmer in tight streamline at 2.0 m/s and 0.6 m depth gets about 58 N, inside the 50–80 N range reported for elite passive drag. At the surface the same pose gets about 30% more. Constants are in `crates/hydro_core/src/drag.rs`.


### Strokes

A stroke is a list of keyframes `(phase, pose, body position)` through one cycle. Joint rotations are interpolated with a Catmull-Rom spline built from slerps, so joints move smoothly through the keyframes. Each frame is solved **quasi-steadily**: every surface sample sees the swim speed plus its own velocity from the animation (finite differences), and the same pressure and friction model as above gives drag where the water slows the body and **propulsion** where a surface pushes water backwards. Optional terms: flat-plate **hand lift** by angle of attack, **added mass** `−C_a·ρ·V·d(w·v⊥)/dt` on the limbs (zero on average over a cycle), and **free speed**, which integrates `m·dv/dt = F` until the cycle repeats. The whole cycle (96 phases) is analysed in the background in about 0.3 s.

Quasi-steady models ignore vortices and wakes, so they over-count the drag of fast limbs and under-count kick propulsion. Freestyle balances at about 1.6 m/s, close to real; the other strokes come out slower than real swimmers in free-speed mode. Read the curves for *where* drag and thrust happen, not as calibrated totals. `cargo run -p hydro_core --release --example strokes` prints the numbers for every preset.
## Project layout

```
crates/hydro_core   body model, kinematics, drag solver (no rendering; unit tested)
crates/hydro_app    Bevy + egui desktop app
landing/            landing page (Astro, deployed to Cloudflare Pages)
packaging/          app icon generator; Windows installer (Inno Setup), Linux AppImage, macOS .app / .dmg
.github/workflows   CI, tagged releases, landing deploy
```

## Releasing

```sh
git tag v0.2.0 && git push origin v0.2.0
```

The `release` workflow tests, then builds on Windows (installer and portable zip), Ubuntu 22.04 (AppImage and tar.gz) and macOS (universal dmg), and attaches all five files to a GitHub Release. The landing page's buttons point at `releases/latest/download/...`, so they always serve the newest version. Bump `version` in the root `Cargo.toml` before tagging; the installer, the Linux and macOS packages and the landing page all read it. The `ci` workflow builds on all three systems for every pull request.

## Landing page

`landing/` is an [Astro](https://astro.build) site:

```sh
cd landing
npm install
npm run dev        # http://127.0.0.1:4321
npm run build      # static output in landing/dist
```

The site is in English, Spanish, German, French and Italian. English lives at the root (`/`, `/license`, `/term-and-conditions`) and the others under a prefix (`/es/license`). On a first visit to an English URL the site switches to the browser's language if it has it; picking one from the language menu is remembered. All text is in `landing/src/i18n/`: `en.ts` is the source, and every other file is typed against it, so your editor flags a missing string. The `/license` page reads the repository's `LICENSE` file at build time.

The "Compare poses" chart uses real model output. Regenerate it after changing the physics:

```sh
cargo run -p hydro_core --release --example export_curves > landing/src/data/drag-curves.json
```

**Search engines.** `/robots.txt` and `/sitemap.xml` are generated at build time; a new page needs its path in `SITE_PATHS` (`landing/src/i18n/locales.ts`) to be listed. The structured data in `landing/src/schema.ts` and the FAQ use the same strings as the page. Keep `src/pages/404.astro`: without a 404 page, Cloudflare Pages answers every unknown URL with the home page. The link preview image is made from `landing/og/og-image.html`.

**Deploying to Cloudflare Pages** (live at <https://hydrodrag.luisvarela.dev>). Use Cloudflare's Git integration: *Workers & Pages → Create → Pages → Connect to Git → LuisVarel4/Hydrodrag*, with:

| Setting | Value |
|---|---|
| Production branch | `main` |
| Framework preset | Astro |
| Root directory | `landing` |
| Build command | `npm run build` |
| Build output directory | `dist` |
| Env var `NODE_VERSION` | `24` (Astro 7 needs Node ≥ 22.23) |

`PUBLIC_GITHUB_REPO` (default `LuisVarel4/Hydrodrag`) and `SITE_URL` (default `https://hydrodrag.luisvarela.dev`) are optional overrides. Then add the custom domain under the project's *Custom domains* tab.

The `landing` GitHub workflow builds the site on every change as a check. If you'd rather deploy from GitHub Actions than with the Git integration, add the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` repository secrets and its deploy step turns on. Use only one of the two routes.

**Download counter.** `landing/functions/api/downloads.js` is a Cloudflare Pages Function, deployed together with the site. It adds up the downloads of every release on GitHub and keeps the total for an hour. The page shows it once it reaches `MIN_DOWNLOADS_SHOWN` (in `landing/src/site.ts`). It works without setup; if GitHub's anonymous rate limit gets in the way, add a `GITHUB_TOKEN` secret in the Pages project (a fine-grained token with public read-only access). `npm run dev` doesn't run functions; to try it locally, use `npm run build && npx wrangler pages dev dist`.

## Verifying a download

Release files are built by GitHub Actions from the public source, never on a personal machine. Each release includes `SHA256SUMS.txt` and a signed build attestation. To check that a file came from this repository's workflow:

```sh
gh attestation verify hydrodrag-setup-windows-x64.exe --repo LuisVarel4/Hydrodrag
```

## Roadmap

- Calibrate the stroke physics against published active-drag and hand-force data (see [docs/V2-PLAN.md](docs/V2-PLAN.md), "Status")
- Signed macOS and Windows builds
- Drag joints directly in the 3D view
- WASM web demo on the landing page

The detailed v2 plan (strokes, Linux, macOS) is in [docs/V2-PLAN.md](docs/V2-PLAN.md).

## Contributing

This is a personal project and doesn't accept pull requests. Bug reports and ideas are welcome by email (see Contact).

## Contact

- Email: luisvarela2002@gmail.com
- GitHub: [@LuisVarel4](https://github.com/LuisVarel4)
- LinkedIn: [luisvare-la](https://www.linkedin.com/in/luisvare-la/)
- Web: [web.luisvarela.dev](https://web.luisvarela.dev)

## License

Hydrodrag is **free for any noncommercial use**: anyone can download it, use it, read and modify the code, and share it. It's licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE). Personal use, clubs, schools, universities and research are all fine.

**Commercial use needs permission first.** That includes selling it, building it into a paid product or service, or using it in paid coaching or consulting. Email luisvarela2002@gmail.com.

Copyright (c) 2026 Luis Varela.
