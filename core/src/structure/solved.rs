//! 台が無限の演算の、単位元と逆元を**解いて式で出す**（文書 43 の OP4）。
//!
//! 演算の式を、文字のままの式 $f(x,y)$ にする（$x=(x_1,\dots,x_d)$。台が $\mathbb R^2$・$(\mathbb R\setminus\{0\})\times\mathbb R$ なら $d=2$）。
//!
//! - 単位元: 台の元をいくつか $a$ に入れて $u\star a=a$ と $a\star u=a$ を $u$ について解き、どの $a$ でも解になるものだけを残す。
//!   1 つも残らなければ、単位元は無い（その計算が理由）。残ったものは、全部の $a$ について [`super::laws::asked`] で確かめる
//! - 逆元: $a\star b=e$ を $b$ について解く。$b$ の 1 次式なら連立 1 次方程式の公式（分母が 0 になる $a$ が、逆元の無い元）、
//!   ほかは方程式の解。もう片側 $b\star a=e$ と、$b$ が台に入ることも確かめる

use super::laws::{asked, Outcome};
use super::transfer::Carried;
use crate::algebra::{hidden, plane, settled_truth};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::diff::subst_checked;
use crate::exact::latex::to_engine;
use crate::exact::solve::{solve, solve_zero};
use crate::exact::term::{add, call, mul, neg, pow, Atom, Term};
use crate::exact::zero_test::{self, Verdict};
use crate::exact::Budget;
use crate::functions::Func;
use crate::limits_state::say;

/// 成分の文字（左の元・右の元・3 つ目の元）
pub(super) const LETTERS: [[&str; 4]; 3] = [["a", "b", "c", "d"], ["p", "q", "r", "s"], ["u", "v", "w", "t"]];
/// 試しに入れる数
const SAMPLES: [(i64, u64); 12] = [(2, 1), (3, 1), (1, 2), (1, 3), (5, 1), (-2, 1), (-1, 2), (1, 1), (1, 5), (0, 1), (7, 1), (-3, 1)];

/// $e^{\ln u}$ を $u$ に（$\ln u$ の値がある所では、いつも等しい）。滑らかな「大きい方」 $\ln(e^x+e^y)$ を重ねた式のため
fn unlogged(t: &Term) -> Term {
    let each = |v: &[Term]| v.iter().map(unlogged).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(each(v)),
        Term::Mul(v) => mul(each(v)),
        Term::Fn(f, v) => call(*f, each(v)),
        Term::Pow(b, e) if matches!(**b, Term::Atom(Atom::E)) => {
            let e = unlogged(e);
            let parts = if let Term::Add(v) = &e { v.clone() } else { vec![e] };
            mul(parts
                .into_iter()
                .map(|p| match p {
                    Term::Fn(Func::Ln, u) if u.len() == 1 => u[0].clone(),
                    p => pow(Term::Atom(Atom::E), p),
                })
                .collect())
        }
        Term::Pow(b, e) => pow(unlogged(b), unlogged(e)),
        _ => t.clone(),
    }
}

/// 台の成分ごとの集合。1 つなら、ふつうの数の集合。読めなければ None
pub(crate) fn factors(set: &str) -> Option<Vec<String>> {
    let t = set.trim();
    if let Some(d) = plane(t) {
        return (d <= 4).then(|| vec![t.chars().next().map(String::from).unwrap_or_default(); d]);
    }
    let mut out = vec![String::new()];
    let mut depth = 0;
    for c in t.chars() {
        depth += i32::from(matches!(c, '(' | '[' | '⦃' | '{')) - i32::from(matches!(c, ')' | ']' | '⦄' | '}'));
        if c == '×' && depth == 0 {
            out.push(String::new());
        } else if let Some(last) = out.last_mut() {
            last.push(c);
        }
    }
    let mut all = Vec::new();
    for f in out {
        let f = f.trim();
        match plane(f) {
            Some(_) => all.extend(factors(f)?),
            None if f.is_empty() => return None,
            None => all.push(f.to_string()),
        }
    }
    (all.len() <= 4).then_some(all)
}

/// 演算 1 つ
pub(super) struct Body {
    /// 成分ごとの集合
    sets: Vec<String>,
    /// $f(x,y)$ の成分。文字は [`LETTERS`] の 1 つ目と 2 つ目
    f: Vec<Term>,
    /// 成分の並びを、2×2 の行列として見せるか
    square: bool,
}

