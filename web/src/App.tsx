import { useMemo, useState, useSyncExternalStore } from 'react';
import { Ask } from './Ask.tsx';
import { RIVAL } from './rival.ts';
import { Table } from './Table.tsx';
import { createEngine } from './engine.ts';

const PAGES = { jogar: 'Jogar', consultar: 'Consultar', como: 'Como foi feito' };
type Page = keyof typeof PAGES;
const read = (): Page => (location.hash.slice(1) in PAGES ? (location.hash.slice(1) as Page) : 'jogar');
const listen = (f: () => void) => (addEventListener('hashchange', f), () => removeEventListener('hashchange', f));

export function App() {
  const page = useSyncExternalStore(listen, read);
  const play = useMemo(() => createEngine(), []);
  const [seen, setSeen] = useState(false);
  if (page === 'consultar' && !seen) setSeen(true);
  const ask = useMemo(() => (seen ? createEngine() : null), [seen]);
  return (
    <>
      <nav aria-label="Páginas">
        {Object.entries(PAGES).map(([id, text]) => (
          <a key={id} href={`#${id}`} aria-current={page === id ? 'page' : undefined}>
            {text}
          </a>
        ))}
      </nav>
      <main>
        <div hidden={page !== 'jogar'}>
          <Table engine={play} />
        </div>
        {page === 'consultar' && ask && <Ask engine={ask} />}
        {page === 'como' && <How />}
      </main>
    </>
  );
}

const How = () => (
  <article className="how">
    <h1>O {RIVAL} não rouba</h1>
    <p className="lead">
      Ele não vê as suas cartas. Segue uma estratégia calculada para o truco paulista de dois jogadores, com vira, mão
      de onze e pedidos de 3, 6, 9 e 12.
    </p>
    <ul>
      <li>
        <b>10%</b>
        <div>
          <h2>Lixo blefa mais que mão média</h2>
          <p>
            No 0 a 0, com uma dama virada, ele pede truco de cara com 10% das mãos sem nada e com 2% das que têm ás ou
            2.
          </p>
        </div>
      </li>
      <li>
        <b>59%</b>
        <div>
          <h2>Correr é normal</h2>
          <p>É quanto ele corre de um truco pedido na primeira rodada.</p>
        </div>
      </li>
      <li>
        <b>17%</b>
        <div>
          <h2>Mão forte espera</h2>
          <p>
            Com duas manilhas, ele só pede truco de cara nessa parte das vezes. Nas outras, deixa você se comprometer.
          </p>
        </div>
      </li>
    </ul>
    <div className="pair">
      <section>
        <h2>Resolvido, com margem conhecida</h2>
        <p>
          Um programa em Rust jogou contra si mesmo nos 144 placares possíveis, corrigindo cada decisão até quase não
          haver erro a explorar. Contra a estratégia final, nem um adversário perfeito ganha mais que meio ponto
          percentual em uma partida inteira.
        </p>
      </section>
      <section>
        <h2>Limites</h2>
        <p>
          Vale para dois jogadores, sem sinais. As regras variam pelo Brasil, e outras regras pedem outra conta. No
          site, a primeira rodada vem do cálculo completo, e as outras duas são calculadas na hora, no seu aparelho.
        </p>
      </section>
    </div>
    <p>
      Apesar do nome, não há rede neural nem ligação com a IBM. É para jogar e aprender: não use durante partidas
      valendo dinheiro.{' '}
      <a href="https://github.com/LeonardoPizzoquero/deep-truco">O código e as contas estão no GitHub</a>.
    </p>
  </article>
);
