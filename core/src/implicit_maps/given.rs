//! 渡した値ごとに条件を解く（文書 36 の RG5）: 点・行列・集合を渡す写像の値と、1 つに決まらない写像の候補。
//!
//! - 点・行列は、値の成分を文字にして条件を成分の等式に分け、[`super::points`] で解く。出た候補を条件に入れて、文の判定で確かめる
//! - 集合は、値 m だけが残った条件を、量化の無い条件に直して解く（[`crate::judge::regions`]）。直せなければ、渡した集合の端を候補にして、
//!   条件に合うこと・ほかに無いことを文の判定で確かめる。確かめられない値は出さない

use super::text::{bin, chain, num, var};
use super::{points, real, say, whole, with_sheet, Answer, Map, Shown};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::num::{Int, Rat};
use crate::exact::term::Term;
use crate::expand::pretty_name;
use crate::generic::Scan;
use crate::judge;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE, Tok};

/// 値ごとに解く写像の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 集合を渡す
    Set,
    /// 点・行列を渡す
    Space,
}

/// 単位行列の名前（決めた行が無いとき）
const UNITS: [&str; 2] = ["I", "E"];

/// 条件の中での引数の使われ方から、値ごとに解く写像か
pub(super) fn kind(map: &Map, body: &str) -> Option<Kind> {
    let s = Scan::new(body)?;
    let sets = ['∈', '∉', '⊆', '⊂', '⊇', '⊃', '∩', '∪', '∖'];
    let set = |k: usize| matches!(s.tok(k), Some(Tok::Sym(c)) if sets.contains(c));
    let arg = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if map.args.contains(v));
    if (0..s.len_tokens()).any(|k| arg(k) && (k > 0 && set(k - 1) || matches!(s.tok(k + 1), Some(Tok::Sym('⊆' | '⊂' | '⊇' | '⊃' | '∩' | '∪' | '∖'))))) {
        return Some(Kind::Set);
    }
    let upper = |v: &str| v.starts_with(|c: char| c.is_uppercase()) || v.starts_with("vec_");
    if !map.args.iter().any(|a| upper(a)) {
        return None;
    }
    let shaped = (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Op(o)) => matches!(o.as_str(), "norm" | "det" | "tr" | "transpose" | "inv" | "dot"),
        Some(Tok::Var(v)) => UNITS.contains(&v.as_str()) && !map.args.contains(v) && *v != map.value && !crate::expand::is_defined(v),
        _ => false,
    });
    shaped.then_some(Kind::Space)
}

/// 引数が点・行列か（数の写像にも、点・行列を渡せる。$P-A=B-P$）
pub(super) fn shaped(args: &[String], sheet: &[String], params: &Params) -> bool {
    args.iter().any(|a| a.contains(['⟦', ',']) || a.contains(|c: char| c.is_uppercase()))
        && with_sheet(&sheet.join("\n"), &mut args.to_vec(), params, |rows| rows.iter().any(|a| matches!(literal(a, params), Some(Expr::Tuple(_) | Expr::Matrix { .. })))).unwrap_or(false)
}

/// 展開した式（読めなければ None）
fn literal(text: &str, params: &Params) -> Option<Expr> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    super::text::open(&e, params).ok()
}

/// 有理数に決まる数（スライダーは今の値）
fn rational(e: &Expr, params: &Params) -> Option<Rat> {
    let defs = crate::expand::current_defs();
    let t = crate::exact::with_work_limit(50_000, || Converter::new(&defs, params).term(e).ok()).0?;
    if let Term::Num(q) = t { Some(q) } else { None }
}

fn of_rat(q: &Rat) -> Option<Expr> {
    let int = |v: Int| i64::try_from(&v).ok().filter(|v| v.unsigned_abs() < 1 << 53).map(|v| num(v as f64));
    let top = int(q.numerator().clone())?;
    if Int::from(q.denominator().clone()) == Int::ONE { Some(top) } else { Some(bin(BinOp::Div, top, int(Int::from(q.denominator().clone()))?)) }
}

