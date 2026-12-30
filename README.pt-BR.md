# Deep Truco

[![ci](https://github.com/LeonardoPizzoquero/deep-truco/actions/workflows/ci.yml/badge.svg)](https://github.com/LeonardoPizzoquero/deep-truco/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-blue.svg)](LICENSE)

Jogo quase perfeito no truco paulista de dois jogadores, calculado para todos os placares em um computador doméstico.
[English](README.md)

**Jogue contra ele:** [deeptruco.leonardopizzoquero.dev](https://deeptruco.leonardopizzoquero.dev). Ele não vê as suas cartas.

[![A mesa do site](docs/table.jpg)](https://deeptruco.leonardopizzoquero.dev)

O programa calcula com que frequência blefar, pedir e correr com cada mão, em cada um dos 144 placares de uma partida.

## Resultados

Contra a estratégia final, um adversário perfeito ganha no máximo **meio ponto percentual** de chance de vencer a partida
inteira. A meta e as cinco conferências foram [escritas](docs/RULE.md) antes de a rodada completa terminar, e as cinco passaram:

| Conferência | Resultado |
|---|---|
| Quanto um adversário perfeito ainda ganha em uma mão, em todos os placares | no máximo 0,001, de -1 (partida perdida) a +1 (ganha) |
| O mesmo na partida inteira, desde o 0 x 0 | 0,0099, ou 0,49 ponto percentual |
| Valores já publicados por outro projeto | iguais, com diferença de até 0,001 |
| Um segundo programa, escrito à parte, no 8 x 8 | mesmo valor, dentro das duas margens |
| 40 milhões de mãos desde o 0 x 0, jogadas carta a carta por um juiz separado | +0,01878 ± 0,00003, dentro da margem |

A primeira rodada do 0 x 0 perdeu a segunda meta por pouco (0,0104, para um limite de 0,01), e esse placar foi calculado de novo
por mais tempo. O segundo programa discordou no começo: o erro era dele, em quem joga depois de um aumento aceito.

O que a estratégia faz no 0 x 0, com uma dama virada:

- Pede truco de cara com **10%** das mãos sem nada acima de um rei, e com **2%** das que têm ás ou 2.
- Corre de um truco na primeira rodada em **59%** das vezes.
- Com duas manilhas, pede de cara só em **17%** das vezes.
- Dar as cartas vale cerca de um ponto percentual: 50,9% das partidas.

## Limites

- Dois jogadores, sem sinais, com as regras do [truco-spec](https://github.com/baixada-cards/truco-spec): 12 pontos, vira, pedidos
  de 3, 6, 9 e 12, mão de onze e cartas escondidas a partir da segunda rodada. Outras regras pedem outra conta.
- O site arredonda a primeira rodada em passos de 1/32 e calcula as outras duas na hora. Em 80 mil mãos contra a estratégia
  completa no 10 x 10, antes desse arredondamento, isso não perdeu nada que desse para medir.
- É para jogar e aprender. Não use durante partidas valendo dinheiro.

Apesar do nome, que é uma referência ao Deep Blue, não há rede neural aqui. O projeto não tem ligação com a IBM.

## Como funciona

O método é a minimização de arrependimento contrafactual (CFR): o programa joga contra si mesmo e, a cada passada, caminha para o
que se arrependeu de não ter feito. Três ideias fazem a conta caber em um computador doméstico:

- **Mãos que jogam igual são juntadas.** Da última carta, só importa se ela ganha da que está na mesa. Sobram 16.578 estados
  das cartas para os 403 tipos de mão.
- **Jogadas que nunca ajudam ficam de fora,** como esconder uma carta quando mostrar é pelo menos tão bom.
- **Os placares são resolvidos do fim para o começo,** a partir do 11 x 11, porque o valor de uma mão depende dos placares
  seguintes.

Os 144 placares levaram pouco mais de cinco horas em seis núcleos (Ryzen 5 3500X), com cerca de 1 GB para cada vira do maior.

## Rodar

Com Rust 1.88 ou mais novo:

```console
cargo install --git https://github.com/LeonardoPizzoquero/deep-truco

deep-truco grid my-scores.tsv 0.001 21                      # os placares que somam 21 ou mais: segundos
deep-truco play data/scores.tsv 11 11 4 0.001 1000000       # resolve um placar e joga um milhão de mãos
```

[`data/scores.tsv`](data/scores.tsv) traz o valor de cada placar. A estratégia da primeira rodada está na
[release](https://github.com/LeonardoPizzoquero/deep-truco/releases), e [`web/`](web) é o site.

## Outros trabalhos

O [baixada-cards](https://github.com/baixada-cards) escreveu as regras usadas aqui, publicou valores exatos para os últimos placares
e tem o próprio site de estudo. O [truco-solver](https://github.com/ivoelbert/truco-solver) resolve o jogo argentino.

## Licença

[MIT](LICENSE). As regras seguem o truco-spec, também MIT. Agentes de código: leiam o [AGENTS.md](AGENTS.md).