/// 0 と決まるか
pub(super) fn vanishes(t: &Term, d: usize) -> bool {
    t.is_zero() || crate::exact::commands::expand(t).is_zero() || LETTERS.iter().flat_map(|l| &l[..d]).any(|v| zero_test::is_zero(t, v) == Verdict::Zero)
}

pub(super) fn minus(a: &Term, b: &Term) -> Term {
    add(vec![a.clone(), neg(b.clone())])
}

/// e・√2 のような数が、区間（か ℝ）に入るか: 値をはさむ 2 つの小数が、どちらも入る（決まらなければ false）
fn between(t: &Term, set: &str, params: &Params) -> bool {
    if t.as_rat().is_some() || !(set == "ℝ" || set.starts_with(['(', '[']) && !set.contains(['∖', '×'])) {
        return false;
    }
    let Ok(b) = crate::exact::ball::value(t, 64) else { return false };
    let (v, im) = b.to_f64();
    let gap = 1e-9 * (1.0 + v.abs());
    v.is_finite() && v.abs() < 1e9 && im == 0.0 && [v - gap, v + gap].iter().all(|v| settled_truth(&format!("({v:.12})∈{set}"), params) == Some(true))
}

/// 組か数の文
fn tuple(v: &[Term], write: &dyn Fn(&Term) -> String) -> String {
    let v: Vec<String> = v.iter().map(write).collect();
    if v.len() == 1 { v.concat() } else { format!("({})", v.join(", ")) }
}

/// 画面の文
pub(super) fn told(v: &[Term]) -> String {
    tuple(v, &say::term)
}

/// 計算エンジンの文
pub(super) fn engine(v: &[Term]) -> String {
    tuple(v, &to_engine)
}

/// 単位元を探した答え
pub(super) enum Unit {
    /// 両側の単位元の候補（全部の元で成り立つかは、呼んだ側が確かめる）
    Found(Vec<Term>),
    /// 無いと決まった理由
    None(String),
    /// この方法では分からない
    Unknown,
}

/// 逆元を解いた答え
pub(super) struct Inverse {
    /// $a$ の式
    pub formula: Vec<Term>,
    /// 式の分母が 0 になる、台の元（成分が 1 つのときは値の全部。ほかは条件の文）
    pub without: Vec<Term>,
    pub condition: Option<String>,
}

impl Body {
    /// 成分が 4 つの、2×2 の行列の演算
    pub(super) fn square(f: Vec<Term>) -> Body {
        Body { sets: vec!["ℝ".into(); 4], f, square: true }
    }

    /// 元の、画面の文
    pub(super) fn show(&self, v: &[Term]) -> String {
        match v {
            [a, b, c, d] if self.square => format!("[[{}, {}], [{}, {}]]", say::term(a), say::term(b), say::term(c), say::term(d)),
            v => told(v),
        }
    }

    /// 隠れた関数 `{Mǀand}` の式を読む
    pub(super) fn read(k: &str, tail: &str, set: &str, params: &Params) -> Option<Body> {
        let sets = factors(set)?;
        let d = sets.len();
        let letters: Vec<String> = LETTERS[..2].iter().flat_map(|l| &l[..d]).map(|s| s.to_string()).collect();
        let whole: Vec<String> = letters.iter().enumerate().filter(|(i, _)| matches!(sets[i % d].chars().next(), Some('ℤ' | 'ℕ'))).map(|(_, n)| n.clone()).collect();
        let e = crate::parser::parse_with(&format!("{}({})", hidden(k, tail), letters.join(",")), &crate::expand::names()).ok()?;
        let defs = crate::expand::current_defs();
        let t = work(|| Converter::new(&defs, params).with_letters(&letters, &whole, &e).ok())?;
        let f = match t {
            Term::Tuple(v) if v.len() == d => v,
            t if d == 1 => vec![t],
            _ => return None,
        };
        Some(Body { sets, f, square: false })
    }

    /// 式の計算だけで決まる等式か（分母の無い演算だけ。値の決まらない所を見落とさないため）
    pub(super) fn identity(&self, many: usize) -> bool {
        if self.f.iter().any(|t| !denominators(t).is_empty()) {
            return false;
        }
        let [x, y, z] = [0, 1, 2].map(|s| self.letters(s));
        let sides = if many == 2 {
            self.at(&x, &y).zip(self.at(&y, &x))
        } else {
            self.at(&x, &y).and_then(|v| self.at(&v, &z)).zip(self.at(&y, &z).and_then(|v| self.at(&x, &v)))
        };
        sides.is_some_and(|(l, r)| l.iter().zip(&r).all(|(l, r)| l == r || crate::exact::commands::expand(&minus(&unlogged(l), &unlogged(r))).is_zero()))
    }

