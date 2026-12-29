//! 順序統計量 $X_{(k)}$（並び $X_1,\dots,X_n$ の小さいほうから $k$ 番目）と、独立な乱数の最大・最小の平均・分散・確率。
//!
//! - 届く文 `X_((2))`（$X_{(2)}$。$X_2$ は `X_2`・`X_(2)`）を、宣言の行を見て `@ranked(2,X_1,X_2,X_3)` に直す（[`written`]。[`super::sheet`] が呼ぶ）。
//!   何個の中の $k$ 番目かが宣言から決まらなければ、理由を言って断る（2 番目に引いた $X_2$ とは読まない）
//! - 値は番号で引く節 [`RANK`]（同じ標本の番号で全部を引いて並べた $k$ 番目）
//!
//! # 平均は、もとの乱数 1 つの重みつきの平均
//!
//! 続いた値の独立同分布なら、$X_{(k)}$ の密度は $n\binom{n-1}{k-1}F^{k-1}(1-F)^{n-k}f$ なので、
//! $E[g(X_{(k)})]=E\!\left[g(X)\,n\tbinom{n-1}{k-1}F(X)^{k-1}(1-F(X))^{n-k}\right]$。分布の違う独立な乱数の最大は $\sum_iE[g(X_i)\prod_{j\ne i}F_j(X_i)]$。
//! どちらも、乱数 1 つの平均の道（[`super::expect`]）がそのまま積分する。離散なら、分布関数の差で値ごとの確率にして足す。
//! 確率は $P(X_{(k)}\le t)=I_{F(t)}(k,n-k+1)$（正則化した不完全ベータ関数）

use fieldnum::dist::Dist;

use super::expect::{atoms_of, opened, Failure, How, Terms};
use super::*;
use crate::views::matching;

/// 節: [`RANK`], 表の番号, 小さいほうから何番目か, 0, 0, 0, 標本の番号
pub(super) const RANK: usize = 30;

/// 式に開くときの、最大・最小の項の数の目安
const TREE: f64 = 300.0;

/// 並べる乱数（種類・母数・種・名前・番号）
pub(super) type Drawn = Vec<[f64; 6]>;

/// 節の値
pub(super) fn at(list: &Drawn, k: usize, sample: f64) -> f64 {
    let mut v: Vec<f64> = list.iter().map(|d| rand_at_real(&[d[0], d[1], d[2], d[3], d[4], d[5], sample])).collect();
    if v.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v.get(k.wrapping_sub(1)).copied().unwrap_or(f64::NAN)
}

/// 独立な乱数の並びの、小さいほうから `k` 番目
#[derive(Debug, Clone, PartialEq)]
struct Pick {
    from: Vec<Expr>,
    k: usize,
}

fn is_rank(e: &Expr) -> bool {
    matches!(e, Expr::Call(Func::RandAt, a) if a[0] == num(RANK as f64))
}

/// 式に、順序統計量の節があるか
pub(super) fn has(e: &Expr) -> bool {
    let mut found = false;
    walk(e, &mut |n| {
        found |= is_rank(n);
        found
    });
    found
}

/// 同じ種類の max・min の入れ子の中身
fn flat(e: &Expr, f: Func, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(g, args) if *g == f => args.iter().for_each(|a| flat(a, f, out)),
        e => out.push(e.clone()),
    }
}

/// 節か、別々の乱数だけの max・min なら、その並び
fn pick_of(e: &Expr) -> Option<Pick> {
    match e {
        Expr::Call(Func::RandAt, a) if is_rank(e) => {
            let (Expr::Num(id), Expr::Num(k)) = (&a[1], &a[2]) else { return None };
            let t = table(*id as u64)?;
            let Table::Picked(list) = &*t else { return None };
            let from = list.iter().map(|d| rand_node(d.iter().map(|v| num(*v)).chain([a[6].clone()]).collect())).collect();
            Some(Pick { from, k: *k as usize })
        }
        Expr::Call(f @ (Func::Max | Func::Min), _) => {
            let mut from = Vec::new();
            flat(e, *f, &mut from);
            let apart = (1..from.len()).all(|k| !from[..k].contains(&from[k]));
            (from.len() > 1 && apart && from.iter().all(|d| is_draw(d))).then(|| Pick { k: if *f == Func::Max { from.len() } else { 1 }, from })
        }
        _ => None,
    }
}

