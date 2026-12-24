//! 性質の行の集まりから写像を決める（文書 35 の DT3）。行列式・内積・外積を見分けず、$D(u,v)=\sum T_{ij}u_iv_j$ の T の連立 1 次方程式だけで決める。
//!
//! 1. どの引数で線型かを、行から**示せたときだけ**言う（`fieldnum::multilinear::linearity`）
//! 2. 全部の引数で線型なら、残りの行を成分の恒等式にして、上の行から順に連立方程式へ足す（出る・新しい・ぶつかる）
//! 3. 決まった値を、元の行の全部に入れて確かめる

use std::collections::{BTreeMap, BTreeSet};

use fieldnum::multilinear::{linearity, Added, Keeps, Poly, Rat, System};

use super::read::{called, declaration, terms, Role, Row, Sheet};
use super::value::{identity, unit, Ctx, Env, Halt, Shape, Value, ATOM, LETTER};
use crate::parser::Expr;

/// 係数の数の上限（5 次の 5 重線型 5⁵）。1 行ごとの式が画面の動きを止めない大きさ
const UNKNOWNS: usize = 3125;
/// 名前を付けて残す定数の数の上限
const FREE: usize = 6;

/// 写像の決まり方
#[derive(Debug, Clone, PartialEq)]
pub(super) enum State {
    /// 式が決まった。残った定数の名前と、それが表す係数の番号
    Known { left: Vec<(String, usize)> },
    /// 足りない（何が足りないか）
    Missing(String),
    /// 全部を満たす写像は無い。ぶつかる行を除けば決まるなら、残った定数（[`State::Known`] と同じ）
    Clash(Option<Vec<(String, usize)>>),
}

/// 性質の行が言っていること
#[derive(Debug, Clone, PartialEq)]
pub(super) enum What {
    /// 引数ごとの、この行だけから示せたこと
    Keeps(Vec<Keeps>),
    /// 引数の並べ替え（位置ごとの相手）と、その倍
    Swap(Vec<usize>, Rat),
    /// 同じものを入れると 0 の位置
    Repeat(Vec<usize>),
    Functional,
    /// 値を 1 つ決める行（動く文字が無い）
    Value,
    Other,
}

/// 上の行と比べて
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Verdict {
    New,
    /// 上の行から出る（真）
    Follows,
    /// 今のスライダーの値のときだけ、上の行と合う（値を変えるとぶつかる相手の行の番号）
    Now(Vec<usize>),
    /// ぶつかる（ぶつかる相手の行の番号）
    Clash(Vec<usize>),
    /// まだ使えない（理由）
    Unused(String),
}

pub(super) struct Told {
    pub line: usize,
    pub what: What,
    pub verdict: Verdict,
}

/// 名前 1 つの答え
pub(super) struct Solved<'a> {
    pub told: Vec<Told>,
    pub state: State,
    pub ctx: Ctx<'a>,
}

/// 形の手がかり
#[derive(Default)]
struct Clues {
    exact: BTreeSet<Shape>,
    at_least: usize,
    matrix: bool,
}

