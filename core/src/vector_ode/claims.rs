//! 解を使う行: 値・主張・解の量。
//!
//! 両辺を、状態の成分と時間の式に開いてから（[`Opener`]）、次の順に決める。
//!
//! 1. 式で書ける解なら、入れて 0 になるかを調べる
//! 2. 差が恒等的に 0 か、差の時間の微分が方程式から 0 で初めの値で等しければ、真（エネルギー・角運動量の保存。解の式は要らない）
//! 3. 調べた時刻のどれかで、計算の誤差よりはっきり違えば、偽（その時刻を言う）
//! 4. どれでもなければ、決められないと言う

use super::read::{chain, definition_of, letters, plain, Opener, Value};
use super::solve::{program, tidy, vanishes, words};
use super::{shown, slot, within, Known, Solved, TIME};
use crate::complex_rows::{neat, number};
use crate::eval::Params;
use crate::exact::diff;
use crate::exact::term::{sub, Term};
use crate::generic::{written, Scan};
use crate::parser::Rel;

/// 行の読み
pub(super) enum Read {
    Told { kind: String, latex: String, defines: Option<String> },
    /// 解を定義の行にして、今までの道で読む文
    Instead(String),
}

/// 1 つの等式・不等式の答え
enum Truth {
    Yes(String),
    No(String),
    Maybe(String),
}

/// 調べる時刻（初めの時刻からの差）
const TIMES: [f64; 13] = [0.0, 1.0, 2.0, 0.5, -1.0, 3.0, 0.7, -0.5, 4.3, -2.2, 5.9, 8.1, 11.7];

pub(super) fn read(line: &str, s: &Solved, params: &Params) -> Result<Read, String> {
    let g = &s.group;
    let text = plain(line);
    let exact = s.states().is_some();
    let time = letters(&text, g, params);
    let instead = || Read::Instead(super::called(&text, &names(s), time.first().map_or(g.system.var.as_str(), String::as_str)));
    let rough = std::cell::Cell::new(false);
    let refused: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
    let values = |at: &Term| s.values(at, &rough).inspect_err(|e| *refused.borrow_mut() = Some(e.clone()));
    let mut opener = Opener::of(g, params);
    opener.letters = time.clone();
    opener.values = Some(&values);
    if let Known::Numeric { at, .. } = &s.known {
        opener.from = Some(at.clone());
    }
    // 解の量を決める行 E(t)=…・L=r×r'
    let body = text.split_once('=').map_or("", |x| x.1).trim();
    if let Some(name) = definition_of(&text, params).filter(|n| g.quantities.iter().any(|q| q.name == *n && q.body.trim() == body)) {
        // t を書かない E=… は、t の式の値になるので、文で答える
        if exact && g.quantities.iter().any(|q| q.name == name && q.letter.is_some()) {
            return Ok(instead());
        }
        let v = within(&g.lines, params, || opener.finish(&opener.parse(body)?))?;
        return Ok(Read::Told { kind: quantity(&name, &v, s), latex: String::new(), defines: Some(name) });
    }
    if text.contains(|c| "⇔⇒∧∨¬∈⦃∣≠≈∼".contains(c)) || crate::views::split_args(&text).is_none_or(|a| a.len() != 1) {
        return if exact { Ok(instead()) } else { Err(limited(s)) };
    }
    let sides = within(&g.lines, params, || {
        let (exprs, rels) = chain(&text, &opener.known()).ok_or("式が読めません")?;
        let one = |e| {
            rough.set(false);
            opener.finish(e).map(|v| (v, rough.get()))
        };
        Ok((exprs.iter().map(one).collect::<Result<Vec<_>, _>>()?, rels))
    });
    // 解が続かない時刻の値は、どの道でも答えない
    if let Some(why) = refused.take() {
        return Err(why);
    }
    let free = opener.free.borrow().clone();
    let (sides, rels) = match sides {
        Ok(x) if free.is_empty() => x,
        _ if exact => return Ok(instead()),
        Ok(_) => return Err(unknown(&free, s)),
        Err(e) if !free.is_empty() => return Err(if e.contains("vode") { unknown(&free, s) } else { e }),
        Err(e) => return Err(if e.contains("vode") { limited(s) } else { e }),
    };
    if rels.is_empty() {
        if exact {
            return Ok(instead());
        }
        return value(&sides[0].0, s, sides[0].1);
    }
    let mut out = Truth::Yes(String::new());
    for (k, rel) in rels.iter().enumerate() {
        let pairs = pairs(&sides[k].0, &sides[k + 1].0)?;
        match compare(&pairs, *rel, s, [sides[k].1, sides[k + 1].1], &g.system.var) {
            Truth::No(t) => {
                out = Truth::No(t);
                break;
            }
            Truth::Maybe(t) => out = Truth::Maybe(t),
            Truth::Yes(t) => {
                if matches!(&out, Truth::Yes(old) if old.is_empty()) {
                    out = Truth::Yes(t);
                }
            }
        }
    }
    let kind = match out {
        Truth::Yes(t) => format!("成り立つ（真）{t}{}", sliders(&text, s, params)),
        Truth::No(t) => format!("成り立たない（偽）{t}"),
        // 不等式は、今までの道が範囲を調べられることがある
        Truth::Maybe(_) if exact && rels == [Rel::Eq] => return Ok(instead()),
        Truth::Maybe(t) => format!("真か偽か、この方法では決められません{t}"),
    };
    Ok(Read::Told { kind, latex: String::new(), defines: None })
}

