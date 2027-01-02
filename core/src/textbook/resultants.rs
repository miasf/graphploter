//! 多項式の終結式 $\operatorname{Res}(f,g)$ と判別式 $\operatorname{disc}(f)$ を、係数の文字のまま計算する。
//!
//! 係数の文字が残れば、答えは文字の式（$\operatorname{disc}(x^3+ax+b)=-4a^3-27b^2$）。文字に値があれば（スライダー・関数の引数）、
//! 計算した式を行の中に入れるので、値・グラフ・等式は今までの道が答える。文字の残る等式は、両辺を多項式にして比べる。
//!
//! - $\operatorname{Res}(f,g)$ はシルベスターの行列の行列式。$f$ の最高次の係数を $a$、根を $\alpha_i$ とすると $a^{\deg g}\prod_ig(\alpha_i)$
//! - $\operatorname{disc}(f)=(-1)^{n(n-1)/2}\operatorname{Res}(f,f')/a$。割り算を残さないように、行列の 1 列目を先に $a$ で割っておく
//! - 行列式は、割り算が整数だけの方法（ファデエフ・ルベリエ）で、文字の式のまま求める
//!
//! `latex.ts` は $\operatorname{Res}(f,g)$ を `@resultant(f;g)`、文字を書いた $\operatorname{Res}_x(f,g)$ を `@resultant(f;g;x)` で渡す
//! （点を書いた留数 $\operatorname{Res}(f,0)$ は、今までの `@res`）。$\operatorname{disc}(f)$ の $f$ が関数の名前だけなら、不連続点の集合（文書 28）

use super::{Read, Sheet};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, split};

const RESULTANT: &str = "@resultant(";
const DISCRIMINANTS: [&str; 2] = ["{disc}", "{Disc}"];
/// 主の文字の候補（前のものから）
const MAIN: [&str; 7] = ["x", "z", "t", "s", "w", "y", "X"];

const BIG: &str = "計算が大きすぎます（終結式の項が多すぎます）";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(RESULTANT) && !DISCRIMINANTS.iter().any(|d| line.contains(d)) {
        return Ok(None);
    }
    let Some((now, whole)) = opened(line, sheet, notes)? else { return Ok(None) };
    let lone = whole.is_some();
    Ok(Some(match settled(&now, whole, sheet) {
        Some(answer) => {
            // その記号だけの行なら、値は行の答えに出るので、注は何の判別式かだけ
            if let Some(n) = notes.last_mut().filter(|_| lone) {
                n.truncate(n.rfind("は ").unwrap_or(n.len()));
            }
            answer
        }
        None => now,
    }))
}

/// 記号を計算した式に替えた行と、行の全体が 1 つの記号なら、その答えの文
fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<(String, Option<String>)>, String> {
    let taken = |n: &str| crate::derivatives::taken(sheet, n);
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    let mut whole = None;
    while let Some((k, head)) = [RESULTANT, DISCRIMINANTS[0], DISCRIMINANTS[1]].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
        out.push_str(&rest[..k]);
        let lone = out.trim().is_empty();
        let tail = &rest[k + head.len()..];
        let discriminant = head != RESULTANT;
        let found = if discriminant {
            if taken(head.trim_matches(['{', '}'])) { None } else { discriminant_call(tail) }
        } else {
            let from = &rest[k + head.len() - 1..];
            matching(from).map(|e| (vec![from[1..e].to_string()], None, e))
        };
        let Some((args, letter, used)) = found else {
            out.push_str(head);
            rest = tail;
            continue;
        };
        let (value, letter) = if discriminant {
            // disc(f) の f が名前だけなら、不連続点の集合
            if head == "{disc}" && letter.is_none() && crate::views::set_of_sets::name_of(bare(&args[0])).is_some_and(|n| n.len() > 1 || function(&n, sheet).is_some()) {
                out.push_str(head);
                rest = tail;
                continue;
            }
            let f = polynomial(&args[0], sheet)?;
            let x = main_letter(&[&f], letter.as_deref())?;
            let d = discriminant_of(&f, &x)?;
            crate::views::singular::discriminant(line, &f.names, &x, &f.p, &d.p, false);
            (d, x)
        } else {
            let parts = split(&args[0], |c| c == ';');
            let (Some(f), Some(g)) = (parts.first(), parts.get(1)) else { return Err("終結式は Res(f, g) の形で、多項式を 2 つ書いてください".into()) };
            let (f, g) = (polynomial(f, sheet)?, polynomial(g, sheet)?);
            let x = main_letter(&[&f, &g], parts.get(2).copied())?;
            // Res_x(f, f_x) は、判別式の定義の式
            if let Some(d) = f.names.iter().position(|n| *n == x).filter(|k| crate::views::singular::partial(&f.p, *k) == g.over(&f.names) && together(&[&f, &g]) == f.names).and_then(|_| discriminant_of(&f, &x).ok()) {
                crate::views::singular::discriminant(line, &f.names, &x, &f.p, &d.p, true);
            }
            (resultant_of(&f, &g, &x)?, x)
        };
        hit = true;
        let shown = value.shown();
        let what = format!("{} の多項式としての{}", crate::expand::screen_name(&letter), if discriminant { "判別式" } else { "終結式" });
        out.push_str(&format!("({})", value.written()));
        rest = if discriminant { &tail[used..] } else { &rest[k + head.len() + used..] };
        notes.push(format!("{what}は {shown}"));
        if lone && rest.trim().is_empty() {
            whole = Some(shown);
        }
    }
    out.push_str(rest);
    Ok(hit.then_some((out, whole)))
}

