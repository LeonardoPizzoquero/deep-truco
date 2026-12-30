//! One pass over the tree: learning (discounted regret matching) or best answers.
use super::*;

pub struct Walk<'a> {
    pub g: &'a Game,
    pub me: usize,
    pub best: bool,
    pub pos: f32,
    pub neg: f32,
    pub gam: f32,
}
type D<'a> = (&'a mut [f32], &'a mut [f32]);
#[inline]
fn cut<'a>(d: &mut D<'a>, n: usize) -> D<'a> {
    let (a, b) = std::mem::take(&mut d.0).split_at_mut(n);
    let (x, y) = std::mem::take(&mut d.1).split_at_mut(n);
    d.0 = b;
    d.1 = y;
    (a, x)
}
impl Walk<'_> {
    #[inline]
    fn pay(&self, s: usize, w: usize) -> f32 {
        let u = self.g.win[s][w];
        if self.me == 0 { u } else { -u }
    }
    /// `out[i] += u * sum of weight(i, j) r[j]`, for each hand i of player `p` against r of the other
    #[inline]
    pub fn weigh(&self, f: &Fit, p: usize, r: &[f32], u: f32, out: &mut [f32]) {
        let (a, b) = if p == 0 { (&f.a, &f.b) } else { (&f.b, &f.a) };
        let mut s = 0.;
        for (&x, &q) in b.iter().zip(r) {
            s += x * q
        }
        s *= u;
        for (o, &x) in out.iter_mut().zip(a) {
            *o += x * s
        }
        if p == 0 {
            for &(i, j, d) in &f.odd {
                out[i as usize] += d * u * r[j as usize]
            }
        } else {
            for &(i, j, d) in &f.odd {
                out[j as usize] += d * u * r[i as usize]
            }
        }
    }
    #[inline]
    fn src<'b>(&self, x: &'b [f32], y: &'b [f32]) -> &'b [f32] {
        if self.best { y } else { x }
    }
    /// Regrets and averages of one choice after its values are known.
    #[inline]
    fn learn(&self, r: &mut [f32], a: &mut [f32], q: &[f32], v: impl Fn(usize) -> f32, reach: impl Fn(usize) -> f32, sg: &[f32]) {
        for i in 0..r.len() {
            let o = r[i];
            r[i] = o * if o > 0. { self.pos } else { self.neg } + q[i] - v(i);
            a[i] = a[i] * self.gam + reach(i) * sg[i]
        }
    }
    fn fin(&self, a: usize, b: usize, mut d: D, ra: f32, rb: [f32; 2], out: &mut [f32; 2]) {
        // out[0] for a; out[0..2] for the other. type 0 loses, 1 wins
        let g = self.g;
        let (s, o, pend) = unbet(b);
        let r = 1 - a;
        let mea = self.me == a;
        if !pend {
            let play = |rb: [f32; 2], ra: f32, out: &mut [f32; 2]| {
                let (l, w) = (self.pay(s, a), self.pay(s, r));
                if mea {
                    out[0] += rb[0] * l + rb[1] * w
                } else {
                    out[0] += ra * l;
                    out[1] += ra * w
                }
            };
            if !g.may(b, r) {
                return play(rb, ra, out);
            }
            let (x, y) = cut(&mut d, 4);
            let z = self.src(x, y).to_vec4();
            let mut sg = [0f32; 4];
            for t in 0..2 {
                let (p, q) = (z[t].max(0.), z[t + 2].max(0.));
                let m = p + q;
                if m > 0. {
                    sg[t] = p / m;
                    sg[t + 2] = q / m
                } else {
                    sg[t] = 0.5;
                    sg[t + 2] = 0.5
                }
            }
            let k = bet(s, r, true);
            if mea {
                play([rb[0] * sg[0], rb[1] * sg[1]], ra, out);
                self.fin(a, k, d, ra, [rb[0] * sg[2], rb[1] * sg[3]], out)
            } else {
                let mut p = [0f32; 2];
                play(rb, ra, &mut p);
                let mut q = [0f32; 2];
                self.fin(a, k, d, ra, [rb[0] * sg[2], rb[1] * sg[3]], &mut q);
                let c = [p[0], p[1], q[0], q[1]];
                if self.best {
                    for t in 0..2 {
                        out[t] += p[t].max(q[t])
                    }
                } else {
                    let v = [sg[0] * p[0] + sg[2] * q[0], sg[1] * p[1] + sg[3] * q[1]];
                    self.learn(x, y, &c, |i| v[i & 1], |i| rb[i & 1], &sg);
                    out[0] += v[0];
                    out[1] += v[1]
                }
            }
            return;
        }
        let p = 1 - o;
        let re = g.again(b, p);
        let na = 2 + re as usize;
        let (nb, kb) = (bet(s + 1, o, false), bet(s + 1, p, true)); // answers: accept, fold, raise
        if p == a {
            let (x, y) = cut(&mut d, na);
            let mut z = [0f32; 3];
            z[..na].copy_from_slice(self.src(x, y));
            let mut sg = [0f32; 3];
            let mut m = 0.;
            for i in 0..na {
                sg[i] = z[i].max(0.);
                m += sg[i]
            }
            for i in 0..na {
                sg[i] = if m > 0. { sg[i] / m } else { 1. / na as f32 }
            }
            let d1 = cut(&mut d, g.fin[a][nb] as usize);
            let fold = self.pay(s, o);
            if mea {
                let mut q = [0f32; 3];
                let mut t = [0f32; 2];
                self.fin(a, nb, d1, ra * sg[0], rb, &mut t);
                q[0] = t[0];
                q[1] = (rb[0] + rb[1]) * fold;
                if re {
                    let mut t = [0f32; 2];
                    self.fin(a, kb, d, ra * sg[2], rb, &mut t);
                    q[2] = t[0]
                }
                if self.best {
                    out[0] += q[..na].iter().copied().fold(f32::MIN, f32::max)
                } else {
                    let v = (0..na).map(|i| sg[i] * q[i]).sum::<f32>();
                    self.learn(x, y, &q, |_| v, |_| ra, &sg);
                    out[0] += v
                }
            } else {
                self.fin(a, nb, d1, ra * sg[0], rb, out);
                out[0] += ra * sg[1] * fold;
                out[1] += ra * sg[1] * fold;
                if re {
                    self.fin(a, kb, d, ra * sg[2], rb, out)
                }
            }
        } else {
            let (x, y) = cut(&mut d, 2 * na);
            let mut z = [0f32; 6];
            z[..2 * na].copy_from_slice(self.src(x, y));
            let mut sg = [0f32; 6];
            for t in 0..2 {
                let mut m = 0.;
                for i in 0..na {
                    let h = z[i * 2 + t].max(0.);
                    sg[i * 2 + t] = h;
                    m += h
                }
                for i in 0..na {
                    let h = &mut sg[i * 2 + t];
                    *h = if m > 0. { *h / m } else { 1. / na as f32 }
                }
            }
            let d1 = cut(&mut d, g.fin[a][nb] as usize);
            let fold = self.pay(s, o);
            let part = |i: usize| [rb[0] * sg[i * 2], rb[1] * sg[i * 2 + 1]];
            if mea {
                self.fin(a, nb, d1, ra, part(0), out);
                let f = part(1);
                out[0] += (f[0] + f[1]) * fold;
                if re {
                    self.fin(a, kb, d, ra, part(2), out)
                }
            } else {
                let mut q = [0f32; 6];
                let mut t = [0f32; 2];
                self.fin(a, nb, d1, ra, part(0), &mut t);
                q[0] = t[0];
                q[1] = t[1];
                q[2] = ra * fold;
                q[3] = ra * fold;
                if re {
                    let mut t = [0f32; 2];
                    self.fin(a, kb, d, ra, part(2), &mut t);
                    q[4] = t[0];
                    q[5] = t[1]
                }
                if self.best {
                    for t in 0..2 {
                        out[t] += (0..na).map(|i| q[i * 2 + t]).fold(f32::MIN, f32::max)
                    }
                } else {
                    let mut v = [0f32; 2];
                    for i in 0..na {
                        v[0] += sg[i * 2] * q[i * 2];
                        v[1] += sg[i * 2 + 1] * q[i * 2 + 1]
                    }
                    self.learn(x, y, &q, |i| v[i & 1], |i| rb[i & 1], &sg);
                    out[0] += v[0];
                    out[1] += v[1]
                }
            }
        }
    }
    /// Adds to `out` what each hand of `me` is worth here. r: chance that each side's hands got here.
    pub fn walk(&self, c: usize, b: usize, mut d: D, r: [&[f32]; 2], out: &mut [f32], mem: &mut [f32]) {
        let g = self.g;
        let k = &*g.k;
        let n = &k.c[c];
        let (s, o, pend) = unbet(b);
        let p = if pend { 1 - o } else { n.turn as usize };
        let l = &k.lists[n.l[p] as usize];
        let len = l.hand.len();
        let mine = p == self.me;
        #[cfg(feature = "parallel")]
        let own = n.l[self.me] as usize;
        let np = if pend {
            0
        } else if n.hide {
            l.pairs.len()
        } else {
            l.up
        };
        let raise = if pend { g.again(b, p) } else { g.may(b, p) };
        let nv = np + if pend { 2 * len } else { 0 } + if raise { len } else { 0 };
        let (x, y) = cut(&mut d, nv);
        let (sg, mem) = mem.split_at_mut(nv);
        let (sum, mem) = mem.split_at_mut(len);
        let (q, mem) = if mine { mem.split_at_mut(nv) } else { mem.split_at_mut(0) };
        let z = if self.best { &*y } else { &*x };
        sum.fill(0.);
        let pairs = &l.pairs[..np];
        for i in 0..nv {
            sg[i] = z[i].max(0.)
        }
        for (&i, &h) in pairs.iter().zip(sg.iter()) {
            sum[i as usize] += h
        }
        for ch in sg[np..].chunks_exact(len) {
            for i in 0..len {
                sum[i] += ch[i]
            }
        }
        let extra = if pend { 2. } else { 0. } + raise as u8 as f32;
        let acts = if pend { None } else { Some(&l.acts[n.hide as usize]) };
        let na = |i: usize| extra + acts.map_or(0., |a| a[i]);
        for (&i, h) in pairs.iter().zip(sg.iter_mut()) {
            let i = i as usize;
            *h = if sum[i] > 0. { *h / sum[i] } else { 1. / na(i) }
        }
        for ch in sg[np..].chunks_exact_mut(len) {
            for i in 0..len {
                ch[i] = if sum[i] > 0. { ch[i] / sum[i] } else { 1. / na(i) }
            }
        }
        q.fill(0.);
        let rp = r[p];
        let ro = r[1 - p];
        if !pend && n.last {
            // the card goes to the table; the other holds one card
            let ol = &k.lists[n.l[1 - p] as usize];
            let ev = g.fin[p][b] as usize;
            let f = k.odds(n);
            let (fa, fb) = if p == 0 { (&f.a, &f.b) } else { (&f.b, &f.a) };
            let wins = |y: u8, m: u8| (y > m || (y == m && n.tie as usize != p)) as usize;
            let mut by = [0f32; K];
            for h in 0..ol.hand.len() {
                by[ol.rest[h][0] as usize] += fb[h] * ro[h]
            }
            let mut below = [0f32; K + 1];
            for y in 0..K {
                below[y + 1] = below[y] + by[y]
            }
            let mut rb = [[0f32; 2]; K];
            let mut t = [[0f32; 2]; K];
            for i in 0..len {
                let m = l.rest[i][0] as usize;
                let lose = below[m + (n.tie as usize == p) as usize];
                rb[i] = [fa[i] * lose, fa[i] * (below[K] - lose)]
            }
            for &(i, j, d) in &f.odd {
                let (i, h) = if p == 0 { (i, j) } else { (j, i) };
                rb[i as usize][wins(ol.rest[h as usize][0], l.rest[i as usize][0])] += d * ro[h as usize]
            }
            for j in 0..np {
                let i = pairs[j] as usize;
                let dd = cut(&mut d, ev);
                self.fin(p, b, dd, rp[i] * sg[j], rb[i].map(|x| x.max(0.)), &mut t[i]);
                if mine {
                    q[j] = t[i][0]
                }
            }
            if !mine {
                let (mut lo, mut hi) = ([0f32; K + 1], [0f32; K + 1]);
                for i in 0..len {
                    let m = l.rest[i][0] as usize;
                    lo[m] = fa[i] * t[i][0];
                    hi[m] = fa[i] * t[i][1]
                }
                let sum: f32 = lo.iter().sum();
                let (mut sl, mut sh) = (0., 0.);
                let mut g = [0f32; K];
                for y in 0..K {
                    let same = n.tie as usize != p;
                    if same {
                        sl += lo[y];
                        sh += hi[y];
                        g[y] = sum - sl + sh
                    } else {
                        g[y] = sum - sl + sh;
                        sl += lo[y];
                        sh += hi[y]
                    }
                }
                for h in 0..ol.hand.len() {
                    out[h] += fb[h] * g[ol.rest[h][0] as usize]
                }
                for &(i, j, d) in &f.odd {
                    let (i, h) = if p == 0 { (i, j) } else { (j, i) };
                    out[h as usize] += d * t[i as usize][wins(ol.rest[h as usize][0], l.rest[i as usize][0])]
                }
            }
        } else if !pend {
            let deep = n.l[0] + n.l[1] > 0
                && n.kids.iter().all(|&q| {
                    q & END > 0
                        || k.c[q as usize].hide
                        || k.lists[k.c[q as usize].l[0] as usize].n < 3 && k.lists[k.c[q as usize].l[1] as usize].n < 3
                })
                || n.hide
                || n.last;
            let big = !deep || (k.lists[n.l[0] as usize].n + k.lists[n.l[1] as usize].n >= 5);
            if cfg!(feature = "parallel") && big {
                #[cfg(feature = "parallel")]
                {
                    let mut jobs = vec![];
                    let mut qq = &mut q[..];
                    for bl in &l.blocks {
                        let (a, z) = (bl.1 as usize, bl.2 as usize);
                        if a >= np {
                            break;
                        }
                        let kid = n.kids[bl.0 as usize];
                        let dd = cut(&mut d, if kid & END > 0 { 0 } else { g.size[kid as usize][b] as usize });
                        let qs = if mine {
                            let (h, t) = std::mem::take(&mut qq).split_at_mut(z);
                            qq = t;
                            h
                        } else {
                            &mut [][..]
                        };
                        jobs.push((kid, a, z, dd, qs))
                    }
                    let sg = &*sg;
                    debug_assert!(jobs.iter().all(|j| j.0 & END == 0));
                    let res: Vec<Vec<f32>> = jobs
                        .into_par_iter()
                        .map(|(kid, a, z, dd, qs)| {
                            let rc: Vec<f32> = (a..a + z).map(|j| rp[pairs[j] as usize] * sg[j]).collect();
                            let mut mem = vec![0f32; 1 << 16];
                            let mut t = vec![0f32; if mine { 0 } else { k.lists[own].hand.len() }];
                            self.walk(kid as usize, b, dd, pair(p, ro, &rc), if mine { qs } else { &mut t }, &mut mem);
                            t
                        })
                        .collect();
                    for t in res {
                        for (o, x) in out.iter_mut().zip(t) {
                            *o += x
                        }
                    }
                }
            } else {
                let (rs, mem) = mem.split_at_mut(len);
                rs.fill(0.);
                if mine {
                    self.weigh(k.odds(n), p, ro, 1., rs)
                }
                for bl in &l.blocks {
                    let (a, z) = (bl.1 as usize, bl.2 as usize);
                    if a >= np {
                        break;
                    }
                    let kid = n.kids[bl.0 as usize];
                    let (rc, mem) = mem.split_at_mut(z);
                    for j in 0..z {
                        rc[j] = rp[pairs[a + j] as usize] * sg[a + j]
                    }
                    if kid & END > 0 {
                        let u = self.pay(s, (kid & 1) as usize);
                        if mine {
                            for j in a..a + z {
                                q[j] = u * rs[pairs[j] as usize]
                            }
                        } else {
                            for j in 0..z {
                                rs[pairs[a + j] as usize] += u * rc[j]
                            }
                        }
                    } else {
                        let dd = cut(&mut d, g.size[kid as usize][b] as usize);
                        self.walk(kid as usize, b, dd, pair(p, ro, rc), if mine { &mut q[a..a + z] } else { &mut *out }, mem)
                    }
                }
                if !mine {
                    self.weigh(k.odds(n), 1 - p, rs, 1., out)
                }
            }
        }
        let (rc, mem) = mem.split_at_mut(len);
        if pend {
            let nb = bet(s + 1, o, false);
            for i in 0..len {
                rc[i] = rp[i] * sg[i]
            }
            let dd = cut(&mut d, g.size[c][nb] as usize);
            self.walk(c, nb, dd, pair(p, ro, rc), if mine { &mut q[..len] } else { &mut *out }, mem);
            let u = self.pay(s, o);
            if mine {
                self.weigh(k.odds(n), p, ro, u, &mut q[len..2 * len])
            } else {
                for i in 0..len {
                    rc[i] = rp[i] * sg[len + i]
                }
                self.weigh(k.odds(n), 1 - p, rc, u, out)
            }
        }
        if raise {
            let a = nv - len;
            let kb = bet(if pend { s + 1 } else { s }, p, true);
            for i in 0..len {
                rc[i] = rp[i] * sg[a + i]
            }
            let dd = cut(&mut d, g.size[c][kb] as usize);
            self.walk(c, kb, dd, pair(p, ro, rc), if mine { &mut q[a..] } else { &mut *out }, mem)
        }
        if mine {
            sum.fill(if self.best { f32::MIN } else { 0. });
            if self.best {
                for (&i, &h) in pairs.iter().zip(q.iter()) {
                    let o = &mut sum[i as usize];
                    *o = o.max(h)
                }
                for ch in q[np..].chunks_exact(len) {
                    for i in 0..len {
                        sum[i] = sum[i].max(ch[i])
                    }
                }
            } else {
                for ((&i, &h), &e) in pairs.iter().zip(q.iter()).zip(sg.iter()) {
                    sum[i as usize] += h * e
                }
                for (ch, e) in q[np..].chunks_exact(len).zip(sg[np..].chunks_exact(len)) {
                    for i in 0..len {
                        sum[i] += ch[i] * e[i]
                    }
                }
                self.learn(&mut x[..np], &mut y[..np], &q[..np], |j| sum[pairs[j] as usize], |j| rp[pairs[j] as usize], &sg[..np]);
                for a in (np..nv).step_by(len) {
                    self.learn(&mut x[a..a + len], &mut y[a..a + len], &q[a..a + len], |i| sum[i], |i| rp[i], &sg[a..a + len])
                }
            }
            for i in 0..len {
                out[i] += sum[i]
            }
        }
    }
}
#[inline]
fn pair<'r>(p: usize, o: &'r [f32], a: &'r [f32]) -> [&'r [f32]; 2] {
    if p == 0 { [a, o] } else { [o, a] }
}
trait V4 {
    fn to_vec4(&self) -> [f32; 4];
}
impl V4 for &[f32] {
    fn to_vec4(&self) -> [f32; 4] {
        [self[0], self[1], self[2], self[3]]
    }
}
