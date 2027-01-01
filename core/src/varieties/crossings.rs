//! 三角多項式の曲線 $\gamma(t)$ が同じ点を 2 度通るか。射影 $\pi\circ\gamma$ だけで重なる「見かけの交差」と、元の空間でも重なる「本当の交差」を分ける。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\exists s,t\in[0,2\pi)\,(s\ne t\land\gamma(s)=\gamma(t))$・$\forall s,t\,(\gamma(s)=\gamma(t)\Rightarrow s=t)$・「$\gamma$ は $[0,2\pi)$ で単射」 | 重なる $(s,t)$ の全部から、真偽と例 |
//! | $\pi(\gamma(s))=\pi(\gamma(t))$・$(\pi\circ\gamma)(s)=\dots$ | 同じ。重なる組ごとに、元の点の距離 $\lvert\gamma(s)-\gamma(t)\rvert$ を注に |
//! | 実 4 次元の曲線の集合 $\{\gamma(t)\mid t\in[0,2\pi]\}$ | 座標を 1 つ落とす射影ごとに、重なる組を注に |
//!
//! 成分を $u=e^{it}$ のローラン多項式 $\sum c_nu^n$ にする。
//! 1. 周波数が 1 つだけの成分 $c_0+Au^k+Bu^{-k}$ では、$g(s)=g(t)$ は $k(s-t)\in2\pi\mathbb Z$ か、$\lvert A\rvert=\lvert B\rvert$ のときの $k(s+t)\equiv\arg\frac BA$。
//!    成分ごとにどちらかを選び、差と和の両方が決まれば有限個の組、片方だけなら 1 つの文字で動く組になる
//! 2. 残りの成分は、その組を入れて確かめる（動く組なら、1 つの文字の方程式として解く）
//! 3. 周波数が 1 つだけの成分が無ければ、$g(s)-g(t)$ を $u-v$ で割った連立を、$u=we^{id},v=we^{-id}$ の $\cos d$ と $w$ について解く（[`general`]）
//! 4. どれでも解けなければ、$(s,t)$ の範囲を分け、傾きの上限から「重ならない」部分を除く（[`bounded`]）。全部を除ければ重なりは無い
//!
//! 媒介変数が $\cos2\pi t$ のように $\pi$ の倍数で入る曲線は、$\pi t$ を角に直して読む（[`Stretch`]）。
//!
//! 解けなければ None（今までの道のまま）。標本の点だけで「重ならない」と言わない

use fieldnum::trees::CollectTree as _;
use super::angles::{conj, linear, turn_face, wave, Angle, Range};
use super::field::Poly;
use super::pieces::{Frac, Pc};
use crate::complex_rows::{neat, number, words, Page, Told};
use crate::exact::algebraic::QRad;
use crate::exact::num::Rat;
use crate::exact::term::{add, mul, neg, pow, Atom, Term};
use crate::exact::vanish::vanishes;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Expr;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};
use crate::views::singular::numbers::{self, Cx};
use num_complex::Complex64 as C;

/// $\sum c_nu^n$（次数の順。0 の項は無い）
type Wave = Vec<(i64, Cx)>;

/// 角 `var` の式を、$u=e^{i\,var}$ のローラン多項式に
fn laurent(f: &Frac) -> Option<Wave> {
    let mut low = f.under.t.iter();
    let (Some((e, c)), None) = (low.next(), low.next()) else { return None };
    let inv = c.inverse()?;
    let mut v: Wave = f.top.t.iter().map(|(k, x)| (i64::from(k[0]) - i64::from(e[0]), x.mul(&inv))).filter(|x| !x.1.is_zero()).collect();
    v.sort_by_key(|x| x.0);
    Some(v)
}

fn half(f: &Frac, minus: bool) -> Option<Wave> {
    // (f ± f̄)/2（虚部は i で割る）
    let two = Rat::ONE / Rat::from(2);
    let c = if minus { Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(-two) } } else { Cx::rational(two) };
    let bar = conj(f);
    let sum = f.add(&if minus { bar.neg() } else { bar });
    laurent(&Frac { top: sum.top.scale(&c), under: sum.under })
}