/// `(式)`・`(式,x)`・`_(x)(式)` を、引数・主の文字・使った長さに
fn discriminant_call(tail: &str) -> Option<(Vec<String>, Option<String>, usize)> {
    let mut at = 0;
    let mut letter = None;
    if let Some(sub) = tail.strip_prefix('_') {
        if sub.starts_with('(') {
            let end = crate::views::set_of_sets::thin(sub)?;
            letter = Some(sub[1..end].trim().to_string());
            at = 1 + end + 1;
        } else {
            let c = sub.chars().next().filter(|c| c.is_alphabetic())?;
            letter = Some(c.to_string());
            at = 1 + c.len_utf8();
        }
    }
    at += tail[at..].len() - tail[at..].trim_start().len();
    let group = &tail[at..];
    let end = matching(group).filter(|_| group.starts_with('('))?;
    // disc(f, x) と、文字を引数に書く形
    let parts = split(&group[1..end], |c| c == ',');
    let inner = match parts.as_slice() {
        [f, x] if letter.is_none() && crate::views::set_of_sets::name_of(bare(x)).is_some() => {
            letter = Some(bare(x).trim().to_string());
            f.to_string()
        }
        _ => group[1..end].to_string(),
    };
    Some((vec![inner], letter, at + end + 1))
}

/// 1 変数の関数の行 $f(t)=\dots$ の、引数と右辺
pub(super) fn function(name: &str, sheet: &Sheet) -> Option<(String, String)> {
    sheet.lines.iter().find_map(|l| {
        let (head, right) = l.split_once('=')?;
        let (f, arg) = head.trim().split_once('(')?;
        let arg = arg.trim().strip_suffix(')')?.trim();
        let single = arg.chars().count() == 1 && arg.chars().all(char::is_alphabetic);
        (f.trim() == name && single && !right.contains(['∈', '⦃'])).then(|| (arg.to_string(), right.trim().to_string()))
    })
}

/// 係数が有理数の、文字の多項式
#[derive(Clone)]
struct Polynomial {
    names: Vec<String>,
    p: MPoly,
}