    /// 式の成分（文字は [`LETTERS`] の 1 つ目と 2 つ目）
    pub(super) fn formula(&self) -> &[Term] {
        &self.f
    }

    /// `u` が両側の単位元と確かめられるか
    pub(super) fn neutral(&self, u: &[Term], params: &Params) -> bool {
        let a = self.letters(0);
        [self.at(u, &a), self.at(&a, u)].into_iter().all(|v| {
            v.is_some_and(|v| v.iter().zip(&a).all(|(x, y)| vanishes(&minus(x, y), self.size())) || asked(&format!("{}({})", self.all(1), self.same(&v, &a)), params).holds())
        })
    }

    pub(super) fn size(&self) -> usize {
        self.sets.len()
    }

    /// $f(x,y)$
    pub(super) fn at(&self, x: &[Term], y: &[Term]) -> Option<Vec<Term>> {
        let d = self.size();
        // 入れる式の文字とぶつからないように、いちど別の名前にする
        let mut f = self.f.clone();
        let steps = LETTERS[..2].iter().enumerate().flat_map(|(s, l)| (0..d).map(move |i| (l[i], format!("{}_{i}_{s}", l[i]))));
        let steps: Vec<(&str, String)> = steps.collect();
        for (n, new) in &steps {
            f = f.iter().map(|t| subst_checked(t, n, &Term::Sym(new.clone())).ok()).collect::<Option<_>>()?;
        }
        for ((_, n), v) in steps.iter().zip(x.iter().chain(y)) {
            f = f.iter().map(|t| subst_checked(t, n, v).ok()).collect::<Option<_>>()?;
        }
        Some(f)
    }

    /// `s` 番目の元の文字
    pub(super) fn letters(&self, s: usize) -> Vec<Term> {
        LETTERS[s][..self.size()].iter().map(|n| Term::Sym(n.to_string())).collect()
    }

    /// `s` 番目までの元の、∀ の文
    pub(super) fn all(&self, many: usize) -> String {
        LETTERS[..many].iter().flat_map(|l| l.iter().zip(&self.sets)).map(|(n, s)| format!("@forall({n}∈{s}) ")).collect()
    }

    /// 成分がどれも台に入る文
    pub(super) fn inside(&self, v: &[Term]) -> String {
        v.iter().zip(&self.sets).map(|(t, s)| format!("(({})∈{s})", to_engine(t))).collect::<Vec<_>>().join("∧")
    }

    /// 成分ごとの等式の文
    pub(super) fn same(&self, a: &[Term], b: &[Term]) -> String {
        a.iter().zip(b).map(|(a, b)| format!("({}={})", to_engine(a), to_engine(b))).collect::<Vec<_>>().join("∧")
    }

    pub(super) fn has(&self, v: &[Term], params: &Params) -> bool {
        v.iter().zip(&self.sets).all(|(t, s)| settled_truth(&format!("({})∈{s}", to_engine(t)), params) == Some(true) || between(t, s, params))
    }

    /// 台の元をいくつか
    fn samples(&self, params: &Params) -> Vec<Vec<Term>> {
        let own: Vec<Vec<Term>> = self
            .sets
            .iter()
            .map(|s| SAMPLES.iter().map(|(p, q)| Term::rat(*p, *q)).filter(|t| settled_truth(&format!("({})∈{s}", to_engine(t)), params) == Some(true)).take(5).collect())
            .collect();
        if own.iter().any(Vec::is_empty) {
            return Vec::new();
        }
        (0..4).map(|k| own.iter().enumerate().map(|(i, v): (usize, &Vec<Term>)| v[(k + i) % v.len()].clone()).collect()).collect()
    }

