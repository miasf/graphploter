//! 素数を法とする数と、多変数の打ち切りテイラー展開（ジェット）。
//!
//! 決めていない関数の値と偏導関数は互いに関係の無い文字なので、それぞれに大きな素数 $p=2^{61}-1$ を法とする、関係の無い値を入れる。
//! 両辺は、その文字の有理式。恒等的に等しくない 2 つの式が、選んだ値で偶然に等しくなる割合は、次数を $p$ で割った数（$10^{-15}$ 以下）で、
//! 値を 2 組使う。丸めの誤差は無い

use std::rc::Rc;

pub(super) const P: u64 = (1 << 61) - 1;

pub(super) fn add(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= P { s - P } else { s }
}

pub(super) fn sub(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + P - b }
}

pub(super) fn mul(a: u64, b: u64) -> u64 {
    let t = u128::from(a) * u128::from(b);
    add((t & u128::from(P)) as u64, (t >> 61) as u64)
}

pub(super) fn inv(a: u64) -> Option<u64> {
    let (mut out, mut base, mut e) = (1, a, P - 2);
    while e > 0 {
        if e & 1 == 1 {
            out = mul(out, base);
        }
        base = mul(base, base);
        e >>= 1;
    }
    (a != 0).then_some(out)
}

pub(super) fn whole(n: i64) -> u64 {
    let r = n.unsigned_abs() % P;
    if n < 0 { sub(0, r) } else { r }
}

/// 決まった種から作る、関係の無い値の並び（いつも同じ答えになる）
pub(super) struct Values(pub u64);

impl Values {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % P
    }
}

/// 変数 `n` 個・次数 `order` までの単項式の並び
pub(super) struct Space {
    pub order: usize,
    pub exps: Vec<Vec<usize>>,
    /// 次数 k 以下の単項式の数
    pub upto: Vec<usize>,
    /// 積の表 (i, j, k): 単項式 i と j の積が k。k の次数の順
    times: Vec<(u32, u32, u32)>,
    /// 次数 k 以下の組の数
    times_upto: Vec<usize>,
    /// 変数 v を 1 つ掛けた単項式
    up: Vec<Vec<usize>>,
}

impl Space {
    pub(super) fn new(n: usize, order: usize) -> Rc<Space> {
        let mut exps: Vec<Vec<usize>> = Vec::new();
        let mut upto = Vec::new();
        for d in 0..=order {
            let mut now = Vec::new();
            fill(n, d, &mut vec![0; n], 0, &mut now);
            exps.extend(now);
            upto.push(exps.len());
        }
        let at: std::collections::HashMap<Vec<usize>, usize> = exps.iter().cloned().zip(0..).collect();
        let deg = |e: &Vec<usize>| e.iter().sum::<usize>();
        let mut times = Vec::new();
        for (i, a) in exps.iter().enumerate() {
            for (j, b) in exps.iter().enumerate() {
                if let Some(k) = at.get(&a.iter().zip(b).map(|(x, y)| x + y).collect::<Vec<_>>()) {
                    times.push((i as u32, j as u32, *k as u32));
                }
            }
        }
        times.sort_by_key(|t| deg(&exps[t.2 as usize]));
        let times_upto = (0..=order).map(|d| times.iter().filter(|t| deg(&exps[t.2 as usize]) <= d).count()).collect();
        let up = (0..n).map(|v| exps.iter().map(|e| {
            let mut e = e.clone();
            e[v] += 1;
            at.get(&e).copied().unwrap_or(usize::MAX)
        }).collect()).collect();
        Rc::new(Space { order, exps, upto, times, times_upto, up })
    }
}

fn fill(n: usize, d: usize, now: &mut Vec<usize>, v: usize, out: &mut Vec<Vec<usize>>) {
    if v + 1 == n {
        now[v] = d;
        out.push(now.clone());
        return;
    }
    for k in (0..=d).rev() {
        now[v] = k;
        fill(n, d - k, now, v + 1, out);
    }
}

/// 点のまわりの展開。`ord` 次まで正しい
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Jet {
    pub c: Vec<u64>,
    pub ord: usize,
    /// 足す定数の決まらない値（対数）
    pub loose: bool,
}

/// 展開の次数が足りない（高い次数でやり直す）
pub(super) const DEEPER: &str = "deeper";

impl Jet {
    pub(super) fn number(s: &Space, v: u64) -> Jet {
        let mut c = vec![0; s.exps.len()];
        c[0] = v;
        Jet { c, ord: s.order, loose: false }
    }

    pub(super) fn zero(s: &Space) -> Jet {
        Jet::number(s, 0)
    }

    pub(super) fn random(s: &Space, v: &mut Values) -> Jet {
        Jet { c: (0..s.exps.len()).map(|_| v.next()).collect(), ord: s.order, loose: false }
    }