/// 重なる組（$2\pi$ の整数倍を除いて、$s\ne t$）
#[derive(Debug, Clone, PartialEq)]
enum Meets {
    /// 有限個
    Pairs(Vec<(Angle, Angle)>),
    /// 1 つの文字で動く組（$s-t=\varphi$ か $s+t=\varphi$ の、$\varphi$ の値と、差か）。端数の点もあれば一緒に
    Runs(Vec<(bool, Rat)>, Vec<(Angle, Angle)>),
    /// どの組でも（動かない曲線）
    Every,
    /// 幅つきの評価で範囲を分けて探し、厳密に確かめた組（ほかに無いとは言わない）
    Found(Vec<(Angle, Angle)>),
    /// 幅つきの評価で、1 つも無いと確かめた
    Clear,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn turned(q: Rat) -> Angle {
    // [0, 2) に
    let two = Rat::from(2);
    let k = (q.clone() / two.clone()).floor();
    Angle::Turn(q - Rat::from(k) * two)
}

/// $e^{i\pi q}$ の式
fn circle(q: &Rat) -> Term {
    pow(Term::Atom(Atom::E), mul(vec![Term::Num(q.clone()), Term::Atom(Atom::Pi), Term::Atom(Atom::I)]))
}

fn term(c: &Cx) -> Term {
    add(vec![c.re.to_term(), mul(vec![c.im.to_term(), Term::Atom(Atom::I)])])
}

/// $u^n$ の式
fn power(a: &Angle, n: i64) -> Option<Term> {
    match a {
        Angle::Turn(q) => Some(neat(&circle(&(q.clone() * Rat::from(n))))),
        // arccos の角は、数そのもののべき
        Angle::Arc { c, low } => {
            let c = c.to_term();
            let up = pow(add(vec![Term::one(), neg(mul(vec![c.clone(), c.clone()]))]), Term::rat(1, 2));
            Some(pow(add(vec![c, mul(vec![Term::int(if *low { -1 } else { 1 }), up, Term::Atom(Atom::I)])]), Term::int(n)))
        }
    }
}

/// $g(s)-g(t)$ の値
fn gap(g: &Wave, s: &Angle, t: &Angle) -> Option<Term> {
    let v: Vec<Term> = g.iter().filter(|x| x.0 != 0).map(|(n, c)| Some(mul(vec![term(c), add(vec![power(s, *n)?, neg(power(t, *n)?)])]))).collect::<Option<_>>()?;
    Some(neat(&crate::exact::commands::expand(&add(v))))
}

fn ordered(s: Angle, t: Angle) -> (Angle, Angle) {
    if s.value() <= t.value() { (s, t) } else { (t, s) }
}

/// 周波数が 1 つだけの成分なら、その $k>0$ と、和の側の $\arg\frac BA$（無ければ None）。偏角が $\pi$ の有理数倍でなければ外側が None
fn single(g: &Wave) -> Option<Option<(i64, Option<Rat>)>> {
    let own: Vec<&(i64, Cx)> = g.iter().filter(|x| x.0 != 0).collect();
    match own[..] {
        [a] => Some(Some((a.0.abs(), None))),
        [b, a] if a.0 == -b.0 => match Angle::of(&b.1.mul(&a.1.inverse()?)) {
            None => Some(Some((a.0, None))),
            Some(Angle::Turn(q)) => Some(Some((a.0, Some(q)))),
            Some(_) => None,
        },
        _ => Some(None),
    }
}

/// 残りの成分 `rest` を、動く組 $t=\pm s+\varphi$ の上で解く。いつも成り立てば外側だけ Some
fn along(rest: &[&Wave], minus: bool, phi: &Rat) -> Option<Option<Vec<Angle>>> {
    // どの成分にも共通の根なので、公約式にしてから解く
    let mut common: Option<Vec<Cx>> = None;
    for g in rest {
        // t = s − φ（差が φ）か t = φ − s
        let mut c: Vec<(i64, Cx)> = Vec::new();
        let mut put = |n: i64, x: Cx| match c.iter_mut().find(|y| y.0 == n) { Some(y) => y.1 = y.1.add(&x), None => c.push((n, x)) };
        for (n, x) in g.iter().filter(|x| x.0 != 0) {
            put(*n, x.clone());
            let turn = super::angles::unit(&(phi.clone() * Rat::from(if minus { -*n } else { *n })))?;
            put(if minus { *n } else { -*n }, x.mul(&turn).neg());
        }
        c.retain(|x| !x.1.is_zero());
        if c.is_empty() {
            continue;
        }
        let low = c.iter().map(|x| x.0).min()?;
        let high = c.iter().map(|x| x.0).max()?;
        let mut line = vec![Cx::zero(); (high - low) as usize + 1];
        c.into_iter().for_each(|(n, x)| line[(n - low) as usize] = x);
        common = Some(match common { None => line, Some(c) => super::field::shared(&c, &line)? });
    }
    let Some(line) = common else { return Some(None) };
    Some(Some(if line.len() < 2 { Vec::new() } else { numbers::all_roots(&line)?.iter().filter_map(Angle::of).collect() }))
}

/// $2\pi$ の整数倍を除いた、重なる組
fn meets(all: &[Wave]) -> Option<Meets> {
    algebraic(all).or_else(|| bounded(all))
}

/// 小数の成分での $\frac{\gamma(a+d)-\gamma(a-d)}{2i\sin d}=\sum_nc_ne^{ina}\frac{\sin nd}{\sin d}$ の値
fn divided(g: &[(i64, C)], a: f64, d: f64) -> C {
    g.iter().map(|(n, c)| {
        let m = n.unsigned_abs() as i64;
        // sin(md)/sin d = Σ cos((m−1−2k)d)
        let q: f64 = (0..m).map(|k| ((m - 1 - 2 * k) as f64 * d).cos()).sum();
        c * C::from_polar(q * n.signum() as f64, *n as f64 * a)
    }).sum()
}

/// $s=a+d$, $t=a-d$ の範囲（$0\le a<\pi$, $0\le d\le\pi$ で全部の組）を、傾きの上限で除けるまで分ける。
/// 全部を除ければ重なりは無い。残れば、そこから $\pi$ の有理数倍の組を探して、厳密に確かめる
fn bounded(all: &[Wave]) -> Option<Meets> {
    const SMALL: f64 = 2e-3;
    const MOST: usize = 400_000;
    let near: Vec<Vec<(i64, C)>> = all.iter().map(|g| g.iter().filter(|x| x.0 != 0).map(|(n, c)| { let (a, b) = c.approx(); (*n, C::new(a, b)) }).collect::<Vec<_>>()).filter(|g| !g.is_empty()).collect();
    if near.is_empty() || near.iter().flatten().any(|x| x.0.abs() > 40) {
        return None;
    }
    // e^{ina} の係数は |n| 倍まで、sin(nd)/sin d は |n| まで・傾きは n²/2 まで
    let steep: Vec<(f64, f64)> = near.iter().map(|g| g.iter().fold((0.0, 0.0), |s, (n, c)| { let m = n.abs() as f64; (s.0 + c.norm() * m * m, s.1 + 0.5 * c.norm() * m * m) })).collect();
    let pi = std::f64::consts::PI;
    const FIRST: usize = 48;
    let h = 0.5 * pi / FIRST as f64;
    let mut open: Vec<(f64, f64, f64)> = (0..FIRST * FIRST).map(|k| ((2 * (k % FIRST) + 1) as f64 * h, (2 * (k / FIRST) + 1) as f64 * h, h)).collect();
    let (mut left, mut seen) = (Vec::new(), 0);
    while let Some((a, d, h)) = open.pop() {
        seen += 1;
        if seen > MOST {
            return None;
        }
        if near.iter().zip(&steep).any(|(g, (x, y))| divided(g, a, d).norm() > (x + y) * h * (1.0 + 1e-9) + 1e-11 * (1.0 + x)) {
            continue;
        }
        if h < SMALL {
            left.push((a, d));
            if left.len() > 4000 {
                return None;
            }
            continue;
        }
        let q = 0.5 * h;
        open.extend([(a - q, d - q, q), (a - q, d + q, q), (a + q, d - q, q), (a + q, d + q, q)]);
    }
    if left.is_empty() {
        return Some(Meets::Clear);
    }
    // 残った所の近くの、2π/60 と 2π/48・2π/28・2π/44 刻みの角の組（端数の大きい角は探さない）
    let mut found: Vec<(Angle, Angle)> = Vec::new();
    for (a, d) in left {
        for den in [30i64, 24, 14, 22, 36] {
            let round = |x: f64| { let k = (x / pi * den as f64).round(); ((k * pi / den as f64 - x).abs() < 4.0 * SMALL).then(|| Rat::from(k as i64) / Rat::from(den)) };
            let (Some(s), Some(t)) = (round(a + d), round(a - d)) else { continue };
            let p = ordered(turned(s), turned(t));
            if p.0 != p.1 && !found.contains(&p) && all.iter().all(|g| gap(g, &p.0, &p.1).is_some_and(|v| vanishes(&v))) {
                found.push(p);
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    found.sort_by(|a, b| a.0.value().total_cmp(&b.0.value()));
    Some(Meets::Found(found))
}

/// 代数で決める、重なる組の全部
fn algebraic(all: &[Wave]) -> Option<Meets> {
    let moving: Vec<&Wave> = all.iter().filter(|g| g.iter().any(|x| x.0 != 0)).collect();
    if moving.is_empty() {
        return Some(Meets::Every);
    }
    let kinds: Vec<Option<Option<(i64, Option<Rat>)>>> = moving.iter().map(|g| single(g)).collect();
    let (mut plain, mut rest) = (Vec::new(), Vec::new());
    for (g, k) in moving.iter().zip(&kinds) {
        match k { Some(Some(x)) => plain.push((x.clone(), *g)), _ => rest.push(*g) }
    }
    if plain.is_empty() {
        return general(&moving);
    }
    let mut pairs: Vec<(Angle, Angle)> = Vec::new();
    let mut runs: Vec<(bool, Rat)> = Vec::new();
    let mut keep = |s: Angle, t: Angle| -> Option<()> {
        if s == t {
            return Some(());
        }
        let p = ordered(s, t);
        if pairs.contains(&p) {
            return Some(());
        }
        for g in &rest {
            if !vanishes(&gap(g, &p.0, &p.1)?) {
                return Some(());
            }
        }
        pairs.push(p);
        Some(())
    };
    if plain.len() > 16 {
        return None;
    }
    let mut lines: Vec<(bool, Rat)> = Vec::new();
    for choice in 0..1u32 << plain.len() {
        let sums: Vec<&(i64, Option<Rat>)> = plain.iter().enumerate().filter(|(k, _)| choice >> k & 1 == 1).map(|(_, x)| &x.0).collect();
        if sums.iter().any(|x| x.1.is_none()) {
            continue;
        }
        let g = plain.iter().enumerate().filter(|(k, _)| choice >> k & 1 == 0).fold(0, |g, (_, x)| gcd(g, x.0 .0));
        // 差 = 2j/g・π（j = 1, …, g−1）
        let steps: Vec<Rat> = (1..g.max(1)).map(|j| Rat::from(2 * j) / Rat::from(g)).collect();
        // 和 = (φ + 2j)/k・π の共通部分（[0, 2) で）
        let mut totals: Option<Vec<Rat>> = None;
        for (k, phi) in sums.iter().map(|x| (x.0, x.1.clone())) {
            let phi = phi?;
            let own: Vec<Rat> = (0..k).map(|j| (phi.clone() + Rat::from(2 * j)) / Rat::from(k)).collect();
            totals = Some(match totals { None => own, Some(v) => v.into_iter().filter(|x| own.contains(x)).collect() });
        }
        match (g > 0, totals) {
            (true, None) => lines.extend(steps.into_iter().map(|d| (true, d))),
            (false, Some(v)) => lines.extend(v.into_iter().map(|t| (false, t))),
            (true, Some(v)) => {
                let two = Rat::from(2);
                for t in &v {
                    for d in &steps {
                        for m in 0..2 {
                            let (s, r) = ((t.clone() + d) / two.clone() + Rat::from(m), (t.clone() - d) / two.clone() + Rat::from(m));
                            keep(turned(s), turned(r))?;
                        }
                    }
                }
            }
            (false, None) => {}
        }
    }
    for (minus, phi) in lines {
        match along(&rest, minus, &phi)? {
            None => {
                // 差 φ と 2π − φ は、s と t を入れ替えた同じ組
                let twin = (minus, Rat::from(2) - phi.clone());
                if !runs.contains(&(minus, phi.clone())) && !(minus && runs.contains(&twin)) {
                    runs.push((minus, phi));
                }
            }
            Some(v) => {
                for s in v {
                    let Angle::Turn(q) = &s else { return None };
                    let t = turned(if minus { q.clone() - phi.clone() } else { phi.clone() - q.clone() });
                    keep(s, t)?;
                }
            }
        }
    }
    let mut pairs = pairs;
    // 動く組に入る点は、除く
    pairs.retain(|(s, t)| !runs.iter().any(|(minus, phi)| {
        let (Angle::Turn(a), Angle::Turn(b)) = (s, t) else { return false };
        let same = |x: Rat| turned(x) == Angle::Turn(phi.clone());
        if *minus { same(a.clone() - b.clone()) || same(b.clone() - a.clone()) } else { same(a.clone() + b.clone()) }
    }));
    pairs.sort_by(|a, b| a.0.value().total_cmp(&b.0.value()).then(a.1.value().total_cmp(&b.1.value())));
    runs.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    Some(if runs.is_empty() { Meets::Pairs(pairs) } else { Meets::Runs(runs, pairs) })
}

/// $u=we^{id}$, $v=we^{-id}$, $c=\cos d$ と置いた $\frac{g(u)-g(v)}{u-v}=\sum_nc_nw^{n-1}U_{n-1}(c)$ を、$(c,w)$ の多項式に（$w$ のべきを掛けて分母を払う）
fn divided_wave(g: &Wave) -> Pc {
    // 第 2 種チェビシェフ多項式 U_0 = 1、U_1 = 2c、U_k = 2c U_{k−1} − U_{k−2}
    let two = Cx::rational(Rat::from(2));
    let c = Poly::var(2, 0).scale(&two);
    let most = g.iter().map(|x| x.0.unsigned_abs()).max().unwrap_or(0) as usize;
    let mut u: Vec<Pc> = vec![Poly::constant(2, Cx::one()), c.clone()];
    for k in 2..most.max(2) {
        u.push(c.mul(&u[k - 1]).sub(&u[k - 2]));
    }
    let low = g.iter().map(|x| 1 - x.0).max().unwrap_or(0).max(0);
    let mut out = Poly::zero(2);
    for (n, x) in g.iter().filter(|x| x.0 != 0) {
        // U_{−m−1} = −U_{m−1}
        let x = if *n > 0 { x.clone() } else { x.neg() };
        out = out.add(&u[n.unsigned_abs() as usize - 1].mul(&Poly::var(2, 1).pow((n - 1 + low) as u32)).scale(&x));
    }
    stripped_of(&out, 1)
}

/// 文字 `k` の因子を除いた式
fn stripped_of(p: &Pc, k: usize) -> Pc {
    let low = p.t.keys().map(|e| e[k]).min().unwrap_or(0);
    Poly { n: p.n, t: p.t.iter().map(|(e, c)| { let mut e = e.clone(); e[k] -= low; (e, c.clone()) }).collect_tree() }
}

/// 連立から $w$ を消した終結式が、$-1<c<1$ に根をもたない（重なる組は無い）。終結式が 0 なら決まらないので偽
fn no_cosine(sys: &[crate::exact::mpoly::MPoly]) -> bool {
    use crate::exact::mpoly::MPoly;
    use crate::exact::{poly, rational_int::resultant, roots, Budget};
    let [a, b, ..] = sys else { return false };
    let top = |p: &MPoly, k: usize| p.t.keys().map(|e| e[k]).max().unwrap_or(0);
    // c = x での、w の多項式
    let at = |p: &MPoly, x: &Rat| {
        let mut v = vec![Rat::ZERO; top(p, 1) as usize + 1];
        for (e, c) in &p.t {
            v[e[1] as usize] += (0..e[0]).fold(c.clone(), |s, _| s * x.clone());
        }
        poly::Poly::new(v)
    };
    let most = (top(a, 0) * top(b, 1) + top(b, 0) * top(a, 1)) as usize;
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    let mut k = 0;
    while xs.len() <= most {
        let x = Rat::from(k);
        k = if k > 0 { -k } else { 1 - k };
        let (p, q) = (at(a, &x), at(b, &x));
        // w の先頭の係数が 0 になる所では、終結式の値にならない
        if p.deg() == top(a, 1) as i64 && q.deg() == top(b, 1) as i64 {
            ys.push(resultant(&p, &q));
            xs.push(x);
        }
    }
    let mut r = poly::interpolate(&xs, &ys);
    if r.is_zero() {
        return false;
    }
    // c = ±1（u = ±v）は、重なる組でない
    for e in [Rat::ONE, -Rat::ONE] {
        while r.deg() > 0 && r.eval(&e).is_zero() {
            r = r.divrem(&poly::Poly::new(vec![-e.clone(), Rat::ONE])).0;
        }
    }
    let budget = Budget::new(5_000_000);
    let thin = Rat::ONE / Rat::from(1i64 << 40);
    roots::isolate(&r, &budget).is_ok_and(|v| v.iter().all(|i| roots::refine(&r, i, &thin, &budget).is_ok_and(|i| i.lo >= Rat::ONE || i.hi <= -Rat::ONE)))
}

/// 周波数が 2 つ以上の成分だけのとき: $\frac{g(u)-g(v)}{u-v}$ と共役の連立を、[`divided_wave`] の $c$（実数）と $w$（$\lvert w\rvert=1$）について解く
fn general(moving: &[&Wave]) -> Option<Meets> {
    let bar = |g: &Wave| -> Wave { let mut v: Wave = g.iter().map(|(n, c)| (-n, Cx { re: c.re.clone(), im: c.im.neg() })).collect(); v.sort_by_key(|x| x.0); v };
    // 実数の成分は 2 つずつ x + iy にまとめると、式が短くなる
    let (real, mut all): (Vec<Wave>, Vec<Wave>) = moving.iter().map(|g| (*g).clone()).partition(|g| bar(g) == *g);
    let i = Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) };
    for two in real.chunks(2) {
        let mut z = two[0].clone();
        for (n, c) in two.get(1).into_iter().flatten() {
            let c = c.mul(&i);
            match z.iter_mut().find(|x| x.0 == *n) { Some(x) => x.1 = x.1.add(&c), None => z.push((*n, c)) }
        }
        z.retain(|x| !x.1.is_zero());
        z.sort_by_key(|x| x.0);
        all.push(z);
    }
    let mut sys: Vec<Pc> = Vec::new();
    for g in &all {
        for w in [g.clone(), bar(g)] {
            let q = divided_wave(&w);
            if !q.is_zero() && !sys.iter().any(|x| x.monic() == q.monic()) {
                sys.push(q);
            }
        }
    }
    // 次数の高い連立は、解の全部を書く計算が長いので、範囲を分ける道（[`bounded`]）へ
    let high = sys.iter().map(Poly::degree).max()? > 9;
    let sys: Vec<_> = sys.iter().map(super::pieces::rational).collect::<Option<_>>()?;
    let g = sys.iter().skip(1).try_fold(sys[0].clone(), |g, p| numbers::common(&g, p))?;
    let rest: Vec<_> = sys.iter().map(|p| numbers::divided(p, &g)).collect::<Option<_>>()?;
    let mut runs: Vec<(bool, Rat)> = Vec::new();
    if g.as_constant().is_none() {
        // 共通の因子: c = c₀ なら s − t = 2 arccos c₀、w = w₀ なら s + t = 2 arg w₀
        for r in super::factor::factors(&g)? {
            let f = super::factor::from_exact(&r.poly).map(&|q: &Rat| Cx::rational(q.clone()));
            let k = usize::from(f.t.keys().all(|e| e[0] == 0));
            if f.t.keys().any(|e| e[1 - k] != 0) {
                return None;
            }
            let mut line = vec![Cx::zero(); f.degree() as usize + 1];
            f.t.iter().for_each(|(e, c)| line[e[k] as usize] = c.clone());
            for p in numbers::all_roots(&line)? {
                let turn = if k == 1 { Angle::of(&p) } else if p.is_real() {
                    let left = QRad::rational(Rat::ONE).sub(&p.re.mul(&p.re));
                    if left.sign() <= 0 { None } else { Angle::of(&Cx { re: p.re.clone(), im: QRad::sqrt_rational(&Cx { re: left, im: QRad::rational(Rat::ZERO) }.as_rational()?)? }) }
                } else {
                    None
                };
                match turn {
                    None => {}
                    Some(Angle::Turn(q)) => {
                        let Angle::Turn(q) = turned(q * Rat::from(2)) else { return None };
                        // 差 φ と 2π − φ、w と −w は同じ組
                        let twin = if k == 0 { Rat::from(2) - q.clone() } else { q.clone() };
                        if !runs.contains(&(k == 0, q.clone())) && !runs.contains(&(k == 0, twin)) {
                            runs.push((k == 0, q));
                        }
                    }
                    Some(_) => return None,
                }
            }
        }
    }
    let points = if rest.iter().any(|p| p.as_constant().is_some()) || no_cosine(&rest) {
        Vec::new()
    } else if high {
        return None;
    } else {
        numbers::finite_points(&rest, 2)?
    };
    let mut pairs: Vec<(Angle, Angle)> = Vec::new();
    for at in points {
        // c は実数で大きさが 1 より小さく、w は単位円の上（(c, w) と (−c, −w) は同じ組）
        let [c, w] = <[Cx; 2]>::try_from(at).ok()?;
        if !c.is_real() || Angle::of(&w).is_none() {
            continue;
        }
        let left = QRad::rational(Rat::ONE).sub(&c.re.mul(&c.re));
        if left.sign() <= 0 {
            continue;
        }
        let up = QRad::sqrt_rational(&Cx { re: left, im: QRad::rational(Rat::ZERO) }.as_rational()?)?;
        let turn = |up: QRad| Angle::of(&w.mul(&Cx { re: c.re.clone(), im: up }));
        let p = ordered(turn(up.clone())?, turn(up.neg())?);
        if !pairs.contains(&p) {
            pairs.push(p);
        }
    }
    pairs.sort_by(|a, b| a.0.value().total_cmp(&b.0.value()));
    Some(if runs.is_empty() { Meets::Pairs(pairs) } else { Meets::Runs(runs, pairs) })
}

/// 媒介変数の範囲（None は実数の全体）
struct Span {
    range: Option<Range>,
}

impl Span {
    fn read(text: &str) -> Option<Span> {
        let t = bare(text.trim()).trim();
        if t == "ℝ" {
            return Some(Span { range: None });
        }
        let (a, b) = (t.chars().next()?, t.chars().last()?);
        if !matches!(a, '[' | '(') || !matches!(b, ']' | ')') {
            return None;
        }
        let [lo, hi] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
        let e = |t: &str| crate::parser::parse(t.trim()).ok();
        Some(Span { range: Some(Range { lo: e(lo)?, hi: e(hi)?, lo_open: a == '(', hi_open: b == ')' }) })
    }

    /// 範囲の中の、角 a + 2kπ の k
    fn hits(&self, a: &Angle, page: &Page) -> Option<Vec<i64>> {
        match &self.range { None => Some(vec![0]), Some(r) => r.hits(a, page.params) }
    }

    /// 動く組 $s-t\equiv\varphi$（`minus`）か $s+t\equiv\varphi$ が、範囲の中に $s\ne t$ の組をもつか。端のすぐ近くで決まらなければ None
    fn reaches(&self, minus: bool, phi: &Rat, page: &Page) -> Option<bool> {
        let Some(r) = &self.range else { return Some(true) };
        let (lo, hi) = (super::angles::end(&r.lo, page.params)?, super::angles::end(&r.hi, page.params)?);
        // π の倍数と、有理数の部分に分けた差（ちょうど 0 かを、丸めずに見る）
        let size = |a: Rat, b: Rat| -> f64 { a.to_f64().value() * std::f64::consts::PI + b.to_f64().value() };
        let sign = |a: Rat, b: Rat| -> Option<i32> {
            if a.is_zero() && b.is_zero() { return Some(0) }
            let v = size(a, b);
            if v > 1e-12 { Some(1) } else if v < -1e-12 { Some(-1) } else { None }
        };
        let two = Rat::from(2);
        let long = size(hi.0.clone() - lo.0.clone(), hi.1.clone() - lo.1.clone());
        let most = (long / std::f64::consts::TAU).abs().ceil() as i64 + 2;
        let base = if minus { 0 } else { (size(lo.0.clone(), lo.1.clone()) / std::f64::consts::PI).floor() as i64 };
        for k in base - most..=base + 2 * most {
            let turn = phi.clone() + Rat::from(2 * k);
            if minus {
                // 0 < φ + 2kπ < 長さ（等しいときは、両端を含むとき）
                if sign(turn.clone(), Rat::ZERO)? <= 0 { continue }
                match sign(hi.0.clone() - lo.0.clone() - turn, hi.1.clone() - lo.1.clone())? {
                    1 => return Some(true),
                    0 if !r.lo_open && !r.hi_open => return Some(true),
                    _ => {}
                }
            } else if sign(turn.clone() - lo.0.clone() * two.clone(), -(lo.1.clone() * two.clone()))? > 0 && sign(hi.0.clone() * two.clone() - turn, hi.1.clone() * two.clone())? > 0 {
                // 真ん中 (φ + 2kπ)/2 が範囲の内側なら、その両側の 2 点
                return Some(true);
            }
        }
        Some(false)
    }

    /// 同じ角（2π の違い）の、範囲の中の 2 つの値
    fn twice(&self, page: &Page) -> Option<Option<(Angle, i64, i64)>> {
        let Some(r) = &self.range else { return Some(Some((Angle::Turn(Rat::ZERO), 0, 1))) };
        let (lo, hi) = (super::angles::end(&r.lo, page.params)?, super::angles::end(&r.hi, page.params)?);
        let start = if lo.1.is_zero() { turned(lo.0.clone()) } else { Angle::Turn(Rat::ZERO) };
        for a in [start, Angle::Turn(Rat::ONE / Rat::from(2)), Angle::Turn(Rat::ONE)] {
            let v = self.hits(&a, page)?;
            if let [j, k, ..] = v[..] {
                return Some(Some((a, j, k)));
            }
        }
        // 長さが 2π より短いか、等しくて片方が開いている
        let near = |e: &(Rat, Rat)| e.0.to_f64().value() * std::f64::consts::PI + e.1.to_f64().value();
        (near(&hi) - near(&lo) <= std::f64::consts::TAU + 1e-12).then_some(None)
    }
}

/// 媒介変数の読み替え: $t=k\theta$（`pi` なら $t=\frac{k\theta}\pi$）の角 $\theta$ で読む
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stretch {
    k: i64,
    pi: bool,
}

impl Stretch {
    const ONE: Stretch = Stretch { k: 1, pi: false };

    /// 角 $q\pi$ のときの媒介変数の値
    fn turn(self, q: &Rat) -> String {
        let q = q.clone() * Rat::from(self.k);
        if self.pi { words(&Term::Num(q)) } else { turn_face(&q) }
    }

    fn face(self, a: &Angle, j: i64) -> String {
        match a {
            Angle::Turn(q) => self.turn(&(q.clone() + Rat::from(2 * j))),
            a if self == Stretch::ONE => a.face(j),
            a => format!("{}({}){}", if self.k == 1 { String::new() } else { self.k.to_string() }, a.face(j), if self.pi { "/π" } else { "" }),
        }
    }

    /// 範囲の端を、角の値に
    fn angle(self, e: &Expr) -> Expr {
        use crate::parser::BinOp::{Div, Mul};
        let e = if self.k == 1 { e.clone() } else { Expr::Bin(Div, Box::new(e.clone()), Box::new(Expr::Num(self.k as f64))) };
        if self.pi { Expr::Bin(Mul, Box::new(e), Box::new(Expr::Const(crate::parser::Constant::Pi))) } else { e }
    }
}

/// 式の、$1,\pi,t,\pi t$ の係数
fn turned_parts(e: &Expr, var: &str, page: &Page) -> Option<[Cx; 4]> {
    use crate::parser::BinOp;
    let sub = |e: &Expr| turned_parts(e, var, page);
    let zero = || [Cx::zero(), Cx::zero(), Cx::zero(), Cx::zero()];
    let flat = |e: &Expr| -> Option<[Cx; 4]> {
        // t の無い部分は、π と 1 の 1 次式
        let v = linear(e, &[], page.params)?;
        let mut out = zero();
        (out[1], out[0]) = (v[0].clone(), v[1].clone());
        Some(out)
    };
    match e {
        Expr::Var(v) if v == var => { let mut out = zero(); out[2] = Cx::one(); Some(out) }
        Expr::Neg(a) => Some(sub(a)?.map(|c| c.neg())),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (sub(a)?, sub(b)?);
            Some(std::array::from_fn(|k| if *op == BinOp::Add { a[k].add(&b[k]) } else { a[k].sub(&b[k]) }))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (sub(a)?, sub(b)?);
            let mut out = zero();
            for (j, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
                for (k, y) in b.iter().enumerate().filter(|y| !y.1.is_zero()) {
                    // π² と t² は、この形に書けない
                    if j & k != 0 {
                        return None;
                    }
                    out[j | k] = out[j | k].add(&x.mul(y));
                }
            }
            Some(out)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = sub(b)?;
            if b[1..].iter().any(|c| !c.is_zero()) {
                return None;
            }
            let c = b[0].inverse()?;
            Some(sub(a)?.map(|x| x.mul(&c)))
        }
        e if !e.uses_var(var) => flat(e),
        _ => None,
    }
}

/// $\cos$・$\sin$・$e^{\cdot}$ の中の $\pi t$ を、角 $k\theta$（文字は `var` のまま）に。$\pi$ の掛かっていない $t$ が角にあれば None
fn unwound(e: &Expr, var: &str, k: i64, page: &Page) -> Option<Expr> {
    use crate::functions::Func;
    use crate::parser::{BinOp, Constant};
    let bad = std::cell::Cell::new(false);
    let angle = |a: &Expr| -> Expr {
        let read = || -> Option<Expr> {
            let c = turned_parts(a, var, page).filter(|c| c[2].is_zero())?;
            let num = |c: &Cx| -> Option<Expr> {
                let one = |q: &QRad| -> Option<Expr> {
                    let q = q.as_rational()?;
                    let (n, d) = (q.numerator().to_string().parse::<f64>().ok()?, q.denominator().to_string().parse::<f64>().ok()?);
                    Some(Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(d))))
                };
                Some(Expr::Bin(BinOp::Add, Box::new(one(&c.re)?), Box::new(Expr::Bin(BinOp::Mul, Box::new(one(&c.im)?), Box::new(Expr::Const(Constant::I))))))
            };
            let times = |c: &Cx, e: Expr| Some(Expr::Bin(BinOp::Mul, Box::new(num(c)?), Box::new(e)));
            let sum = |a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b));
            let whole = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(k as f64)), Box::new(Expr::Var(var.into())));
            Some(sum(sum(num(&c[0])?, times(&c[1], Expr::Const(Constant::Pi))?), times(&c[3], whole)?))
        };
        read().unwrap_or_else(|| { bad.set(true); a.clone() })
    };
    let out = e.rewrite(&|e| match e {
        Expr::Call(f @ (Func::Cos | Func::Sin | Func::Exp), v) if v.len() == 1 && v[0].uses_var(var) => Some(Expr::Call(*f, vec![angle(&v[0])])),
        Expr::Bin(BinOp::Pow, b, p) if matches!(**b, Expr::Const(Constant::E)) && p.uses_var(var) => Some(Expr::Bin(BinOp::Pow, b.clone(), Box::new(angle(p)))),
        _ => None,
    });
    (!bad.get()).then_some(out)
}

