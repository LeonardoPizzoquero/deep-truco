import { expect, test } from 'vitest';
import { createEngine } from './engine.ts';

/** Enough of a worker: it fails to load, or answers every question with 7. */
class Fake {
  onmessage: ((e: { data: unknown }) => void) | null = null;
  onerror: (() => void) | null = null;
  works: boolean;
  constructor(works: boolean) {
    this.works = works;
  }
  postMessage({ id }: { id: number }) {
    queueMicrotask(() => (this.works ? this.onmessage?.({ data: { id, answer: 7 } }) : this.onerror?.()));
  }
  terminate() {}
}

test('a worker that cannot start is an error, and the next question starts another', async () => {
  let started = 0;
  const engine = createEngine(() => new Fake(++started > 1) as unknown as Worker);
  await expect(engine.draw()).rejects.toThrow('the engine stopped');
  await expect(engine.draw()).resolves.toBe(7);
  await expect(engine.draw()).resolves.toBe(7);
  expect(started).toBe(2);
});