    /// $u\star a=a$（`left`）か $a\star u=a$ の解の候補と、解が 1 つも残らないなら理由
    fn one_sided(&self, left: bool, params: &Params) -> Side {
        let (u, d) = (self.letters(1), self.size());
        let samples = self.samples(params);
        let equations = |a: &[Term]| -> Option<Vec<Term>> {
            let v = if left { self.at(&u, a) } else { self.at(a, &u) }?;
            Some(v.iter().zip(a).map(|(x, y)| minus(x, y)).collect())
        };
        // u の 1 次式なら、いくつかの a の式を並べて解く
        let stacked: Option<Vec<Term>> = samples.iter().map(|a| equations(a)).collect::<Option<Vec<_>>>().map(|v| v.concat());
        if let Some(rows) = stacked.filter(|r| !r.is_empty()) {
            if let Some(r) = linear(&rows, &LETTERS[1][..d]).and_then(numeric_solution) {
                return match r {
                    Some(v) => Side::Only(vec![v]),
                    None => Side::None,
                };
            }
        }
        if d > 1 {
            return Side::Unknown;
        }
        let mut left_over: Option<Vec<Term>> = None;
        for a in &samples {
            let Some(e) = equations(a) else { continue };
            let Ok(s) = work(|| solve(&e[0], &Term::zero(), LETTERS[1][0], &Budget::new(200_000))) else { continue };
            if s.all || !s.families.is_empty() || !s.spans.is_empty() {
                continue;
            }
            left_over = Some(match left_over {
                None => s.points,
                Some(v) => v.into_iter().filter(|p| s.points.iter().any(|q| vanishes(&minus(p, q), 1))).collect(),
            });
        }
        match left_over {
            None => Side::Unknown,
            Some(v) if v.is_empty() => Side::None,
            Some(v) => Side::Only(v.into_iter().map(|p| vec![p]).collect()),
        }
    }

    /// 両側の単位元
    pub(super) fn unit(&self, params: &Params) -> Unit {
        let (l, r) = (self.one_sided(true, params), self.one_sided(false, params));
        let a = self.letters(0);
        // 片側だけの単位元 u（全部の元で確かめたもの）
        let holds = |u: &[Term], left: bool| self.has(u, params) && (if left { self.at(u, &a) } else { self.at(&a, u) }).is_some_and(|v| v.iter().zip(&a).all(|(x, y)| vanishes(&minus(x, y), self.size())));
        let one = |s: &Side, left: bool| match s {
            Side::Only(v) => v.iter().find(|u| holds(u, left)).cloned(),
            _ => None,
        };
        let same = |x: &[Term], y: &[Term]| x.iter().zip(y).all(|(x, y)| vanishes(&minus(x, y), 1));
        match (&l, &r) {
            (Side::Only(v), Side::Only(w)) => match v.iter().find(|x| w.iter().any(|y| same(x, y))) {
                Some(u) if self.has(u, params) => Unit::Found(u.clone()),
                Some(u) => Unit::None(format!("解いて出る {} が、台に入らない", self.show(u))),
                None => Unit::None("左からの単位元と、右からの単位元が違う".into()),
            },
            (Side::None, _) => match one(&r, false) {
                Some(u) => Unit::None(format!("右からの単位元 {} だけがある。どの a でも u ⋆ a = a となる u は無い", self.show(&u))),
                None => Unit::None("どの a でも u ⋆ a = a となる u が無い".into()),
            },
            (_, Side::None) => match one(&l, true) {
                Some(u) => Unit::None(format!("左からの単位元 {} だけがある。どの a でも a ⋆ u = a となる u は無い", self.show(&u))),
                None => Unit::None("どの a でも a ⋆ u = a となる u が無い".into()),
            },
            (Side::Only(v), _) | (_, Side::Only(v)) => v.iter().find(|u| holds(u, true) && holds(u, false)).cloned().map_or(Unit::Unknown, Unit::Found),
            _ => Unit::Unknown,
        }
    }