/// 2 変数以上の関数の名前だけの $f$・$f(x,s)$ と、偏微分 $f_x$・1 変数の関数の導関数 $f'$
fn slope(t: &str, sheet: &Sheet) -> Option<Polynomial> {
    let partial = |p: Polynomial, x: &str| -> Option<Polynomial> {
        let at = p.names.iter().position(|n| n == x)?;
        Some(Polynomial { p: crate::views::singular::partial(&p.p, at), names: p.names })
    };
    if let Some((head, tail)) = t.split_once('\'') {
        let name = head.trim();
        let (x, _) = function(name, sheet)?;
        let tail = tail.replace(' ', "");
        return if tail.is_empty() || tail == format!("({x})") { partial(polynomial(&format!("{name}({x})"), sheet).ok()?, &x) } else { None };
    }
    let lines = sheet.lines.iter().map(String::as_str);
    let (body, x) = crate::views::singular::named(t, lines)?;
    let p = Polynomial::of(&crate::parser::parse(&body).ok()?)?;
    match x {
        Some(x) => partial(p, &x),
        None => Some(p),
    }
}

/// 文から多項式を読む。$f$・$f(x)$ は、一覧の関数の右辺
fn polynomial(text: &str, sheet: &Sheet) -> Result<Polynomial, String> {
    let t = bare(text);
    if let Some(p) = slope(t, sheet) {
        return Ok(p);
    }
    let called = t.split_once('(').filter(|(_, r)| r.ends_with(')'));
    let (name, arg) = called.map_or((t, None), |(n, r)| (n.trim(), Some(r[..r.len() - 1].trim())));
    let refuse = || format!("{} は、多項式ではありません（終結式・判別式は、多項式のときだけ決まります）", t.replace("^(2)", "²").replace("^(3)", "³"));
    let source = match function(name, sheet) {
        Some((x, body)) => {
            let e = crate::parser::parse(&body).map_err(|_| refuse())?;
            match arg.filter(|a| *a != x) {
                Some(a) => {
                    let a = crate::parser::parse(a).map_err(|_| refuse())?;
                    e.substitute(&|v: &str| (v == x).then(|| a.clone()))
                }
                // 名前だけの f・g は、引数の文字を x にそろえる（f(x)=…・g(t)=… でも比べられるように）
                None if !e.uses_var("x") => e.substitute(&|v: &str| (v == x).then(|| Expr::Var("x".into()))),
                None => e,
            }
        }
        None => crate::parser::parse(t).map_err(|_| refuse())?,
    };
    Polynomial::of(&source).ok_or_else(refuse)
}

impl Polynomial {
    fn of(e: &Expr) -> Option<Polynomial> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.sort();
        names.dedup();
        let p = expanded(e, &names)?;
        Some(Polynomial { names, p })
    }

    /// 文字の並びを `names` にそろえる
    fn over(&self, names: &[String]) -> MPoly {
        let mut out = MPoly::zero(names.len());
        for (e, c) in &self.p.t {
            let key = names.iter().map(|n| self.names.iter().position(|m| m == n).map_or(0, |i| e[i])).collect::<crate::exact::terms::Exps>();
            out.t.insert(key, c.clone());
        }
        out
    }

    fn uses(&self, name: &str) -> bool {
        self.names.iter().position(|n| n == name).is_some_and(|i| self.p.deg_in(i) > 0)
    }

    /// 項を、次数の大きい順に
    fn terms(&self) -> Vec<(&crate::exact::terms::Exps, &Rat)> {
        let mut v: Vec<_> = self.p.t.iter().collect();
        let rank = |e: &crate::exact::terms::Exps| (e.iter().sum::<u32>(), e.iter().copied().max().unwrap_or(0), e.clone());
        v.sort_by_key(|x| std::cmp::Reverse(rank(x.0)));
        v
    }

    fn joined(&self, power: &dyn Fn(&str, u32) -> String, number: &dyn Fn(&Rat) -> String, times: &str, minus: &str) -> String {
        let mut out = String::new();
        for (e, c) in self.terms() {
            let negative = *c < Rat::ZERO;
            let size = if negative { -c.clone() } else { c.clone() };
            let letters: Vec<String> = e.iter().zip(&self.names).filter(|x| *x.0 > 0).map(|(k, n)| power(n, *k)).collect();
            out.push_str(match (out.is_empty(), negative) {
                (true, true) => minus,
                (true, false) => "",
                (false, true) if times.is_empty() => " − ",
                (false, false) if times.is_empty() => " + ",
                (false, true) => "-",
                (false, false) => "+",
            });
            let mut parts = letters;
            if parts.is_empty() || size != Rat::ONE {
                parts.insert(0, number(&size));
            }
            out.push_str(&parts.join(times));
        }
        if out.is_empty() { "0".into() } else { out }
    }

    /// 画面の文 $-4a^3-27b^2$
    fn shown(&self) -> String {
        let up = |k: u32| if k == 1 { String::new() } else { crate::rings::ring::raised(k as usize) };
        let number = |c: &Rat| if c.denominator().is_one() { c.to_string() } else { format!("({c})") };
        self.joined(&|n, k| format!("{}{}", crate::expand::screen_name(n), up(k)), &number, "", "−")
    }

    /// 計算エンジンの文
    fn written(&self) -> String {
        // a1 は a_1、alpha は 1 つの名前
        let name = |n: &str| {
            let digits = n.trim_start_matches(|c: char| !c.is_ascii_digit());
            let head = &n[..n.len() - digits.len()];
            let head = if head.chars().count() > 1 { format!("{{{head}}}") } else { head.into() };
            if digits.is_empty() { head } else { format!("{head}_{digits}") }
        };
        let number = |c: &Rat| if c.denominator().is_one() { c.to_string() } else { format!("(({})/({}))", c.numerator(), c.denominator()) };
        self.joined(&|n, k| if k == 1 { name(n) } else { format!("{}^({k})", name(n)) }, &number, "*", "-")
    }

    fn at(&self, values: &[(String, i64)]) -> Rat {
        self.p.t.iter().fold(Rat::ZERO, |s, (e, c)| {
            let term = e.iter().zip(&self.names).fold(c.clone(), |t, (k, n)| {
                let v = values.iter().find(|x| x.0 == *n).map_or(0, |x| x.1);
                (0..*k).fold(t, |t, _| t * Rat::from(v))
            });
            s + term
        })
    }
}

