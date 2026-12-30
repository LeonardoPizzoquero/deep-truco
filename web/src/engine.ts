// The solved strategy, in a worker so that the table never stops moving.
export type Act = 'card' | 'hide' | 'accept' | 'fold' | 'raise' | 'show';
export interface Offer {
  act: Act;
  card: number | null;
  share: number;
}
export interface HandState {
  mover: number;
  stake: number;
  asked: number;
  offers: Offer[];
  result: { winner: number; points: number; shown: boolean } | null;
}
export interface Deal {
  dealer: number;
  other: number;
  turned: number;
  cards: number[];
  person: number;
  seed: number;
}
export type Call =
  ({ do: 'deal' } & Deal) | { do: 'act'; offer: number } | { do: 'draw' } | { do: 'fetch'; file: string };

export function createEngine(start = () => new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })) {
  const waiting = new Map<number, { ok: (x: never) => void; no: (e: Error) => void }>();
  let worker: Worker | null = null;
  let next = 0;

  /** The worker, or a new one if the last could not start: a file may be missing for a moment. */
  function running() {
    if (worker) return worker;
    const fresh = start();
    fresh.onmessage = ({ data }) => {
      const w = waiting.get(data.id);
      waiting.delete(data.id);
      if (data.error) w?.no(new Error(data.error));
      else w?.ok(data.answer as never);
    };
    fresh.onerror = () => {
      fresh.terminate();
      if (worker === fresh) worker = null;
      for (const w of waiting.values()) w.no(new Error('the engine stopped'));
      waiting.clear();
    };
    return (worker = fresh);
  }
  const ask = <T>(call: Call) =>
    new Promise<T>((ok, no) => {
      const id = ++next;
      waiting.set(id, { ok, no });
      running().postMessage({ id, call });
    });
  return {
    deal: (d: Deal) => ask<HandState>({ do: 'deal', ...d }),
    act: (offer: number) => ask<HandState>({ do: 'act', offer }),
    draw: () => ask<number>({ do: 'draw' }),
    prefetch: (file: string) => ask<null>({ do: 'fetch', file }).catch(() => null),
  };
}
export type Engine = ReturnType<typeof createEngine>;
