//! 帯の幅が 2 以上の行列と、端の行・列だけ違う行列の行列式（文書 37 の LN9）。どれも証明のある規則:
//!
//! - [`toeplitz`]: 帯の 1 本ずつが番号によらない行列。置換の和を行ごとに作ると、途中の様子は「列の窓のどこを使ったか」だけで決まる（r 通り）。
//!   $D_n$ は r 次の行列のべきの 1 つの成分なので、r 次以下の係数の一定な漸化式を満たす。短い漸化式は、続けて r 個で成り立てば、いつも成り立つ
//! - [`edged`]: 端の条件（$i=1$・$j=n$ など）を外した行列との違いが、端の l 本の行・列だけにあること・三重対角の角・縁の付いた対角行列

use super::det::{bases, fit, index, product_from, recurrence, separate, uniform, Answer, Det, Rule};
use super::closed::{product, Product, H};
use super::field::{Lin, Table, F};
use super::pieces::{resolve, split, Pieces, Region};
use super::{num, var, Cmp, C, I, J, K, P, S, T};

/// 途中の様子の数の上限（成分に文字があるときは、少なく）
const STATES: usize = 20;
const LETTERED: usize = 6;

/// 帯の行列の $D_0,\dots,D_{count}$ と、様子の数 r
fn values(tab: &Table, below: usize, above: usize, a: &[F], count: usize) -> Option<(Vec<F>, usize)> {
    let width = below + above;
    // 使った列の窓（below 個を使っている）
    let states: Vec<u32> = (0u32..1 << width).filter(|s| s.count_ones() as usize == below).collect();
    let start = states.iter().position(|s| *s == (1 << below) - 1)?;
    let mut v = vec![tab.int(0); states.len()];
    v[start] = tab.int(1);
    let mut out = vec![tab.int(1)];
    for _ in 0..count {
        let mut next = vec![tab.int(0); states.len()];
        for (s, x) in states.iter().zip(&v).filter(|x| !tab.is_zero(x.1)) {
            for c in (0..=width).filter(|c| s >> c & 1 == 0 && !tab.is_zero(&a[*c])) {
                let t = s | 1 << c;
                // 窓から出る列は、使い終わっていないといけない
                if t & 1 == 0 {
                    continue;
                }
                let k = states.iter().position(|u| *u == t >> 1)?;
                let own = tab.mul(x, &a[c])?;
                let own = if (s >> c).count_ones() % 2 == 1 { tab.neg(&own) } else { own };
                next[k] = tab.add(&next[k], &own)?;
            }
        }
        v = next;
        out.push(v[start].clone());
    }
    Some((out, states.len()))
}

/// 値 `d`（$D_0$ から）が満たす、いちばん短い漸化式 $D_k=\sum_jc_jD_{k-j}$。r 次の漸化式を満たすことは分かっているとき
fn shortest(tab: &Table, d: &[F], r: usize) -> Option<Vec<F>> {
    (0..=r).find_map(|m| {
        // m 個の未知数を、k = m, …, m+r−1 の全部で
        let mut rows: Vec<Vec<F>> = (m..m + r).map(|k| (1..=m).map(|j| d.get(k - j).cloned()).chain([d.get(k).cloned()]).collect::<Option<_>>()).collect::<Option<_>>()?;
        let pivots = super::det::reduce(tab, &mut rows)?;
        // 右辺に軸があれば、合わない。軸が足りなければ、もっと短いものがあった
        (pivots.len() == m && !pivots.contains(&m)).then(|| (0..m).map(|k| rows[k][m].clone()).collect())
    })
}

/// 閉じた式 f(n) が漸化式を満たすか
pub fn follows(tab: &Table, f: &F, c: &[F]) -> Option<bool> {
    let sum = c.iter().enumerate().try_fold(tab.int(0), |s, (j, c)| tab.add(&s, &tab.mul(c, &tab.shift(f, S, -(j as i64) - 1)?)?))?;
    Some(sum == *f)
}