/// 範囲の中で重なる 2 つの値
struct Hit {
    s: (Angle, i64),
    t: (Angle, i64),
}

impl Hit {
    fn face(&self, scale: Stretch) -> (String, String) {
        let one = |x: &(Angle, i64)| scale.face(&x.0, x.1);
        (one(&self.s), one(&self.t))
    }
}

/// 重なりの、範囲の中の例
fn hits(m: &Meets, span: &Span, page: &Page) -> Option<Vec<Hit>> {
    let mut out = Vec::new();
    let mut pair = |s: &Angle, t: &Angle| -> Option<bool> {
        let (a, b) = (span.hits(s, page)?, span.hits(t, page)?);
        let (Some(j), Some(k)) = (a.first(), b.first()) else { return Some(false) };
        out.push(Hit { s: (s.clone(), *j), t: (t.clone(), *k) });
        Some(true)
    };
    match m {
        Meets::Every => {
            // 範囲の中の 2 点を、刻みを細かくしながら探す（1 点だけの範囲なら、決めない）
            let spots = |den: i64| (0..2 * den).map(move |j| Angle::Turn(Rat::from(j) / Rat::from(den)));
            let two = [8i64, 48, 480].into_iter().find_map(|den| {
                let v: Vec<Angle> = spots(den).filter(|a| span.hits(a, page).is_some_and(|k| !k.is_empty())).take(2).collect();
                <[Angle; 2]>::try_from(v).ok()
            })?;
            pair(&two[0], &two[1])?;
        }
        Meets::Pairs(v) | Meets::Found(v) => for (s, t) in v { pair(s, t)?; },
        Meets::Clear => {}
        Meets::Runs(r, v) => {
            for (s, t) in v { pair(s, t)?; }
            for (minus, phi) in r {
                if !span.reaches(*minus, phi, page)? {
                    continue;
                }
                // 組があると分かっているので、見つかるまで刻みを細かくする
                let found = [24i64, 120, 960].into_iter().any(|den| (1..2 * den).any(|j| {
                    let s = Rat::from(j) / Rat::from(den);
                    let t = if *minus { s.clone() - phi.clone() } else { phi.clone() - s.clone() };
                    let (s, t) = (turned(s), turned(t));
                    s != t && pair(&s, &t) == Some(true)
                }));
                if !found {
                    return None;
                }
            }
        }
    }
    Some(out)
}

