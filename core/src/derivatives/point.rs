//! 場合分け・折れ目のある関数の、1 点での導関数 $f'(a)$・$f_{xy}(a,b)$ を、定義の極限で決める。
//!
//! $f(x,y)=\frac{x^3}{x^2+y^2}\ ((x,y)\ne(0,0)),\ 0\ ((x,y)=(0,0))$ の $f_x(0,0)$ は、近くの枝の式の導関数の値（0/0）でも、点の枝の式 $0$ の導関数でもなく
//! $\lim_{h\to0}\frac{f(h,0)-f(0,0)}h=1$。ここで受けるのは、点がちょうど場合分けの境目（条件の両辺が等しい）か、$|u|$・$\max$・段の折れ目に乗るときだけ。
//! ほかの点では、近くで式が 1 つに決まるので、今までの道のまま。
//!
//! $k$ 階の値は、$k-1$ 階の値からの差の商の片側の極限: 点から $x_k$ の向きへ少し動いた所で枝が 1 つに決まれば、そこの $k-1$ 階は枝の式の導関数。
//! 左右が違えば「存在しない」、決められなければ、何もしない

use std::cell::Cell;
use std::collections::BTreeSet;

use super::calc::Calc;
use super::{limit_of, number, with_definitions, Edge};
use crate::exact::term::{add, div, neg, sub, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Formula, Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 動かす文字（極限 [`limit_of`] の文字）
const STEP: &str = "x";
/// 階数の上限
const ORDER: usize = 4;

/// 導関数の値の書き方 1 つ: 文の字句の範囲と、関数・微分する引数の番号（掛ける順）・点
struct Found {
    range: (usize, usize),
    name: String,
    order: Vec<usize>,
    /// $\nabla f(a,b)$（`order` は使わない）
    grad: bool,
    at: Vec<String>,
}

fn slot(i: usize) -> String {
    format!("#p{i}")
}

/// 場合分けか、折れ目・段のある関数を使う文か
fn broken(text: &str) -> bool {
    ["@cases", "abs", "sign", "max", "min", "heaviside"].iter().any(|w| text.contains(w))
}

/// 関数 `name` の本体（引数は `#p0, #p1, …`。中で呼ぶ関数も開く）と、引数の名前
pub(super) fn body(sheet: &Sheet, name: &str) -> Option<(Vec<String>, Expr)> {
    let (letters, text) = super::function(sheet, name)?;
    let own: Vec<Expr> = (0..letters.len()).map(|i| Expr::Var(slot(i))).collect();
    let e = opened(sheet, name, &own, 0)?;
    let mut found = broken(&text);
    if !found {
        e.rewrite(&|_| None);
        found = has_choice(&e);
    }
    found.then_some((letters, e))
}

pub(super) fn opened(sheet: &Sheet, name: &str, args: &[Expr], depth: usize) -> Option<Expr> {
    if depth > 8 || sheet.returns(name) {
        return None;
    }
    let (letters, text) = super::function(sheet, name)?;
    if letters.len() != args.len() {
        return None;
    }
    let e = conditions(&crate::parser::parse_with(&text, &crate::expand::names()).ok()?);
    let e = e.substitute(&|v| letters.iter().position(|l| l == v).map(|k| args[k].clone()));
    let failed = Cell::new(false);
    let e = e.rewrite(&|e| match e {
        Expr::Apply { name, primes: 0, args } if super::function(sheet, name).is_some() => {
            let new = opened(sheet, name, args, depth + 1);
            failed.set(failed.get() || new.is_none());
            new
        }
        Expr::Apply { primes: 1.., .. } | Expr::Prime { .. } => {
            failed.set(true);
            None
        }
        _ => None,
    });
    (!failed.get()).then_some(e)
}

fn has_choice(e: &Expr) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|e| {
        let hit = matches!(e, Expr::Op { op, .. } if op == "cases") || matches!(e, Expr::Call(Func::Abs | Func::Sign | Func::Heaviside | Func::Max | Func::Min, _));
        found.set(found.get() || hit);
        None
    });
    found.get()
}