/// 「（g = 9.8 のとき）」
fn sliders(text: &str, s: &Solved, params: &Params) -> String {
    let mut names: Vec<String> = s.group.names.iter().filter(|n| params.contains_key(*n)).cloned().collect();
    names.extend(Scan::new(text).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| params.contains_key(n)));
    names.sort();
    names.dedup();
    let one = |n: &String| format!("{} = {}", shown(n), params.get(n).map_or(String::new(), |v| crate::complex_rows::short(*v)));
    if names.is_empty() { String::new() } else { format!("（{} のとき）", names.iter().map(one).collect::<Vec<_>>().join(", ")) }
}

fn names(s: &Solved) -> Vec<String> {
    s.group.unknowns().iter().map(|u| u.name.clone()).collect()
}

fn list(s: &Solved) -> String {
    names(s).iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ")
}

fn limited(s: &Solved) -> String {
    let n = list(s);
    match &s.known {
        Known::Open { missing } => format!("{n} の解が 1 つに決まっていません（方程式に、条件 {missing} を足してください）"),
        _ => format!("{n} の解を表す式が見つからないので、この形の行は計算できません（{n}(1) のような値、|{n}(t)| = 1 のような等式、時間の微分の等式は調べられます）"),
    }
}

fn unknown(free: &[String], s: &Solved) -> String {
    let v = &free[0];
    format!("変数 '{v}' はここでは使えません（{} の解を使う行で使えるのは、時間 {}・スライダーと、ほかの行で決めた名前です）", list(s), s.group.system.var)
}

/// 成分ごとの左辺と右辺
fn pairs(l: &Value<Term>, r: &Value<Term>) -> Result<Vec<(Term, Term)>, String> {
    let zero = |t: &Term| t.is_zero();
    Ok(match (l, r) {
        (Value::One(a), Value::One(b)) => vec![(a.clone(), b.clone())],
        (Value::Many(a), Value::Many(b)) if a.len() == b.len() => a.iter().cloned().zip(b.iter().cloned()).collect(),
        (Value::Many(a), Value::One(z)) if zero(z) => a.iter().map(|a| (a.clone(), Term::zero())).collect(),
        (Value::One(z), Value::Many(b)) if zero(z) => b.iter().map(|b| (Term::zero(), b.clone())).collect(),
        _ => {
            let words = |v: &Value<Term>| match v {
                Value::One(_) => "数".to_string(),
                Value::Many(v) => format!("{} 成分のベクトル", v.len()),
            };
            return Err(format!("左辺は{}、右辺は{}なので、比べられません（両辺を、同じ成分の数のベクトルか、数どうしにしてください）", words(l), words(r)));
        }
    })
}

/// 式に残っている、状態の文字と時間の文字を、解で置き換えた式
fn placed(t: &Term, s: &Solved) -> Term {
    let Some(states) = s.states() else { return t.clone() };
    (0..states.len()).fold(t.clone(), |t, k| diff::subst(&t, &format!("{{{}}}", slot(k)), &states[k]))
}

fn holds(rel: Rel, a: f64, b: f64, slack: f64) -> bool {
    match rel {
        Rel::Eq => (a - b).abs() <= slack,
        Rel::Lt | Rel::Le => a <= b + slack,
        Rel::Gt | Rel::Ge => a + slack >= b,
    }
}

