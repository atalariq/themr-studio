/**
 * Undo/redo as three plain arrays. No framework, no mutation, easy to test.
 *
 * Every edit is a snapshot. Color palettes are tiny (a few hundred bytes), so a
 * copy-on-commit beats command objects: there is no inverse-operation bug to
 * write, and undo after an import or a preset swap behaves the same as undo
 * after a slider drag.
 */

export interface History<T> {
  past: T[];
  present: T;
  future: T[];
}

export const HISTORY_LIMIT = 100;

export function createHistory<T>(initial: T): History<T> {
  return { past: [], present: initial, future: [] };
}

/** Record a new state. A no-op commit (same reference or deep equal) is ignored. */
export function commit<T>(h: History<T>, next: T): History<T> {
  if (next === h.present) return h;
  if (JSON.stringify(next) === JSON.stringify(h.present)) return h;
  const past = [...h.past, h.present];
  return {
    past: past.length > HISTORY_LIMIT ? past.slice(past.length - HISTORY_LIMIT) : past,
    present: next,
    future: [],
  };
}

export function undo<T>(h: History<T>): History<T> {
  const prev = h.past[h.past.length - 1];
  if (prev === undefined) return h;
  return {
    past: h.past.slice(0, -1),
    present: prev,
    future: [h.present, ...h.future],
  };
}

export function redo<T>(h: History<T>): History<T> {
  const next = h.future[0];
  if (next === undefined) return h;
  return {
    past: [...h.past, h.present],
    present: next,
    future: h.future.slice(1),
  };
}

export const canUndo = <T>(h: History<T>): boolean => h.past.length > 0;
export const canRedo = <T>(h: History<T>): boolean => h.future.length > 0;