fn less(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

/// 場合分けの、括弧の無い条件 $x=0$・$0\le x<1$（関係の並びの節）を、括弧のある条件と同じ論理式にそろえる
pub(super) fn conditions(e: &Expr) -> Expr {
    e.rewrite(&|e| {
        let Expr::Op { op, args } = e else { return None };
        if op != "case" || !args[1..].iter().any(|a| matches!(a, Expr::Op { op, .. } if op.starts_with("rel:"))) {
            return None;
        }
        let args = args.iter().map(|a| {
            let Expr::Op { op, args } = a else { return conditions(a) };
            let rels = op.strip_prefix("rel:").and_then(|r| r.chars().map(|c| Some(match c { '=' => Rel::Eq, '<' => Rel::Lt, '≤' => Rel::Le, '>' => Rel::Gt, '≥' => Rel::Ge, _ => return None })).collect::<Option<Vec<_>>>());
            match rels {
                Some(rels) => Expr::Cond(Box::new(Formula::Chain(crate::parser::Chain { exprs: args.iter().map(conditions).collect(), pos: vec![0; args.len()], rels }))),
                None => conditions(a),
            }
        }).collect();
        Some(Expr::Op { op: op.clone(), args })
    })
}

/// 条件の真偽。`sign` は式の符号
pub(super) fn holds(f: &Formula, sign: &dyn Fn(&Expr) -> Option<i32>) -> Option<bool> {
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Chain(c) => {
            let mut all = true;
            for (k, r) in c.rels.iter().enumerate() {
                let s = sign(&less(&c.exprs[k], &c.exprs[k + 1]))?;
                all &= match r {
                    Rel::Eq => s == 0,
                    Rel::Lt => s < 0,
                    Rel::Le => s <= 0,
                    Rel::Gt => s > 0,
                    Rel::Ge => s >= 0,
                };
            }
            all
        }
        Formula::Ne(a, b) => sign(&less(a, b))? != 0,
        Formula::Not(f) => !holds(f, sign)?,
        Formula::And(v) => v.iter().map(|f| holds(f, sign)).collect::<Option<Vec<_>>>()?.into_iter().all(|b| b),
        Formula::Or(v) => v.iter().map(|f| holds(f, sign)).collect::<Option<Vec<_>>>()?.into_iter().any(|b| b),
        _ => return None,
    })
}

/// 点の近くでも変わらない真偽。両辺が等しい比べは、近くで変わりうるので None（$x\ne0\lor y\ne0$ は、$x\ne0$ なら $y=0$ の上でも真のまま）
fn firm(f: &Formula, sign: &dyn Fn(&Expr) -> Option<i32>) -> Option<bool> {
    let all = |v: &mut dyn Iterator<Item = Option<bool>>, stop: bool| {
        let v: Vec<_> = v.collect();
        if v.contains(&Some(stop)) { Some(stop) } else if v.contains(&None) { None } else { Some(!stop) }
    };
    match f {
        Formula::True => Some(true),
        Formula::False => Some(false),
        Formula::Chain(c) => all(
            &mut c.rels.iter().enumerate().map(|(k, r)| {
                let s = sign(&less(&c.exprs[k], &c.exprs[k + 1])).filter(|s| *s != 0)?;
                Some(match r {
                    Rel::Eq => false,
                    Rel::Lt | Rel::Le => s < 0,
                    Rel::Gt | Rel::Ge => s > 0,
                })
            }),
            false,
        ),
        Formula::Ne(a, b) => sign(&less(a, b)).filter(|s| *s != 0).map(|_| true),
        Formula::Not(f) => firm(f, sign).map(|b| !b),
        Formula::And(v) => all(&mut v.iter().map(|f| firm(f, sign)), false),
        Formula::Or(v) => all(&mut v.iter().map(|f| firm(f, sign)), true),
        _ => None,
    }
}

