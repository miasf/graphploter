//! 汎関数 $J(u)=\int_a^bL(x,u,u',\dots)\,dx$ の微分（文書 41 の CG2）。
//!
//! - $DJ(u)[h]=\left.\frac{d}{d\varepsilon}J(u+\varepsilon h)\right|_{\varepsilon=0}$（定義のとおり。$\delta J(u)[h]$ とも書く）
//! - $\frac{\delta J}{\delta u}=L_u-\frac{d}{dx}L_{u'}+\frac{d^2}{dx^2}L_{u''}-\dots$（$DJ(u)[h]$ の積分の中を部分積分して、$h$ に掛かる式）。
//!   $\frac{\delta J}{\delta u}=0$ がオイラー–ラグランジュ方程式
//!
//! 部分積分の端の項 $[L_{u'}h]_a^b$ は落とさない。$h$ が端で 0 でなければ $DJ(u)[h]\ne\int\frac{\delta J}{\delta u}h\,dx$ で、等式は「偽」になる。
//!
//! 範囲の違う積分の和（$\int_0^1u^2dx+\int_0^2u'^2dx$）では、$\frac{\delta J}{\delta u}$ は区間ごとに違う式になる（[`piecewise`]。文書 41 の CG9）。
//! 2 変数の $u(x,y)$ の $\iint$ は [`plane`]。
//!
//! 積分の中の $u$・$u'$ は、積分の文字の関数 $u(x)$・$u'(x)$ と読む。$u$・$h$ を式で決めていれば値、決めていなければ文字のまま

use std::collections::BTreeSet;

use super::calc::Calc;
use super::direction::slots;
use super::{answer, formula, function, taken, Answer};
use crate::exact::term::{add, mul, neg, Term};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::{Read, Sheet};

mod limits;
mod plane;

pub(crate) use limits::{early, plain_heads};

const STEP: &str = "#eps";
/// 汎関数微分の、向きの関数の名前（$h$ の代わり）
const HIDDEN: &str = "#dir";
/// 点での値 $u(1)$ を計算するときの、動く文字
const POINT: &str = "#pt";

/// 汎関数か: 1 つの引数を、積分の中で関数として（裸の u・u'・u(x)）使う定義
fn functional(sheet: &Sheet, name: &str) -> Option<(String, String)> {
    let (args, right) = function(sheet, name)?;
    let [u] = args.as_slice() else { return None };
    if !right.contains("@int(") {
        return limits::pointed(&right, u).then(|| (u.clone(), right.clone()));
    }
    let s = Scan::new(&right)?;
    // 端だけに出てくる J(x) = ∫_0^x f は、ふつうの関数
    let int = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int"))?;
    let end = s.close(int + 1)?;
    let inside = s.uses(u).any(|k| k > end) && !s.uses(u).any(|k| k > int && k < end);
    // 積分の文字と同じ名前・関数の引数だけの使い方 g(u) は、数の引数
    let called = s.uses(u).all(|k| !matches!(s.tok(k.wrapping_sub(2)), Some(Tok::Var(g)) if s.tok(k - 1) == Some(&Tok::LParen) && function(sheet, g).is_some()));
    (inside && called).then(|| (u.clone(), right.clone()))
}

/// 積分の中の u・u'・u(…) を、関数の呼び出しに。`on` は u の代わりの式を作る
fn dressed(e: &Expr, u: &str, var: Option<&str>, on: &dyn Fn(u8, Expr) -> Expr) -> Expr {
    let point = |v: Option<&str>| v.map(|v| Expr::Var(v.to_string()));
    e.rewrite(&|e| match e {
        Expr::Var(n) if n == u => point(var).map(|x| on(0, x)),
        Expr::Prime { name, order } if name == u => point(var).map(|x| on(*order, x)),
        Expr::Apply { name, primes, args } if name == u && args.len() == 1 => Some(on(*primes, dressed(&args[0], u, var, on))),
        Expr::Binder { op, var: v, args, body } if op == "int" && args.len() == 2 => Some(Expr::Binder {
            op: op.clone(),
            var: v.clone(),
            args: args.iter().map(|a| dressed(a, u, var, on)).collect(),
            body: Box::new(dressed(body, u, Some(v), on)),
        }),
        // du/dx と書いたもの
        Expr::Binder { op, var: v, args, body } if op == "diff" && Some(v.as_str()) == var && matches!(&**body, Expr::Var(n) if n == u) => {
            let k = match args.as_slice() {
                [] => 1,
                [Expr::Num(k)] => *k as u8,
                _ => return None,
            };
            point(var).map(|x| on(k, x))
        }
        _ => None,
    })
}

