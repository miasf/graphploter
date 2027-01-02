//! 多項式を点のまわりで展開した、いちばん低い次数の部分（接錐）・2 次の部分の階数と符号・$y^2=x^{k+1}$ の型。全部厳密な数で計算する。
//!
//! - 数は平方根の数の実部と虚部（[`Cx`]）
//! - 2 次の部分は、合同変換で対角の形にする（$P^\top HP$）。対角の 0 でない数の個数が階数、正・負の個数が符号
//! - 階数が変数の数より 1 つだけ少なければ、分裂の補題で 1 変数 $u$ の式 $c\,u^{k+1}+\cdots$ が残る。残りの変数を、
//!   その向きの偏微分が 0 になる $u$ のべき級数として解いて求める

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::exact::algebraic::QRad;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;

/// 平方根の数を実部・虚部にもつ複素数
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cx {
    pub re: QRad,
    pub im: QRad,
}

impl Cx {
    pub fn rational(q: Rat) -> Cx {
        Cx { re: QRad::rational(q), im: QRad::rational(Rat::ZERO) }
    }

    pub fn zero() -> Cx {
        Cx::rational(Rat::ZERO)
    }

    pub fn one() -> Cx {
        Cx::rational(Rat::ONE)
    }

    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }

    pub fn as_rational(&self) -> Option<Rat> {
        self.is_real().then(|| self.re.as_rational()).flatten()
    }

    pub fn add(&self, o: &Cx) -> Cx {
        Cx { re: self.re.add(&o.re), im: self.im.add(&o.im) }
    }

    pub fn neg(&self) -> Cx {
        Cx { re: self.re.neg(), im: self.im.neg() }
    }

    pub fn sub(&self, o: &Cx) -> Cx {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Cx) -> Cx {
        if self.is_real() && o.is_real() {
            return Cx { re: self.re.mul(&o.re), im: QRad::rational(Rat::ZERO) };
        }
        Cx { re: self.re.mul(&o.re).sub(&self.im.mul(&o.im)), im: self.re.mul(&o.im).add(&self.im.mul(&o.re)) }
    }

    pub fn scale(&self, q: &Rat) -> Cx {
        Cx { re: self.re.scale(q), im: self.im.scale(q) }
    }

    /// 逆数（0 なら None）
    pub fn inverse(&self) -> Option<Cx> {
        if self.is_real() {
            return Some(Cx { re: self.re.inverse()?, im: QRad::rational(Rat::ZERO) });
        }
        let size = self.re.mul(&self.re).add(&self.im.mul(&self.im)).inverse()?;
        Some(Cx { re: self.re.mul(&size), im: self.im.neg().mul(&size) })
    }

    /// 近似の値（実部, 虚部）
    pub fn approx(&self) -> (f64, f64) {
        (self.re.approx(), self.im.approx())
    }

    /// 符号（実数のとき）
    pub fn sign(&self) -> i32 {
        self.re.sign()
    }
}

/// 点からのずれの多項式（[`Cx`] の係数。鍵は変数ごとの指数）
pub(super) type Local = BTreeMap<Vec<u32>, Cx>;

fn put(p: &mut Local, e: Vec<u32>, c: Cx) {
    let v = match p.get(&e) {
        Some(old) => old.add(&c),
        None => c,
    };
    if v.is_zero() {
        p.remove(&e);
    } else {
        p.insert(e, v);
    }
}

fn degree(e: &[u32]) -> u32 {
    e.iter().sum()
}

/// 次数が `most` より高い項を捨てた積
fn times(a: &Local, b: &Local, most: u32) -> Local {
    let mut out = Local::new();
    for (e, c) in a {
        for (f, d) in b.iter().filter(|(f, _)| degree(e) + degree(f) <= most) {
            put(&mut out, e.iter().zip(f).map(|(x, y)| x + y).collect(), c.mul(d));
        }
    }
    out
}

