//! 番号 $n$ と座標 $k$ の一般項: 並べた項から決める・$n\to\infty$ の行き先を、座標ごとに決める。
//!
//! 並べた項 `(1/n, 1/n, …)` の「…」は、書いてある項のどれにも合う一番簡単な規則（同じ項・番号の 1 次式を分子か分母か指数に持つ単項式・
//! 番号の動く「1」）で読み、読んだ式を行に書く。合う規則が無ければ、読まない

use crate::exact::num::{as_int, Int, Rat};
use crate::parser::{BinOp, Expr};
use crate::textbook::index_sets::Ratio;
use crate::textbook::padic::{exponential, parsed, value, Value};
use crate::views::set_of_sets::{bare, matching, split};

/// 座標の番号の文字（行の文に無い字。画面では k と見せる）
pub(super) const PLACE: &str = "ϰ";

/// 一般項 1 つ
#[derive(Debug, Clone)]
pub(super) enum Term {
    /// 文字 n・k の式
    Plain(Expr),
    /// 番号が条件に当てはまる所だけ別の値（`(条件, 値)` と、ほかの値）
    Cases(Vec<(When, Expr)>, Expr),
    /// 初めの有限個の座標と、その先の式
    Firsts(Vec<Expr>, Expr),
}

/// 行き先の列: 初めの有限個と、その先の座標 k の式
#[derive(Debug, Clone)]
pub(super) struct Goal {
    pub first: Vec<Rat>,
    pub rest: Ratio,
}

impl Goal {
    fn of(rest: Ratio) -> Goal {
        Goal { first: Vec::new(), rest }
    }

    /// 座標 k の値
    pub fn at(&self, k: usize) -> Option<Rat> {
        self.first.get(k - 1).cloned().or_else(|| self.rest.put(PLACE, k as i64).number())
    }

    /// 違う座標（どの座標でも同じなら 0）。読めなければ None
    pub fn differs(&self, o: &Goal) -> Option<usize> {
        let ends = self.first.len().max(o.first.len());
        let same = self.rest.sub(&o.rest).is_zero();
        // 分数式が違えば、違う座標がどこかにある（分子は 0 でない多項式）
        (1..=if same { ends } else { ends + 200 }).find_map(|k| match (self.at(k), o.at(k)) {
            (Some(a), Some(b)) => (a != b).then_some(Some(k)),
            _ => Some(None),
        }).unwrap_or(same.then_some(0))
    }

    /// 列の文 `(0, 0, 0, …)`
    pub fn text(&self) -> String {
        let n = self.first.len().max(2) + 1;
        format!("({}, …)", (1..=n).map(|k| self.at(k).map_or_else(|| "?".into(), |q| crate::views::recursion::limit::shown(&q))).collect::<Vec<_>>().join(", "))
    }
}

/// 座標 k と番号 n の比べ方（k の側から）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum When {
    Same,
    Differ,
    Before,
    BeforeOrSame,
    After,
    AfterOrSame,
}

impl When {
    /// k を止めて n を大きくしたとき、いつかはずっと成り立つか
    fn at_last(self) -> bool {
        matches!(self, When::Differ | When::Before | When::BeforeOrSame)
    }
}

/// 座標ごとの行き先
#[derive(Debug, Clone)]
pub(super) enum Fate {
    /// どの座標でも収束する。値（k の式）と、`exact` は「有限個の座標を除いて、いつかはちょうどその値になる」か
    Tends { to: Goal, exact: bool },
    /// 収束しない座標がある
    Strays(String),
}

pub(super) fn var(v: &str) -> Expr {
    Expr::Var(v.into())
}

fn num(k: i64) -> Expr {
    Expr::Num(k as f64)
}

/// 文の中の文字を、番号の文字に
pub(super) fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.sort();
    v.dedup();
    v
}

/// 1 から先の番号だけを見る
fn low(_: &str) -> i64 {
    1
}

