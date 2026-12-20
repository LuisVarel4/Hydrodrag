# Hydrodrag

See where a swimmer's drag comes from. Pose a 3D body in the water, set speed and depth, and a live heatmap shows which body parts create the most resistance.

- **Live drag heatmap** on the body surface, or coloured per segment
- **15-segment body** with anatomical joint limits (neck, spine, shoulders, elbows, wrists, hips, knees, ankles), mirror mode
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

The app isn't code-signed yet, so Windows SmartScreen may warn the first time: click **More info → Run anyway**.

## Build from source

Requires [Rust](https://rustup.rs) (stable). On Windows you also need the Visual Studio C++ build tools.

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

It writes `dist\hydrodrag-setup-windows-x64.exe` and `dist\hydrodrag-windows-x64.zip`. To change the icon, edit and run `python packaging/make_icon.py`. It regenerates the `.ico` embedded in the exe, the window icon and the website favicon.

## Controls

| Action | Input |
|---|---|
| Orbit | Left-drag in the 3D view |
| Pan | Right- or middle-drag |
| Zoom | Mouse wheel |
| Highlight a body part | Hover its row in *Where the drag comes from*, or a joint slider |

## The drag model

A real-time engineering estimate, **not CFD**. It's built for comparing poses; absolute values are approximate.

| Term | Model |
|---|---|
| Form (pressure) drag | Newtonian impact pressure `Cp = cos²θ` on windward surface the flow reaches, wake suction `−0.5·cos²θ` on exposed leeward surface. Shielding comes from a triangle-rasterized depth buffer along the flow. |
| Skin friction | ITTC-57 line `Cf = 0.075 / (log10 Re − 2)²` × (1 + k) form factor, on the tangential flow over the wetted area |
| Wave drag | Pressure drag × a Froude-number bump peaking near hull speed (Fr ≈ 0.45) × `exp(−depth / 0.2 m)` |
| Body | Segment lengths and masses from height and mass (Winter; de Leva 1996), at 1000 kg/m³ |

Calibration: a 1.85 m, 78 kg swimmer in tight streamline at 2.0 m/s and 0.6 m depth gets about 58 N, inside the 50–80 N range reported for elite passive drag. At the surface the same pose gets about 30% more. Constants are in `crates/hydro_core/src/drag.rs`.

## Project layout

```
crates/hydro_core   body model, kinematics, drag solver (no rendering; unit tested)
crates/hydro_app    Bevy + egui desktop app
landing/            landing page (Astro, deployed to Cloudflare Pages)
packaging/          app icon generator, Windows installer (Inno Setup)
.github/workflows   CI, tagged releases, landing deploy
```

## Releasing

```sh
git tag v0.1.0 && git push origin v0.1.0
```

The `release` workflow tests, builds the installer and the portable zip, and attaches both to a GitHub Release. The landing page's buttons point at `releases/latest/download/...`, so they always serve the newest version. Bump `version` in the root `Cargo.toml` before tagging; the installer and the landing page both read it.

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

## Verifying a download

Release files are built by GitHub Actions from the public source, never on a personal machine. Each release includes `SHA256SUMS.txt` and a signed build attestation. To check that a file came from this repository's workflow:

```sh
gh attestation verify hydrodrag-setup-windows-x64.exe --repo LuisVarel4/Hydrodrag
```

## Roadmap

- v0.2: animated stroke cycles (free, back, breast, fly) with a timeline and drag-through-the-stroke chart
- Linux and macOS builds
- Drag joints directly in the 3D view
- WASM web demo on the landing page

The detailed v2 plan (strokes, Linux, macOS) is in [docs/V2-PLAN.md](docs/V2-PLAN.md).

## Contributing

This is a personal project and doesn't accept pull requests. Bug reports and ideas are welcome by email (see Contact).

## Contact

- Email: luisvarela2002@gmail.com
- GitHub: [@LuisVarel4](https://github.com/LuisVarel4)
- LinkedIn: [luisvare-la](https://www.linkedin.com/in/luisvare-la/)

## License

Hydrodrag is **free for any noncommercial use**: anyone can download it, use it, read and modify the code, and share it. It's licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE). Personal use, clubs, schools, universities and research are all fine.

**Commercial use needs permission first.** That includes selling it, building it into a paid product or service, or using it in paid coaching or consulting. Email luisvarela2002@gmail.com.

Copyright (c) 2026 Luis Varela.