    /// $a\star b=e$ を $b$ について解く
    pub(super) fn inverse(&self, e: &[Term], params: &Params) -> Option<Inverse> {
        let (a, y, d) = (self.letters(0), self.letters(1), self.size());
        let v = self.at(&a, &y)?;
        let rows: Vec<Term> = v.iter().zip(e).map(|(x, e)| minus(x, e)).collect();
        let names = &LETTERS[1][..d];
        let checked = |g: &[Term]| [self.at(&a, g), self.at(g, &a)].into_iter().all(|v| v.is_some_and(|v| v.iter().zip(e).all(|(x, y)| vanishes(&minus(x, y), d))));
        // 行列の積の形なら、余因子で k·adj(a)/det(a)（連立 1 次方程式の公式より短い）
        if let Some(g) = self.adjugate(e).filter(|g| checked(g)) {
            let condition = Some(format!("{} = 0", say::term(&tidy(&minus(&mul(vec![a[0].clone(), a[3].clone()]), &mul(vec![a[1].clone(), a[2].clone()]))))));
            return Some(Inverse { formula: g, without: Vec::new(), condition });
        }
        if let Some((m, c)) = linear(&rows, names) {
            let det = determinant(&m);
            if vanishes(&det, d) {
                return None;
            }
            let g: Vec<Term> = (0..d)
                .map(|j| {
                    let mut n = m.clone();
                    n.iter_mut().zip(&c).for_each(|(row, c)| row[j] = neg(c.clone()));
                    tidy(&mul(vec![determinant(&n), pow(det.clone(), Term::int(-1))]))
                })
                .collect();
            if !checked(&g) {
                return None;
            }
            let zeros = if d == 1 { work(|| solve_zero(&det, LETTERS[0][0], &Budget::new(200_000), 0)).ok() } else { None };
            let (mut without, mut condition) = (Vec::new(), None);
            match zeros {
                Some(s) if s.families.is_empty() && s.spans.is_empty() && !s.all => without = s.points.into_iter().filter(|p| self.has(std::slice::from_ref(p), params)).collect(),
                _ if det.as_rat().is_some() => {}
                _ => {
                    // 分母に残る因子だけ（$a^2$ でなく $a$）
                    let mut low: Vec<String> = g.iter().flat_map(denominators).map(|t| format!("{} = 0", say::term(&tidy(&t)))).collect();
                    low.sort();
                    low.dedup();
                    condition = Some(if low.is_empty() { format!("{} = 0", say::term(&tidy(&det))) } else { low.join(" か ") });
                }
            }
            return Some(Inverse { formula: g, without, condition });
        }
        if d > 1 {
            return None;
        }
        let s = work(|| solve(&rows[0], &Term::zero(), names[0], &Budget::new(200_000))).ok()?;
        let g = s.points.into_iter().map(|p| vec![tidy(&p)]).find(|g| checked(g))?;
        Some(Inverse { formula: g, without: Vec::new(), condition: None })
    }

    /// 2×2 の行列の演算で、値の行列式が、2 つの行列式の積の数倍（0 でない）か
    pub(super) fn multiplicative(&self) -> bool {
        let det = |v: &[Term]| minus(&mul(vec![v[0].clone(), v[3].clone()]), &mul(vec![v[1].clone(), v[2].clone()]));
        let (x, y) = (self.letters(0), self.letters(1));
        let one: Vec<Term> = [1, 0, 0, 1].iter().map(|v| Term::int(*v)).collect();
        let scale = || crate::exact::commands::expand(&det(&self.at(&one, &one)?)).as_rat().filter(|k| crate::exact::num::sign(k) != 0).cloned();
        let same = |k| self.at(&x, &y).is_some_and(|v| vanishes(&minus(&det(&v), &mul(vec![Term::Num(k), det(&x), det(&y)])), 4));
        self.square && scale().is_some_and(same)
    }

    /// $a\star b=e$ の解 $b$ が無いと確かめられる元（2×2 の行列の中から）
    fn without_inverse(&self, e: &[Term]) -> Option<Vec<Term>> {
        let y = self.letters(1);
        [[0, 0, 0, 0], [1, 0, 0, 0], [0, 1, 0, 0]].into_iter().map(|m| m.map(Term::int).to_vec()).find(|m| {
            let rows: Option<Vec<Term>> = self.at(m, &y).map(|v| v.iter().zip(e).map(|(x, e)| minus(x, e)).collect());
            rows.and_then(|r| linear(&r, &LETTERS[1][..4])).and_then(numeric_solution).is_some_and(|s| s.is_none())
        })
    }

    /// 2×2 の行列の、逆元の候補 $k\operatorname{adj}(a)/\det a$。$k$ は、$a=I$ の逆元が $kI$ になる数
    fn adjugate(&self, e: &[Term]) -> Option<Vec<Term>> {
        // $\det(a\star b)$ が $\det a\det b$ の数倍のときだけ（だから、$\det a=0$ の元には逆元が無い）
        if !self.multiplicative() {
            return None;
        }
        let one: Vec<Term> = [1, 0, 0, 1].iter().map(|v| Term::int(*v)).collect();
        // I ⋆ (tI) は t の 1 次式: t = 0 と t = 1 の値から
        let at = |t: i64| self.at(&one, &[t, 0, 0, t].map(Term::int)).and_then(|v| v[0].as_rat().cloned());
        let (zero, first, goal) = (at(0)?, at(1)?, e[0].as_rat()?.clone());
        let slope = &first - &zero;
        if crate::exact::num::sign(&slope) == 0 {
            return None;
        }
        let k = Term::Num((&goal - &zero) / slope);
        let a = self.letters(0);
        let det = minus(&mul(vec![a[0].clone(), a[3].clone()]), &mul(vec![a[1].clone(), a[2].clone()]));
        let over = |t: Term| mul(vec![k.clone(), t, pow(det.clone(), Term::int(-1))]);
        Some(vec![over(a[3].clone()), over(neg(a[1].clone())), over(neg(a[2].clone())), over(a[0].clone())])
    }