/// 単項式 $c\,n^d$（c は有理数）
fn monomial(e: &Expr, n: &str) -> Option<(Rat, i64)> {
    if !e.uses_var(n) {
        return value(e, &|_| None).ok()??.number().map(|c| (c, 0));
    }
    let two = |a: &Expr, b: &Expr| Some((monomial(a, n)?, monomial(b, n)?));
    match e {
        Expr::Var(_) => Some((Rat::ONE, 1)),
        Expr::Neg(a) => monomial(a, n).map(|(c, d)| (-c, d)),
        Expr::Bin(BinOp::Mul, a, b) => two(a, b).map(|(a, b)| (a.0 * b.0, a.1 + b.1)),
        Expr::Bin(BinOp::Div, a, b) => two(a, b).filter(|(_, b)| !b.0.is_zero()).map(|(a, b)| (a.0 / b.0, a.1 - b.1)),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (c, d) = monomial(a, n)?;
            let k = as_int(&value(k, &|_| None).ok()??.number()?).and_then(|k| i64::try_from(k).ok()).filter(|k| k.abs() <= 64)?;
            (!c.is_zero()).then(|| (crate::padic::power(&c, k), d * k))
        }
        _ => None,
    }
}

fn whole(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

/// 分数の式
pub(super) fn quotient(q: &Rat) -> Expr {
    let part = |t: String| Expr::Num(t.parse().unwrap_or(f64::NAN));
    match as_int(q) {
        Some(n) => part(n.to_string()),
        None => Expr::Bin(BinOp::Div, Box::new(part(q.numerator().to_string())), Box::new(part(q.denominator().to_string()))),
    }
}

fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))
}

fn div(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Div, Box::new(a), Box::new(b))
}

/// 番号 k = 1, 2, … の 1 次式 $\alpha k+\beta$
fn linear(v: &[Rat]) -> Option<(Rat, Rat)> {
    let step = v.get(1)?.clone() - v[0].clone();
    v.windows(2).all(|w| w[1].clone() - w[0].clone() == step).then(|| (step.clone(), v[0].clone() - step))
}

fn line((a, b): &(Rat, Rat), k: &str) -> Expr {
    let term = if *a == Rat::ONE { var(k) } else { mul(quotient(a), var(k)) };
    if a.is_zero() {
        quotient(b)
    } else if b.is_zero() {
        term
    } else {
        Expr::Bin(BinOp::Add, Box::new(term), Box::new(quotient(b)))
    }
}

/// 有理数の並びに合う、番号 k の式（同じ数・1 次式・1 次式の逆数・等比）
fn numbers(v: &[Rat], k: &str) -> Option<Expr> {
    if v.windows(2).all(|w| w[0] == w[1]) {
        return (v.len() > 1).then(|| quotient(&v[0]));
    }
    if v.len() < 3 {
        return None;
    }
    if let Some(l) = linear(v) {
        return Some(line(&l, k));
    }
    if v.iter().any(Rat::is_zero) {
        return None;
    }
    let turned: Vec<Rat> = v.iter().map(|q| Rat::ONE / q.clone()).collect();
    if let Some(l) = linear(&turned) {
        return Some(div(num(1), line(&l, k)));
    }
    let r = v[1].clone() / v[0].clone();
    v.windows(2).all(|w| w[1].clone() / w[0].clone() == r).then(|| {
        let first = v[0].clone() / r.clone();
        let power = Expr::Bin(BinOp::Pow, Box::new(quotient(&r)), Box::new(var(k)));
        if first == Rat::ONE { power } else { mul(quotient(&first), power) }
    })
}

/// 並べた項 `a, b, c` に合う一般項（番号の文字は [`PLACE`]）
fn guessed(items: &[&str], n: &str) -> Option<Expr> {
    let all: Vec<Expr> = items.iter().map(|t| parsed(t)).collect::<Option<_>>()?;
    if all.iter().any(|e| letters(e).iter().any(|v| v != n)) {
        return None;
    }
    if all.len() > 1 && all.windows(2).all(|w| w[0] == w[1]) {
        return Some(all[0].clone());
    }
    let parts: Vec<(Rat, i64)> = all.iter().map(|e| monomial(e, n)).collect::<Option<_>>()?;
    let c = numbers(&parts.iter().map(|p| p.0.clone()).collect::<Vec<_>>(), PLACE)?;
    let d: Vec<Rat> = parts.iter().map(|p| whole(p.1)).collect();
    if d.iter().all(Rat::is_zero) {
        return Some(c);
    }
    let steady = d.windows(2).all(|w| w[0] == w[1]);
    let d = if steady { (Rat::ZERO, d[0].clone()) } else { linear(&d).filter(|_| d.len() > 2)? };
    // 1/n^k の形に
    let turned = d.0 < Rat::ZERO || d.0.is_zero() && d.1 < Rat::ZERO;
    let e = line(&if turned { (-d.0, -d.1) } else { d }, PLACE);
    let power = if matches!(e, Expr::Num(v) if v == 1.0) { var(n) } else { Expr::Bin(BinOp::Pow, Box::new(var(n)), Box::new(e)) };
    Some(if turned {
        div(c, power)
    } else if matches!(c, Expr::Num(v) if v == 1.0) {
        power
    } else {
        mul(c, power)
    })
}

