//! $p$ 進の行（文書 42 の ST9）。文の書き直しは `textbook/padic.rs`、数の計算は `padic.rs`、図は `tree.rs`。
//!
//! - 値だけの行 $\lvert12\rvert_2$・$v_2(12)$ と、決めた距離 $d(x,y)=\lvert x-y\rvert_2$ の行: 値と、余りで分けた木
//! - 文字どうしの決まり（[`law`]）: $\lvert xy\rvert_p=\lvert x\rvert_p\lvert y\rvert_p$・$\lvert x+y\rvert_p\le\max(\lvert x\rvert_p,\lvert y\rvert_p)$・
//!   $v_p(xy)=v_p(x)+v_p(y)$ など。積の形に分けた両辺が同じか、強い三角不等式（左の中身が、右の中身の整数倍の和）で示せるときだけ真、
//!   小さい分数の反例が見つかれば偽、どちらでもなければ「決められません」。文字に ∀ が無ければ、どんな有理数でもと読む
//! - `@padicin(2) …`（$\text{in }\mathbb Q_2$）: 等比級数を $p$ 進の距離で足した和。ふつうの行 $\sum2^n=-1$ は実数の級数のまま（偽）で、
//!   $p$ 進なら成り立つことだけを注に書く

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::tree::{held, Path, Tree};
use super::{open, truth};
use crate::exact::num::{as_int, rat_of_literal, Int, Rat};
use crate::functions::Func;
use crate::padic;
use crate::parser::{BinOp, Expr, Formula, Rel};
use crate::scene::Scene;
use crate::textbook::padic::{call, definition, exponential, fraction, parsed, slider, value, Value, COUNT, DEFINED, NORM};
use crate::views::set_of_sets::{matching, outside, quoted};
use crate::views::{Row, Shaped};

/// 数の文（説明用）
fn shown(q: &Rat) -> String {
    crate::views::recursion::limit::shown(q)
}

/// 下付きの数字
fn small(p: &Int) -> String {
    p.to_string().chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32('₀' as u32 + d)).unwrap_or(c)).collect()
}

/// $p^{-v}$ の文
fn powered(p: &Int, v: Option<i64>) -> String {
    match v {
        None => "0".into(),
        Some(0) => "1".into(),
        Some(v) => format!("{p}^{}", if v > 0 { format!("(−{v})") } else { (-v).to_string() }),
    }
}

const REAL: &str = "p 進の絶対値・付値は、有理数の値にだけ使えます（実数の文字 x の関数としては描けません。ℤ の集合の条件か、∀x∈ℚ の文に書いてください）";

fn missing(p: &str) -> String {
    format!("変数 '{p}' はここでは使えません（p 進の p は、素数の値のスライダーにしてください）")
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if let Some(rest) = text.strip_prefix("@padicin(") {
        return local(row, rest);
    }
    if text == DEFINED {
        crate::expand::set_kind("付値の定義".into());
        let mut s = Scene::new("付値 v_p(x) の定義");
        s.note("x を割り切る p のべき p^k の、最大の k。v_2(12) = 2 のように、ほかの行で使えます");
        s.note("v_p(0) = ∞、分数は v_p(a/b) = v_p(a) − v_p(b) と約束します");
        return Ok(Shaped::Scene(s));
    }
    if !text.contains(NORM) && !text.contains(COUNT) {
        return Ok(Shaped::No);
    }
    let of = |n: &str| {
        let q = slider(row.params, n);
        if q.is_some() {
            crate::expand::note_params(&[n.to_string()]);
        }
        q
    };
    if let Some((name, args, body)) = definition(text) {
        return metric(row, &name, &args, &body);
    }
    // 番号が全部決まる Σ・Π の式と等式（$\sum_{p\mid360}\nu_p(360)=6$）は、値を計算する今までの道で
    if ["@sum", "@prod"].iter().any(|w| text.contains(w)) && settled(text, row.params) {
        return Ok(Shaped::No);
    }
    if let Some((0, end, norm, p, x)) = call(text, 0).filter(|c| c.1 == text.len()) {
        let _ = end;
        return single(row, norm, &p, &x, &of);
    }
    if outside(text, |c| "=<>≤≥≠∧∨⇒⇔".contains(c)).is_empty() && !text.starts_with("@forall(") && !text.starts_with("@exists(") {
        // 文字の残った式
        let e = parsed(text).ok_or("p 進の値の式を読めません")?;
        value(&e, &of)?;
        return Err(REAL.into());
    }
    law(row).map(Shaped::Scene)
}

/// 式と等式の行の文字が、Σ・Π の番号とスライダーだけで、級数でもないか
fn settled(text: &str, params: &crate::eval::Params) -> bool {
    let Ok(chains) = crate::parser::parse_system_with(text, &crate::expand::names()) else { return false };
    let endless = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            found.set(found.get() || matches!(e, Expr::Binder { args, .. } if args.iter().any(|a| a.infinity_sign().is_some())));
            None
        });
        found.get()
    };
    chains.iter().flat_map(|c| &c.exprs).all(|e| {
        let moving = crate::discrete::moving::letters(e);
        !endless(e) && crate::limits_state::row::free(e).iter().all(|n| moving.contains(n) || params.contains_key(n))
    })
}