/// 場合分け・折れ目を、`sign` で選んだ枝にした式。近くで枝が変わりうるなら `open` を偽にする
fn chosen(e: &Expr, sign: &dyn Fn(&Expr) -> Option<i32>, open: &Cell<bool>) -> Option<Expr> {
    let failed = Cell::new(false);
    let out = e.rewrite(&|e| {
        let new = match e {
            Expr::Op { op, args } if op == "cases" => (|| {
                for case in args {
                    let Expr::Op { args, .. } = case else { return None };
                    let all = args[1..].iter().map(|c| if let Expr::Cond(f) = c { holds(f, sign) } else { None }).collect::<Option<Vec<bool>>>()?;
                    let taken = all.iter().all(|h| *h);
                    let near: Vec<Option<bool>> = args[1..].iter().map(|c| if let Expr::Cond(f) = c { firm(f, sign) } else { None }).collect();
                    let kept = if taken { near.iter().all(|h| *h == Some(true)) } else { near.contains(&Some(false)) };
                    open.set(open.get() && kept);
                    if taken {
                        return chosen(&args[0], sign, open);
                    }
                }
                None
            })(),
            Expr::Call(f @ (Func::Abs | Func::Sign | Func::Heaviside), a) if a.len() == 1 => (|| {
                let s = sign(&a[0])?;
                open.set(open.get() && s != 0);
                let inner = chosen(&a[0], sign, open)?;
                Some(match f {
                    Func::Abs if s < 0 => Expr::Neg(Box::new(inner)),
                    Func::Abs => inner,
                    Func::Sign => Expr::Num(f64::from(s)),
                    _ => Expr::Num(f64::from(s + 1) / 2.0),
                })
            })(),
            Expr::Call(f @ (Func::Max | Func::Min), a) if a.len() == 2 => (|| {
                let s = sign(&less(&a[0], &a[1]))?;
                open.set(open.get() && s != 0);
                chosen(&a[usize::from((s < 0) == (*f == Func::Max))], sign, open)
            })(),
            _ => return None,
        };
        failed.set(failed.get() || new.is_none());
        new
    });
    (!failed.get()).then_some(out)
}

/// 引数 `args`（決まっていない文字の入った式）が一般の値のときの、枝の式。等号・≠ だけで分けた場合分けのほかは、どの値でも同じ枝のときだけ
/// 0 でないと見なした、文字の入った差は `assumed` に入れる
pub(super) fn branch(body: &Expr, args: &[Term], calc: &Calc, assumed: &std::cell::RefCell<Vec<Term>>) -> Option<Term> {
    let put = |e: &Expr| filled(e, args, calc);
    let ordered = Cell::new(false);
    body.rewrite(&|e| {
        let order = |f: &Formula| format!("{f:?}").contains("Lt") || ["Le", "Gt", "Ge"].iter().any(|w| format!("{f:?}").contains(w));
        let hit = matches!(e, Expr::Cond(f) if order(f)) || matches!(e, Expr::Call(Func::Abs | Func::Sign | Func::Heaviside | Func::Max | Func::Min, _));
        ordered.set(ordered.get() || hit);
        None
    });
    let sign = |e: &Expr| -> Option<i32> {
        let t = put(e)?;
        if t.is_zero() || calc.zero(&t) {
            return Some(0);
        }
        if t.is_number() {
            return crate::exact::values::real_sign(&t).map(i32::from);
        }
        (!ordered.get()).then(|| {
            assumed.borrow_mut().push(t);
            1
        })
    };
    put(&chosen(body, &sign, &Cell::new(true))?)
}

/// 本体の式の引数 `#p0, #p1, …` に、式を入れた値
pub(super) fn filled(e: &Expr, args: &[Term], calc: &Calc) -> Option<Term> {
    let t = calc.term(e, &[]).ok()?;
    args.iter().enumerate().try_fold(t, |t, (i, a)| calc.put(&t, &slot(i), a).ok()).filter(|t| !t.has_division_by_zero())
}

