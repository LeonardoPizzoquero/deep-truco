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

export function createEngine() {
  const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
  const waiting = new Map<number, { ok: (x: never) => void; no: (e: Error) => void }>();
  let next = 0;
  worker.onmessage = ({ data }) => {
    const w = waiting.get(data.id);
    waiting.delete(data.id);
    if (data.error) w?.no(new Error(data.error));
    else w?.ok(data.answer as never);
  };
  const ask = <T>(call: Call) =>
    new Promise<T>((ok, no) => {
      waiting.set(++next, { ok, no });
      worker.postMessage({ id: next, call });
    });
  return {
    deal: (d: Deal) => ask<HandState>({ do: 'deal', ...d }),
    act: (offer: number) => ask<HandState>({ do: 'act', offer }),
    draw: () => ask<number>({ do: 'draw' }),
    prefetch: (file: string) => ask<null>({ do: 'fetch', file }).catch(() => null),
  };
}
export type Engine = ReturnType<typeof createEngine>;