/// 値だけの行
fn single(row: &Row, norm: bool, p: &str, x: &str, of: &dyn Fn(&str) -> Option<Rat>) -> Result<Shaped, String> {
    if p == "∞" {
        return Ok(Shaped::Rewrite(format!("abs({x})")));
    }
    let (pe, xe) = (parsed(p).ok_or("p を読めません")?, parsed(x).ok_or("p 進の値の中の式を読めません")?);
    let Some(q) = value(&pe, of)?.and_then(Value::number) else { return Err(missing(p)) };
    let q = padic::prime(&q)?;
    let Some(v) = value(&xe, of)?.and_then(Value::number) else {
        return Err(format!("{} は有理数の値に決まりません。p 進の絶対値・付値は、有理数にだけ使えます（ベクトルのノルムは ‖x‖ と書いてください）", quoted(x)));
    };
    let times = padic::valuation(&v, &q);
    let why = match times {
        None => "0 は何回でも割れるので".to_string(),
        Some(t) if t >= 0 => format!("{q} で {t} 回割れる"),
        Some(t) => format!("分母が {q} で {} 回割れる", -t),
    };
    // |a − b| は 2 点の距離、ほかは 0 との距離
    let pair = match &xe {
        Expr::Bin(BinOp::Sub, a, b) => value(a, of)?.and_then(Value::number).zip(value(b, of)?.and_then(Value::number)),
        _ => None,
    };
    let inner = match &pair {
        Some((a, b)) if *b < Rat::ZERO => format!("{} − ({})", shown(a), shown(b)),
        Some((a, b)) => format!("{} − {}", shown(a), shown(b)),
        None => shown(&v),
    };
    let head = if norm {
        let n = padic::norm(&v, &q);
        let power = powered(&q, times);
        let tail = if power == shown(&n) { String::new() } else { format!(" = {power}") };
        format!("{q} 進の絶対値 |{inner}|{} = {}{tail}", small(&q), shown(&n))
    } else {
        format!("付値 v{}({inner}) = {}", small(&q), times.map_or("∞".into(), |t| t.to_string().replace('-', "−")))
    };
    let mut s = Scene::new(format!("{head}（{why}）"));
    let (a, b) = pair.unwrap_or((v, Rat::ZERO));
    if let Some(tree) = Tree::of(row, &q, padic::valuation(&(&a - &b), &q).map_or(0, |v| v.max(0) as u32 + 1)) {
        let leaf = |x: &Rat| padic::residue(x, &q, tree.depth).and_then(|r| u64::try_from(r).ok());
        match (leaf(&a), leaf(&b)) {
            (Some(i), Some(j)) => {
                if row.draw {
                    tree.draw(row, &mut s, &[Path { leaf: i, name: shown(&a) }, Path { leaf: j, name: shown(&b) }], false);
                }
                told(&mut s, &tree, i, j);
            }
            _ => s.note(format!("分母に {q} が残る数は、{q} 進の整数でないので、この木の上にはありません")),
        }
    }
    Ok(Shaped::Scene(s))
}

fn told(s: &mut Scene, tree: &Tree, a: u64, b: u64) {
    let k = tree.shared(a, b);
    s.note(if a == b {
        format!("2 点は、描いた {} 段すべてで同じ枝", tree.depth)
    } else {
        format!("2 点は {k} 段目まで同じ枝なので、差の {} 進の絶対値は {}", tree.p, powered(&Int::from(tree.p), Some(i64::from(k))))
    });
}