enum Value {
    Is(Term),
    /// 無い（わけ）
    None(String),
}

struct Point<'a, 'b> {
    sheet: &'a Sheet<'b>,
    calc: Calc<'a>,
    body: Expr,
    letters: Vec<String>,
    at: Vec<Term>,
}

impl Point<'_, '_> {
    /// 引数に `at` を入れた式
    fn put(&self, t: &Term, at: &[Term]) -> Option<Term> {
        at.iter().enumerate().try_fold(t.clone(), |t, (i, a)| self.calc.put(&t, &slot(i), a).ok()).filter(|t| !t.has_division_by_zero())
    }

    fn sign_of(&self, t: &Term) -> Option<i32> {
        let t = vanish::at_sliders(t, self.sheet.params)?;
        if t.is_zero() || self.calc.zero(&t) {
            return Some(0);
        }
        crate::exact::values::real_sign(&t).map(i32::from)
    }

    /// 点での枝の式と、近くでもその枝だけか（どの比べも、両辺が等しくない）
    fn here(&self) -> Option<(Expr, bool)> {
        let open = Cell::new(true);
        let e = chosen(&self.body, &|e| self.sign_of(&self.put(&self.calc.term(e, &[]).ok()?, &self.at)?), &open)?;
        Some((e, open.get()))
    }

    /// 点から、引数 `v` を `side` の側へ少し動かした所の枝の式と、そこが枝の内側か
    fn beside(&self, v: usize, side: i32) -> Option<(Expr, bool)> {
        let open = Cell::new(true);
        let moved = self.moved(v);
        let e = chosen(&self.body, &|e| {
            let t = self.put(&self.calc.term(e, &[]).ok()?, &moved)?;
            if t.is_zero() || self.calc.zero(&t) {
                return Some(0);
            }
            // 近づく間、符号が変わらない
            let mut found = None;
            for n in [997u64, 10_007, 100_003, 1_000_003, 31_000_003] {
                let s = self.sign_of(&self.calc.put(&t, STEP, &Term::rat(i64::from(side), n)).ok()?)?;
                if s == 0 || found.is_some_and(|f| f != s) {
                    return None;
                }
                found = Some(s);
            }
            found
        }, &open)?;
        Some((e, open.get()))
    }

    fn moved(&self, v: usize) -> Vec<Term> {
        self.at.iter().enumerate().map(|(i, a)| if i == v { add(vec![a.clone(), Term::Sym(STEP.into())]) } else { a.clone() }).collect()
    }

    fn differentiated(&self, e: &Expr, order: &[usize]) -> Option<Term> {
        order.iter().try_fold(self.calc.term(e, &[]).ok()?, |t, v| self.calc.diff(&t, &slot(*v)).ok())
    }