/// 式の中の並び（重なりなし。外側から）
fn picks(e: &Expr) -> Vec<(Expr, Pick)> {
    let mut out: Vec<(Expr, Pick)> = Vec::new();
    walk(e, &mut |n| match pick_of(n) {
        Some(p) => {
            if !out.iter().any(|o| o.0 == *n) {
                out.push((n.clone(), p));
            }
            true
        }
        None => is_draw(n),
    });
    out
}

/// 同じ分布か（種類と母数）
fn alike(from: &[Expr]) -> bool {
    let law = |e: &Expr| if let Expr::Call(_, a) = e { a[..3].to_vec() } else { Vec::new() };
    from.iter().all(|d| law(d) == law(&from[0]))
}

/// 範囲の中での、分布関数と上の裾の式（範囲の外は、密度が 0 なので見ない）
fn inside(node: &Expr, v: &Expr) -> Option<(Expr, Expr)> {
    match law_of_node(node).map(|l| l.0) {
        Some(Dist::Uniform { a, b }) => {
            let part = |e: Expr| if b - a == 1.0 { e } else { div(e, num(b - a)) };
            Some((part(if a == 0.0 { v.clone() } else { sub(v.clone(), num(a)) }), part(sub(num(b), v.clone()))))
        }
        Some(Dist::Exp { rate }) => {
            let e = call(Func::Exp, vec![mul(num(-rate), v.clone())]);
            Some((sub(num(1.0), e.clone()), e))
        }
        _ => Some((cdf(node, v.clone(), false)?, tail(node, v.clone(), true)?)),
    }
}

fn power(e: Expr, k: usize) -> Option<Expr> {
    match k {
        0 => None,
        1 => Some(e),
        k => Some(bin(BinOp::Pow, e, num(k as f64))),
    }
}

/// 二項係数
fn choose(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |c, j| (c * (n - j) as f64 / (j + 1) as f64).round())
}

impl Pick {
    fn smooth(&self) -> bool {
        self.from.iter().all(|d| atoms_of(d).is_none())
    }

    /// $E[g(R)]=\sum_iE[g(X_i)w_i(X_i)]$ の、乱数と重み（続いた値だけ）
    fn weights(&self) -> Option<Vec<(Expr, Expr)>> {
        let n = self.from.len();
        if !self.smooth() {
            return None;
        }
        if alike(&self.from) {
            let x = &self.from[0];
            let (f, up) = inside(x, x)?;
            let c = n as f64 * choose(n - 1, self.k - 1);
            let all = [Some(num(c)), power(f, self.k - 1), power(up, n - self.k)];
            return Some(vec![(x.clone(), all.into_iter().flatten().reduce(mul)?)]);
        }
        let most = match self.k {
            1 => false,
            k if k == n => true,
            _ => return None,
        };
        (0..n)
            .map(|i| {
                let x = &self.from[i];
                let others = (0..n).filter(|j| *j != i).map(|j| if most { cdf(&self.from[j], x.clone(), false) } else { tail(&self.from[j], x.clone(), true) });
                Some((x.clone(), others.collect::<Option<Vec<_>>>()?.into_iter().reduce(mul)?))
            })
            .collect()
    }