/// 決めた距離・大きさの行 $d(x,y)=\lvert x-y\rvert_p$
fn metric(row: &Row, name: &str, args: &[String], body: &str) -> Result<Shaped, String> {
    let shown_name = crate::expand::pretty_name(name.trim_matches(['{', '}']));
    let (_, _, _, p, _) = call(body, 0).ok_or("p 進の値を読めません")?;
    let e = parsed(body).ok_or("p 進の値の式を読めません")?;
    let of = |n: &str| slider(row.params, n).inspect(|_| crate::expand::note_params(&[n.to_string()]));
    let q = match parsed(&p).map(|e| value(&e, &of)).transpose()?.flatten().and_then(Value::number) {
        Some(q) => padic::prime(&q)?,
        None if p == "∞" => return Ok(Shaped::No),
        None => return Err(missing(&p)),
    };
    crate::expand::mark_def_line(name, None);
    let mut s = Scene::new(format!("{shown_name}({}) の定義（{q} 進の値。引数は有理数）", args.join(", ")));
    let Some(tree) = Tree::of(row, &q, 0).filter(|_| args.len() <= 2) else { return Ok(Shaped::Scene(s)) };
    let n = tree.leaves();
    let a = held(row, &tree, "uba").unwrap_or(1);
    let b = if args.len() == 2 { held(row, &tree, "ubb").unwrap_or((1 + tree.p.pow(tree.depth.saturating_sub(1).min(2))) % n) } else { 0 };
    let at = |v: &str| if args.first().is_some_and(|x| x == v) { Some(Rat::from(a)) } else if args.get(1).is_some_and(|y| y == v) { Some(Rat::from(b)) } else { of(v) };
    if let Some(v) = value(&e, &at)? {
        let v = match v {
            Value::Number(q) => shown(&q),
            Value::Endless => "∞".into(),
        };
        let given = if args.len() == 2 { format!("{a}, {b}") } else { a.to_string() };
        s.note(format!("{shown_name}({given}) = {v}"));
    }
    if row.draw {
        let mut paths = vec![Path { leaf: a, name: a.to_string() }];
        if args.len() == 2 || a != 0 {
            paths.push(Path { leaf: b, name: b.to_string() });
        }
        tree.draw(row, &mut s, &paths, args.len() == 2);
    }
    told(&mut s, &tree, a, b);
    if args.len() == 2 {
        s.note("葉の 2 つの点をつかんで横に動かすと、同じ枝の長さと距離が変わります");
    }
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 文字どうしの決まり
// ---------------------------------------------------------------------------

/// 文字の多項式（文字と次数の並び → 係数）
type Poly = BTreeMap<Vec<(String, u32)>, Rat>;

fn poly(e: &Expr, of: &dyn Fn(&str) -> Option<Rat>) -> Option<Poly> {
    let one = |q: Rat| -> Poly { if q.is_zero() { Poly::new() } else { Poly::from([(Vec::new(), q)]) } };
    let add = |mut a: Poly, b: Poly| {
        for (k, c) in b {
            let v = a.remove(&k).unwrap_or(Rat::ZERO) + c;
            if !v.is_zero() {
                a.insert(k, v);
            }
        }
        a
    };
    let mul = |a: &Poly, b: &Poly| {
        let mut out = Poly::new();
        for (j, x) in a {
            for (k, y) in b {
                let mut m: BTreeMap<String, u32> = j.iter().cloned().collect_tree();
                k.iter().for_each(|(v, n)| *m.entry(v.clone()).or_default() += n);
                out = add(out, Poly::from([(m.into_iter().collect(), x * y)]));
            }
        }
        out
    };
    match e {
        Expr::Num(v) => Some(one(rat_of_literal(*v)?)),
        Expr::Var(v) => Some(of(v).map_or_else(|| Poly::from([(vec![(v.clone(), 1)], Rat::ONE)]), one)),
        Expr::Neg(a) => Some(mul(&poly(a, of)?, &one(Rat::from(-1)))),
        Expr::Bin(BinOp::Add, a, b) => Some(add(poly(a, of)?, poly(b, of)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(add(poly(a, of)?, mul(&poly(b, of)?, &one(Rat::from(-1))))),
        Expr::Bin(BinOp::Mul, a, b) => Some(mul(&poly(a, of)?, &poly(b, of)?)),
        Expr::Bin(BinOp::Div, a, b) => {
            let b = value(b, of).ok()??.number().filter(|b| !b.is_zero())?;
            Some(mul(&poly(a, of)?, &one(Rat::ONE / b)))
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if !(0.0..=12.0).contains(&k) || k.fract() != 0.0 {
                return None;
            }
            let a = poly(a, of)?;
            Some((0..k as u32).fold(one(Rat::ONE), |r, _| mul(&r, &a)))
        }
        _ => None,
    }
}

/// $c\prod_i\lvert f_i\rvert_p^{k_i}$（$c$ は正の有理数。$f_i$ は文字か、係数に共通の約数の無い多項式）
#[derive(Debug, Clone, PartialEq)]
struct Product {
    c: Rat,
    factors: BTreeMap<Poly, i64>,
}

/// 比べる片側
#[derive(Debug, Clone, PartialEq)]
enum Side {
    One(Product),
    /// いちばん大きいもの
    Max(Vec<Side>),
    Sum(Vec<Side>),
}

struct Prover<'a> {
    /// $p$ の文字・値（文字のままなら None）
    p: Option<Int>,
    of: &'a dyn Fn(&str) -> Option<Rat>,
    whole: &'a dyn Fn(&str) -> bool,
}

impl Prover<'_> {
    fn constant(c: Rat) -> Product {
        Product { c, factors: BTreeMap::new() }
    }

    fn times(a: &Product, b: &Product, k: i64) -> Option<Product> {
        if k < 0 && b.c.is_zero() {
            return None;
        }
        let mut out = Product { c: &a.c * padic::power(&b.c, k), factors: a.factors.clone() };
        for (f, n) in &b.factors {
            let v = out.factors.entry(f.clone()).or_default();
            *v += n * k;
            if *v == 0 {
                out.factors.remove(f);
            }
        }
        Some(out)
    }

    /// $\lvert c\rvert_p$（$p$ が文字のままなら、±1 だけ）
    fn size(&self, c: &Rat) -> Option<Rat> {
        match &self.p {
            Some(p) => Some(padic::norm(c, p)),
            None => (*c == Rat::ONE || *c == Rat::from(-1) || c.is_zero()).then(|| if c.is_zero() { Rat::ZERO } else { Rat::ONE }),
        }
    }

    /// $\lvert c\rvert_p\le1$ か（$p$ が文字のままなら、整数だけ）
    fn whole_size(&self, c: &Rat) -> bool {
        match &self.p {
            Some(p) => padic::norm(c, p) <= Rat::ONE,
            None => as_int(c).is_some(),
        }
    }

    /// $\lvert e\rvert_p$ を、因数の積に
    fn norm(&self, e: &Expr) -> Option<Product> {
        match e {
            Expr::Neg(a) => self.norm(a),
            Expr::Bin(BinOp::Mul, a, b) => Self::times(&self.norm(a)?, &self.norm(b)?, 1),
            Expr::Bin(BinOp::Div, a, b) => Self::times(&self.norm(a)?, &self.norm(b)?, -1),
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(k) if k.fract() == 0.0 && k.abs() <= 64.0 => Self::times(&Self::constant(Rat::ONE), &self.norm(a)?, k as i64),
                _ => None,
            },
            // p そのものの文字
            Expr::Var(v) if v == "p" && self.p.is_none() => None,
            e => {
                let f = poly(e, self.of)?;
                if f.is_empty() {
                    return Some(Self::constant(Rat::ZERO));
                }
                if let (1, Some((m, c))) = (f.len(), f.iter().next()) {
                    let factors = m.iter().map(|(v, n)| (Poly::from([(vec![(v.clone(), 1)], Rat::ONE)]), i64::from(*n))).collect_tree();
                    return Some(Product { c: self.size(c)?, factors });
                }
                let (c, f) = primitive(f);
                Some(Product { c: self.size(&c)?, factors: BTreeMap::from([(f, 1)]) })
            }
        }
    }

    /// 絶対値の式
    fn side(&self, e: &Expr) -> Option<Side> {
        if let Some(q) = value(e, self.of).ok().flatten().and_then(Value::number) {
            return (q >= Rat::ZERO).then(|| Side::One(Self::constant(q)));
        }
        let one = |e: &Expr| match self.side(e)? {
            Side::One(p) => Some(p),
            _ => None,
        };
        match e {
            Expr::Op { op, args } if op == "padicabs" && args.len() == 2 => self.norm(&args[1]).map(Side::One),
            Expr::Bin(BinOp::Mul, a, b) => Self::times(&one(a)?, &one(b)?, 1).map(Side::One),
            Expr::Bin(BinOp::Div, a, b) => Self::times(&one(a)?, &one(b)?, -1).map(Side::One),
            Expr::Bin(BinOp::Add, a, b) => Some(Side::Sum(vec![self.side(a)?, self.side(b)?])),
            Expr::Bin(BinOp::Pow, b, k) if self.is_p(b) => {
                // p^(−v_p(x)) = |x|_p
                let Side::One(q) = self.logarithm(k)? else { return None };
                Self::times(&Self::constant(Rat::ONE), &q, -1).map(Side::One)
            }
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(k) if k.fract() == 0.0 => Self::times(&Self::constant(Rat::ONE), &one(a)?, k as i64).map(Side::One),
                _ => None,
            },
            Expr::Call(Func::Max, v) => v.iter().map(|a| self.side(a)).collect::<Option<_>>().map(Side::Max),
            _ => None,
        }
    }

    fn is_p(&self, e: &Expr) -> bool {
        match (e, &self.p) {
            (Expr::Var(v), None) => v == "p",
            (e, Some(p)) => value(e, self.of).ok().flatten().and_then(Value::number) == Some(Rat::from(p.clone())),
            _ => false,
        }
    }

    /// 付値の式 $E$ を、$p^{-E}$ の形に（min は max に）
    fn logarithm(&self, e: &Expr) -> Option<Side> {
        if let Some(k) = value(e, self.of).ok().flatten().and_then(Value::number) {
            let k = i64::try_from(as_int(&k)?).ok()?;
            return if k == 0 { Some(Side::One(Self::constant(Rat::ONE))) } else { Some(Side::One(Self::constant(padic::power(&Rat::from(self.p.clone()?), -k)))) };
        }
        let one = |e: &Expr| match self.logarithm(e)? {
            Side::One(p) => Some(p),
            _ => None,
        };
        let unit = Self::constant(Rat::ONE);
        match e {
            Expr::Op { op, args } if op == "valuation" && args.len() == 2 => self.norm(&args[1]).map(Side::One),
            Expr::Neg(a) => Self::times(&unit, &one(a)?, -1).map(Side::One),
            Expr::Bin(BinOp::Add, a, b) => Self::times(&one(a)?, &one(b)?, 1).map(Side::One),
            Expr::Bin(BinOp::Sub, a, b) => Self::times(&one(a)?, &one(b)?, -1).map(Side::One),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (k, e) = if let Expr::Num(k) = **a { (k, b) } else if let Expr::Num(k) = **b { (k, a) } else { return None };
                (k.fract() == 0.0).then(|| Self::times(&unit, &one(e)?, k as i64).map(Side::One)).flatten()
            }
            Expr::Call(Func::Min, v) => v.iter().map(|a| self.logarithm(a)).collect::<Option<_>>().map(Side::Max),
            _ => None,
        }
    }

    /// いつも $a\le b$ と示せるか（示せたときの理由）
    fn below(&self, a: &Side, b: &Side) -> Option<&'static str> {
        const STRONG: &str = "強い三角不等式 |x + y|_p ≤ max(|x|_p, |y|_p)（標準の事実）から";
        const SAME: &str = "絶対値は積の形に分かれるので（|xy|_p = |x|_p·|y|_p）、両辺が同じ";
        match a {
            Side::Max(v) => return v.iter().map(|a| self.below(a, b)).try_fold(SAME, |w, r| r.map(|r| if r == STRONG { r } else { w })),
            Side::Sum(_) => return (a == b).then_some(SAME),
            Side::One(_) => {}
        }
        let Side::One(one) = a else { return None };
        if one.c.is_zero() {
            return Some("左辺はいつも 0");
        }
        let parts = pieces(b);
        if parts.contains(&one) {
            return Some(SAME);
        }
        // 整数を整数の係数でつないだ数の絶対値は 1 以下
        let small = one.c <= Rat::ONE && one.factors.iter().all(|(f, k)| *k >= 0 && f.iter().all(|(m, c)| self.whole_size(c) && m.iter().all(|v| (self.whole)(&v.0))));
        if small && parts.iter().any(|q| q.factors.is_empty() && q.c >= Rat::ONE) {
            return Some("整数の p 進の絶対値は 1 以下なので");
        }
        // |e| ≤ max|t_i|: e が t_i の、絶対値 1 以下の係数の和
        let (1, Some((e, 1))) = (one.factors.len(), one.factors.iter().next().map(|(f, k)| (f, *k))) else { return None };
        let terms: Vec<&Poly> = parts.iter().filter(|q| q.factors.len() == 1 && q.c >= one.c).filter_map(|q| q.factors.iter().next().filter(|f| *f.1 == 1).map(|f| f.0)).collect();
        let squares: Vec<Poly> = parts
            .iter()
            .filter(|q| q.c >= one.c && !(q.factors.len() == 1 && q.factors.values().all(|k| *k == 1)) && q.factors.values().all(|k| *k > 0))
            .map(|q| {
                q.factors.iter().fold(Poly::from([(Vec::new(), Rat::ONE)]), |r, (f, k)| {
                    (0..*k).fold(r, |r, _| {
                        let mut out = Poly::new();
                        for (a, x) in &r {
                            for (b, y) in f {
                                let mut m: BTreeMap<String, u32> = a.iter().cloned().collect_tree();
                                b.iter().for_each(|(v, n)| *m.entry(v.clone()).or_default() += n);
                                *out.entry(m.into_iter().collect()).or_insert(Rat::ZERO) += x * y;
                            }
                        }
                        out
                    })
                })
            })
            .collect();
        let terms: Vec<&Poly> = terms.into_iter().chain(&squares).collect();
        if terms.is_empty() || terms.len() > 5 {
            return None;
        }
        let hit = combined(e, &terms).is_some_and(|c| c.iter().all(|c| self.whole_size(c)));
        hit.then_some(STRONG)
    }

    /// 関係 1 つを、いつも真と示せるか
    fn relation(&self, a: &Expr, r: Rel, b: &Expr) -> Option<&'static str> {
        // 絶対値の式として、だめなら付値の式として（向きが逆になる）
        let norms = self.side(a).zip(self.side(b));
        let (a, b, r) = match norms {
            Some((a, b)) => (a, b, r),
            None => {
                let (a, b) = (self.logarithm(a)?, self.logarithm(b)?);
                (b, a, r)
            }
        };
        match r {
            Rel::Le => self.below(&a, &b),
            Rel::Ge => self.below(&b, &a),
            Rel::Eq => self.below(&a, &b).and(self.below(&b, &a)),
            _ => None,
        }
    }

    /// 文を示す（示せたときの理由）
    fn proof(&self, f: &Formula) -> Option<&'static str> {
        match f {
            Formula::Chain(c) => (0..c.rels.len()).map(|k| self.relation(&c.exprs[k], c.rels[k], &c.exprs[k + 1])).try_fold("", |w, r| r.map(|r| if w.is_empty() { r } else { w })),
            Formula::And(v) => v.iter().map(|g| self.proof(g)).try_fold("", |w, r| r.map(|r| if w.is_empty() { r } else { w })),
            // |x| ≠ |y| ⇒ |x + y| = max(|x|, |y|)
            Formula::Implies(p, q) => {
                if let Some(w) = self.proof(q) {
                    return Some(w);
                }
                let (a, b) = match &**p {
                    Formula::Ne(a, b) => (a, b),
                    Formula::Not(n) => match &**n {
                        Formula::Chain(c) if c.rels == [Rel::Eq] => (&c.exprs[0], &c.exprs[1]),
                        _ => return None,
                    },
                    Formula::Chain(c) if matches!(c.rels[..], [Rel::Lt | Rel::Gt]) => (&c.exprs[0], &c.exprs[1]),
                    _ => return None,
                };
                let Formula::Chain(c) = &**q else { return None };
                let [Rel::Eq] = c.rels[..] else { return None };
                let (a, b) = (self.side(a).or_else(|| self.logarithm(a))?, self.side(b).or_else(|| self.logarithm(b))?);
                let (l, m) = (&c.exprs[0], &c.exprs[1]);
                let (l, m) = self.side(l).zip(self.side(m)).or_else(|| self.logarithm(l).zip(self.logarithm(m)))?;
                let (l, m) = if matches!(l, Side::Max(_)) { (m, l) } else { (l, m) };
                let Side::Max(v) = &m else { return None };
                let same = v.len() == 2 && (v[0] == a && v[1] == b || v[0] == b && v[1] == a);
                // 左の中身が、2 つの中身の ± の和（どちらも使う）
                let lone = |s: &Side| if let Side::One(p) = s { p.factors.iter().next().filter(|_| p.factors.len() == 1 && p.c == Rat::ONE).map(|f| f.0.clone()) } else { None };
                let (e, x, y) = (lone(&l)?, lone(&a)?, lone(&b)?);
                let mixed = [1, -1].iter().flat_map(|i| [1, -1].map(|j| (*i, j))).any(|(i, j)| {
                    let mut sum = Poly::new();
                    for (t, c) in [(&x, i), (&y, j)] {
                        for (m, q) in t {
                            let v = sum.remove(m).unwrap_or(Rat::ZERO) + q * Rat::from(c);
                            if !v.is_zero() {
                                sum.insert(m.clone(), v);
                            }
                        }
                    }
                    sum == e
                });
                (same && mixed).then_some("大きさが違う 2 つを足すと、大きい方の大きさになる（強い三角不等式を 2 回使う。標準の事実）")
            }
            _ => None,
        }
    }
}