    /// `order` の順に微分した値。決められなければ None
    fn value(&self, order: &[usize]) -> Option<Value> {
        let (e, open) = self.here()?;
        let Some((last, before)) = order.split_last().filter(|_| !open) else {
            return Some(Value::Is(self.calc.simple(&self.put(&self.differentiated(&e, order)?, &self.at)?)));
        };
        let base = match self.value(before)? {
            Value::Is(t) => t,
            none => return Some(none),
        };
        let side = |s: i32| -> Option<Edge> {
            let (e, open) = self.beside(*last, s)?;
            if !open && !before.is_empty() {
                return None;
            }
            let t = self.put(&self.differentiated(&e, before)?, &self.moved(*last))?;
            let q = self.calc.simple(&div(add(vec![t, neg(base.clone())]), Term::Sym(STEP.into())));
            Some(limit_of(&crate::exact::latex::to_engine(&q), "0", s, self.sheet))
        };
        let (l, r) = (side(-1)?, side(1)?);
        if let (Edge::At(a), Edge::At(b)) = (&l, &r) {
            if a == b || self.calc.zero(&sub(a.clone(), b.clone())) {
                return Some(Value::Is(a.clone()));
            }
        }
        // 接線が縦の f'(a) = +∞ は、slope の答え
        if matches!((&l, &r), (Edge::Up, Edge::Up) | (Edge::Down, Edge::Down)) && self.letters.len() == 1 && order.len() == 1 {
            return None;
        }
        let (l, r) = (super::slope::value(&l)?, super::slope::value(&r)?);
        let names: Vec<String> = self.letters.iter().map(|l| crate::expand::screen_name(l)).collect();
        let at: Vec<String> = self.at.iter().map(super::show::term_text).collect::<Option<_>>()?;
        Some(Value::None(if names.len() == 1 {
            format!("{} = {} では微分できないので、導関数は存在しません（左からの微分係数は {l}、右からは {r}）", names[0], at[0])
        } else {
            format!("({}) = ({}) では、{} での差の商の極限が無いので、導関数は存在しません（{} の小さいほうからは {l}、大きいほうからは {r}）", names.join(", "), at.join(", "), names[*last], names[*last])
        }))
    }
}

/// 近づく側の、値の極限と導関数の極限
pub(super) type Side = (Edge, Edge);

/// 1 変数の式 `f`（文字は x）の、点 `a` での値と、左右それぞれの側の、値の極限と導関数の極限。近くで枝が 1 つに決まらなければ None
pub(super) fn slopes_beside(f: &Expr, a: &Term, sheet: &Sheet) -> Option<(Term, Side, Side)> {
    with_definitions(sheet, || {
        let body = f.rewrite(&|e| match e {
            Expr::Apply { name, primes: 0, args } => opened(sheet, name, args, 0),
            _ => None,
        });
        let body = body.substitute(&|v| (v == STEP).then(|| Expr::Var(slot(0))));
        let p = Point { sheet, calc: Calc::new(sheet.params, BTreeSet::new()), body, letters: vec![STEP.into()], at: vec![a.clone()] };
        let here = p.calc.simple(&p.put(&p.calc.term(&p.here()?.0, &[]).ok()?, &p.at)?);
        let side = |s: i32| -> Option<Side> {
            let (e, _) = p.beside(0, s).filter(|b| b.1)?;
            let near = |order: &[usize]| {
                let t = p.calc.simple(&p.put(&p.differentiated(&e, order)?, &p.moved(0))?);
                Some(limit_of(&crate::exact::latex::to_engine(&t), "0", s, sheet))
            };
            Some((near(&[])?, near(&[0])?))
        };
        Some((here, side(-1)?, side(1)?))
    })
}

/// 写像 `name` の、点での偏微分の表（成分ごとの行）。どの成分も近くで式が 1 つに決まる（普通の微分でよい）か、決められなければ None。
/// 無い偏微分があれば、そのわけ
pub(super) fn partials(name: &str, at: &[String], sheet: &Sheet) -> Result<Option<Vec<Vec<Term>>>, String> {
    if !sheet.lines.iter().any(|l| broken(l)) {
        return Ok(None);
    }
    with_definitions(sheet, || {
        let Some((letters, all)) = body(sheet, name).filter(|b| b.0.len() == at.len()) else { return Ok(None) };
        let Some(at) = at.iter().map(|a| number(a, sheet)).collect::<Option<Vec<_>>>() else { return Ok(None) };
        let parts = if let Expr::Tuple(v) = all { v } else { vec![all] };
        let points: Vec<Point> = parts.into_iter().map(|body| Point { sheet, calc: Calc::new(sheet.params, BTreeSet::new()), body, letters: letters.clone(), at: at.clone() }).collect();
        if points.iter().all(|p| p.here().is_none_or(|h| h.1)) {
            return Ok(None);
        }
        let mut rows = Vec::new();
        for p in &points {
            let mut row = Vec::new();
            for v in 0..at.len() {
                match p.value(&[v]) {
                    Some(Value::Is(t)) => row.push(t),
                    Some(Value::None(why)) => return Err(why),
                    None => return Ok(None),
                }
            }
            rows.push(row);
        }
        Ok(Some(rows))
    })
}

