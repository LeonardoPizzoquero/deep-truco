//! Command line: solves the scores, saves the first round, plays hands to check.
use deep_truco::*;
use rayon::prelude::*;
use std::{collections::HashMap, process::ExitCode, sync::Arc, time::Instant};

const USAGE: &str = "\
deep-truco: near-perfect play for two-player truco paulista

  deep-truco grid FILE EPS LOWEST            solve every score down to the total LOWEST, and append them to FILE
  deep-truco export FILE EPS FOLDER          save the first round of every score in FOLDER, from the values in FILE
  deep-truco play FILE DEALER OTHER TURNED EPS HANDS [LOG]
                                             solve one score and play it card by card
  deep-truco duel FILE DEALER OTHER TURNED HANDS
                                             the engine of the browser against the full strategy

EPS is what a player may still gain in one hand, from -1 (match lost) to +1 (won). TURNED is the place of the turned rank among
the nine plain ones, from weak to strong. `grid` and `export` take hours and can be stopped and started again.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Some(()) => ExitCode::SUCCESS,
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Does what the arguments say; nothing when they make no sense.
fn run(args: &[&str]) -> Option<()> {
    let points = |s: &str| s.parse::<usize>().ok().filter(|&n| n < 12);
    let turned = |s: &str| s.parse::<usize>().ok().filter(|&n| n < 9);
    match *args {
        ["grid", file, eps, lowest] => grid(file, eps.parse().ok()?, lowest.parse().ok()?),
        ["export", file, eps, folder] => export(file, eps.parse().ok()?, folder),
        ["play", file, a, b, class, eps, hands, ref log @ ..] if log.len() < 2 => {
            try_out(file, points(a)?, points(b)?, turned(class)?, eps.parse().ok()?, hands.parse().ok()?, log.first().copied())
        }
        ["duel", file, a, b, class, hands] => duel(file, points(a)?, points(b)?, turned(class)?, hands.parse().ok()?),
        ["--help" | "-h"] => println!("{USAGE}"),
        ["--version" | "-V"] => println!("deep-truco {}", env!("CARGO_PKG_VERSION")),
        _ => return None,
    }
    Some(())
}

/// All scores, from the last ones to 0 x 0.
fn grid(file: &str, eps: f32, least: usize) {
    use std::io::Write;
    let mut t = Table::load(file);
    let cards: Vec<Arc<Cards>> = (0..9).map(|c| Arc::new(Cards::new(c).fitted())).collect();
    let mut old: HashMap<(usize, usize, usize), Vec<f32>> = HashMap::new();
    let t0 = Instant::now();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
    for total in (least..=22).rev() {
        for a in 0..12 {
            let Some(b) = total.checked_sub(a) else { continue };
            if b > 11 || t.done[a][b] {
                continue;
            }
            let i = Instant::now();
            let shape = if a == 11 || b == 11 { (9, (a == 11) as usize, (b == 11) as usize) } else { (0, top(a), top(b)) };
            let (warm, mut x) = match old.remove(&shape) {
                Some(x) => (true, x),
                None => (false, vec![]),
            };
            let r0 = solve(&cards[4], &t, a, b, eps, &mut x, warm);
            let xr = &x;
            let mut r: Vec<(usize, (f32, f32, usize, [f32; 2]))> = [0, 1, 2, 3, 5, 6, 7, 8]
                .into_par_iter()
                .map(|c| {
                    let mut y = xr.clone();
                    (c, solve(&cards[c], &t, a, b, eps, &mut y, true))
                })
                .collect();
            r.push((4, r0));
            r.sort_by_key(|x| x.0);
            old.insert(shape, x);
            let w = |c: usize| if c == 8 { 0.2 } else { 0.1f32 };
            let (mut v, mut u) = (0., [0f32; 2]);
            for (c, q) in &r {
                v += w(*c) * (q.0 + q.1) / 2.;
                u[0] += w(*c) * q.3[0];
                u[1] += w(*c) * q.3[1];
                writeln!(out, "C\t{a}\t{b}\t{c}\t{}\t{}\t{}", q.0, q.1, q.2).unwrap()
            }
            t.v[a][b] = v;
            t.u[0][a][b] = u[0];
            t.u[1][a][b] = u[1];
            t.done[a][b] = true;
            writeln!(out, "S\t{a}\t{b}\t{v}\t{}\t{}\t{:.1}", u[0], u[1], i.elapsed().as_secs_f64()).unwrap();
            out.flush().unwrap();
            println!(
                "{:7.0}s  dealer {a:2} x {b:2}  {v:+.4}  whole match within {:.4}  turnups {:+.4} to {:+.4}  iterations {} then {}  {:.1}s",
                t0.elapsed().as_secs_f64(),
                (u[0] + u[1]) / 2.,
                r.iter().map(|x| x.1.0).fold(9., f32::min),
                r.iter().map(|x| x.1.1).fold(-9., f32::max),
                r[4].1.2,
                r.iter().map(|x| x.1.2).max().unwrap(),
                i.elapsed().as_secs_f64()
            )
        }
    }
}