/// 曲線の成分
struct Curve {
    parts: Vec<Frac>,
    /// 成分に、傾きのある 1 次式がある（どの 2 点も重ならない）
    slope: bool,
}

/// 組の式を、`var` の曲線に。`stretch` は媒介変数の読み替え（$\cos\frac t2$ を $\cos t$ に）
fn curve(page: &Page, text: &str, var: &str, stretch: Stretch) -> Option<Curve> {
    let parts = page.with(text, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = crate::expand::expand(&e, page.params)?;
        Ok(match e { Expr::Tuple(v) => v, e => vec![e] })
    }).ok()?;
    let names = [var.to_string()];
    let (mut out, mut slope) = (Vec::new(), false);
    for e in &parts {
        let e = match stretch {
            Stretch { k, pi: true } => unwound(e, var, k, page)?,
            Stretch { k: 1, .. } => e.clone(),
            Stretch { k, .. } => e.substitute(&|n| (n == var).then(|| Expr::Bin(crate::parser::BinOp::Mul, Box::new(Expr::Num(k as f64)), Box::new(Expr::Var(var.into()))))),
        };
        match wave(&e, &names, page.params) {
            Some(f) => out.push(f),
            None => {
                let v = linear(&e, &names, page.params)?;
                if v[0].is_zero() { return None } else { slope = true }
            }
        }
    }
    Some(Curve { parts: out, slope })
}

