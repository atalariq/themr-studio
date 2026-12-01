import { describe, expect, it } from 'vitest';
import { HISTORY_LIMIT, canRedo, canUndo, commit, createHistory, redo, undo } from './history';

type S = { n: number };

describe('history', () => {
  it('starts empty', () => {
    const h = createHistory<S>({ n: 0 });
    expect(canUndo(h)).toBe(false);
    expect(canRedo(h)).toBe(false);
  });

  it('walks back and forward', () => {
    let h = createHistory<S>({ n: 0 });
    h = commit(h, { n: 1 });
    h = commit(h, { n: 2 });
    expect(h.present.n).toBe(2);
    h = undo(h);
    expect(h.present.n).toBe(1);
    h = undo(h);
    expect(h.present.n).toBe(0);
    expect(canUndo(h)).toBe(false);
    h = redo(h);
    expect(h.present.n).toBe(1);
  });

  it('drops the future when a new edit lands after undo', () => {
    let h = createHistory<S>({ n: 0 });
    h = commit(h, { n: 1 });
    h = commit(h, { n: 2 });
    h = undo(h);
    h = commit(h, { n: 9 });
    expect(h.future).toHaveLength(0);
    expect(h.present.n).toBe(9);
    expect(undo(h).present.n).toBe(1);
  });

  it('ignores a commit that changes nothing', () => {
    let h = createHistory<S>({ n: 0 });
    h = commit(h, { n: 0 });
    expect(h.past).toHaveLength(0);
    const same = h;
    expect(commit(h, same.present)).toBe(same);
  });

  it('caps the stack', () => {
    let h = createHistory<S>({ n: 0 });
    for (let i = 1; i <= HISTORY_LIMIT + 20; i++) h = commit(h, { n: i });
    expect(h.past).toHaveLength(HISTORY_LIMIT);
    expect(h.past[0]?.n).toBe(20);
  });
});