/// 式を展開する。多項式でなければ None
pub(crate) fn expanded(e: &Expr, names: &[String]) -> Option<MPoly> {
    let n = names.len();
    let sub = |e: &Expr| expanded(e, names);
    match e {
        Expr::Num(v) => Some(MPoly::constant(n, rat_of_literal(*v)?)),
        Expr::Var(v) => Some(MPoly::var(n, names.iter().position(|m| m == v)?)),
        Expr::Neg(a) => Some(sub(a)?.neg()),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => sub(a)?.add(&sub(b)?).ok(),
            BinOp::Sub => sub(a)?.sub(&sub(b)?).ok(),
            BinOp::Mul => sub(a)?.mul(&sub(b)?).ok(),
            BinOp::Div => {
                let c = sub(b)?.as_constant().filter(|c| !c.is_zero())?;
                Some(sub(a)?.scale(&(Rat::ONE / c)))
            }
            BinOp::Pow => {
                let k = as_int(&sub(b)?.as_constant()?).and_then(|k| u32::try_from(k).ok()).filter(|k| *k <= 4096)?;
                sub(a)?.pow(k).ok()
            }
        },
        _ => None,
    }
}

/// 主の文字。書いてあればそれ、無ければ x・z・t など、多項式の全部に入る文字のうち、次数のいちばん高いもの
fn main_letter(list: &[&Polynomial], written: Option<&str>) -> Result<String, String> {
    if let Some(w) = written {
        let w = w.trim();
        return if list.iter().any(|p| p.uses(w)) { Ok(w.into()) } else { Err(format!("{w} は、多項式に出てきません（Res の下・disc の下には、多項式の文字を書いてください）")) };
    }
    let mut both: Vec<&str> = MAIN.into_iter().filter(|x| list.iter().all(|p| p.uses(x))).collect();
    if both.is_empty() {
        both = MAIN.into_iter().filter(|x| list.iter().any(|p| p.uses(x))).collect();
    }
    // t³ + xt + y は t の多項式: 次数のいちばん高い文字（同じなら前のもの）
    let degree = |x: &str| list.iter().map(|p| p.names.iter().position(|n| n == x).map_or(0, |i| p.p.deg_in(i))).max().unwrap_or(0);
    if let Some(x) = both.iter().rev().max_by_key(|x| degree(x)) {
        return Ok(x.to_string());
    }
    // 文字が 1 つだけなら、それ
    let mut all: Vec<&String> = list.iter().flat_map(|p| p.names.iter().filter(|n| p.uses(n))).collect();
    all.sort();
    all.dedup();
    match all.as_slice() {
        [x] => Ok(x.to_string()),
        [] => Err("定数だけの式には、終結式・判別式がありません（多項式を書いてください）".into()),
        _ => Err("どの文字の多項式かが決まりません（Res の下・disc の下に、文字を書いてください）".into()),
    }
}