/// 式の中の汎関数の値 $J(v)$・$J(u+tv)$ を、定義の積分に（引数は関数。`functions` は、関数と読む文字）
fn valued(e: &Expr, sheet: &Sheet, names: &[String], functions: &BTreeSet<String>) -> Result<Expr, String> {
    let failed = std::cell::RefCell::new(None);
    let out = e.rewrite(&|e| {
        let Expr::Apply { name, primes: 0, args } = e else { return None };
        let (u, right) = functional(sheet, name)?;
        let [arg] = args.as_slice() else { return None };
        let mut names = names.to_vec();
        names.push(u.clone());
        let body = match crate::parser::parse_with(&right, &names) {
            Ok(b) => b,
            Err(e) => {
                *failed.borrow_mut() = Some(e.to_string());
                return None;
            }
        };
        // u^{(k)} の所に、引数の式を関数と見た k 階の導関数
        let on = |k: u8, x: Expr| {
            let at = |v: &str| functions.iter().fold(arg.clone(), |e, f| dressed(&e, f, Some(v), &plain(f)));
            match (&x, k) {
                (Expr::Var(v), 0) => at(v),
                (Expr::Var(v), _) => Expr::Binder { op: "diff".into(), var: v.clone(), args: if k == 1 { vec![] } else { vec![Expr::Num(f64::from(k))] }, body: Box::new(at(v)) },
                // u(1)・u'(0): 引数の式を関数と見て、その点での値
                _ => {
                    let at = at(POINT);
                    let at = if k == 0 { at } else { Expr::Binder { op: "diff".into(), var: POINT.into(), args: if k == 1 { vec![] } else { vec![Expr::Num(f64::from(k))] }, body: Box::new(at) } };
                    Expr::Op { op: "at".into(), args: vec![at, Expr::Var(POINT.into()), x] }
                }
            }
        };
        Some(dressed(&body, &u, None, &on))
    });
    failed.into_inner().map_or(Ok(out), Err)
}

fn plain(name: &str) -> impl Fn(u8, Expr) -> Expr + '_ {
    move |k, x| Expr::Apply { name: name.into(), primes: k, args: vec![x] }
}

/// 汎関数の書き方 1 つ
struct Found {
    name: String,
    /// $u$ の名前。汎関数微分では分母の文字
    at: String,
    /// 向き（無ければ汎関数微分 $\delta J/\delta u$）
    along: Option<String>,
    /// 2 階からの、残りの向き
    more: Vec<String>,
    /// $\frac{\delta J}{\delta u}(x)$ の点
    point: Option<String>,
    from: usize,
    to: usize,
    form: Form,
}

/// 微分の書き方
#[derive(PartialEq)]
enum Form {
    /// 記号 $DJ(u)[h]$・$\frac{\delta J}{\delta u}$
    Direct,
    /// 定義の極限 $\lim_{t\to0}\frac{F(u+tv)-F(u)}t$（文字・側・中身）
    Limit { var: String, side: i32, body: String },
    /// $\left.\frac d{dt}F(u+tv)\right\rvert_{t=p}$
    Slope { var: String, body: String, point: String },
}

