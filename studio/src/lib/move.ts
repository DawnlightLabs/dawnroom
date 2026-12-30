// A data folder move, kept outside the Storage page: the engine restarts on the new folder at the
// end, and the page is taken down and built again while it's away.

import type { MoveProgress } from '../api/types';
import { createStore } from './store';

/** How long "Moved." stays up. */
export const MOVED_MS = 10_000;

export const move = createStore<{
  /** The folder being moved away from, while a move runs. */
  from: string | null;
  /** The new folder, just after a move: shown once. */
  moved: string | null;
}>({ from: null, moved: null });

export const moveStarted = (from: string) => move.set(() => ({ from, moved: null }));

/**
 * What the engine says now: its data folder, and the move's progress if it was asked. Another folder
 * than the one we left means the move is done. Returns what to tell the user when it didn't work.
 */
export function moveSeen(dir: string, progress?: MoveProgress): string | null {
  const { from } = move.get();
  if (!from) return null;
  if (dir !== from) {
    move.set(() => ({ from: null, moved: dir }));
    setTimeout(() => move.set((s) => (s.moved === dir ? { ...s, moved: null } : s)), MOVED_MS);
    return null;
  }
  if (progress?.state !== 'failed' && progress?.state !== 'idle') return null;
  move.set(() => ({ from: null, moved: null }));
  if (progress.state === 'failed') return progress.error ?? 'The move failed. The old folder was not touched.';
  // The engine was stopped halfway and started again: it's back on the old folder, and moving nothing.
  return 'The move stopped before it finished. Everything is still in the old folder.';
}