    /// 座標 $x^v$（値は `at`）
    pub(super) fn coordinate(s: &Space, v: usize, at: u64) -> Jet {
        let mut j = Jet::number(s, at);
        if s.order > 0 {
            j.c[s.up[v][0]] = 1;
        }
        j
    }

    pub(super) fn value(&self) -> u64 {
        self.c[0]
    }

    fn constant(&self) -> bool {
        self.c[1..].iter().all(|x| *x == 0)
    }

    pub(super) fn plus(&self, o: &Jet, s: &Space) -> Jet {
        let ord = self.ord.min(o.ord);
        let n = s.upto[ord];
        let mut c = vec![0; self.c.len()];
        (0..n).for_each(|k| c[k] = add(self.c[k], o.c[k]));
        Jet { c, ord, loose: self.loose || o.loose }
    }

    pub(super) fn scaled(&self, by: u64) -> Jet {
        Jet { c: self.c.iter().map(|x| mul(*x, by)).collect(), ord: self.ord, loose: self.loose }
    }

    pub(super) fn times(&self, o: &Jet, s: &Space) -> Result<Jet, String> {
        if o.constant() && o.ord >= self.ord {
            return Ok(self.scaled(o.c[0]));
        }
        if self.constant() && self.ord >= o.ord {
            return Ok(o.scaled(self.c[0]));
        }
        if self.loose || o.loose {
            return Err("定数の決まらない対数の積".into());
        }
        let ord = self.ord.min(o.ord);
        let mut c = vec![0; self.c.len()];
        for (i, j, k) in &s.times[..s.times_upto[ord]] {
            let (a, b) = (self.c[*i as usize], o.c[*j as usize]);
            if a != 0 && b != 0 {
                c[*k as usize] = add(c[*k as usize], mul(a, b));
            }
        }
        Ok(Jet { c, ord, loose: false })
    }

    /// $1/x$（$x=a(1+h)$ の等比級数）
    pub(super) fn inverse(&self, s: &Space) -> Result<Jet, String> {
        let a = inv(self.c[0]).ok_or("0 で割る形")?;
        if self.loose {
            return Err("定数の決まらない対数の逆数".into());
        }
        let mut h = self.scaled(sub(0, a));
        h.c[0] = 0;
        let (mut out, mut p) = (Jet::number(s, 1), Jet::number(s, 1));
        for _ in 0..self.ord {
            p = p.times(&h, s)?;
            out = out.plus(&p, s);
        }
        out.ord = self.ord;
        Ok(out.scaled(a))
    }

    /// 対数（値は決まらないので、微分したときだけ使える）
    pub(super) fn log(&self, s: &Space) -> Result<Jet, String> {
        let a = inv(self.c[0]).ok_or("0 の対数")?;
        let mut h = self.scaled(a);
        h.c[0] = 0;
        let (mut out, mut p) = (Jet::zero(s), Jet::number(s, 1));
        for k in 1..=self.ord {
            p = p.times(&h, s)?;
            let by = inv(k as u64).unwrap_or(0);
            out = out.plus(&p.scaled(if k % 2 == 1 { by } else { sub(0, by) }), s);
        }
        Ok(Jet { c: out.c, ord: self.ord, loose: true })
    }

    /// 変数 v の偏導関数
    pub(super) fn diff(&self, v: usize, s: &Space) -> Result<Jet, String> {
        let ord = self.ord.checked_sub(1).ok_or(DEEPER)?;
        let mut c = vec![0; self.c.len()];
        for k in 0..s.upto[ord] {
            c[k] = mul(self.c[s.up[v][k]], s.exps[k][v] as u64 + 1);
        }
        Ok(Jet { c, ord, loose: false })
    }

    /// 写像 `f`（成分の展開）との合成: $h(f(x))$
    pub(super) fn after(&self, f: &[Jet], s: &Space) -> Result<Jet, String> {
        let moved: Vec<Jet> = f.iter().map(|j| {
            let mut j = j.clone();
            j.c[0] = 0;
            j
        }).collect();
        let ord = moved.iter().map(|j| j.ord).fold(self.ord, usize::min);
        let mut powers: Vec<Jet> = vec![Jet::number(s, 1)];
        for k in 1..s.upto[ord] {
            let v = s.exps[k].iter().position(|e| *e > 0).unwrap_or(0);
            let mut less = s.exps[k].clone();
            less[v] -= 1;
            let at = s.exps.iter().position(|e| *e == less).unwrap_or(0);
            powers.push(powers[at].times(&moved[v], s)?);
        }
        let mut out = Jet::zero(s);
        for (k, p) in powers.iter().enumerate() {
            out = out.plus(&p.scaled(self.c[k]), s);
        }
        out.ord = ord;
        out.loose = self.loose;
        Ok(out)
    }
}
