import { useEffect, useState } from 'react';
import { CardBack, CardFace } from './CardFace.tsx';
import { Shares } from './Shares.tsx';
import { labelOf, percent, verdict } from './advice.ts';
import { RIVAL } from './rival.ts';
import { type Card, kindOf, nameOf } from './deck.ts';
import type { Engine } from './engine.ts';
import { type Played, type Side, useMatch } from './useMatch.ts';

const strength = (p: Played, turned: Card) => (p.hidden ? -1 : kindOf(p.card, turned));
/** Who took a finished round; null when it tied. */
function taker([a, b]: Played[], turned: Card): Side | null {
  const d = strength(a, turned) - strength(b, turned);
  return d === 0 ? null : d > 0 ? a.side : b.side;
}

/** Points as poster numerals, with one block for each of the twelve. */
const Score = ({ side, name, points }: { side: Side; name: string; points: number }) => (
  <div className={`score ${side}`} role="img" aria-label={`${name}: ${points} de 12 pontos`}>
    <strong>{name}</strong>
    <b key={points}>{points}</b>
    <span className="ticks">
      {Array.from({ length: 12 }, (_, i) => (
        <i key={i} className={i < points ? 'on' : ''} />
      ))}
    </span>
  </div>
);

const Shout = ({ side, text }: { side: Side; text: string }) => (
  <p className={`shout ${side} ${/^(Desce|Corro)/.test(text) ? 'short' : 'loud'}`}>
    <span>{text}</span>
  </p>
);

