# Deep Truco

[![ci](https://github.com/LeonardoPizzoquero/deep-truco/actions/workflows/ci.yml/badge.svg)](https://github.com/LeonardoPizzoquero/deep-truco/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Near-perfect play for two-player truco paulista, computed for every score, on a home computer. [Português](README.pt-BR.md)

**Play against it:** [deeptruco.leonardopizzoquero.dev](https://deeptruco.leonardopizzoquero.dev). It does not see your cards.

[![The table of the site](docs/table.jpg)](https://deeptruco.leonardopizzoquero.dev)

Truco is a Brazilian card game of three short rounds, where anyone can raise the stakes with a shout and a good bluff wins
without cards. This program computes how often to bluff, call and fold with every hand, at each of the 144 scores of a match.

## Results

Against the final strategy, a perfect opponent gains at most **half a percentage point** of winning a whole match. The
goal and the five checks were [written down](docs/RULE.md) before the full run ended, and all five passed:

| Check | Result |
|---|---|
| What a perfect opponent can still gain in one hand, at every score | at most 0.001, from -1 (match lost) to +1 (won) |
| The same over a whole match, from 0 x 0 | 0.0099, or 0.49 points of percentage |
| Values already published by another project | agree within 0.001 |
| A second solver, written apart, at 8 x 8 | same value, inside both margins |
| 40 million hands from 0 x 0, played card by card by a separate referee | +0.01878 ± 0.00003, inside the margin |

The first run of 0 x 0 missed the second goal by a hair (0.0104, for a limit of 0.01), and that score was solved again for
longer. The second solver disagreed at first: the bug was in it, in whose turn it is after an accepted raise.

What the strategy does at 0 x 0, with a queen turned:

- It calls truco at once with **10%** of the hands that have nothing above a king, and with **2%** of those with an ace or a two.
- It folds to a truco in the first round **59%** of the time.
- With two wild cards it calls at once only **17%** of the time.
- Being the dealer is worth about one point of percentage: 50.9% of the matches.

## Limits

- Two players, no signals, and the rules of [truco-spec](https://github.com/baixada-cards/truco-spec): 12 points, a turned card,
  stakes of 1, 3, 6, 9 and 12, *mão de onze*, and cards face down from the second round on. Other rules need another run.
- The site rounds the first round to steps of 1/32 and solves the other two on the spot. Over 80,000 hands against the full
  strategy at 10 x 10, before that rounding, this lost nothing that could be measured.
- It is for playing and learning. Do not use it during games for money.

There is no neural network here, in spite of the name, which is a nod to Deep Blue. The project has no link with IBM.

## How it works

The method is counterfactual regret minimization: the program plays against itself, and after each pass it moves towards what it
regrets not having done. Three ideas make it fit on a home computer:

- **Hands that play alike are merged.** What matters of the last card is only whether it beats the one on the table. That
  leaves 16,578 states of the cards for the 403 kinds of hand.
- **Moves that can never help are left out,** such as hiding a card when showing it is at least as good.
- **The scores are solved from the end,** 11 x 11 first, because the worth of a hand depends on the scores it leads to.

All 144 scores took a little over five hours on six cores (Ryzen 5 3500X), with about 1 GB for each turned card of the largest.

## Run it

With Rust 1.88 or later:

```console
cargo install --git https://github.com/LeonardoPizzoquero/deep-truco

deep-truco grid my-scores.tsv 0.001 21                      # solve the scores that add up to 21 or more: seconds
deep-truco play data/scores.tsv 11 11 4 0.001 1000000       # solve one score, then play a million hands
```

[`data/scores.tsv`](data/scores.tsv) has the value of every score. The strategy of the first round is in the
[release](https://github.com/LeonardoPizzoquero/deep-truco/releases), and [`web/`](web) is the site.

## Other work

[baixada-cards](https://github.com/baixada-cards) wrote the rules used here, published exact values for the last scores, and has
its own site for study. [truco-solver](https://github.com/ivoelbert/truco-solver) solves the Argentine game.

## License

[MIT](LICENSE). The rules follow truco-spec, also MIT. AI coding agents: read [AGENTS.md](AGENTS.md).
