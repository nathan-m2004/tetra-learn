import init, { solve_midgame } from "./pkg/tetra_web.js";

const ready = init();

self.onmessage = async (e) => {
  await ready;
  const { id, rows, active, hold, next, canHold, style } = e.data;
  const result = solve_midgame(rows, active, hold, next, canHold, style);
  self.postMessage({ id, result: result ?? null });
};
