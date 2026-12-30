//! 平面・空間の集合の、終わりの無い合併・共通部分と、上極限・下極限（文書 26 の SN17）:
//! $\bigcap_{n=1}^{\infty}\{(x,y)\mid x^2+y^2\le1+\frac1n\}$ は閉じた円板 $x^2+y^2\le1$ になる。
//!
//! - 条件の比べを 1 つずつ「点の式 $u$ と、番号の式 $c(n)$ の比べ」に分け（[`build`]）、$u$ の入る区間の列とみて、端の動きを数直線の道
//!   （`measure/tail.rs` の [`tail::growth`]・[`tail::limit_leaf`]。番号を周期に分けて、端の近づく側で開閉を決める）で調べる
//! - $nx^2\le y$ のように点の式と番号の式が掛かっていれば（$\alpha\,\beta(n)+\gamma\le0$）、$\alpha$ の符号で場合に分ける
//! - $\bigcap$ は「かつ」ごと、$\bigcup$ は「または」ごとに分けて、残りは全部の条件が同じ向きに変わる（どんどん狭くなる・広くなる）ときだけ
//!   決まる: 狭くなる列の $\bigcap$ と広くなる列の $\bigcup$ は条件ごとの極限、逆なら初めの番号の集合
//! - 決まらなければ、今までの ∃・∀ の道（`families::quantified`。調べた番号までの図と知らせ）
//! - 点 1 つの所属（`belongs.rs`）でも使う（[`decided`]）: 点を入れると番号だけの条件になるので、分けられない条件も決まる
//! - テストは `core/tests/set_limits.rs`

use super::measure::tail::{self, Class};
use super::nets::{self, To};
use super::recursion::limit::Stages;
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 符号で場合に分ける比べの数の限り（$3^m$ 通り）
const MIXED: usize = 3;
/// 1 つずつ書く、初めの番号の数の限り: 図の条件（長いと描くのが重い）と、点 1 つの所属
const FEW: i64 = 4;
const MANY: i64 = 64;

/// 終わりの無い合併・共通部分
struct Endless {
    or: bool,
    n: String,
    from: i64,
    step: i64,
    body: Formula,
    /// 上極限・下極限の内側（`or` なら上極限）の、文字の動き方。番号の始まりによらない（番号の周期は [`limit`] が探す）
    tail: Option<Class>,
}

/// 比べの、点の側
#[derive(Clone)]
enum Side {
    /// $u$ が区間に入る
    Plain(Expr),
    /// $\alpha\beta(n)+\gamma$ と 0 の比べ。区間は $-\gamma/\alpha$ の入る所（$\alpha\ne0$ の符号は決めてある）
    Scaled { alpha: Expr, gamma: Expr },
}

/// 条件の木（番号のある比べは、番号で動く区間）
#[derive(Clone)]
enum Tree {
    Fixed(Formula),
    Leaf(Side, SetE),
    And(Vec<Tree>),
    Or(Vec<Tree>),
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn chain(l: Expr, r: Rel, m: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, m], rels: vec![r], pos: vec![0, 0] })
}

fn formula_uses(f: &Formula, n: &str) -> bool {
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    vars.iter().any(|v| v == n)
}

/// 式が、番号と数とスライダーだけか
fn only(e: &Expr, n: &str, params: &Params) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().all(|v| v == n || params.contains_key(v))
}

// ---------------------------------------------------------------------------
// 条件を分ける
// ---------------------------------------------------------------------------