fn compare(pairs: &[(Term, Term)], rel: Rel, s: &Solved, rough: [bool; 2], var: &str) -> Truth {
    let sys = &s.group.system;
    let n = sys.len();
    let moving = pairs.iter().any(|(a, b)| sys.moves(a) || sys.moves(b));
    // 数値解の値を使う辺には「約」を付ける
    let numeric = s.states().is_none();
    let near = [
        rough[0] || numeric && pairs.iter().any(|p| sys.still(&p.0)),
        rough[1] || numeric && pairs.iter().any(|p| sys.still(&p.1)),
    ];
    let rough = rough[0] || rough[1];
    let pairs: Vec<(Term, Term)> = pairs.iter().map(|(a, b)| (placed(a, s), placed(b, s))).collect();
    let gaps: Vec<Term> = pairs.iter().map(|(a, b)| sub(a.clone(), b.clone())).collect();
    let show = |l: Vec<f64>, r: Vec<f64>| {
        let many = |v: Vec<f64>| if v.len() == 1 { Value::One(v[0]) } else { Value::Many(v) };
        let word = |near: bool| if near { "約 " } else { "" };
        let (a, b) = (words(&many(l)), words(&many(r)));
        let tail = if a == b { "。近い値ですが、等しくありません" } else { "" };
        format!("左辺 {}{a}・右辺 {}{b}{tail}", word(near[0]), word(near[1]))
    };
    let always = if moving { format!("。どの {var} でも等しい") } else { String::new() };
    if rel == Rel::Eq && !rough && gaps.iter().all(Term::is_zero) {
        return Truth::Yes(always);
    }
    // 決まった値どうし
    if !pairs.iter().any(|(a, b)| sys.moves(a) || sys.moves(b)) {
        let at = |t: &Term| number(&neat(t)).filter(|z| z.im == 0.0).map(|z| z.re);
        let (Some(l), Some(r)) = (pairs.iter().map(|p| at(&p.0)).collect::<Option<Vec<_>>>(), pairs.iter().map(|p| at(&p.1)).collect::<Option<Vec<_>>>()) else {
            return Truth::Maybe("（値が計算できません）".into());
        };
        if !rough && rel == Rel::Eq {
            let same: Vec<Option<bool>> = gaps.iter().map(|g| if g.is_zero() { Some(true) } else { crate::exact::ball::is_zero(&neat(g), &mut Vec::new()) }).collect();
            if same.iter().all(|x| *x == Some(true)) {
                return Truth::Yes(always);
            }
            if same.contains(&Some(false)) {
                return Truth::No(format!("（{}）", show(l, r)));
            }
        }
        let slack = |a: f64, b: f64| (if rough { 1e-7 } else { 1e-12 }) * (1.0 + a.abs().max(b.abs()));
        if l.iter().zip(&r).any(|(a, b)| !holds(rel, *a, *b, slack(*a, *b))) {
            return Truth::No(format!("（{}）", show(l, r)));
        }
        let apart = l.iter().zip(&r).all(|(a, b)| (a - b).abs() > slack(*a, *b));
        if rel != Rel::Eq && apart {
            return Truth::Yes(format!("（{}）", show(l, r)));
        }
        return Truth::Maybe(format!("（{}。数値計算の誤差の中で一致しますが、等しいとは示せません）", show(l, r).replace("。近い値ですが、等しくありません", "")));
    }
    if matches!(rel, Rel::Eq) {
        if gaps.iter().all(|g| vanishes(g, n)) {
            return Truth::Yes(if s.states().is_some() || matches!(s.known, Known::Numeric { .. }) { format!("。どの {var} でも等しい") } else { format!("。どの初期条件の解でも、どの {var} でも等しい") });
        }
        if s.states().is_none() && gaps.iter().all(|g| steady(g, s)) {
            return Truth::Yes(format!("。初めの値で等しく、差の時間の微分が方程式から 0 になるので、どの {var} でも等しい"));
        }
    }
    if let Known::Numeric { sure: false, .. } = &s.known {
        return Truth::Maybe(format!("（{}）", super::solve::branching(&list(s))));
    }
    // 時刻ごとの値
    let all = super::solve::letters(n);
    let vars: Vec<&str> = all.iter().map(String::as_str).collect();
    let programs: Option<Vec<_>> = pairs.iter().map(|(a, b)| Some((program(a, &vars)?, program(b, &vars)?))).collect();
    let Some(programs) = programs else { return Truth::Maybe("（両辺の値を計算できません）".into()) };
    let from = match &s.known {
        Known::Exact { at, .. } => number(at).map(|z| z.re),
        Known::Numeric { flow, .. } => Some(flow.from()),
        Known::Open { .. } => None,
    };
    let Some(from) = from else {
        let Known::Open { missing } = &s.known else { return Truth::Maybe(String::new()) };
        return Truth::Maybe(format!("（どの初期条件でも成り立つとは示せません。条件 {missing} を足すと、その解で調べます）"));
    };
    let smooth = s.states().is_none_or(|v| v.iter().all(super::solve::whole));
    let mut seen = 0;
    for d in TIMES {
        let t = from + d;
        let (y, gap) = match &s.known {
            Known::Numeric { flow, .. } => match flow.at(t) {
                Some(x) => x,
                None => continue,
            },
            _ if !smooth && !s.continues(&number_term(from), &number_term(t)) => continue,
            _ => (vec![0.0; n], 0.0),
        };
        let columns: Vec<[f64; 1]> = y.iter().chain([&t]).map(|v| [*v]).collect();
        let columns: Vec<&[f64]> = columns.iter().map(|c| &c[..]).collect();
        let at = |p: &crate::eval::Program| {
            let mut out = [f64::NAN];
            p.eval_batch_real(&columns[..p.vars().len()], &mut out);
            out[0]
        };
        let (l, r): (Vec<f64>, Vec<f64>) = programs.iter().map(|(a, b)| (at(a), at(b))).unzip();
        if l.iter().chain(&r).any(|v| !v.is_finite()) {
            continue;
        }
        seen += 1;
        let slack = |a: f64, b: f64| 1e-9 * (1.0 + a.abs().max(b.abs())) + 1e3 * gap * (1.0 + a.abs().max(b.abs())) + if s.states().is_none() { 1e-7 } else { 0.0 };
        if l.iter().zip(&r).any(|(a, b)| !holds(rel, *a, *b, slack(*a, *b))) {
            return Truth::No(format!("。反例: {var} = {} のとき、{}", words(&Value::One(t)), show(l, r)));
        }
    }
    Truth::Maybe(if seen == 0 { "（調べた時刻で、両辺の値がありません）".into() } else { format!("（数値で調べた {seen} 個の時刻では{}が、すべての時刻で成り立つとは示せません）", if rel == Rel::Eq { "一致します" } else { "成り立ちます" }) })
}