pub(super) fn toeplitz(tab: &Table, p: &Pieces) -> Option<Det> {
    if p.w < 1 || !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    let bands: Vec<&F> = (-p.w..=p.w).map(|c| p.band(c)).collect::<Option<_>>()?;
    if bands.iter().any(|f| [I, J, P, S].iter().any(|v| tab.uses(f, v))) {
        return None;
    }
    let reach = |sign: i64| (1..=p.w).rev().find(|c| p.band(sign * c).is_some_and(|f| !tab.is_zero(f))).unwrap_or(0) as usize;
    let (below, above) = (reach(-1), reach(1));
    if below == 0 || above == 0 {
        return None;
    }
    let a: Vec<F> = (-(below as i64)..=above as i64).map(|c| p.band(c).cloned()).collect::<Option<_>>()?;
    let r = (1..=below).try_fold(1usize, |s, k| s.checked_mul(above + k).map(|s| s / k))?;
    let numbers = a.iter().all(|f| tab.number(f).is_some());
    if r > if numbers { STATES } else { LETTERED } {
        return None;
    }
    let (d, r) = values(tab, below, above, &a, 2 * r + 2)?;
    let c = shortest(tab, &d, r)?;
    let m = c.len();
    let rule = Rule::Band(r);
    // 値そのものか、隣との比が n の式なら、漸化式に入れて確かめる
    let along = |v: &dyn Fn(usize) -> Option<F>| (1..d.len()).map(|k| Some((k as i64, v(k)?))).collect::<Option<Vec<(i64, F)>>>();
    let list = bases(tab, &[&tab.power(&tab.int(-1), &Lin::var(K))?])?;
    let direct = || -> Option<H> { Some(H::of(tab.put(&fit(tab, &along(&|k| Some(d[k].clone()))?, &list)?, K, &tab.letter(S)?)?)) };
    let ratio = || -> Option<H> {
        let q = fit(tab, &along(&|k| tab.div(&d[k], &d[k - 1]))?, &list)?;
        product_from(tab, &q, 1)
    };
    for h in [direct(), ratio()].into_iter().flatten() {
        let plain = h.prods.is_empty() && h.tri.is_empty() && h.fact == 0 && h.sup == 0;
        if plain && follows(tab, &h.f, &c) == Some(true) && (0..=m).all(|k| tab.at(&h.f, S, k as i64).as_ref() == Some(&d[k])) {
            return Some(Det { answer: Answer::Closed(h), from: 1, rule });
        }
    }
    Some(Det { answer: Answer::Linear { c, first: d[..m].to_vec() }, from: 1, rule })
}

/// 端の条件
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    Top,
    Left,
    Bottom,
    Right,
}

/// 端の行・列だけを選ぶ条件なら、その行・列と、端で成り立つか
fn edge(c: &C) -> Option<(Line, bool)> {
    let side = |t: &T| match t { T::Var(v) if v == I => Some(true), T::Var(v) if v == J => Some(false), _ => None };
    let one = |t: &T, k: i128| *t == num(k);
    let last = |t: &T| *t == var(S);
    let first = |row| if row { Line::Top } else { Line::Left };
    let end = |row| if row { Line::Bottom } else { Line::Right };
    let C::Cmp(rel, a, b) = c else { return None };
    match rel {
        Cmp::Eq | Cmp::Ne => {
            let (row, k) = side(a).map(|s| (s, b)).or_else(|| side(b).map(|s| (s, a)))?;
            let line = if one(k, 1) { first(row) } else if last(k) { end(row) } else { return None };
            Some((line, *rel == Cmp::Eq))
        }
        // i<2・i≤1（端で真）、1<i・2≤i（端で偽）、i<n、n≤i
        Cmp::Lt | Cmp::Le => {
            let strict = *rel == Cmp::Lt;
            if let Some(row) = side(a) {
                if one(b, if strict { 2 } else { 1 }) { return Some((first(row), true)); }
                if strict && last(b) { return Some((end(row), false)); }
            }
            let row = side(b)?;
            if one(a, if strict { 1 } else { 2 }) { return Some((first(row), false)); }
            (!strict && last(a)).then(|| (end(row), true))
        }
    }
}

/// 端の条件のうち `drop` のものを、端でないとして外した式。見つけた端を `found` に
fn inner(t: &T, drop: &dyn Fn(Line) -> bool, found: &mut Vec<Line>) -> T {
    fn cond(c: &C, drop: &dyn Fn(Line) -> bool, found: &mut Vec<Line>) -> C {
        if let Some((line, at)) = edge(c).filter(|e| drop(e.0)) {
            if !found.contains(&line) {
                found.push(line);
            }
            return if at { C::Or(Vec::new()) } else { C::And(Vec::new()) };
        }
        match c {
            C::And(l) => C::And(l.iter().map(|c| cond(c, drop, found)).collect()),
            C::Or(l) => C::Or(l.iter().map(|c| cond(c, drop, found)).collect()),
            C::Not(c) => C::Not(Box::new(cond(c, drop, found))),
            c => c.clone(),
        }
    }
    match t {
        T::Add(l) => T::Add(l.iter().map(|t| inner(t, drop, found)).collect()),
        T::Mul(l) => T::Mul(l.iter().map(|t| inner(t, drop, found)).collect()),
        T::Cases(l, e) => T::Cases(l.iter().map(|(c, t)| (cond(c, drop, found), inner(t, drop, found))).collect(), e.as_ref().map(|t| Box::new(inner(t, drop, found)))),
        t => t.clone(),
    }
}