/// 呼び出しの文（画面の字）
fn call(map: &Map, args: &[String]) -> String {
    let shown = |a: &String| a.trim().replace("⦃", "{").replace("⦄", "}").replace('*', "·").replace('-', "−");
    format!("{}({})", pretty_name(&map.name), args.iter().map(shown).collect::<Vec<_>>().join(", "))
}

/// 写像の値の文
pub(super) fn value(map: &Map, kind: Kind, args: &[String], sheet: &[String], params: &Params) -> Result<String, String> {
    let all = sheet.join("\n");
    // 引数・値の文字と同じ名前の行は、条件の中では使わない
    let inner: String = sheet.iter().filter(|l| !map.args.iter().chain([&map.value]).any(|n| super::defines(l, n))).cloned().collect::<Vec<_>>().join("\n");
    match kind {
        Kind::Set => {
            // 名前の付いた集合は、名前のまま渡す（引数の文字と同じ名前なら、右辺の文を渡す）
            let texts: Vec<String> = args
                .iter()
                .map(|a| {
                    let a = a.trim();
                    let own = sheet.iter().filter(|_| map.args.iter().any(|n| n == a) || a == map.value).find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == a).map(|x| x.1.trim().to_string()));
                    own.unwrap_or_else(|| a.to_string())
                })
                .collect();
            of_sets(map, &texts, args, &inner, params)
        }
        Kind::Space => {
            let mut rows = args.to_vec();
            let given = with_sheet(&all, &mut rows, params, |rows| {
                rows.iter()
                    .map(|a| {
                        let e = literal(a, params).ok_or_else(|| format!("{} の引数 {a} を読めません", pretty_name(&map.name)))?;
                        let exact = |e: &Expr| rational(e, params).and_then(|q| of_rat(&q)).ok_or_else(|| format!("{} には、成分が有理数に決まった点・行列だけを渡せます", pretty_name(&map.name)));
                        Ok(match &e {
                            Expr::Tuple(v) => Expr::Tuple(v.iter().map(exact).collect::<Result<_, String>>()?),
                            Expr::Matrix { rows, cols, items } => Expr::Matrix { rows: *rows, cols: *cols, items: items.iter().map(exact).collect::<Result<_, String>>()? },
                            e => exact(e)?,
                        })
                    })
                    .collect::<Result<Vec<Expr>, String>>()
            })??;
            let mut body = [map.body.clone()];
            let mut inside = params.clone();
            inside.retain(|n, _| *n != map.value && !map.args.contains(n));
            with_sheet(&inner, &mut body, &inside, |b| in_space(map, &given, args, &b[0], &inside))?
        }
    }
}

