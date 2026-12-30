import { beforeAll, expect, it, vi } from 'vitest';
import type { Print } from './state';

// state.ts reads the page's address when it loads (dev's ?simulate=).
beforeAll(() => void vi.stubGlobal('location', { search: '' }));

it("a job's progress reaches its print, the runtime's bytes included", async () => {
  const { applyEvent, store } = await import('./state');
  const print = { key: 'p', status: 'queued', progress: null, runningSince: null } as unknown as Print;
  store.set((s) => ({ ...s, groups: [{ id: 'g', prints: [print] } as never] }));
  const progress = () => store.get().groups[0].prints[0].progress;
  applyEvent('p', { type: 'progress', stage: 'installing_runtime', step: null, total: null, bytes: 120, total_bytes: 1000 });
  expect(progress()).toEqual({ stage: 'installing_runtime', step: null, total: null, bytes: 120, total_bytes: 1000 });
  // The next stage doesn't keep them, and neither does an engine that never sent any.
  applyEvent('p', { type: 'progress', stage: 'sampling', step: 1, total: 8 });
  expect(progress()).toEqual({ stage: 'sampling', step: 1, total: 8 });
});