/// 主の文字の係数（高い次数から。ほかの文字の多項式）
fn coefficients(p: &MPoly, x: usize) -> Vec<MPoly> {
    let d = p.deg_in(x) as usize;
    let mut out = vec![MPoly::zero(p.n); d + 1];
    for (e, c) in &p.t {
        let mut key = e.clone();
        let k = std::mem::take(&mut key[x]) as usize;
        out[d - k].t.insert(key, c.clone());
    }
    out
}

/// 文字の並びをそろえる
fn together(list: &[&Polynomial]) -> Vec<String> {
    let mut names: Vec<String> = list.iter().flat_map(|p| p.names.clone()).collect();
    names.sort();
    names.dedup();
    names
}

/// シルベスターの行列。1 行目から f を g の次数だけ、続けて g を f の次数だけ、1 つずつずらして並べる
fn sylvester(f: &[MPoly], g: &[MPoly]) -> Vec<Vec<MPoly>> {
    let (m, n) = (f.len() - 1, g.len() - 1);
    let zero = MPoly::zero(f[0].n);
    let row = |v: &[MPoly], shift: usize| {
        let mut r = vec![zero.clone(); m + n];
        r[shift..shift + v.len()].clone_from_slice(v);
        r
    };
    (0..n).map(|k| row(f, k)).chain((0..m).map(|k| row(g, k))).collect()
}

/// 行列式（ファデエフ・ルベリエ: $M_k=AM_{k-1}+c_{k-1}I$、$c_k=-\frac1k\operatorname{tr}(AM_k)$）
pub(crate) fn determinant(a: &[Vec<MPoly>], vars: usize) -> Option<MPoly> {
    let n = a.len();
    if n == 0 {
        return Some(MPoly::one(vars));
    }
    let mut m = vec![vec![MPoly::zero(vars); n]; n];
    let mut c = MPoly::one(vars);
    for k in 1..=n {
        // m ← m + c·I、am ← a·m
        for (i, r) in m.iter_mut().enumerate() {
            r[i] = r[i].add(&c).ok()?;
        }
        let mut am = vec![vec![MPoly::zero(vars); n]; n];
        for i in 0..n {
            for (l, row) in m.iter().enumerate().filter(|(l, _)| !a[i][*l].is_zero()) {
                for j in (0..n).filter(|j| !row[*j].is_zero()) {
                    am[i][j] = am[i][j].add(&a[i][l].mul(&row[j]).ok()?).ok()?;
                }
            }
        }
        let trace = (0..n).try_fold(MPoly::zero(vars), |s, i| s.add(&am[i][i]).ok())?;
        c = trace.scale(&(-Rat::ONE / Rat::from(k as i64)));
        m = am;
    }
    Some(if n % 2 == 0 { c } else { c.neg() })
}

fn resultant_of(f: &Polynomial, g: &Polynomial, x: &str) -> Result<Polynomial, String> {
    if f.p.is_zero() || g.p.is_zero() {
        return Ok(Polynomial { names: Vec::new(), p: MPoly::zero(0) });
    }
    let names = together(&[f, g]);
    let at = names.iter().position(|n| n == x).ok_or(BIG)?;
    let (a, b) = (coefficients(&f.over(&names), at), coefficients(&g.over(&names), at));
    let p = determinant(&sylvester(&a, &b), names.len()).ok_or(BIG)?;
    Ok(Polynomial { names, p })
}