/// $e=\sum_ic_it_i$ となる有理数の係数（連立方程式を掃き出して解く。決まらない係数は 0）
fn combined(e: &Poly, terms: &[&Poly]) -> Option<Vec<Rat>> {
    let n = terms.len();
    let monomials: std::collections::BTreeSet<_> = terms.iter().flat_map(|t| t.keys()).chain(e.keys()).collect();
    let mut rows: Vec<Vec<Rat>> = monomials.iter().map(|m| terms.iter().map(|t| t.get(*m)).chain([e.get(*m)]).map(|c| c.cloned().unwrap_or(Rat::ZERO)).collect()).collect();
    let mut leads = Vec::new();
    let mut top = 0;
    for k in 0..n {
        let Some(at) = (top..rows.len()).find(|r| !rows[*r][k].is_zero()) else { continue };
        rows.swap(top, at);
        let lead = rows[top][k].clone();
        rows[top].iter_mut().for_each(|c| *c = &*c / &lead);
        let own = rows[top].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let c = row[k].clone();
            if r != top && !c.is_zero() {
                row.iter_mut().zip(&own).for_each(|(x, y)| *x = &*x - &c * y);
            }
        }
        leads.push(k);
        top += 1;
    }
    if rows[top..].iter().any(|r| !r[n].is_zero()) {
        return None;
    }
    let mut out = vec![Rat::ZERO; n];
    leads.iter().enumerate().for_each(|(r, k)| out[*k] = rows[r][n].clone());
    Some(out)
}

