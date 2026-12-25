//! 行列族の積・逆行列・階数・トレース・等しいか。答えは成分の式 [`Shape`] で、[`Shape::entry`] で成分の式 [`T`] に戻せる（続けて計算できる）。
//!
//! 出した式は、$n\le8$ の全部の成分で照らし合わせてから返す

use super::closed::{latex, Name};
use super::det::{reduce, separate, uniform, Answer, Det};
use super::field::{Atom, Base, Lin, Table, F};
use super::pieces::{split, Pieces};
use super::{entries_mod, mul_mod, num, var, Cmp, Env, C, CHECKED, I, J, K, P, S, T};
use crate::elimination::letters::Poly;

/// 端の行だけ違う成分の場所
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// $i=$ この番号
    First(i64),
    /// $i=n-$ この数
    Last(i64),
}

/// 計算した行列族の成分
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub pieces: Pieces,
    /// $(i,i+c)$ の成分のうち、端の行だけ違うもの: 場所, c, 式
    pub fix: Vec<(Place, i64, F)>,
    /// この大きさから成り立つ
    pub from: i64,
}

fn back(tab: &Table, f: &F) -> Option<F> {
    tab.put(f, P, &tab.letter(S)?)
}

fn term(tab: &Table, p: &Poly) -> T {
    T::Add(
        p.terms()
            .into_iter()
            .map(|(e, c)| {
                let mut l = vec![num(c)];
                for (k, d) in e.iter().enumerate().filter(|x| *x.1 > 0) {
                    let own = match tab.atom(k) {
                        Atom::Letter(v) => T::Var(v),
                        Atom::Power(b, v) => {
                            let base = match b {
                                Base::Minus => num(-1),
                                Base::Prime(p) => num(p),
                                Base::Poly(p) => term(tab, &p),
                            };
                            T::Pow(Box::new(base), Box::new(T::Var(v)))
                        }
                        Atom::Seq(n, l) => T::Seq(n, vec![linear(&l)]),
                    };
                    l.push(if *d == 1 { own } else { T::Pow(Box::new(own), Box::new(num(*d as i128))) });
                }
                T::Mul(l)
            })
            .collect(),
    )
}

fn linear(l: &Lin) -> T {
    T::Add(l.of.iter().map(|(v, c)| T::Mul(vec![num(*c as i128), var(v)])).chain([num(l.c as i128)]).collect())
}

/// 式を成分の式の形に
pub fn to_term(tab: &Table, f: &F) -> T {
    let up = term(tab, &f.p);
    if f.q.as_constant() == Some(1) { up } else { T::Mul(vec![up, T::Pow(Box::new(term(tab, &f.q)), Box::new(num(-1)))]) }
}

impl Shape {
    pub fn new(pieces: Pieces) -> Shape {
        Shape { pieces, fix: Vec::new(), from: 1 }
    }

    /// 成分の式から（分けられなければ None）
    pub fn of(tab: &Table, t: &T) -> Option<Shape> {
        let p = split(tab, &t.put(S, &var(P)))?;
        (p.low.is_some() && p.up.is_some() && p.band.iter().all(Option::is_some)).then_some(Shape::new(p))
    }

    pub fn entry(&self, tab: &Table) -> T {
        let p = &self.pieces;
        let diff = |c: i64| T::Add(vec![var(I), num(c as i128)]);
        let at = |f: &Option<F>| f.as_ref().map_or(num(0), |f| to_term(tab, f));
        let mut l: Vec<(C, T)> = self
            .fix
            .iter()
            .map(|(place, c, f)| {
                let row = match place {
                    Place::First(k) => num(*k as i128),
                    Place::Last(k) => T::Add(vec![var(S), num(-*k as i128)]),
                };
                (C::And(vec![C::Cmp(Cmp::Eq, var(I), row), C::Cmp(Cmp::Eq, var(J), diff(*c))]), to_term(tab, f))
            })
            .collect();
        for c in -p.w..=p.w {
            l.push((C::Cmp(Cmp::Eq, var(J), diff(c)), at(&p.band(c).cloned())));
        }
        l.push((C::Cmp(Cmp::Lt, var(J), var(I)), at(&p.low)));
        T::Cases(l, Some(Box::new(at(&p.up)))).put(P, &var(S))
    }