    /// 分母の条件 `c = 0` が、台の中で起こらないか
    pub(super) fn never_zero(&self, g: &Inverse, params: &Params) -> bool {
        g.condition.is_none() || g.formula.iter().flat_map(denominators).all(|d| asked(&format!("{}({})≠0", self.all(1), to_engine(&d)), params).holds())
    }
}

/// 元 `x` の逆元（`numeric`: 数の元。逆元の無い元なら、その理由）
pub(super) fn inverse_at(b: &Body, e: &[Term], x: &[Term], numeric: bool, params: &Params) -> Result<Vec<Term>, String> {
    let g = b.inverse(e, params).ok_or("逆元の式が決まりません（この方法では解けません）")?;
    if !numeric {
        return Ok(g.formula);
    }
    let none = || format!("{} には逆元がありません", b.show(x));
    if g.without.iter().any(|t| x == std::slice::from_ref(t)) {
        return Err(none());
    }
    let put = |t: &Term| b.letters(0).iter().zip(x).try_fold(t.clone(), |t, (n, v)| if let Term::Sym(n) = n { subst_checked(&t, n, v).ok() } else { None });
    let v: Vec<Term> = g.formula.iter().map(put).collect::<Option<_>>().ok_or_else(none)?;
    let there = |l: &[Term], r: &[Term]| b.at(l, r).is_some_and(|v| v.iter().zip(e).all(|(x, y)| vanishes(&minus(x, y), b.size())));
    if v.iter().any(|t| denominators(t).iter().any(Term::is_zero)) || !b.has(&v, params) || !there(x, &v) || !there(&v, x) {
        return Err(none());
    }
    Ok(v)
}

/// 知っている演算との対応（文書 43 の OP5）: $\varphi(x\star y)=\varphi(x)+\varphi(y)$ か $\varphi(x)\varphi(y)$ となる $\varphi$ の文。
///
/// 単位元 $e$ のまわりで微分できる演算なら $\varphi'(x)=1/f_y(x,e)$ になる（$\varphi(f(x,y))=\varphi(x)+\varphi(y)$ を $y=e$ で微分した式）。
/// これを積分し、対数の和なら積の形にまとめる。どちらも、式の計算で等式を確かめたものだけを返す
pub(super) fn matching(b: &Body, e: &[Term], params: &Params) -> Option<Carried> {
    slope_matching(b, e, params).or_else(|| super::transfer::carried(b, params))
}

/// [`matching`] の、単位元のまわりの傾きから作る φ
fn slope_matching(b: &Body, e: &[Term], params: &Params) -> Option<Carried> {
    let ([f], [e], [set]) = (&b.f[..], e, &b.sets[..]) else { return None };
    let (x, y) = (LETTERS[0][0], LETTERS[1][0]);
    let slope = |t: &Term, v: &str| work(|| crate::exact::diff::diff(t, v)).ok();
    let h = tidy(&subst_checked(&slope(f, y)?, y, e).ok()?);
    if vanishes(&h, 1) {
        return None;
    }
    let rate = pow(h, Term::int(-1));
    let phi = work(|| crate::exact::integrate::antiderivative(&rate, x)).ok()??;
    let at = |t: &Term, v: &Term| subst_checked(t, x, v).ok();
    let same = |g: &Term| g == &Term::Sym(x.into());
    // 分母が台の中で 0 にならないか
    let whole = if matches!(set.as_str(), "ℤ" | "ℚ" | "ℕ") { "ℝ" } else { set };
    let safe = |g: &Term| denominators(g).iter().all(|d| asked(&format!("@forall({x}∈{whole}) ({})≠0", to_engine(d)), params).holds());
    if let Some(g) = exponential(&phi) {
        let g = tidy(&mul(vec![g.clone(), pow(at(&g, e)?, Term::int(-1))]));
        let product = minus(&at(&g, f)?, &mul(vec![g.clone(), at(&g, &Term::Sym(y.into()))?]));
        if !same(&g) && safe(&g) && vanishes(&product, 1) | vanishes_in(&product, y) {
            return Some(Carried::plain(g, true));
        }
    }
    let phi = tidy(&minus(&phi, &at(&phi, e)?));
    // φ(f) を x で微分したものが φ′(x) なら、差は x によらず、x = e で 0
    let gap = minus(&mul(vec![at(&rate, f)?, slope(f, x)?]), &rate);
    let connected = !set.contains('∖');
    (connected && !same(&phi) && safe(&rate) && (vanishes(&gap, 1) || vanishes_in(&gap, y))).then_some(Carried::plain(phi, false))
}

