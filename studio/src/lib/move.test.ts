import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MoveProgress } from '../api/types';
import { move, MOVED_MS, moveSeen, moveStarted } from './move';

const at = (state: MoveProgress['state'], error?: string): MoveProgress => ({ state, bytes: 0, total: 0, error });

beforeEach(() => {
  vi.useFakeTimers();
  move.set(() => ({ from: null, moved: null }));
});
afterEach(() => void vi.useRealTimers());

describe('the "Moved." note', () => {
  it('survives the page being rebuilt while the engine restarts, shows once, then goes away', () => {
    moveStarted('D:\\old');
    expect(moveSeen('D:\\old', at('copying'))).toBeNull();
    expect(moveSeen('D:\\old', at('restarting'))).toBeNull();
    // The page is gone and back; nothing here depends on it. The engine answers from the new folder.
    expect(moveSeen('E:\\new', at('idle'))).toBeNull();
    expect(move.get()).toEqual({ from: null, moved: 'E:\\new' });
    vi.advanceTimersByTime(MOVED_MS - 1);
    expect(move.get().moved).toBe('E:\\new');
    vi.advanceTimersByTime(1);
    expect(move.get().moved).toBeNull();
    moveSeen('E:\\new', at('idle'));
    expect(move.get().moved).toBeNull();
  });

  it('never shows without a move from here', () => {
    moveSeen('E:\\new');
    expect(move.get()).toEqual({ from: null, moved: null });
  });

  it('is gone as soon as another move starts', () => {
    moveStarted('D:\\old');
    moveSeen('E:\\new');
    moveStarted('E:\\new');
    expect(move.get()).toEqual({ from: 'E:\\new', moved: null });
  });
});

it('a move that fails, or stops halfway, ends and says so', () => {
  moveStarted('D:\\old');
  expect(moveSeen('D:\\old', at('failed', 'The disk is full.'))).toBe('The disk is full.');
  expect(move.get()).toEqual({ from: null, moved: null });
  moveStarted('D:\\old');
  expect(moveSeen('D:\\old', at('idle'))).toMatch(/stopped before it finished/);
  expect(move.get().from).toBeNull();
});