fn found(s: &Scan, k: usize) -> Option<Found> {
    // DJ(u)[h]
    if let Some((order, name, args, dirs, to)) = super::direction::applied(s, k) {
        let ([u], [h, more @ ..]) = (args.as_slice(), dirs.as_slice()) else { return None };
        (dirs.len() == order).then_some(())?;
        return Some(Found { name, at: u.clone(), along: Some(h.clone()), more: more.to_vec(), point: None, from: k, to, form: Form::Direct });
    }
    let delta = |k: usize| matches!(s.tok(k), Some(Tok::Var(d)) if d == "delta");
    // δJ(u)[h]
    if delta(k) {
        let (Tok::Var(name), Some(Tok::LParen)) = (s.tok(k + 1)?, s.tok(k + 2)) else { return None };
        let end = s.close(k + 2)?;
        let (dirs, to) = slots(s, end + 1)?;
        let [h] = dirs.as_slice() else { return None };
        return Some(Found { name: name.clone(), at: s.arguments(k + 2, end).join(","), along: Some(h.clone()), more: Vec::new(), point: None, from: k, to, form: Form::Direct });
    }
    // ((δJ)/(δu))・((δJ(u))/(δu))・((δJ)/(δu(x)))
    if s.tok(k) != Some(&Tok::LParen) || s.tok(k + 1) != Some(&Tok::LParen) || !delta(k + 2) {
        return None;
    }
    let (top, end) = (s.close(k + 1)?, s.close(k)?);
    let Tok::Var(name) = s.tok(k + 3)? else { return None };
    if s.tok(top + 1) != Some(&Tok::Slash) || s.tok(top + 2) != Some(&Tok::LParen) || !delta(top + 3) {
        return None;
    }
    let Tok::Var(u) = s.tok(top + 4)? else { return None };
    let mut point = (s.tok(top + 5) == Some(&Tok::LParen)).then(|| s.close(top + 5).map(|e| s.arguments(top + 5, e).join(","))).flatten();
    let mut to = end;
    if s.tok(end + 1) == Some(&Tok::LParen) {
        let e = s.close(end + 1)?;
        point = Some(s.arguments(end + 1, e).join(","));
        to = e;
    }
    Some(Found { name: name.clone(), at: u.clone(), along: None, more: Vec::new(), point, from: k, to, form: Form::Direct })
}

/// 印 1 つ: 文の中の場所と、計算した値を入れる名前
type Slot = (usize, usize, Term);

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['D']) && !line.contains("{delta}") {
        return Ok(None);
    }
    with(line, sheet, notes, false)
}