fn discriminant_of(f: &Polynomial, x: &str) -> Result<Polynomial, String> {
    let names = together(&[f]);
    let at = names.iter().position(|n| n == x).ok_or(BIG)?;
    let a = coefficients(&f.over(&names), at);
    let n = a.len() - 1;
    if n == 0 {
        return Err("定数だけの式には、判別式がありません（1 次以上の多項式を書いてください）".into());
    }
    let slope: Vec<MPoly> = a[..n].iter().enumerate().map(|(k, c)| c.scale(&Rat::from((n - k) as i64))).collect();
    let mut s = sylvester(&a, &slope);
    // 1 列目は a と n·a だけなので、a で割って 1 と n
    if let Some(r) = s.first_mut().filter(|_| n > 1) {
        r[0] = MPoly::one(names.len());
    }
    if let Some(r) = s.get_mut(n - 1) {
        r[0] = MPoly::constant(names.len(), Rat::from(n as i64));
    }
    let d = if n == 1 { MPoly::one(names.len()) } else { determinant(&s, names.len()).ok_or(BIG)? };
    Ok(Polynomial { names, p: if n * (n - 1) / 2 % 2 == 0 { d } else { d.neg() } })
}

/// 多項式 `e`（文字は `names`）を `names[x]` の式と見た、判別式と最高次の係数。2 次以上の、有理数の係数の多項式だけ
pub(crate) fn family(e: &Expr, names: &[String], x: usize) -> Option<(MPoly, MPoly)> {
    let f = Polynomial { names: names.to_vec(), p: expanded(e, names)? };
    if f.p.deg_in(x) < 2 {
        return None;
    }
    let disc = discriminant_of(&f, &names[x]).ok()?;
    Some((disc.over(names), coefficients(&f.p, x).swap_remove(0)))
}

/// 多項式の画面の文
pub(crate) fn text(p: &MPoly, names: &[String]) -> String {
    Polynomial { names: names.to_vec(), p: p.clone() }.shown()
}

/// 値の決まっていない文字が残る行の答え（目印の行）。文字が全部決まっているか、グラフ・定義の行なら None
fn settled(now: &str, whole: Option<String>, sheet: &Sheet) -> Option<String> {
    let known = |n: &String| sheet.params.contains_key(n) || crate::equation::coord_index(n).is_some() || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| a.trim().replace('_', "") == *n));
    if crate::parser::definition_head(now).is_some() {
        return None;
    }
    let sides: Vec<&str> = split(now, |c| c == '=');
    let read: Vec<Polynomial> = sides.iter().map(|t| Polynomial::of(&crate::parser::parse(t).ok()?)).collect::<Option<_>>()?;
    let names = together(&read.iter().collect::<Vec<_>>());
    let free: Vec<String> = names.iter().filter(|n| read.iter().any(|p| p.uses(n))).cloned().collect();
    if free.is_empty() {
        return None;
    }
    // 展開して同じになる式は、文字が座標でも恒等式（グラフではない）
    let same = || matches!(read.as_slice(), [a, b] if a.over(&names).sub(&b.over(&names)).is_ok_and(|d| d.is_zero()));
    if free.iter().any(known) && !(crate::views::set_of_sets::name_of(sides[0]).is_none() && same()) {
        return None;
    }
    match read.as_slice() {
        [p] => Some(crate::rings::say(now, whole.unwrap_or_else(|| p.shown()), Vec::new())),
        [a, b] => {
            // D = disc(…) は、名前を付ける行
            if crate::views::set_of_sets::name_of(sides[0]).is_some() {
                return None;
            }
            let gap = Polynomial { p: a.over(&names).sub(&b.over(&names)).ok()?, names };
            if gap.p.is_zero() {
                return Some(crate::rings::say(now, "成り立つ（真）".into(), vec![format!("展開すると、両辺とも {}", a.shown())]));
            }
            let at = example(&gap, &free)?;
            let told: Vec<String> = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), v.to_string().replace('-', "−"))).collect();
            let text = |p: &Polynomial| p.at(&at).to_string().replace('-', "−");
            // disc(x³ + ax + b) = 0 は、文字についての条件
            if read.iter().any(|p| p.p.as_constant().is_some()) {
                let left = if a.p.as_constant().is_some() { b } else { a };
                return Some(crate::rings::say(now, format!("いつでも成り立つ式ではありません（{} のとき、左 {}、右 {}）", told.join("、"), text(a), text(b)), vec![format!("展開すると {}", left.shown())]));
            }
            let mut why = vec![format!("反例: {} のとき、左 {}、右 {}", told.join("、"), text(a), text(b))];
            why.push(format!("左辺は {}、右辺は {}", a.shown(), b.shown()));
            Some(crate::rings::say(now, "成り立たない（偽）".into(), why))
        }
        _ => None,
    }
}