/// Solves one score and plays it card by card, to see whether the strategy is really worth what the solver says.
fn try_out(file: &str, a: usize, b: usize, class: usize, eps: f32, hands: usize, out: Option<&str>) {
    let t = Table::load(file);
    let k = Arc::new(Cards::new(class).fitted());
    let mut x = vec![];
    let t0 = Instant::now();
    let (lo, hi, i, _, y) = solve_all(&k, &t, a, b, eps, &mut x, false);
    println!("{a} x {b}, class {class}: value between {lo:+.5} and {hi:+.5}, {i} iterations, {:.1}s", t0.elapsed().as_secs_f64());
    let (tp, first) = shape(a, b);
    let g = Game::new(k.clone(), t.win(a, b, 9), tp, first);
    let t0 = Instant::now();
    let (m, e, log) = rules::simulate(&g, &y, hands, 7, out.is_some());
    println!(
        "{hands} hands played: {m:+.5} +- {e:.5}, {:.1} errors from the middle, {:.1}s",
        (m - (lo + hi) as f64 / 2.) / e,
        t0.elapsed().as_secs_f64()
    );
    if let Some(out) = out {
        let mut text = String::new();
        for (q, n) in log {
            let h = k.hands[q[0] as usize];
            text += &format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                h.map(|x| x.to_string()).join(","),
                q[1],
                q[2],
                q[3],
                q[4],
                q[5],
                n[..2].iter().map(|x| x.to_string()).collect::<Vec<_>>().join("\t"),
                n[2],
                n[3..].iter().map(|x| x.to_string()).collect::<Vec<_>>().join("\t")
            )
        }
        std::fs::write(out, text).unwrap()
    }
}

/// Solves every score again with the known values of the later ones and keeps the first round of each. Can be stopped and resumed.
fn export(file: &str, eps: f32, folder: &str) {
    let t = Table::load(file);
    let cards: Vec<Arc<Cards>> = (0..9).map(|c| Arc::new(Cards::new(c).fitted())).collect();
    std::fs::create_dir_all(folder).unwrap();
    let mut old: HashMap<(usize, usize, usize), Vec<f32>> = HashMap::new();
    let t0 = Instant::now();
    for total in (0..=22usize).rev() {
        for a in 0..12 {
            let Some(b) = total.checked_sub(a) else { continue };
            if b > 11 {
                continue;
            }
            let name = |c: usize| format!("{folder}/{a}-{b}-{c}.bin");
            if (0..9).all(|c| std::path::Path::new(&name(c)).exists()) {
                continue;
            }
            let (tp, first) = shape(a, b);
            let kind = (first, tp[0], tp[1]);
            let i = Instant::now();
            let one = |c: usize, x: &mut Vec<f32>, warm: bool| {
                let k = &cards[c];
                let r = solve_all(k, &t, a, b, eps, x, warm);
                let g = Game::new(k.clone(), t.win(a, b, 9), tp, first);
                std::fs::write(name(c), first_round(&g, &r.4)).unwrap();
                (r.0 + r.1) / 2.
            };
            let (warm, mut x) = match old.remove(&kind) {
                Some(x) => (true, x),
                None => (false, vec![]),
            };
            let mut v = 0.1 * one(4, &mut x, warm);
            let xr = &x;
            v += [0, 1, 2, 3, 5, 6, 7, 8]
                .into_par_iter()
                .map(|c| {
                    let mut y = xr.clone();
                    one(c, &mut y, true) * if c == 8 { 0.2 } else { 0.1 }
                })
                .sum::<f32>();
            old.insert(kind, x);
            println!("{:7.0}s  {a} x {b}  {v:+.4} (was {:+.4})  {:.1}s", t0.elapsed().as_secs_f64(), t.v[a][b], i.elapsed().as_secs_f64())
        }
    }
}