    /// 小さい大きさの全部の成分が、掛けた値などと合うか
    fn agrees(&self, tab: &Table, value: &dyn Fn(i64, &Env) -> Option<Vec<Vec<u64>>>) -> bool {
        let t = self.entry(tab);
        (self.from..=CHECKED).all(|n| {
            let at = Env::new(&[(S, n)]);
            let own = entries_mod(&t, n, n, &at);
            own.is_some() && own == value(n, &at)
        })
    }

    /// 成分の式の LaTeX
    pub fn latex(&self, tab: &Table, name: Name) -> String {
        let p = &self.pieces;
        let of = |f: &F| back(tab, f).map_or_else(|| "?".into(), |f| latex(tab, &f, name));
        if let (Some(f), true) = (uniform(tab, p), self.fix.is_empty()) {
            return of(f);
        }
        let n = name(S);
        let mut rows: Vec<(String, String)> = self
            .fix
            .iter()
            .map(|(place, c, f)| {
                let row = match place {
                    Place::First(k) => k.to_string(),
                    Place::Last(0) => n.clone(),
                    Place::Last(k) => format!("{n}-{k}"),
                };
                let col = match c {
                    0 => format!("i=j={row}"),
                    c => format!("i={row},\\ j=i{c:+}"),
                };
                (of(f), col)
            })
            .collect();
        let bands: Vec<String> = (-p.w..=p.w).map(|c| p.band(c).map_or_else(|| "?".into(), &of)).collect();
        let (low, up) = (p.low.as_ref().map_or_else(|| "?".into(), &of), p.up.as_ref().map_or_else(|| "?".into(), &of));
        // 対角が、上か下の式と同じなら、まとめる
        let joins = |f: &Option<F>| p.w == 0 && self.fix.is_empty() && f.as_ref().and_then(|f| super::det::index(tab, f)) == p.diagonal().and_then(|f| super::det::index(tab, f));
        let (with_low, with_up) = (joins(&p.low), joins(&p.up));
        if with_up || with_low {
            let (a, b) = if with_up { ((up, r"i\le j"), (low, "i>j")) } else { ((low, r"i\ge j"), (up, "i<j")) };
            rows.push((a.0, a.1.into()));
            rows.push((b.0, b.1.into()));
        } else {
            let same = |c: usize| p.w > 0 && c > 0 && bands[p.w as usize + c] == bands[p.w as usize - c] && !bands[p.w as usize + c].contains(['i', 'j']);
            rows.push((bands[p.w as usize].clone(), "i=j".into()));
            for c in 1..=p.w as usize {
                if same(c) {
                    rows.push((bands[p.w as usize + c].clone(), format!("|i-j|={c}")));
                } else {
                    rows.push((bands[p.w as usize + c].clone(), format!("j=i+{c}")));
                    rows.push((bands[p.w as usize - c].clone(), format!("j=i-{c}")));
                }
            }
            if low == up {
                rows.push((up, if p.w == 0 { r"i\ne j".into() } else { format!("|i-j|>{}", p.w) }));
            } else {
                let beyond = |x: &str, y: &str| if p.w == 0 { format!("{x}>{y}") } else { format!("{x}-{y}>{}", p.w) };
                rows.push((up, beyond("j", "i")));
                rows.push((low, beyond("i", "j")));
            }
        }
        format!(r"\begin{{cases}}{}\end{{cases}}", rows.iter().map(|(v, c)| format!("{v} & {c}")).collect::<Vec<_>>().join(r"\\"))
    }
}

/// 添字を替えた式 $f(a,b)$
fn at(tab: &Table, f: &F, a: &F, b: &F) -> Option<F> {
    let hold = tab.put(f, J, &tab.letter("#t")?)?;
    tab.put(&tab.put(&hold, I, a)?, "#t", b)
}

