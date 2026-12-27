//! 右辺が 1 次式の確率微分方程式 $dX_t=(aX_t+b)\,dt+\sum_m(c_mX_t+d_m)\,dW^m_t$（$a,b,c_m,d_m$ は時刻に依らない）の、標本でない平均・分散・共分散。
//!
//! - 平均は $m'=am+b$ の解: $m(t)=\bigl(x_0+\frac ba\bigr)e^{at}-\frac ba$（$a=0$ なら $x_0+bt$）
//! - 分散は、2 乗の平均 $M$ の方程式 $M'=(2a+\sum c^2)M+2(b+\sum cd)m+\sum d^2$（伊藤の公式で $X^2$ を開いて平均を取る）から
//! - $\operatorname{Cov}(X_s,X_t)=e^{a|t-s|}\operatorname{Var}(X_{\min(s,t)})$（$s$ より後の増えは、$X_s$ と無関係）
//! - $c=0$（揺れの大きさが値に依らない）なら、決まった初めの値から $X_t$ は正規分布。$b=d=0$ なら $\ln X_t$ が正規分布
//!
//! 時刻は式のままでよいので、$E[X_t]=e^{-2t}$ の等式も曲線も同じ式から出る。連立・時刻で変わる係数は、今までどおり標本から

use super::*;
use crate::diff::{div, sub};

/// 1 次式の方程式で決まる過程
#[derive(Debug, Clone, PartialEq)]
pub(in crate::views) struct Affine {
    /// 初めの時刻と値（標本の番号の式のことがある）
    pub from: f64,
    pub start: Expr,
    /// 初めの値の平均と分散
    middle: (Expr, Expr),
    a: Expr,
    b: Expr,
    /// ブラウン運動の名前と、係数 c・d
    noise: Vec<(String, Expr, Expr)>,
    /// a・b・Σc²・Σcd・Σd² の値
    now: [f64; 5],
}

/// 過程 `k` 番目が、自分だけの 1 次式の方程式で決まるなら
pub(super) fn of(s: &System, k: usize, params: &Params) -> Option<Affine> {
    if !s.integrals.is_empty() || s.noises.iter().any(|w| w.0 == s.states[k]) {
        return None;
    }
    let own = state_letter(&s.states[k]);
    // 係数と切片: 1 次式でなければ None
    let line = |e: &Expr| -> Option<(Expr, Expr, f64, f64)> {
        let slope = if e.uses_var(&own) { diff(e, &own).ok()? } else { num(0.0) };
        let rest = e.substitute(&|v| (v == own).then(|| num(0.0)));
        if [&slope, &rest].iter().any(|e| uses_state(e) || e.uses_var("t")) {
            return None;
        }
        let (p, q) = (random::constant(&slope, params)?, random::constant(&rest, params)?);
        // 傾きだけでは、⌊x⌋ のような段を見分けられない
        for x in [-2.75, 0.375, 5.25] {
            let v = random::constant(&e.substitute(&|v| (v == own).then(|| num(x))), params)?;
            if (v - (p * x + q)).abs() > 1e-12 * (1.0 + v.abs() + (p * x).abs() + q.abs()) {
                return None;
            }
        }
        let tidy = |e: Expr, v: f64| if v == 0.0 { num(0.0) } else { e };
        Some((tidy(slope, p), tidy(rest, q), p, q))
    };
    let (a, b, na, nb) = line(&s.drift[k])?;
    let mut noise = Vec::new();
    let mut now = [na, nb, 0.0, 0.0, 0.0];
    for (w, e) in s.noises.iter().zip(&s.spread[k]) {
        let (c, d, nc, nd) = line(e)?;
        if nc == 0.0 && nd == 0.0 {
            continue;
        }
        now[2] += nc * nc;
        now[3] += nc * nd;
        now[4] += nd * nd;
        noise.push((w.0.clone(), c, d));
    }
    let start = s.starts[k].clone();
    let middle = if random::random(&start) {
        (num(random::mean_of(&start, false, params)?), num(random::mean_of(&start, true, params)?))
    } else {
        random::constant(&start, params)?;
        (start.clone(), num(0.0))
    };
    Some(Affine { from: s.from as f64, start, middle, a, b, noise, now })
}

fn exp(e: Expr) -> Expr {
    Expr::Call(Func::Exp, vec![e])
}

fn square(e: &Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(num(2.0)))
}

impl Affine {
    /// 初めの値が乱数か
    pub fn loose(&self) -> bool {
        random::random(&self.start)
    }

    /// 使うブラウン運動
    pub fn noises(&self) -> impl Iterator<Item = &String> {
        self.noise.iter().map(|n| &n.0)
    }

    /// 揺れの大きさが値に依らない（初めの値が決まっていれば、いつも正規分布）
    pub fn even(&self) -> bool {
        self.now[2] == 0.0
    }

    /// 初めからの長さ
    fn since(&self, t: &Expr) -> Expr {
        sub(t.clone(), num(self.from))
    }

    pub fn mean(&self, t: &Expr) -> Expr {
        let ([a, b, ..], u, x) = (self.now, self.since(t), self.middle.0.clone());
        match (a == 0.0, b == 0.0) {
            (true, true) => x,
            (true, false) => add(x, mul(self.b.clone(), u)),
            (false, true) => mul(x, exp(mul(self.a.clone(), u))),
            (false, false) => {
                let level = div(self.b.clone(), self.a.clone());
                sub(mul(add(x, level.clone()), exp(mul(self.a.clone(), u))), level)
            }
        }
    }