/// 括弧の種類を見ずに、始めの括弧に合う終わり（`(s∈[0,2π))` の半開区間のため）
fn closing(t: &str) -> Option<usize> {
    let mut depth = 0;
    t.char_indices().find_map(|(k, c)| {
        depth += i32::from(matches!(c, '(' | '[' | '⦃')) - i32::from(matches!(c, ')' | ']' | '⦄'));
        (depth == 0).then_some((k, c))
    })
    // `(n∈⦄…` のような書き間違いでは、次の字の境目を 1 バイト先と決められない
    .and_then(|(k, c)| (c.len_utf8() == 1).then_some(k))
}

/// 主張の読み
struct Claim {
    letters: [String; 2],
    span: Span,
    sides: [String; 2],
    /// 重なりがあるときに真か
    meets: bool,
}

/// $\exists s\ne t\in I$（変換の後の文では `@exists(s∈ℝ∖⦃t∈I⦄) …`）を、2 つの文字と $s\ne t$ に
pub(super) fn distinct(line: &str) -> Option<String> {
    let at = line.find("∈ℝ∖⦃")?;
    let (head, exists) = [("@exists(", true), ("@forall(", false)].into_iter().find(|h| line[..at].rfind(h.0).is_some_and(|k| name_of(&line[k + h.0.len()..at]).is_some()))?;
    let start = line[..at].rfind(head)?;
    let s = name_of(&line[start + head.len()..at])?;
    let inner = &line[at + "∈ℝ∖⦃".len()..];
    let end = inner.find("⦄)")?;
    let (t, range) = inner[..end].split_once('∈')?;
    let t = name_of(t)?;
    let (s, t, body) = (crate::views::written(&s), crate::views::written(&t), inner[end + "⦄)".len()..].trim());
    Some(format!("{}{head}{s}∈{range}) {head}{t}∈{range}) {s}≠{t}{}({body})", &line[..start], if exists { "∧" } else { "⇒" }))
}