    /// $P(R\le t)$（`strict` なら $P(R<t)$）
    fn below(&self, t: &Expr, strict: bool) -> Option<Expr> {
        let n = self.from.len();
        if alike(&self.from) {
            let f = cdf(&self.from[0], t.clone(), strict)?;
            return Some(match self.k {
                1 => sub(num(1.0), power(sub(num(1.0), f), n)?),
                k if k == n => power(f, n)?,
                k => call(Func::BetaReg, vec![f, num(k as f64), num((n - k + 1) as f64)]),
            });
        }
        match self.k {
            1 => Some(sub(num(1.0), self.from.iter().map(|d| tail(d, t.clone(), !strict)).collect::<Option<Vec<_>>>()?.into_iter().reduce(mul)?)),
            k if k == n => self.from.iter().map(|d| cdf(d, t.clone(), strict)).collect::<Option<Vec<_>>>()?.into_iter().reduce(mul),
            _ => None,
        }
    }

    /// 離散の並びの、値ごとの確率
    fn atoms(&self, params: &Params) -> Option<Vec<(f64, f64)>> {
        let mut values: Vec<f64> = Vec::new();
        for d in &self.from {
            values.extend(atoms_of(d)?.into_iter().filter(|a| a.1 > 0.0).map(|a| a.0));
        }
        values.sort_by(f64::total_cmp);
        values.dedup();
        let mut last = 0.0;
        let mut out = Vec::with_capacity(values.len());
        for v in values {
            let now = constant(&self.below(&num(v), false)?, params)?;
            out.push((v, now - last));
            last = now;
        }
        // 限りなくある値の残りは、10⁻¹² より小さくなるまで並べてある（そうでなければ使わない）
        ((last - 1.0).abs() < 1e-12).then_some(out)
    }

    /// 最大・最小だけの式（項が多すぎれば `None`）
    fn tree(&self) -> Option<Expr> {
        let (n, k) = (self.from.len(), self.k);
        if k > 1 && k < n && choose(n, k) * k as f64 > TREE {
            return None;
        }
        // 小さいほうから k 番目 = k 個の組ごとの最大の、最小
        let mut sets: Vec<Vec<usize>> = vec![Vec::new()];
        for _ in 0..k {
            sets = sets.into_iter().flat_map(|s| (s.last().map_or(0, |l| l + 1)..n).map(move |j| [s.as_slice(), &[j]].concat())).collect();
        }
        let join = |f: Func| move |a: Expr, b: Expr| call(f, vec![a, b]);
        sets.into_iter().filter_map(|s| s.into_iter().map(|j| self.from[j].clone()).reduce(join(Func::Max))).reduce(join(Func::Min))
    }
}

/// 順序統計量の節を、最大・最小の式に開く（今までの道が、値の組の和・2 重積分・標本で計算できるように）
pub(super) fn plain(e: &Expr) -> Expr {
    if !has(e) {
        return e.clone();
    }
    e.rewrite(&|n: &Expr| if is_rank(n) { pick_of(n)?.tree() } else { None })
}