/// 積 AB
pub fn product(tab: &Table, a: &T, b: &T) -> Option<Shape> {
    let (x, y) = (Shape::of(tab, a)?.pieces, Shape::of(tab, b)?.pieces);
    let narrow = |p: &Pieces| Pieces::is_zero(tab, &p.low) && Pieces::is_zero(tab, &p.up);
    let turned = || slid(tab, &y.transpose(tab)?, &x.transpose(tab)?)?.pieces.transpose(tab).map(Shape::new);
    let ways: [&dyn Fn() -> Option<Shape>; 4] = [
        &|| (x.w == 0 && y.w == 0).then(|| dense(tab, &x, &y))?,
        &|| narrow(&y).then(|| slid(tab, &x, &y))?,
        &|| narrow(&x).then(turned)?,
        &|| banded(tab, &x, &y),
    ];
    let right = |out: &Shape| out.agrees(tab, &|n, at| {
        let (a, b) = (entries_mod(a, n, n, at)?, entries_mod(b, n, n, at)?);
        Some(times(&a, &b, at.modulus))
    });
    ways.iter().find_map(|w| w().filter(right))
}

/// 帯行列 y を右から: $C_{ij}=\sum_cX_{i,j-c}Y_{j-c,j}$。$j-c$ が 1〜n からはみ出す項が、式のままで 0 になるときだけ
fn slid(tab: &Table, x: &Pieces, y: &Pieces) -> Option<Shape> {
    let (i, j, n) = (tab.letter(I)?, tab.letter(J)?, tab.letter(P)?);
    let zero = tab.int(0);
    // X の (i, m)。m−i の範囲は side で決まっている
    let far = |up: bool, m: &F| at(tab, if up { x.up.as_ref()? } else { x.low.as_ref()? }, &i, m);
    for c in -y.w..=y.w {
        let f = y.band(c)?;
        // m = j−c がはみ出すのは、c>0 なら m ≤ 0（i の左）、c<0 なら m > n（i の右）
        for m in if c > 0 { 1 - c..=0 } else { 1..=-c } {
            let col = if c > 0 { tab.int(m as i128) } else { tab.add(&n, &tab.int(m as i128))? };
            if !tab.is_zero(&tab.mul(&far(c < 0, &col)?, &tab.put(f, I, &col)?)?) {
                return None;
            }
        }
    }
    let w = x.w + y.w;
    // (i, j) の成分。d = j−i が帯の中なら、X も帯か端の式のどちらかに決まる
    let cell = |d: Option<i64>, up: bool| -> Option<F> {
        let col = match d {
            Some(d) => tab.add(&i, &tab.int(d as i128))?,
            None => j.clone(),
        };
        (-y.w..=y.w).try_fold(zero.clone(), |s, c| {
            let m = tab.sub(&col, &tab.int(c as i128))?;
            let left = match d.map(|d| d - c) {
                Some(e) => match x.band(e) {
                    Some(f) => f.clone(),
                    None => far(e > 0, &m)?,
                },
                None => far(up, &m)?,
            };
            tab.add(&s, &tab.mul(&left, &tab.put(y.band(c)?, I, &m)?)?)
        })
    };
    let band = (-w..=w).map(|d| cell(Some(d), true).map(Some)).collect::<Option<_>>()?;
    let mut out = Pieces { w, low: Some(cell(None, false)?), up: Some(cell(None, true)?), band };
    out.shrink(tab);
    Some(Shape::new(out))
}

fn times(a: &[Vec<u64>], b: &[Vec<u64>], m: u64) -> Vec<Vec<u64>> {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).fold(0, |s, (x, row)| (s + mul_mod(*x, row[j], m)) % m)).collect()).collect()
}