export function Table({ engine }: { engine: Engine }) {
  const { match, start, next, retry, choose } = useMatch(engine);
  const [hiding, setHiding] = useState(false);
  const [hint, setHint] = useState(false);
  useEffect(() => start(false), [start]);
  const step = match?.table.length;
  useEffect(() => {
    setHiding(false);
    setHint(false);
  }, [step, match?.state?.asked]);
  if (!match) return null;

  const { state, turned, hands, table, phase } = match;
  const yours = phase === 'playing' && state?.mover === (match.dealer === 'you' ? 0 : 1);
  const offers = yours ? state!.offers : [];
  const canHide = offers.some((o) => o.act === 'hide');
  const cardOffer = (card: Card) =>
    offers.findIndex((o) =>
      o.act === 'show' ? true : o.act === (hiding ? 'hide' : 'card') && o.card === kindOf(card, turned),
    );
  const words = offers.map((o, i) => ({ o, i })).filter(({ o }) => ['accept', 'fold', 'raise'].includes(o.act));
  const eleven =
    state?.asked === 3 &&
    table.length === 0 &&
    match.points.you !== match.points.rival &&
    (match.points.you === 11 || match.points.rival === 11);
  const rounds = [0, 1, 2].map((r) => table.slice(r * 2, r * 2 + 2));
  const status =
    phase === 'loading'
      ? 'Embaralhando…'
      : phase === 'failed'
        ? 'Este placar ainda não está disponível.'
        : phase === 'hand-over' || phase === 'match-over'
          ? `${match.last!.folded && match.last!.winner === 'you' ? `${RIVAL} correu. ` : ''}${match.last!.winner === 'you' ? 'Você ganhou' : `${RIVAL} ganhou`} ${match.last!.points === 1 ? '1 ponto' : `${match.last!.points} pontos`}.`
          : !yours
            ? `${RIVAL} está pensando.`
            : eleven
              ? 'Mão de onze: jogar vale 3 pontos.'
              : state!.asked
                ? `${RIVAL} pediu ${state!.asked === 3 ? 'truco' : { 6: 'seis', 9: 'nove', 12: 'doze' }[state!.asked]}. E você?`
                : hiding
                  ? 'Escolha a carta que vai virada para baixo.'
                  : 'Sua vez.';

  const over = phase === 'hand-over' || phase === 'match-over';
  const stake = state?.stake ?? 1;
  return (
    <div className={`game ${over ? 'over' : ''}`}>
      <Score side="rival" name={RIVAL} points={match.points.rival} />
      <Score side="you" name="Você" points={match.points.you} />

      <div
        className="backs"
        role="img"
        aria-label={`${RIVAL} tem ${hands.rival.length} ${hands.rival.length === 1 ? 'carta' : 'cartas'}`}
      >
        {hands.rival.map((c) => (
          <CardBack key={c} />
        ))}
      </div>

      <div className="board">
        <figure>
          <CardFace card={turned} />
          <figcaption>Vira</figcaption>
        </figure>
        <ol>
          {rounds.map((r, i) => {
            const won = r.length === 2 ? taker(r, turned) : undefined;
            return (
              <li
                key={i}
                className={won === undefined ? '' : won === null ? 'tied' : won}
                aria-label={`Rodada ${i + 1}${won === undefined ? '' : won === null ? ', empate' : won === 'you' ? ', sua' : ', dele'}`}
              >
                <span className="number" aria-hidden="true">
                  {i + 1}
                </span>
                {(['rival', 'you'] as const).map((side) => {
                  const p = r.find((x) => x.side === side);
                  return (
                    p && (
                      <div key={side} className={`slot ${side}`}>
                        {p.hidden ? <CardBack /> : <CardFace card={p.card} turned={turned} />}
                      </div>
                    )
                  );
                })}
                <span className="won" aria-hidden="true">
                  {won === undefined ? '' : won === null ? 'Empate' : won === 'you' ? 'Sua' : 'Dele'}
                </span>
              </li>
            );
          })}
        </ol>
      </div>
      <p className="stake" data-stake={stake}>
        <span>Vale</span> <b key={stake}>{stake}</b>
      </p>

      {over ? (
        <section className="review">
          <h2>
            {phase === 'match-over'
              ? match.last!.winner === 'you'
                ? 'A partida é sua'
                : 'A partida é dele'
              : 'Suas decisões'}
          </h2>
          {match.decisions.length === 0 && <p>Você não decidiu nada nesta mão.</p>}
          <ol>
            {match.decisions.map((d, i) => {
              const v = verdict(d.offers, d.chosen);
              const o = d.offers[d.chosen];
              const what =
                d.card !== null
                  ? `${o.act === 'hide' ? 'Escondeu' : 'Jogou'} ${nameOf(d.card, turned)}`
                  : {
                      accept: 'Aceitou',
                      fold: 'Correu',
                      raise: 'Aumentou',
                      show: 'Mostrou a carta',
                      card: '',
                      hide: '',
                    }[o.act];
              return (
                <li key={i} className={v.mark}>
                  <details>
                    <summary>
                      <b>{what}</b> na {d.round}ª rodada
                      <span>
                        {v.text}: {percent(o.share)}
                      </span>
                    </summary>
                    <Shares
                      offers={d.offers}
                      asked={d.asked}
                      stake={d.stake}
                      hand={[
                        ...match.decisions.slice(i).flatMap((x) => (x.card === null ? [] : [x.card])),
                        ...hands.you,
                      ]}
                      turned={turned}
                      chosen={d.chosen}
                    />
                  </details>
                </li>
              );
            })}
          </ol>
        </section>
      ) : (
        <div className={`hand ${yours && !state!.asked ? 'live' : ''} ${hiding ? 'hiding' : ''}`}>
          {hands.you.map((card) => {
            const offer = cardOffer(card);
            return (
              <button
                key={card}
                type="button"
                disabled={offer < 0 || Boolean(state?.asked)}
                onClick={() => void choose(offer)}
                aria-label={`${hiding ? 'Esconder' : 'Jogar'} ${nameOf(card, turned)}`}
              >
                <CardFace card={card} turned={turned} />
              </button>
            );
          })}
        </div>
      )}

      <div className="talk">
        <p className="status" aria-live="polite">
          {status}
        </p>
        {hint && yours && (
          <section className="hint" aria-label="O que a estratégia faz com esta mão">
            <Shares offers={offers} asked={state!.asked} stake={state!.stake} hand={hands.you} turned={turned} />
          </section>
        )}
        <div className="controls">
          {phase === 'playing' && (
            <>
              {words.map(({ o, i }) => (
                <button key={o.act} type="button" className={o.act} onClick={() => void choose(i)}>
                  {eleven
                    ? { accept: 'Jogar a mão', fold: 'Correr', raise: '' }[o.act as 'accept']
                    : labelOf(o, state!.asked, state!.stake, hands.you, turned)}
                </button>
              ))}
              {canHide && (
                <button type="button" aria-pressed={hiding} onClick={() => setHiding(!hiding)}>
                  {hiding ? 'Jogar aberta' : 'Jogar escondida'}
                </button>
              )}
              {yours && (
                <button type="button" aria-expanded={hint} onClick={() => setHint(!hint)}>
                  {hint ? 'Fechar dica' : 'Dica'}
                </button>
              )}
            </>
          )}
          {phase === 'hand-over' && (
            <button type="button" className="raise" onClick={next}>
              Próxima mão
            </button>
          )}
          {phase === 'match-over' && (
            <button type="button" className="raise" onClick={() => start(true)}>
              Outra partida
            </button>
          )}
          {phase === 'failed' && (
            <button type="button" className="raise" onClick={retry}>
              Tentar de novo
            </button>
          )}
        </div>
      </div>

      {(['rival', 'you'] as const).map(
        (side) =>
          match.says[side] && (
            <Shout key={side + match.says[side] + table.length} side={side} text={match.says[side]} />
          ),
      )}
    </div>
  );
}
