// Stroke-cycle geometry, shared by StrokeDemo.astro's frontmatter (the still
// frame rendered at build time), the /strokes.json endpoint and the demo's
// client script (the animation). No DOM and no Node APIs, so it runs anywhere.

/** src/data/strokes.json, as written by `cargo run -p hydro_core --release --example strokes -- json`. */
export interface RawStrokes {
  parents: number[];
  segments: string[];
  strokes: {
    name: string;
    description: string;
    rate_cpm: number;
    speed_mps: number;
    supine: boolean;
    frames: { joints: number[][]; ends: number[][] }[];
    drag_n: number[];
    propulsion_n: number[];
    mean_drag_n: number;
    mean_propulsion_n: number;
  }[];
}

export interface Stroke {
  /** The English name in strokes.json; the i18n files translate by it. */
  key: string;
  /** Cycles per minute. */
  rate: number;
  /** Swim speed, m/s. */
  speed: number;
  /** Segment indices in drawing order: far-side limbs, trunk, near-side limbs. */
  order: number[];
  /** Which side faces the viewer: "l" or "r". */
  near: "l" | "r";
  /** One entry per phase (evenly spaced): [jx, jy, ex, ey] per segment, cm, y up (tilted, see TILT). */
  frames: number[][];
  drag: number[];
  prop: number[];
  meanDrag: number;
  meanProp: number;
  /** The phase (0..1) shown when animations are off: peak propulsion. */
  still: number;
}

export interface Strokes {
  segments: string[];
  strokes: Stroke[];
}

/** Line width (cm) and body side of each segment, by name. */
const STYLE: Record<string, { width: number; side: "l" | "r" | "c" }> = {
  pelvis: { width: 17, side: "c" },
  torso: { width: 18, side: "c" },
  head: { width: 21, side: "c" },
  upper_arm_l: { width: 8, side: "l" },
  forearm_l: { width: 7, side: "l" },
  hand_l: { width: 5, side: "l" },
  upper_arm_r: { width: 8, side: "r" },
  forearm_r: { width: 7, side: "r" },
  hand_r: { width: 5, side: "r" },
  thigh_l: { width: 12, side: "l" },
  shank_l: { width: 9, side: "l" },
  foot_l: { width: 6, side: "l" },
  thigh_r: { width: 12, side: "r" },
  shank_r: { width: 9, side: "r" },
  foot_r: { width: 6, side: "r" },
};
export const segStyle = (name: string) => STYLE[name] ?? { width: 8, side: "c" as const };

/**
 * How much depth (z) lifts a point on screen: the side view is seen slightly
 * from above, so the far arm and leg peek out above the near ones instead of
 * hiding behind them in the symmetric strokes.
 */
const TILT = 0.2;

/** Trims strokes.json to what the demo draws: side-view x/y in whole cm. */
export function compact(raw: RawStrokes): Strokes {
  const side = raw.segments.map((s) => segStyle(s).side);
  return {
    segments: raw.segments,
    strokes: raw.strokes.map((s) => {
      // The viewer looks from +z, so the side with the larger mean z is nearer.
      let zl = 0, zr = 0;
      for (const f of s.frames)
        f.ends.forEach((e, i) => {
          if (side[i] === "l") zl += e[2];
          else if (side[i] === "r") zr += e[2];
        });
      const near: "l" | "r" = zr >= zl ? "r" : "l";
      const far = near === "r" ? "l" : "r";
      const idx = raw.segments.map((_, i) => i);
      const order = [
        ...idx.filter((i) => side[i] === far),
        ...idx.filter((i) => side[i] === "c"),
        ...idx.filter((i) => side[i] === near),
      ];
      const cm = (v: number) => Math.round(v * 100);
      // Screen height: up, plus a little for being further from the viewer (smaller z).
      const up = (p: number[]) => cm(p[1] - TILT * p[2]);
      const peak = s.propulsion_n.indexOf(Math.max(...s.propulsion_n));
      return {
        key: s.name,
        rate: s.rate_cpm,
        speed: Math.round(s.speed_mps * 100) / 100,
        order,
        near,
        frames: s.frames.map((f) => f.joints.flatMap((j, i) => [cm(j[0]), up(j), cm(f.ends[i][0]), up(f.ends[i])])),
        drag: s.drag_n.map((v) => Math.round(v * 10) / 10),
        prop: s.propulsion_n.map((v) => Math.round(v * 10) / 10),
        meanDrag: s.mean_drag_n,
        meanProp: s.mean_propulsion_n,
        still: peak / s.frames.length,
      };
    }),
  };
}

const wrap = (i: number, n: number) => ((i % n) + n) % n;

/**
 * The pose at `phase` (0..1, wraps): a Catmull-Rom spline through the frames,
 * so limbs move smoothly through the keyframes. Writes into `out` (same layout
 * as a frame) and returns it.
 */
export function pose(s: Stroke, phase: number, out: Float32Array = new Float32Array(s.frames[0].length)) {
  const n = s.frames.length;
  const u = (phase - Math.floor(phase)) * n;
  const k = Math.floor(u), t = u - k;
  const p0 = s.frames[wrap(k - 1, n)], p1 = s.frames[wrap(k, n)], p2 = s.frames[wrap(k + 1, n)], p3 = s.frames[wrap(k + 2, n)];
  const t2 = t * t, t3 = t2 * t;
  for (let i = 0; i < out.length; i++) {
    out[i] =
      0.5 *
      (2 * p1[i] +
        (p2[i] - p0[i]) * t +
        (2 * p0[i] - 5 * p1[i] + 4 * p2[i] - p3[i]) * t2 +
        (3 * p1[i] - p0[i] - 3 * p2[i] + p3[i]) * t3);
  }
  return out;
}

/** A per-phase value at `phase` (0..1, wraps), interpolated linearly like the chart. */
export function valueAt(values: number[], phase: number) {
  const n = values.length;
  const u = (phase - Math.floor(phase)) * n;
  const k = Math.floor(u), t = u - k;
  return values[wrap(k, n)] * (1 - t) + values[wrap(k + 1, n)] * t;
}

// ---------- the figure ----------

/** viewBox of the side view, in cm with y pointing down (svg y = -height). */
export const FIGURE = { x: -140, y: -78, w: 280, h: 196 };

// ---------- the chart ----------

export const CHART = { w: 640, h: 200, top: 12, bottom: 6 };

/** A round number just above `v`: 1, 2, 2.5 or 5 times a power of ten. */
export function niceMax(v: number) {
  const step = 10 ** Math.floor(Math.log10(Math.max(v, 1)));
  for (const m of [1, 2, 2.5, 5, 10]) if (m * step >= v) return m * step;
  return 10 * step;
}

export const chartMax = (s: Stroke) => niceMax(Math.max(...s.drag, ...s.prop) * 1.04);
export const chartX = (phase: number) => phase * CHART.w;
export const chartY = (v: number, max: number) => CHART.h - CHART.bottom - (v / max) * (CHART.h - CHART.top - CHART.bottom);

/** The curve through one cycle, ending back at its first value. */
export function chartLine(values: number[], max: number) {
  const n = values.length;
  let d = "";
  for (let k = 0; k <= n; k++) d += `${k ? "L" : "M"}${chartX(k / n).toFixed(1)} ${chartY(values[k % n], max).toFixed(1)}`;
  return d;
}

/** The same curve closed down to zero, for the shaded area under it. */
export const chartArea = (values: number[], max: number) =>
  `${chartLine(values, max)}L${CHART.w} ${chartY(0, max)}L0 ${chartY(0, max)}Z`;