fn vanishes_in(t: &Term, v: &str) -> bool {
    zero_test::is_zero(t, v) == Verdict::Zero
}

/// 対数の和 $\sum c_i\ln g_i$（$c_i$ は有理数）を $\prod g_i^{Lc_i}$ に（$L$ は分母を払う数）。対数だけの和でなければ None
fn exponential(phi: &Term) -> Option<Term> {
    let parts = match crate::exact::commands::expand(phi) {
        Term::Add(v) => v,
        t => vec![t],
    };
    let logs: Vec<(crate::exact::num::Rat, Term)> = parts
        .iter()
        .filter(|t| !t.is_number())
        .map(|t| {
            let (c, rest) = crate::exact::term::split_coeff(t);
            let Term::Fn(Func::Ln, a) = rest else { return None };
            let inside = match &a[0] {
                Term::Fn(Func::Abs, v) => v[0].clone(),
                t => t.clone(),
            };
            Some((c, inside))
        })
        .collect::<Option<_>>()?;
    // 指数を、互いに素な整数に（ln の係数が 2 なら 1 に、1/2 と −1/2 なら 1 と −1 に）
    let whole = |k: &crate::exact::num::Rat| logs.iter().all(|(c, _)| (c * k).is_int());
    let clear = (1..=12i64).flat_map(|p| (1..=12i64).map(move |q| crate::exact::num::Rat::from(p) / crate::exact::num::Rat::from(q))).filter(|k| whole(k)).min()?;
    (!logs.is_empty()).then(|| mul(logs.into_iter().map(|(c, g)| pow(g, Term::Num(c * &clear))).collect()))
}

/// 片側の単位元の候補
enum Side {
    Only(Vec<Vec<Term>>),
    None,
    Unknown,
}

/// 計算エンジンの集合の文を、画面の字に
pub(crate) fn set_shown(set: &str) -> String {
    let t = set.replace("[-∞,∞]", "ℝ").replace("{cal_P} ", "𝒫").replace("{cal_P}", "𝒫").replace('⦃', "{").replace('⦄', "}").replace('-', "−").replace(',', ", ");
    if t.chars().all(|c| c.is_alphanumeric() || c == '_') { crate::expand::screen_name(&t) } else { t }
}

/// 仕事の量を限って計算する
pub(super) fn work<T>(f: impl FnOnce() -> T) -> T {
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, f).0
}

/// 分母の式
pub(super) fn denominators(t: &Term) -> Vec<Term> {
    match t {
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| crate::exact::num::sign(q) < 0) => vec![(**b).clone()],
        Term::Add(v) | Term::Mul(v) => v.iter().flat_map(denominators).collect(),
        _ => Vec::new(),
    }
}

/// 見やすい形
fn tidy(t: &Term) -> Term {
    let e = crate::exact::commands::expand(t);
    if to_engine(&e).len() < to_engine(t).len() { e } else { t.clone() }
}

/// `names` の 1 次式の並びの、係数と定数項。1 次式でなければ None
fn linear(rows: &[Term], names: &[&str]) -> Option<(Vec<Vec<Term>>, Vec<Term>)> {
    let zero = |t: &Term| names.iter().try_fold(t.clone(), |t, n| subst_checked(&t, n, &Term::zero()).ok());
    let mut m = Vec::new();
    let mut c = Vec::new();
    for r in rows {
        let r = crate::exact::commands::expand(r);
        let own = names.iter().map(|n| crate::exact::diff::diff(&r, n).ok().map(|t| crate::exact::commands::expand(&t))).collect::<Option<Vec<_>>>()?;
        if own.iter().any(|t| names.iter().any(|n| crate::exact::solve::contains(t, n))) {
            return None;
        }
        c.push(zero(&r)?);
        m.push(own);
    }
    Some((m, c))
}