/// 行の中の汎関数の書き方を値にする。`early` なら、定義の極限・$\delta F(u;v)$・決めていない関数どうしの等式も読む（[`limits`]）
fn with(line: &str, sheet: &Sheet, notes: &mut Vec<String>, early: bool) -> Read {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let known = |n: &str| functional(sheet, n).is_some();
    let own_d = taken(sheet, "D");
    let mut spots = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        match early.then(|| limits::found(&s, k, &known)).flatten().or_else(|| found(&s, k)).filter(|f| !(own_d && f.along.is_some() && s.tok(f.from) == Some(&Tok::Var("D".into())))) {
            Some(f) if plane::functional(sheet, &f.name).is_some() || functional(sheet, &f.name).is_some() => {
                k = f.to + 1;
                spots.push(f);
            }
            Some(f) if f.along.is_none() || matches!(s.tok(f.from), Some(Tok::Var(d)) if d == "delta") => {
                let j = crate::expand::screen_name(&f.name);
                return Err(format!("{j} は汎関数ではありません。{j}(u) = ∫_0^1 (u² + u′²) dx のように、u を積分の中の関数として使う行を足してください"));
            }
            _ => k += 1,
        }
    }
    if spots.is_empty() && !early {
        return Ok(None);
    }
    match spots.iter().filter(|f| plane::functional(sheet, &f.name).is_some()).count() {
        0 => {}
        n if n == spots.len() && spots.iter().any(|f| !f.more.is_empty()) => return Err("2 変数の汎関数の、2 階からの微分は計算できません".into()),
        n if n == spots.len() => return plane::read(line, &s, &spots, sheet, notes),
        _ => return Err("1 変数の汎関数と 2 変数の汎関数を、1 つの行には混ぜられません".into()),
    }
    // 引数・向きの名前と、行に出てくるほかの名前で、式の決まっていないもの
    let mut opaque = BTreeSet::new();
    let mut functions = BTreeSet::new();
    for f in &spots {
        if f.form != Form::Direct {
            continue;
        }
        for n in std::iter::once(&f.at).chain(&f.along).chain(&f.more) {
            let one = Scan::new(n).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
            let Some(v) = one else { return Err(format!("{n} の所には、関数の名前を 1 つ書いてください（h(x) = … と決めて、[h] の形で）")) };
            match function(sheet, &v) {
                Some((a, _)) if a.len() == 1 => {}
                Some(_) => return Err(format!("{} は 1 変数の関数にしてください", crate::expand::screen_name(&v))),
                None if taken(sheet, &v) || sheet.params.contains_key(&v) => return Err(format!("{} は関数ではありません（{}(x) = … と決めてください）", crate::expand::screen_name(&v), crate::expand::screen_name(&v))),
                None => {
                    opaque.insert(v.clone());
                }
            }
            functions.insert(v);
        }
    }
    if early {
        // 近づける文字は、その極限の中だけの文字（v→0 の v は関数）
        let vars: Vec<String> = spots.iter().filter_map(|f| match &f.form {
            Form::Limit { var, body, .. } if !body.contains(&format!("@norm({})", crate::views::written(var))) => Some(var.clone()),
            Form::Slope { var, .. } => Some(var.clone()),
            _ => None,
        }).collect();
        for v in limits::letters(line, sheet, &vars) {
            if function(sheet, &v).is_none() {
                opaque.insert(v.clone());
            }
            functions.insert(v);
        }
    }
    let mut used = super::slope::names(line, sheet);
    used.extend(functions.iter().filter(|f| !opaque.contains(*f)).cloned());
    super::remember(used);
    if spots.iter().any(|f| f.along.is_none()) {
        notes.push("δJ/δu は、DJ(u)[h] を部分積分して h に掛かる式です（端の項は別に残ります）".into());
    }
    for n in &opaque {
        notes.push(format!("{} は、何回でも微分できる関数として、文字のまま計算しました", crate::expand::screen_name(n)));
    }
    super::with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, opaque.clone());
        for f in spots.iter().filter(|f| f.along.is_none()) {
            let calc = calc.also(HIDDEN);
            let Some(all) = calc.integrals(&variation(f, HIDDEN, sheet, &calc)?, HIDDEN) else { continue };
            // 端の項を、落とさずに書く
            let mut ends = Vec::new();
            for g in &all {
                ends.push(calc.boundary(g, HIDDEN)?);
            }
            let ends = calc.neat(&add(ends));
            if !ends.is_zero() {
                let text = calc.latex(&ends).replace(&super::show::name_latex(HIDDEN), "h");
                let inner = if super::calc::components(&calc.neat(&crate::exact::commands::expand(&ends))).is_some() { "（u の値はベクトルなので、h との積は内積）" } else { "" };
                notes.push(format!("端の項（DJ(u)[h] の、積分のほかに残る分）: {}{inner}", super::show::words(&text).unwrap_or_else(|| "あり".into())));
            }
            if all.len() > 1 {
                if spots.len() > 1 {
                    return Err("範囲の違う積分の和の δJ/δu は、1 つの行に 1 つだけ書いてください".into());
                }
                return piecewise(&s, f, &all, &calc, &functions, sheet);
            }
        }
        let mut slots: Vec<Slot> = Vec::new();
        for f in &spots {
            let v = if f.form == Form::Direct { value(f, sheet, &calc)? } else { limits::value(f, sheet, &calc, &functions)? };
            slots.push((s.start(f.from), s.end(f.to), v));
        }
        // ほかの所の裸の u・h は、いちばん内の積分の文字（無ければ x）の関数
        let (mut text, mut from) = (String::new(), 0);
        let mut env = Vec::new();
        for (j, (a, b, v)) in slots.into_iter().enumerate() {
            text.push_str(&s.chars(from, a));
            text.push_str(&format!(" {{slot{j}}} "));
            env.push((format!("slot{j}"), v));
            from = b;
        }
        text.push_str(&s.chars(from, s.len()));
        let mut names = crate::expand::names();
        names.extend(functions.iter().cloned());
        let mut sides = Vec::new();
        for t in text.split('=') {
            let e = crate::parser::parse_with(t.trim(), &names).map_err(|e| e.to_string())?;
            let mut e = valued(&e, sheet, &names, &functions)?;
            for f in &functions {
                e = dressed(&e, f, Some("x"), &plain(f));
            }
            let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.term(&e, &env)).0?;
            sides.push(calc.settle(&t)?);
        }
        let marked = sides.iter().any(|t| calc.marked(t));
        // 値がベクトルの δJ/δu は、成分の式を見せる（(…, …) だけの行は、ベクトル場の図と読まれるため）
        if let ([t], [f], false) = (sides.as_slice(), spots.as_slice(), marked) {
            if let Some(v) = super::calc::components(&crate::exact::commands::expand(t)).filter(|_| f.along.is_none() && f.point.is_none()) {
                let latex = calc.latex(&Term::Tuple(v.iter().map(|c| calc.neat(c)).collect()));
                let kind = format!("式のまま計算すると: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
                return Ok(Some(answer(Answer { kind, latex })));
            }
        }
        if let ([t], false) = (sides.as_slice(), marked) {
            // u・h が決まっていれば、値（汎関数微分なら x の式）
            return Ok(Some(calc.engine(t).unwrap_or_default()));
        }
        if let [t] = sides.as_slice() {
            // 積分は、部分積分する前の形で見せる
            let shown = if let [(_, v)] = env.as_slice() { if text.trim() == "{slot0}" { v.clone() } else { t.clone() } } else { t.clone() };
            let latex = calc.latex(&calc.neat(&shown));
            let kind = format!("式のまま計算すると: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
            return Ok(Some(answer(Answer { kind, latex })));
        }
        // 決めていない u の オイラー–ラグランジュ方程式 δJ/δu = 0
        let zero = sides.iter().any(Term::is_zero);
        if marked && zero && spots.len() == 1 && spots[0].along.is_none() && opaque.contains(&spots[0].at) {
            let t = sides.iter().find(|t| !t.is_zero());
            let latex = format!("{}=0", t.map_or("0".into(), |t| calc.latex(t)));
            let kind = format!("オイラー–ラグランジュ方程式: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
            return Ok(Some(answer(Answer { kind, latex })));
        }
        let letters: Vec<String> = calc.letters(&add(sides.clone())).into_iter().filter(|v| !sheet.params.contains_key(v)).collect();
        Ok(Some(answer(Answer { kind: formula::verdict(&calc, &sides, &letters), latex: String::new() })))
    })
}