/// 変数ごとに 1 次以上の式を入れる（次数が `most` より高い項は捨てる）。`into` の変数の数は `n`
fn composed(p: &Local, into: &[Local], n: usize, most: u32) -> Local {
    let one = Local::from([(vec![0; n], Cx::one())]);
    // 入れる式のべき
    let mut powers: Vec<Vec<Local>> = into.iter().map(|_| vec![one.clone()]).collect();
    let mut out = Local::new();
    for (e, c) in p.iter().filter(|(e, _)| degree(e) <= most) {
        let mut now = one.clone();
        for (k, &m) in e.iter().enumerate() {
            while powers[k].len() <= m as usize {
                let next = times(&powers[k][powers[k].len() - 1], &into[k], most);
                powers[k].push(next);
            }
            if m > 0 {
                now = times(&now, &powers[k][m as usize], most);
            }
        }
        for (f, d) in now {
            put(&mut out, f, d.mul(c));
        }
    }
    out
}

fn partial(p: &Local, k: usize) -> Local {
    let mut out = Local::new();
    for (e, c) in p.iter().filter(|(e, _)| e[k] > 0) {
        let mut f = e.clone();
        f[k] -= 1;
        put(&mut out, f, c.scale(&Rat::from(e[k])));
    }
    out
}

/// 多項式を、点 `at` からのずれの式にする
pub(super) fn moved(f: &MPoly, at: &[Cx]) -> Local {
    let mut out: Local = f.t.iter().map(|(e, c)| (e.to_vec(), Cx::rational(c.clone()))).collect_tree();
    for (k, a) in at.iter().enumerate().filter(|(_, a)| !a.is_zero()) {
        let mut next = Local::new();
        for (e, c) in &out {
            // (a + x)^m の項を、x の高い次数から
            let m = e[k];
            let mut now = c.clone();
            for j in (0..=m).rev() {
                let mut key = e.clone();
                key[k] = j;
                put(&mut next, key, now.clone());
                // C(m, j−1) = C(m, j) · j / (m − j + 1)
                now = now.mul(a).scale(&(Rat::from(j) / Rat::from(m - j + 1)));
            }
        }
        out = next;
    }
    out
}

/// 階数が 1 つ足りないときに残る 1 変数の式 $c\,u^{k+1}+\cdots$
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Chain {
    pub k: u32,
    /// c の符号（実数のとき。$k+1$ が偶数のときだけ意味がある）
    pub sign: i32,
}

/// 特異点 1 つの様子
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Germ {
    /// いちばん低い次数
    pub order: u32,
    /// いちばん低い次数の部分
    pub cone: Local,
    /// 2 次の部分の階数と、正・負の数（正・負は実数のときだけ意味がある）
    pub rank: usize,
    pub signs: (usize, usize),
    /// 対角の形の係数の近似（消える輪の大きさに使う）
    pub squares: Vec<f64>,
    pub chain: Option<Chain>,
}

/// 2 次の形式の、対角の形と、新しい座標の向き（列）。0 の対角は後ろに集まる
fn diagonal(mut h: Vec<Vec<Cx>>) -> Option<(Vec<Cx>, Vec<Vec<Cx>>)> {
    let n = h.len();
    let mut p: Vec<Vec<Cx>> = (0..n).map(|i| (0..n).map(|j| if i == j { Cx::one() } else { Cx::zero() }).collect()).collect();
    // 列 j に列 i の q 倍を足す（行も同じ）
    let mix = |h: &mut Vec<Vec<Cx>>, p: &mut Vec<Vec<Cx>>, j: usize, i: usize, q: &Cx| {
        for r in 0..n {
            h[r][j] = h[r][j].add(&h[r][i].mul(q));
            p[r][j] = p[r][j].add(&p[r][i].mul(q));
        }
        for c in 0..n {
            h[j][c] = h[j][c].add(&h[i][c].clone().mul(q));
        }
    };
    let mut rank = 0;
    while rank < n {
        let s = rank;
        if let Some(i) = (s..n).find(|&i| !h[i][i].is_zero()) {
            if i != s {
                h.swap(i, s);
                h.iter_mut().chain(p.iter_mut()).for_each(|r| r.swap(i, s));
            }
        } else if let Some((i, j)) = (s..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).find(|&(i, j)| !h[i][j].is_zero()) {
            // 対角がすべて 0 なら、2 つの向きの和の上の値は 2h_ij
            mix(&mut h, &mut p, i, j, &Cx::one());
            continue;
        } else {
            break;
        }
        let inv = h[s][s].inverse()?;
        for j in s + 1..n {
            let q = h[s][j].mul(&inv).neg();
            if !q.is_zero() {
                mix(&mut h, &mut p, j, s, &q);
            }
        }
        rank += 1;
    }
    Some(((0..n).map(|i| h[i][i].clone()).collect(), p))
}