/// $0\le s<t<2\pi$ の、文字の順・範囲
fn chained(part: &str) -> Option<(String, String, String)> {
    let t = bare(part.trim()).replace("<=", "≤");
    let v = split(&t, |c| matches!(c, '<' | '≤'));
    let [lo, a, b, hi] = v[..] else { return None };
    let ops: Vec<char> = t.chars().filter(|c| matches!(c, '<' | '≤')).collect();
    let [p, '<', q] = ops[..] else { return None };
    Some((name_of(a)?, name_of(b)?, format!("{}{},{}{}", if p == '≤' { '[' } else { '(' }, lo.trim(), hi.trim(), if q == '≤' { ']' } else { ')' })))
}

fn claim(line: &str) -> Option<Claim> {
    let mut t = bare(line.trim()).trim();
    let mut turn = false;
    if let Some(r) = t.strip_prefix('¬') {
        (turn, t) = (true, bare(r.trim()).trim());
    }
    let (mut vs, mut spans, mut exists) = (Vec::new(), Vec::new(), None);
    loop {
        let e = t.starts_with("@exists");
        let Some(rest) = t.strip_prefix("@exists").or_else(|| t.strip_prefix("@forall")).map(str::trim_start).filter(|r| r.starts_with('(')) else { break };
        if exists.is_some_and(|x| x != e) {
            return None;
        }
        exists = Some(e);
        let end = closing(rest)?;
        // (s∈[0,2π))・(s,0,2π)（閉じた範囲）・(s)
        let inner = &rest[1..end];
        let (v, r) = match (inner.split_once('∈'), &split(inner, |c| c == ',')[..]) {
            (Some((v, r)), _) => (v, r.trim().to_string()),
            (None, [v, lo, hi]) => (*v, format!("[{},{}]", lo.trim(), hi.trim())),
            (None, [v]) => (*v, "ℝ".to_string()),
            _ => return None,
        };
        vs.push(name_of(v)?);
        spans.push(r);
        t = bare(rest[end + 1..].trim().trim_start_matches(':').trim()).trim();
    }
    let [s, r]: [String; 2] = vs.try_into().ok()?;
    if spans[0] != spans[1] || s == r {
        return None;
    }
    let exists = exists?;
    let order = |x: &str, signs: &[char]| {
        let x = bare(x.trim());
        let v = split(x, |c| signs.contains(&c));
        matches!(&v[..], [a, b] if { let (a, b) = (name_of(a), name_of(b)); a.as_deref() == Some(&s) && b.as_deref() == Some(&r) || a.as_deref() == Some(&r) && b.as_deref() == Some(&s) })
    };
    let differ = |x: &str| order(x, &['≠', '<', '>']) && !x.contains("<=") && !x.contains(">=");
    let equal = |x: &str, c: char| { let v = split(bare(x.trim()), |k| k == c); if let [a, b] = v[..] { Some([a.trim().to_string(), b.trim().to_string()]) } else { None } };
    let sides = if exists {
        let v = split(t, |c| matches!(c, '∧' | ','));
        let [a, b] = v[..] else { return None };
        // 範囲を条件に書いた形
        if let Some(((x, y, range), eq)) = chained(a).map(|c| (c, b)).or_else(|| chained(b).map(|c| (c, a))) {
            if spans[0] != "ℝ" || !(x == s && y == r || x == r && y == s) {
                return None;
            }
            return Some(Claim { span: Span::read(&range)?, sides: equal(eq, '=')?, letters: [s, r], meets: !turn });
        }
        if differ(a) { equal(b, '=')? } else if differ(b) { equal(a, '=')? } else { return None }
    } else {
        let [a, b] = split(t, |c| c == '⇒')[..] else { return None };
        if order(b, &['=']) { equal(a, '=')? } else if differ(a) { equal(b, '≠')? } else { return None }
    };
    Some(Claim { letters: [s, r], span: Span::read(&spans[0])?, sides, meets: exists != turn })
}

/// 「γ は [0,2π) で単射」
fn worded(page: &Page, line: &str) -> Option<Claim> {
    let (head, tail) = line.split_once('は')?;
    let name = name_of(head)?;
    let (args, _) = page.function(&name)?;
    let [_] = args.as_slice() else { return None };
    let tail = tail.trim().trim_end_matches("である").trim_end_matches("です");
    let (tail, not) = match ["でない", "ではない", "でありません", "ではありません"].iter().find_map(|w| tail.strip_suffix(w)) { Some(t) => (t, true), None => (tail, false) };
    let r = tail.trim().strip_suffix("単射")?.trim();
    let r = ["の上で", "上で", "で"].iter().find_map(|w| r.strip_suffix(w)).unwrap_or(r).trim();
    // 範囲を書かなければ、写像の行 c: [0, 2π) → ℝ² の定義域
    let own = || page.lines.iter().find_map(|l| {
        let (n, to) = l.split_once(':')?;
        let (from, _) = to.split_once('→')?;
        (name_of(n).as_deref() == Some(&*name)).then(|| from.trim().to_string())
    });
    let r = &if r.is_empty() { own()? } else { r.to_string() };
    let f = crate::views::written(&name);
    Some(Claim { letters: ["s".into(), "t".into()], span: Span::read(r)?, sides: [format!("{f}(s)"), format!("{f}(t)")], meets: not })
}

fn same(a: &[Wave], b: &[Wave]) -> bool {
    a == b
}

/// 射影する前の曲線 γ(s) の文（γ そのものなら None）
fn source(page: &Page, side: &str, var: &str) -> Option<String> {
    let s = Scan::new(side)?;
    let names = s.names();
    let g = names.iter().filter(|n| page.function(n).is_some_and(|f| f.0.len() == 1 && f.1.trim_start().starts_with('('))).collect::<Vec<_>>();
    let [g] = g[..] else { return None };
    let own = format!("{}({})", crate::views::written(g), crate::views::written(var));
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    (tight(side) != tight(&own)).then_some(own)
}

/// 元の点の距離
fn distance(c: &[Wave], h: &Hit) -> Option<Term> {
    let mut sum = Vec::new();
    for g in c {
        let d = gap(g, &h.s.0, &h.t.0)?;
        if vanishes(&d) {
            continue;
        }
        let (re, im) = crate::exact::term::re_im(&d)?;
        sum.extend([mul(vec![re.clone(), re]), mul(vec![im.clone(), im])]);
    }
    Some(neat(&pow(neat(&crate::exact::commands::expand(&add(sum))), Term::rat(1, 2))))
}

fn shown(d: &Term) -> String {
    let w = words(d);
    if w.chars().count() <= 24 { return w }
    number(d).map_or(w, |v| format!("約 {}", crate::complex_rows::short(v)))
}