/// 数の係数の連立 1 次方程式の、ただ 1 つの解。`Some(None)` は解なし、None は決まらないか数でない
fn numeric_solution((m, c): (Vec<Vec<Term>>, Vec<Term>)) -> Option<Option<Vec<Term>>> {
    let n = m.first()?.len();
    let mut rows: Vec<Vec<crate::exact::num::Rat>> = m.iter().zip(&c).map(|(r, c)| r.iter().chain([&neg(c.clone())]).map(|t| t.as_rat().cloned()).collect::<Option<_>>()).collect::<Option<_>>()?;
    let zero = |q: &crate::exact::num::Rat| crate::exact::num::sign(q) == 0;
    let mut at = 0;
    let mut free = false;
    for j in 0..n {
        let Some(p) = (at..rows.len()).find(|i| !zero(&rows[*i][j])) else {
            free = true;
            continue;
        };
        rows.swap(at, p);
        let head = rows[at].clone();
        for (i, r) in rows.iter_mut().enumerate() {
            if i != at && !zero(&r[j]) {
                let k = &r[j] / &head[j];
                r.iter_mut().zip(&head).for_each(|(x, h)| *x = &*x - &(&k * h));
            }
        }
        at += 1;
    }
    if rows[at..].iter().any(|r| !zero(&r[n])) {
        return Some(None);
    }
    (!free).then(|| Some((0..n).map(|j| Term::Num(&rows[j][n] / &rows[j][j])).collect()))
}

fn determinant(m: &[Vec<Term>]) -> Term {
    match m.len() {
        0 => Term::one(),
        1 => m[0][0].clone(),
        n => crate::exact::commands::expand(&add(
            (0..n)
                .map(|j| {
                    let rest: Vec<Vec<Term>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, t)| t.clone()).collect()).collect();
                    let t = mul(vec![m[0][j].clone(), determinant(&rest)]);
                    if j % 2 == 0 { t } else { neg(t) }
                })
                .collect(),
        )),
    }
}

/// 逆元の法則の答え・全部の元にあるときの式（画面の文と計算エンジンの文）・逆元の無い元
pub(super) type Solved = (Outcome, Option<[String; 2]>, Vec<Term>);

/// [`Solved`]
pub(super) fn inverse_outcome(b: &Body, e: &[Term], skip: Option<&str>, params: &Params) -> Option<Solved> {
    let mut g = b.inverse(e, params)?;
    // 0 以外の逆元は、0 に無いだけなら成り立つ
    let apart = skip.filter(|z| matches!(&g.without[..], [t] if to_engine(t) == **z));
    if apart.is_some() {
        g.without.clear();
    }
    let given = apart.map_or(String::new(), |z| format!("a≠{z}⇒"));
    let a = b.letters(0);
    let name = format!("{}⁻¹ = {}", b.show(&a), b.show(&g.formula));
    if !g.without.is_empty() {
        let gone = g.without.iter().map(say::term).collect::<Vec<_>>().join("・");
        return Some((Outcome::Fails(format!("a = {gone} には無い。ほかの a では {name}")), None, g.without));
    }
    if !b.never_zero(&g, params) {
        let c = g.condition.unwrap_or_default();
        // 分母が 0 でも解のあることがあるので、無いと確かめた元だけを言う
        if b.square && !b.multiplicative() {
            return Some((b.without_inverse(e).map_or(Outcome::Open("分母が 0 になる元に逆元があるかは、決められません".into()), |m| Outcome::Fails(format!("a = {} には無い", b.show(&m)))), None, Vec::new()));
        }
        // 長い式は書かない
        let name = if name.chars().count() > 240 { "式で書ける（長いので省く）".to_string() } else { name };
        let c = if c.chars().count() > 120 { format!("{sign}を解く式の分母が 0", sign = "逆元") } else { c };
        return Some((Outcome::Fails(format!("{c} となる元には無い。ほかでは {name}")), None, Vec::new()));
    }
    Some(match asked(&format!("{}({given}({}))", b.all(1), b.inside(&g.formula)), params) {
        Outcome::Fails(at) => (Outcome::Fails(format!("{at} の逆元 {name} が、台に入らない")), None, Vec::new()),
        o => (o, Some([name, engine(&g.formula)]), Vec::new()),
    })
}