/// 係数に共通の約数の無い多項式と、外に出した数（初めの係数を正に）
fn primitive(f: Poly) -> (Rat, Poly) {
    use crate::exact::num::{gcd, lcm};
    let top = f.values().fold(Int::ZERO, |g, c| gcd(&g, c.numerator()));
    let under = f.values().fold(Int::ONE, |g, c| lcm(&g, &Int::from(c.denominator().clone())));
    let mut c = Rat::from(top) / Rat::from(under);
    if f.values().next().is_some_and(|q| *q < Rat::ZERO) {
        c = -c;
    }
    let f = f.into_iter().map(|(k, q)| (k, q / &c)).collect_tree();
    (c, f)
}

/// 右辺の、足した・いちばん大きいものを選ぶ部分（どれも右辺以下）
fn pieces(s: &Side) -> Vec<&Product> {
    match s {
        Side::One(p) => vec![p],
        Side::Max(v) | Side::Sum(v) => v.iter().flat_map(pieces).collect(),
    }
}

/// 文の真偽（文字の値を入れたとき）
fn holds(f: &Formula, of: &dyn Fn(&str) -> Option<Rat>) -> Option<bool> {
    let v = |e: &Expr| value(e, of).ok().flatten();
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Chain(c) => {
            let vs: Vec<Value> = c.exprs.iter().map(v).collect::<Option<_>>()?;
            c.rels.iter().enumerate().all(|(k, r)| {
                let o = vs[k].order(&vs[k + 1]);
                match r {
                    Rel::Lt => o.is_lt(),
                    Rel::Le => o.is_le(),
                    Rel::Gt => o.is_gt(),
                    Rel::Ge => o.is_ge(),
                    Rel::Eq => o.is_eq(),
                }
            })
        }
        Formula::Ne(a, b) => !v(a)?.order(&v(b)?).is_eq(),
        Formula::Not(a) => !holds(a, of)?,
        Formula::And(v) => v.iter().map(|g| holds(g, of)).collect::<Option<Vec<_>>>()?.into_iter().all(|x| x),
        Formula::Or(v) => v.iter().map(|g| holds(g, of)).collect::<Option<Vec<_>>>()?.into_iter().any(|x| x),
        Formula::Implies(a, b) => !holds(a, of)? || holds(b, of)?,
        Formula::Iff(a, b) => holds(a, of)? == holds(b, of)?,
        _ => return None,
    })
}

