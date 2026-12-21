// /strokes.json: the stroke-cycle demo's animation data, trimmed from
// src/data/strokes.json. One file for every language, fetched by StrokeDemo
// only when its section comes near the screen.
import type { APIRoute } from "astro";
import raw from "../data/strokes.json";
import { compact, type RawStrokes } from "../scripts/strokes";

export const GET: APIRoute = () =>
  new Response(JSON.stringify(compact(raw as RawStrokes)), {
    headers: { "Content-Type": "application/json; charset=utf-8" },
  });
