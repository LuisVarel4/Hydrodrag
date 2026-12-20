// Underwater background: caustics, light shafts from the surface, and ripples
// that follow the pointer. One full-screen triangle, one fragment shader.

const VERT = `
attribute vec2 a_pos;
void main() { gl_Position = vec4(a_pos, 0.0, 1.0); }
`;

const FRAG = `
precision highp float;
uniform vec2 u_res;
uniform float u_time;
uniform vec4 u_rip[8]; // x, y (0..1, y up), start time, strength

// A caustic network: the zero set of sin(x)+sin(y), domain-warped so the
// diamond lattice turns into wobbling cells of light.
float caustic(vec2 p, float t) {
  p += 0.45 * vec2(sin(p.y * 1.3 + t * 0.6), sin(p.x * 1.1 - t * 0.5));
  p += 0.30 * vec2(sin(p.y * 2.3 - t * 0.9 + 1.7), sin(p.x * 2.7 + t * 0.8 + 0.4));
  vec2 s = sin(p);
  return pow(max(0.0, 1.0 - abs(s.x + s.y)), 5.0);
}

void main() {
  vec2 uv = gl_FragCoord.xy / u_res;
  float aspect = u_res.x / u_res.y;
  vec2 p = vec2(uv.x * aspect, uv.y);
  float t = u_time;

  // Pointer ripples bend the light (offset the caustic lookup) and add a faint ring.
  vec2 off = vec2(0.0);
  float ring = 0.0;
  for (int i = 0; i < 8; i++) {
    vec4 r = u_rip[i];
    float age = t - r.z;
    if (r.w <= 0.0 || age < 0.0 || age > 4.0) continue;
    vec2 d = p - vec2(r.x * aspect, r.y);
    float dist = length(d);
    float front = age * 0.32;
    float env = exp(-age * 1.15) * r.w
      * smoothstep(front + 0.03, front - 0.14, dist)
      * smoothstep(0.0, 0.03, dist);
    float w = sin(dist * 70.0 - age * 9.0) * env;
    off += (d / max(dist, 1e-4)) * w * 0.014;
    ring += w;
  }

  vec2 q = (p + off) * 5.5;
  float c1 = caustic(q, t * 0.9);
  float c2 = caustic(q * 1.6 + vec2(3.1, 1.7), t * 1.25);
  float caust = c1 * 0.65 + c2 * 0.45;

  float depth = 1.0 - uv.y; // 0 at the surface (top), 1 at the bottom
  vec3 top = vec3(0.051, 0.290, 0.420); // #0d4a6b
  vec3 mid = vec3(0.031, 0.133, 0.200); // #082233
  vec3 bot = vec3(0.016, 0.071, 0.110); // #04121c
  vec3 col = mix(top, mid, smoothstep(0.0, 0.45, depth));
  col = mix(col, bot, smoothstep(0.35, 1.0, depth));

  // Light shafts slanting down from the surface.
  float x = p.x + depth * 0.35;
  float rays = 0.5 + 0.5 * sin(x * 9.0 + sin(x * 3.1 + t * 0.25) * 2.0 + t * 0.15);
  rays *= 0.5 + 0.5 * sin(x * 23.0 - t * 0.35 + 1.3);
  rays = pow(rays, 3.0) * (1.0 - smoothstep(0.0, 0.9, depth));
  col += vec3(0.35, 0.78, 0.98) * rays * 0.11;

  float fade = mix(1.0, 0.22, smoothstep(0.0, 1.0, depth));
  col += vec3(0.353, 0.784, 0.980) * caust * 0.20 * fade;
  col += vec3(0.549, 0.941, 0.816) * c2 * 0.05 * fade;
  col += vec3(0.6, 0.85, 1.0) * ring * 0.06;

  vec2 v = uv - 0.5;
  col *= 1.0 - dot(v, v) * 0.55;
  gl_FragColor = vec4(col, 1.0);
}
`;

function compile(gl: WebGLRenderingContext, type: number, src: string) {
  const s = gl.createShader(type)!;
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
    console.warn("water shader:", gl.getShaderInfoLog(s));
    return null;
  }
  return s;
}

export function mountWater(canvas: HTMLCanvasElement) {
  const gl = canvas.getContext("webgl", {
    antialias: false,
    alpha: false,
    depth: false,
    powerPreference: "low-power",
  });
  if (!gl) return; // the CSS gradient behind the canvas stays as a fallback

  const vs = compile(gl, gl.VERTEX_SHADER, VERT);
  const fs = compile(gl, gl.FRAGMENT_SHADER, FRAG);
  if (!vs || !fs) return;
  const prog = gl.createProgram()!;
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return;
  gl.useProgram(prog);

  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, "a_pos");
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

  const uRes = gl.getUniformLocation(prog, "u_res");
  const uTime = gl.getUniformLocation(prog, "u_time");
  const uRip = gl.getUniformLocation(prog, "u_rip");

  const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const start = performance.now();
  const now = () => (performance.now() - start) / 1000;

  // Water is soft, so half resolution is plenty and keeps laptops cool.
  const resize = () => {
    const r = canvas.getBoundingClientRect();
    const k = Math.min(devicePixelRatio, 1.5) * 0.5;
    canvas.width = Math.max(1, Math.round(r.width * k));
    canvas.height = Math.max(1, Math.round(r.height * k));
    gl.viewport(0, 0, canvas.width, canvas.height);
    if (reduceMotion) draw();
  };

  const ripples = new Float32Array(32);
  let slot = 0;
  const addRipple = (e: PointerEvent, strength: number) => {
    const r = canvas.getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width;
    const y = 1 - (e.clientY - r.top) / r.height;
    if (x < 0 || x > 1 || y < 0 || y > 1) return;
    ripples.set([x, y, now(), strength], slot * 4);
    slot = (slot + 1) % 8;
  };

  const host = canvas.parentElement ?? canvas;
  let lx = -1e9, ly = -1e9, lt = 0;
  host.addEventListener("pointermove", (e) => {
    const t = performance.now();
    if (Math.hypot(e.clientX - lx, e.clientY - ly) > 70 && t - lt > 100) {
      addRipple(e, 0.45);
      lx = e.clientX; ly = e.clientY; lt = t;
    }
  });
  host.addEventListener("pointerdown", (e) => addRipple(e, 1.2));

  function draw() {
    gl!.uniform2f(uRes, canvas.width, canvas.height);
    gl!.uniform1f(uTime, reduceMotion ? 12.0 : now());
    gl!.uniform4fv(uRip, ripples);
    gl!.drawArrays(gl!.TRIANGLES, 0, 3);
  }

  let visible = true;
  let raf = 0;
  const loop = () => {
    raf = 0;
    if (!visible || document.hidden) return;
    draw();
    raf = requestAnimationFrame(loop);
  };
  const wake = () => {
    if (!reduceMotion && visible && !document.hidden && !raf) loop();
  };

  new ResizeObserver(resize).observe(canvas);
  resize();
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    wake();
  }).observe(canvas);
  document.addEventListener("visibilitychange", wake);
  if (reduceMotion) draw();
  else wake();
}
