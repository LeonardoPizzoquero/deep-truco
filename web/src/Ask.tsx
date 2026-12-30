import { useEffect, useRef, useState } from 'react';
import { CardFace } from './CardFace.tsx';
import { Shares } from './Shares.tsx';
import { type Card, RANKS, SUITS, kindOf, nameOf, turnedPlace } from './deck.ts';
import type { Engine, HandState } from './engine.ts';

type Scene = 'lead' | 'answer-card' | 'answer-truco';
const ORDER = [9, 8, 7, 6, 5, 4, 3, 2, 1, 0];

/** Points from 0 to 11, with buttons large enough for a thumb. */
function Points({ label, value, onChange }: { label: string; value: number; onChange: (n: number) => void }) {
  return (
    <div className="points">
      <span id={label}>{label}</span>
      <button
        type="button"
        aria-label={`${label}: um a menos`}
        disabled={value === 0}
        onClick={() => onChange(value - 1)}
      >
        −
      </button>
      <output aria-labelledby={label}>{value}</output>
      <button
        type="button"
        aria-label={`${label}: um a mais`}
        disabled={value === 11}
        onClick={() => onChange(value + 1)}
      >
        +
      </button>
    </div>
  );
}

export function Ask({ engine }: { engine: Engine }) {
  const [you, setYou] = useState(0);
  const [them, setThem] = useState(0);
  const [turned, setTurned] = useState<Card>(4 * 4);
  const [hand, setHand] = useState<Card[]>([9 * 4 + 3, 7 * 4, 1 * 4 + 2]);
  const [scene, setScene] = useState<Scene>('lead');
  const [theirs, setTheirs] = useState<Card>(8 * 4 + 1);
  const [slot, setSlot] = useState<'turned' | 'hand' | 'theirs'>('hand');
  const [answer, setAnswer] = useState<{ state: HandState; hand: Card[]; turned: Card } | 'wait' | 'failed'>('wait');
  const run = useRef(0);
  const eleven = you === 11 && them !== 11;
  const theirEleven = them === 11 && you !== 11;
  const flat = you === 11 || them === 11;
  const view: Scene = eleven ? 'lead' : flat && scene === 'answer-truco' ? 'lead' : scene;
  const used = [turned, ...hand, ...(view === 'answer-card' ? [theirs] : [])];
  const clash = new Set(used).size !== used.length;

  useEffect(() => {
    if (hand.length < 3 || clash) return;
    const id = ++run.current;
    setAnswer('wait');
    void (async () => {
      try {
        // You deal when they play first.
        const youDeal = view !== 'lead';
        const spare = Array.from({ length: 40 }, (_, i) => i).filter((c) => !used.includes(c));
        const other = view === 'answer-card' ? [theirs, spare[0], spare[1]] : spare.slice(0, 3);
        const cards = youDeal ? [...hand, ...other] : [...other, ...hand];
        let s = await engine.deal({
          dealer: youDeal ? you : them,
          other: youDeal ? them : you,
          turned: turnedPlace(turned),
          cards: cards.map((c) => kindOf(c, turned)),
          person: youDeal ? 0 : 1,
          seed: 1,
        });
        const force = async (test: (o: HandState['offers'][number]) => boolean) => {
          const i = s.offers.findIndex(test);
          if (i < 0) throw new Error('not possible');
          s = await engine.act(i);
        };
        if (theirEleven) await force((o) => o.act === 'accept');
        if (view === 'answer-card') await force((o) => o.act === 'card' && o.card === kindOf(theirs, turned));
        if (view === 'answer-truco') await force((o) => o.act === 'raise');
        if (run.current === id) setAnswer({ state: s, hand, turned });
      } catch {
        if (run.current === id) setAnswer('failed');
      }
    })();
    // `used` follows from the values below
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [you, them, turned, hand, view, theirs, engine, clash]);

  const pick = (card: Card) => {
    if (slot === 'turned') setTurned(card);
    else if (slot === 'theirs') setTheirs(card);
    else
      setHand(
        hand.includes(card)
          ? hand.filter((c) => c !== card)
          : hand.length < 3
            ? [...hand, card]
            : [...hand.slice(1), card],
      );
  };
  const taken = (card: Card) => used.includes(card) && !(slot === 'hand' && hand.includes(card));

  return (
    <div className="ask">
      <section>
        <h1>O que fazer com esta mão?</h1>
        <div className="setup">
          <div className="scores">
            <Points label="Seus pontos" value={you} onChange={setYou} />
            <Points label="Pontos do outro" value={them} onChange={setThem} />
          </div>
          {!eleven && (
            <fieldset>
              <legend>A situação</legend>
              {(
                [
                  ['lead', 'Eu jogo primeiro'],
                  ['answer-card', 'O outro jogou uma carta'],
                  ...(flat ? [] : [['answer-truco', 'O outro pediu truco de cara']]),
                ] as [Scene, string][]
              ).map(([id, text]) => (
                <label key={id}>
                  <input
                    type="radio"
                    name="scene"
                    checked={view === id}
                    onChange={() => {
                      setScene(id);
                      setSlot(id === 'answer-card' ? 'theirs' : 'hand');
                    }}
                  />
                  {text}
                </label>
              ))}
            </fieldset>
          )}
        </div>
        <div className="slots">
          {(
            [
              ['hand', 'Sua mão'],
              ['turned', 'Vira'],
              ...(view === 'answer-card' ? [['theirs', 'Carta do outro']] : []),
            ] as ['hand' | 'turned' | 'theirs', string][]
          ).map(([id, text]) => (
            <button key={id} type="button" aria-pressed={slot === id} onClick={() => setSlot(id)}>
              <span>{text}</span>
              <span className="minis">
                {(id === 'hand' ? hand : id === 'turned' ? [turned] : [theirs]).map((c) => (
                  <CardFace key={c} card={c} turned={id === 'turned' ? undefined : turned} />
                ))}
                {id === 'hand' && Array.from({ length: 3 - hand.length }, (_, i) => <i key={i} className="empty" />)}
              </span>
            </button>
          ))}
        </div>
      </section>
      <section className="answer" aria-live="polite">
        <h2>{eleven ? 'Mão de onze: jogar ou correr?' : 'A estratégia faz isto'}</h2>
        {hand.length < 3 ? (
          <p>Escolha três cartas.</p>
        ) : clash ? (
          <p>A mesma carta está em dois lugares.</p>
        ) : answer === 'wait' ? (
          <p>Calculando…</p>
        ) : answer === 'failed' ? (
          <p>Não deu para carregar a resposta. Mude uma carta para tentar de novo.</p>
        ) : (
          <>
            <Shares
              offers={answer.state.offers}
              asked={answer.state.asked}
              stake={answer.state.stake}
              hand={answer.hand}
              turned={answer.turned}
            />
            <p className="note">
              Quando aparecem duas opções fortes, alternar entre elas é o que impede o outro de ler o seu jogo.
            </p>
          </>
        )}
      </section>
      <div className="picker" role="group" aria-label="Escolher cartas">
        {SUITS.map((_, suit) =>
          ORDER.map((rank) => {
            const card = rank * 4 + suit;
            return (
              <button
                key={card}
                type="button"
                className={suit % 2 ? 'dark' : 'red'}
                disabled={taken(card)}
                aria-pressed={
                  slot === 'hand' ? hand.includes(card) : slot === 'turned' ? turned === card : theirs === card
                }
                aria-label={nameOf(card)}
                onClick={() => pick(card)}
              >
                {RANKS[rank]}
                <small>{'♦♠♥♣'[suit]}</small>
              </button>
            );
          }),
        )}
      </div>
    </div>
  );
}