/// 範囲の違う積分の和の $\frac{\delta J}{\delta u}$ の行: 端で区切った区間ごとに、その区間を含む積分の分だけを足した式
fn piecewise(s: &Scan, f: &Found, all: &[(Term, String, Term, Term)], calc: &Calc, functions: &BTreeSet<String>, sheet: &Sheet) -> Read {
    let size = |t: &Term| crate::exact::ball::eval(t, 80).ok().filter(|v| v.is_real()).map(|v| v.to_f64().0);
    let mut cuts: Vec<(f64, Term)> = Vec::new();
    for t in all.iter().flat_map(|g| [&g.2, &g.3]) {
        let v = size(t).filter(|_| t.is_number()).ok_or("範囲の違う積分の和の δJ/δu は、端を数で書いてください（区間に分けるため）")?;
        if !cuts.iter().any(|c| (c.0 - v).abs() < 1e-12) {
            cuts.push((v, t.clone()));
        }
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    if all.iter().any(|g| size(&g.2) > size(&g.3)) {
        return Err("範囲の違う積分の和の δJ/δu では、積分の下の端を上の端より小さく書いてください".into());
    }
    let x = Term::Sym("x".into());
    let mut parts: Vec<Term> = Vec::new();
    for w in cuts.windows(2) {
        let mid = 0.5 * (w[0].0 + w[1].0);
        let mut sum = Vec::new();
        for g in all.iter().filter(|g| size(&g.2).is_some_and(|a| a < mid) && size(&g.3).is_some_and(|b| mid < b)) {
            sum.push(calc.put(&euler(calc, &g.0, &g.1, HIDDEN)?, &g.1, &x)?);
        }
        parts.push(calc.neat(&add(sum)));
    }
    let shown = |t: &Term| super::show::words(&calc.latex(t)).unwrap_or_else(|| "…".into());
    let place = |k: usize| format!("{} < x < {}", shown(&cuts[k].1), shown(&cuts[k + 1].1));
    // 点の値
    let mut only = None;
    if let Some(p) = &f.point {
        let at = formula::read(p, calc)?;
        let v = size(&at).filter(|_| at.is_number()).ok_or("範囲の違う積分の和の δJ/δu(…) の点は、数で書いてください")?;
        if let Some(c) = cuts.iter().find(|c| (c.0 - v).abs() < 1e-12) {
            return Err(format!("x = {} は積分の端なので、δJ/δu の値は決まりません（左右で式が違い、端の項があります）", shown(&c.1)));
        }
        let k = cuts.windows(2).position(|w| w[0].0 < v && v < w[1].0).ok_or("この点は、どの積分の範囲にも入りません")?;
        parts = vec![calc.put(&parts[k], "x", &at)?];
        only = Some(k);
    }
    let text = format!("{} {{slot0}} {}", s.chars(0, s.start(f.from)), s.chars(s.end(f.to), s.len()));
    let mut names = crate::expand::names();
    names.extend(functions.iter().cloned());
    if text.trim() == "{slot0}" {
        if parts.iter().any(|t| calc.marked(t)) {
            if only.is_some() {
                let latex = calc.latex(&parts[0]);
                return Ok(Some(answer(Answer { kind: format!("式のまま計算すると: {}", shown(&parts[0])), latex })));
            }
            let rows: Vec<String> = parts.iter().enumerate().map(|(k, t)| format!("{}&{}<x<{}", calc.latex(t), calc.latex(&cuts[k].1), calc.latex(&cuts[k + 1].1))).collect();
            let kind = format!("区間ごとに、式のまま計算すると: {}", parts.iter().enumerate().map(|(k, t)| format!("{} で {}", place(k), shown(t))).collect::<Vec<_>>().join("、"));
            return Ok(Some(answer(Answer { kind, latex: format!("\\begin{{cases}}{}\\end{{cases}}", rows.join("\\\\")) })));
        }
        let engine = |t: &Term| calc.engine(t).unwrap_or_default();
        if only.is_some() {
            return Ok(Some(engine(&parts[0])));
        }
        let rows: Vec<String> = parts.iter().enumerate().map(|(k, t)| format!("{},{}<x<{}", engine(t), engine(&cuts[k].1), engine(&cuts[k + 1].1))).collect();
        return Ok(Some(format!("@cases({})", rows.join(";"))));
    }
    // 等式: 区間ごとに比べる
    let mut open = false;
    let mut first = String::new();
    for (k, v) in parts.iter().enumerate() {
        let mut sides = Vec::new();
        for t in text.split('=') {
            let mut e = crate::parser::parse_with(t.trim(), &names).map_err(|e| e.to_string())?;
            for f in functions {
                e = dressed(&e, f, Some("x"), &plain(f));
            }
            sides.push(calc.settle(&crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.term(&e, &[("slot0".into(), v.clone())])).0?)?);
        }
        if sides.len() < 2 {
            return Err("範囲の違う積分の和の δJ/δu は、それだけの行か、等式の行で書いてください".into());
        }
        let said = match only {
            Some(_) => String::new(),
            None => format!("（{} で）", place(k)),
        };
        for p in sides.windows(2) {
            match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.decide(&crate::exact::term::sub(p[0].clone(), p[1].clone()))).0 {
                super::calc::Verdict::True => {}
                super::calc::Verdict::False(why) => return Ok(Some(answer(Answer { kind: format!("成り立たない（偽）{said}。{why}"), latex: String::new() }))),
                super::calc::Verdict::Unknown => open = true,
            }
        }
        first.push_str(&format!("{}{} で {}", if k == 0 { "" } else { "、" }, if only.is_some() { "この点".into() } else { place(k) }, shown(v)));
    }
    let _ = sheet;
    let kind = if open { "真か偽か、この方法では決められません".into() } else { format!("成り立つ（真）。どの区間でも等しい（左辺は {first}）") };
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// $\sum_k(-1)^k\frac{d^k}{dx^k}c_k$（$c_k$ は $h^{(k)}$ の係数）
fn euler(calc: &Calc, inside: &Term, var: &str, hidden: &str) -> Result<Term, String> {
    let mut out = Vec::new();
    for (k, mark) in calc.slots(inside, hidden) {
        let c = calc.partial(inside, &mark)?;
        let d = calc.diff_n(&c, var, k)?;
        out.push(if k % 2 == 0 { d } else { neg(d) });
    }
    Ok(mul(vec![add(out)]))
}