/// 端の行・列だけ違う行列。答えの候補（呼ぶ側が、小さい n の値と照らし合わせる）
pub(super) fn edged(tab: &Table, t: &T) -> Vec<Det> {
    let mut lines = Vec::new();
    let base = inner(t, &|_| true, &mut lines);
    if lines.is_empty() {
        return Vec::new();
    }
    lines.sort();
    let mut out = Vec::new();
    let Some(p) = split(tab, &base.put(S, &var(P))) else { return out };
    // 端の l 本を除けば、階数は s 以下
    if let Some((us, _)) = uniform(tab, &p).and_then(|f| separate(tab, f)) {
        let s = us.len() + lines.len();
        out.push(Det { answer: Answer::Closed(H::of(tab.int(0))), from: s as i64 + 1, rule: Rule::Edges(us.len(), lines.len()) });
    }
    let far = |l: &Line| matches!(l, Line::Bottom | Line::Right);
    // 上と左の端だけに: 番号を逆から数える
    let flip = |t: &T| {
        let back = |v: &str| T::Add(vec![var(S), num(1), T::Mul(vec![num(-1), var(v)])]);
        t.put(I, &back("#t")).put(J, &back(J)).put("#t", &var(I))
    };
    let near = !lines.iter().any(far);
    if near {
        out.extend(corner(tab, t, &p, 0).into_iter().chain(arrow(tab, t, &p)));
    } else if lines.iter().all(far) {
        out.extend(corner(tab, t, &p, 1));
        // 端の値は、もとの式の番号を替えて読む
        if let Some(q) = split(tab, &flip(&base).put(S, &var(P))) {
            out.extend(arrow(tab, &flip(t), &q));
        }
    }
    out
}

/// 端の成分 `(a, b)`（番号の式）。もう一方の端の条件は、成り立たないとして
fn cell(tab: &Table, t: &T, a: &T, b: &T, region: Region) -> Option<F> {
    let hold = t.put(I, &var("#t")).put(J, b).put("#t", a).put(S, &var(P));
    resolve(tab, &hold, region)
}

/// 三重対角で、$(1,1)$（`end` が 0）か $(n,n)$ の成分だけ違う
fn corner(tab: &Table, t: &T, p: &Pieces, end: u8) -> Option<Det> {
    if p.w != 1 || !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    let a = index(tab, p.diagonal()?)?;
    let b = tab.mul(&tab.shift(&index(tab, p.band(1)?)?, K, -1)?, &index(tab, p.band(-1)?)?)?;
    if [&a, &b].iter().any(|f| tab.uses(f, P)) {
        return None;
    }
    if end == 0 {
        let own = cell(tab, t, &num(1), &num(1), Region::Band(0))?;
        let (answer, from) = recurrence(tab, &a, &b, &own)?;
        return Some(Det { answer, from, rule: Rule::Corner });
    }
    // D'_n = e(n)D_{n−1} − b(n)D_{n−2}
    let own = cell(tab, t, &var(S), &var(S), Region::Band(0))?;
    let (Answer::Closed(h), 1) = recurrence(tab, &a, &b, &tab.at(&a, K, 1)?)? else { return None };
    if !h.prods.is_empty() || !h.tri.is_empty() || h.fact != 0 || h.sup != 0 {
        return None;
    }
    let last = tab.put(&b, K, &tab.letter(S)?)?;
    let own = tab.put(&own, P, &tab.letter(S)?)?;
    let f = tab.sub(&tab.mul(&own, &tab.shift(&h.f, S, -1)?)?, &tab.mul(&last, &tab.shift(&h.f, S, -2)?)?)?;
    Some(Det { answer: Answer::Closed(H::of(f)), from: 2, rule: Rule::Corner })
}

/// 1 行目と 1 列目のほかは対角行列: $\det=\prod_{k\ge2}d_k\cdot\left(\alpha-\sum_{k\ge2}\frac{r_kc_k}{d_k}\right)$
fn arrow(tab: &Table, t: &T, p: &Pieces) -> Option<Det> {
    if p.w != 0 || !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    let d = index(tab, p.diagonal()?)?;
    if tab.is_zero(&d) || tab.never_zero(&d.p, K, 2) != Some(true) {
        return None;
    }
    let corner = cell(tab, t, &num(1), &num(1), Region::Band(0))?;
    // (1, k) は対角の上、(k, 1) は下。1 < k を使えるように、k = 行（列）の番号のまま読む
    let line = |a: &T, b: &T, region| cell(tab, t, a, b, region).and_then(|f| index(tab, &f));
    let row = line(&num(1), &var(J), Region::Up(0))?;
    let col = line(&var(I), &num(1), Region::Low(0))?;
    let term = tab.div(&tab.mul(&row, &col)?, &d)?;
    let sum = tab.total(&term, K, &tab.int(2), &tab.letter(S)?)?;
    let Product::Is(h) = product(tab, &d, 2)? else { return None };
    let h = h.mul(tab, &H::of(tab.sub(&corner, &sum)?))?;
    Some(Det { answer: Answer::Closed(h), from: 1, rule: Rule::Arrow })
}
