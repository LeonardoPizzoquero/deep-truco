//! What every score is worth.
use super::*;

pub struct Table {
    pub v: [[f32; 12]; 12],
    pub u: [[[f32; 12]; 12]; 2],
    pub done: [[bool; 12]; 12],
} // v: worth for the dealer (player 0) with [dealer's points][other's points]; u: what each side can get at most against the final strategies
pub fn top(s: usize) -> usize {
    (0..5).find(|&i| s as i32 + STAKES[i] >= 12).unwrap()
}
impl Table {
    /// kind 9: the values. kind 0 or 1: what that player can get at most later.
    pub fn win(&self, a: usize, b: usize, kind: usize) -> [[f32; 2]; 5] {
        let mut w = [[0f32; 2]; 5];
        if a == 11 && b == 11 {
            return [[1., -1.]; 5];
        }
        for i in 0..5 {
            let (x, y) = (a + STAKES[i] as usize, b + STAKES[i] as usize);
            let next = |d: usize, o: usize| match kind {
                9 => -self.v[d][o],
                0 => self.u[1][d][o],
                _ => -self.u[0][d][o],
            };
            w[i] = [if x >= 12 { 1. } else { next(b, x) }, if y >= 12 { -1. } else { next(y, a) }]
        }
        w
    }
    /// Nothing solved yet.
    pub fn empty() -> Self {
        Self { v: [[0.; 12]; 12], u: [[[0.; 12]; 12]; 2], done: [[false; 12]; 12] }
    }
    pub fn load(p: &str) -> Self {
        let mut t = Self::empty();
        if let Ok(s) = std::fs::read_to_string(p) {
            t.read(&s)
        }
        t
    }
    pub fn read(&mut self, s: &str) {
        let t = self;
        for l in s.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] != "S" {
                continue;
            }
            let (a, b) = (f[1].parse::<usize>().unwrap(), f[2].parse::<usize>().unwrap());
            t.v[a][b] = f[3].parse().unwrap();
            t.u[0][a][b] = f[4].parse().unwrap();
            t.u[1][a][b] = f[5].parse().unwrap();
            t.done[a][b] = true
        }
    }
}
/// Learns until nobody gains more than `eps`. Gives (low, high, iterations, best of 0 later, best of 1 later).
pub fn solve(k: &Arc<Cards>, t: &Table, a: usize, b: usize, eps: f32, x: &mut Vec<f32>, warm: bool) -> (f32, f32, usize, [f32; 2]) {
    let r = solve_all(k, t, a, b, eps, x, warm);
    (r.0, r.1, r.2, r.3)
}
pub fn solve_all(
    k: &Arc<Cards>,
    t: &Table,
    a: usize,
    b: usize,
    eps: f32,
    x: &mut Vec<f32>,
    warm: bool,
) -> (f32, f32, usize, [f32; 2], Vec<f32>) {
    let eleven = a == 11 || b == 11;
    let first = if eleven && a != b { if a == 11 { 0 } else { 1 } } else { 9 };
    let tp = if eleven { [0, 0] } else { [top(a), top(b)] };
    let g = Game::new(k.clone(), t.win(a, b, 9), tp, first);
    let n = g.values();
    if !warm || x.len() != n {
        x.clear();
        x.resize(n, 0.)
    }
    let mut y = vec![0f32; n];
    let one = vec![1f32; k.nh];
    let mut mem = vec![0f32; 1 << 20];
    let from = if warm { 8 } else { 0 };
    let run = |g: &Game, me: usize, best: bool, tf: f32, x: &mut [f32], y: &mut [f32], mem: &mut [f32]| -> f32 {
        let pos = tf.powf(1.5);
        let mut v = vec![0f32; k.nh];
        Walk { g, me, best, pos: pos / (pos + 1.), neg: 0., gam: (tf / (tf + 1.)).powi(4) }.walk(
            0,
            g.root(),
            (x, y),
            [&one, &one],
            &mut v,
            mem,
        );
        v.iter().sum()
    };
    let mut i = 0;
    let (mut lo, mut hi);
    loop {
        i += 1;
        let tf = (i + from) as f32;
        for me in 0..2 {
            run(&g, me, false, tf, x, &mut y, &mut mem);
        }
        if i % 8 == 0 {
            hi = run(&g, 0, true, tf, x, &mut y, &mut mem);
            lo = -run(&g, 1, true, tf, x, &mut y, &mut mem);
            if (hi - lo) / 2. <= eps || i >= 2000 {
                break;
            }
        }
    }
    let mut u = [0f32; 2];
    for me in 0..2 {
        let g = Game::new(k.clone(), t.win(a, b, me), tp, first);
        u[me] = run(&g, me, true, 1., x, &mut y, &mut mem)
    }
    (lo, hi, i, u, y)
}
pub fn shape(a: usize, b: usize) -> ([usize; 2], usize) {
    let eleven = a == 11 || b == 11;
    (if eleven { [0, 0] } else { [top(a), top(b)] }, if eleven && a != b { if a == 11 { 0 } else { 1 } } else { 9 })
}