    pub fn var(&self, t: &Expr) -> Expr {
        let [a, b, cc, cd, dd] = self.now;
        let u = self.since(t);
        let total = |f: &dyn Fn(&Expr, &Expr) -> Expr| self.noise.iter().fold(num(0.0), |s, (_, c, d)| add(s, f(c, d)));
        let twice = mul(num(2.0), self.a.clone());
        let spread = total(&|_, d| square(d));
        // ∫₀ᵘ e^{λ(u−s)} e^{μs} ds（λ と μ の値つき）
        let swept = |(l, lv): (&Expr, f64), (m, mv): (&Expr, f64)| {
            if lv == mv {
                return mul(u.clone(), exp(mul(l.clone(), u.clone())));
            }
            let part = |r: &Expr, v: f64| if v == 0.0 { num(1.0) } else { exp(mul(r.clone(), u.clone())) };
            div(sub(part(l, lv), part(m, mv)), sub(l.clone(), m.clone()))
        };
        let zero = (&num(0.0), 0.0);
        if cc == 0.0 {
            let grown = if a == 0.0 { u.clone() } else { swept((&twice, 2.0 * a), zero) };
            let first = if self.loose() { mul(self.middle.1.clone(), exp(mul(twice.clone(), u.clone()))) } else { num(0.0) };
            return if dd == 0.0 { first } else { add(first, mul(spread, grown)) };
        }
        // 2 乗の平均
        let rate = add(twice, total(&|c, _| square(c)));
        let rate_now = 2.0 * a + cc;
        let pull = mul(num(2.0), add(self.b.clone(), total(&|c, d| mul(c.clone(), d.clone()))));
        let pull_now = 2.0 * (b + cd);
        let x = self.middle.0.clone();
        let begin = if self.loose() { add(self.middle.1.clone(), square(&x)) } else { square(&x) };
        let grown = |r: &Expr, v: f64| if v == 0.0 { num(1.0) } else { exp(mul(r.clone(), u.clone())) };
        let mut whole = mul(begin, grown(&rate, rate_now));
        let steady = |rate: &Expr| if rate_now == 0.0 { u.clone() } else { swept((rate, rate_now), zero) };
        if dd != 0.0 {
            whole = add(whole, mul(spread, steady(&rate)));
        }
        if pull_now != 0.0 {
            // m(s) = A e^{as} + B か x₀ + bs
            let (high, level) = if b == 0.0 { (x.clone(), None) } else if a != 0.0 {
                let l = div(self.b.clone(), self.a.clone());
                (add(x.clone(), l.clone()), Some(neg(l)))
            } else {
                (x.clone(), None)
            };
            whole = add(whole, mul(mul(pull.clone(), high), swept((&rate, rate_now), (&self.a, a))));
            if let Some(l) = level {
                whole = add(whole, mul(mul(pull.clone(), l), steady(&rate)));
            }
            if a == 0.0 && b != 0.0 {
                // ∫₀ᵘ e^{λ(u−s)} s ds = (e^{λu} − 1 − λu)/λ²（λ = Σc² > 0）
                let ramp = div(sub(sub(exp(mul(rate.clone(), u.clone())), num(1.0)), mul(rate.clone(), u.clone())), square(&rate));
                whole = add(whole, mul(mul(pull, self.b.clone()), ramp));
            }
        }
        sub(whole, square(&self.mean(t)))
    }

    /// 時刻 s と t の値の共分散
    pub fn cov(&self, s: &Expr, t: &Expr) -> Expr {
        if s == t {
            return self.var(t);
        }
        let first = self.var(&Expr::Call(Func::Min, vec![s.clone(), t.clone()]));
        if self.now[0] == 0.0 {
            return first;
        }
        mul(exp(mul(self.a.clone(), Expr::Call(Func::Abs, vec![sub(t.clone(), s.clone())]))), first)
    }

    /// 値 `x` から長さ `gap` だけ進んだ値。`draw` は、決めた分散の、独立な正規分布 1 つ。1 つの式で書けない形なら `None`
    pub fn step(&self, x: Expr, gap: f64, draw: &dyn Fn(f64) -> Expr) -> Option<Expr> {
        let [a, b, cc, _, dd] = self.now;
        if self.even() {
            let grown = |r: f64| if r == 0.0 { gap } else { (r * gap).exp_m1() / r };
            let on = add(mul(num((a * gap).exp()), x), num(b * grown(a)));
            return Some(if dd == 0.0 { on } else { add(on, draw(dd * grown(2.0 * a))) });
        }
        (b == 0.0 && dd == 0.0).then(|| mul(x, exp(add(num((a - 0.5 * cc) * gap), draw(cc * gap)))))
    }
}

/// 節が 1 次式の方程式で決まる過程の値なら、同じ過程かを見る鍵・方程式・時刻
pub(in crate::views) fn affine_of(e: &Expr) -> Option<((u64, usize), Rc<Affine>, &Expr)> {
    let Expr::Call(Func::RandAt, a) = e else { return None };
    let (Expr::Num(kind), Expr::Num(id), Expr::Num(column)) = (&a[0], &a[1], &a[2]) else { return None };
    if *kind as usize != PATH {
        return None;
    }
    match random::table(*id as u64).as_deref() {
        Some(Table::Paths(p)) => p.affine.get(*column as usize)?.clone().map(|f| ((*id as u64, *column as usize), f, &a[5])),
        _ => None,
    }
}
