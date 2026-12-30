# AGENTS.md

Guidance for AI coding agents (and humans) working **on** this repository.
To **use** Deep Truco, read [`llms.txt`](llms.txt).

## Project in one paragraph

Deep Truco computes near-perfect play for two-player truco paulista at all 144 scores of a match. It is a Rust library with a
command, and a site that plays with the result. The first round comes from saved files; the browser solves the rest of the hand.

## Checks (all must pass before a commit)

| Command | What it checks |
|---|---|
| `cargo fmt --all --check` | formatting |
| `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo clippy --no-default-features --lib -- -D warnings` | lint, also as the browser gets it |
| `cargo test --release` | the last scores solved again and played; without `--release` they are slow |
| `cd web && npm ci && npm run wasm && npm run strategy`, then `npm run format:check`, `lint`, `typecheck`, `test`, `build` | the site |

`npm run strategy` downloads 73 MB from the release. Without it, the tests of whole hands in the site are skipped. With
`ALL_SCORES=1`, they play every score. On Windows, set `CARGO_TARGET_DIR` to a short path if the linker cannot open a file.

## Layout

| Path | Contents |
|---|---|
| `src/cards.rs` | what each side may hold, and every state the cards can be in |
| `src/game.rs` | bets, and where each decision lives in memory |
| `src/learn.rs` | one pass over the tree: learning, or the best answers |
| `src/table.rs` | the worth of every score, solving one, and the saved first round |
| `src/play.rs` | reads the strategy at any point of a hand |
| `src/rules.rs` | the referee: plays card by card, knowing nothing of the solver |
| `src/live.rs` | the engine of the browser |
| `src/main.rs` | the command |
| `check/` | the second solver, a crate of its own, and `answers.py`, which reads the log of `deep-truco play` |
| `data/scores.tsv` | the values: `S`, dealer, other, value, the most each side can get, seconds; `C` lines are per turned card |
| `web/` | the site: `web/wasm` compiles the engine, `web/src` is the page ([design](web/DESIGN.md)) |

## Conventions

- **Player 0 deals and player 1 plays first.** Worth goes from -1 to +1 for the dealer. Kinds of card: 0 to 8 the plain ranks, 9 to
  12 the wild ones. "Turned" is the place of the turned rank among the plain ones.
- **`rules.rs` and `check/` stay independent.** Do not share code with the solver: they exist to catch its mistakes.
- **The order of the tree is a file format.** A change in the order of the choices makes the saved files wrong; save them again
  with `deep-truco export`, pack them with `web/scripts/pack.py`, and publish a new release.
- **Say "near-perfect", with the margin,** and always two players, no signals, these rules.
- A new claim needs a goal written before the run, as in [docs/RULE.md](docs/RULE.md).
- English in code and documentation; the site is in Portuguese, and `README.pt-BR.md` mirrors `README.md`. Conventional Commits.

## Definition of done

1. All checks pass. 2. New behaviour has tests; fixes have a regression test. 3. README (both languages) and `llms.txt` are updated
if the command or the results changed.