fn number_term(v: f64) -> Term {
    crate::exact::num::rat_of_literal(v).map_or(Term::zero(), Term::Num)
}

/// 初めの値と、何回か（[`DEPTH`] まで）の時間の微分の初めの値が 0 で、その次の微分が方程式から 0 になる式か（0 になる多項式しか無いので、ずっと 0）
fn steady(t: &Term, s: &Solved) -> bool {
    let Known::Numeric { at, start, .. } = &s.known else { return false };
    let sys = &s.group.system;
    let mut now = t.clone();
    for _ in 0..DEPTH {
        let first = (0..start.len()).fold(now.clone(), |t, k| diff::subst(&t, &format!("{{{}}}", slot(k)), &start[k]));
        let first = neat(&diff::subst(&first, &format!("{{{TIME}}}"), at));
        if !(first.is_zero() || first.is_number() && crate::exact::ball::is_zero(&first, &mut Vec::new()) == Some(true)) {
            return false;
        }
        let Ok(next) = sys.total(&now) else { return false };
        if vanishes(&next, sys.len()) {
            return true;
        }
        now = next;
    }
    false
}

/// [`steady`] で微分する回数の上限（位置の和・重心は 2 回で決まる）
const DEPTH: usize = 3;

/// 式だけの行の値
fn value(v: &Value<Term>, s: &Solved, rough: bool) -> Result<Read, String> {
    let items = match v {
        Value::One(t) => vec![t.clone()],
        Value::Many(v) => v.clone(),
    };
    if items.iter().any(|t| s.group.system.moves(t)) {
        // 時間によらない量なら、その値
        if let Some(t) = constant(v, s) {
            return Ok(Read::Told { kind: format!("時間によらず一定で、値は {t}（時間の微分が、方程式から 0 になります）"), latex: String::new(), defines: None });
        }
        return Err(limited(s));
    }
    let numbers: Vec<f64> = items.iter().map(|t| number(t).map(|z| z.re)).collect::<Option<_>>().ok_or("値が計算できません")?;
    let shown = words(&if let Value::One(_) = v { Value::One(numbers[0]) } else { Value::Many(numbers) });
    let latex = format!("{}{}", if rough { "\\approx " } else { "" }, shown.replace('−', "-"));
    let kind = if rough { format!("値は約 {shown}（微分方程式を数値で解いた近似）") } else { format!("値は {shown}") };
    Ok(Read::Told { kind, latex, defines: None })
}