/// 点のまわりの様子。`f` は点からのずれの式で、`isolated` は特異点が孤立していると分かっているか。`None` は計算が長い・点が特異点でない
pub(super) fn germ(f: &Local, n: usize, isolated: bool) -> Option<Germ> {
    let order = f.keys().map(|e| degree(e)).min().filter(|m| *m >= 2)?;
    let cone: Local = f.iter().filter(|(e, _)| degree(e) == order).map(|(e, c)| (e.clone(), c.clone())).collect_tree();
    let half = Rat::ONE / Rat::from(2);
    let h: Vec<Vec<Cx>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let mut e = vec![0; n];
                    e[i] += 1;
                    e[j] += 1;
                    f.get(&e).map_or(Cx::zero(), |c| if i == j { c.clone() } else { c.scale(&half) })
                })
                .collect()
        })
        .collect();
    let (d, p) = diagonal(h)?;
    let rank = d.iter().filter(|c| !c.is_zero()).count();
    let signs = (d.iter().filter(|c| c.sign() > 0).count(), d.iter().filter(|c| c.sign() < 0).count());
    let squares = d.iter().map(|c| c.approx().0).collect();
    let chain = if rank == n {
        Some(Chain { k: 1, sign: 0 })
    } else if rank + 1 == n && isolated {
        let top = f.keys().map(|e| degree(e)).max().unwrap_or(2);
        // 孤立した特異点の重なりは (次数 − 1)^n までなので、そこまでに 0 でない項が必ず出る
        let bound = top.saturating_sub(1).checked_pow(n as u32)?.saturating_add(1);
        let mut most = 4.min(bound.max(3));
        loop {
            if let Some(c) = residual(f, &d, &p, n, most)? {
                break Some(c);
            }
            if most >= bound {
                break None;
            }
            most = most.saturating_mul(2).min(bound);
        }
    } else {
        None
    };
    Some(Germ { order, cone, rank, signs, squares, chain })
}

/// 分裂の補題の、残りの 1 変数の式のいちばん低い次数（`most` 次までに無ければ `Some(None)`）
fn residual(f: &Local, d: &[Cx], p: &[Vec<Cx>], n: usize, most: u32) -> Option<Option<Chain>> {
    let unit = |k: usize| {
        let mut e = vec![0; n];
        e[k] = 1;
        e
    };
    let turned = |i: usize| -> Local { (0..n).filter(|j| !p[i][*j].is_zero()).map(|j| (unit(j), p[i][j].clone())).collect_tree() };
    let g = composed(f, &(0..n).map(turned).collect::<Vec<_>>(), n, most);
    let slopes: Vec<Local> = (0..n - 1).map(|k| partial(&g, k)).collect();
    let u = Local::from([(vec![1], Cx::one())]);
    let mut along: Vec<Local> = vec![Local::new(); n - 1];
    for _ in 0..=most {
        crate::exact::spend(1);
        let mut into = along.clone();
        into.push(u.clone());
        let mut still = true;
        for k in 0..n - 1 {
            let step = d[k].scale(&Rat::from(2)).inverse()?.neg();
            for (e, c) in composed(&slopes[k], &into, 1, most) {
                still = false;
                put(&mut along[k], e, c.mul(&step));
            }
        }
        if still {
            break;
        }
    }
    along.push(u);
    let left = composed(&g, &along, 1, most);
    Some(left.iter().next().map(|(e, c)| Chain { k: e[0] - 1, sign: c.sign() }))
}

/// 2 変数の接錐の、違う接線の数（全部, 実の数）。係数が有理数でなければ None
pub(super) fn directions(cone: &Local, order: u32, budget: &Budget) -> Option<(usize, usize)> {
    let mut c = vec![Rat::ZERO; order as usize + 1];
    for (e, v) in cone {
        c[e[1] as usize] = v.as_rational()?;
    }
    // y = t x の向きと、x = 0 の向き
    let upright = usize::from(c[order as usize].is_zero());
    let p = Poly::new(c);
    let free: i64 = poly::squarefree(&p).iter().map(|(q, _)| q.deg()).sum();
    let real = if p.deg() < 1 { 0 } else { crate::exact::roots::isolate(&p, budget).ok()?.len() };
    Some((free.max(0) as usize + upright, real + upright))
}