/// 式を「点の式 × 番号の式」の和に（分けられなければ None）
fn products(e: &Expr, n: &str, params: &Params) -> Option<Vec<(Expr, Expr)>> {
    const TERMS: usize = 64;
    if !e.uses_var(n) {
        return Some(vec![(e.clone(), num(1.0))]);
    }
    if only(e, n, params) {
        return Some(vec![(num(1.0), e.clone())]);
    }
    let sub = |e: &Expr| products(e, n, params);
    let times = |a: &[(Expr, Expr)], b: &[(Expr, Expr)]| -> Option<Vec<(Expr, Expr)>> {
        (a.len() * b.len() <= TERMS).then(|| a.iter().flat_map(|(p, q)| b.iter().map(|(r, s)| (mul(p.clone(), r.clone()), mul(q.clone(), s.clone())))).collect())
    };
    let negated = |v: Vec<(Expr, Expr)>| v.into_iter().map(|(p, q)| (neg(p), q)).collect::<Vec<_>>();
    match e {
        Expr::Neg(a) => sub(a).map(negated),
        Expr::Bin(BinOp::Add, a, b) => {
            let mut v = sub(a)?;
            v.extend(sub(b)?);
            Some(v)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let mut v = sub(a)?;
            v.extend(negated(sub(b)?));
            Some(v)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&sub(a)?, &sub(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let below = if !b.uses_var(n) {
                (div(num(1.0), (**b).clone()), num(1.0))
            } else if only(b, n, params) {
                (num(1.0), div(num(1.0), (**b).clone()))
            } else {
                return None;
            };
            times(&sub(a)?, &[below])
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if !(k.fract() == 0.0 && (2.0..=4.0).contains(&k)) {
                return None;
            }
            let one = sub(a)?;
            (1..k as usize).try_fold(one.clone(), |v, _| times(&v, &one))
        }
        _ => None,
    }
}

fn neg(e: Expr) -> Expr {
    match e {
        Expr::Neg(a) => *a,
        Expr::Num(v) => num(0.0 - v),
        e => Expr::Neg(Box::new(e)),
    }
}

fn sum(v: Vec<Expr>) -> Expr {
    v.into_iter().reduce(add).unwrap_or(num(0.0))
}

/// いつも 0 以上と分かる式なら、0 になる条件
fn square(e: &Expr) -> Option<Formula> {
    match e {
        Expr::Num(v) if *v > 0.0 => Some(Formula::False),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k > 0.0 && k % 2.0 == 0.0) => Some(chain((**a).clone(), Rel::Eq, num(0.0))),
        Expr::Call(crate::functions::Func::Abs, a) => Some(chain(a[0].clone(), Rel::Eq, num(0.0))),
        Expr::Bin(BinOp::Add, a, b) => Some(Formula::And(vec![square(a)?, square(b)?])),
        Expr::Bin(BinOp::Mul, a, b) => Some(Formula::Or(vec![square(a)?, square(b)?])),
        _ => None,
    }
}

/// 比べ $l\;r\;m$ の片側の区間: 値が `end` 以下（`up` が偽）・以上
fn ray(end: Expr, up: bool, open: bool) -> SetE {
    if up {
        SetE::Interval { lo: end, hi: num(f64::INFINITY), lo_open: open, hi_open: true }
    } else {
        SetE::Interval { lo: num(f64::NEG_INFINITY), hi: end, lo_open: true, hi_open: open }
    }
}

/// 木を作る途中: 符号で分けた場合の選び方（1・−1・0）と、選んだ場合の条件
struct Builder<'a> {
    n: &'a str,
    params: &'a Params,
    choice: Vec<i8>,
    /// 今までに会った、符号で分ける比べの数
    met: usize,
    /// 上極限・下極限の、文字の動き方
    tail: Option<Class>,
    guards: Vec<Formula>,
    /// その場合が起こらない
    empty: bool,
}