/// 積 1 つの平均。並びが 1 つだけで、その乱数がほかに出てこないとき
fn product(e: &Expr, cond: Option<&Expr>, params: &Params) -> Option<Result<(f64, How), Failure>> {
    let all: Vec<&Expr> = std::iter::once(e).chain(cond).collect();
    let mut found: Vec<(Expr, Pick)> = Vec::new();
    for a in &all {
        found.extend(picks(a).into_iter().filter(|p| !found.iter().any(|f| f.0 == p.0)).collect::<Vec<_>>());
    }
    let run = |e: &Expr, c: Option<&Expr>| {
        let mut t = Terms::new(c, params);
        t.total(e).map(|v| (v, t.how()))
    };
    let (node, pick) = match <[(Expr, Pick); 1]>::try_from(found) {
        Ok([one]) => one,
        Err(none) if none.is_empty() => return Some(run(e, cond)),
        Err(_) => return None,
    };
    let hole = Expr::Var("#pick".into());
    let open = |e: &Expr| e.rewrite(&|n: &Expr| (*n == node).then(|| hole.clone()));
    let (g, c) = (open(e), cond.map(open));
    let shared = |e: &Expr| {
        let mut hit = false;
        walk(e, &mut |n| {
            hit |= pick.from.contains(n) || is_rank(n);
            hit
        });
        hit
    };
    if shared(&g) || c.as_ref().is_some_and(shared) {
        return None;
    }
    let with = |e: &Expr, v: &Expr| e.substitute(&|n: &str| (n == "#pick").then(|| v.clone()));
    let mut sum = 0.0;
    let mut how = How::Sum;
    if pick.smooth() {
        for (x, w) in pick.weights()? {
            match run(&mul(with(&g, &x), w), c.as_ref().map(|c| with(c, &x)).as_ref()) {
                Ok((v, h)) => {
                    sum += v;
                    how = if h > how { h } else { how };
                }
                Err(e) => return Some(Err(e)),
            }
        }
        return Some(Ok((sum, how)));
    }
    for (v, p) in pick.atoms(params)? {
        if p == 0.0 {
            continue;
        }
        let g = with(&g, &num(v));
        // 乱数がこの並びだけなら、値を入れるだけ
        let one = match (random(&g), &c) {
            (false, None) => constant(&g, params).map(|v| (v, How::Sum)).ok_or(Failure::Unknown),
            (_, c) => run(&g, c.as_ref().map(|c| with(c, &num(v))).as_ref()),
        };
        match one {
            Ok((v, h)) => {
                sum += p * v;
                how = if h > how { h } else { how };
            }
            Err(e) => return Some(Err(e)),
        }
    }
    Some(Ok((sum, how)))
}

/// 並びの入った量の平均 $E[g\,\mathbf 1_B]$。積の和に開いて、項ごとに
fn mean(e: &Expr, cond: Option<&Expr>, params: &Params) -> Option<Result<(f64, How), Failure>> {
    if let Some(v) = product(e, cond, params) {
        return Some(v);
    }
    let mut sum = 0.0;
    let mut how = How::Sum;
    for factors in opened(e, params)? {
        let one = factors.into_iter().reduce(mul).unwrap_or(num(1.0));
        match product(&one, cond, params)? {
            Ok((v, h)) => {
                sum += v;
                how = if h > how { h } else { how };
            }
            // 項が決まらなくても、合わせた量は決まるかもしれない
            Err(_) => return None,
        }
    }
    Some(Ok((sum, how)))
}

/// 並びの入った量の平均か分散（この道で求められなければ `None`）
pub(super) fn moment(e: &Expr, cond: Option<&Expr>, spread: bool, params: &Params) -> Option<Result<(f64, How), Failure>> {
    if picks(e).is_empty() && cond.is_none_or(|c| picks(c).is_empty()) {
        return None;
    }
    let chance = match cond {
        None => (1.0, How::Sum),
        Some(c) => match mean(&num(1.0), Some(c), params)? {
            Ok(p) if p.0 > 0.0 => p,
            _ => return None,
        },
    };
    let (m, how) = match mean(e, cond, params)? {
        Ok((v, h)) => (v / chance.0, if chance.1 > h { chance.1 } else { h }),
        Err(e) => return Some(Err(e)),
    };
    if !spread {
        return Some(Ok((m, how)));
    }
    let off = bin(BinOp::Pow, sub(e.clone(), num(m)), num(2.0));
    Some(mean(&off, cond, params)?.map(|(v, h)| (v / chance.0, if h > how { h } else { how })))
}

