# Hydrodrag v2 plan: strokes, Linux and macOS

v1 answers "how much drag does this **pose** make?". v2 answers "how much drag, and how much propulsion, does this **stroke** make, moment by moment?". It also ships on Linux and macOS.

## Goals

1. Animated stroke cycles for freestyle, backstroke, breaststroke, butterfly and the underwater dolphin kick.
2. A timeline to play, pause and scrub through the cycle, with drag (and propulsion) plotted across it.
3. Stroke editing: change keyframes with the existing joint sliders, then save and share strokes as JSON, the same way as scenarios.
4. Official Linux and macOS builds alongside Windows, with the landing page offering the right download for each visitor.

Out of scope for v2: full CFD, swimmer-specific motion capture, multiplayer or cloud features.

## Status (branch `v2`, December 2026)

| Milestone | State | Where |
|---|---|---|
| S1 keyframes, interpolation, playback | Done | `hydro_core/src/stroke.rs` (quaternion Catmull-Rom built from slerps), timeline in `hydro_app/src/timeline.rs` |
| S2 motion-aware forces, propulsion colour | Done | `motion_at` + `solve_frame`; violet-to-magenta scale for thrust in the heatmap and segment colours |
| S3 background cycle precompute, chart, averages | Done | `analyze_cycle` (96 phases, about 0.3 s) on Bevy's `AsyncComputeTaskPool` |
| S4 five presets | Done, first pass | `hydro_core/src/stroke_presets.rs`. Arms are authored as segment directions and solved with a small IK; tuned against stick-figure renders, not yet against video |
| S5 keyframe editing, save/share | Done | Sliders write a keyframe at the playhead; add/delete/drag keyframes on the timeline; strokes saved as JSON in `<config>/Hydrodrag/strokes`, copy/paste JSON |
| S6 hand lift, added mass, free speed | Done | `Dynamics` in `drag.rs`; free speed integrates `m·dv/dt = F` until the cycle repeats |
| S7 compare strokes | Done in the app | Pin a cycle as reference: its net-drag curve is overlaid and every average shows the difference |
| S7 landing demo | Removed | The animated "Stroke cycles" section was taken off the landing (it did not reflect the app); a screen-recorded demo video (`landing/src/components/AppVideo.astro`, `landing/public/demo.mp4`) shows poses first and strokes briefly. `cargo run -p hydro_core --release --example strokes -- json` still prints the cycle data |
| P1–P4 | Done (P3 untested on a Mac) | `packaging/linux`, `packaging/macos`, workflows, landing OS detection |
| P5 signing | Not started | Needs certificates |

What the first numbers say (`cargo run -p hydro_core --release --example strokes`): freestyle at 50 cycles/min balances at about 1.6 m/s in free-speed mode, close to the 1.8 m/s preset. Backstroke, butterfly, breaststroke and the dolphin kick come out too slow in free-speed mode (0.1–1.2 m/s): the quasi-steady model over-counts the drag of fast-moving limbs and under-counts kick and sculling propulsion (no vortex or wake effects). Treat the cycle *shape* (where drag and thrust happen) as the useful output, and the absolute balance as uncalibrated. Next steps: calibrate limb drag against published active-drag ranges, and compare hand-force timing with quasi-steady hand-force studies.

Known issue: freestyle and butterfly show a one-sample propulsion spike (about 1100 N) in the middle of the pull. Through the catch the preset IK holds the shoulder against its joint limit (−60°) and misses the authored arm direction. At the next keyframe it finds a different solution that does reach it, so the arm turns a long way between two keyframes and the hand sweeps through the water fast. The fix belongs in the preset authoring (`solve_arm` and the arm tables in `stroke_presets.rs`): author catch directions the shoulder can reach within its limits, or pick the reachable solution from the start of the pull. Strokes edited by hand don't have this problem.

---

## Part 1: stroke cycles

### What the user sees

- A **Stroke** panel with presets (freestyle, backstroke, breaststroke, butterfly, dolphin kick), stroke rate (cycles/min) and swim speed.
- A **timeline** under the 3D view: play/pause, scrub, loop, slow motion (0.25×, 0.5×, 1×), and a playhead on a drag-through-the-cycle chart.
- The heatmap animates. Surfaces pushing water backwards (hand and forearm in the pull) show **propulsion** in a separate colour, so you can see where thrust and drag happen.
- Readouts: drag and propulsion at the playhead; cycle averages; peak drag and where in the stroke it happens; the drag added by recovery (arms, head turn for breathing).
- **Compare two strokes**: pin one as reference and overlay its cycle curve, e.g. a high-elbow catch against a dropped elbow, or breathing every 2 against every 3.

### How it works

| Piece | Approach |
|---|---|
| Keyframes | A stroke is a list of `(phase 0..1, Pose, Attitude)` keyframes, saved as JSON next to scenarios. |
| Interpolation | Joint angles become quaternions; slerp between keyframes, with Catmull-Rom smoothing so speed is continuous at keyframes. Attitude (body roll, pitch, heave) is interpolated the same way. |
| Segment velocity | Finite differences of surface-sample positions between neighbouring phases give each sample's velocity relative to the body. `DragSolver::solve_with_motion` / `forces(.., Some(sample_velocity))` already accept this, so the model change is small. |
| Forces | Quasi-steady: each sample sees `v_rel = v_swim + v_sample`. Hand and forearm surfaces facing backwards with negative `v_rel·n` produce thrust. The existing shielding (depth buffer along the flow) keeps working per frame. |
| Cycle chart | Precompute 64–128 phases in a background task (Bevy `AsyncComputeTaskPool`) whenever the stroke changes. About 3 ms each, so under half a second, without blocking the UI. |
| Live frame | One `prepare` + `forces` per rendered frame (about 3.5 ms), within the 16 ms budget at 60 fps. |