/// 決まりの行
fn law(row: &Row) -> Result<Scene, String> {
    if ["y=", "z="].iter().any(|h| row.source.replace(' ', "").starts_with(h)) {
        return Err(REAL.into());
    }
    // 頭の ∀x∈ℚ・∃x∈ℤ
    let mut body = row.source.trim();
    let mut domains: Vec<(String, bool)> = Vec::new();
    let mut exists = None;
    while let Some(q) = ["@forall(", "@exists("].iter().find(|q| body.starts_with(**q)) {
        let from = q.len() - 1;
        let end = matching(&body[from..]).map(|e| from + e).ok_or("括弧が閉じていません")?;
        let (names, over) = body[from + 1..end].split_once('∈').ok_or("p 進の文の文字は、∀x∈ℚ・∀x∈ℤ の形で範囲を書いてください（p 進の値は有理数にだけあります）")?;
        let whole = match over.trim() {
            "ℚ" => false,
            "ℤ" | "ℕ" => true,
            s => return Err(format!("p 進の文の文字の範囲は、ℤ か ℚ にしてください（{} では、値が決まりません）", quoted(s))),
        };
        let e = *q == "@exists(";
        if exists.is_some_and(|x| x != e) {
            return Ok(open("∀ と ∃ の混ざった p 進の文は、まだ示せません"));
        }
        exists = Some(e);
        domains.extend(names.split(',').map(|n| (n.trim().to_string(), whole)));
        body = body[end + 1..].trim();
    }
    let f = crate::parser::parse_formula(body, &[]).map_err(|e| e.to_string())?;
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    let named: Vec<String> = domains.iter().map(|d| d.0.clone()).collect();
    let bound = |n: &str| named.iter().any(|d| d == n);
    let sliders: Vec<String> = vars.iter().filter(|v| !bound(v) && row.params.contains_key(*v)).cloned().collect();
    crate::expand::note_params(&sliders);
    let of = |n: &str| if bound(n) { None } else { slider(row.params, n) };
    // p の値（文字のままなら、どの素数でも）
    let (_, _, _, p, _) = call(body, 0).ok_or("p 進の値を読めません")?;
    let fixed = match parsed(&p).map(|e| value(&e, &of)).transpose()?.flatten().and_then(Value::number) {
        Some(q) => Some(padic::prime(&q)?),
        None if p == "p" => None,
        None if p == "∞" => return Err("|x|_∞ と p 進の絶対値の混ざった文は、まだ示せません".into()),
        None => return Err(missing(&p)),
    };
    let free: Vec<String> = vars.iter().filter(|v| !sliders.contains(v) && !bound(v) && !(fixed.is_none() && *v == "p")).cloned().collect();
    let said = if free.is_empty() { String::new() } else { format!("{} はどんな有理数でも、と読みました", free.join(", ")) };
    domains.extend(free.into_iter().map(|v| (v, false)));
    let whole = |v: &str| domains.iter().any(|d| d.0 == v && d.1);
    let prover = Prover { p: fixed.clone(), of: &of, whole: &whole };
    let mut s = None;
    if exists != Some(true) {
        if let Some(why) = prover.proof(&f) {
            let mut t = truth(true, why);
            if fixed.is_none() {
                t.note("p がどの素数でも成り立ちます");
            }
            s = Some(t);
        }
    }
    let mut s = match s {
        Some(s) => s,
        None => {
            let want = exists == Some(true);
            let primes = fixed.clone().map_or(vec![Int::from(2), Int::from(3), Int::from(5)], |p| vec![p]);
            match primes.iter().find_map(|p| example(&f, p, fixed.is_none(), &domains, &of, want).map(|e| (p, e))) {
                Some((p, e)) => {
                    let letter = if fixed.is_none() { format!("p = {p}, ") } else { String::new() };
                    truth(want, &format!("{}: {letter}{e}", if want { "例" } else { "反例" }))
                }
                None => open(if want { "小さい分数の中には、成り立つものが見つかりませんでした" } else { "小さい分数の中に反例はありませんが、いつも成り立つとは示せていません" }),
            }
        }
    };
    if !said.is_empty() {
        s.note(said);
    }
    s.note("|x|_p は p 進の絶対値（|0|_p = 0、v_p(0) = ∞）と読みました");
    Ok(s)
}

