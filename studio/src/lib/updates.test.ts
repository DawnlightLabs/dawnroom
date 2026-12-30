// When Studio checks for updates, and that no result gets lost. The desktop shell is faked.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const shell = vi.hoisted(() => ({ updateCheck: vi.fn(), updateReady: vi.fn(), updateInstall: vi.fn() }));
vi.mock('./tauri', () => ({ inTauri: true, hideWindow: vi.fn(), signInGet: vi.fn(), signInSet: vi.fn(), ...shell }));

const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;
const START = new Date('2026-12-30T09:00:00Z').getTime();
let saved: Record<string, string>;

/** Studio starting: a fresh module over whatever localStorage holds. */
async function start() {
  vi.resetModules();
  const m = await import('./background');
  return { ...m, stop: m.startUpdateChecks() };
}

beforeEach(() => {
  vi.useFakeTimers({ now: START });
  saved = {};
  vi.stubGlobal('localStorage', { getItem: (k: string) => saved[k] ?? null, setItem: (k: string, v: string) => (saved[k] = v) });
  shell.updateCheck.mockReset().mockResolvedValue(null);
  shell.updateReady.mockReset().mockResolvedValue(null);
  shell.updateInstall.mockReset();
});
afterEach(() => {
  vi.clearAllTimers();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe('checkDue', () => {
  const s = { updates: true, lastCheck: START, fails: 0, failedAt: 0 };
  it('once a day, and never when updates are off', async () => {
    const { checkDue } = await start();
    expect(checkDue({ ...s, lastCheck: 0 }, START)).toBe(true);
    expect(checkDue(s, START + DAY - 1)).toBe(false);
    expect(checkDue(s, START + DAY)).toBe(true);
    expect(checkDue({ ...s, updates: false }, START + 2 * DAY)).toBe(false);
    expect(checkDue({ ...s, updates: false, fails: 1, failedAt: START }, START + DAY)).toBe(false);
  });
  it('after a failure: 1, 5 and 15 minutes, then hourly', async () => {
    const { checkDue } = await start();
    for (const [fails, wait] of [[1, 1], [2, 5], [3, 15], [4, 60], [50, 60]]) {
      const f = { ...s, fails, failedAt: START };
      expect(checkDue(f, START + wait * MINUTE - 1)).toBe(false);
      expect(checkDue(f, START + wait * MINUTE)).toBe(true);
    }
  });
  it('checks when the clock was set back', async () => {
    const { checkDue } = await start();
    expect(checkDue({ ...s, lastCheck: START + 30 * DAY }, START)).toBe(true);
  });
});

describe('a check', () => {
  it('runs 5 s after the start, then a day after "nothing newer"', async () => {
    await start();
    await vi.advanceTimersByTimeAsync(4999);
    expect(shell.updateCheck).toHaveBeenCalledTimes(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(shell.updateCheck).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(DAY - MINUTE);
    expect(shell.updateCheck).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(2 * MINUTE);
    expect(shell.updateCheck).toHaveBeenCalledTimes(2);
  });

  it('that fails is tried again within minutes, and finds the update', async () => {
    shell.updateCheck.mockRejectedValueOnce('offline').mockRejectedValueOnce('offline').mockResolvedValue('0.1.2');
    const { bg } = await start();
    await vi.advanceTimersByTimeAsync(5000);
    expect(bg.get()).toMatchObject({ fails: 1, checking: false, ready: null, lastCheck: 0 });
    await vi.advanceTimersByTimeAsync(75_000); // a minute, give or take the next look
    expect(shell.updateCheck).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(6 * MINUTE);
    expect(shell.updateCheck).toHaveBeenCalledTimes(3);
    expect(bg.get()).toMatchObject({ fails: 0, ready: '0.1.2' });
  });

  it('that failed is tried again at the next start, not a day later', async () => {
    shell.updateCheck.mockRejectedValueOnce('offline');
    (await start(), await vi.advanceTimersByTimeAsync(5000));
    vi.clearAllTimers(); // killed
    await start();
    await vi.advanceTimersByTimeAsync(5000);
    expect(shell.updateCheck).toHaveBeenCalledTimes(2);
  });

  it('whose update never got installed (Studio was killed) runs again at the next start', async () => {
    shell.updateCheck.mockResolvedValue('0.1.2');
    const first = await start();
    await vi.advanceTimersByTimeAsync(5000);
    expect(first.bg.get().ready).toBe('0.1.2');
    vi.clearAllTimers(); // killed: the download was only in memory
    const second = await start();
    expect(second.bg.get().ready).toBeNull();
    await vi.advanceTimersByTimeAsync(5000);
    expect(second.bg.get().ready).toBe('0.1.2');
  });

  it('never runs twice at once', async () => {
    let answer = (_: string | null) => {};
    shell.updateCheck.mockReturnValue(new Promise((r) => (answer = r)));
    const { bg, checkForUpdate } = await start();
    await vi.advanceTimersByTimeAsync(10 * MINUTE);
    void checkForUpdate(true);
    expect(shell.updateCheck).toHaveBeenCalledTimes(1);
    answer('0.1.2');
    await vi.advanceTimersByTimeAsync(0);
    expect(bg.get()).toMatchObject({ ready: '0.1.2', checking: false });
  });
});

it('an install that could not start leaves the update on offer', async () => {
  shell.updateCheck.mockResolvedValue('0.1.2');
  shell.updateInstall.mockRejectedValue('blocked');
  const { bg, restartToUpdate } = await start();
  await vi.advanceTimersByTimeAsync(5000);
  await restartToUpdate();
  expect(bg.get()).toMatchObject({ ready: '0.1.2', installing: false });
});