/// `@diff(x) @diff(y,2) …` の並び（書いた順の (文字, 回数)）と、その次の字句
fn diffs(s: &Scan, mut k: usize) -> (Vec<(String, usize)>, usize) {
    let mut out = Vec::new();
    while matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff" || o == "pdiff") && s.tok(k + 1) == Some(&Tok::LParen) {
        let Some(e) = s.close(k + 1) else { break };
        let args = s.arguments(k + 1, e);
        // ∂_1 f は、1 番目の引数で
        if s.tok(k) == Some(&Tok::Op("pdiff".into())) {
            let Some(i) = args.first().and_then(|t| t.trim().parse::<usize>().ok()).filter(|i| *i >= 1 && args.len() == 1) else { break };
            out.push((slot(i - 1), 1));
            k = e + 1;
            continue;
        }
        let n = match args.get(1) {
            None => Some(1),
            Some(t) => t.trim().parse::<usize>().ok(),
        };
        let (Some(v), Some(n)) = (args.first(), n) else { break };
        out.push((crate::views::unwritten(v.trim()), n));
        k = e + 1;
    }
    (out, k)
}

/// 字句 `k` から始まる導関数の値
fn found(s: &Scan, k: usize, sheet: &Sheet) -> Option<Found> {
    let known = |k: usize| match s.tok(k) {
        Some(Tok::Var(f)) => super::function(sheet, f).map(|(l, _)| (f.clone(), l)),
        _ => None,
    };
    let call = |open: usize| (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open)).flatten().map(|e| (s.arguments(open, e), e));
    // 微分の並びの、引数の番号（掛ける順 = 書いた順の逆）
    let numbered = |list: &[(String, usize)], letters: &[String]| -> Option<Vec<usize>> {
        list.iter().rev().map(|(v, n)| letters.iter().position(|l| l == v).or_else(|| (0..letters.len()).find(|i| slot(*i) == *v)).map(|i| vec![i; *n])).collect::<Option<Vec<_>>>().map(|v| v.concat())
    };
    match s.tok(k)? {
        Tok::Var(_) => {
            let (name, letters) = known(k)?;
            let next = s.after_primes(k);
            if next > k + 1 {
                let (at, e) = call(next)?;
                return (at.len() == 1 && letters.len() == 1).then(|| Found { range: (k, e), name, order: vec![0; next - k - 1], at, grad: false });
            }
            if s.tok(k + 1) != Some(&Tok::Sub) {
                return None;
            }
            let end = s.close(k + 2)?;
            let (at, e) = call(end + 1)?;
            // 添字の文字: 関数の引数の名前。x・y・z が引数に無ければ、座標の順
            let mut order = Vec::new();
            for j in k + 3..end {
                let Some(Tok::Var(v)) = s.tok(j) else { return None };
                let parts: Vec<String> = if letters.contains(v) { vec![v.clone()] } else { v.chars().map(String::from).collect() };
                order.extend(parts);
            }
            let own = order.iter().all(|v| letters.contains(v));
            let order = order.iter().map(|v| if own { letters.iter().position(|l| l == v) } else { ["x", "y", "z"].iter().position(|c| c == v).filter(|i| *i < letters.len()) }).collect::<Option<Vec<_>>>()?;
            Some(Found { range: (k, e), name, order, at, grad: false })
        }
        Tok::Op(o) if o == "grad" => {
            let (name, letters) = known(k + 1)?;
            let (at, e) = call(k + 2)?;
            (letters.len() >= 2 && at.len() == letters.len()).then_some(())?;
            Some(Found { range: (k, e), name, order: vec![0], at, grad: true })
        }
        Tok::Op(o) if o == "diff" || o == "pdiff" => {
            let (list, j) = diffs(s, k);
            let (name, letters) = known(j)?;
            let (at, e) = call(j + 1)?;
            // d/dx f(0) の 1 変数は、ほかの読み（f(0) の微分）もあるので触らない
            (letters.len() >= 2 && at.iter().all(|a| number(a, sheet).is_some())).then_some(())?;
            Some(Found { range: (k, e), order: numbered(&list, &letters)?, name, at, grad: false })
        }
        Tok::Op(o) if o == "at" || o == "restrict" => {
            let (args, e) = call(k + 1)?;
            let (list, j) = diffs(s, k + 2);
            let (name, letters) = known(j)?;
            // f(x, y) の x・y の並びは、f の引数の番号
            let (names, stop) = match call(j + 1) {
                Some((a, e)) => (a.iter().map(|t| crate::views::unwritten(t.trim())).collect::<Vec<_>>(), e + 1),
                None => (letters.clone(), j + 1),
            };
            if s.tok(stop) != Some(&Tok::Comma) || names.len() != letters.len() || names.iter().collect::<BTreeSet<_>>().len() != names.len() {
                return None;
            }
            let at = if o == "restrict" {
                let [_, p] = args.as_slice() else { return None };
                let p = Scan::new(p)?;
                let end = p.close(0).filter(|e| e + 1 == p.len_tokens())?;
                p.arguments(0, end)
            } else {
                let puts = args[1..].chunks(2).map(|p| Some((crate::views::unwritten(p.first()?.trim()), p.get(1)?.clone()))).collect::<Option<Vec<_>>>()?;
                names.iter().map(|n| puts.iter().find(|p| p.0 == *n).map(|p| p.1.clone())).collect::<Option<Vec<_>>>()?
            };
            Some(Found { range: (k, e), order: numbered(&list, &names)?, name, at, grad: false })
        }
        _ => None,
    }
}