fn in_space(map: &Map, given: &[Expr], args: &[String], body: &str, params: &Params) -> Result<String, String> {
    let name = || call(map, args);
    let f = crate::parser::parse_formula(body, &crate::expand::names()).map_err(|e| e.message)?;
    let shape = given.iter().find(|e| matches!(e, Expr::Tuple(_) | Expr::Matrix { .. }));
    let upper = map.value.starts_with(|c: char| c.is_uppercase()) || map.value.starts_with("vec_") || !map.args.iter().any(|a| a.starts_with(|c: char| c.is_uppercase()));
    let letters = |n: usize| -> Vec<String> { (1..=n).map(|k| format!("{}′{k}", map.value)).collect() };
    // 値の形: 大文字・太字の値は引数と同じ形、小文字は数
    let (unknowns, value) = match shape {
        Some(Expr::Tuple(v)) if upper => {
            let l = letters(v.len());
            (l.clone(), Expr::Tuple(l.iter().map(|n| var(n)).collect()))
        }
        Some(Expr::Matrix { rows, cols, .. }) if upper => {
            let l = letters(rows * cols);
            (l.clone(), Expr::Matrix { rows: *rows, cols: *cols, items: l.iter().map(|n| var(n)).collect() })
        }
        _ => (letters(1), var(&letters(1)[0])),
    };
    let size = match shape {
        Some(Expr::Matrix { rows, .. }) => *rows,
        _ => 0,
    };
    let identity = |n: usize| Expr::Matrix { rows: n, cols: n, items: (0..n * n).map(|k| num(if k % (n + 1) == 0 { 1.0 } else { 0.0 })).collect() };
    // 成分 A_1・P_2（点だけ）
    let part = |name: &str, k: usize| -> Option<Expr> {
        let whole = if name == map.value { &value } else { &given[map.args.iter().position(|a| a == name)?] };
        if let Expr::Tuple(v) = whole { v.get(k.checked_sub(1)?).cloned() } else { None }
    };
    let f = f.rewrite_exprs(&|e| match e {
        Expr::Index { name, index } => if let Expr::Num(k) = **index { part(name, k as usize) } else { None },
        Expr::Var(n) => crate::expand::split_subscript(n).and_then(|(h, d)| part(h, d.parse().ok()?)),
        _ => None,
    });
    let filled = crate::logic::substitute(&f, &|n| {
        if n == map.value {
            return Some(value.clone());
        }
        if let Some(k) = map.args.iter().position(|a| a == n) {
            return Some(given[k].clone());
        }
        let unit = UNITS.iter().find(|u| n.strip_prefix(**u).is_some_and(|r| r.is_empty() || r.trim_start_matches('_').parse::<usize>().is_ok_and(|k| k == size)));
        (size > 0 && unit.is_some() && !crate::expand::is_defined(n) && !params.contains_key(n)).then(|| identity(size))
    });
    let parts = components(&filled, params)?;
    // 「かつ」の外側の等式から候補
    let mut equations = Vec::new();
    gather(&parts, &mut equations);
    let refuse = |why: &str| format!("{} の値を求められません: {why}", name());
    let found = points::solve(&equations, &unknowns).map_err(|e| match e {
        points::No::Shape => refuse("条件が、多項式と長さの等式ではありません"),
        points::No::Free => refuse("等式だけでは 1 つに決まりません（満たすものが無数にあるか、この方法では解けません）"),
        points::No::Irrational => refuse("分数で書けない数が出てきます"),
        points::No::Big => refuse("条件が大きすぎます"),
    })?;
    let mut good = Vec::new();
    for v in found {
        let v: Vec<Expr> = v.iter().map(of_rat).collect::<Option<_>>().ok_or_else(|| refuse("桁が大きすぎます"))?;
        let at = crate::logic::substitute(&parts, &|n| unknowns.iter().position(|u| u == n).map(|k| v[k].clone()));
        match judge::truth(&at, params) {
            Some(true) => good.push(v),
            Some(false) => {}
            None => return Err(refuse("候補が条件に合うかを決められません")),
        }
    }
    let shown = |v: &[Expr]| match &value {
        Expr::Tuple(_) => format!("({})", v.iter().map(judge::text).collect::<Vec<_>>().join(", ")),
        Expr::Matrix { cols, .. } => format!("({})", v.chunks(*cols).map(|r| r.iter().map(judge::text).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")),
        _ => judge::text(&v[0]),
    };
    let text = |e: &Expr| super::text::plain(e).unwrap_or_default();
    match good.as_slice() {
        [v] => Ok(match &value {
            Expr::Tuple(_) => format!("({})", v.iter().map(text).collect::<Vec<_>>().join(",")),
            Expr::Matrix { cols, .. } => format!("⟦{}⟧", v.chunks(*cols).map(|r| r.iter().map(text).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")),
            _ => format!("({})", text(&v[0])),
        }),
        [] => Err(format!("{} の値はありません（条件を満たす {} が無い）", name(), pretty_name(&map.value))),
        many => Err(format!("{} は 1 つに決まりません: {} の候補は {}", name(), pretty_name(&map.value), many.iter().take(4).map(|v| shown(v)).collect::<Vec<_>>().join("、"))),
    }
}

/// 点・行列どうしの等式を、成分ごとの等式に
fn components(f: &Formula, params: &Params) -> Result<Formula, String> {
    let go = |g: &Formula| components(g, params);
    let all = |v: &[Formula]| v.iter().map(go).collect::<Result<Vec<_>, _>>();
    Ok(match f {
        Formula::And(v) => Formula::And(all(v)?),
        Formula::Or(v) => Formula::Or(all(v)?),
        Formula::Not(a) => Formula::Not(Box::new(go(a)?)),
        Formula::Implies(a, b) => Formula::Implies(Box::new(go(a)?), Box::new(go(b)?)),
        Formula::Iff(a, b) => Formula::Iff(Box::new(go(a)?), Box::new(go(b)?)),
        Formula::Ne(a, b) => Formula::Not(Box::new(go(&chain(a.clone(), Rel::Eq, b.clone()))?)),
        Formula::Chain(c) => {
            let v: Vec<Expr> = c.exprs.iter().map(|e| super::text::open(e, params)).collect::<Result<_, _>>()?;
            let items = |e: &Expr| match e {
                Expr::Tuple(v) => Some((v.len(), v.clone())),
                Expr::Matrix { cols, items, .. } => Some((*cols, items.clone())),
                _ => None,
            };
            let mut out = Vec::new();
            for (k, r) in c.rels.iter().enumerate() {
                match (items(&v[k]), items(&v[k + 1])) {
                    (Some((m, a)), Some((n, b))) if *r == Rel::Eq && m == n && a.len() == b.len() => out.extend(a.into_iter().zip(b).map(|(a, b)| chain(a, Rel::Eq, b))),
                    (None, None) => out.push(chain(v[k].clone(), *r, v[k + 1].clone())),
                    // 零ベクトル・零行列の 0
                    (Some((_, a)), None) if *r == Rel::Eq && matches!(v[k + 1], Expr::Num(z) if z == 0.0) => out.extend(a.into_iter().map(|a| chain(a, Rel::Eq, num(0.0)))),
                    _ => return Err("左右の形（点・行列の大きさ）が違う等式があります".into()),
                }
            }
            if out.len() == 1 { out.remove(0) } else { Formula::And(out) }
        }
        f => f.clone(),
    })
}

fn gather(f: &Formula, out: &mut Vec<Expr>) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| gather(g, out)),
        Formula::Chain(c) => c.rels.iter().enumerate().filter(|(_, r)| **r == Rel::Eq).for_each(|(k, _)| out.push(bin(BinOp::Sub, c.exprs[k].clone(), c.exprs[k + 1].clone()))),
        _ => {}
    }
}

/// 集合を渡す写像の値
fn of_sets(map: &Map, texts: &[String], args: &[String], sheet: &str, params: &Params) -> Result<String, String> {
    let Some(s) = Scan::new(&map.body) else { return Err(format!("{} の条件を読めません", pretty_name(&map.name))) };
    let (mut body, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(j) = map.args.iter().position(|a| a == v) else { continue };
        body.push_str(&s.chars(from, s.start(k)));
        body.push_str(&if texts[j].chars().count() == 1 { texts[j].clone() } else { format!("({})", texts[j]) });
        from = s.end(k);
    }
    body.push_str(&s.chars(from, s.len()));
    let mut inside = params.clone();
    inside.remove(&map.value);
    let mut rows = [body];
    with_sheet(sheet, &mut rows, &inside, |b| {
        let name = || call(map, args);
        let unknown = || format!("{} の値は、この方法では決められません", name());
        let f = crate::parser::parse_formula(&b[0], &crate::expand::names()).map_err(|e| format!("{} の条件を読めません: {}", name(), e.message))?;
        let at = |e: &Expr| crate::logic::substitute(&f, &|n| (n == map.value).then(|| e.clone()));
        let m = || var(&map.value);
        let lookup = |n: &str| crate::expand::set_def(n);
        // 値だけが残った条件
        if let Some(g) = judge::regions::exact(&f, &inside, &lookup, std::slice::from_ref(&map.value)) {
            let set = SetE::Builder { point: m(), cond: Box::new(g) };
            if let Some(ends) = crate::views::line_ends(&set, &inside) {
                let single: Vec<&Expr> = ends.iter().filter(|(a, b)| a.0 == b.0 && !a.2).map(|(a, _)| &a.1).collect();
                if ends.is_empty() {
                    return Err(format!("{} の値はありません（条件を満たす {} が無い）", name(), pretty_name(&map.value)));
                }
                if single.len() == ends.len() {
                    if let ([v], Some(true)) = (single.as_slice(), judge::truth(&at(single[0]), &inside)) {
                        return super::text::engine(v, &[], &inside).map(|t| format!("({t})")).ok_or_else(unknown);
                    }
                }
                if ends.len() > 1 || single.is_empty() {
                    let list: Vec<String> = ends.iter().take(4).map(|(a, b)| if a.0 == b.0 { judge::text(&a.1) } else { format!("{} から {} まで", end(a), end(b)) }).collect();
                    return Err(format!("{} は 1 つに決まりません: {} の候補は {}", name(), pretty_name(&map.value), list.join("、")));
                }
            }
        }
        // 渡した集合の端を候補に
        let names = crate::expand::names();
        for t in texts {
            for op in ["supof", "infof", "maxof", "minof"] {
                let Ok(e) = crate::parser::parse_with(&format!("@{op}({t})"), &names) else { continue };
                let Ok(v) = super::text::open(&e, &inside) else { continue };
                if v.infinity_sign().is_some() || matches!(v, Expr::Num(n) if !n.is_finite()) || judge::truth(&at(&v), &inside) != Some(true) {
                    continue;
                }
                let other = Formula::Implies(Box::new(f.clone()), Box::new(chain(m(), Rel::Eq, v.clone())));
                let only = Formula::Quant { exists: false, var: map.value.clone(), range: None, body: Box::new(other) };
                if judge::truth(&only, &inside) == Some(true) {
                    return super::text::engine(&v, &[], &inside).map(|t| format!("({t})")).ok_or_else(unknown);
                }
            }
        }
        // どの値でも成り立たないか
        let some = Formula::Quant { exists: true, var: map.value.clone(), range: None, body: Box::new(f.clone()) };
        if judge::truth(&some, &inside) == Some(false) {
            return Err(format!("{} の値はありません（条件を満たす {} が無い）", name(), pretty_name(&map.value)));
        }
        Err(unknown())
    })?
}

fn end(e: &(f64, Expr, bool)) -> String {
    match e.0 {
        v if v == f64::INFINITY => "∞".into(),
        v if v == f64::NEG_INFINITY => "−∞".into(),
        _ => judge::text(&e.1),
    }
}

/// 引数が全部、決まった数なら、その式と値
fn constants(args: &[String], sheet: &[String], params: &Params) -> Option<Vec<(Expr, f64)>> {
    let mut rows = args.to_vec();
    with_sheet(&sheet.join("\n"), &mut rows, params, |rows| {
        rows.iter()
            .map(|a| {
                let e = literal(a, params)?;
                let mut v = Vec::new();
                e.collect_vars(&mut v);
                if v.iter().any(|n| !params.contains_key(n)) {
                    return None;
                }
                let x = crate::expand::numbers(std::slice::from_ref(&e), params)?[0];
                x.is_finite().then_some((e, x))
            })
            .collect()
    })
    .ok()
    .flatten()
}

/// 値を使う前に、その引数で 1 つに決まるかを見る（決まらないと分かったときだけ Err）
pub(super) fn check(a: &Answer, args: &[String], sheet: &[String], params: &Params) -> Result<(), String> {
    let Some(x) = constants(args, sheet, params) else { return Ok(()) };
    let map = &a.map;
    let name = || call(map, args);
    let nothing = |more: &str| Err(format!("{} の値はありません（条件を満たす {} が無い{more}）", name(), pretty_name(&map.value)));
    if let Some(d) = a.definition.as_deref().filter(|d| d.contains(&format!("@{}(", whole::NAME))) {
        let sliders: Vec<f64> = d.trim_end_matches(')').rsplit_once('(').map(|x| x.1.split(',').skip(1 + map.args.len()).filter_map(|n| params.get(&crate::views::unwritten(n)).map(|v| v.re)).collect()).unwrap_or_default();
        let at: Vec<f64> = x.iter().map(|v| v.1).chain(sliders).collect();
        return match whole::solve(d, &at) {
            Some(whole::Values::All(v)) if v.len() == 1 => Ok(()),
            Some(whole::Values::All(v)) if v.is_empty() => nothing(""),
            Some(whole::Values::All(v) | whole::Values::Several(v)) => Err(format!("{} は 1 つに決まりません: {} の候補は {}", name(), pretty_name(&map.value), v.iter().map(|v| say::number(*v)).collect::<Vec<_>>().join("、"))),
            _ => Err(format!("{} の値は、調べる整数が多すぎて決められません", name())),
        };
    }
    let put = |f: &Formula| crate::logic::substitute(f, &|n| map.args.iter().position(|a| a == n).map(|k| x[k].0.clone()));
    if let Some(d) = &a.domain {
        if judge::truth(&put(d), params) == Some(false) {
            let place = say::place(map, d, params).map(|t| format!("。{t} だけ")).unwrap_or_default();
            return nothing(&place);
        }
    }
    if !a.sure || a.domain.is_none() && !a.total {
        let inner = |b: &[String]| {
            let f = crate::parser::parse_formula(&b[0], &crate::expand::names()).ok()?;
            let some = Formula::Quant { exists: true, var: map.value.clone(), range: None, body: Box::new(put(&f)) };
            Some((judge::truth(&some, params), real::roots(map, &f, &x.iter().map(|v| v.0.clone()).collect::<Vec<_>>(), params)))
        };
        let others: String = sheet.iter().filter(|l| !map.args.iter().chain([&map.value]).any(|n| super::defines(l, n))).cloned().collect::<Vec<_>>().join("\n");
        if let Ok(Some((some, roots))) = with_sheet(&others, &mut [map.body.clone()], params, inner) {
            if some == Some(false) {
                return nothing("");
            }
            if let Some(v) = roots.filter(|v| v.len() > 1) {
                return Err(format!("{} は 1 つに決まりません: {} の候補は {}", name(), pretty_name(&map.value), say::values(&v)));
            }
        }
    }
    Ok(())
}

/// 式の作れない写像の、決まった数での値の文
pub(super) fn at_number(a: &Answer, args: &[String], sheet: &[String], params: &Params) -> Result<String, String> {
    let map = &a.map;
    let Some(x) = constants(args, sheet, params) else { return Err(format!("{}（決まった数は渡せます）", a.why)) };
    let texts: Vec<String> = x.iter().map(|v| super::text::engine(&v.0, &[], params).unwrap_or_default()).collect();
    let others: String = sheet.iter().filter(|l| !map.args.iter().chain([&map.value]).any(|n| super::defines(l, n))).cloned().collect::<Vec<_>>().join("\n");
    of_sets(map, &texts, args, &others, params)
}

/// 1 つに決まらない写像の行 `k(4)`: 候補を見せる
pub(super) fn candidates(a: &Answer, args: &[String], sheet: &[String], params: &Params) -> Result<Shown, String> {
    let map = &a.map;
    let Some(x) = constants(args, sheet, params) else { return Err(a.why.clone()) };
    let at: Vec<Expr> = x.iter().map(|v| v.0.clone()).collect();
    let others: String = sheet.iter().filter(|l| !map.args.iter().chain([&map.value]).any(|n| super::defines(l, n))).cloned().collect::<Vec<_>>().join("\n");
    let mut inside = params.clone();
    inside.retain(|n, _| *n != map.value && !map.args.contains(n));
    let found = with_sheet(&others, &mut [map.body.clone()], &inside, |b| {
        let f = crate::parser::parse_formula(&b[0], &crate::expand::names()).ok()?;
        real::values(map, &f, &at, &inside)
    })?;
    let name = call(map, args);
    let kind = match found.as_deref() {
        None => a.why.clone(),
        Some([]) => format!("{name} の候補は見つかりません（条件を満たす {} が無い）", pretty_name(&map.value)),
        Some([v]) => format!("{name} の候補は {} だけ。{}", say::values(std::slice::from_ref(v)), a.why),
        Some(v) => format!("1 つに決まりません: {name} の候補は {}", say::values(v)),
    };
    // 値の行と同じ高さの、候補の集合（条件を足して 1 つに決まると、同じ場所が値の行に替わる）
    let notes = found.as_deref().and_then(|v| say::set(v, params)).into_iter().collect();
    Ok(Shown { name: map.name.clone(), kind, notes, uses: a.shown.uses.clone(), ..Default::default() })
}