/// 並び 1 つだけの量の、名前のある分布: 指数分布の最小・$U(0,1)$ の順序統計量・幾何分布の最小
pub(super) fn law(e: &Expr) -> Option<Dist> {
    let p = pick_of(e)?;
    let laws: Vec<Dist> = p.from.iter().map(|d| law_of_node(d).map(|l| l.0)).collect::<Option<_>>()?;
    let n = laws.len();
    if p.k == 1 {
        let rates: Option<Vec<f64>> = laws.iter().map(|d| match d {
            Dist::Exp { rate } => Some(*rate),
            Dist::Gamma { k: 1.0, theta } => Some(1.0 / theta),
            _ => None,
        }).collect();
        if let Some(r) = rates {
            return Some(Dist::Exp { rate: r.iter().sum() });
        }
        let misses: Option<Vec<f64>> = laws.iter().map(|d| if let Dist::NegBinomial { r: 1.0, p } = d { Some(1.0 - p) } else { None }).collect();
        if let Some(q) = misses {
            return Some(Dist::NegBinomial { r: 1.0, p: 1.0 - q.iter().product::<f64>() });
        }
    }
    laws.iter().all(|d| matches!(d, Dist::Uniform { a: 0.0, b: 1.0 })).then_some(Dist::Beta { a: p.k as f64, b: (n - p.k + 1) as f64 })
}

/// 条件（「かつ」）が、並び 1 つの範囲だけなら、その確率の式
pub(super) fn chance(margins: &[(Expr, bool)], params: &Params) -> Option<Expr> {
    let mut found: Option<(Expr, Pick)> = None;
    // 端と、端を含まないか
    let (mut low, mut high): (Option<(Expr, bool)>, Option<(Expr, bool)>) = (None, None);
    for (m, strict) in margins {
        let l = linear(m, params, &|e| is_draw(e) || pick_of(e).is_some())?;
        let [(node, d)] = l.terms.as_slice() else { return None };
        match &found {
            Some((n, _)) if n != node => return None,
            Some(_) => {}
            None => found = Some((node.clone(), pick_of(node)?)),
        }
        let edge = div(Expr::Neg(Box::new(l.rest)), num(*d));
        let side = if *d > 0.0 { &mut low } else { &mut high };
        if side.replace((edge, *strict)).is_some() {
            return None;
        }
    }
    let (_, pick) = found?;
    // 続いた値でも、P(R ≤ t) と P(R < t) は同じ式
    let upper = match &high {
        Some((t, s)) => pick.below(t, *s)?,
        None => num(1.0),
    };
    Some(match &low {
        None => upper,
        Some((t, s)) => call(Func::Max, vec![sub(upper, pick.below(t, !*s)?), num(0.0)]),
    })
}

/// 厳密値の道が読める形: 続いた値の並び 1 つだけの量の平均を、もとの乱数 1 つの重みつきの平均に
pub(super) fn weighted(e: &Expr) -> Option<Expr> {
    let found = picks(e);
    let [(node, pick)] = found.as_slice() else { return None };
    let w = pick.weights()?;
    let [(x, w)] = w.as_slice() else { return None };
    let g = e.rewrite(&|n: &Expr| (n == node).then(|| Expr::Var("#pick".into())));
    if random(&g) {
        return None;
    }
    Some(mul(g.substitute(&|n: &str| (n == "#pick").then(|| x.clone())), w.clone()))
}

