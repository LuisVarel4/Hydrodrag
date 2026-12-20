// The site-wide animation switch. Base.astro sets <html data-motion="on|off">
// before the page paints; the toggle flips it and announces the change. Safe to
// import from client scripts.

/** localStorage key for an explicit choice ("on" or "off"). */
export const MOTION_STORAGE_KEY = "hydrodrag-motion";
export const MOTION_EVENT = "hydrodrag:motion";

export const motionOn = () => document.documentElement.dataset.motion !== "off";

/** Calls `fn` whenever the switch changes. */
export function onMotionChange(fn: (on: boolean) => void) {
  document.addEventListener(MOTION_EVENT, () => fn(motionOn()));
}

export function setMotion(on: boolean) {
  document.documentElement.dataset.motion = on ? "on" : "off";
  try {
    localStorage.setItem(MOTION_STORAGE_KEY, on ? "on" : "off");
  } catch {}
  document.dispatchEvent(new Event(MOTION_EVENT));
}