/// The browser engine against the full strategy, each side in turn: what does it lose by solving the later rounds on the spot?
fn duel(file: &str, a: usize, b: usize, class: usize, hands: usize) {
    let t = Table::load(file);
    let k = Arc::new(Cards::new(class).fitted());
    let (lo, hi, _, _, y) = solve_all(&k, &t, a, b, 0.0005, &mut vec![], false);
    let (tp, first) = shape(a, b);
    let g = Game::new(k.clone(), t.win(a, b, 9), tp, first);
    let file = first_round(&g, &y);
    let kinds: Vec<u8> = (0..13).flat_map(|c| vec![c as u8; k.cap[c] as usize]).collect();
    println!("value between {lo:+.5} and {hi:+.5}");
    for side in 0..2 {
        let t0 = Instant::now();
        let r: Vec<(f64, f64, usize, usize, f32)> = (0..hands)
            .into_par_iter()
            .map(|h| {
                let mut rng = play::Rng(h as u64 * 7919 + side as u64);
                let mut d = kinds.clone();
                for i in 0..6 {
                    let j = i + (rng.bits() % (39 - i) as u64) as usize;
                    d.swap(i, j)
                }
                let mut l =
                    live::Live::new(k.clone(), &t, a, b, file.clone(), [[d[0], d[1], d[2]], [d[3], d[4], d[5]]], 2, rng.bits()).unwrap();
                let mut full = full::Full::new(&g, [[d[0], d[1], d[2]], [d[3], d[4], d[5]]]);
                while l.mover() < 2 {
                    let i = if l.mover() == side { l.draw() } else { full.draw(&g, &y, &mut rng) };
                    l.act(i);
                    full.act(&g, &y, i)
                }
                let (w, s, _) = l.result().unwrap();
                let u = g.win[STAKES.iter().position(|&x| x == s).unwrap()][w] as f64;
                (u, u * u, l.passes, (l.passes > 0) as usize, l.slack)
            })
            .collect();
        let n = hands as f64;
        let m = r.iter().map(|x| x.0).sum::<f64>() / n;
        let e = ((r.iter().map(|x| x.1).sum::<f64>() / n - m * m) / n).sqrt();
        let solved = r.iter().map(|x| x.3).sum::<usize>().max(1);
        println!(
            "engine as {}: {m:+.5} +- {e:.5}; {:.2} ms a hand on six threads, {:.0} passes on average, worst slack {:.4}",
            ["dealer", "other"][side],
            t0.elapsed().as_secs_f64() * 1000. / n,
            r.iter().map(|x| x.2).sum::<usize>() as f64 / solved as f64,
            r.iter().map(|x| x.4).fold(0f32, f32::max)
        );
    }
}
/// Follows a hand with the full strategy.
mod full {
    use super::*;
    use deep_truco::play::{Act, At};
    pub struct Full {
        at: At,
        state: [usize; 2],
    }
    impl Full {
        pub fn new(g: &Game, hands: [[u8; 3]; 2]) -> Self {
            let f = |mut h: [u8; 3]| {
                h.sort();
                g.k.hands.iter().position(|x| *x == h).unwrap()
            };
            Self { at: g.start(), state: [f(hands[0]), f(hands[1])] }
        }
        pub fn draw(&self, g: &Game, y: &[f32], rng: &mut play::Rng) -> usize {
            let v = g.choices(y, self.at, self.state[g.mover(self.at)]);
            let mut u = rng.unit();
            for (i, x) in v.iter().enumerate() {
                if u < x.1 {
                    return i;
                }
                u -= x.1
            }
            (0..v.len()).rev().find(|&i| v[i].1 > 0.).unwrap()
        }
        pub fn act(&mut self, g: &Game, y: &[f32], i: usize) {
            let p = g.mover(self.at);
            let (act, _, next, st) = g.choices(y, self.at, self.state[p])[i];
            if let (At::Node { c, .. }, Act::Card(m)) = (self.at, act) {
                let n = &g.k.c[c];
                if n.last {
                    let q = &g.k.lists[n.l[1 - p] as usize];
                    let y = q.rest[self.state[1 - p]][0];
                    self.state[1 - p] = (y > m || y == m && n.tie as usize != p) as usize
                }
            }
            self.state[p] = st;
            self.at = next;
        }
    }
}