impl Builder<'_> {
    fn all(&mut self, v: &[Formula], yes: bool) -> Option<Vec<Tree>> {
        v.iter().map(|f| self.tree(f, yes)).collect()
    }

    /// 条件（`yes` が偽なら、その否定）の木
    fn tree(&mut self, f: &Formula, yes: bool) -> Option<Tree> {
        if !formula_uses(f, self.n) {
            return Some(Tree::Fixed(if yes { f.clone() } else { Formula::Not(Box::new(f.clone())) }));
        }
        let pair = |a: &Formula, b: &Formula| [a.clone(), b.clone()];
        Some(match f {
            Formula::And(v) => {
                let v = self.all(v, yes)?;
                if yes { Tree::And(v) } else { Tree::Or(v) }
            }
            Formula::Or(v) => {
                let v = self.all(v, yes)?;
                if yes { Tree::Or(v) } else { Tree::And(v) }
            }
            Formula::Not(a) => self.tree(a, !yes)?,
            Formula::Implies(a, b) => {
                let v = vec![self.tree(a, !yes)?, self.tree(b, yes)?];
                if yes { Tree::Or(v) } else { Tree::And(v) }
            }
            Formula::Nand(a, b) => self.tree(&Formula::And(pair(a, b).to_vec()), !yes)?,
            Formula::Nor(a, b) => self.tree(&Formula::Or(pair(a, b).to_vec()), !yes)?,
            Formula::Chain(c) => {
                let v = c.rels.iter().enumerate().map(|(k, r)| self.compare(&c.exprs[k], *r, &c.exprs[k + 1], yes)).collect::<Option<Vec<_>>>()?;
                if yes { Tree::And(v) } else { Tree::Or(v) }
            }
            _ => return None,
        })
    }

    /// 比べ 1 つ
    fn compare(&mut self, l: &Expr, r: Rel, m: &Expr, yes: bool) -> Option<Tree> {
        // 「でない」は、値のある式どうしなら逆の比べ
        let r = if yes {
            r
        } else {
            if crate::logic::domain(l) != Some(Formula::True) || crate::logic::domain(m) != Some(Formula::True) {
                return None;
            }
            match r {
                Rel::Lt => Rel::Ge,
                Rel::Le => Rel::Gt,
                Rel::Gt => Rel::Le,
                Rel::Ge => Rel::Lt,
                Rel::Eq => return None,
            }
        };
        if !l.uses_var(self.n) && !m.uses_var(self.n) {
            return Some(Tree::Fixed(chain(l.clone(), r, m.clone())));
        }
        // 定義した関数・数列の名前は開く
        let open = |e: &Expr| if e.uses_var(self.n) { crate::expand::expand(e, self.params).ok() } else { Some(e.clone()) };
        let (l, m) = (open(l)?, open(m)?);
        let mut vars = Vec::new();
        [&l, &m].iter().for_each(|e| e.collect_vars(&mut vars));
        vars.retain(|v| v != self.n && self.params.contains_key(v));
        crate::expand::note_params(&vars);
        // l が小さいほうの向きに
        let (l, m, r) = match r {
            Rel::Gt => (m, l, Rel::Lt),
            Rel::Ge => (m, l, Rel::Le),
            r => (l, m, r),
        };
        let leaf = |u: Expr, end: Expr, up: bool| {
            let set = if r == Rel::Eq { SetE::Finite(vec![end]) } else { ray(end, up, r == Rel::Lt) };
            Some(Tree::Leaf(Side::Plain(u), set))
        };
        // 書いたままで分かれている x² + y² ≤ 1 + 1/n
        if !l.uses_var(self.n) && only(&m, self.n, self.params) {
            return leaf(l, m, false);
        }
        if !m.uses_var(self.n) && only(&l, self.n, self.params) {
            return leaf(m, l, true);
        }
        // l − m = γ(点) + Σ α_i(点) β_i(番号)
        let mut groups: Vec<(Vec<Expr>, Expr)> = Vec::new();
        let (mut gamma, mut delta) = (Vec::new(), Vec::new());
        for (p, q) in products(&sub(l, m), self.n, self.params)? {
            if !q.uses_var(self.n) {
                gamma.push(mul(p, q));
            } else if only(&p, self.n, self.params) {
                delta.push(mul(p, q));
            } else {
                match groups.iter_mut().find(|g| g.1 == q) {
                    Some(g) => g.0.push(p),
                    None => groups.push((vec![p], q)),
                }
            }
        }
        let gamma = sum(gamma);
        let class = self.tail.clone().unwrap_or(Class::Index { p: 1, j: 0 });
        if !delta.is_empty() && tail::vanishes(&delta, self.n, &class, self.params) {
            delta.clear();
        }
        if groups.is_empty() {
            return leaf(gamma, neg(sum(delta)), false);
        }
        // 番号の式が 2 つ以上あれば、大きさの順に並べて、初めの 0 でない項の符号で（(x − t)² + y² ≤ 1 の −2xt と t²）
        if let Some(class) = self.tail.as_ref().filter(|_| r != Rel::Eq && (groups.len() > 1 || !delta.is_empty())) {
            let mut terms = groups.iter().map(|(a, b)| (sum(a.clone()), b.clone())).collect::<Vec<_>>();
            terms.push((gamma.clone(), num(1.0)));
            if !delta.is_empty() {
                terms.push((num(1.0), sum(delta.clone())));
            }
            if let Some(f) = eventually_below(terms, r == Rel::Le, self.n, class, self.params) {
                return Some(Tree::Fixed(f));
            }
        }
        // 番号だけの項も、同じ番号の式の倍なら α に
        if !delta.is_empty() {
            for d in delta {
                let (g, minus) = match &d {
                    Expr::Neg(a) => (&**a, true),
                    d => (d, false),
                };
                let (c, q) = match g {
                    Expr::Bin(BinOp::Mul, c, q) if !c.uses_var(self.n) => ((**c).clone(), (**q).clone()),
                    q => (num(1.0), q.clone()),
                };
                groups.iter_mut().find(|g| g.1 == q)?.0.push(if minus { neg(c) } else { c });
            }
        }
        let [(alpha, beta)] = <[_; 1]>::try_from(groups).ok()?;
        let alpha = sum(alpha);
        if r == Rel::Eq {
            return None;
        }
        // 符号で分ける
        let k = self.met;
        self.met += 1;
        let sign = *self.choice.get(k).unwrap_or(&1);
        let zero = square(&alpha).map(|z| (z, 1)).or_else(|| square(&neg(alpha.clone())).map(|z| (z, -1)));
        let known = zero.as_ref().map(|z| z.1);
        self.empty |= sign != 0 && known.is_some_and(|s| s != sign);
        self.guards.push(match (sign, zero) {
            (0, Some((z, _))) => z,
            (0, None) => chain(alpha.clone(), Rel::Eq, num(0.0)),
            (_, Some((z, _))) => Formula::Not(Box::new(z)),
            (s, None) => chain(alpha.clone(), if s > 0 { Rel::Gt } else { Rel::Lt }, num(0.0)),
        });
        if sign == 0 {
            return Some(Tree::Fixed(chain(gamma, r, num(0.0))));
        }
        // αβ + γ ≤ 0 は、α > 0 なら −γ/α ≥ β、α < 0 なら −γ/α ≤ β
        Some(Tree::Leaf(Side::Scaled { alpha, gamma }, ray(beta, sign > 0, r == Rel::Lt)))
    }
}