/// $J(u+\varepsilon h)$ を積分の中で $\varepsilon$ について微分した式（積分は、部分積分する前のまま）
fn variation(f: &Found, h: &str, sheet: &Sheet, calc: &Calc) -> Result<Term, String> {
    let (u, right) = functional(sheet, &f.name).ok_or("汎関数の形")?;
    let mut names = crate::expand::names();
    names.push(u.clone());
    let body = crate::parser::parse_with(&right, &names).map_err(|e| e.to_string())?;
    // u の所に u + εh
    let steps: Vec<(String, &str)> = std::iter::once((STEP.to_string(), h)).chain(f.more.iter().enumerate().map(|(j, h)| (format!("{STEP}{j}"), h.as_str()))).collect();
    let moved = |k: u8, x: Expr| {
        let one = |n: &str| Expr::Apply { name: n.into(), primes: k, args: vec![x.clone()] };
        // u + εh（2 階からは u + ε₁h₁ + ε₂h₂ + …）
        steps.iter().fold(one(&f.at), |sum, (e, h)| Expr::Bin(BinOp::Add, Box::new(sum), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Var(e.clone())), Box::new(one(h))))))
    };
    let body = dressed(&body, &u, None, &moved);
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || {
        calc.hold(true);
        let r = calc.term(&body, &[]);
        calc.hold(false);
        if f.more.is_empty() { limits::both(calc, &r?) } else { limits::slopes(calc, &r?, steps.iter().map(|s| s.0.as_str())) }
    }).0
}

/// 微分の値（積分は、部分積分する前のまま）
fn value(f: &Found, sheet: &Sheet, calc: &Calc) -> Result<Term, String> {
    let hidden = HIDDEN.to_string();
    let h = f.along.clone().unwrap_or_else(|| hidden.clone());
    let mut calc_h;
    let calc = if f.along.is_none() {
        // 向きの関数は、いつも文字のまま
        calc_h = calc.also(&hidden);
        &mut calc_h
    } else {
        calc
    };
    let first = variation(f, &h, sheet, calc)?;
    if f.along.is_some() {
        return Ok(first);
    }
    // δJ/δu = Σ (−1)^k d^k/dx^k (h^{(k)} の係数)
    let (inside, var) = calc.single_integral(&first, &hidden).ok_or("汎関数微分は、h が積分の中だけにある J で計算できます")?;
    let out = euler(calc, &inside, &var, &hidden)?;
    let x = match &f.point {
        Some(p) => formula::read(p, calc)?,
        None => Term::Sym("x".into()),
    };
    calc.put(&out, &var, &x)
}