/// The decisions of the first round, in the order of the tree: state, bet, place in memory.
pub fn first_round_nodes(g: &Game) -> Vec<(usize, usize, usize)> {
    let mut v = vec![];
    g.first_round_at(0, g.root(), 0, &mut v);
    v
}
/// The strategy of the first round, one byte for each choice (0 to 255). Later rounds are small enough to solve on the spot.
pub fn first_round(g: &Game, y: &[f32]) -> Vec<u8> {
    first_round_nodes(g)
        .iter()
        .flat_map(|&(c, b, off)| {
            let (_, nv) = g.own(c, b);
            g.spread(&y[off..off + nv], c, b).into_iter().map(|x| (x * 255.).round() as u8)
        })
        .collect()
}
impl Game {
    /// How many choices are cards, and how many there are in all, in a decision.
    pub fn own(&self, c: usize, b: usize) -> (usize, usize) {
        let n = &self.k.c[c];
        let (_, o, pend) = unbet(b);
        let p = if pend { 1 - o } else { n.turn as usize };
        let l = &self.k.lists[n.l[p] as usize];
        let len = l.hand.len();
        let raise = if pend { self.again(b, p) } else { self.may(b, p) };
        let np = if pend {
            0
        } else if n.hide {
            l.pairs.len()
        } else {
            l.up
        };
        (np, np + if pend { 2 * len } else { 0 } + if raise { len } else { 0 })
    }
    /// Turns the weights of a decision into chances, for every hand.
    pub fn spread(&self, own: &[f32], c: usize, b: usize) -> Vec<f32> {
        let n = &self.k.c[c];
        let (_, o, pend) = unbet(b);
        let p = if pend { 1 - o } else { n.turn as usize };
        let l = &self.k.lists[n.l[p] as usize];
        let len = l.hand.len();
        let (np, nv) = self.own(c, b);
        let state = |j: usize| if j < np { l.pairs[j] as usize } else { (j - np) % len };
        let mut sum = vec![0f32; len];
        let mut many = vec![0f32; len];
        for j in 0..nv {
            sum[state(j)] += own[j].max(0.);
            many[state(j)] += 1.
        }
        (0..nv)
            .map(|j| {
                let i = state(j);
                if sum[i] > 0. { own[j].max(0.) / sum[i] } else { 1. / many[i] }
            })
            .collect()
    }
    fn first_round_at(&self, c: usize, b: usize, off: usize, out: &mut Vec<(usize, usize, usize)>) {
        let k = &*self.k;
        let n = &k.c[c];
        let (s, o, pend) = unbet(b);
        let p = if pend { 1 - o } else { n.turn as usize };
        let (np, nv) = self.own(c, b);
        out.push((c, b, off));
        let mut next = off + nv;
        let raise = if pend { self.again(b, p) } else { self.may(b, p) };
        if pend {
            let nb = bet(s + 1, o, false);
            self.first_round_at(c, nb, next, out);
            next += self.size[c][nb] as usize;
            if raise {
                self.first_round_at(c, bet(s + 1, p, true), next, out)
            }
            return;
        }
        for bl in &k.lists[n.l[p] as usize].blocks {
            if bl.1 as usize >= np {
                break;
            }
            let kid = n.kids[bl.0 as usize] as usize;
            if k.c[kid].l.iter().any(|&l| k.lists[l as usize].n == 3) {
                self.first_round_at(kid, b, next, out)
            }
            next += self.size[kid][b] as usize
        }
        if raise {
            self.first_round_at(c, bet(s, p, true), next, out)
        }
    }
}