/// 和 $\sum_kA_{ik}B_{kj}$ を、k が i・j のどちら側かで分けて閉じた形に
fn dense(tab: &Table, x: &Pieces, y: &Pieces) -> Option<Shape> {
    let (i, j, k, n) = (tab.letter(I)?, tab.letter(J)?, tab.letter(K)?, tab.letter(P)?);
    let one = tab.int(1);
    let side = |p: &Pieces, a: &F, b: &F, up: bool| at(tab, if up { p.up.as_ref()? } else { p.low.as_ref()? }, a, b);
    let diag = |p: &Pieces, a: &F| tab.put(p.diagonal()?, I, a);
    let sum = |f: F, lo: &F, hi: &F| tab.total(&f, K, lo, hi);
    let (before, after) = (|v: &F| tab.sub(v, &one), |v: &F| tab.add(v, &one));
    let cell = |parts: Vec<Option<F>>| tab.sum(&parts.into_iter().collect::<Option<Vec<_>>>()?);
    let mul = |a: Option<F>, b: Option<F>| tab.mul(&a?, &b?);
    let up = cell(vec![
        sum(mul(side(x, &i, &k, false), side(y, &k, &j, true))?, &one, &before(&i)?),
        mul(diag(x, &i), side(y, &i, &j, true)),
        sum(mul(side(x, &i, &k, true), side(y, &k, &j, true))?, &after(&i)?, &before(&j)?),
        mul(side(x, &i, &j, true), diag(y, &j)),
        sum(mul(side(x, &i, &k, true), side(y, &k, &j, false))?, &after(&j)?, &n),
    ])?;
    let low = cell(vec![
        sum(mul(side(x, &i, &k, false), side(y, &k, &j, true))?, &one, &before(&j)?),
        mul(side(x, &i, &j, false), diag(y, &j)),
        sum(mul(side(x, &i, &k, false), side(y, &k, &j, false))?, &after(&j)?, &before(&i)?),
        mul(diag(x, &i), side(y, &i, &j, false)),
        sum(mul(side(x, &i, &k, true), side(y, &k, &j, false))?, &after(&i)?, &n),
    ])?;
    let middle = cell(vec![
        sum(mul(side(x, &i, &k, false), side(y, &k, &i, true))?, &one, &before(&i)?),
        mul(diag(x, &i), diag(y, &i)),
        sum(mul(side(x, &i, &k, true), side(y, &k, &i, false))?, &after(&i)?, &n),
    ])?;
    Some(Shape::new(Pieces { w: 0, low: Some(low), up: Some(up), band: vec![Some(middle)] }))
}

/// 帯行列どうしの積（帯の外は 0）。i+a が 1〜n からはみ出す端の行は、別に書く
fn banded(tab: &Table, x: &Pieces, y: &Pieces) -> Option<Shape> {
    if [x, y].iter().any(|p| !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up)) {
        return None;
    }
    let w = x.w + y.w;
    if w > 6 {
        return None;
    }
    // (i, i+c): a を動かす和。`keep` で、はみ出す a を落とす
    let cell = |c: i64, row: &F, keep: &dyn Fn(i64) -> bool| -> Option<F> {
        (-x.w..=x.w).filter(|a| (c - a).abs() <= y.w && keep(*a)).try_fold(tab.int(0), |s, a| {
            let left = tab.put(x.band(a)?, I, row)?;
            let right = tab.put(y.band(c - a)?, I, &tab.add(row, &tab.int(a as i128))?)?;
            tab.add(&s, &tab.mul(&left, &right)?)
        })
    };
    let i = tab.letter(I)?;
    let band: Vec<Option<F>> = (-w..=w).map(|c| cell(c, &i, &|_| true).map(Some)).collect::<Option<_>>()?;
    let mut fix = Vec::new();
    for c in -w..=w {
        let general = band[(c + w) as usize].clone()?;
        for r in 1..=x.w {
            // 上から r 行目: i+a ≥ 1
            if r + c >= 1 {
                let row = tab.int(r as i128);
                let own = cell(c, &row, &|a| r + a >= 1)?;
                if own != tab.put(&general, I, &row)? {
                    fix.push((Place::First(r), c, own));
                }
            }
            // 下から r 行目（i = n−(r−1)）: i+a ≤ n
            if c < r {
                let row = tab.sub(&tab.letter(P)?, &tab.int(r as i128 - 1))?;
                let own = cell(c, &row, &|a| a < r)?;
                if own != tab.put(&general, I, &row)? {
                    fix.push((Place::Last(r - 1), c, own));
                }
            }
        }
    }
    let zero = tab.int(0);
    let mut pieces = Pieces { w, low: Some(zero.clone()), up: Some(zero.clone()), band };
    while pieces.w > 0 && pieces.band[0].as_ref() == Some(&zero) && pieces.band.last() == Some(&Some(zero.clone())) && !fix.iter().any(|f: &(Place, i64, F)| f.1.abs() == pieces.w) {
        pieces.band.pop();
        pieces.band.remove(0);
        pieces.w -= 1;
    }
    // 上の端と下の端の行が重ならない大きさから
    let from = if fix.is_empty() { 1 } else { 2 * x.w };
    Some(Shape { pieces, fix, from })
}