impl Clues {
    fn see(&mut self, e: &Expr, sheet: &Sheet, row: Option<&Row>, depth: usize) {
        if let Some(n) = number(e) {
            if n != 0.0 {
                self.exact.insert(Shape::Num);
            }
            return;
        }
        for t in terms(e) {
            for f in &t {
                match f {
                    Expr::Tuple(v) => self.exact.extend([Shape::Vec(v.len())]),
                    Expr::Matrix { rows, cols, .. } if *rows == 1 || *cols == 1 => self.exact.extend([Shape::Vec(rows * cols)]),
                    Expr::Matrix { rows, cols, .. } if rows == cols && t.len() == 1 => self.exact.extend([Shape::Mat(*rows)]),
                    Expr::Var(v) => {
                        if let Some(g) = row.and_then(|r| r.given.get(v)) {
                            if g.size > 1 {
                                self.exact.insert(Shape::Vec(g.size));
                            } else if t.len() == 1 {
                                self.exact.insert(Shape::Num);
                            }
                        } else if let Some(Some(e)) = sheet.constant(v).filter(|_| depth < 4) {
                            if matches!(e, Expr::Tuple(_)) || matches!(e, Expr::Matrix { .. }) && t.len() == 1 {
                                self.see(&e, sheet, None, depth + 1);
                            }
                        } else if !sheet.is_defined(v) {
                            self.at_least = self.at_least.max(unit(v).unwrap_or(0));
                            if let Some(n) = identity(v) {
                                self.matrix = true;
                                self.exact.extend(n.map(Shape::Mat));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Const(_) => Some(1.0),
        Expr::Neg(a) => number(a).map(|v| -v),
        Expr::Bin(op, a, b) => {
            use crate::parser::BinOp::*;
            let (a, b) = (number(a)?, number(b)?);
            Some(match op {
                Add => a + b,
                Sub => a - b,
                Mul => a * b,
                Div => a / b,
                Pow => a.powf(b),
            })
        }
        _ => None,
    }
}

impl Row {
    /// 線型・入れ替え・同じものを入れると 0・関数の等式の、どれかの形か
    pub fn structural(&self) -> bool {
        // どの呼び出しの引数も文字 1 つだけの f(x) + f(y) + f(z) = 0 は、これから決める関数の図の行かもしれない
        let mixed = |i: &fieldnum::multilinear::Identity| i.terms.iter().flat_map(|t| &t.args).any(|a| a.len() > 1 || a.values().any(|k| k.number() != Some(Rat::ONE)));
        self.functional || self.identity.as_ref().is_some_and(|i| self.arity > 1 && (i.swap().is_some() || i.repeat().is_some()) || mixed(i) && linearity(std::slice::from_ref(i), self.arity).1.iter().any(|k| k.sum || k.multiple))
    }
}

/// 名前 `name` を、行 `rows` から決める
pub(super) fn solve<'a>(sheet: &'a Sheet<'a>, name: &'a str, rows: Vec<Row>) -> Solved<'a> {
    let declared = sheet.lines.iter().filter_map(|l| declaration(l)).find(|d| d.0 == name);
    let arity = declared.as_ref().map_or_else(|| rows.iter().filter(|r| r.structural()).map(|r| r.arity).min().unwrap_or(1), |d| d.1.len());
    let mut others: Vec<usize> = Vec::new();
    // 引数の数の違う行（T(1,0) は点を 1 つ渡したと読む）
    let (rows, odd): (Vec<Row>, Vec<Row>) = rows.into_iter().partition(|r| r.arity == arity || arity == 1);
    let mut told: Vec<Told> = odd.iter().map(|r| Told { line: r.line, what: What::Other, verdict: Verdict::Unused("引数の数が、ほかの行と違います".into()) }).collect();
    let (each, all) = {
        let ids: Vec<fieldnum::multilinear::Identity> = rows.iter().filter(|r| r.arity == arity).filter_map(|r| r.identity.clone()).collect();
        let (each, all) = linearity(&ids, arity);
        let mut each = each.into_iter();
        (rows.iter().map(|r| if r.arity == arity && r.identity.is_some() { each.next().unwrap_or_default() } else { Vec::new() }).collect::<Vec<_>>(), all)
    };
    let whats: Vec<What> = rows
        .iter()
        .zip(&each)
        .map(|(r, keeps)| {
            let id = r.identity.as_ref().filter(|_| r.arity == arity);
            if keeps.iter().any(|k| k.sum || k.multiple) {
                What::Keeps(keeps.clone())
            } else if let Some((to, q)) = id.and_then(|i| i.swap()) {
                What::Swap(to, q)
            } else if let Some(at) = id.and_then(|i| i.repeat()) {
                What::Repeat(at)
            } else if r.functional {
                What::Functional
            } else if r.roles.is_empty() {
                What::Value
            } else {
                What::Other
            }
        })
        .collect();
    let shapes = shapes(sheet, name, &rows, arity, declared.as_ref().map(|d| (d.1.clone(), d.2)));
    let (takes, gives, lack) = match shapes {
        Ok((t, g, lack)) => (t, g, lack),
        Err(e) => {
            told.extend(rows.iter().zip(&whats).map(|(r, w)| Told { line: r.line, what: w.clone(), verdict: Verdict::New }));
            return Solved { told, state: State::Missing(e), ctx: Ctx::new(sheet, name, vec![Shape::Num; arity], Shape::Num) };
        }
    };
    let mut ctx = Ctx::new(sheet, name, takes, gives);
    // 1 次元なら、定数倍だけで線型（f(x) = f(1)x）
    let linear: Vec<bool> = all.iter().zip(&ctx.takes).map(|(k, s)| k.both() || k.multiple && *s == Shape::Num).collect();
    let lacking = missing(&all, &linear, &rows, &whats, arity);
    if let Some(why) = lacking.or(lack) {
        finish_roles(&mut told, &rows, &whats, &each, arity);
        return Solved { told, state: State::Missing(why), ctx };
    }
    if ctx.unknowns() > UNKNOWNS {
        finish_roles(&mut told, &rows, &whats, &each, arity);
        return Solved { told, state: State::Missing(format!("成分が {} 個あり、多すぎて決められません", ctx.unknowns())), ctx };
    }
    let mut system = System::default();
    // 連立方程式に足した行の番号と、その式
    let mut used: Vec<(usize, Vec<Equation>)> = Vec::new();
    let mut later: Vec<usize> = Vec::new();
    let mut verdicts: Vec<Verdict> = Vec::new();
    for (k, r) in rows.iter().enumerate() {
        let before = linearity(&rows[..k].iter().filter(|r| r.arity == arity).filter_map(|r| r.identity.clone()).collect::<Vec<_>>(), arity).1;
        verdicts.push(match equations(&mut ctx, r) {
            Err(e) => {
                if r.given.is_empty() && !r.structural() {
                    others.push(r.line);
                }
                Verdict::Unused(e.text())
            }
            Ok(None) => {
                later.push(k);
                Verdict::Unused(String::new())
            }
            Ok(Some(eqs)) => {
                let mut trial = system.clone();
                let mut verdict = Verdict::Follows;
                for (left, right) in &eqs {
                    match trial.add(left, right) {
                        None => verdict = Verdict::Unused(Halt::Big.text()),
                        Some(Added::Follows) => {}
                        Some(Added::New) if verdict == Verdict::Follows => verdict = Verdict::New,
                        Some(Added::New) => {}
                        Some(Added::Clash(p)) => {
                            if held(&ctx, &p) {
                                verdict = Verdict::Now(partners(&used, &eqs).into_iter().map(|j| rows[j].line).collect());
                                continue;
                            }
                            verdict = Verdict::Clash(partners(&used, &eqs).into_iter().map(|j| rows[j].line).collect());
                        }
                    }
                    if matches!(verdict, Verdict::Clash(_) | Verdict::Unused(_)) {
                        break;
                    }
                }
                // 線型であること自体は、置いた式に入っているので、上の行だけで示せるかを別に見る
                if let (Verdict::Follows, What::Keeps(keeps)) = (&verdict, &whats[k]) {
                    if keeps.iter().zip(&before).any(|(k, b)| k.sum && !b.sum || k.multiple && !b.multiple) {
                        verdict = Verdict::New;
                    }
                }
                if !matches!(verdict, Verdict::Clash(_) | Verdict::Unused(_)) {
                    system = trial;
                    used.push((k, eqs));
                }
                verdict
            }
        });
    }
    let clash = |v: &[Verdict]| v.iter().any(|v| matches!(v, Verdict::Clash(_)));
    let mut state = State::Clash(None);
    if let Some((_, free)) = system.solution(ctx.unknowns(), &|i| Poly::var(i as u32)) {
        if free.len() > FREE {
            state = State::Missing(format!("あと {} 個の値（{} など）を決めれば決まります", free.len(), spot(&ctx, free[0])));
        } else {
            let names = constants(sheet, &ctx, free.len());
            let left: Vec<(String, usize)> = names.into_iter().zip(free).collect();
            let atoms: Vec<(usize, u32)> = left.iter().map(|(n, i)| (*i, ctx.atom(n))).collect();
            let of = |i: usize| atoms.iter().find(|a| a.0 == i).map_or_else(Poly::zero, |a| Poly::var(a.1));
            ctx.values = system.solution(ctx.unknowns(), &of).map(|s| s.0);
            ctx.numeric = false;
            // 写像の 2 次の式の行は、決まった式を入れて確かめる
            for k in later {
                verdicts[k] = match residue(&ctx, &rows[k]) {
                    Ok(p) if p.iter().all(Poly::is_zero) => Verdict::Follows,
                    Ok(p) if left.is_empty() && p.iter().all(|p| held(&ctx, p)) => Verdict::Now(used.iter().map(|u| rows[u.0].line).collect()),
                    Ok(_) if left.is_empty() => Verdict::Clash(used.iter().map(|u| rows[u.0].line).collect()),
                    Ok(_) => Verdict::Unused(format!("{} が 2 回以上掛かる式なので、決めるのには使いません", crate::expand::pretty_name(name))),
                    Err(e) => Verdict::Unused(e.text()),
                };
            }
            state = State::Known { left };
            // 決まった式を、使った行の全部に入れて確かめる
            let mut fits = |numeric: bool, k: usize| {
                ctx.numeric = numeric;
                residue(&ctx, &rows[k]).is_ok_and(|p| p.iter().all(|p| p.is_zero() || held(&ctx, p)))
            };
            if used.iter().any(|(k, _)| !fits(false, *k) && !fits(true, *k)) {
                state = State::Missing("決まった式を元の行に入れて、確かめられませんでした".into());
            }
        }
    }
    if clash(&verdicts) {
        state = State::Clash(if let State::Known { left } = state { Some(left) } else { None });
    }
    ctx.numeric = false;
    told.extend(rows.iter().zip(whats).zip(verdicts).filter(|((r, _), _)| !others.contains(&r.line)).map(|((r, what), verdict)| Told { line: r.line, what, verdict }));
    told.sort_by_key(|t| t.line);
    Solved { told, state, ctx }
}

/// 式がまだ決まらないときの、行ごとの答え（言っていることだけ）
fn finish_roles(told: &mut Vec<Told>, rows: &[Row], whats: &[What], each: &[Vec<Keeps>], arity: usize) {
    let mut before = vec![Keeps::default(); arity];
    for ((r, w), e) in rows.iter().zip(whats).zip(each) {
        let again = matches!(w, What::Keeps(_)) && e.iter().zip(&before).all(|(k, b)| (!k.sum || b.sum) && (!k.multiple || b.multiple));
        for (b, k) in before.iter_mut().zip(e) {
            b.sum |= k.sum;
            b.multiple |= k.multiple;
        }
        told.push(Told { line: r.line, what: w.clone(), verdict: if again { Verdict::Follows } else { Verdict::New } });
    }
    told.sort_by_key(|t| t.line);
}

/// 線型と言えない引数があれば、何が足りないか
fn missing(all: &[Keeps], linear: &[bool], rows: &[Row], whats: &[What], arity: usize) -> Option<String> {
    let bad: Vec<usize> = (0..arity).filter(|&j| !linear[j]).collect();
    let first = *bad.first()?;
    if whats.contains(&What::Functional) && all.iter().all(|k| !k.multiple) {
        return Some("この性質だけでは決まりません（連続などが要ります）".into());
    }
    let place = |j: usize| if arity == 1 { String::new() } else { format!("{} つ目の引数", j + 1) };
    let k = all[first];
    if k.sum {
        let at = if arity == 1 { "和を保つだけ".into() } else { format!("{}は和を保つだけ", place(first)) };
        return Some(format!("{at}で、定数倍の行がありません（和だけでは線型と言えず、決まりません。連続などが要ります）"));
    }
    if k.multiple {
        let at = if arity == 1 { "定数倍を保つだけ".into() } else { format!("{}は定数倍を保つだけ", place(first)) };
        return Some(format!("{at}で、和の行がありません（線型と言えません）"));
    }
    let list = bad.iter().map(|j| format!("{} つ目", j + 1)).collect::<Vec<_>>().join("と ");
    let _ = rows;
    Some(if arity == 1 { "線型かが決まりません".into() } else { format!("{list}の引数で線型かが決まりません") })
}

type Told3 = (Vec<Shape>, Shape, Option<String>);

/// 引数と値の形。決められなければ、その理由（形が食い違うときは Err）
fn shapes(sheet: &Sheet, name: &str, rows: &[Row], arity: usize, declared: Option<(Vec<Shape>, Shape)>) -> Result<Told3, String> {
    if let Some((t, g)) = declared {
        return Ok((t, g, None));
    }
    let mut takes: Vec<Clues> = (0..arity).map(|_| Clues::default()).collect();
    let mut gives = Clues::default();
    let own: BTreeSet<usize> = rows.iter().map(|r| r.line).collect();
    let mut loose = false;
    let mut look = |args: &[Expr], row: Option<&Row>| {
        if arity == 1 && args.len() > 1 {
            takes[0].exact.insert(Shape::Vec(args.len()));
        } else if args.len() == arity {
            args.iter().zip(&mut takes).for_each(|(a, c)| c.see(a, sheet, row, 0));
            loose |= row.is_none() && args.iter().any(|a| matches!(a, Expr::Var(v) if matches!(v.as_str(), "x" | "y" | "z" | "t")));
        }
    };
    for r in rows {
        let mut calls = Vec::new();
        [&r.left, &r.right].into_iter().for_each(|e| called(e, name, &mut calls));
        calls.iter().for_each(|c| look(c, Some(r)));
    }
    // ほかの行の呼び出しの引数
    for k in (0..sheet.lines.len()).filter(|k| !own.contains(k)) {
        let Some(s) = sheet.scan(k) else { continue };
        for at in s.uses(name) {
            let Some(end) = s.tok(at + 1).filter(|t| **t == crate::parser::Tok::LParen).and_then(|_| s.close(at + 1)) else { continue };
            let args: Option<Vec<Expr>> = s.arguments(at + 1, end).iter().map(|a| sheet.parse(a, &[name.to_string()])).collect();
            args.into_iter().for_each(|a| look(&a, None));
        }
    }
    let takes_matrix = takes.iter().any(|c| c.matrix || c.exact.iter().any(|s| matches!(s, Shape::Mat(_))));
    // 値の形: 写像の呼び出しの入っていない側と、T(T(u)) = u のような文字
    for r in rows {
        for (a, b) in [(&r.left, &r.right), (&r.right, &r.left)] {
            let mut calls = Vec::new();
            called(a, name, &mut calls);
            if calls.is_empty() {
                gives.see(a, sheet, None, 0);
                let vector = terms(a).iter().flatten().any(|f| matches!(f, Expr::Var(v) if matches!(r.roles.get(v), Some(Role::Vector(_)))));
                if vector && matches!(b, Expr::Apply { .. }) {
                    gives.at_least = gives.at_least.max(usize::MAX);
                }
            }
        }
    }
    let same = gives.at_least == usize::MAX;
    if same {
        gives.at_least = 0;
    }
    let one = |c: &Clues| -> Result<Option<Shape>, String> {
        let mut found: Vec<Shape> = c.exact.iter().copied().collect();
        // 行列とベクトルが混ざれば（T(Au) の A）、行列を数えない
        if found.iter().any(|s| matches!(s, Shape::Vec(_))) {
            found.retain(|s| !matches!(s, Shape::Mat(_)));
        }
        match found.as_slice() {
            [] => Ok(None),
            [s] => Ok(Some(*s)),
            _ => Err("引数の成分の数がそろっていません".into()),
        }
    };
    let fixed: Vec<Option<Shape>> = takes.iter().map(one).collect::<Result<_, _>>()?;
    let mut out = one(&gives).map_err(|_| "値の成分の数がそろっていません".to_string())?;
    let mut most = takes.iter().map(|c| c.at_least).max().unwrap_or(0);
    if arity > 1 && gives.at_least > 0 {
        most = most.max(gives.at_least);
    }
    let named = most;
    if most > 0 {
        // e₁ だけが書いてあっても、1 次元とは読まない
        most = most.max(arity).max(2);
    }
    let known = fixed.iter().flatten().copied().next();
    let mut lack = None;
    let rest = known.or(if most > 0 { Some(Shape::Vec(most)) } else { None });
    let rest = match rest {
        Some(s) => s,
        None if takes_matrix => {
            lack = Some("行列の大きさが決まりません（I_2 のように書くと決まります）".to_string());
            Shape::Mat(2)
        }
        None if arity > 1 => Shape::Vec(arity),
        None if loose => Shape::Num,
        None => {
            let n = crate::expand::pretty_name(name);
            lack = Some(format!("値の行がまだありません（{n}(e₁) = … のように、基本のベクトルでの値を書くと決まります）"));
            Shape::Vec(2)
        }
    };
    let takes: Vec<Shape> = fixed.iter().map(|s| s.unwrap_or(rest)).collect();
    if let Some(s) = takes.iter().find(|s| matches!(s, Shape::Vec(n) if *n < named)) {
        return Err(format!("e{} は、{} 成分のベクトルにありません", super::say::sub(named), s.dim()));
    }
    if out.is_none() && gives.at_least > 0 {
        let n = if arity > 1 { takes[0].dim() } else { gives.at_least.max(takes[0].dim()) };
        out = Some(Shape::Vec(n));
    }
    if out.is_none() && same {
        out = Some(takes[0]);
    }
    let out = match out {
        Some(s) => s,
        None => {
            if arity == 1 && takes[0] != Shape::Num && !takes_matrix && lack.is_none() && !rows.iter().any(|r| r.roles.is_empty()) {
                let n = crate::expand::pretty_name(name);
                lack = Some(format!("値の行がまだありません（{n}(e₁) = … のように、基本のベクトルでの値を書くと決まります）"));
            }
            Shape::Num
        }
    };
    Ok((takes, out, lack))
}

type Equation = (BTreeMap<usize, Rat>, Poly);

/// 行の左辺 − 右辺を、動く文字の係数ごとに分けたもの（どれも 0 になるはず）
fn residue(ctx: &Ctx, r: &Row) -> Result<Vec<Poly>, Halt> {
    let mut env = Env::new();
    let mut next = LETTER;
    let mut fresh = |shape: Shape| {
        let items = (0..shape.size() as u32).map(|k| Poly::var(next + k)).collect();
        next += shape.size() as u32;
        Value { shape, items }
    };
    for (v, role) in &r.roles {
        let shape = match role {
            Role::Vector(j) => {
                let s = ctx.takes[*j];
                match r.given.get(v) {
                    Some(g) if g.size != if s == Shape::Num { 1 } else { s.dim() } => return Err(Halt::Cannot(format!("{} の成分の数が、ほかの行と違います", crate::expand::pretty_name(v)))),
                    _ => s,
                }
            }
            Role::Scalar => Shape::Num,
            Role::Matrix => Shape::Mat(ctx.takes[0].dim()),
        };
        env.insert(v.clone(), fresh(shape));
    }
    let dim = ctx.gives.dim();
    // 番号の文字 $e_i,e_j$ は、1 から成分の数までの全部
    let n = ctx.takes[0].dim();
    let mut out = Vec::new();
    for mut code in 0..n.pow(r.indices.len() as u32) {
        for i in &r.indices {
            let items = (0..n).map(|j| Poly::constant(Rat::int(i128::from(j == code % n)))).collect();
            env.insert(i.clone(), Value { shape: ctx.takes[0], items });
            code /= n;
        }
        let diff = ctx.eval(&r.left, &env, dim)?.minus(ctx.eval(&r.right, &env, dim)?)?;
        out.extend(diff.items.iter().flat_map(|p| p.split(&|v| v >= LETTER).into_values()));
    }
    Ok(out)
}

/// 行を、係数 T の 1 次方程式に直す。T が 2 回以上掛かる行は None
fn equations(ctx: &mut Ctx, r: &Row) -> Result<Option<Vec<Equation>>, Halt> {
    ctx.numeric = false;
    for numeric in [false, true] {
        ctx.numeric = numeric;
        let parts = residue(ctx, r)?;
        let mut out = Vec::new();
        let mut mixed = false;
        for p in &parts {
            let (mut left, mut right) = (BTreeMap::new(), Poly::zero());
            for (m, k) in &p.0 {
                let t: u32 = m.iter().filter(|x| x.0 < ATOM).map(|x| x.1).sum();
                match (t, m.as_slice()) {
                    (0, _) => right = right.sub(&Poly([(m.clone(), *k)].into())).ok_or(Halt::Big)?,
                    (1, [(i, 1)]) => drop(left.insert(*i as usize, *k)),
                    (1, _) => mixed = true,
                    _ => {
                        ctx.numeric = false;
                        return Ok(None);
                    }
                }
            }
            out.push((left, right));
        }
        if !mixed {
            ctx.numeric = false;
            return Ok(Some(out));
        }
    }
    ctx.numeric = false;
    Err(Halt::Cannot("値の決まっていない文字が引数の中にあります".into()))
}

/// 定数だけの式が、今のスライダーの値で 0 か（スライダーでない定数があれば、0 と言わない）
fn held(ctx: &Ctx, p: &Poly) -> bool {
    let mut sum = 0.0;
    let mut size = 0.0;
    for (m, k) in &p.0 {
        let mut t = k.value();
        for (v, e) in m {
            if *v < ATOM {
                return false;
            }
            match ctx.sheet.params.get(&ctx.atom_name(*v)) {
                Some(x) if x.im == 0.0 => t *= x.re.powi(*e as i32),
                _ => return false,
            }
        }
        sum += t;
        size += t.abs();
    }
    sum.abs() <= 1e-12 * size
}

/// 行の式 `eqs` とぶつかる、いちばん少ない組の行（1 つずつ外して、まだぶつかるなら外す）
fn partners(used: &[(usize, Vec<Equation>)], eqs: &[Equation]) -> Vec<usize> {
    let clash = |keep: &[usize]| {
        let mut s = System::default();
        keep.iter().flat_map(|k| used[*k].1.iter()).chain(eqs).any(|(l, r)| matches!(s.add(l, r), Some(Added::Clash(_))))
    };
    let mut keep: Vec<usize> = (0..used.len()).collect();
    for k in 0..used.len() {
        let less: Vec<usize> = keep.iter().copied().filter(|j| *j != k).collect();
        if clash(&less) {
            keep = less;
        }
    }
    keep.into_iter().map(|k| used[k].0).collect()
}

/// 残った定数の名前 $c$・$c_1,c_2,\dots$（ほかの行が決めた名前・性質の行の右辺の文字は避ける。スライダーなら、その値を使う）
fn constants(sheet: &Sheet, ctx: &Ctx, n: usize) -> Vec<String> {
    let clear = |l: &str| !sheet.is_defined(l) && !ctx.has_atom(l);
    let names = |l: &str| -> Vec<String> { if n == 1 { vec![l.to_string()] } else { (1..=n).map(|k| format!("{l}{k}")).collect() } };
    ["c", "k", "m", "h", "s"].into_iter().map(names).find(|v| v.iter().all(|x| clear(x))).unwrap_or_else(|| names("C"))
}

/// 係数の番号の表す値 $D(e_1,e_2)$（LaTeX でない、短い字）
pub(super) fn spot(ctx: &Ctx, k: usize) -> String {
    let (w, at) = ctx.place(k);
    let args: Vec<String> = at
        .iter()
        .zip(&ctx.takes)
        .map(|(i, s)| match s {
            Shape::Num => "1".into(),
            Shape::Vec(_) => format!("e{}", super::say::sub(i + 1)),
            Shape::Mat(n) => format!("E{}{}", super::say::sub(i / n + 1), super::say::sub(i % n + 1)),
        })
        .collect();
    let call = format!("{}({})", crate::expand::pretty_name(ctx.name), args.join(", "));
    if ctx.gives == Shape::Num { call } else { format!("{call} の {} つ目の成分", w + 1) }
}