/// 時間によらない量の、値の文
fn constant(v: &Value<Term>, s: &Solved) -> Option<String> {
    if s.states().is_some() {
        let one = |t: &Term| {
            let t = neat(&placed(t, s));
            (!s.group.system.moves(&t)).then(|| crate::complex_rows::words(&t))
        };
        return match v {
            Value::One(t) => one(t),
            Value::Many(v) => v.iter().map(one).collect::<Option<Vec<_>>>().map(|v| format!("({})", v.join(", "))),
        };
    }
    let Known::Numeric { at, start, .. } = &s.known else { return None };
    let sys = &s.group.system;
    let first = |t: &Term| {
        let t = (0..start.len()).fold(t.clone(), |t, k| diff::subst(&t, &format!("{{{}}}", slot(k)), &start[k]));
        neat(&diff::subst(&t, &format!("{{{TIME}}}"), at))
    };
    let still = |t: &Term| sys.total(t).is_ok_and(|d| vanishes(&d, sys.len()));
    match v {
        Value::One(t) => still(t).then(|| crate::complex_rows::words(&first(t))),
        Value::Many(v) => v.iter().all(still).then(|| format!("({})", v.iter().map(|t| crate::complex_rows::words(&first(t))).collect::<Vec<_>>().join(", "))),
    }
}

/// 解の量の行の説明
fn quantity(name: &str, v: &Value<Term>, s: &Solved) -> String {
    let n = shown(name);
    if let Some(t) = constant(v, s) {
        return format!("{n} の定義（{} の解で決まる量）。時間によらず一定で、値は {t}", list(s));
    }
    let still = match v {
        Value::One(t) => vec![t.clone()],
        Value::Many(v) => v.clone(),
    }
    .iter()
    .all(|t| s.group.system.total(t).is_ok_and(|d| vanishes(&d, s.group.system.len())));
    if still {
        return format!("{n} の定義（{} の解で決まる量）。どの解でも、時間によらず一定です", list(s));
    }
    format!("{n} の定義（{} の解で決まる量。時間で変わります）", list(s))
}

/// 解を定義の行にした一覧
/// （`own` は、これから読む行。その行が決める量は、二重に決めない）
pub(super) fn definitions(s: &Solved, lines: &[String], own: &str) -> Vec<String> {
    let own = plain(own);
    let own = own.split_once('=').map_or("", |x| x.1).trim().to_string();
    let g = &s.group;
    let var = &g.system.var;
    let mut out = g.lines.clone();
    if s.states().is_none() {
        return out;
    }
    out.extend(solutions(s, lines));
    for q in g.quantities.iter().filter(|q| q.body.trim() != own) {
        let head = q.letter.as_ref().map_or(written(&q.name), |l| format!("{}({})", written(&q.name), written(l)));
        let letter = q.letter.as_ref().unwrap_or(var);
        out.push(format!("{head}={}", super::called(&q.body, &names(s), &written(letter))));
    }
    out
}

/// 解（と、使う行のある成分）を決める行 `{vec_r}(t)=(…)`
pub(super) fn solutions(s: &Solved, lines: &[String]) -> Vec<String> {
    let g = &s.group;
    let var = &g.system.var;
    let mut out = Vec::new();
    let Some(states) = s.states() else { return out };
    let text = |t: &Term| crate::exact::latex::to_engine(&tidy(t)).replace(&format!("{{{TIME}}}"), &written(var));
    for (k, u) in g.unknowns().iter().enumerate() {
        let items: Vec<String> = (0..g.system.size).map(|i| text(&states[g.system.slot(k, i, 0)])).collect();
        out.push(format!("{}({})=({})", written(&u.name), written(var), items.join(",")));
        // 成分 r_1(t) を使う行のために
        for (i, item) in items.iter().enumerate() {
            for name in Opener::components(&u.name, i) {
                if lines.iter().any(|l| Scan::new(l).is_some_and(|s| s.uses(&name).next().is_some())) && !g.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(name.as_str())) {
                    out.push(format!("{}({})={item}", written(&name), written(var)));
                }
            }
        }
    }
    out
}