/// 重なる組の注（多ければ、始めの 8 組と個数）
fn listed(v: &[Hit], var: &str, scale: Stretch, from: Option<&[Wave]>) -> String {
    let v0 = screen_name(var);
    let mut out: Vec<String> = v.iter().take(8).map(|h| {
        let (a, b) = h.face(scale);
        let d = from.and_then(|c| distance(c, h));
        let tail = match d {
            Some(d) if d.is_zero() => "（元の点も同じ。本当の交差）".to_string(),
            Some(d) => format!("（元の点の距離 {}。見かけの交差）", shown(&d)),
            None => String::new(),
        };
        format!("{v0} = {a} と {v0} = {b}{tail}")
    }).collect();
    if v.len() > 8 {
        out.push(format!("ほか {} 組", v.len() - 8));
    }
    out.join("、")
}

fn runs_face(m: &Meets, s: &str, t: &str, scale: Stretch) -> Option<String> {
    let Meets::Runs(r, _) = m else { return None };
    let (s, t) = (screen_name(s), screen_name(t));
    let two = scale.turn(&Rat::from(2));
    Some(r.iter().take(6).map(|(minus, phi)| format!("{s} {} {t} = {}（{two} の整数倍の違いも同じ）", if *minus { "−" } else { "+" }, scale.turn(phi))).collect::<Vec<_>>().join("、"))
}

fn statement(page: &Page, c: &Claim) -> Option<(String, Told)> {
    judged(page, c).map(|(t, why, told)| (super::verdict(t, &why), told))
}

/// 主張の真偽と理由
fn judged(page: &Page, c: &Claim) -> Option<(bool, String, Told)> {
    if c.letters.iter().any(|v| page.params.contains_key(v)) {
        return None;
    }
    // 両辺を、それぞれの文字の曲線に（逆に書いてあってもよい）
    let names = |t: &str| Scan::new(t).map_or(Vec::new(), |s| s.names());
    let [mut a, mut b] = c.sides.clone();
    if !names(&a).contains(&c.letters[0]) {
        std::mem::swap(&mut a, &mut b);
    }
    let (s, t) = (&c.letters[0], &c.letters[1]);
    if names(&a).contains(t) || names(&b).contains(s) || !names(&b).contains(t) {
        return None;
    }
    let (scale, left) = [false, true].into_iter().flat_map(|pi| [1, 2, 3, 4, 5, 6, 8, 10, 12].map(|k| Stretch { k, pi })).find_map(|k| Some((k, curve(page, &a, s, k)?)))?;
    let right = curve(page, &b, t, scale)?;
    let waves = |c: &Curve| c.parts.iter().map(laurent).collect::<Option<Vec<_>>>();
    let (x, y) = (waves(&left)?, waves(&right)?);
    if !same(&x, &y) || left.slope != right.slope || x.is_empty() && !left.slope {
        return None;
    }
    let mut told = Told::default();
    told.uses(names(&format!("{a} , {b}")).into_iter().filter(|n| page.taken(n)));
    let (sn, tn) = (screen_name(s), screen_name(t));
    if left.slope {
        // 片方だけの成分の重なりは要らない: 1 次式の成分が違う値をとる
        let same_text = Scan::new(&a)?.names().len() == Scan::new(&b)?.names().len();
        return same_text.then(|| (!c.meets, format!("{sn} の 1 次式の成分があるので、{sn} ≠ {tn} なら違う点です"), told));
    }
    // 引き伸ばした媒介変数の範囲
    let span = Span { range: c.span.range.as_ref().map(|r| {
        Range { lo: scale.angle(&r.lo), hi: scale.angle(&r.hi), lo_open: r.lo_open, hi_open: r.hi_open }
    }) };
    let m = meets(&x)?;
    let mut found = hits(&m, &span, page)?;
    let whole = match span.twice(page)? {
        Some((a, j, k)) => { found.push(Hit { s: (a.clone(), j), t: (a, k) }); true }
        None => false,
    };
    let from = source(page, &a, s).and_then(|g| waves(&curve(page, &g, s, scale)?));
    // 射影する前に戻れたときの、組ごとの距離
    if !found.is_empty() {
        let inner = found.len() - usize::from(whole);
        if inner > 0 {
            let head = match runs_face(&m, s, t, scale) { Some(r) => format!("同じ点になる組は 1 つの文字で動きます: {r}。例: "), None if matches!(m, Meets::Found(_)) => format!("同じ点になる 2 つの {tn}（見つけた {inner} 組）: "), None => format!("同じ点になる 2 つの {tn}（{inner} 組）: ") };
            told.note(format!("{head}{}", listed(&found[..inner], t, scale, from.as_deref())));
        }
    } else if from.is_some() {
        told.note("写した先でも、どの 2 点も重なりません");
    }
    let truth = found.is_empty() != c.meets;
    let why = match found.first() {
        Some(h) => { let (p, q) = h.face(scale); format!("{}: {sn} = {p}、{tn} = {q} で同じ点になります", if truth { "例" } else { "反例" }) }
        None if m == Meets::Clear => format!("{sn} ≠ {tn} で同じ点になる組はありません（{sn}, {tn} の範囲を細かく分け、どの部分でも 2 点の差が 0 にならないことを、傾きの上限から確かめました）"),
        None if matches!(m, Meets::Found(_)) => return None,
        None => format!("{sn} ≠ {tn} で同じ点になる組は、範囲の中にありません（e^(i{sn})・e^(i{tn}) の方程式の解を全部求めました）"),
    };
    Some((truth, why, told))
}

/// 実 4 次元の曲線の集合の注: 座標を 1 つ落とす射影ごとの重なり
fn picture(page: &Page, line: &str) -> Option<(String, Told)> {
    let inner = braced(line)?;
    let (point, cond) = inner.split_once('∣')?;
    let (v, range) = cond.split_once('∈')?;
    let v = name_of(v)?;
    if range.contains(['∧', '=', '<', '>', '≠']) || page.params.contains_key(&v) {
        return None;
    }
    let span = Span::read(range)?;
    let c = curve(page, point, &v, Stretch::ONE).filter(|c| !c.slope)?;
    // 実数の座標の並びと名前
    let real = |f: &Frac| laurent(f).zip(laurent(&conj(f))).is_some_and(|(a, b)| a == b);
    let kinds: Vec<bool> = c.parts.iter().map(real).collect();
    let letters = ["z", "w"];
    let mut axes: Vec<(String, Wave)> = Vec::new();
    for (k, f) in c.parts.iter().enumerate() {
        if kinds[k] {
            axes.push((format!("第 {} 座標", k + 1), laurent(f)?));
        } else {
            let n = letters.get(k)?;
            axes.push((format!("Re {n} "), half(f, false)?));
            axes.push((format!("Im {n} "), half(f, true)?));
        }
    }
    if axes.len() != 4 {
        return None;
    }
    let whole: Vec<Wave> = axes.iter().map(|a| a.1.clone()).collect();
    let mut parts = Vec::new();
    for k in 0..4 {
        let rest: Vec<Wave> = axes.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, a)| a.1.clone()).collect();
        let m = meets(&rest)?;
        let found = hits(&m, &span, page)?;
        let name = &axes[k].0;
        parts.push(match (&m, found.is_empty()) {
            (Meets::Found(_), true) => return None,
            (_, true) => format!("{name}を落とすと、重なりはありません"),
            (Meets::Every, _) => format!("{name}を落とすと、1 点になります"),
            (Meets::Runs(..), _) => format!("{name}を落とすと、曲線の一部か全部が重なります（{}）", runs_face(&m, "s", &v, Stretch::ONE)?),
            _ => format!("{name}を落とすと、{}", listed(&found, &v, Stretch::ONE, Some(&whole))),
        });
    }
    let mut told = Told::default();
    told.note(format!("4 次元の曲線を 3 次元へ写したときの重なり: {}", parts.join(" ／ ")));
    told.uses(Scan::new(line)?.names().into_iter().filter(|n| page.taken(n)));
    Some((line.to_string(), told))
}