/// 並べた列 `(e, e, …)`・`(0,…,0,1,0,…)` の一般項と、「…」をどう読んだか（書いてある所で決まっていれば空）
pub(super) fn listed(text: &str, n: &str) -> Option<(Term, String)> {
    let t = text.trim();
    let inner = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|_| matching(t) == Some(t.len() - 1))?;
    let items: Vec<&str> = split(inner, |c| c == ',').into_iter().map(bare).collect();
    let [head @ .., "…"] = items.as_slice() else { return None };
    if let Some(cut) = head.iter().position(|i| *i == "…") {
        // (a, …, a, b, c, …): 番号 n の所で変わる
        let (a, rest) = (&head[..cut], &head[cut + 1..]);
        let first = parsed(a.first()?)?;
        let same = |v: &[&str]| v.iter().all(|t| parsed(t).as_ref() == Some(&first));
        if !same(a) || rest.len() < 2 {
            return None;
        }
        // 繰り返しの終わり（書いてあれば）
        let rest = &rest[rest.iter().take_while(|t| parsed(t).as_ref() == Some(&first)).count()..];
        let v: Vec<Expr> = rest.iter().map(|t| parsed(t)).collect::<Option<_>>()?;
        let tail = v.last()?.clone();
        return match v.as_slice() {
            [mid, _] if tail == first && *mid != first => Some((Term::Cases(vec![(When::Same, mid.clone())], first), format!("{n} 番の座標だけが別の値の列と読みました"))),
            v if v.windows(2).all(|w| w[0] == w[1]) && tail != first => Some((Term::Cases(vec![(When::BeforeOrSame, first)], tail), format!("初めの {n} 個の座標と、その先に分かれる列と読みました"))),
            _ => None,
        };
    }
    let constant = head.len() > 1 && head.windows(2).all(|w| parsed(w[0]) == parsed(w[1]));
    // 終わりが同じ項の並び (1/n,0,0,…)
    if let Some((v, b)) = settled(t).filter(|_| !constant) {
        let keep = v.iter().rposition(|e| *e != b).map_or(0, |k| k + 1);
        let known = v.iter().all(|e| letters(e).iter().all(|v| v == n));
        return known.then(|| (Term::Firsts(v[..keep].to_vec(), b.clone()), format!("{} 番から先の座標は、どれも {} と読みました", keep + 1, shown(&b))));
    }
    let e = guessed(head, n)?;
    let note = if constant { String::new() } else { format!("「…」の先は、k 番の座標が {} の列と読みました", shown(&e)) };
    Some((Term::Plain(e), note))
}

/// 初めの有限個の後が同じ項の列 `(1,0,0,…)` の、書いてある項と、その先
pub(super) fn settled(text: &str) -> Option<(Vec<Expr>, Expr)> {
    let t = text.trim();
    let inner = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|_| matching(t) == Some(t.len() - 1))?;
    let items: Vec<&str> = split(inner, |c| c == ',').into_iter().map(bare).collect();
    let [head @ .., "…"] = items.as_slice() else { return None };
    let v: Vec<Expr> = head.iter().map(|t| parsed(t)).collect::<Option<_>>()?;
    let [.., a, b] = v.as_slice() else { return None };
    (a == b).then(|| (v.clone(), b.clone()))
}

/// 見せる文（番号の文字を k に）
pub(super) fn shown(e: &Expr) -> String {
    crate::views::measure::engine_text(e).map_or_else(|| "…".into(), |t| crate::views::unbounded::tidy(&t)).replace(PLACE, "k")
}

/// 積 $R(k)\cdot n^{\alpha k+\beta}\cdot r^n$
struct Product {
    /// k だけの分数式
    scale: Ratio,
    power: (Rat, Rat),
    ratio: Rat,
}

fn constant(k: i64) -> Option<Ratio> {
    Ratio::of(&num(k))
}