/// $\sum_i\alpha_i\,\beta_i(t)$ が、近づいた先でいつも負（`equal` なら 0 以下）になる点の条件。$\beta_i$ を大きい順に並べると、
/// 0 でない初めの $\alpha_i$ の項がほかの全部より大きくなるので、その符号で決まる
fn eventually_below(terms: Vec<(Expr, Expr)>, equal: bool, n: &str, class: &Class, params: &Params) -> Option<Formula> {
    let mut sorted: Vec<(Vec<Expr>, Expr)> = Vec::new();
    for (a, b) in terms {
        if a == num(0.0) {
            continue;
        }
        let mut at = sorted.len();
        let mut same = false;
        for (k, (_, c)) in sorted.iter().enumerate() {
            match tail::compare_size(&b, c, n, class, params)? {
                Ok(ratio) => {
                    // 同じ大きさなら、定数倍のときだけまとめる
                    if !tail::vanishes(&[b.clone(), neg(mul(ratio.clone(), c.clone()))], n, class, params) {
                        return None;
                    }
                    (at, same) = (k, true);
                    sorted[k].0.push(mul(a.clone(), ratio));
                    break;
                }
                Err(true) => {
                    at = k;
                    break;
                }
                Err(false) => {}
            }
        }
        if !same {
            sorted.insert(at, (vec![a], b));
        }
    }
    let mut out = if equal { Formula::True } else { Formula::False };
    for (a, b) in sorted.into_iter().rev() {
        let a = sum(a);
        let up = tail::sign_near(&b, n, class, params).filter(|s| *s != 0)? > 0;
        let below = chain(a.clone(), if up { Rel::Lt } else { Rel::Gt }, num(0.0));
        out = match a {
            // 係数が数なら、小さい項は効かない
            Expr::Num(v) if v != 0.0 => if (v > 0.0) == up { Formula::False } else { Formula::True },
            Expr::Num(_) => out,
            a => join(true, vec![below, join(false, vec![chain(a, Rel::Eq, num(0.0)), out])]),
        };
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 極限
// ---------------------------------------------------------------------------

/// 葉の条件（区間の端は、番号の無い式）
fn condition(side: &Side, set: &SetE) -> Option<Formula> {
    let whole = |e: &Expr| crate::logic::domain(e);
    match set {
        SetE::Empty => Some(Formula::False),
        SetE::Finite(v) => {
            let Side::Plain(u) = side else { return None };
            Some(Formula::Or(v.iter().map(|e| chain(u.clone(), Rel::Eq, e.clone())).collect()))
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            if lo.infinity_sign() == Some(1) || hi.infinity_sign() == Some(-1) {
                return Some(Formula::False);
            }
            let rel = |open: bool| if open { Rel::Lt } else { Rel::Le };
            let ends = [(lo, *lo_open, true), (hi, *hi_open, false)];
            let mut out = Vec::new();
            for (e, open, low) in ends {
                if e.infinity_sign().is_some() {
                    continue;
                }
                out.push(match side {
                    Side::Plain(u) if low => chain(e.clone(), rel(open), u.clone()),
                    Side::Plain(u) => chain(u.clone(), rel(open), e.clone()),
                    Side::Scaled { alpha, gamma } => chain(add(mul(alpha.clone(), e.clone()), gamma.clone()), rel(open), num(0.0)),
                });
            }
            if out.is_empty() {
                // どの値でもよい: 値のある所
                return match side {
                    Side::Plain(u) => whole(u),
                    Side::Scaled { alpha, gamma } => Some(Formula::And(vec![whole(alpha)?, whole(gamma)?])),
                };
            }
            Some(if out.len() == 1 { out.remove(0) } else { Formula::And(out) })
        }
        _ => None,
    }
}

/// 木の葉を書き換えて、条件に戻す
fn rebuilt(t: &Tree, leaf: &mut dyn FnMut(&SetE) -> Option<SetE>) -> Option<Formula> {
    Some(match t {
        Tree::Fixed(f) => f.clone(),
        Tree::Leaf(side, set) => condition(side, &leaf(set)?)?,
        Tree::And(v) => join(false, v.iter().map(|t| rebuilt(t, leaf)).collect::<Option<_>>()?),
        Tree::Or(v) => join(true, v.iter().map(|t| rebuilt(t, leaf)).collect::<Option<_>>()?),
    })
}

/// 「または」「かつ」（決まった真偽は外す）
fn join(or: bool, v: Vec<Formula>) -> Formula {
    let (stop, pass) = if or { (Formula::True, Formula::False) } else { (Formula::False, Formula::True) };
    if v.contains(&stop) {
        return stop;
    }
    let mut out: Vec<Formula> = Vec::new();
    for f in v {
        if f != pass && !out.contains(&f) {
            out.push(f);
        }
    }
    match out.len() {
        0 => pass,
        1 => out.remove(0),
        _ if or => Formula::Or(out),
        _ => Formula::And(out),
    }
}

/// 標本の番号で値が変わらない式を、いつも同じ値とみなしてよいか: 番号が $(-1)^n$・三角関数・余り・床の中にだけ出る。
/// $e^{-(n-5000)^2}$ のように、標本の間にだけ山のある式は、丸めで変わらなく見えるだけかもしれない
fn repeats(e: &Expr, n: &str) -> bool {
    use crate::functions::Func;
    if !e.uses_var(n) {
        return true;
    }
    match e {
        Expr::Neg(a) => repeats(a, n),
        Expr::Bin(BinOp::Pow, a, k) if k.uses_var(n) => {
            let one = |e: &Expr| matches!(e, Expr::Num(v) if v.abs() == 1.0);
            one(a) || matches!(&**a, Expr::Neg(b) if one(b))
        }
        Expr::Bin(_, a, b) => repeats(a, n) && repeats(b, n),
        Expr::Call(Func::Sin | Func::Cos | Func::Mod | Func::Floor | Func::Ceil | Func::Round, _) => true,
        Expr::Call(Func::Abs, a) => a.iter().all(|a| repeats(a, n)),
        _ => false,
    }
}

/// 番号に数を入れた木の条件
fn placed(t: &Tree, n: &str, at: i64) -> Option<Formula> {
    let value = num(at as f64);
    rebuilt(t, &mut |s| Some(s.rewrite_exprs(&|x| matches!(x, Expr::Var(v) if v == n).then(|| value.clone()))))
}

/// [`limit`]。初めのうちだけ向きが違う列（$(x-\frac1n)^2$ の、点を入れた値）は、初めの何個かを 1 つずつ書いて、残りの極限とつなぐ
fn after_some(t: &Tree, e: &Endless, most: i64, params: &Params) -> Option<Formula> {
    if e.tail.is_some() {
        return limit(t, e, params);
    }
    std::iter::once(0).chain((0..).map(|k| 1 << k)).take_while(|k| *k <= most).find_map(|skip| {
        let rest = limit(t, &Endless { from: e.from + e.step * skip, n: e.n.clone(), body: Formula::True, tail: None, ..*e }, params)?;
        let first = (0..skip).map(|k| placed(t, &e.n, e.from + e.step * k)).collect::<Option<Vec<_>>>()?;
        Some(join(e.or, first.into_iter().chain([rest]).collect()))
    })
}

/// 木の $\bigcup_n$（`or`）・$\bigcap_n$・上極限・下極限
fn limit(t: &Tree, e: &Endless, params: &Params) -> Option<Formula> {
    match t {
        Tree::Fixed(f) => return Some(f.clone()),
        Tree::And(v) if !e.or => return Some(join(false, v.iter().map(|t| limit(t, e, params)).collect::<Option<_>>()?)),
        Tree::Or(v) if e.or => return Some(join(true, v.iter().map(|t| limit(t, e, params)).collect::<Option<_>>()?)),
        _ => {}
    }
    if let Some(class @ Class::Side { .. }) = &e.tail {
        return rebuilt(t, &mut |s| tail::limit_leaf(s, &e.n, class, params));
    }
    (1..=tail::PERIODS).find_map(|p| {
        let parts = (0..p)
            .map(|j| {
                if e.tail.is_some() {
                    return rebuilt(t, &mut |s| tail::limit_leaf(s, &e.n, &Class::Index { p, j }, params));
                }
                let first = e.from + e.step * j;
                let at = |m: f64| first as f64 + (e.step * p) as f64 * m;
                // どの葉も同じ向きに変わるか（1 なら広くなる）
                let mut way = 0;
                rebuilt(t, &mut |s| {
                    let g = tail::growth(s, &e.n, &at, params)?;
                    let still = |s: &SetE| matches!(s, SetE::Interval { lo, hi, .. } if repeats(lo, &e.n) && repeats(hi, &e.n));
                    if g == 0 && !still(s) {
                        return None;
                    }
                    if g != 0 && way == -g {
                        return None;
                    }
                    way = if way == 0 { g } else { way };
                    Some(SetE::Empty)
                })?;
                if way == 0 || (way > 0) != e.or {
                    return placed(t, &e.n, first);
                }
                rebuilt(t, &mut |s| tail::limit_leaf(s, &e.n, &Class::Index { p: e.step * p, j: first }, params))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(join(e.or, parts))
    })
}

/// 番号の入った $(-1)^n$ があるか
fn has_sign(f: &Formula, n: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|x| {
        found.set(found.get() || matches!(x, Expr::Bin(BinOp::Pow, a, k) if k.uses_var(n) && matches!(&**a, Expr::Neg(b) if **b == num(1.0))));
        None
    });
    found.get()
}

/// 決まれば、番号の無い条件
fn solve(e: &Endless, coords: &[String], most: i64, params: &Params) -> Option<Formula> {
    if let Some(Class::Index { .. }) = e.tail {
        // 平面の式の中の (−1)^n は、番号の偶奇で分けて、それぞれの値に（(x − (−1)^n)² を開いても、点の式と番号の式に分かれるように）
        let half = |j: f64| {
            let at = add(mul(num(2.0), Expr::Var(e.n.clone())), num(j));
            let body = e.body.rewrite_exprs(&|x| matches!(x, Expr::Var(v) if *v == e.n).then(|| at.clone()));
            body.rewrite_exprs(&|x| match tail::settled_signs(x, &e.n, params) {
                s if s != *x => Some(s),
                _ => None,
            })
        };
        if has_sign(&e.body, &e.n) {
            let parts = [0.0, 1.0].map(|j| half(j)).into_iter().map(|body| (!has_sign(&body, &e.n)).then(|| solve(&Endless { n: e.n.clone(), body, tail: e.tail.clone(), ..*e }, coords, most, params)).flatten());
            if let Some(v) = parts.collect::<Option<Vec<_>>>() {
                return Some(join(e.or, v));
            }
        }
    }
    let body = crate::logic::resolve(&e.body, coords, &crate::expand::set_def).ok()?;
    if crate::logic::has_quantifier(&body, &crate::expand::set_def) || crate::logic::has_topology(&body, &crate::expand::set_def) {
        return None;
    }
    let build = |choice: Vec<i8>| -> Option<(Tree, Builder)> {
        let mut b = Builder { n: &e.n, params, choice, met: 0, tail: e.tail.clone(), guards: Vec::new(), empty: false };
        let t = b.tree(&body, true)?;
        Some((t, b))
    };
    let (first, b) = build(Vec::new())?;
    if b.met == 0 {
        return after_some(&first, e, most, params);
    }
    if b.met > MIXED {
        return None;
    }
    let mut parts = Vec::new();
    for case in 0..3usize.pow(b.met as u32) {
        let choice = (0..b.met).map(|k| [1, -1, 0][case / 3usize.pow(k as u32) % 3]).collect();
        let (t, b) = build(choice)?;
        if b.empty {
            continue;
        }
        let f = after_some(&t, e, most, params)?;
        parts.push(join(false, b.guards.into_iter().chain([f]).collect()));
    }
    Some(join(true, parts))
}

// ---------------------------------------------------------------------------
// 書き方を読む
// ---------------------------------------------------------------------------

/// 点を集合に包んだ所属 `p ∈ {p ∣ 条件}` の中の ⋃・⋂（`logic::as_set` が包む）
fn inner(f: &Formula) -> &Formula {
    match f {
        Formula::In(p, SetE::Builder { point, cond }) if p == point && matches!(**cond, Formula::Big { .. }) => cond,
        Formula::Set(SetE::Builder { cond, .. }) if matches!(**cond, Formula::Big { .. }) => cond,
        f => f,
    }
}

/// 書いた ⋃・⋂・∃・∀ を、番号・実数の文字の無い条件に。上極限・下極限の定義の形（[`nets`]）なら、近づく側ごとに解く
fn settle(f: &Formula, coords: &[String], most: i64, params: &Params) -> Option<Formula> {
    let Some(net) = nets::read(f, params) else {
        let e = read(f, params).filter(|e| !coords.contains(&e.n))?;
        return solve(&e, coords, most, params);
    };
    if coords.contains(&net.letter) {
        return None;
    }
    let one = |class: Class| solve(&Endless { or: net.upper, n: net.letter.clone(), from: 1, step: 1, body: net.body.clone(), tail: Some(class) }, coords, most, params);
    match &net.to {
        To::Index => one(Class::Index { p: 1, j: 0 }),
        To::Real { to, sides, center } => {
            let mut parts = sides.iter().map(|side| one(Class::Side { to: to.clone(), side: *side })).collect::<Option<Vec<_>>>()?;
            if *center {
                parts.push(crate::logic::substitute(&net.body, &|v: &str| (v == net.letter).then(|| to.clone())));
            }
            Some(join(net.upper, parts))
        }
    }
}

fn read(f: &Formula, params: &Params) -> Option<Endless> {
    match f {
        Formula::Big { or, vars: Expr::Var(n), cond, body } => {
            let (from, step) = tail::endless_count(n, cond, params)?;
            if matches!(inner(body), Formula::Big { .. }) {
                return None;
            }
            Some(Endless { or: *or, n: n.clone(), from, step, body: (**body).clone(), tail: None })
        }
        // `families::quantified` の作る形・∃n ∈ ℕ
        Formula::Quant { exists, var, range: Some(range), body } => {
            let whole = Formula::In(Expr::Var(var.clone()), (**range).clone());
            let (more, body) = match (&**body, exists) {
                (Formula::And(v), true) if v.len() == 2 => (Some(&v[0]), &v[1]),
                (Formula::Implies(m, b), false) => (Some(&**m), &**b),
                (b, _) => (None, b),
            };
            let count = |f: Formula| tail::endless_count(var, &f, params);
            let (from, step) = match (&**range, more) {
                (SetE::Numbers('ℕ' | 'ℤ'), Some(m)) if count(Formula::And(vec![whole.clone(), m.clone()])).is_some() => count(Formula::And(vec![whole, m.clone()]))?,
                (SetE::Numbers('ℕ'), _) => {
                    // ほかの条件は、中身の一部
                    let Formula::Quant { body, .. } = f else { return None };
                    return Some(Endless { or: *exists, n: var.clone(), from: 1, step: 1, body: (**body).clone(), tail: None });
                }
                _ => return None,
            };
            Some(Endless { or: *exists, n: var.clone(), from, step, body: body.clone(), tail: None })
        }
        _ => None,
    }
}

/// 終わりの無い番号の、平面・空間の ⋃・⋂ の集合（解析器の `logic_atom` から）。番号が有限個か、数直線の集合なら None（今までの道）
pub(crate) fn endless(union: bool, vars: &Expr, cond: &Formula, body: &Formula) -> Option<SetE> {
    let Expr::Var(n) = vars else { return None };
    let set = crate::logic::as_set(body)?;
    // ⋂_{ε>0} の ε は実数（番号 1, 2, 3, … と読むと、ε = 1 の集合になってしまう）
    if super::nets::real_range(vars, cond).is_some() {
        return None;
    }
    let params = crate::expand::sliders();
    let size = crate::logic::arity(&set, &crate::expand::set_def).ok().filter(|k| (2..=3).contains(k))?;
    tail::endless_count(n, cond, &params)?;
    let point = crate::logic::standard_point(size).ok()?;
    let big = Formula::Big { or: union, vars: vars.clone(), cond: Box::new(cond.clone()), body: Box::new(Formula::In(point.clone(), set.clone())) };
    if !super::families::in_scope() {
        if let Some(s) = opened(&point, &big, &params) {
            return Some(super::complex_sets::marked(s, &set));
        }
        if let Some(s) = super::complex_sets::endless(&point, &big) {
            return Some(s);
        }
    }
    super::families::quantified(union, vars, cond, body)
}

pub(super) fn opened(point: &Expr, f: &Formula, params: &Params) -> Option<SetE> {
    let coords: Vec<String> = crate::logic::components(point).iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
    let cond = settle(f, &coords, FEW, params)?;
    Some(SetE::Builder { point: point.clone(), cond: Box::new(cond) })
}

/// 集合の中の、終わりの無い平面の ⋃・⋂・上極限・下極限を、極限の条件に（決まらない所はそのまま。上極限の行と、定義を使う所から）
pub(crate) fn open(s: SetE) -> SetE {
    if super::families::in_scope() {
        return s;
    }
    let two = |a: Box<SetE>, b: Box<SetE>| (Box::new(open(*a)), Box::new(open(*b)));
    match s {
        SetE::Builder { point: point @ Expr::Tuple(_), cond } => {
            let params = crate::expand::sliders();
            // 複素数の集合の ⋃・⋂ は、直した後も複素数の集合（文書 34 の NS4）
            let each = super::complex_sets::each_of(&cond);
            match opened(&point, &cond, &params).or_else(|| super::complex_sets::endless(&point, &cond)) {
                Some(s) => each.map_or(s.clone(), |e| super::complex_sets::marked(s, &e)),
                None => SetE::Builder { point, cond },
            }
        }
        SetE::Union(a, b) => {
            let (a, b) = two(a, b);
            SetE::Union(a, b)
        }
        SetE::Inter(a, b) => {
            let (a, b) = two(a, b);
            SetE::Inter(a, b)
        }
        SetE::Diff(a, b) => {
            let (a, b) = two(a, b);
            SetE::Diff(a, b)
        }
        SetE::Complement(a) => SetE::Complement(Box::new(open(*a))),
        s => s,
    }
}

/// 漸化式の段の終わりの無い ⋃・⋂（$p\in\bigcap_nC_n$）なら、段を並べて調べた答え（`belongs.rs` から）
pub(crate) fn along(f: &Formula, params: &Params, test: &mut dyn FnMut(&Expr, &SetE) -> Option<bool>) -> Option<Result<bool, String>> {
    if !super::families::any_recursion() {
        return None;
    }
    let e = read(f, params)?;
    let Formula::In(p, set) = &e.body else { return None };
    // 段の行が縮める 1 次の写像の合併なら、有理数の所属は厳密に決まる（文書 42 の ST9）
    let stages = super::recursion::limit::stage_of(&e.n, set).map(|recursion| Stages { or: e.or, from: e.from, step: e.step, recursion });
    if let Some(v) = stages.and_then(|s| super::recursion::limit::decide(p, &s)) {
        return Some(Ok(v));
    }
    super::recursion::along(e.or, &e.n, e.from, e.step, set, &mut |s| test(p, s))
}

/// 集合が、漸化式の段の終わりの無い ⋂・⋃ そのものなら、その段（文書 42 の ST9）
pub(crate) fn stages(s: &SetE) -> Option<Stages> {
    let SetE::Builder { point: point @ Expr::Var(_), cond } = s else { return None };
    let e = read(cond, &crate::expand::sliders())?;
    match &e.body {
        Formula::In(p, set) if p == point => super::recursion::limit::stage_of(&e.n, set).map(|recursion| Stages { or: e.or, from: e.from, step: e.step, recursion }),
        _ => None,
    }
}

/// 点を入れた後の、番号だけの ∃・∀（終わりの無いもの）を、番号の無い条件に（`belongs.rs` から）
pub(crate) fn decided(f: &Formula, params: &Params) -> Option<Formula> {
    let (body, n) = match nets::read(f, params) {
        Some(net) => (net.body, net.letter),
        None => read(f, params).map(|e| (e.body, e.n))?,
    };
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    if !vars.iter().all(|v| *v == n || params.contains_key(v)) {
        return None;
    }
    settle(f, &["x".into()], MANY, params)
}