/// 逆行列（$\det\ne0$ のとき）
pub fn inverse(tab: &Table, t: &T) -> Option<Shape> {
    let p = Shape::of(tab, t)?.pieces;
    let ways: [&dyn Fn() -> Option<Shape>; 3] = [&|| woodbury(tab, &p), &|| chain(tab, &p), &|| tridiagonal(tab, &p)];
    ways.iter().find_map(|w| {
        w().filter(|s| {
            s.agrees(tab, &|n, at| {
                let mut m = entries_mod(t, n, n, at)?;
                invert(&mut m, at.modulus)
            })
        })
    })
}

fn invert(a: &mut [Vec<u64>], m: u64) -> Option<Vec<Vec<u64>>> {
    let n = a.len();
    let mut b: Vec<Vec<u64>> = (0..n).map(|i| (0..n).map(|j| u64::from(i == j)).collect()).collect();
    for c in 0..n {
        let r = (c..n).find(|r| a[*r][c] != 0)?;
        a.swap(r, c);
        b.swap(r, c);
        let inv = super::inv_mod(a[c][c], m)?;
        for k in 0..n {
            a[c][k] = mul_mod(a[c][k], inv, m);
            b[c][k] = mul_mod(b[c][k], inv, m);
        }
        for r in (0..n).filter(|r| *r != c) {
            let f = a[r][c];
            for k in 0..n {
                a[r][k] = (a[r][k] + m - mul_mod(f, a[c][k], m)) % m;
                b[r][k] = (b[r][k] + m - mul_mod(f, b[c][k], m)) % m;
            }
        }
    }
    Some(b)
}

/// $(E+UV^{\mathsf T})^{-1}=E^{-1}-E^{-1}U(I+V^{\mathsf T}E^{-1}U)^{-1}V^{\mathsf T}E^{-1}$
fn woodbury(tab: &Table, p: &Pieces) -> Option<Shape> {
    let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
    if p.w != 0 || low != up {
        return None;
    }
    let (us, vs) = separate(tab, low)?;
    let s = us.len();
    let row = |f: &F| tab.put(f, J, &tab.letter(I)?);
    let e = tab.sub(&row(p.diagonal()?)?, &row(low)?)?;
    if tab.is_zero(&e) || s > 3 || !tab.never_zero(&e.p, I, 1)? {
        return None;
    }
    let step = |f: &F, v: &str| tab.put(&row(f)?, I, &tab.letter(v)?);
    let ek = step(&e, K)?;
    // [M ∣ I] を掃き出す
    let mut m: Vec<Vec<F>> = (0..s)
        .map(|r| {
            (0..2 * s)
                .map(|t| {
                    if t >= s {
                        return Some(tab.int(i128::from(t - s == r)));
                    }
                    let f = tab.div(&tab.mul(&step(&us[t], K)?, &step(&vs[r], K)?)?, &ek)?;
                    tab.add(&tab.total(&f, K, &tab.int(1), &tab.letter(P)?)?, &tab.int(i128::from(r == t)))
                })
                .collect::<Option<Vec<F>>>()
        })
        .collect::<Option<_>>()?;
    if reduce(tab, &mut m)?.iter().any(|c| *c >= s) {
        return None;
    }
    let mut off = tab.int(0);
    for r in 0..s {
        for t in 0..s {
            off = tab.sub(&off, &tab.mul(&tab.mul(&us[r], &m[r][s + t])?, &vs[t])?)?;
        }
    }
    off = tab.div(&off, &tab.mul(&e, &step(&e, J)?)?)?;
    let middle = tab.add(&row(&off)?, &tab.div(&tab.int(1), &e)?)?;
    Some(Shape::new(Pieces { w: 0, low: Some(off.clone()), up: Some(off), band: vec![Some(middle)] }))
}