fn product(e: &Expr, n: &str) -> Option<Product> {
    let one = || Some(Product { scale: constant(1)?, power: (Rat::ZERO, Rat::ZERO), ratio: Rat::ONE });
    if !e.uses_var(n) {
        // 2^{-k} は分数式でないが、0 でない k だけの数
        return Some(Product { scale: Ratio::of(e)?, ..one()? });
    }
    let both = |a: &Expr, b: &Expr, turn: bool| -> Option<Product> {
        let (a, b) = (product(a, n)?, product(b, n)?);
        let scale = if turn { a.scale.over(&b.scale)? } else { a.scale.times(&b.scale) };
        let s = |p: Rat, q: Rat| if turn { p - q } else { p + q };
        Some(Product { scale, power: (s(a.power.0, b.power.0), s(a.power.1, b.power.1)), ratio: if turn { a.ratio / b.ratio } else { a.ratio * b.ratio } })
    };
    match e {
        Expr::Var(_) => Some(Product { power: (Rat::ZERO, Rat::ONE), ..one()? }),
        Expr::Neg(a) => {
            let p = product(a, n)?;
            Some(Product { scale: p.scale.times(&constant(-1)?), ..p })
        }
        Expr::Bin(BinOp::Mul, a, b) => both(a, b, false),
        Expr::Bin(BinOp::Div, a, b) => both(a, b, true),
        // (n^d)^{αk+β}
        Expr::Bin(BinOp::Pow, a, k) if a.uses_var(n) && !k.uses_var(n) => {
            let (_, d) = monomial(a, n).filter(|m| m.0 == Rat::ONE)?;
            let k = Ratio::of(k)?;
            let at = |i: i64| k.put(PLACE, i).number().map(|q| q * whole(d));
            let power = linear(&[at(1)?, at(2)?, at(3)?, at(4)?, at(5)?])?;
            Some(Product { power, ..one()? })
        }
        Expr::Bin(BinOp::Pow, ..) => {
            let (c, r) = exponential(e, n, &|_| None)?;
            Some(Product { scale: Ratio::of(&quotient(&c))?, ratio: r, ..one()? })
        }
        _ => None,
    }
}

const UNREAD: &str = "読めるのは、n と座標 k の分数式・c·nᵏ·rⁿ の形・番号で分けた場合分けです";

/// 式 1 つの、座標ごとの行き先
fn plain(e: &Expr, n: &str) -> Result<Fate, String> {
    let zero = || constant(0).map(Goal::of).ok_or_else(|| UNREAD.to_string());
    // 分数式: n の最高次の係数を比べる
    if let Some(r) = Ratio::of(e) {
        // 分母がいつも正と係数から分かり、最高次の係数も 0 にならないとき
        let sound = r.divisor_positive(&low) && r.leading_positive(n, &low);
        if !sound {
            return Err("分母が 0 にならないことを、式の係数から示せません".into());
        }
        return Ok(match r.limit(n) {
            Some(to) => Fate::Tends { exact: r.sub(&to).is_zero(), to: Goal::of(to) },
            None => Fate::Strays("n → ∞ で限りなく大きくなる座標があります".into()),
        });
    }
    let p = product(e, n).ok_or(UNREAD)?;
    if !p.scale.divisor_positive(&low) {
        return Err("分母が 0 にならないことを、式の係数から示せません".into());
    }
    if p.scale.is_zero() {
        return Ok(Fate::Tends { to: zero()?, exact: true });
    }
    let size = if p.ratio < Rat::ZERO { -p.ratio.clone() } else { p.ratio.clone() };
    if size < Rat::ONE {
        return Ok(Fate::Tends { to: zero()?, exact: false });
    }
    if size > Rat::ONE {
        return Ok(Fate::Strays("n → ∞ で限りなく大きくなる座標があります".into()));
    }
    // n の指数 αk + β（k = 1, 2, …）
    let (a, b) = p.power;
    let first = a.clone() + b;
    if p.ratio == Rat::ONE && a.is_zero() && first.is_zero() {
        return Ok(Fate::Tends { to: Goal::of(p.scale), exact: true });
    }
    if first < Rat::ZERO && a <= Rat::ZERO {
        return Ok(Fate::Tends { to: zero()?, exact: false });
    }
    // 初めの座標だけが大きくなるときは、その係数が 0 でないとき
    if a < Rat::ZERO && p.scale.put(PLACE, 1).number().is_none_or(|q| q.is_zero()) {
        return Err(UNREAD.into());
    }
    if first >= Rat::ZERO && p.ratio < Rat::ZERO || first > Rat::ZERO || a > Rat::ZERO {
        return Ok(Fate::Strays(if p.ratio < Rat::ZERO { "符号が入れ替わり続ける座標があります".into() } else { "n → ∞ で限りなく大きくなる座標があります".into() }));
    }
    Err(UNREAD.into())
}

