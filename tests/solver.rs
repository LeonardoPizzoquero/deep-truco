//! The solver against the saved values, the rules written apart, and the engine of the browser.
use deep_truco::live::Live;
use deep_truco::play::Rng;
use deep_truco::rules::simulate;
use deep_truco::{Cards, Game, Table, first_round, shape, solve_all};
use std::sync::Arc;

const SCORES: &str = include_str!("../data/scores.tsv");

fn table() -> Table {
    let mut t = Table::empty();
    t.read(SCORES);
    t
}

#[test]
fn every_score_is_saved_and_the_match_bound_holds() {
    let t = table();
    assert!(t.done.iter().flatten().all(|&x| x));
    let bound = (t.u[0][0][0] + t.u[1][0][0]) / 2.;
    assert!((0. ..0.01).contains(&bound), "{bound}");
    // More points are never worse, for the dealer or for the other.
    for a in 0..11 {
        for b in 0..12 {
            assert!(t.v[a + 1][b] > t.v[a][b] && t.v[b][a + 1] < t.v[b][a], "{a} {b}");
        }
    }
}

#[test]
fn eleven_all_is_solved_again_and_played_card_by_card() {
    let t = table();
    let mut mean = 0.;
    for class in 0..9 {
        let k = Arc::new(Cards::new(class).fitted());
        let (lo, hi, _, _, y) = solve_all(&k, &t, 11, 11, 0.001, &mut vec![], false);
        assert!(lo <= hi && hi - lo <= 0.002 + 1e-5);
        mean += (lo + hi) / 2. * if class == 8 { 0.2 } else { 0.1 };
        if class == 0 {
            // Another project published +0.1080 for this turned card.
            assert!(((lo + hi) / 2. - 0.1080).abs() < 0.001);
        }
        if class == 4 {
            let (points, first) = shape(11, 11);
            let g = Game::new(k, t.win(11, 11, 9), points, first);
            let (won, error, _) = simulate(&g, &y, 400_000, 7, false);
            assert!((won - ((lo + hi) / 2.) as f64).abs() < 4.5 * error, "{won} +- {error}");
        }
    }
    assert!((mean - t.v[11][11]).abs() < 0.001, "{mean}");
}

#[test]
fn the_engine_finishes_every_hand_and_refuses_a_wrong_file() {
    let t = table();
    let k = Arc::new(Cards::new(2).fitted());
    let (.., y) = solve_all(&k, &t, 11, 9, 0.002, &mut vec![], false);
    let (points, first) = shape(11, 9);
    let g = Game::new(k.clone(), t.win(11, 9, 9), points, first);
    let file = first_round(&g, &y);
    let kinds: Vec<u8> = (0..13).flat_map(|c| vec![c as u8; k.cap[c] as usize]).collect();
    let mut rng = Rng(5);
    for hand in 0..200 {
        let mut deck = kinds.clone();
        for i in 0..6 {
            let j = i + (rng.bits() % (deck.len() - i) as u64) as usize;
            deck.swap(i, j);
        }
        let hands = [[deck[0], deck[1], deck[2]], [deck[3], deck[4], deck[5]]];
        let mut l = Live::new(k.clone(), &t, 11, 9, file.clone(), hands, hand % 3, rng.bits()).unwrap();
        let mut steps = 0;
        while l.mover() < 2 {
            let total: f32 = l.offers().iter().map(|o| o.share).sum();
            assert!((total - 1.).abs() < 0.01, "{total}");
            let i = l.draw();
            l.act(i);
            steps += 1;
            assert!(steps < 40);
        }
        let (winner, stake, _) = l.result().unwrap();
        assert!(winner < 2 && [1, 3].contains(&stake));
    }
    let hands = [[0, 1, 3], [4, 5, 6]];
    assert!(Live::new(k, &t, 11, 9, vec![0; 10], hands, 0, 1).is_none());
}