/// $A_{ik}A_{jj}=A_{ij}A_{jk}$（$i<j<k$ と $i>j>k$）なら、逆行列は三重対角で、隣り合う 2 次の小行列の逆から決まる
fn chain(tab: &Table, p: &Pieces) -> Option<Shape> {
    let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
    if p.w != 0 {
        return None;
    }
    let (i, j, k) = (tab.letter(I)?, tab.letter(J)?, tab.letter(K)?);
    let d = |v: &F| tab.put(p.diagonal()?, I, v);
    for f in [low, up] {
        if tab.mul(&at(tab, f, &i, &k)?, &d(&j)?)? != tab.mul(&at(tab, f, &i, &j)?, &at(tab, f, &j, &k)?)? {
            return None;
        }
    }
    let next = tab.add(&i, &tab.int(1))?;
    let (here, there) = (d(&i)?, d(&next)?);
    let (above, below) = (at(tab, up, &i, &next)?, at(tab, low, &next, &i)?);
    let det = tab.sub(&tab.mul(&here, &there)?, &tab.mul(&above, &below)?)?;
    if tab.is_zero(&det) || !tab.never_zero(&here.p, I, 1)? || !tab.never_zero(&det.p, I, 1)? {
        return None;
    }
    let back = |f: &F| tab.shift(f, I, -1);
    // {i−1, i} の小行列の (2,2)、{i, i+1} の小行列の (1,1)
    let (first, last) = (tab.div(&there, &det)?, back(&tab.div(&here, &det)?)?);
    let middle = tab.sub(&tab.add(&first, &last)?, &tab.div(&tab.int(1), &here)?)?;
    let right = tab.neg(&tab.div(&above, &det)?);
    let left = back(&tab.neg(&tab.div(&below, &det)?))?;
    let n = tab.letter(P)?;
    let mut fix = Vec::new();
    for (place, row, f) in [(Place::First(1), tab.int(1), &first), (Place::Last(0), n, &last)] {
        let own = tab.put(f, I, &row)?;
        if tab.put(&middle, I, &row).as_ref() != Some(&own) {
            fix.push((place, 0, own));
        }
    }
    let zero = tab.int(0);
    let mut pieces = Pieces { w: 1, low: Some(zero.clone()), up: Some(zero.clone()), band: vec![Some(left.clone()), Some(middle.clone()), Some(right.clone())] };
    if tab.is_zero(&left) && tab.is_zero(&right) {
        pieces = Pieces { w: 0, low: Some(zero.clone()), up: Some(zero), band: vec![Some(middle)] };
    }
    Some(Shape { pieces, from: if fix.is_empty() { 1 } else { 2 }, fix })
}