/// 座標ごとの行き先
pub(super) fn fate(t: &Term, n: &str) -> Result<Fate, String> {
    let (parts, rest) = match t {
        Term::Plain(e) => return plain(e, n),
        Term::Cases(parts, rest) => (parts, rest),
        Term::Firsts(first, rest) => {
            let (mut goal, exact) = match plain(rest, n)? {
                Fate::Tends { to, exact } => (to, exact),
                s => return Ok(s),
            };
            for e in first {
                match plain(e, n)? {
                    // 有限個の座標は、箱の位相でも、収束すればよい
                    Fate::Tends { to, .. } => goal.first.push(to.at(1).ok_or(UNREAD)?),
                    s => return Ok(s),
                }
            }
            return Ok(Fate::Tends { to: goal, exact });
        }
    };
    // k を止めれば、いつかは初めの「いつかは成り立つ」条件の値
    let last = parts.iter().find(|p| p.0.at_last()).map_or(rest, |p| &p.1);
    let (to, exact) = match plain(last, n)? {
        Fate::Tends { to, exact } => (to, exact),
        s => return Ok(s),
    };
    let mut all = exact;
    for (when, e) in parts.iter().chain(&[(When::Differ, rest.clone())]) {
        // 値が行き先と違う所は、n を大きくしても、動く座標 k = n か、その先の全部に残る
        let here = if *when == When::Same { e.substitute(&|v: &str| (v == PLACE).then(|| var(n))) } else { e.clone() };
        let goal = if *when == When::Same { to.rest.renamed(PLACE, n) } else { to.rest.clone() };
        all &= Ratio::of(&here).ok_or(UNREAD)?.sub(&goal).is_zero();
    }
    Ok(Fate::Tends { to, exact: all })
}

/// 場合分け `@cases(1, k=n; 0, k≠n)` の一般項
pub(super) fn cases(text: &str, n: &str, k: &str) -> Option<Term> {
    let t = bare(text).trim();
    let inner = t.strip_prefix("@cases(").and_then(|r| r.strip_suffix(')')).filter(|_| matching(&t["@cases".len()..]) == Some(t.len() - "@cases".len() - 1))?;
    let mut parts = Vec::new();
    let mut rest = None;
    for piece in split(inner, |c| c == ';') {
        let v = split(piece, |c| c == ',');
        let e = put(&parsed(v.first()?)?, n, k)?;
        match v.as_slice() {
            [_] => rest = Some(e),
            [_, c] => {
                let c: String = c.chars().filter(|c| !c.is_whitespace()).collect();
                let when = [("<=", When::BeforeOrSame, When::AfterOrSame), (">=", When::AfterOrSame, When::BeforeOrSame), ("≤", When::BeforeOrSame, When::AfterOrSame), ("≥", When::AfterOrSame, When::BeforeOrSame), ("<", When::Before, When::After), (">", When::After, When::Before), ("≠", When::Differ, When::Differ), ("=", When::Same, When::Same)]
                    .into_iter()
                    .find_map(|(s, a, b)| c.split_once(s).and_then(|(l, r)| if (l, r) == (k, n) { Some(a) } else { ((l, r) == (n, k)).then_some(b) }))?;
                parts.push((when, e));
            }
            _ => return None,
        }
    }
    // 最後の場合が、ほかの場合の残りの全部のとき
    let rest = match rest {
        Some(r) if parts.len() == 1 => r,
        Some(_) => return None,
        // 場合が 3 つ以上に分かれるものは、重なりを調べていないので読まない
        None => {
            let (a, b) = match parts.as_slice() {
                [a, b] => (a.0, b.0),
                _ => return None,
            };
            let apart = [(When::Same, When::Differ), (When::Before, When::AfterOrSame), (When::BeforeOrSame, When::After)];
            if !apart.iter().any(|p| (a, b) == *p || (b, a) == *p) {
                return None;
            }
            parts.pop()?.1
        }
    };
    Some(Term::Cases(parts, rest))
}

/// 座標の文字 k を [`PLACE`] に。n・k のほかの文字があれば None
pub(super) fn put(e: &Expr, n: &str, k: &str) -> Option<Expr> {
    letters(e).iter().all(|v| v == n || v == k).then(|| e.substitute(&|v: &str| (v == k && k != n).then(|| var(PLACE))))
}

/// 数の値（文字の無い式）
pub(super) fn exact(e: &Expr) -> Option<Rat> {
    value(e, &|_| None).ok()?.and_then(Value::number)
}
