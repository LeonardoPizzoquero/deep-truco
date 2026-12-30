//! A second solver, written apart and without the shortcuts of the first. It exists only to check it (docs/RULE.md, rule 4).
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;
const K: usize = 13;
const HIDE: usize = 13;
#[derive(Clone, Default)]
struct List {
    hand: Vec<u16>,
    rest: Vec<[u8; 3]>,
    n: Vec<u8>,
} // private states: hand, cards left (sorted classes), how many
struct Move {
    pairs: Vec<(u16, u8, u16)>,
} // state, slot, state in the child
struct Cards {
    lists: Vec<List>,
    child: Vec<Vec<Option<(usize, Move)>>>,
    slots: Vec<Vec<u8>>,
    w: Vec<Vec<f32>>,
    wl: Mutex<()>,
    nh: usize,
    wh: Vec<f32>,
}
fn choose(n: i32, k: i32) -> f64 {
    if k > n || n < 0 {
        return 0.;
    }
    (0..k).map(|i| (n - i) as f64 / (i + 1) as f64).product()
}
impl Cards {
    fn new(blocked: usize) -> Self {
        let cap: Vec<i32> = (0..K)
            .map(|c| {
                if c > 8 {
                    1
                } else if c == blocked {
                    3
                } else {
                    4
                }
            })
            .collect();
        let mut hands = vec![];
        for a in 0..K {
            for b in a..K {
                for c in b..K {
                    let mut n = [0; K];
                    for x in [a, b, c] {
                        n[x] += 1
                    }
                    if (0..K).all(|i| n[i] <= cap[i]) {
                        hands.push([a as u8, b as u8, c as u8])
                    }
                }
            }
        }
        let nh = hands.len();
        let mut wh = vec![0f32; nh * nh];
        let total = choose(39, 3) * choose(36, 3);
        for i in 0..nh {
            for j in 0..nh {
                let (mut a, mut b) = ([0; K], [0; K]);
                for x in hands[i] {
                    a[x as usize] += 1
                }
                for x in hands[j] {
                    b[x as usize] += 1
                }
                wh[i * nh + j] = ((0..K).map(|c| choose(cap[c], a[c]) * choose(cap[c] - a[c], b[c])).product::<f64>() / total) as f32
            }
        }
        let mut s = Self {
            lists: vec![List { hand: (0..nh as u16).collect(), rest: hands, n: vec![3; nh] }],
            child: vec![],
            slots: vec![],
            w: vec![],
            wl: Mutex::new(()),
            nh,
            wh,
        };
        let mut stage = vec![0];
        let mut at = 0;
        while at < s.lists.len() {
            // moves: 0..12 face up, 13 face down (not in the first round)
            let l = s.lists[at].clone();
            let st = stage[at];
            let mut ch: Vec<Option<(usize, Move)>> = (0..14).map(|_| None).collect();
            let mut sl = vec![0u8; l.hand.len()]; // bit mask of usable slots: up 0..2, down 3..5
            for m in 0..14 {
                if st == 3 || (m == HIDE && st == 0) {
                    continue;
                }
                let mut c = List::default();
                let mut p = vec![];
                for i in 0..l.hand.len() {
                    let r = &l.rest[i][..l.n[i] as usize];
                    for k in 0..r.len() {
                        if k > 0 && r[k] == r[k - 1] {
                            continue;
                        }
                        if m == HIDE || r[k] as usize == m {
                            let mut q = [0u8; 3];
                            let mut z = 0;
                            for (y, &x) in r.iter().enumerate() {
                                if y != k {
                                    q[z] = x;
                                    z += 1
                                }
                            }
                            let slot = k + if m == HIDE { 3 } else { 0 };
                            sl[i] |= 1 << slot;
                            p.push((i as u16, slot as u8, c.hand.len() as u16));
                            c.hand.push(l.hand[i]);
                            c.rest.push(q);
                            c.n.push(z as u8)
                        }
                    }
                }
                if !p.is_empty() {
                    s.lists.push(c);
                    stage.push(st + 1);
                    ch[m] = Some((s.lists.len() - 1, Move { pairs: p }))
                }
            }
            s.child.push(ch);
            s.slots.push(sl);
            at += 1
        }
        println!("{} hands, {} lists", nh, s.lists.len());
        s
    }
    /// out[i] = sum over j of weight(i, j) r[j] * u
    #[inline]
    fn weigh(&self, a: usize, b: usize, r: &[f32], u: f32, out: &mut [f32]) {
        let (la, lb) = (&self.lists[a].hand, &self.lists[b].hand);
        for (o, &x) in out.iter_mut().zip(la) {
            let row = &self.wh[x as usize * self.nh..][..self.nh];
            let mut s = 0.;
            for (&y, &q) in lb.iter().zip(r) {
                s += row[y as usize] * q
            }
            *o = s * u
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    l: [u16; 2],
    up: [u8; 2],
    turn: u8,
    lead: u8,
    first: u8,
    res: [u8; 2],
    done: u8,
    stake: u8,
    owner: u8,
    pend: bool,
} // up: card of the current round (255 none); res: 0/1 winner, 2 tie
const STAKES: [i32; 5] = [1, 3, 6, 9, 12];
struct Game {
    c: Cards,
    win: Vec<[f32; 2]>,
    top: [u8; 2],
} // win[stake][winner] = value for player 0; top[p]: highest stake index p may raise to
enum Next {
    End(f32),
    Go(Node),
}
impl Game {
    fn play(&self, n: &Node, m: usize) -> Option<Next> {
        let p = n.turn as usize;
        let (cl, _) = self.c.child[n.l[p] as usize][m].as_ref()?;
        let mut k = *n;
        k.l[p] = *cl as u16;
        k.up[p] = m as u8;
        if n.up[1 - p] == 255 {
            k.turn = 1 - n.turn;
            return Some(Next::Go(k));
        }
        let (a, b) = (k.up[0], k.up[1]);
        let v = |x: u8| if x as usize == HIDE { -1 } else { x as i32 };
        let r = if v(a) > v(b) {
            0
        } else if v(b) > v(a) {
            1
        } else {
            2
        };
        k.up = [255; 2];
        let d = n.done as usize;
        let end = |w: u8| Some(Next::End(self.win[n.stake as usize][w as usize]));
        match d {
            0 => k.res[0] = r,
            1 => {
                let q = n.res[0];
                if r == q && r < 2 {
                    return end(r);
                }
                if q == 2 && r < 2 {
                    return end(r);
                }
                if r == 2 && q < 2 {
                    return end(q);
                }
                k.res[1] = r
            }
            _ => {
                return end(if r < 2 {
                    r
                } else if n.res[0] < 2 {
                    n.res[0]
                } else {
                    n.first
                });
            }
        }
        k.done += 1;
        if r < 2 {
            k.lead = r
        }
        k.turn = k.lead;
        Some(Next::Go(k))
    }
    fn can_raise(&self, n: &Node, p: u8) -> bool {
        n.owner != p && n.stake < self.top[p as usize]
    }
    fn slots(&self, n: &Node) -> usize {
        if n.pend { 3 } else { 7 }
    }
    fn size(&self, n: &Node, memo: &mut HashMap<Node, usize>) -> usize {
        if let Some(&s) = memo.get(n) {
            return s;
        }
        let p = n.turn;
        let mut s = self.c.lists[n.l[p as usize] as usize].hand.len() * self.width(n);
        for k in self.kids(n) {
            if let Next::Go(k) = k.1 {
                s += self.size(&k, memo)
            }
        }
        memo.insert(*n, s);
        s
    }
    fn width(&self, n: &Node) -> usize {
        if n.pend {
            2 + (n.stake + 1 < self.top[n.turn as usize]) as usize
        } else {
            let st = self.c.lists[n.l[n.turn as usize] as usize].n[0] as usize;
            st * (1 + (st < 3) as usize) + self.can_raise(n, n.turn) as usize
        }
    }
    /// children: (move, next). moves 0..13 cards, 20 raise, 21 accept, 22 fold
    fn kids(&self, n: &Node) -> Vec<(usize, Next)> {
        let p = n.turn;
        let mut v = vec![];
        let raise = |n: &Node| {
            let mut k = *n;
            if n.pend {
                k.stake += 1
            }
            k.owner = p;
            k.pend = true;
            k.turn = 1 - p;
            Next::Go(k)
        };
        if n.pend {
            let mut k = *n;
            k.stake += 1;
            k.pend = false;
            k.turn = if n.up[n.lead as usize] == 255 { n.lead } else { 1 - n.lead }; /* whoever was about to play, even after a raise of a raise */
            if n.owner == 3 {
                k.owner = 2
            }
            v.push((21, Next::Go(k)));
            v.push((22, Next::End(self.win[n.stake as usize][1 - p as usize])));
            let mut q = *n;
            q.stake += 1;
            if q.stake < self.top[p as usize] {
                v.push((20, raise(n)))
            }
        } else {
            for m in 0..14 {
                if let Some(x) = self.play(n, m) {
                    v.push((m, x))
                }
            }
            if self.can_raise(n, p) {
                v.push((20, raise(n)))
            }
        }
        v
    }
}
struct Task<'a> {
    g: &'a Game,
    me: usize,
    t: f32,
    best: bool,
    size: &'a HashMap<Node, usize>,
}
impl Task<'_> {
    /// rs: regrets and sums of this subtree. ra: chance that each side's cards got here. out: value for `me`.
    fn walk(&self, n: &Node, rs: &mut [[f32; 2]], ra: [&[f32]; 2], out: &mut [f32]) {
        let g = self.g;
        let p = n.turn as usize;
        let li = n.l[p] as usize;
        let list = &g.c.lists[li];
        let c = list.hand.len();
        let w = g.width(n);
        let (own, mut rest) = rs.split_at_mut(c * w);
        let kids = g.kids(n);
        let nup = list.n.first().copied().unwrap_or(0) as usize;
        let hasd = nup < 3;
        let raise = g.can_raise(n, n.turn);
        let slot = |s: usize| if s >= 3 { nup + s - 3 } else { s };
        let rslot = w - 1;
        let _ = raise;
        let mut sg = vec![0f32; c * w];
        let mask = &g.c.slots[li];
        let usable = |i: usize, s: usize| -> bool {
            if n.pend {
                true
            } else if raise && s == rslot {
                true
            } else {
                let bit = if s >= nup { s - nup + 3 } else { s };
                mask[i] >> bit & 1 == 1 && (bit < 3 || hasd)
            }
        };
        let avg = self.best;
        for i in 0..c {
            let mut sum = 0.;
            for s in 0..w {
                if usable(i, s) {
                    let x = if avg { own[i * w + s][1] } else { own[i * w + s][0].max(0.) };
                    sg[i * w + s] = x;
                    sum += x
                }
            }
            if sum > 0. {
                for s in 0..w {
                    sg[i * w + s] /= sum
                }
            } else {
                let k = (0..w).filter(|&s| usable(i, s)).count() as f32;
                for s in 0..w {
                    sg[i * w + s] = if usable(i, s) { 1. / k } else { 0. }
                }
            }
        }
        let mine = p == self.me;
        let ol = n.l[1 - self.me] as usize;
        let nm = g.c.lists[n.l[self.me] as usize].hand.len();
        let mut q = if mine { vec![if self.best { f32::MIN } else { 0. }; c * w] } else { vec![] };
        if !mine {
            out.fill(0.)
        }
        let mut jobs = vec![];
        for (m, k) in kids {
            let r: &mut [[f32; 2]] = if let Next::Go(k) = &k {
                let (a, b) = std::mem::take(&mut rest).split_at_mut(self.size[k]);
                rest = b;
                a
            } else {
                &mut []
            };
            jobs.push((m, k, r))
        }
        let run = |(m, k, r): (usize, Next, &mut [[f32; 2]])| -> (usize, Vec<f32>) {
            let (fixed, cl) = if m >= 20 {
                (
                    Some(match m {
                        20 => rslot,
                        21 => 0,
                        _ => 1,
                    }),
                    li,
                )
            } else {
                (None, g.c.child[li][m].as_ref().unwrap().0)
            };
            let mut rc = vec![0f32; g.c.lists[cl].hand.len()];
            if let Some(s) = fixed {
                for i in 0..c {
                    rc[i] = ra[p][i] * sg[i * w + s]
                }
            } else {
                for &(i, s, j) in &g.c.child[li][m].as_ref().unwrap().1.pairs {
                    rc[j as usize] = ra[p][i as usize] * sg[i as usize * w + slot(s as usize)]
                }
            }
            let mut v = vec![0f32; if mine { rc.len() } else { nm }];
            match k {
                Next::End(u) => {
                    let u = if self.me == 0 { u } else { -u };
                    if mine { g.c.weigh(cl, ol, ra[1 - p], u, &mut v) } else { g.c.weigh(n.l[self.me] as usize, cl, &rc, u, &mut v) }
                }
                Next::Go(k) => {
                    let a = if p == 0 { [&rc[..], ra[1]] } else { [ra[0], &rc[..]] };
                    self.walk(&k, r, a, &mut v)
                }
            }
            (m, v)
        };
        let big = n.done == 0;
        let res: Vec<(usize, Vec<f32>)> = if big { jobs.into_par_iter().map(run).collect() } else { jobs.into_iter().map(run).collect() };
        for (m, v) in res {
            if !mine {
                for (o, x) in out.iter_mut().zip(&v) {
                    *o += x
                }
            } else if m >= 20 {
                let s = match m {
                    20 => rslot,
                    21 => 0,
                    _ => 1,
                };
                for i in 0..c {
                    q[i * w + s] = v[i]
                }
            } else {
                for &(i, s, j) in &g.c.child[li][m].as_ref().unwrap().1.pairs {
                    q[i as usize * w + slot(s as usize)] = v[j as usize]
                }
            }
        }
        if mine {
            if self.best {
                for i in 0..c {
                    out[i] = q[i * w..][..w].iter().copied().fold(f32::MIN, f32::max)
                }
            } else {
                let t = self.t;
                let pos = t.powf(1.5);
                let pos = pos / (pos + 1.);
                let gm = (t / (t + 1.)).powi(2);
                for i in 0..c {
                    let mut v = 0.;
                    for s in 0..w {
                        v += sg[i * w + s] * q[i * w + s]
                    }
                    out[i] = v;
                    let r = ra[p][i];
                    for s in 0..w {
                        let o = &mut own[i * w + s];
                        o[0] = o[0] * if o[0] > 0. { pos } else { 0.5 } + q[i * w + s] - v;
                        o[1] = o[1] * gm + r * sg[i * w + s]
                    }
                }
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = a[1].as_str();
    let nstake: u8 = if mode == "w" {
        a[3].parse().unwrap()
    } else if mode.starts_with('m') {
        0
    } else {
        mode.parse().unwrap()
    };
    let iters: usize = a[2].parse().unwrap();
    let c = Cards::new(0);
    // player 0 deals, player 1 leads
    let val = |i: usize, d: f32| a.get(i).map_or(d, |x| x.parse().unwrap());
    let win = if mode == "w" {
        a[4..].chunks(2).map(|x| [x[0].parse().unwrap(), x[1].parse().unwrap()]).collect()
    } else if mode == "md" || mode == "mn" {
        let f = -val(3, 0.108);
        vec![[f, f], [1., -1.]]
    } else if nstake == 0 {
        vec![[1., -1.]]
    } else {
        let mut v = vec![[val(3, 0.2594), val(4, -0.2436)]];
        for _ in 1..=nstake {
            v.push([1., -1.])
        }
        v
    };
    let g = Game { c, win, top: [nstake; 2] };
    let root = Node { l: [0; 2], up: [255; 2], turn: 1, lead: 1, first: 1, res: [2; 2], done: 0, stake: 0, owner: 2, pend: false };
    let root = match mode {
        "md" => Node { turn: 0, owner: 3, pend: true, ..root },
        "mn" => Node { owner: 3, pend: true, ..root },
        _ => root,
    };
    let mut memo = HashMap::new();
    let n = g.size(&root, &mut memo);
    println!(
        "stakes {:?}: {} public nodes, {:.1} M values, {:.2} GB",
        &STAKES[..=nstake as usize],
        memo.len(),
        n as f64 / 1e6,
        n as f64 * 8. / 1e9
    );
    if iters == 0 {
        return;
    }
    let mut rs = vec![[0f32; 2]; n];
    let ones = vec![1f32; g.c.nh];
    let t0 = Instant::now();
    for t in 1..=iters {
        let mut v = vec![0f32; g.c.nh];
        for me in 0..2 {
            Task { g: &g, me, t: t as f32, best: false, size: &memo }.walk(&root, &mut rs, [&ones, &ones], &mut v)
        }
        if t % (iters / 10).max(1) == 0 {
            let mut b = [0f32; 2];
            for me in 0..2 {
                Task { g: &g, me, t: 0., best: true, size: &memo }.walk(&root, &mut rs, [&ones, &ones], &mut v);
                b[me] = v.iter().sum()
            }
            println!(
                "{t:5} {:7.1}s  best answers {:+.5} {:+.5}  value between {:+.5} and {:+.5}  exploitability {:.5}",
                t0.elapsed().as_secs_f64(),
                b[0],
                b[1],
                -b[1],
                b[0],
                (b[0] + b[1]) / 2.
            )
        }
    }
}