/// 係数が番号によらない三重対角: $\theta_k$ を k 次の行列式として $(-b)^{j-i}\theta_{i-1}\theta_{n-j}/\theta_n$
fn tridiagonal(tab: &Table, p: &Pieces) -> Option<Shape> {
    if p.w != 1 || !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    let (a, b, c) = (p.band(0)?, p.band(1)?, p.band(-1)?);
    if [a, b, c].iter().any(|f| tab.uses(f, I) || tab.uses(f, P)) {
        return None;
    }
    let theta = super::det::constant(tab, a, &tab.mul(b, c)?, a)?;
    let of = |l: Lin| tab.put(&theta, S, &tab.of_lin(&l)?);
    let whole = of(Lin::var(P))?;
    let half = |f: &F, x: &str, y: &str| {
        let power = tab.power(&tab.neg(f), &Lin { of: [(y.to_string(), 1), (x.to_string(), -1)].into(), c: 0 })?;
        let ends = tab.mul(&of(Lin::shifted(x, -1))?, &of(Lin { of: [(P.to_string(), 1), (y.to_string(), -1)].into(), c: 0 })?)?;
        tab.div(&tab.mul(&power, &ends)?, &whole)
    };
    let (up, low) = (half(b, I, J)?, half(c, J, I)?);
    let middle = tab.put(&up, J, &tab.letter(I)?)?;
    Some(Shape::new(Pieces { w: 0, low: Some(low), up: Some(up), band: vec![Some(middle)] }))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Rank {
    /// $\min(n,s)$
    Min(i64),
    /// どの n でも n
    Full,
    /// この大きさから s（小さい所では、左上の小行列の階数がもっと小さい）
    From(i64, i64),
    /// s 以下（下の端は確かめていない）
    AtMost(i64),
    /// 行列式が 0 でないときだけ n
    Unless,
}

/// 階数
pub fn rank(tab: &Table, t: &T, det: Option<&Det>) -> Option<Rank> {
    let p = split(tab, &t.put(S, &var(P)))?;
    if let Some((us, _)) = uniform(tab, &p).and_then(|f| separate(tab, f)) {
        let s = us.len() as i64;
        // 左上の小行列は大きさによらないので、階数 s の小行列が 1 つあれば、それより大きい n でも s
        let nested = !t.uses(S);
        let mut left = Vec::new();
        t.letters(&mut left);
        let plain = left.iter().all(|v| [I, J].contains(&v.as_str())) && !t.any(&|t| matches!(t, T::Seq(..)));
        let same = || (1..=CHECKED.max(s + 1)).all(|n| entries_mod(t, n, n, &Env::new(&[])).is_some_and(|m| rank_mod(m, super::det::PRIME) as i64 == n.min(s)));
        if !(nested && plain) {
            return Some(Rank::AtMost(s));
        }
        let full = || (1..=CHECKED.max(s + 1)).find(|n| entries_mod(t, *n, *n, &Env::new(&[])).is_some_and(|m| rank_mod(m, super::det::PRIME) as i64 == s));
        return Some(if same() { Rank::Min(s) } else { full().map_or(Rank::AtMost(s), |n| Rank::From(s, n)) });
    }
    let d = det.filter(|d| d.rule.proved() && d.from == 1)?;
    let Answer::Closed(h) = &d.answer else { return Some(Rank::Unless) };
    let own = tab.letters(&h.f).iter().all(|v| v == S);
    let sure = h.prods.iter().all(|p| match p {
        super::closed::Prod::Single { from, f } => tab.letters(f).iter().all(|v| v == K) && tab.never_zero(&f.p, K, *from) == Some(true),
        // Π φ(k) は 0 にならない
        super::closed::Prod::Divisors(f) => tab.letter(K).as_ref() == Some(f),
        super::closed::Prod::Grid(f) => f.p.as_constant().is_some_and(|c| c != 0),
        super::closed::Prod::Pairs(_) | super::closed::Prod::Doubled(_) => false,
    }) && h.tri.iter().all(|(b, _)| !matches!(b, Base::Poly(_)));
    Some(if own && sure && tab.never_zero(&h.f.p, S, 1) == Some(true) { Rank::Full } else { Rank::Unless })
}

pub fn rank_mod(mut a: Vec<Vec<u64>>, m: u64) -> usize {
    let mut r = 0;
    for c in 0..a.first().map_or(0, Vec::len) {
        let Some(k) = (r..a.len()).find(|k| a[*k][c] != 0) else { continue };
        a.swap(r, k);
        let Some(inv) = super::inv_mod(a[r][c], m) else { continue };
        let top = a[r].clone();
        for row in a.iter_mut().skip(r + 1) {
            let f = mul_mod(row[c], inv, m);
            for (x, y) in row.iter_mut().zip(&top) {
                *x = (*x + m - mul_mod(f, *y, m)) % m;
            }
        }
        r += 1;
    }
    r
}

/// トレース（和が閉じた形になるとき）
pub fn trace(tab: &Table, t: &T) -> Option<F> {
    let p = split(tab, &t.put(S, &var(P)))?;
    summed(tab, p.diagonal()?, &[])
}

fn summed(tab: &Table, diagonal: &F, fix: &[(Place, i64, F)]) -> Option<F> {
    let f = tab.put(diagonal, I, &tab.letter(K)?)?;
    let mut out = tab.total(&f, K, &tab.int(1), &tab.letter(P)?)?;
    // 端の行だけ違う分
    for (place, _, own) in fix.iter().filter(|x| x.1 == 0) {
        let row = match place {
            Place::First(k) => tab.int(*k as i128),
            Place::Last(k) => tab.sub(&tab.letter(P)?, &tab.int(*k as i128))?,
        };
        out = tab.add(&out, &tab.sub(own, &tab.put(diagonal, I, &row)?)?)?;
    }
    back(tab, &out)
}

impl Shape {
    /// トレース（大きさ [`Shape::from`] から）
    pub fn trace(&self, tab: &Table) -> Option<F> {
        summed(tab, self.pieces.diagonal()?, &self.fix)
    }
}

/// 2 つの行列族を比べる
#[derive(Debug, Clone, PartialEq)]
pub enum Same {
    /// どの n でも等しい
    Yes,
    /// この大きさの、この成分が違う
    No { n: i64, i: i64, j: i64 },
    /// 決められない（この大きさまでは等しい）
    Upto(i64),
}

/// 成分の式の形が、対角の下・近く・上のどこでも同じか
pub fn alike(tab: &Table, a: &T, b: &T) -> Option<bool> {
    let (x, y) = (Shape::of(tab, a)?.pieces, Shape::of(tab, b)?.pieces);
    let w = x.w.max(y.w);
    let band = |p: &Pieces, c: i64| match p.band(c) {
        Some(f) => Some(f.clone()),
        None => tab.put(if c > 0 { p.up.as_ref()? } else { p.low.as_ref()? }, J, &tab.of_lin(&Lin::shifted(I, c))?),
    };
    Some(x.low == y.low && x.up == y.up && (-w..=w).all(|c| band(&x, c).is_some() && band(&x, c) == band(&y, c)))
}

/// 対角も 0 の三角行列か（大きさ n なら、n 乗すると 0）
pub fn nilpotent(tab: &Table, t: &T) -> bool {
    Shape::of(tab, t).is_some_and(|s| {
        let p = &s.pieces;
        let side = |f: &Option<F>, sign: i64| Pieces::is_zero(tab, f) && (0..=p.w).all(|c| p.band(sign * c).is_some_and(|f| tab.is_zero(f)));
        side(&p.low, -1) || side(&p.up, 1)
    })
}

/// `from`: 大きさの仮定
pub fn same(tab: &Table, a: &T, b: &T, from: i64) -> Same {
    let mut upto = 0;
    'sizes: for n in from..=CHECKED.max(from + 2) {
        let at = Env::new(&[(S, n)]);
        for i in 1..=n {
            for j in 1..=n {
                let at = at.clone().with(I, i).with(J, j);
                match (a.residue(&at), b.residue(&at)) {
                    (Some(x), Some(y)) if x != y => return Same::No { n, i, j },
                    (Some(_), Some(_)) => {}
                    _ => break 'sizes,
                }
            }
        }
        upto = n;
    }
    // 等しいと言うのは、式の形がそろったときだけ
    if upto >= CHECKED && alike(tab, a, b) == Some(true) { Same::Yes } else { Same::Upto(upto) }
}