/// `@ranked(k,X_1,…)`: 小さいほうから k 番目。並びが 1 つの名前なら、その宣言の番号の全部
pub(crate) fn ranked(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [k, items @ ..] = args else { return Err("内部エラー: 順序統計量の形".into()) };
    let k = x.scalar(k)?;
    let k = constant(&k, x.params).filter(|k| k.fract() == 0.0).ok_or_else(|| unknown(&k, x.params, "順序統計量の番号 X_{(k)} の k "))?;
    let mut draws: Vec<Expr> = Vec::new();
    if let [Expr::Var(name)] = items {
        let claim = x.defs.views.used(name, x.params).ok_or("内部エラー: 順序統計量の乱数")?;
        let Some(Held::Base(d)) = held(&claim) else { return Err(format!("{name} は、番号つきの乱数の並びではありません")) };
        let Some(run) = &d.run else { return Err(format!("{name}_{{(k)}} は小さいほうから k 番目の値ですが、何個の中かが決まりません（{name}_1, …, {name}_n ∼ … と、並びの終わりを書いてください）")) };
        let last = crate::parser::parse_with(&run.last, &crate::expand::names()).map_err(|e| e.to_string())?;
        let last = x.scalar(&last)?;
        let last = constant(&last, x.params).ok_or_else(|| unknown(&last, x.params, "並びの終わりの番号"))?;
        for i in run.first..=last as i64 {
            let v = draw(x, claim.name(), d, &Use { name, index: Some(&num(i as f64)), args: &[] })?;
            if let Val::S(s) = v {
                draws.push(s);
            }
        }
    } else {
        for i in items {
            draws.push(x.scalar(i)?);
        }
    }
    let n = draws.len();
    if !(1.0..=n as f64).contains(&k) {
        return Err(format!("順序統計量の番号は 1 から {n} までです（{} はありません）", short(k)));
    }
    let list: Option<Drawn> = draws.iter().map(|d| {
        let Expr::Call(Func::RandAt, a) = d else { return None };
        let v: Vec<f64> = a[..6].iter().map(|v| if let Expr::Num(v) = v { Some(*v) } else { None }).collect::<Option<_>>()?;
        <[f64; 6]>::try_from(v).ok()
    }).collect();
    let list = list.ok_or("順序統計量は、数 1 つの値の乱数の並びだけに使えます")?;
    let id = table_of(&timing::digest(&[&"picked", &list]), || Ok(Table::Picked(list.clone())))?;
    Ok(Val::S(rand_node(vec![num(RANK as f64), num(id as f64), num(k), num(0.0), num(0.0), num(0.0), sample_expr()])))
}

/// 文の中の順序統計量 `X_((k))` を、宣言の行 `lines` を見て `@ranked(…)` に。乱数でない名前はそのまま
pub(super) fn written(text: &str, lines: &[&str]) -> Option<String> {
    if !text.contains("_((") {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut k, mut changed) = (String::new(), 0, false);
    while k < c.len() {
        let hit = (|| {
            // 名前は 1 文字（前が文字・@・{ なら、別の名前の終わり）
            if !c[k].is_alphabetic() || !c[k..].get(1..4).is_some_and(|t| t == ['_', '(', '(']) || k > 0 && (matches!(c[k - 1], '@' | '{' | '_') || c[k - 1].is_ascii_lowercase()) {
                return None;
            }
            let end = matching(&c, k + 2)?;
            let inner = matching(&c, k + 3)?;
            if inner + 1 != end {
                return None;
            }
            let at: String = c[k + 4..inner].iter().collect();
            let name = c[k].to_string();
            let from = members(&name, lines)?;
            Some((format!(" @ranked({at},{from})"), end + 1))
        })();
        match hit {
            Some((new, next)) => {
                out.push_str(&new);
                (k, changed) = (next, true);
            }
            None => {
                out.push(c[k]);
                k += 1;
            }
        }
    }
    changed.then_some(out)
}

/// 並びの項の文: 番号つきの宣言なら名前だけ、1 つずつの宣言 X_1,X_2,X_3∼… なら全部の名前
fn members(name: &str, lines: &[&str]) -> Option<String> {
    let mut apart: Vec<String> = Vec::new();
    for l in lines {
        let Some(d) = declared(l) else { continue };
        if d.index.len() == 1 && d.names.iter().any(|n| n == name) {
            return Some(name.to_string());
        }
        apart.extend(d.names.iter().filter(|n| crate::expand::split_subscript(n).is_some_and(|(h, _)| h == name)).cloned());
    }
    (apart.len() > 1).then(|| apart.iter().map(|n| crate::expand::split_subscript(n).map_or(n.clone(), |(h, d)| format!("{h}_{d}"))).collect::<Vec<_>>().join(","))
}