/// 重なる組の集合 $\{(s,t)\in[0,2\pi)^2\mid s\ne t,\ \gamma(s)=\gamma(t)\}$ を、点の並びに（$s<t$ なら片方だけ）
fn gathered(page: &Page, line: &str) -> Option<(String, Told)> {
    let (point, cond) = braced(line)?.split_once('∣')?;
    let [s, t] = split(point.trim().strip_prefix('(')?.strip_suffix(')')?, |c| c == ',')[..] else { return None };
    let (s, t) = (name_of(s)?, name_of(t)?);
    fn parts(t: &str) -> Vec<&str> {
        let t = bare(t.trim());
        let v = split(t, |c| matches!(c, '∧' | ','));
        // 条件を括弧でまとめた (s≠t, γ(s)=γ(t))（点の組 (s,t) は、そのまま）
        let boxed = t.starts_with('(') && matching(t) == Some(t.len() - 1) && t.contains(['=', '≠', '<', '>', '∈']);
        if boxed { parts(&t[1..t.len() - 1]) } else if v.len() == 1 { v } else { v.into_iter().flat_map(parts).collect() }
    }
    let (mut range, mut order, mut sides) = (None, None, None);
    for p in parts(cond) {
        if let Some((x, r)) = p.split_once('∈') {
            let own = split(x.trim().trim_start_matches('(').trim_end_matches(')'), |c| c == ',').into_iter().map(name_of).collect::<Option<Vec<_>>>()?;
            let v = split(r, |c| c == '×');
            let r = match v[..] { [a, b] if a.trim() == b.trim() => a.trim().to_string(), [a] => a.trim().strip_suffix("^(2)").or_else(|| a.trim().strip_suffix("^2"))?.to_string(), _ => return None };
            if own != [s.clone(), t.clone()] { return None }
            range = Some(r);
        } else if p.contains('≠') || p.contains('<') || p.contains('>') {
            let c = p.chars().find(|c| matches!(c, '≠' | '<' | '>'))?;
            let v = split(p, |k| k == c);
            let [a, b] = v[..] else { return None };
            let (a, b) = (name_of(a)?, name_of(b)?);
            if !(a == s && b == t || a == t && b == s) { return None }
            order = Some(match c { '≠' => None, '<' => Some(a == s), _ => Some(a == t) });
        } else {
            let v = split(p, |c| c == '=');
            let [a, b] = v[..] else { return None };
            sides = Some([a.trim().to_string(), b.trim().to_string()]);
        }
    }
    let (order, sides, span) = (order?, sides?, Span::read(&range?)?);
    let waves = |t: &str, v: &str| curve(page, t, v, Stretch::ONE).filter(|c| !c.slope)?.parts.iter().map(laurent).collect::<Option<Vec<_>>>();
    let x = waves(&sides[0], &s)?;
    if !same(&x, &waves(&sides[1], &t)?) || span.range.is_none() || span.twice(page)?.is_some() {
        return None;
    }
    let Meets::Pairs(found) = meets(&x)? else { return None };
    let mut list: Vec<(f64, f64, String)> = Vec::new();
    for (a, b) in &found {
        for (a, b) in [(a, b), (b, a)] {
            for (j, k) in span.hits(a, page)?.into_iter().flat_map(|j| span.hits(b, page).unwrap_or_default().into_iter().map(move |k| (j, k))) {
                let (x, y) = (a.value() + std::f64::consts::TAU * j as f64, b.value() + std::f64::consts::TAU * k as f64);
                if order.is_none_or(|up| (x < y) == up) {
                    list.push((x, y, format!("({},{})", a.text(j), b.text(k))));
                }
            }
        }
    }
    if list.is_empty() {
        return None;
    }
    list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut told = Told::default();
    told.note(format!("解は {} 点（e^(i{})・e^(i{}) の方程式の解を全部求めました）", list.len(), screen_name(&s), screen_name(&t)));
    told.uses(Scan::new(line)?.names().into_iter().filter(|n| page.taken(n)));
    Some((format!("⦃{}⦄", list.into_iter().map(|x| x.2).collect::<Vec<_>>().join(",")), told))
}

/// 「$\gamma(0)=\gamma(1)$ かつ、単射」: 単射の部分が偽なら文は偽、真なら残りの条件だけの文に
fn joined(page: &Page, line: &str) -> Option<(String, Told)> {
    let read = |p: &str| if p.contains("単射") { worded(page, p) } else if p.contains('@') { claim(p) } else { None };
    let mut parts = split(line, |c| c == '∧').into_iter().map(str::to_string).collect::<Vec<_>>();
    // 括弧で囲んでいない ∀・∃ の作用域は、行の終わりまで
    if let Some(k) = parts.iter().position(|p| p.starts_with("@forall") || p.starts_with("@exists")) {
        let tail = parts.split_off(k).join("∧");
        parts.push(tail);
    }
    if parts.len() < 2 || parts.iter().any(|p| split(bare(p), |c| matches!(c, '⇒' | '⇔' | '∨')).len() > 1 && !p.contains('@')) {
        return None;
    }
    // 「c(0)=…」で始まるこの行を、定義の行と見ない
    let page = &Page { lines: page.lines.iter().filter(|l| l.trim() != line).cloned().collect(), params: page.params };
    let (k, (truth, why, mut told)) = parts.iter().enumerate().find_map(|(k, p)| Some((k, judged(page, &read(bare(p))?)?)))?;
    if !truth {
        return Some((super::verdict(false, &why), told));
    }
    parts.remove(k);
    told.note("単射かどうかの部分は成り立つので、残りの条件を調べました");
    Some((parts.join("∧"), told))
}

pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    let line = line.trim();
    if line.contains('∧') && !line.starts_with(['⦃', '@']) {
        if let Some(v) = joined(page, line) {
            return Some(v);
        }
    }
    if line.starts_with('⦃') {
        return picture(page, line).or_else(|| gathered(page, line));
    }
    let c = if line.contains("単射") { worded(page, line)? } else if line.contains("@exists") || line.contains("@forall") { claim(line)? } else { return None };
    statement(page, &c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave_of(v: &[(i64, i64, i64)]) -> Wave {
        v.iter().map(|(n, a, b)| (*n, Cx { re: QRad::rational(Rat::from(*a)), im: QRad::rational(Rat::from(*b)) })).collect()
    }

    /// (cos t, cos 2t, sin 2t)（2 倍したもの）は、t = π/2 と 3π/2 だけで重なる
    #[test]
    fn a_projection_meets_once() {
        let g = [wave_of(&[(-1, 1, 0), (1, 1, 0)]), wave_of(&[(-2, 1, 0), (2, 1, 0)]), wave_of(&[(-2, 0, 1), (2, 0, -1)])];
        let half = |a: i64| Angle::Turn(Rat::from(a) / Rat::from(2));
        assert_eq!(meets(&g), Some(Meets::Pairs(vec![(half(1), half(3))])));
    }

    /// 三つ葉結び目は重ならず、上から見た図は 3 か所で重なる
    #[test]
    fn a_trefoil_is_apart_in_space() {
        // (2 + cos 3t)e^{2it} = 2u² + (u⁵ + u⁻¹)/2、sin 3t（2 倍したもの）
        let (flat, up) = (wave_of(&[(-1, 1, 0), (2, 4, 0), (5, 1, 0)]), wave_of(&[(-3, 0, 1), (3, 0, -1)]));
        assert_eq!(meets(&[flat.clone(), up]), Some(Meets::Clear));
        assert!(matches!(bounded(&[flat]), Some(Meets::Found(v)) if v.len() == 3));
    }

    /// e^{it} + 2e^{−2it} は 3 か所で重なる（t = ± arccos(1/4) と、その 2π/3 ずつの回転）。尖点だけの 3e^{it} + e^{−3it} は重ならない
    #[test]
    fn symmetric_equations() {
        let g = wave_of(&[(1, 1, 0), (-2, 2, 0)]);
        assert!(matches!(general(&[&g]), Some(Meets::Pairs(v)) if v.len() == 3));
        let star = wave_of(&[(1, 3, 0), (-3, 1, 0)]);
        assert_eq!(general(&[&star]), Some(Meets::Pairs(vec![])));
        // 尖点が 7 個の 6e^{it} + e^{−6it}
        assert_eq!(general(&[&wave_of(&[(1, 6, 0), (-6, 1, 0)])]), Some(Meets::Pairs(vec![])));
    }

    /// (e^{2it}, e^{4it}) は、s − t = π の組がどれも重なる
    #[test]
    fn a_double_circle_runs() {
        let g = [wave_of(&[(2, 1, 0)]), wave_of(&[(4, 1, 0)])];
        assert_eq!(meets(&g), Some(Meets::Runs(vec![(true, Rat::ONE)], vec![])));
    }
}