/// 0 でない多項式が 0 にならない、小さい整数の組。次数より多い個数の値を試すので、必ずある
fn example(p: &Polynomial, free: &[String]) -> Option<Vec<(String, i64)>> {
    let mut at: Vec<(String, i64)> = Vec::new();
    // 文字を 1 つずつ数に決め、残りの式が 0 にならない値を選ぶ
    let mut now = p.clone();
    for n in free {
        let i = now.names.iter().position(|m| m == n)?;
        let most = i64::from(now.p.deg_in(i)) + 1;
        let (v, next) = (0..=most).map(|k| if k % 2 == 1 { (k + 1) / 2 } else { -k / 2 }).chain(1..=most).find_map(|v| {
            let mut t = MPoly::zero(now.p.n);
            for (e, c) in &now.p.t {
                let mut key = e.clone();
                let k = std::mem::take(&mut key[i]);
                let c = (0..k).fold(c.clone(), |c, _| c * Rat::from(v));
                let mut one = MPoly::zero(now.p.n);
                one.t.insert(key, c);
                t = t.add(&one).ok()?;
            }
            t.t.retain(|_, c| !c.is_zero());
            (!t.is_zero()).then_some((v, t))
        })?;
        at.push((n.clone(), v));
        now.p = next;
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str) -> Polynomial {
        Polynomial::of(&crate::parser::parse(t).unwrap()).unwrap()
    }

    fn disc(t: &str, x: &str) -> String {
        discriminant_of(&p(t), x).unwrap_or_else(|e| panic!("{t}: {e}")).written()
    }

    fn res(f: &str, g: &str) -> String {
        resultant_of(&p(f), &p(g), "x").unwrap_or_else(|e| panic!("{f}, {g}: {e}")).written()
    }

    #[test]
    fn discriminants() {
        assert_eq!(disc("a*x^2+b*x+c", "x"), "b^(2)-4*a*c");
        assert_eq!(disc("x^3+a*x+b", "x"), "-4*a^(3)-27*b^(2)");
        // (x−1)(x−2)(x−3): 差の積 (1·2·1)² = 4、重根は 0、1 次は 1
        assert_eq!(disc("(x-1)*(x-2)*(x-3)", "x"), "4");
        assert_eq!(disc("(x-1)^2*(x+5)", "x"), "0");
        assert_eq!(disc("3*x+a", "x"), "1");
        // xⁿ + a の判別式は (−1)^{n(n−1)/2} nⁿ aⁿ⁻¹
        assert_eq!(disc("x^4+a", "x"), "256*a^(3)");
        assert_eq!(disc("x^5+a", "x"), "3125*a^(4)");
        // 最高次の係数が文字: 2x² + 3x − 1 は 9 + 8
        assert_eq!(disc("2*x^2+3*x-1", "x"), "17");
    }

    #[test]
    fn resultants() {
        assert_eq!(res("x^2-2", "x-a"), "a^(2)-2");
        assert_eq!(res("x-a", "x-b"), "a-b");
        assert_eq!(res("x-b", "x-a"), "-a+b");
        // Res(f, g) = (−1)^{mn} Res(g, f)
        assert_eq!(res("x^3-2", "x-1"), "1");
        assert_eq!(res("x-1", "x^3-2"), "-1");
        assert_eq!(res("x^2+1", "x^2-1"), "4");
        // 同じ根があれば 0
        assert_eq!(res("x^2-1", "x^3-1"), "0");
        // 2x − 1 の根は 1/2: 2²·(1/4 + 1) = 5
        assert_eq!(res("2*x-1", "x^2+1"), "5");
    }
}