/// 点を書かない等式 $f_{xy}=f_{yx}$・$f_{xy}(x,y)=f_{yx}(x,y)$ は、場合分けの境目の点でも確かめる。違う点があれば「偽」
pub(super) fn identity(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("_(") || !line.contains('=') || !sheet.lines.iter().any(|l| broken(l)) {
        return None;
    }
    let mut line = line.trim();
    let mut bound: Vec<String> = Vec::new();
    while let Some((v, rest)) = line.strip_prefix("@forall(").and_then(|r| r.split_once(')')) {
        bound.push(crate::views::unwritten(v.trim()));
        line = rest.trim_start();
    }
    let s = &Scan::new(line)?;
    line.split_once('=').filter(|(_, r)| !r.contains('='))?;
    // 点を入れる所: f_(…) の終わりの字の番号と、書いてある引数の終わり
    let mut spots: Vec<(usize, usize)> = Vec::new();
    let mut letters: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k) else { continue };
        let Some((own, _)) = super::function(sheet, f).filter(|(l, _)| l.len() == 2 && s.tok(k + 1) == Some(&Tok::Sub)) else { continue };
        let end = s.close(k + 2)?;
        let to = match s.tok(end + 1) {
            Some(Tok::LParen) => {
                let e = s.close(end + 1)?;
                (s.arguments(end + 1, e).iter().map(|a| crate::views::unwritten(a.trim())).collect::<Vec<_>>() == own).then_some(e)?
            }
            _ => end,
        };
        if !letters.is_empty() && letters != own {
            return None;
        }
        letters = own;
        spots.push((s.end(end), s.end(to)));
    }
    if spots.is_empty() || !bound.is_empty() && letters.iter().any(|l| !bound.contains(l)) {
        return None;
    }
    let put = |p: &str| {
        let (mut out, mut from) = (String::new(), 0);
        for (a, b) in &spots {
            out.push_str(&s.chars(from, *a));
            out.push_str(p);
            from = *b;
        }
        out + &s.chars(from, s.len())
    };
    // ほかの所に x・y があれば、点の値にならない
    let rest = Scan::new(&put("(0,0)"))?;
    let below = |k: usize| (0..k).any(|j| rest.tok(j) == Some(&Tok::Sub) && rest.close(j + 1).is_some_and(|e| k < e));
    if (0..rest.len_tokens()).any(|k| matches!(rest.tok(k), Some(Tok::Var(v)) if letters.contains(v)) && !below(k)) {
        return None;
    }
    for p in ["(0,0)", "(1,0)", "(0,1)", "(1,1)", "(-1,0)", "(0,-1)"] {
        let text = read(&put(p), sheet, &mut Vec::new()).ok().flatten()?;
        let (l, r) = text.split_once('=')?;
        let values = with_definitions(sheet, || Some((number(l, sheet)?, number(r, sheet)?)));
        let Some((a, b)) = values else { continue };
        let d = crate::exact::ball::eval(&sub(a.clone(), b.clone()), 80).ok()?.to_f64().0;
        if d.abs() > 1e-9 {
            let shown = |t: &Term| super::show::term_text(t).unwrap_or_else(|| "…".into());
            let kind = format!("成り立たない（偽）。({}) = {} で、左は {}、右は {}（ほかの点は確かめていません）", letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>().join(", "), p.replace('-', "−").replace(',', ", "), shown(&a), shown(&b));
            return Some(super::answer(super::Answer { kind, latex: String::new() }));
        }
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !(line.contains('\'') || ["diff(", "_(", "@grad"].iter().any(|w| line.contains(w))) || !sheet.lines.iter().any(|l| broken(l)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut used) = (String::new(), 0, Vec::new());
    let exact = line.matches('=').count() <= 1 && sheet.lines.iter().any(|l| l.contains("@cases"));
    let mut k = 0;
    while k < s.len_tokens() {
        let hit = found(&s, k, sheet).filter(|f| (1..=ORDER).contains(&f.order.len())).filter(|f| {
            // f'(a+0)・f'(a-0) は、導関数の片側の極限
            !f.at.iter().any(|a| { let a = a.replace(' ', ""); a.len() > 2 && (a.ends_with("+0") || a.ends_with("-0")) })
        });
        let value = match &hit {
            None => None,
            Some(f) => with_definitions(sheet, || {
                let Some((letters, body)) = body(sheet, &f.name).filter(|b| b.0.len() == f.at.len()) else { return Ok(None) };
                let Some(at) = f.at.iter().map(|a| number(a, sheet)).collect::<Option<Vec<_>>>() else { return Ok(None) };
                let p = Point { sheet, calc: Calc::new(sheet.params, BTreeSet::new()), body, letters, at };
                // 枝の内側の点は、今までの道。等式の中の 2 変数以上の値だけは、厳密に比べられるように、ここで式のまま微分する
                if p.here().is_none_or(|h| h.1) && !(exact && f.at.len() > 1 && !f.grad) {
                    return Ok(None);
                }
                let orders: Vec<Vec<usize>> = if f.grad { (0..f.at.len()).map(|i| vec![i]).collect() } else { vec![f.order.clone()] };
                let mut all = Vec::new();
                for o in &orders {
                    match p.value(o) {
                        Some(Value::Is(t)) => all.push(crate::exact::latex::to_engine(&t)),
                        Some(Value::None(why)) => return Err(why),
                        None => return Ok(None),
                    }
                }
                Ok(Some(all.join(",")))
            })?,
        };
        let (Some(f), Some(t)) = (hit, value) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(f.range.0)));
        out.push_str(&format!("({t})"));
        from = s.end(f.range.1);
        k = f.range.1 + 1;
        used.push(f.name);
    }
    if used.is_empty() {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    super::remember(super::slope::names(line, sheet));
    Ok(Some(out))
}