/// 文が `want` になる（`want` が偽なら反例の）小さい値
fn example(f: &Formula, p: &Int, letter: bool, domains: &[(String, bool)], of: &dyn Fn(&str) -> Option<Rat>, want: bool) -> Option<String> {
    let q = Rat::from(p.clone());
    let one = Rat::ONE;
    let two = Rat::from(2);
    let all = [one.clone(), Rat::ZERO, Rat::from(-1), q.clone(), one.clone() + &q, q.clone() - &one, &q * &q, two.clone(), Rat::from(3), one.clone() / &q, one.clone() / &two, (one.clone() + &q) / &q, one.clone() / (&q * &q), &q * &q * &q, one.clone() / (&q * &q * &q)];
    let lists: Vec<Vec<Rat>> = domains.iter().map(|d| all.iter().filter(|v| !d.1 || as_int(v).is_some()).cloned().collect()).collect();
    if domains.len() > 4 {
        return None;
    }
    let total: usize = lists.iter().map(Vec::len).product();
    (0..total).find_map(|mut k| {
        let picked: Vec<&Rat> = lists
            .iter()
            .map(|l| {
                let v = &l[k % l.len()];
                k /= l.len();
                v
            })
            .collect();
        let at = |n: &str| match domains.iter().position(|d| d.0 == n) {
            Some(i) => Some(picked[i].clone()),
            None if letter && n == "p" => Some(q.clone()),
            None => of(n),
        };
        (holds(f, &at) == Some(want)).then(|| domains.iter().zip(&picked).map(|(d, v)| format!("{} = {}", d.0, shown(v))).collect::<Vec<_>>().join(", "))
    })
}

// ---------------------------------------------------------------------------
// p 進の級数
// ---------------------------------------------------------------------------

/// 等比級数 `@sum(n,a,∞) cr^n=S` の、番号・始まり・$c$・$r$・$S$
struct Series {
    n: String,
    from: i64,
    c: Rat,
    r: Rat,
    total: Rat,
}

fn series(text: &str, of: &dyn Fn(&str) -> Option<Rat>) -> Option<Series> {
    let [(k, '=')] = outside(text, |c| "=≠<>≤≥∈∧∨⇒⇔".contains(c))[..] else { return None };
    let (l, r) = (text[..k].trim(), text[k + 1..].trim());
    let (sum, total) = if l.starts_with("@sum(") { (l, r) } else { (r, l) };
    let open = "@sum".len();
    let end = sum.strip_prefix("@sum").and_then(matching).map(|e| open + e)?;
    let parts: Vec<&str> = sum[open + 1..end].split(',').map(str::trim).collect();
    let [n, from, "∞"] = parts[..] else { return None };
    let body = parsed(sum[end + 1..].trim())?;
    let shadow = |v: &str| if v == n { None } else { of(v) };
    let (c, r) = exponential(&body, n, &shadow)?;
    Some(Series { n: n.into(), from: i64::try_from(as_int(&value(&parsed(from)?, of).ok()??.number()?)?).ok()?, c, r, total: value(&parsed(total)?, of).ok()??.number()? })
}