### Physics additions (in order)

1. **Hand and forearm lift.** Pitched hands make lift as well as drag (sculling). Use a flat-plate lift/drag model by angle of attack for hand samples (the Schleihauf approach in the swimming literature).
2. **Added mass** for accelerating limbs (a `C_a · ρ · V · a` term per segment). This matters most for the kick and the catch.
3. **Optional free speed.** Instead of a fixed swim speed, integrate body speed from net force (body mass plus added mass) to show the speed fluctuation inside a cycle. This is very visible in breaststroke.
4. **Breathing and roll.** Head rotation and body roll as attitude tracks, so the drag cost of breathing shows up.

### Validation

- Passive drag stays as v1 (tight streamline about 58 N at 2 m/s, 0.6 m deep). Every v1 test must keep passing.
- Cycle-averaged active drag should land in published active-drag ranges for the same speed. Over a whole cycle at constant speed, propulsion and drag should roughly balance.
- Hand-force peaks and their timing compared with published quasi-steady hand-force studies.
- Unit tests: a still stroke equals the static pose; symmetric strokes (breast, fly) give zero mean side force; reversing the hand motion flips the sign of thrust.

### Milestones

| # | Deliverable |
|---|---|
| S1 | Keyframe format, interpolation, timeline playback (visual only) |
| S2 | Motion-aware forces per frame; propulsion colour in the heatmap |
| S3 | Background cycle precompute; drag/propulsion-through-cycle chart; averages |
| S4 | The five stroke presets, tuned against reference video and literature |
| S5 | Keyframe editing (add/move/delete keyframes from the current pose), save/share strokes |
| S6 | Hand lift, added mass, optional free-speed mode |
| S7 | Compare two strokes; landing-page update (animated stroke demo) |

---

## Part 2: Linux and macOS

### Code changes

- **Storage paths.** `storage.rs` already falls back to `XDG_CONFIG_HOME` / `~/.config` on Linux. On macOS it should use `~/Library/Application Support/Hydrodrag`; switch to the `directories` crate so every OS gets its standard location.
- **Window icon.** Already set through winit at runtime (works on X11 and macOS). On Wayland the icon comes from the `.desktop` file, so it ships with the Linux package.
- **Bevy features.** Enable `wayland` alongside X11 on Linux. Check for a high-DPI window size problem on Retina displays.
- **`build.rs`.** Already only embeds Windows resources on Windows; nothing to change.
- **Icons.** Extend `packaging/make_icon.py` to also write `hydrodrag.png` (Linux, 256/512 px) and `hydrodrag.icns` (macOS).

### Packaging

| Platform | Format | Notes |
|---|---|---|
| Linux x64 | **AppImage** (main) + `.tar.gz` | One file, runs on most distros. Contains the `.desktop` entry and icon, so it appears in app menus and search when integrated. Build on `ubuntu-22.04` for a wide glibc range. Flatpak/Flathub can come later. |
| macOS | **Universal `.dmg`** (Apple silicon + Intel) | Build `aarch64-apple-darwin` and `x86_64-apple-darwin`, merge with `lipo`, wrap in `Hydrodrag.app` (Info.plist, `.icns`), make the `.dmg` with `hdiutil`. |

### Signing

- **macOS:** without an Apple Developer ID ($99/year), Gatekeeper blocks the app on first open. Until then, the landing page explains: right-click → Open, or System Settings → Privacy & Security → Open Anyway. With a Developer ID: sign with `codesign --options runtime`, notarize with `notarytool`, staple. Keep the certificate and app password in GitHub Actions secrets, never in the repo.
- **Windows:** consider code signing (for example Azure Trusted Signing) to remove the SmartScreen warning.
- **Linux:** no signing needed. Publish SHA-256 checksums (already done for every release).

### CI

Turn on the commented-out matrix entries in `.github/workflows/release.yml`:

- `ubuntu-22.04`: install `libudev-dev libwayland-dev libxkbcommon-dev` (no ALSA: the app is built without audio), build, then package with `appimagetool` (`packaging/linux/build-appimage.sh`).
- `macos-latest` (Apple Silicon): build both targets, `lipo`, bundle, `.dmg`.
- Add Linux and macOS jobs to `ci.yml` so every pull request compiles on all three OSes.

### Landing page

- Detect the visitor's OS and make the main button download the matching file. Keep links to all three under it.
- Add per-OS install notes (AppImage: make it executable; macOS: Gatekeeper steps).

### Testing

- Linux: Ubuntu 24.04 (GNOME, Wayland and X11) and Fedora in VMs, on Intel and AMD integrated graphics.
- macOS: one Apple silicon Mac, plus an Intel Mac or the Intel CI runner for a smoke test.
- Check: app starts, icon shows, scenarios save and load, 60 fps on integrated GPUs, window scaling on high-DPI screens.

### Milestones

| # | Deliverable |
|---|---|
| P1 | `directories` crate, Wayland feature, extra icon formats |
| P2 | Linux AppImage + tar.gz in CI and on releases |
| P3 | macOS universal `.app` / `.dmg` in CI (unsigned) |
| P4 | Landing page OS detection and per-OS instructions |
| P5 | macOS notarization and Windows signing, once certificates are available |

Ship order suggestion: **P1–P3 first (v1.1)**, since they're mostly packaging and get the current app to more people quickly. Then strokes **S1–S5 as v2.0**, and S6–S7 as v2.1.
