//! 座標の一覧の中の値: 座標・決めていない関数・三角関数と指数関数・計量の成分。

use super::chart::{has, ticks, Chart};
use super::eval::{no, Env, Machine, Val, R};
use super::jet::{add, inv, mul, sub, whole, Jet, P};
use super::read::Node;

/// 平方根の中が平方数にならない値（別の値でやり直す）
pub(super) const AGAIN: &str = "again";

/// 角の整数倍と和を探すときの、倍数の上限
const TIMES: i64 = 4;

/// 覚えている角・指数: 中身と、値（sin と cos、か e^u）
#[derive(Default)]
pub(super) struct Known {
    angles: Vec<(Jet, Jet, Jet)>,
    powers: Vec<(Jet, Jet)>,
}

impl Machine<'_> {
    fn chart(&self) -> Option<&Chart> {
        self.set.chart.as_ref()
    }

    /// 座標の一覧での、番号の付いていない名前（この一覧の名前でなければ None）
    pub(super) fn on_chart(&mut self, name: &str) -> R<Option<Val>> {
        let Some(chart) = self.chart().cloned() else { return Ok(None) };
        let one = |j: Jet| Val { up: Vec::new(), c: vec![j], row: false };
        if let Some(k) = name.strip_prefix('∆').and_then(|n| chart.names.iter().position(|m| m == n)) {
            return Ok(Some(one(Jet::number(&self.s, self.ticks.get(k).copied().unwrap_or(0)))));
        }
        if let Some(k) = chart.names.iter().position(|m| m == name) {
            if self.places.is_empty() {
                // 平方数を「正」とみる: r と、sin θ は正
                self.places = chart.names.iter().map(|n| {
                    let v = self.values.next();
                    if matches!(n.as_str(), "r" | "rho") { positive(v) } else { v }
                }).collect();
            }
            return Ok(Some(one(Jet::coordinate(&self.s, k, self.places[k]))));
        }
        let plain = name.trim_end_matches('\'');
        let primes = name.len() - plain.len();
        let mut v = if let Some(c) = chart.fields.get(plain) {
            let mut out = Vec::new();
            for n in c {
                let v = self.val(n, &Env::new(), &Vec::new())?;
                if !v.up.is_empty() {
                    return no("成分でない式");
                }
                out.extend(v.c);
            }
            Val { up: if c.len() == 1 { Vec::new() } else { vec![true] }, c: out, row: false }
        } else if let Some(at) = chart.free.get(plain) {
            let key = (plain.to_string(), 0, Vec::new());
            if !self.names.contains_key(&key) {
                let mut j = Jet::random(&self.s, &mut self.values);
                for (k, e) in self.s.exps.iter().enumerate() {
                    if e.iter().enumerate().any(|(v, d)| *d > 0 && !at.contains(&v)) {
                        j.c[k] = 0;
                    }
                }
                self.names.insert(key.clone(), one(j));
            }
            self.names[&key].clone()
        } else if name == "K" && chart.names.len() == 2 && !has(&self.set.given, "K") {
            let j = self.scalar_curvature(&Vec::new())?;
            one(j.scaled(inv(2).unwrap_or(0)))
        } else {
            return Ok(None);
        };
        if primes > 0 {
            let at = self.depends(plain).ok_or("プライムの付く関数の変数")?;
            for _ in 0..primes {
                v = Val { c: v.c.iter().map(|j| j.diff(at, &self.s)).collect::<R<_>>()?, ..v };
            }
        }
        Ok(Some(v))
    }

    /// 1 変数の関数の、変数の番号
    fn depends(&self, name: &str) -> Option<usize> {
        let c = self.chart()?;
        if let [one] = c.free.get(name)?[..] { Some(one) } else { None }
    }

    /// 座標の番号だけの下付き `f_(rr)` が、偏導関数か
    pub(super) fn is_partial(&self, name: &str) -> bool {
        self.chart().is_some_and(|c| c.free.contains_key(name) || c.fields.get(name).is_some_and(|f| f.len() == 1))
    }

    /// 引数が座標そのものの `A(r)` なら、その関数の値
    pub(super) fn called(&mut self, name: &str, args: &[Node]) -> R<Option<Val>> {
        let Some(c) = self.chart() else { return Ok(None) };
        let plain = name.trim_end_matches('\'');
        if !self.is_partial(plain) && !c.fields.contains_key(plain) {
            return Ok(None);
        }
        let at: Option<Vec<usize>> = args.iter().map(|x| if let Node::Sym(n, s) = x { c.names.iter().position(|m| m == n).filter(|_| s.is_empty()) } else { None }).collect();
        match at {
            Some(a) if c.free.get(plain).is_none_or(|b| *b == a) => self.on_chart(name),
            _ => Ok(None),
        }
    }

    /// 計量の成分
    pub(super) fn measured(&mut self) -> R<Option<Vec<Jet>>> {
        let Some(chart) = self.chart().cloned() else { return Ok(None) };
        let n = chart.names.len();
        let mut g = vec![Jet::zero(&self.s); n * n];
        if let Some(q) = &chart.square {
            let s = self.s.clone();
            let mut at = |i: usize, j: usize| -> R<Jet> {
                self.ticks = ticks(n, i, j);
                self.memo.clear();
                let v = self.val(q, &Env::new(), &Vec::new());
                self.memo.clear();
                let v = v?;
                if v.up.is_empty() { Ok(v.c[0].clone()) } else { no("計量") }
            };
            let diagonal: Vec<Jet> = (0..n).map(|i| at(i, i)).collect::<R<_>>()?;
            let half = inv(2).unwrap_or(0);
            for i in 0..n {
                for j in 0..i {
                    let both = at(i, j)?;
                    g[i * n + j] = both.plus(&diagonal[i].plus(&diagonal[j], &s).scaled(P - 1), &s).scaled(half);
                    g[j * n + i] = g[i * n + j].clone();
                }
            }
            diagonal.into_iter().enumerate().for_each(|(i, d)| g[i * n + i] = d);
        } else {
            for (i, j, x) in &chart.cells {
                let v = self.val(x, &Env::new(), &Vec::new())?;
                if !v.up.is_empty() {
                    return no("計量");
                }
                g[i * n + j] = v.c[0].clone();
                g[j * n + i] = v.c[0].clone();
            }
        }
        Ok(Some(g))
    }

    /// 中身 `u` を、覚えている中身の整数倍の和で書く係数
    fn relation(&self, u: &Jet, known: &[Jet]) -> R<Option<Vec<i64>>> {
        let n = known.len().min(3);
        let same = |a: &Jet, b: &Jet| {
            let k = self.s.upto[a.ord.min(b.ord)];
            a.c[..k] == b.c[..k]
        };
        let size = (2 * TIMES + 1) as usize;
        for pick in super::eval::all(size, n) {
            let k: Vec<i64> = pick.iter().map(|p| *p as i64 - TIMES).collect();
            let sum = k.iter().zip(known).fold(Jet::zero(&self.s), |t, (k, v)| t.plus(&v.scaled(whole(*k)), &self.s));
            if same(&sum, u) {
                return Ok(Some(k));
            }
        }
        // 2u・3u を覚えている: 半分の角は決められない
        for k in 2..=TIMES {
            if known.iter().any(|v| same(&u.scaled(whole(k)), v) || same(&u.scaled(whole(-k)), v)) {
                return no("半分の角");
            }
        }
        Ok(None)
    }

    /// 級数 $\sum_kc_kh^k$
    fn series(&self, h: &Jet, c: impl Fn(usize) -> u64) -> R<Jet> {
        let (mut out, mut p, mut f) = (Jet::number(&self.s, c(0)), Jet::number(&self.s, 1), 1u64);
        for k in 1..=self.s.order {
            p = p.times(h, &self.s)?;
            f = mul(f, k as u64);
            out = out.plus(&p.scaled(mul(c(k), inv(f).unwrap_or(0))), &self.s);
        }
        out.ord = h.ord;
        Ok(out)
    }

    fn wave(&mut self, u: &Jet) -> R<(Jet, Jet)> {
        let known: Vec<Jet> = self.known.angles.iter().map(|a| a.0.clone()).collect();
        if let Some(k) = self.relation(u, &known)? {
            // (cos + i sin) の積
            let (mut s, mut c) = (Jet::zero(&self.s), Jet::number(&self.s, 1));
            for (k, a) in k.iter().zip(&self.known.angles) {
                let sign = if *k < 0 { a.1.scaled(P - 1) } else { a.1.clone() };
                for _ in 0..k.unsigned_abs() {
                    let next = s.times(&a.2, &self.s)?.plus(&c.times(&sign, &self.s)?, &self.s);
                    c = c.times(&a.2, &self.s)?.plus(&s.times(&sign, &self.s)?.scaled(P - 1), &self.s);
                    s = next;
                }
            }
            return Ok((s, c));
        }
        let t = self.values.next();
        let under = inv(add(1, mul(t, t))).ok_or("角")?;
        let (s0, c0) = (positive(mul(add(t, t), under)), mul(sub(1, mul(t, t)), under));
        let mut h = u.clone();
        h.c[0] = 0;
        // sin の k 階導関数は sin, cos, −sin, −cos の順
        let turn = |k: usize| match k % 4 {
            0 => s0,
            1 => c0,
            2 => sub(0, s0),
            _ => sub(0, c0),
        };
        let (s, c) = (self.series(&h, turn)?, self.series(&h, |k| turn(k + 1))?);
        self.known.angles.push((u.clone(), s.clone(), c.clone()));
        Ok((s, c))
    }

    fn power_of_e(&mut self, u: &Jet) -> R<Jet> {
        let known: Vec<Jet> = self.known.powers.iter().map(|a| a.0.clone()).collect();
        if let Some(k) = self.relation(u, &known)? {
            let mut out = Jet::number(&self.s, 1);
            for (k, a) in k.iter().zip(&self.known.powers) {
                let by = if *k < 0 { a.1.inverse(&self.s)? } else { a.1.clone() };
                for _ in 0..k.unsigned_abs() {
                    out = out.times(&by, &self.s)?;
                }
            }
            return Ok(out);
        }
        let e0 = self.values.next();
        let mut h = u.clone();
        h.c[0] = 0;
        let out = self.series(&h, |_| e0)?;
        self.known.powers.push((u.clone(), out.clone()));
        Ok(out)
    }

    /// 平方根: $\sqrt{a(1+h)}=\sqrt a\sum\binom{1/2}kh^k$。$a$ が平方数でない値なら、やり直す
    ///
    /// 平方数だけを「正」とみると、正の数の積は正で、$\sqrt{ab}=\sqrt a\sqrt b$ がそのまま成り立つ
    pub(super) fn square_root(&self, u: &Jet) -> R<Jet> {
        self.rooted.set(true);
        let a = u.value();
        if u.loose || a == 0 {
            return no("平方根の中");
        }
        let r = root(a);
        if mul(r, r) != a {
            return no(AGAIN);
        }
        let mut h = u.scaled(inv(a).unwrap_or(0));
        h.c[0] = 0;
        let half = inv(2).unwrap_or(0);
        // k! \binom{1/2}k = (1/2)(1/2−1)…(1/2−k+1)
        let falling = |k: usize| (0..k).fold(1, |t, j| mul(t, sub(half, j as u64)));
        Ok(self.series(&h, falling)?.scaled(r))
    }

    /// 絶対値（平方数を正とみる）
    pub(super) fn size(&self, u: &Jet) -> Jet {
        self.rooted.set(true);
        if positive(u.value()) == u.value() { u.clone() } else { u.scaled(P - 1) }
    }

    /// 三角関数・指数関数の値
    pub(super) fn function(&mut self, name: &str, u: &Jet) -> R<Jet> {
        if u.loose {
            return no("対数の中身");
        }
        let s = self.s.clone();
        match name {
            "sin" => Ok(self.wave(u)?.0),
            "cos" => Ok(self.wave(u)?.1),
            "tan" | "cot" | "sec" | "csc" => {
                let (a, b) = self.wave(u)?;
                match name {
                    "tan" => a.times(&b.inverse(&s)?, &s),
                    "cot" => b.times(&a.inverse(&s)?, &s),
                    "sec" => b.inverse(&s),
                    _ => a.inverse(&s),
                }
            }
            "exp" => self.power_of_e(u),
            "sinh" | "cosh" | "tanh" | "coth" => {
                let e = self.power_of_e(u)?;
                let f = e.inverse(&s)?;
                let half = inv(2).unwrap_or(0);
                let (a, b) = (e.plus(&f.scaled(P - 1), &s).scaled(half), e.plus(&f, &s).scaled(half));
                match name {
                    "sinh" => Ok(a),
                    "cosh" => Ok(b),
                    "tanh" => a.times(&b.inverse(&s)?, &s),
                    _ => b.times(&a.inverse(&s)?, &s),
                }
            }
            _ => no("関数"),
        }
    }
}

/// $a^{(p+1)/4}$（$p\equiv3\pmod4$ なので、平方数の平方根。積を積に写す）
fn root(a: u64) -> u64 {
    let (mut out, mut base, mut e) = (1, a, (P + 1) / 4);
    while e > 0 {
        if e & 1 == 1 {
            out = mul(out, base);
        }
        base = mul(base, base);
        e >>= 1;
    }
    out
}

/// $\pm a$ のうち平方数のほう（$-1$ は平方数でないので、ちょうど 1 つ）
fn positive(a: u64) -> u64 {
    let r = root(a);
    if mul(r, r) == a { a } else { sub(0, a) }
}