/// ふつうの級数の行のうち、$p$ 進なら成り立つものの注
pub(crate) fn series_note(text: &str, params: &crate::eval::Params) -> Option<String> {
    let s = series(text, &|n| slider(params, n))?;
    if s.c.is_zero() || s.r.is_zero() || s.r > Rat::from(-1) && s.r < Rat::ONE {
        return None;
    }
    let top = s.r.numerator().clone();
    let budget = crate::exact::Budget::new(20_000);
    let (primes, _) = crate::exact::num::factor_int(&if top < Int::ZERO { -top } else { top }, &budget).ok()?;
    let (p, _) = primes.iter().find(|(p, _)| padic::geometric(&s.c, &s.r, s.from, p).as_ref() == Some(&s.total))?;
    Some(format!("実数の級数としては収束しません。{p} 進の距離では {} に収束します（行の後ろに「in ℚ_{p}」を付けると、そう読みます）", shown(&s.total)))
}

/// `@padicin(p) 文`
fn local(row: &Row, rest: &str) -> Result<Shaped, String> {
    let (p, body) = rest.split_once(')').ok_or("括弧が閉じていません")?;
    let of = |n: &str| slider(row.params, n).inspect(|_| crate::expand::note_params(&[n.to_string()]));
    let Some(q) = parsed(p).map(|e| value(&e, &of)).transpose()?.flatten().and_then(Value::number) else { return Err(missing(p)) };
    let q = padic::prime(&q)?;
    let body = body.trim();
    let Some(t) = series(body, &of) else {
        // 有理数どうしの等式は、ℚ_p の中でも同じ
        if let Ok(f) = crate::parser::parse_formula(body, &[]) {
            if let Some(v) = holds(&f, &of) {
                return Ok(Shaped::Scene(truth(v, "有理数どうしの等しさは、ℚ_p の中でも同じです")));
            }
        }
        return Ok(Shaped::Scene(open(&format!("{q} 進の和を計算できるのは、等比級数 Σ c·rⁿ だけです"))));
    };
    let n = padic::norm(&t.r, &q);
    let Some(sum) = padic::geometric(&t.c, &t.r, t.from, &q) else {
        return Ok(Shaped::Scene(truth(t.c.is_zero() && t.total.is_zero(), &format!("公比の {q} 進の絶対値が {} で 1 より小さくないので、{q} 進の距離でも収束しません", shown(&n)))));
    };
    let mut s = truth(sum == t.total, &format!("{q} 進の距離では {} に収束します（公比の {q} 進の絶対値が {} < 1）", shown(&sum), shown(&n)));
    s.note(if t.r > Rat::from(-1) && t.r < Rat::ONE { "実数の級数としても、同じ値に収束します".to_string() } else { "ふつうの距離（実数の級数）では収束しません。等号は、ℚ_p の中の等号です".into() });
    // 部分和の道
    let parts: Vec<Rat> = (0..7).scan(Rat::ZERO, |acc, k| {
        *acc = &*acc + &t.c * padic::power(&t.r, t.from + k);
        Some(acc.clone())
    }).collect();
    let names: Vec<String> = parts.iter().take(5).map(shown).collect();
    let gaps: Vec<String> = parts.iter().take(5).map(|x| shown(&padic::norm(&(x - &sum), &q))).collect();
    s.note(format!("部分和 {}, … と {} の距離は {}, …", names.join(", "), shown(&sum), gaps.join(", ")));
    if let Some(tree) = Tree::of(row, &q, 0).filter(|_| row.draw) {
        let leaf = |x: &Rat| padic::residue(x, &q, tree.depth).and_then(|r| u64::try_from(r).ok());
        if let (Some(a), Some(b)) = (leaf(&parts[3]), leaf(&sum)) {
            tree.draw(row, &mut s, &[Path { leaf: a, name: format!("4 項までの和 {}", shown(&parts[3])) }, Path { leaf: b, name: format!("和 {}", shown(&sum)) }], false);
        }
    }
    let _ = (&t.n, fraction(&sum));
    Ok(Shaped::Scene(s))
}

/// 式の中に残った $p$ 進の値（`views::SIGNS`）: 有理数に決まれば、その値
pub(crate) fn signed(x: &mut crate::expand::Expander, op: &str, args: &[Expr]) -> Result<crate::expand::Val, String> {
    let given: Vec<Expr> = args.iter().map(|a| x.scalar(a)).collect::<Result<_, _>>()?;
    let of = |n: &str| slider(x.params, n);
    let e = Expr::Op { op: op.into(), args: given };
    match value(&e, &of)? {
        Some(Value::Number(q)) => {
            let e = crate::views::recursion::limit::num(&q).expr();
            Ok(crate::expand::Val::S(e))
        }
        Some(Value::Endless) => Ok(crate::expand::Val::S(Expr::Num(f64::INFINITY))),
        None => Err("p 進の絶対値・付値は、有理数の値にだけ使えます（x, y などの座標・実数の変数には使えません）".into()),
    }
}

pub(crate) fn norm(x: &mut crate::expand::Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    signed(x, "padicabs", args)
}

pub(crate) fn count(x: &mut crate::expand::Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    signed(x, "valuation", args)
}
