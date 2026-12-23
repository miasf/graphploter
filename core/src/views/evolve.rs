//! 時間発展（文書 25 の 2.4・FV3 1 次元・FV15 2 次元）: 式と条件を 1 行に並べた `u_t = u_xx, u(x,0) = e^(-x^2)`。
//! 行の文を読む所は 1 次元・2 次元で同じ。平面の上の式（$u_y$・$u(x,y,0)$ など。[`Raw::planar`]）を解いて描くのは [`plane`]、ここの後ろの半分は 1 次元。
//!
//! 流れ: [`read`] が行の文を式と条件に分ける（微分の 3 通りの書き方を `u_(xx)` の形にそろえる）→ [`Builder`] が右辺を、
//! 陰的に解く項・保存の形 $(G)_x$・残りに分けて [`Problem`] にする → [`solve`] が点の数 n と 2n の 2 回解く（`core/fieldnum/src/pde1.rs`）→ [`draw`]
//!
//! - 届く文: `u_(t)=u_(xx),u(x,0)=e^(-x^2)`・`@diff(t) u = @diff(x,2) u`・`u_(tt)=u_(xx)`・`i {psi}_(t)=…`・`@falling(F(u),x)`（$(F(u))_x$）
//! - [`claim`] と [`row`] は全部の行で呼ばれる。`_(t`・`@diff(t`・`∂t` のどれも無い行は、文字の並びを見ただけで返す。
//!   `u_t = 1`・`u_n = 2u_(n-1)` は数列のまま（右に空間の微分があるか、`u(…,0) = …` の条件があるときだけ受ける）。
//!   条件が無く、名前が利用者の関数なら、今までどおりその関数の微分の等式
//! - 計算する範囲は、行の中の条件 → ⚙ → 表示範囲（`Scene::keep` で覚えさせる）の順。画面を拡大しても解は変わらない
//! - 段（跳び）の速さは保存の形でないと違うので、$uu_x$ のように多項式で決まるものは保存の形に直し、直せないものは知らせる
//! - テストは `core/tests/view_evolve.rs`

use std::rc::Rc;

use fieldnum::pde1::{pade, Cx, End, Flux, Fun, Grid, Lin, Model, Num, Outcome, Solver, Spec, State};
use num_complex::Complex64;

use super::{split_args, split_outside, Claim, Known, Row, Shaped, Use};
use crate::diff::{self, diff};
use crate::eval::Program;
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Constant, Expr};
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, Cells, Follow, Frames, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, P3};

mod plane;

/// 渡すコマの数（初めの形を除く）
const FRAMES: usize = 240;

// ---------------------------------------------------------------------------
// 行の文を読む
// ---------------------------------------------------------------------------

/// 行を読んだもの（式はまだ文のまま）
#[derive(Debug, Clone, Default)]
struct Raw {
    /// 未知の関数の名前（`u`・`psi`）
    names: Vec<String>,
    /// 時間の式（左と右）
    equations: Vec<(String, String)>,
    conditions: Vec<Condition>,
}

/// 条件 1 つ
#[derive(Debug, Clone, PartialEq)]
enum Condition {
    /// $u(x, 0) = \dots$・$u_t(x, 0) = \dots$（名前, 時間の微分の回数, 時刻, 右辺）
    Start(String, usize, String, String),
    /// $u(0, t) = \dots$・$u_x(0, t) = \dots$（名前, 傾きか, 場所, 右辺）
    End(String, bool, String, String),
    /// $u(a, t) = u(b, t)$（場所 2 つ）
    Periodic(String, String),
    /// 平面の上の $u(x, y, 0) = \dots$・$u_t(x, y, 0) = \dots$（名前, 時間の微分の回数, 時刻, 右辺）
    PlaneStart(String, usize, String, String),
    /// 平面の上の $u(0, y, t) = \dots$・$u_y(x, 0, t) = \dots$（名前, 0: 左右の端・1: 上下の端, 傾きか, 場所, 右辺）
    PlaneEnd(String, usize, bool, String, String),
    /// 平面の上の $u(a, y, t) = u(b, y, t)$（0: 左右・1: 上下, 場所 2 つ）
    PlanePeriodic(usize, String, String),
    /// $0 \le t \le 5$・$x \in [0, 1]$（文字, 下端, 上端）
    Range(char, Option<String>, Option<String>),
    /// 読めない条件
    Unknown(String),
}

/// 時間の微分がありそうな行か（文字の並びだけを見る）
fn hinted(line: &str) -> bool {
    line.contains('=') && ["_(t", "_(xt", "_(xxt", "@diff(t", "∂t"].iter().any(|k| line.contains(k))
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// `(` の位置に合う閉じ括弧の位置
fn closing(c: &[char], open: usize) -> Option<usize> {
    super::matching(c, open)
}

fn spaces(c: &[char], mut k: usize) -> usize {
    while c.get(k) == Some(&' ') {
        k += 1;
    }
    k
}

fn begins(c: &[char], k: usize, word: &str) -> bool {
    word.chars().enumerate().all(|(i, w)| c.get(k + i) == Some(&w))
}

fn text(c: &[char]) -> String {
    c.iter().collect()
}

/// `x`・`yy`・`t` のような、同じ変数だけの並び（変数, 回数）
fn same_letters(s: &str) -> Option<(char, usize)> {
    let s = s.trim();
    let first = s.chars().next().filter(|c| matches!(c, 'x' | 'y' | 't'))?;
    s.chars().all(|c| c == first).then(|| (first, s.chars().count()))
}

/// 微分の書き方をそろえる（名前によらないもの）: $(F)_x$ の `@falling(F,x)` と、分数のまま届く `((∂(F))/(∂x))` を `(@diff(x,1) ((F)))` に、
/// `@diff(xx)`・`@diff(x) ^(2)` を `@diff(x,2)` に
fn tidy(line: &str) -> String {
    let c = chars(line);
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if begins(&c, k, "@falling(") {
            if let Some(end) = closing(&c, k + 8) {
                let args = split_args(&text(&c[k + 9..end])).unwrap_or_default();
                if let [f, by] = args.as_slice() {
                    if let Some((v, n)) = same_letters(&by.text) {
                        out.push_str(&format!("(@diff({v},{n}) (({})))", tidy(&f.text)));
                        k = end + 1;
                        continue;
                    }
                    // (F)_xy
                    if matches!(by.text.trim(), "xy" | "yx") {
                        out.push_str(&format!("(@diff(x,1) ((@diff(y,1) (({})))))", tidy(&f.text)));
                        k = end + 1;
                        continue;
                    }
                }
            }
        }
        if begins(&c, k, "((∂") {
            if let Some((new, end)) = fraction(&c, k) {
                out.push_str(&new);
                k = end;
                continue;
            }
        }
        if begins(&c, k, "@diff(") {
            if let Some(end) = closing(&c, k + 5) {
                let args = split_args(&text(&c[k + 6..end])).unwrap_or_default();
                let found = match args.as_slice() {
                    [v] => same_letters(&v.text),
                    [v, n] => same_letters(&v.text).zip(n.text.parse::<usize>().ok()).map(|((v, m), n)| (v, n * m)),
                    _ => None,
                };
                if let Some((v, mut n)) = found {
                    let mut at = end + 1;
                    let p = spaces(&c, at);
                    if begins(&c, p, "^(") {
                        if let Some((e, m)) = closing(&c, p + 1).and_then(|e| text(&c[p + 2..e]).trim().parse::<usize>().ok().map(|m| (e, m))) {
                            n *= m;
                            at = e + 1;
                        }
                    }
                    out.push_str(&format!("@diff({v},{n}) "));
                    k = spaces(&c, at);
                    continue;
                }
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

/// 分数のまま届く微分 `((∂^(2)u(x,t))/(∂x^(2)))`（書き直した文と、終わりの次の位置）
fn fraction(c: &[char], k: usize) -> Option<(String, usize)> {
    let end = closing(c, k)?;
    let top_end = closing(c, k + 1)?;
    let order = |from: usize| -> Option<(usize, usize)> {
        if begins(c, from, "^(") {
            let e = closing(c, from + 1)?;
            Some((text(&c[from + 2..e]).trim().parse().ok()?, e + 1))
        } else {
            Some((1, from))
        }
    };
    let (n, body) = order(k + 3)?;
    if !begins(c, top_end + 1, "/(∂") {
        return None;
    }
    let v = *c.get(top_end + 4).filter(|v| matches!(v, 'x' | 'y' | 't'))?;
    let (m, last) = order(top_end + 5)?;
    (n == m && last + 1 == end).then(|| (format!("(@diff({v},{n}) (({})))", text(&c[body..top_end])), end + 1))
}

/// 位置 k から始まる名前（`u`・`{psi}`・`psi`）: 名前と、終わりの次の位置
fn name_at(c: &[char], k: usize) -> Option<(String, usize)> {
    if c.get(k) == Some(&'{') {
        let end = (k + 1..c.len()).find(|&e| !c[e].is_ascii_alphanumeric())?;
        return (c[end] == '}' && end > k + 1).then(|| (text(&c[k + 1..end]), end + 1));
    }
    let end = (k..c.len()).find(|&e| !c[e].is_ascii_alphabetic()).unwrap_or(c.len());
    let word = text(&c[k..end]);
    if ["theta", "phi", "rho", "sigma", "tau", "mu", "nu", "psi"].contains(&word.as_str()) {
        return Some((word, end));
    }
    (end > k).then(|| (c[k].to_string(), k + 1))
}

/// 時間の微分が付いた名前を集める（`u_(t)`・`{psi}_(tt)`・`@diff(t,1) u`・`(@diff(t,1) ((u(x,t))))`。[`tidy`] の後）
fn unknowns(line: &str) -> Vec<String> {
    let c = chars(line);
    let mut out: Vec<String> = Vec::new();
    let mut note = |n: String| {
        // 座標と定数は、未知の関数にならない
        if !out.contains(&n) && !matches!(n.as_str(), "x" | "t" | "e" | "i") {
            out.push(n);
        }
    };
    for k in 0..c.len() {
        if begins(&c, k, "@diff(t,") {
            let Some(end) = closing(&c, k + 5) else { continue };
            let mut p = spaces(&c, end + 1);
            // ∂/∂t (∂u/∂x) も
            while begins(&c, p, "@diff(") {
                p = closing(&c, p + 5).map_or(c.len(), |e| spaces(&c, e + 1));
            }
            let wrapped = c.get(p) == Some(&'(');
            while c.get(p) == Some(&'(') {
                p = spaces(&c, p + 1);
            }
            // 名前 1 つの微分だけ。∂/∂t (e^(−t) sin x) = … のような、式の微分の等式は今までの道
            let Some((n, e)) = name_at(&c, p) else { continue };
            let after = spaces(&c, skip_args(&c, e));
            let word: String = c[p..].iter().take_while(|v| v.is_ascii_alphabetic()).collect();
            let alone = if wrapped { c.get(after) == Some(&')') } else { e < skip_args(&c, e) || symbol_ends(&c, e) };
            if alone && (n.len() > 1 || word.len() == 1 || !is_word(&word)) {
                note(n);
            }
        } else if begins(&c, k, "_(") && k > 0 {
            let Some(end) = closing(&c, k + 1) else { continue };
            let by = &c[k + 2..end];
            if !by.contains(&'t') || !by.iter().all(|v| matches!(v, 't' | 'x' | 'y')) {
                continue;
            }
            // 関数の列 F_(t)(x) は違う（u_(t)(x,t)・u_(t)(x,0)・u_(t)(x,y,0) の 2 つか 3 つの引数だけ）
            let p = spaces(&c, end + 1);
            if c.get(p) == Some(&'(') && p == end + 1 && closing(&c, p).and_then(|e| split_args(&text(&c[p + 1..e]))).is_none_or(|a| !(2..=3).contains(&a.len())) {
                continue;
            }
            if c[k - 1] == '}' {
                if let Some(s) = (0..k).rev().find(|&s| c[s] == '{') {
                    note(text(&c[s + 1..k - 1]));
                }
            } else if c[k - 1].is_ascii_alphabetic() {
                note(c[k - 1].to_string());
            }
        }
    }
    out
}

/// 位置 k の `(x,t)`・`(x,y,t)` を読み飛ばした位置（無ければ k）
fn skip_args(c: &[char], k: usize) -> usize {
    let p = spaces(c, k);
    if c.get(p) == Some(&'(') {
        if let Some(e) = closing(c, p) {
            let inner: String = c[p + 1..e].iter().filter(|v| **v != ' ').collect();
            if matches!(inner.as_str(), "x,t" | "x,y,t") {
                return e + 1;
            }
        }
    }
    k
}

/// 微分の記号 ∂u/∂x の後ろで切れているか（`u^(2)`・`uu_(x)`・`u(1-u)` のように式が続けば、その式の微分）
fn symbol_ends(c: &[char], k: usize) -> bool {
    c.get(k).is_none_or(|v| matches!(v, ' ' | ')' | '+' | '-' | '*' | '/' | '=' | ',' | '·'))
}

/// 未知の関数の書き方をそろえる: `@diff(x,2) u ` → `u_(xx)`、`u(x,t)` → `u`、裸の `psi` → `{psi}`（`psi(…)` はディガンマ関数と読まれるため）
fn named(line: &str, names: &[String]) -> String {
    let c = chars(line);
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if begins(&c, k, "@diff(") {
            let end = closing(&c, k + 5).unwrap_or(c.len() - 1);
            let p = spaces(&c, end + 1);
            let args = split_args(&text(&c[k + 6..end])).unwrap_or_default();
            if let (Some((n, e)), [v, m]) = (name_at(&c, p), args.as_slice()) {
                let after = skip_args(&c, e);
                if names.contains(&n) && symbol_ends(&c, after) {
                    out.push_str(&braced(&n));
                    if let Ok(m) = m.text.parse::<usize>() {
                        out.push_str(&format!("_({})", v.text.repeat(m)));
                    }
                    k = after;
                    continue;
                }
            }
            out.extend(&c[k..=end.min(c.len() - 1)]);
            k = end + 1;
            continue;
        }
        let inside_word = k > 0 && (c[k - 1].is_ascii_alphabetic() || matches!(c[k - 1], '@' | '{'));
        if let Some((n, e)) = name_at(&c, k).filter(|(n, _)| names.contains(n) && (n.len() == 1 || !inside_word)) {
            // 関数の名前の中の 1 文字（`sqrt` の t など）は、未知の関数でない
            let word_from = (0..k).rev().find(|&s| !c[s].is_ascii_alphabetic()).map_or(0, |s| s + 1);
            let word_to = (k..c.len()).find(|&s| !c[s].is_ascii_alphabetic()).unwrap_or(c.len());
            let word = text(&c[word_from..word_to]);
            let command = word_from > 0 && matches!(c[word_from - 1], '@' | '{');
            if n.len() > 1 || (!command && !is_word(&word)) {
                out.push_str(&braced(&n));
                k = e;
                if begins(&c, k, "_(") {
                    let end = closing(&c, k + 1).unwrap_or(c.len() - 1);
                    out.extend(&c[k..=end]);
                    k = end + 1;
                }
                k = skip_args(&c, k);
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

/// 波括弧の付いた名前（`{psi}`。1 文字はそのまま）
fn braced(n: &str) -> String {
    if n.len() > 1 { format!("{{{n}}}") } else { n.into() }
}

/// 2 文字以上の並びが、1 つの語（関数・定数の名前）として読まれるか
fn is_word(word: &str) -> bool {
    word.chars().count() > 1 && crate::parser::tokenize(word).is_ok_and(|t| t.iter().filter(|t| t.tok != crate::parser::Tok::Eof).count() == 1)
}

/// `u(0,t)`・`{psi}_(x)(0,t)` の形: 名前・微分の文字・2 つの引数
fn place(s: &str) -> Option<(String, String, [String; 2])> {
    let (name, by, args) = placed(s)?;
    Some((name, by, args.try_into().ok()?))
}

/// `u(0,t)`・`u(x,0,t)` の形: 名前・微分の文字・2 つか 3 つの引数
fn placed(s: &str) -> Option<(String, String, Vec<String>)> {
    let c = chars(s.trim());
    let (name, mut k) = name_at(&c, 0)?;
    let mut by = String::new();
    if begins(&c, k, "_(") {
        let e = closing(&c, k + 1)?;
        by = text(&c[k + 2..e]);
        k = e + 1;
    }
    k = spaces(&c, k);
    let e = closing(&c, k).filter(|_| c.get(k) == Some(&'('))?;
    if e + 1 != c.len() {
        return None;
    }
    let args = split_args(&text(&c[k + 1..e]))?;
    (2..=3).contains(&args.len()).then(|| (name, by, args.into_iter().map(|a| a.text).collect()))
}

/// `0<=t<=5`・`t<=5`・`x∈[0,1]`
fn range(s: &str) -> Option<Condition> {
    if let Some((v, r)) = s.split_once('∈') {
        let v = v.trim().chars().next().filter(|c| matches!(c, 'x' | 'y' | 't') && v.trim().len() == 1)?;
        let inner = r.trim().strip_prefix(['[', '('])?.strip_suffix([']', ')'])?;
        return match split_args(inner)?.as_slice() {
            [a, b] => Some(Condition::Range(v, Some(a.text.clone()), Some(b.text.clone()))),
            _ => None,
        };
    }
    let flat = s.replace("<=", "<").replace(">=", ">").replace('≤', "<").replace('≥', ">");
    let (sign, up) = if flat.contains('<') { ('<', true) } else { ('>', false) };
    let mut parts: Vec<String> = split_outside(&flat, sign)?.into_iter().map(|a| a.text).collect();
    if parts.iter().any(|p| p.contains(['<', '>', '='])) {
        return None;
    }
    if !up {
        parts.reverse();
    }
    let is = |p: &String| matches!(p.as_str(), "x" | "y" | "t");
    match parts.as_slice() {
        [a, v, b] if is(v) => Some(Condition::Range(v.chars().next()?, Some(a.clone()), Some(b.clone()))),
        [v, b] if is(v) => Some(Condition::Range(v.chars().next()?, None, Some(b.clone()))),
        [a, v] if is(v) => Some(Condition::Range(v.chars().next()?, Some(a.clone()), None)),
        _ => None,
    }
}

fn condition(s: &str, names: &[String]) -> Condition {
    let unknown = || Condition::Unknown(s.trim().to_string());
    if s.contains(['<', '>', '∈', '≤', '≥']) && !s.split('=').next().is_some_and(|l| placed(l).is_some()) {
        return range(s).unwrap_or_else(unknown);
    }
    let Some(at) = s.find('=') else { return unknown() };
    let (l, r) = (&s[..at], s[at + 1..].trim());
    if let Some((name, by, args)) = placed(l).filter(|p| p.2.len() == 3) {
        return plane_condition(&name, &by, &args, r, names).unwrap_or_else(unknown);
    }
    let Some((name, by, [a, b])) = place(l) else { return unknown() };
    // 式の無い名前の条件（v の式を忘れた行）は、後で「v の式がありません」と言うために残す
    if a == "x" && b != "t" {
        return match by.as_str() {
            "" => Condition::Start(name, 0, b, r.into()),
            "t" => Condition::Start(name, 1, b, r.into()),
            _ => unknown(),
        };
    }
    if b != "t" || !names.contains(&name) {
        return unknown();
    }
    if let Some((n2, by2, [a2, b2])) = place(r) {
        if n2 == name && by2 == by && b2 == "t" {
            return Condition::Periodic(a, a2);
        }
    }
    match by.as_str() {
        "" => Condition::End(name, false, a, r.into()),
        "x" => Condition::End(name, true, a, r.into()),
        _ => unknown(),
    }
}

/// 平面の上の条件 `u(x,y,0) = r`・`u(0,y,t) = r`・`u_(y)(x,1,t) = r`・`u(-1,y,t) = u(1,y,t)`
fn plane_condition(name: &str, by: &str, args: &[String], r: &str, names: &[String]) -> Option<Condition> {
    let [x, y, t] = args else { return None };
    if x == "x" && y == "y" && t != "t" {
        return match by {
            "" => Some(Condition::PlaneStart(name.into(), 0, t.clone(), r.into())),
            "t" => Some(Condition::PlaneStart(name.into(), 1, t.clone(), r.into())),
            _ => None,
        };
    }
    let dir = usize::from(x == "x");
    let at = [x, y][dir];
    if t != "t" || !names.iter().any(|n| n == name) || [y, x][dir] != ["y", "x"][dir] || matches!(at.as_str(), "x" | "y") {
        return None;
    }
    if let Some((n2, by2, other)) = placed(r).filter(|p| p.2.len() == 3) {
        if n2 == name && by2 == by && other[2] == "t" && other[1 - dir] == args[1 - dir] {
            return Some(Condition::PlanePeriodic(dir, at.clone(), other[dir].clone()));
        }
    }
    let slope = match by {
        "" => false,
        "x" | "y" if by == ["x", "y"][dir] => true,
        _ => return None,
    };
    Some(Condition::PlaneEnd(name.into(), dir, slope, at.clone(), r.into()))
}

/// 時間の式の行として読む。時間の微分の付いた式が無ければ `None`
fn read(line: &str) -> Option<Raw> {
    if !hinted(line) {
        return None;
    }
    let line = tidy(line);
    let names = unknowns(&line);
    if names.is_empty() {
        return None;
    }
    let mut raw = Raw { names, ..Default::default() };
    for seg in split_args(&named(&line, &raw.names))? {
        let sides = split_outside(&seg.text, '=')?;
        let timed = !unknowns(&seg.text).is_empty();
        match sides.as_slice() {
            [l, r] if timed && placed(&l.text).is_none() => raw.equations.push((l.text.clone(), r.text.clone())),
            // (x, y) ∈ [0, 1] × [0, 2]
            [one] if one.text.replace(' ', "").starts_with("(x,y)∈") && one.text.matches('×').count() == 1 => {
                let sides = one.text.split_once('∈').and_then(|s| s.1.split_once('×')).unwrap_or_default();
                raw.conditions.extend([("x", sides.0), ("y", sides.1)].map(|(v, r)| condition(&format!("{v}∈{}", r.trim()), &raw.names)));
            }
            _ => raw.conditions.push(condition(&seg.text, &raw.names)),
        }
    }
    // 条件 u_t(x,0) = … だけに出た名前は、式の未知の関数でない
    let timed: Vec<String> = raw.equations.iter().flat_map(|(l, r)| unknowns(&format!("{l}={r}"))).collect();
    raw.names.retain(|n| timed.contains(n));
    (!raw.equations.is_empty()).then_some(raw)
}

impl Raw {
    fn started(&self) -> bool {
        self.conditions.iter().any(|c| matches!(c, Condition::Start(n, ..) | Condition::PlaneStart(n, ..) if self.names.contains(n)))
    }

    /// 平面の上の式か: $y$ での微分か、$u(x, y, 0)$・$u(0, y, t)$・$0 \le y \le 1$ の条件がある。
    /// $\Delta u$ だけでは決まらないので、1 次元の条件 $u(x, 0) = \dots$ があれば 1 次元、無ければ平面と読む
    fn planar(&self) -> bool {
        let on_plane = |c: &Condition| matches!(c, Condition::PlaneStart(..) | Condition::PlaneEnd(..) | Condition::PlanePeriodic(..) | Condition::Range('y', ..));
        let on_line = |c: &Condition| matches!(c, Condition::Start(..) | Condition::End(..) | Condition::Periodic(..));
        let by_y = |s: &String| {
            s.contains("@diff(y") || self.names.iter().any(|n| s.split(&format!("{}_(", braced(n))).skip(1).any(|p| p.split(')').next().is_some_and(|i| i.contains('y'))))
        };
        let both = |s: &String| ["@lap", "@div", "@grad"].iter().any(|k| s.contains(k));
        let any = |f: &dyn Fn(&String) -> bool| self.equations.iter().any(|(l, r)| f(l) || f(r));
        self.conditions.iter().any(on_plane) || any(&by_y) || any(&both) && !self.conditions.iter().any(on_line)
    }

    /// 右辺に、未知の関数の空間の微分があるか
    fn spatial(&self) -> bool {
        self.equations.iter().any(|(l, r)| {
            [l, r].iter().any(|s| {
                let has = |n: &String| ["x", "y"].iter().any(|v| s.contains(&format!("{}_({v}", braced(n))));
                self.names.iter().any(has) || ["@lap", "@diff(x", "@diff(y", "@div", "@grad"].iter().any(|k| s.contains(k))
            })
        })
    }
}

/// 時間発展の行 `u_t = …` を引き受けるか（数列・数の定義として読ませない）。初めの条件 `u(x,0) = …` のある行だけ
/// （無い行は、利用者の関数の微分の等式かもしれないので、[`row`] が定義を見て決める）
pub fn claim(line: &str, _: &Known) -> Option<Claim> {
    let raw = read(line).filter(Raw::started)?;
    let names: Vec<&str> = raw.names.iter().map(String::as_str).collect();
    let mut c = Claim::new("時間発展", line, &names);
    // u, v は面の媒介変数でもあるので、ほかの行の u(1 + v) は今までどおりの掛け算
    c.callable = !raw.names.iter().any(|n| crate::equation::is_param_var(n));
    c.value = Some(value);
    Some(c)
}

/// ほかの行の中の名前: 文字だけなら今までどおり（面の媒介変数 u など）。u(x, t) の値はまだ使えない
fn value(x: &mut Expander, _: &Claim, of: &Use) -> Result<Option<Val>, String> {
    match of.args {
        [] => Ok(None),
        [a] => x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(of.name.into())), Box::new(a.clone()))).map(Some),
        _ => Err(format!("時間発展の解 {}(x, t) の値は、ほかの行ではまだ使えません", pretty(of.name))),
    }
}

/// 時間発展の行を解いて描く
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(raw) = read(row.source) else { return lone_start(row) };
    if !raw.started() {
        let defs = crate::expand::current_defs();
        if !raw.spatial() || raw.names.iter().any(|n| defs.get(n).is_some()) {
            return Ok(Shaped::No);
        }
    }
    if raw.planar() { plane::evolve(row, &raw) } else { evolve(row, &raw) }.map(Shaped::Scene)
}

/// `u(x,0) = …` だけの行（時間の式と別の行に書いた）
fn lone_start(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !["(x,0)", "(x, 0)", "(x,y,0)", "(x, y, 0)"].iter().any(|k| s.contains(k)) {
        return Ok(Shaped::No);
    }
    let Some((l, r)) = s.split_once('=') else { return Ok(Shaped::No) };
    let Some((name, by, args)) = placed(l) else { return Ok(Shaped::No) };
    let on_plane = args.len() == 3;
    let (a, b) = (args[..args.len() - 1].join(","), &args[args.len() - 1]);
    let known = crate::expand::current_defs().get(&name).is_some() || row.params.contains_key(&name) || crate::equation::coord_index(&name).is_some();
    if known || a != if on_plane { "x,y" } else { "x" } || b != "0" || !matches!(by.as_str(), "" | "t") || r.trim().starts_with('(') && split_args(r).is_some_and(|a| a.len() == 1) && r.contains(',') {
        return Ok(Shaped::No);
    }
    let n = pretty(&name);
    if on_plane {
        return Err(format!("初めの条件 {n}(x, y, 0) = … は、時間の式と同じ行に書いてください（例: {n}_t = Δ{n}, {n}(x, y, 0) = …）"));
    }
    Err(format!("初めの条件 {n}(x, 0) = … は、時間の式と同じ行に書いてください（例: {n}_t = {n}_xx, {n}(x, 0) = …）"))
}

// ---------------------------------------------------------------------------
// 式を、計算する形に
// ---------------------------------------------------------------------------

/// 名前の見た目（`psi` → ψ）
fn pretty(name: &str) -> String {
    const GREEK: [(&str, &str); 24] = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"),
        ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("phi", "φ"), ("varphi", "φ"),
        ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Psi", "Ψ"), ("Phi", "Φ"),
    ];
    GREEK.iter().find(|g| g.0 == name).map_or_else(|| name.to_string(), |g| g.1.to_string())
}

/// 名前の LaTeX
fn latex(name: &str) -> String {
    if name.chars().count() > 1 { format!("\\{name}") } else { name.to_string() }
}

/// 状態 c の b 階微分・時間の微分・流れの列の、式の中での名前
fn sv(c: usize, b: usize) -> String {
    format!("#s{c}d{b}")
}
fn tv(k: usize) -> String {
    format!("#T{k}")
}
fn dv(j: usize) -> String {
    format!("#d{j}")
}

/// [`sv`] の逆
fn state_of(v: &str) -> Option<(usize, usize)> {
    let (c, b) = v.strip_prefix("#s")?.split_once('d')?;
    Some((c.parse().ok()?, b.parse().ok()?))
}

fn vars_of(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 未知の関数による式か
fn moving(e: &Expr) -> bool {
    vars_of(e).iter().any(|v| v.starts_with('#'))
}

/// 0 と 1 をたたんだ式
fn fold(e: &Expr) -> Expr {
    match e {
        Expr::Neg(a) => diff::neg(fold(a)),
        Expr::Bin(op, a, b) => {
            let (a, b) = (fold(a), fold(b));
            match op {
                BinOp::Add => diff::add(a, b),
                BinOp::Sub => diff::sub(a, b),
                BinOp::Mul => diff::mul(a, b),
                BinOp::Div => diff::div(a, b),
                BinOp::Pow => match (&a, &b) {
                    (Expr::Num(z), Expr::Num(n)) if *z == 0.0 && *n > 0.0 => Expr::Num(0.0),
                    _ => diff::pow(a, b),
                },
            }
        }
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(fold).collect()),
        e => e.clone(),
    }
}

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

/// 変数を 0 にした式
fn without(e: &Expr, gone: &dyn Fn(&str) -> bool) -> Expr {
    fold(&e.substitute(&|v| gone(v).then_some(Expr::Num(0.0))))
}

/// 未知の関数 1 つ
struct Unknown {
    name: String,
    /// 時間の微分の階数（1 か 2）
    order: usize,
    /// 状態の番号（$u$。$u_t$ はその次）
    base: usize,
}

/// 解く問題（式のまま）
struct Problem {
    unknowns: Vec<Unknown>,
    /// 式の中の流れの数（列の名前は、この番号から）
    atoms: usize,
    states: usize,
    order: usize,
    lin: Vec<(usize, usize, usize, Complex64)>,
    rest: Vec<Option<Expr>>,
    nodes: Vec<(usize, usize, usize, Expr)>,
    fluxes: Vec<FluxExpr>,
    speeds: Vec<(usize, usize, Expr)>,
    waves: Vec<(usize, usize)>,
    /// 状態ごとの初めの形
    start: Vec<Expr>,
    ends: Vec<[(End, Expr); 2]>,
    periodic: bool,
    range: (f64, f64),
    time: (f64, f64),
    complex: bool,
    notes: Vec<String>,
    /// 範囲を表示範囲から決めたか（覚えさせる）
    kept: bool,
}

struct FluxExpr {
    eq: usize,
    g: Expr,
    advective: bool,
    /// 陰的に解く微分（状態, 階数, 係数）
    coefs: Vec<(usize, usize, Expr)>,
    /// 残りの項の中で使う列の番号と、そこでの係数
    column: Option<(usize, Expr)>,
}

struct Builder<'a> {
    row: &'a Row<'a>,
    unknowns: Vec<Unknown>,
    /// 流れ $(G)_x$ の $G$（式の中では [`dv`]）
    atoms: Vec<Expr>,
    /// 解析に使う名前（未知の関数の名前を除いた、利用者の定義）
    defined: Vec<String>,
}

impl Builder<'_> {
    fn find(&self, name: &str) -> Option<usize> {
        self.unknowns.iter().position(|u| u.name == name)
    }

    /// 文を読んで、未知の関数を変数に替え、展開した式（1 つ）
    fn expr(&mut self, s: &str) -> Result<Expr, String> {
        let e = crate::parser::parse_with(s, &self.defined).map_err(|e| format!("「{}」: {e}", s.trim()))?;
        let e = self.convert(&e, false)?;
        self.single(&e)
    }

    fn single(&self, e: &Expr) -> Result<Expr, String> {
        match self.row.expanded(e)?.as_slice() {
            [Expr::List(..)] => Err("時間発展の式には、リスト [a, b, …] は使えません（行を分けてください）".into()),
            [e] => Ok(e.clone()),
            _ => Err("時間発展の式は、成分 1 つの式にしてください（連立は u_t = …, v_t = … と並べます）".into()),
        }
    }

    /// 未知の関数 k の、時間 a 階・空間 b 階の微分
    fn symbol(&self, k: usize, a: usize, b: usize) -> Result<Expr, String> {
        let u = &self.unknowns[k];
        if a < u.order {
            return Ok(Expr::Var(sv(u.base + a, b)));
        }
        if a == u.order && b == 0 {
            return Ok(Expr::Var(tv(k)));
        }
        let n = pretty(&u.name);
        Err(format!("{n}_{}{} は、この式ではまだ使えません（いちばん高い時間の微分は {n}_{} だけにしてください）", "t".repeat(a), "x".repeat(b), "t".repeat(u.order)))
    }

    /// 添字の文字（`xx`・`t`）を、時間と空間の微分の回数に
    fn subscript(&self, k: usize, index: &Expr) -> Result<(usize, usize), String> {
        fn letters(e: &Expr, out: &mut String) -> bool {
            match e {
                Expr::Var(v) => {
                    out.push_str(v);
                    true
                }
                Expr::Bin(BinOp::Mul, a, b) => letters(a, out) && letters(b, out),
                _ => false,
            }
        }
        let n = pretty(&self.unknowns[k].name);
        let mut s = String::new();
        if letters(index, &mut s) && s.chars().all(|c| matches!(c, 'x' | 't')) {
            return Ok((s.matches('t').count(), s.matches('x').count()));
        }
        if !s.is_empty() && s.chars().all(|c| matches!(c, 'x' | 'y' | 'z' | 't')) {
            return Err(two_dimensional(&n));
        }
        Err(format!("{n} の添字は、微分する文字 x・t だけにしてください（例: {n}_x・{n}_xx）"))
    }

    /// 未知の関数の名前を使うか（展開の前の式）
    fn mentions(&self, e: &Expr) -> bool {
        // 条件（Cond）・束縛の中も見るため、書いた形で探す
        let shown = format!("{e:?}");
        self.unknowns.iter().any(|u| shown.contains(&format!("\"{}\"", u.name))) || shown.contains("\"#s")
    }

    /// 解析した式の、未知の関数とその微分を変数に替える。`inner` は流れ $(G)_x$ の中
    fn convert(&mut self, e: &Expr, inner: bool) -> Result<Expr, String> {
        Ok(match e {
            Expr::Var(v) => match self.find(v) {
                Some(k) => self.symbol(k, 0, 0)?,
                None => e.clone(),
            },
            Expr::Index { name, index } => match self.find(name) {
                Some(k) => {
                    let (a, b) = self.subscript(k, index)?;
                    self.symbol(k, a, b)?
                }
                None => e.clone(),
            },
            Expr::Prime { name, .. } if self.find(name).is_some() => {
                let n = pretty(name);
                return Err(format!("{n}′ は、時間と空間のどちらの微分か決まりません。{n}_t か {n}_x・{n}_xx と書いてください"));
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                // u(x − 1, t) のような、別の場所の値
                if let (Expr::Var(n) | Expr::Index { name: n, .. }, Expr::Tuple(_)) = (&**a, &**b) {
                    if self.find(n).is_some() {
                        return Err(format!("{}(…, …) のような、決まった場所・時刻の値は式の中で使えません（{} だけを書くと、その場所・その時刻の値です）", pretty(n), pretty(n)));
                    }
                }
                Expr::Bin(BinOp::Mul, Box::new(self.convert(a, inner)?), Box::new(self.convert(b, inner)?))
            }
            Expr::Neg(a) => Expr::Neg(Box::new(self.convert(a, inner)?)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.convert(a, inner)?), Box::new(self.convert(b, inner)?)),
            Expr::Call(f, args) => Expr::Call(*f, self.convert_all(args, inner)?),
            Expr::Tuple(args) => Expr::Tuple(self.convert_all(args, inner)?),
            Expr::List(args, from) => Expr::List(self.convert_all(args, inner)?, from.clone()),
            Expr::Apply { name, primes, args } => Expr::Apply { name: name.clone(), primes: *primes, args: self.convert_all(args, inner)? },
            Expr::Binder { op, var, args, body } if op == "diff" && self.mentions(body) => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if *k >= 0.0 && k.fract() == 0.0 => *k as usize,
                    _ => return Err("微分の回数は、数で書いてください".into()),
                };
                match var.as_str() {
                    "x" => self.space_derivative(body, k, inner)?,
                    "t" => match self.convert(body, true)? {
                        Expr::Var(v) => {
                            let (c, b) = state_of(&v).ok_or("時間の微分は u_t の形で書いてください")?;
                            let u = self.unknowns.iter().rposition(|u| u.base <= c).unwrap_or(0);
                            self.symbol(u, c - self.unknowns[u].base + k, b)?
                        }
                        _ => return Err("時間の微分は、未知の関数だけに付けてください（(u²)_t は 2u u_t と書けます）".into()),
                    },
                    _ => return Err(two_dimensional(&pretty(&self.unknowns[0].name))),
                }
            }
            Expr::Op { op, args } if op == "lap" && args.len() == 1 && self.mentions(&args[0]) => self.space_derivative(&args[0], 2, inner)?,
            Expr::Binder { op, var, args, body } if self.mentions(e) => {
                if !matches!(op.as_str(), "sum" | "prod") {
                    return Err("積分・極限などの中には、未知の関数を入れられません（その場所の値と微分だけの式にしてください）".into());
                }
                Expr::Binder { op: op.clone(), var: var.clone(), args: self.convert_all(args, inner)?, body: Box::new(self.convert(body, inner)?) }
            }
            Expr::Op { op, args } if self.mentions(e) => {
                if matches!(op.as_str(), "grad" | "div" | "rot" | "curl") {
                    return Err(format!("1 次元の式では、∇ の代わりに {}_x・{}_xx と書いてください", pretty(&self.unknowns[0].name), pretty(&self.unknowns[0].name)));
                }
                Expr::Op { op: op.clone(), args: self.convert_all(args, inner)? }
            }
            Expr::Cond(_) | Expr::Matrix { .. } if self.mentions(e) => return Err("未知の関数を、この形の中では使えません".into()),
            e => e.clone(),
        })
    }

    fn convert_all(&mut self, args: &[Expr], inner: bool) -> Result<Vec<Expr>, String> {
        args.iter().map(|a| self.convert(a, inner)).collect()
    }

    /// $\partial_x^k(\dots)$: 記号 1 つなら階数を足し、式なら流れとして覚える（流れの中なら、記号で微分してしまう）
    fn space_derivative(&mut self, body: &Expr, k: usize, inner: bool) -> Result<Expr, String> {
        let g = self.convert(body, true)?;
        if k == 0 {
            return Ok(g);
        }
        if let Some((c, b)) = if let Expr::Var(v) = &g { state_of(v) } else { None } {
            return Ok(Expr::Var(sv(c, b + k)));
        }
        let mut g = fold(&self.single(&g)?);
        if vars_of(&g).iter().any(|v| v.starts_with("#T")) {
            return Err("時間の微分を、空間の微分の中には入れられません".into());
        }
        for _ in 0..if inner { k } else { k - 1 } {
            g = total_x(&g)?;
        }
        if inner {
            return Ok(g);
        }
        self.atoms.push(g);
        Ok(Expr::Var(dv(self.atoms.len() - 1)))
    }

    fn constant(&self, e: &Expr) -> Result<Option<Complex64>, String> {
        constant(self.row, e, &["x", "t"])
    }

    fn vanishes(&self, e: &Expr) -> Result<bool, String> {
        vanishes(self.row, e, &["x", "t"])
    }

    /// 係数の式 $A_c$ の並び（状態 c の $u_x$ の係数）の [`potential`]
    fn potential(&self, a: &[(usize, Expr)]) -> Result<Option<Expr>, String> {
        let named: Vec<(String, Expr)> = a.iter().map(|(c, e)| (sv(*c, 0), e.clone())).collect();
        potential(self.row, &named, &["x", "t"])
    }
}

/// 数の式の値（未知の関数と座標 `space` によらなければ）。決めていない名前は誤り
fn constant(row: &Row, e: &Expr, space: &[&str]) -> Result<Option<Complex64>, String> {
    if vars_of(e).iter().any(|v| v.starts_with('#') || space.contains(&v.as_str())) {
        return Ok(None);
    }
    let p = compile(row, e, &[])?;
    let mut out = [Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Ok(Some(out[0]))
}

/// 0 の式か（たたんで 0 にならないものは、いくつかの点で値を見る）
fn vanishes(row: &Row, e: &Expr, space: &[&str]) -> Result<bool, String> {
    if is_zero(e) {
        return Ok(true);
    }
    let vars = vars_of(e);
    let own: Vec<&str> = vars.iter().map(String::as_str).filter(|v| v.starts_with('#') || space.contains(v)).collect();
    let p = compile(row, e, &own)?;
    // 決まった、きりの悪い点（いつも同じ答えになるように、乱数は使わない）
    let points = 9;
    let cols: Vec<Vec<f64>> = (0..own.len()).map(|c| (0..points).map(|k| 0.1 + (0.754877 * (k + 1) as f64 + 0.569840 * (c + 1) as f64 * (k + 2) as f64).fract()).collect()).collect();
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![Complex64::new(0.0, 0.0); points];
    p.eval_batch(&refs, &mut out);
    Ok(out.iter().all(|v| v.norm() < 1e-11))
}

/// 係数の式 $A_c$ の並び（変数の名前, 式。$\sum A_c\,u_{c,x}$）が、1 つの式 $\Phi$ の $u$ での微分なら、その $\Phi$（$u$ の多項式のときだけ）
fn potential(row: &Row, a: &[(String, Expr)], space: &[&str]) -> Result<Option<Expr>, String> {
    let vanishes = |e: &Expr| vanishes(row, e, space);
    let mut phi = Expr::Num(0.0);
    for (i, (c, coef)) in a.iter().enumerate() {
        let v = c.clone();
        let left = fold(&diff::sub(coef.clone(), fold(&diff(&phi, &v)?)));
        for (done, _) in &a[..i] {
            if !vanishes(&fold(&diff(&left, done)?))? {
                return Ok(None);
            }
        }
        if vanishes(&left)? {
            continue;
        }
        // 左 = Σ D_i(0) uⁱ/i! → 原始関数 Σ D_i(0) uⁱ⁺¹/(i+1)!
        let (mut d, mut size, mut ended) = (left, 1.0, false);
        for i in 0..16 {
            size *= (i + 1) as f64;
            let at0 = without(&d, &|w| w == v);
            phi = diff::add(phi, diff::mul(diff::mul(Expr::Num(1.0 / size), at0), diff::pow(Expr::Var(v.clone()), Expr::Num((i + 1) as f64))));
            d = fold(&diff(&d, &v)?);
            if vanishes(&d)? {
                ended = true;
                break;
            }
        }
        if !ended {
            return Ok(None);
        }
    }
    // 式に出ない別の未知の関数によるなら、その u_x が足りない
    for v in vars_of(&phi).iter().filter(|v| v.starts_with("#s") && !a.iter().any(|(k, _)| k == *v)) {
        if !vanishes(&fold(&diff(&phi, v)?))? {
            return Ok(None);
        }
    }
    Ok(Some(fold(&phi)))
}

fn two_dimensional(n: &str) -> String {
    format!("x と t だけの式と、平面の上の式が混ざっています。平面の上なら {n}(x, y, 0) = …・{n}(0, y, t) = … のように 3 つの場所で書いてください")
}

/// 式の x での全微分（未知の関数の微分の階数が上がる）
fn total_x(e: &Expr) -> Result<Expr, String> {
    let mut out = fold(&diff(e, "x")?);
    for v in vars_of(e) {
        if let Some((c, b)) = state_of(&v) {
            out = diff::add(out, diff::mul(fold(&diff(e, &v)?), Expr::Var(sv(c, b + 1))));
        }
    }
    Ok(out)
}

/// 計算する命令にする（誤りの文に、内部の変数の名前を出さない）
fn compile(row: &Row, e: &Expr, vars: &[&str]) -> Result<Program, String> {
    row.compile(e, vars).map_err(|err| match err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')) {
        Some((name, _)) if name.starts_with('#') => "未知の関数を、この場所では使えません".into(),
        Some((name, _)) => {
            let msg = format!("{} は使えません。時間発展の式に書けるのは x・t・未知の関数とその微分・スライダーです", pretty(name));
            crate::eval::param_error(err.clone(), || msg)
        }
        None => err,
    })
}

/// 行を、解く問題にする。初めの形が足りなければ、足すボタンの付いた誤りの絵
fn build(row: &Row, raw: &Raw) -> Result<Result<Problem, Scene>, String> {
    // 未知の関数と、時間の微分の階数（式の中のいちばん高いもの）
    let mut unknowns = Vec::new();
    let mut states = 0;
    for name in &raw.names {
        let has = |t: usize| {
            let mark = format!("{}_({})", braced(name), "t".repeat(t));
            raw.equations.iter().any(|(l, r)| l.contains(&mark) || r.contains(&mark))
        };
        let n = pretty(name);
        if has(3) || has(4) {
            return Err(format!("時間の微分は 2 階（{n}_tt）までです"));
        }
        let order = if has(2) { 2 } else { 1 };
        unknowns.push(Unknown { name: name.clone(), order, base: states });
        states += order;
    }
    if raw.equations.len() != unknowns.len() {
        let list = unknowns.iter().map(|u| pretty(&u.name)).collect::<Vec<_>>().join("・");
        return Err(format!("時間の式の数（{}）が、未知の関数（{list}）の数と違います。1 つの関数に式を 1 つずつ書いてください", raw.equations.len()));
    }
    let defined = crate::expand::names().into_iter().filter(|n| !raw.names.iter().any(|u| n == u || *n == format!("{u}_"))).collect();
    let mut b = Builder { row, unknowns, atoms: Vec::new(), defined };
    let mut notes: Vec<String> = Vec::new();

    // 条件: 初めの形・端・範囲
    let mut start: Vec<Option<Expr>> = vec![None; states];
    let mut t0: Option<f64> = None;
    let mut ends: Vec<(usize, f64, End, Expr)> = Vec::new();
    let (mut span_x, mut span_t): ([Option<f64>; 2], [Option<f64>; 2]) = ([None; 2], [None; 2]);
    let mut periodic: Option<(f64, f64)> = None;
    for c in &raw.conditions {
        match c {
            Condition::Start(name, a, at, r) => {
                let n = pretty(name);
                let Some(k) = b.find(name) else { return Err(format!("{n} の時間の式（{n}_t = …）がありません。同じ行に足してください")) };
                if at.trim() == "y" || at.contains(',') {
                    return Err(two_dimensional(&n));
                }
                let at = row.number(at, "初めの時刻")?;
                if t0.is_some_and(|t| t != at) {
                    return Err("初めの時刻が 2 通りあります。どの条件も同じ時刻にしてください".into());
                }
                t0 = Some(at);
                if *a >= b.unknowns[k].order {
                    return Err(format!("{n}_t の式が {n}_t = … なので、{n}_t(x, 0) は決められません（{n}(x, 0) だけを書いてください）"));
                }
                let e = b.expr(r)?;
                if moving(&e) || vars_of(&e).iter().any(|v| v == "t") {
                    return Err(format!("初めの形 {n}(x, 0) = … の右は、x だけの式にしてください"));
                }
                let slot = &mut start[b.unknowns[k].base + a];
                if slot.is_some() {
                    return Err(format!("{n} の初めの形が 2 つあります"));
                }
                *slot = Some(e);
            }
            Condition::End(name, slope, at, r) => {
                let n = pretty(name);
                let Some(k) = b.find(name) else { return Err(format!("{n} の時間の式（{n}_t = …）がありません")) };
                let e = b.expr(r)?;
                if moving(&e) || vars_of(&e).iter().any(|v| v == "x") {
                    return Err(format!("端の条件 {n}(…, t) = … の右は、数か t の式にしてください"));
                }
                ends.push((b.unknowns[k].base, row.number(at, "端の場所")?, if *slope { End::Slope } else { End::Fixed }, e));
            }
            Condition::Periodic(p, q) => {
                let (p, q) = (row.number(p, "端の場所")?, row.number(q, "端の場所")?);
                let new = (p.min(q), p.max(q));
                if p == q || periodic.is_some_and(|old| old != new) {
                    return Err("くり返しの端 u(a, t) = u(b, t) は、違う 2 つの場所を 1 組だけ書いてください".into());
                }
                periodic = Some(new);
            }
            Condition::Range(v, lo, hi) => {
                let slot = if *v == 'x' { &mut span_x } else { &mut span_t };
                for (s, e) in slot.iter_mut().zip([lo, hi]) {
                    if let Some(e) = e {
                        *s = Some(row.number(e, "範囲")?);
                    }
                }
            }
            // 平面の上の条件があれば、[`plane`] が読む
            Condition::PlaneStart(n, ..) | Condition::PlaneEnd(n, ..) => return Err(two_dimensional(&pretty(n))),
            Condition::PlanePeriodic(..) => return Err(two_dimensional(&pretty(&raw.names[0]))),
            Condition::Unknown(s) => {
                let n = pretty(&raw.names[0]);
                return Err(format!("「{s}」は、時間発展の条件として読めません。書けるのは {n}(x, 0) = …・{n}(0, t) = …・{n}_x(0, t) = …・{n}(a, t) = {n}(b, t)・0 ≤ x ≤ 1・0 ≤ t ≤ 5 です"));
            }
        }
    }
    // 足りない初めの形
    let missing: Vec<&Unknown> = b.unknowns.iter().filter(|u| start[u.base].is_none()).collect();
    if !missing.is_empty() {
        let list = missing.iter().map(|u| format!("{}(x, 0) = …", pretty(&u.name))).collect::<Vec<_>>().join("・");
        let mut s = Scene::new("時間発展");
        s.problem = Some(format!("初めの形がありません。{list} を同じ行の後ろに足してください"));
        let shape = |u: &Unknown| format!(",{}\\left(x,0\\right)={}", latex(&u.name), if u.base == 0 { "e^{-x^2}" } else { "0" });
        s.actions = vec![Action { label: format!("{list} を足す").replace("= …", "= e^(−x²)"), what: Act::Append(missing.iter().map(|u| shape(u)).collect()) }];
        if missing.iter().any(|u| u.base > 0) {
            s.actions[0].label = "初めの形を足す".into();
        }
        return Ok(Err(s));
    }
    for u in b.unknowns.iter().filter(|u| u.order == 2 && start[u.base + 1].is_none()) {
        let n = pretty(&u.name);
        notes.push(format!("{n}_t(x, 0) は書いていないので 0（止まった形から始まる）"));
    }
    let start: Vec<Expr> = start.into_iter().map(|e| e.unwrap_or(Expr::Num(0.0))).collect();

    // 計算する範囲: 行の条件 → ⚙ → 表示範囲
    let set = |key: &str| row.settings.text(key).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let mut spots: Vec<f64> = ends.iter().map(|e| e.1).collect();
    spots.extend(periodic.iter().flat_map(|p| [p.0, p.1]));
    spots.sort_by(f64::total_cmp);
    spots.dedup();
    if spots.len() > 2 {
        return Err(format!("端の場所が {} か所あります。左右の 2 か所にしてください", spots.len()));
    }
    let other = [span_x[0].or(set("x0")).unwrap_or(row.view[0]), span_x[1].or(set("x1")).unwrap_or(row.view[1])];
    let range = match spots.as_slice() {
        [a, b] => (*a, *b),
        // 1 つだけなら、近いほうの端
        [p] if span_x[0] == Some(*p) || span_x[1] != Some(*p) && (*p - other[0]).abs() <= (*p - other[1]).abs() => (*p, other[1]),
        [p] => (other[0], *p),
        _ => (other[0], other[1]),
    };
    if !(range.0 < range.1) || !(range.1 - range.0).is_finite() {
        return Err(format!("計算する範囲 {} ≤ x ≤ {} の左右が逆か、幅がありません", number(range.0), number(range.1)));
    }
    let kept = spots.len() < 2 && (span_x[0].is_none() || span_x[1].is_none());
    let t0 = t0.unwrap_or(0.0);
    if span_t[0].is_some_and(|t| t != t0) {
        return Err(format!("時刻の範囲の始まりを、初めの条件の時刻 t = {} にそろえてください", number(t0)));
    }
    let time = (t0, span_t[1].or(set("t1")).unwrap_or(t0 + 5.0));
    if !(time.0 < time.1) {
        return Err(format!("時間の終わり t = {} が、初めの時刻 t = {} より後になっていません", number(time.1), number(time.0)));
    }

    // 端の条件（書いていない端は、傾き 0）
    let wrap = periodic.is_some() || row.settings.text("ends") == Some("periodic") && ends.is_empty();
    if wrap && !ends.is_empty() {
        return Err("くり返しの端と、値・傾きを決めた端は、一緒には使えません".into());
    }
    let free = if row.settings.text("ends") == Some("zero") { End::Fixed } else { End::Slope };
    let mut sides: Vec<[(End, Expr); 2]> = vec![[(free, Expr::Num(0.0)), (free, Expr::Num(0.0))]; states];
    let mut given = vec![[false; 2]; states];
    for (state, at, kind, e) in ends {
        let side = usize::from(at == range.1);
        if given[state][side] {
            return Err(format!("x = {} の端の条件が 2 つあります。値か傾きの、どちらか 1 つにしてください", number(at)));
        }
        given[state][side] = true;
        sides[state][side] = (kind, e);
    }
    for u in b.unknowns.iter().filter(|u| u.order == 2) {
        for side in 0..2 {
            let (kind, e) = sides[u.base][side].clone();
            sides[u.base + 1][side] = (kind, fold(&diff(&e, "t")?));
        }
    }
    notes.push(ends_note(&b.unknowns, &sides, &given, wrap));

    // 右辺
    let mut fs: Vec<Expr> = (0..states).map(|_| Expr::Num(0.0)).collect();
    let mut taken = vec![false; b.unknowns.len()];
    for (l, r) in &raw.equations {
        let (l, r) = (b.expr(l)?, b.expr(r)?);
        let e = fold(&diff::sub(l, r));
        let tops: Vec<usize> = (0..b.unknowns.len()).filter(|&k| e.uses_var(&tv(k))).collect();
        let [k] = tops.as_slice() else {
            return Err("1 つの式には、時間の微分（いちばん高い階のもの）を 1 つの関数の分だけ書いてください".into());
        };
        let (k, n) = (*k, pretty(&b.unknowns[*k].name));
        if std::mem::replace(&mut taken[k], true) {
            return Err(format!("{n} の時間の式が 2 つあります"));
        }
        let a = fold(&diff(&e, &tv(k))?);
        if a.uses_var(&tv(k)) {
            return Err(format!("時間の微分 {n}_{} について解けません（{n}_{} の 1 次の式にしてください）", "t".repeat(b.unknowns[k].order), "t".repeat(b.unknowns[k].order)));
        }
        let rest = without(&e, &|v| v == tv(k));
        let u = &b.unknowns[k];
        fs[u.base + u.order - 1] = fold(&diff::neg(diff::div(rest, a)));
    }
    let mut waves = Vec::new();
    for u in b.unknowns.iter().filter(|u| u.order == 2) {
        fs[u.base] = Expr::Var(sv(u.base + 1, 0));
        waves.push((u.base, u.base + 1));
    }

    // 複素数で解くか
    let all: Vec<&Expr> = fs.iter().chain(&b.atoms).chain(&start).chain(sides.iter().flatten().map(|s| &s.1)).collect();
    let complex = all.iter().any(|e| crate::parser::uses_i(e) || vars_of(e).iter().any(|v| row.params.get(v).is_some_and(|c| c.im != 0.0)));

    let top = |list: &[&Expr]| list.iter().flat_map(|e| vars_of(e)).filter_map(|v| state_of(&v)).map(|s| s.1).max().unwrap_or(0);
    let highest = top(&fs.iter().collect::<Vec<_>>()).max(b.atoms.iter().map(|g| top(&[g]) + 1).max().unwrap_or(0));
    if highest > 8 {
        return Err("空間の微分は 8 階までにしてください".into());
    }

    let mut p = Problem {
        unknowns: Vec::new(),
        atoms: b.atoms.len(),
        states,
        // 複素数の波動は、2 階の差分の誤差を 4 階の差分で打ち消すので、列を 4 階まで取る（[`Problem::spec`]）
        order: if complex { highest.max(4) } else { highest.max(1) },
        lin: Vec::new(),
        rest: Vec::new(),
        nodes: Vec::new(),
        fluxes: Vec::new(),
        speeds: Vec::new(),
        waves,
        start,
        ends: sides,
        periodic: wrap,
        range,
        time,
        complex,
        notes,
        kept,
    };
    let mut columns = 0;
    for (eq, f) in fs.into_iter().enumerate() {
        split(&b, &mut p, eq, f, &mut columns)?;
    }
    p.unknowns = b.unknowns;
    Ok(Ok(p))
}

/// 端の条件の 1 行
fn ends_note(unknowns: &[Unknown], sides: &[[(End, Expr); 2]], given: &[[bool; 2]], wrap: bool) -> String {
    if wrap {
        return "端は左右がつながる（くり返し）".into();
    }
    let none = unknowns.iter().all(|u| given[u.base] == [false; 2]);
    if none && sides[unknowns[0].base][0].0 == End::Slope {
        return "端は傾き 0（条件を書かないときの、流れ出さない端）".into();
    }
    if none {
        return "端の値は 0".into();
    }
    let free: Vec<&str> = [(0, "左"), (1, "右")].iter().filter(|(s, _)| unknowns.iter().any(|u| !given[u.base][*s])).map(|s| s.1).collect();
    if free.is_empty() { "端は書いた条件".into() } else { format!("書いていない{}の端は傾き 0", free.join("・")) }
}

/// 式 1 つの右辺を、線形の項・流れ・残りに分ける
fn split(b: &Builder, p: &mut Problem, eq: usize, f: Expr, columns: &mut usize) -> Result<(), String> {
    let mut f = f;
    let states: Vec<usize> = (0..p.states).collect();
    // 係数が定数の高い階の微分は、決まった行列に
    for &c in &states {
        for k in 2..=p.order {
            let v = sv(c, k);
            let coef = fold(&diff(&f, &v)?);
            if is_zero(&coef) {
                continue;
            }
            match b.constant(&coef)? {
                Some(value) => {
                    p.lin.push((eq, c, k, value));
                    f = without(&f, &|w| w == v);
                }
                None => p.nodes.push((eq, c, k, coef)),
            }
        }
    }
    // 流れ (G)_x: 係数が定数なら G にまとめ、でなければ列として残す
    let mut g = Expr::Num(0.0);
    for (j, atom) in b.atoms.iter().enumerate() {
        let v = dv(j);
        let scale = fold(&diff(&f, &v)?);
        if is_zero(&scale) {
            continue;
        }
        if b.constant(&scale)?.is_some() {
            g = diff::add(g, diff::mul(scale, atom.clone()));
            f = without(&f, &|w| w == v);
        } else {
            let name = dv(b.atoms.len() + *columns);
            let coefs = flux_coefs(atom, p)?;
            for &c in &states {
                let s = diff::mul(scale.clone(), fold(&diff(atom, &sv(c, 0))?));
                if !b.vanishes(&s)? {
                    p.speeds.push((eq, c, renamed(&s, &v, &name)));
                }
            }
            p.fluxes.push(FluxExpr { eq, g: atom.clone(), advective: advective(b, atom, p.states)?, coefs, column: Some((*columns, renamed(&scale, &v, &name))) });
            f = renamed(&f, &v, &name);
            // 残りの項・係数の中の、列の名前もそろえる
            p.nodes.iter_mut().filter(|n| n.0 == eq).for_each(|n| n.3 = renamed(&n.3, &v, &name));
            *columns += 1;
        }
    }
    // A(u) u_x を保存の形に（複素数の式は、そのまま中心差分で）
    if !p.complex {
        let mut a: Vec<(usize, Expr)> = Vec::new();
        for &c in &states {
            let coef = fold(&diff(&f, &sv(c, 1))?);
            if !is_zero(&coef) {
                a.push((c, coef));
            }
        }
        let plain = a.iter().all(|(_, e)| vars_of(e).iter().all(|v| !v.starts_with('#') || state_of(v).is_some_and(|s| s.1 == 0)));
        if plain && !a.is_empty() {
            let bent = a.iter().any(|(_, e)| moving(e));
            match b.potential(&a)? {
                Some(phi) => {
                    f = without(&f, &|v| state_of(v).is_some_and(|s| s.1 == 1));
                    f = diff::sub(f, fold(&diff(&phi, "x")?));
                    g = diff::add(g, phi);
                    if bent {
                        p.notes.push("保存則の形 (…)_x に直して計算".into());
                    }
                }
                None if bent => p.notes.push("保存則の形 (F(u))_x に直せないので、跳び（段）ができた後の速さは正しくないことがあります".into()),
                None => {}
            }
        }
    }
    let mut g = fold(&g);
    // 流れの中の、係数が定数の微分も行列に
    for &c in &states {
        for k in 1..p.order {
            let v = sv(c, k);
            let coef = fold(&diff(&g, &v)?);
            if let (false, Some(value)) = (is_zero(&coef), b.constant(&coef)?) {
                p.lin.push((eq, c, k + 1, value));
                g = without(&g, &|w| w == v);
            }
        }
    }
    if moving(&g) {
        for &c in &states {
            let s = fold(&diff(&g, &sv(c, 0))?);
            if !b.vanishes(&s)? {
                p.speeds.push((eq, c, s));
            }
        }
        let coefs = flux_coefs(&g, p)?;
        p.fluxes.push(FluxExpr { eq, advective: advective(b, &g, p.states)?, coefs, column: None, g });
    } else {
        f = diff::add(f, fold(&diff(&g, "x")?));
    }
    let f = fold(&f);
    for &c in &states {
        let s = fold(&diff(&f, &sv(c, 1))?);
        if !b.vanishes(&s)? {
            p.speeds.push((eq, c, s));
        }
    }
    p.rest.push((!is_zero(&f)).then_some(f));
    Ok(())
}

fn renamed(e: &Expr, from: &str, to: &str) -> Expr {
    e.substitute(&|v| (v == from).then(|| Expr::Var(to.into())))
}

/// 流れの、微分での係数
fn flux_coefs(g: &Expr, p: &Problem) -> Result<Vec<(usize, usize, Expr)>, String> {
    let mut out = Vec::new();
    for c in 0..p.states {
        for k in 1..=p.order {
            let e = fold(&diff(g, &sv(c, k))?);
            if !is_zero(&e) {
                out.push((c, k, e));
            }
        }
    }
    Ok(out)
}

/// 流れが、微分を 0 にしても値によるか（運ぶ項があるか）
fn advective(b: &Builder, g: &Expr, states: usize) -> Result<bool, String> {
    let still = without(g, &|v| state_of(v).is_some_and(|s| s.1 > 0));
    for c in 0..states {
        if !b.vanishes(&fold(&diff(&still, &sv(c, 0))?))? {
            return Ok(true);
        }
    }
    Ok(false)
}

// ---------------------------------------------------------------------------
// 式の値（計算の芯に渡す）
// ---------------------------------------------------------------------------

/// 計算に使う値（実数か複素数）
trait Value: Num {
    const COMPLEX: bool;
    fn from(v: Complex64) -> Self;
    fn parts(self) -> (f64, f64);
    fn run(p: &Program, inputs: &[&[f64]], out: &mut [Self]);
}

impl Value for f64 {
    const COMPLEX: bool = false;
    fn from(v: Complex64) -> f64 {
        crate::eval::as_real(v)
    }
    fn parts(self) -> (f64, f64) {
        (self, 0.0)
    }
    fn run(p: &Program, inputs: &[&[f64]], out: &mut [f64]) {
        p.eval_batch_real(inputs, out);
    }
}

impl Value for Cx {
    const COMPLEX: bool = true;
    fn from(v: Complex64) -> Cx {
        Cx::new(v.re, v.im)
    }
    fn parts(self) -> (f64, f64) {
        (self.re, self.im)
    }
    fn run(p: &Program, inputs: &[&[f64]], out: &mut [Cx]) {
        let mut v = vec![Complex64::new(0.0, 0.0); out.len()];
        p.eval_batch(inputs, &mut v);
        out.iter_mut().zip(v).for_each(|(o, v)| *o = Cx::new(v.re, v.im));
    }
}

/// 式 1 つの命令と、使う列
struct Formula {
    program: Program,
    /// 変数の順の列の番号（x, t の後）
    cols: Vec<usize>,
}

/// 問題の全部の式の命令
struct Formulas {
    rest: Vec<Option<Formula>>,
    nodes: Vec<Formula>,
    fluxes: Vec<(Formula, Vec<Formula>, Option<Formula>)>,
    speeds: Vec<Formula>,
    ends: Vec<[Formula; 2]>,
    start: Vec<Formula>,
}

impl Problem {
    fn column(&self, v: &str, atoms: usize) -> Option<usize> {
        state_of(v).map(|(c, k)| c * (self.order + 1) + k).or_else(|| v.strip_prefix("#d").and_then(|j| j.parse::<usize>().ok()).map(|j| self.states * (self.order + 1) + j - atoms))
    }

    fn formula(&self, row: &Row, e: &Expr, atoms: usize) -> Result<Formula, String> {
        let used: Vec<String> = vars_of(e).into_iter().filter(|v| v.starts_with('#')).collect();
        let cols = used.iter().map(|v| self.column(v, atoms).ok_or("内部エラー: 時間発展の式の変数")).collect::<Result<Vec<_>, _>>()?;
        let mut vars: Vec<String> = vec!["x".into(), "t".into()];
        let program = if self.complex {
            vars.extend(used.iter().flat_map(|v| [format!("{v}r"), format!("{v}i")]));
            let split = |v: &str| {
                used.iter().any(|u| u == v).then(|| {
                    let im = Expr::Bin(BinOp::Mul, Box::new(Expr::Var(format!("{v}i"))), Box::new(Expr::Const(Constant::I)));
                    Expr::Bin(BinOp::Add, Box::new(Expr::Var(format!("{v}r"))), Box::new(im))
                })
            };
            compile(row, &e.substitute(&split), &vars.iter().map(String::as_str).collect::<Vec<_>>())?
        } else {
            vars.extend(used);
            compile(row, e, &vars.iter().map(String::as_str).collect::<Vec<_>>())?
        };
        Ok(Formula { program, cols })
    }

    fn formulas(&self, row: &Row, atoms: usize) -> Result<Formulas, String> {
        let f = |e: &Expr| self.formula(row, e, atoms);
        Ok(Formulas {
            rest: self.rest.iter().map(|e| e.as_ref().map(f).transpose()).collect::<Result<_, _>>()?,
            nodes: self.nodes.iter().map(|n| f(&n.3)).collect::<Result<_, _>>()?,
            fluxes: self
                .fluxes
                .iter()
                .map(|x| Ok((f(&x.g)?, x.coefs.iter().map(|c| f(&c.2)).collect::<Result<_, String>>()?, x.column.as_ref().map(|c| f(&c.1)).transpose()?)))
                .collect::<Result<_, String>>()?,
            speeds: self.speeds.iter().map(|s| f(&s.2)).collect::<Result<_, _>>()?,
            ends: self.ends.iter().map(|s| Ok([f(&s[0].1)?, f(&s[1].1)?])).collect::<Result<_, String>>()?,
            start: self.start.iter().map(f).collect::<Result<_, _>>()?,
        })
    }

    fn spec<T: Value>(&self, f: &Formulas, n: usize) -> Spec<T> {
        let size = self.states * (self.order + 1);
        let (mut need_node, mut need_face) = (vec![false; size], vec![false; size]);
        for c in f.rest.iter().flatten().flat_map(|r| &r.cols).filter(|c| **c < size) {
            need_node[*c] = true;
        }
        for c in f.fluxes.iter().flat_map(|(g, k, _)| g.cols.iter().chain(k.iter().flat_map(|k| &k.cols))) {
            need_face[*c] = true;
        }
        // 大きさを変えない進め方: 線形の項が、偶数階は虚数・奇数階は実数の係数だけ
        let skew = |k: usize, v: Complex64| if k % 2 == 0 { v.re.abs() <= 1e-12 * v.im.abs() } else { v.im.abs() <= 1e-12 * v.re.abs() };
        let still = self.ends.iter().flatten().all(|e| is_zero(&e.1));
        let unitary = T::COMPLEX && !self.lin.is_empty() && self.lin.iter().all(|l| skew(l.2, l.3)) && self.nodes.is_empty() && self.fluxes.iter().all(|x| x.coefs.is_empty()) && still && self.waves.is_empty();
        let grid = Grid { a: self.range.0, b: self.range.1, n, periodic: self.periodic };
        let mut lin: Vec<Lin<T>> = self.lin.iter().map(|&(eq, of, order, v)| Lin { eq, of, order, coef: T::from(v) }).collect();
        if unitary {
            // 波の位相は誤差がたまりやすい（速さの誤差 ∝ h²）ので、u_xx = δ²u − h²/12 δ⁴u で 4 次の精度に。大きさは変わらないまま
            let more: Vec<Lin<T>> = lin.iter().filter(|l| l.order == 2).map(|l| Lin { order: 4, coef: l.coef * T::real(-grid.h().powi(2) / 12.0), ..*l }).collect();
            lin.extend(more);
        }
        Spec {
            states: self.states,
            order: self.order,
            grid,
            ends: self.ends.iter().map(|s| [s[0].0, s[1].0]).collect(),
            lin,
            rest: f.rest.iter().map(Option::is_some).collect(),
            nodes: self.nodes.iter().map(|n| (n.0, n.1, n.2)).collect(),
            fluxes: self
                .fluxes
                .iter()
                .map(|x| Flux { eq: x.eq, advective: x.advective, coefs: x.coefs.iter().map(|c| (c.0, c.1)).collect(), column: x.column.as_ref().map(|c| c.0) })
                .collect(),
            speeds: self.speeds.iter().map(|s| (s.0, s.1)).collect(),
            // 波の分散（3 階以上）や複素数の式は、跳びが揺れて広がるのが正しい解なので、中心差分で
            upwind: !T::COMPLEX && self.order <= 2,
            waves: self.waves.clone(),
            unitary,
            need_node,
            need_face,
        }
    }
}

impl<T: Value> Model<T> for Formulas {
    fn eval(&self, f: Fun, t: f64, x: &[f64], cols: &[Vec<T>], out: &mut [T]) {
        let f = match f {
            Fun::End(c, side) => &self.ends[c][side],
            Fun::Rest(k) => match &self.rest[k] {
                Some(f) => f,
                None => return out.fill(T::default()),
            },
            Fun::Node(k) => &self.nodes[k],
            Fun::Flux(k) => &self.fluxes[k].0,
            Fun::FluxCoef(k, i) => &self.fluxes[k].1[i],
            Fun::Scale(k) => match &self.fluxes[k].2 {
                Some(f) => f,
                None => return out.fill(T::real(1.0)),
            },
            Fun::Speed(k) => &self.speeds[k],
        };
        let ts = vec![t; x.len()];
        let zeros;
        let mut split: Vec<Vec<f64>> = Vec::new();
        let missing = f.cols.iter().any(|&c| cols.get(c).is_none_or(Vec::is_empty));
        zeros = if missing { vec![T::default(); x.len()] } else { Vec::new() };
        for &c in &f.cols {
            let col = cols.get(c).filter(|v| !v.is_empty()).unwrap_or(&zeros);
            split.push(col.iter().map(|v| v.parts().0).collect());
            if T::COMPLEX {
                split.push(col.iter().map(|v| v.parts().1).collect());
            }
        }
        let mut inputs: Vec<&[f64]> = vec![x, &ts];
        inputs.extend(split.iter().map(Vec::as_slice));
        T::run(&f.program, &inputs, out);
    }
}

// ---------------------------------------------------------------------------
// 解く
// ---------------------------------------------------------------------------

/// 1 つの点の数で解いた途中（作業の切れ目で覚える）
#[derive(Debug, Clone)]
struct Run<T> {
    state: State<T>,
    /// 未知の関数ごとの、コマ × (点の数 + 2) の値（両端を含む）
    frames: Vec<Vec<T>>,
    /// 未知の関数ごとの、コマごとの ∫u dx・∫|u|² dx
    sums: Vec<[Vec<f64>; 2]>,
    /// できたコマの数
    count: usize,
    /// 初めの形のいちばん大きな値
    start_peak: f64,
    end: Option<Outcome>,
}

/// 解いた結果
struct Solution<T> {
    run: Rc<Run<T>>,
    /// 点の数を半分にした解との差（いちばん大きい所・平均・値の幅）
    gap: Option<(f64, f64, f64)>,
    /// 初めの形の高さが、点の数で変わるか（1/x の x = 0 や、点の間より細い山）
    spiky: bool,
    /// どこまで計算したか（途中なら）
    pending: Option<String>,
}

struct Task<'a> {
    p: &'a Problem,
    f: &'a Formulas,
    n: usize,
    refine: bool,
    key: String,
}

impl Task<'_> {
    fn times(&self) -> Vec<f64> {
        let (a, b) = self.p.time;
        (0..=FRAMES).map(|k| a + (b - a) * k as f64 / FRAMES as f64).collect()
    }

    /// 表示する x（両端と、マスの真ん中）
    fn xs(&self) -> Vec<f64> {
        let g = Grid { a: self.p.range.0, b: self.p.range.1, n: self.n, periodic: self.p.periodic };
        std::iter::once(g.a).chain(g.centers()).chain(std::iter::once(g.b)).collect()
    }

    fn begin<T: Value>(&self, spec: &Spec<T>) -> Result<Run<T>, String> {
        let xs = spec.grid.centers();
        let mut y = Vec::new();
        for (c, f) in self.f.start.iter().enumerate() {
            let mut out = vec![T::default(); xs.len()];
            T::run(&f.program, &[&xs, &vec![self.p.time.0; xs.len()]], &mut out);
            if let Some(k) = out.iter().position(|v| !v.abs().is_finite()) {
                let u = self.p.unknowns.iter().rev().find(|u| u.base <= c).expect("未知の関数");
                let what = if c > u.base { "_t" } else { "" };
                return Err(format!("初めの形 {}{what}(x, {}) が、x = {} で実数の値になりません。計算する範囲（⚙）か、初めの形を直してください", pretty(&u.name), number(self.p.time.0), number(xs[k])));
            }
            y.push(out);
        }
        let k = self.p.unknowns.len();
        let start_peak = y.iter().flatten().fold(0.0f64, |m: f64, v: &T| m.max(v.abs()));
        let mut run = Run { start_peak, state: State::new(y), frames: vec![Vec::new(); k], sums: vec![[Vec::new(), Vec::new()]; k], count: 0, end: None };
        self.record(spec, &mut run);
        Ok(run)
    }

    /// 今の値を、コマに足す（点の数が 2 倍の解は、粗い点での値に直す）
    fn record<T: Value>(&self, spec: &Spec<T>, run: &mut Run<T>) {
        let (h, t) = (spec.grid.h(), self.p.time.0 + (self.p.time.1 - self.p.time.0) * run.count as f64 / FRAMES as f64);
        let spreads = !spec.lin.is_empty() || !spec.nodes.is_empty() || spec.fluxes.iter().any(|f| !f.coefs.is_empty());
        for (k, u) in self.p.unknowns.iter().enumerate() {
            let y = &run.state.y[u.base];
            let n = y.len();
            run.sums[k][0].push(y.iter().map(|v| v.parts().0).sum::<f64>() * h);
            run.sums[k][1].push(y.iter().map(|v| v.abs().powi(2)).sum::<f64>() * h);
            let edge = |side: usize| {
                let (near, far) = if side == 0 { (y[0], y[n - 1]) } else { (y[n - 1], y[0]) };
                let next = if side == 0 { y[1] } else { y[n - 2] };
                if spec.grid.periodic {
                    return (near + far) * T::real(0.5);
                }
                let mut g = [T::default()];
                self.f.eval(Fun::End(u.base, side), t, &[if side == 0 { spec.grid.a } else { spec.grid.b }], &[], &mut g);
                match spec.ends[u.base][side] {
                    End::Fixed => g[0],
                    // 広がる項の無い式は、端の傾きを決めていない: 中の 2 点から延ばす
                    End::Slope if !spreads => near + (near - next) * T::real(0.5),
                    End::Slope => near + g[0] * T::real(if side == 0 { -0.5 * h } else { 0.5 * h }),
                }
            };
            let (left, right) = (edge(0), edge(1));
            let out = &mut run.frames[k];
            out.push(left);
            if n == self.n {
                out.extend(y);
            } else {
                out.extend((0..self.n).map(|i| {
                    let (a, b) = (y[2 * i], y[2 * i + 1]);
                    let before = if i > 0 { y[2 * i - 1] } else { left + left - a };
                    let after = if i + 1 < self.n { y[2 * i + 2] } else { right + right - b };
                    between(before, a, b, after)
                }));
            }
            out.push(right);
        }
        run.count += 1;
    }

    /// 1 つの点の数で、時間が来るまで進める
    fn proceed<T: Value>(&self, spec: &Spec<T>, run: &mut Run<T>, stop: &dyn Fn() -> bool) {
        let mut solver = Solver::new(spec, self.f);
        let turn = T::COMPLEX.then(|| pade().map(|r| T::from(Complex64::new(r.re, r.im))));
        let span = (self.p.time.1 - self.p.time.0) / FRAMES as f64;
        // 細かいほうは、時間の刻みも半分に
        let sub = if spec.grid.n == self.n { 1 } else { 2 };
        while run.end.is_none() {
            let t = self.p.time.0 + (run.count - 1) as f64 * span;
            match solver.advance(&mut run.state, t, span, sub, turn, stop) {
                Outcome::Reached => {
                    self.record(spec, run);
                    if run.count > FRAMES {
                        run.end = Some(Outcome::Reached);
                    } else if stop() {
                        return;
                    }
                }
                Outcome::Paused => return,
                o => run.end = Some(o),
            }
        }
    }

    fn solve<T: Value>(&self) -> Result<Solution<T>, String> {
        use crate::timing::{job, resume, save, Resumed};
        type Pair<T> = (Rc<Run<T>>, Option<Rc<Run<T>>>);
        let (rough, fine) = (self.p.spec::<T>(self.f, self.n), self.p.spec::<T>(self.f, 2 * self.n));
        // 取り出すと覚えた所から消えるので、覚え直す（しないと、画面を動かすたびに、1 回おきに解き直す）
        let again = |s: Pair<T>, done: bool| {
            save(&self.key, (s.0.clone(), s.1.clone()), done);
            (s, done)
        };
        let (pair, done): (Pair<T>, bool) = match resume::<Pair<T>>(&self.key) {
            Resumed::Done(s) => again(s, true),
            Resumed::Paused(s) => again(s, false),
            Resumed::Continue(s) => {
                let job = job();
                let stop = || job.out_of_time();
                let (mut a, mut b) = match s {
                    Some(s) => s,
                    None => {
                        let run = self.begin(&rough)?;
                        self.well_posed(&rough, &run.state)?;
                        (Rc::new(run), None)
                    }
                };
                if a.end.is_none() {
                    self.proceed(&rough, Rc::make_mut(&mut a), &stop);
                }
                if a.end.is_some() && self.refine {
                    let mut run = match b.take() {
                        Some(b) => b,
                        None => Rc::new(self.begin(&fine)?),
                    };
                    if run.end.is_none() && !stop() {
                        self.proceed(&fine, Rc::make_mut(&mut run), &stop);
                    }
                    b = Some(run);
                }
                let done = a.end.is_some() && (!self.refine || b.as_ref().is_some_and(|b| b.end.is_some()));
                save(&self.key, (a.clone(), b.clone()), done);
                ((a, b), done)
            }
        };
        let (a, b) = pair;
        let times = self.times();
        let reached = |r: &Run<T>| number(times[(r.count - 1).min(FRAMES)]);
        let pending = (!done).then(|| match &b {
            Some(b) => format!("刻みを半分にした確かめ t = {} まで", reached(b)),
            None => format!("t = {} まで", reached(&a)),
        });
        let gap = b.as_ref().filter(|_| done).map(|b| gap(&a, b, self.n + 2));
        let height = |r: &Run<T>| r.start_peak;
        let spiky = b.as_ref().is_some_and(|b| height(b) > 1.5 * height(&a) || height(b) < height(&a) / 1.5);
        Ok(Solution { spiky, run: if done { b.unwrap_or(a) } else { a }, gap, pending })
    }

    /// 初めの形から先へ解ける向きか（いちばん高い偶数階の係数の符号）
    fn well_posed<T: Value>(&self, spec: &Spec<T>, s: &State<T>) -> Result<(), String> {
        let solver = Solver::new(spec, self.f);
        let list = solver.coefficients(self.p.time.0, &s.y);
        for u in &self.p.unknowns {
            let eq = u.base + u.order - 1;
            let own = |c: &&(usize, usize, usize, Vec<T>)| c.0 == eq && (c.1 == u.base || c.1 == eq) && c.2 % 2 == 0;
            let Some(top) = list.iter().filter(own).filter(|c| c.3.iter().any(|v| v.abs() > 0.0)).map(|c| c.2).max() else { continue };
            // u_xx は正、u_xxxx は負、… なら、細かい波が小さくなる
            let sign = if top % 4 == 2 { 1.0 } else { -1.0 };
            let mut sum = vec![0.0; spec.grid.n];
            for c in list.iter().filter(own).filter(|c| c.2 == top) {
                for (i, s) in sum.iter_mut().enumerate() {
                    *s += sign * c.3[if c.3.len() == 1 { 0 } else { i }].parts().0;
                }
            }
            let (low, high) = sum.iter().fold((0.0f64, 0.0f64), |(l, h), v| (l.min(*v), h.max(v.abs())));
            if low < -1e-9 * high {
                let at = sum.iter().position(|v| *v == low).unwrap_or(0);
                let (n, x) = (pretty(&u.name), "x".repeat(top));
                let where_ = if sum.iter().all(|v| *v == low) { String::new() } else { format!("（x = {} で）", number(spec.grid.center(at as isize))) };
                return Err(format!(
                    "{n}_{x} の係数が{where_} {} なので、初めの形から先へは解けません（細かい波ほど速く大きくなる式です）。{n}_{x} の符号を確かめてください",
                    number(sign * low)
                ));
            }
        }
        Ok(())
    }
}

/// 4 点から真ん中の値（跳びのそばで行き過ぎないように、4 点の範囲に収める）
fn between<T: Value>(a: T, b: T, c: T, d: T) -> T {
    let mid = (b + c) * T::real(9.0 / 16.0) - (a + d) * T::real(1.0 / 16.0);
    if T::COMPLEX {
        return mid;
    }
    let v = [a, b, c, d].map(|v| v.parts().0);
    let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    T::real(mid.parts().0.clamp(lo, hi))
}

/// 2 つの解の差（いちばん大きい所・平均・値の幅）。どちらにもあるコマだけ
fn gap<T: Value>(a: &Run<T>, b: &Run<T>, width: usize) -> (f64, f64, f64) {
    let count = a.count.min(b.count) * width;
    let (mut most, mut sum, mut size) = (0.0f64, 0.0, 0.0f64);
    for (x, y) in a.frames.iter().zip(&b.frames) {
        for (p, q) in x[..count].iter().zip(&y[..count]) {
            let d = (*p - *q).abs();
            most = most.max(d);
            sum += d;
            size = size.max(q.abs());
        }
    }
    (most, sum / (count * a.frames.len()) as f64, size)
}

// ---------------------------------------------------------------------------
// 描く
// ---------------------------------------------------------------------------

/// 有効数字 4 桁ほどの数
fn number(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    if !(-4..7).contains(&e) {
        let m = format!("{:.1}", v / 10f64.powi(e));
        return format!("{}×10^{e}", m.trim_end_matches('0').trim_end_matches('.')).replace('-', "−");
    }
    let s = format!("{:.*}", (3 - e).max(0) as usize, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    s.replace('-', "−")
}

/// 有効数字 1〜2 桁の、誤差の大きさ
fn small(v: f64) -> String {
    if v < 1e-9 {
        return "10^−9 未満".into();
    }
    let e = v.log10().floor() as i32;
    if e < -4 { format!("{:.0}×10^−{}", v / 10f64.powi(e), -e) } else { format!("{:.*}", (1 - e).max(0) as usize, v) }
}

fn evolve(row: &Row, raw: &Raw) -> Result<Scene, String> {
    let p = match build(row, raw)? {
        Ok(p) => p,
        Err(scene) => return Ok(scene),
    };
    let kind = format!("時間発展（{} ≤ t ≤ {}）", number(p.time.0), number(p.time.1));
    let f = p.formulas(row, p.atoms)?;
    // 絵の要らない頼み
    if !row.draw {
        return Ok(Scene::new(kind));
    }
    let n = row.settings.number("points", 512.0).round().max(16.0) as usize;
    // 動かしている間は粗く、確かめの 2 回目もしない
    let (n, refine) = if row.coarse { (n.div_ceil(4).max(16), false) } else { (n, true) };
    // 解の全部の入力（見せ方・表示範囲は入れない: 画面を動かしても解き直さない）
    let exprs = (&p.rest, p.start.iter().collect::<Vec<_>>(), p.ends.iter().flatten().map(|e| (e.0, &e.1)).collect::<Vec<_>>());
    let flows: Vec<_> = p.fluxes.iter().map(|f| (f.eq, &f.g, f.column.as_ref().map(|c| c.0))).collect();
    let key = crate::timing::digest(&[&"evolve", &exprs, &flows, &p.lin, &p.nodes.len(), &p.range, &p.time, &p.periodic, &p.complex, &n, &refine, &row.params]);
    let task = Task { p: &p, f: &f, n, refine, key };
    if p.complex { finish::<Cx>(row, &task, kind) } else { finish::<f64>(row, &task, kind) }
}

/// 見せる量 1 つ（名前, 役目, 色の番号, コマ × 点の値）
struct Shown {
    name: String,
    role: Role,
    tone: u8,
    values: Vec<f64>,
}

fn finish<T: Value>(row: &Row, task: &Task, kind: String) -> Result<Scene, String> {
    let p = task.p;
    let sol = task.solve::<T>()?;
    let mut s = Scene::new(kind);
    if let Some(what) = &sol.pending {
        crate::timing::note_unfinished(what);
    }
    if p.kept {
        s.keep = vec![("x0".into(), p.range.0.to_string()), ("x1".into(), p.range.1.to_string())];
    }
    if sol.spiky {
        s.note("初めの形に、限りなく大きくなる所か、点の間より細かい山があり、値は点の数で変わります。⚙ で範囲か点の数を直してください");
    }
    let run = &sol.run;
    let xs = task.xs();
    let count = run.count;
    let times: Vec<f64> = task.times()[..count].to_vec();

    // 分かったこと
    match run.end {
        Some(Outcome::Blown(t)) => s.note(format!("t = {} で発散（値が限りなく大きくなるので、そこで止めました）", number(t))),
        Some(Outcome::Undefined(t)) => s.note(format!("t = {} で、右辺が実数の値にならなくなったので、そこで止めました", number(t))),
        _ => {}
    }
    if let Some((most, mean, size)) = sol.gap {
        // 跳びのある解では、跳びの所の差がいつも大きいので、平均も出す
        let jump = most > 0.02 * size && most > 20.0 * mean;
        let mut text = if jump { format!("刻みを半分にした差は平均 {}（跳びの所で最大 {}）", small(mean), small(most)) } else { format!("刻みを半分にした差 {}", small(most)) };
        if mean > 0.01 * size {
            text.push_str("。差が大きいので、⚙ で点の数を増やしてください");
        }
        s.note(text);
    }
    s.notes.extend(p.notes.iter().cloned());

    // 見せる量
    let mut shown: Vec<Shown> = Vec::new();
    for (k, u) in p.unknowns.iter().enumerate() {
        let n = pretty(&u.name);
        let tone = k as u8;
        if T::COMPLEX {
            shown.push(Shown { name: format!("|{n}|²"), role: Role::Main, tone, values: run.frames[k].iter().map(|v| v.abs().powi(2)).collect() });
            shown.push(Shown { name: format!("{n} の実部"), role: Role::Aux, tone, values: run.frames[k].iter().map(|v| v.parts().0).collect() });
            shown.push(Shown { name: format!("{n} の虚部"), role: Role::Aux, tone: tone + p.unknowns.len() as u8, values: run.frames[k].iter().map(|v| v.parts().1).collect() });
        } else {
            shown.push(Shown { name: n, role: Role::Main, tone, values: run.frames[k].iter().map(|v| v.parts().0).collect() });
        }
    }
    let style = row.settings.text("show").unwrap_or(if row.flat { "curve" } else { "surface" });
    match style {
        "map" | "surface" if row.flat => {
            colour_map(row, &mut s, &shown, &xs, &times);
            if style == "surface" {
                s.note("3D 表示にすると、面 z = u(x, t) になります");
            }
        }
        "map" => colour_map(row, &mut s, &shown, &xs, &times),
        "surface" => {
            surface(row, &mut s, &shown, &xs, &times);
            curves(row, &mut s, &shown, &xs, &times);
        }
        _ => curves(row, &mut s, &shown, &xs, &times),
    }

    // 保つ量のグラフ
    let series = |i: usize| -> Vec<Series> { p.unknowns.iter().zip(&run.sums).map(|(u, v)| Series { name: pretty(&u.name), ys: v[i].clone() }).collect() };
    let of = if p.unknowns.len() == 1 { pretty(&p.unknowns[0].name) } else { "u".into() };
    let graph = |title: String, i: usize| MiniSeries { title, xs: times.clone(), series: series(i), log: [false; 2], follow: Follow::Frames };
    if T::COMPLEX {
        s.graphs = vec![graph(format!("∫|{of}|² dx"), 1)];
    } else {
        s.graphs = vec![graph(format!("∫{of} dx"), 0), graph(format!("∫{of}² dx"), 1)];
    }
    if let Some(f) = &mut s.frames {
        f.name = "t".into();
        f.texts = times.iter().map(|t| format!("t = {}", number(*t))).collect();
        f.times = times;
    }
    Ok(s)
}

/// ▶ で動く曲線（初めの形は薄く残す）。3D では、時刻の所 y = t に立つ曲線 (x, t, u)
fn curves(row: &Row, s: &mut Scene, shown: &[Shown], xs: &[f64], times: &[f64]) {
    let m = xs.len();
    let at = |x: f64, t: f64, u: f64| -> P3 { row.place(&if row.flat { [x, u, 0.0] } else { [x, t, u] }) };
    let mut tracks = Vec::new();
    for q in shown.iter().filter(|q| q.role == Role::Main) {
        let first: Vec<P3> = xs.iter().zip(&q.values).map(|(x, u)| at(*x, times[0], *u)).collect();
        s.line(Layer::new(Role::Faint, &first).tone(q.tone));
    }
    for q in shown {
        let first: Vec<P3> = xs.iter().zip(&q.values).map(|(x, u)| at(*x, times[0], *u)).collect();
        let layer = s.line(Layer::new(q.role, &first).tone(q.tone).named(if shown.len() > 1 { &q.name } else { "" }));
        let all = || q.values.chunks_exact(m).zip(times).flat_map(|(f, t)| xs.iter().zip(f).map(move |(x, u)| (*x, *t, *u)));
        // 高さだけが動くなら、渡す数は 1/3
        let upright = row.flat && at(1.0, 0.0, 1.0)[0] == at(1.0, 0.0, 0.0)[0];
        tracks.push(if upright {
            Track { target: Target::Lines(layer), part: Part::Axis(1), data: all().map(|(x, t, u)| at(x, t, u)[1]).collect() }
        } else {
            Track { target: Target::Lines(layer), part: Part::All, data: all().flat_map(|(x, t, u)| at(x, t, u)).collect() }
        });
    }
    s.frames = Some(Frames { times: times.to_vec(), tracks, ..Default::default() });
}

/// 時間を縦にした色の図（縦 = t）。▶ では、今の時刻の横線が上がる
fn colour_map(row: &Row, s: &mut Scene, shown: &[Shown], xs: &[f64], times: &[f64]) {
    let pick = (row.settings.number("which", 1.0).max(1.0) as usize).min(shown.len()) - 1;
    let q = &shown[pick];
    let m = xs.len();
    let (a, b, t0) = (xs[0], xs[m - 1], times[0]);
    let rows = times.len() - 1;
    if rows > 0 {
        let mut r = Raster::new(RasterKind::Value, [a, b, t0, times[rows]], m - 2, rows, 1);
        // マスの真ん中の時刻の値 = 前後のコマの平均
        r.data = (0..rows).flat_map(|j| (1..m - 1).map(move |i| (0.5 * (q.values[j * m + i] + q.values[(j + 1) * m + i])) as f32)).collect();
        s.cells = Some(Cells { raster: r, numbers: false, texts: Vec::new(), index: None });
    }
    let bar = |t: f64| [row.place(&[a, t, 0.0]), row.place(&[b, t, 0.0])];
    let line = s.line(Layer::new(Role::Aux, &bar(t0)));
    s.frames = Some(Frames {
        times: times.to_vec(),
        tracks: vec![Track { target: Target::Lines(line), part: Part::All, data: times.iter().flat_map(|t| bar(*t)).flatten().collect() }],
        ..Default::default()
    });
    s.note(format!("色は {} の値（縦が時刻 t）", q.name));
}

/// 面 z = u(x, t)（奥が時刻）
fn surface(row: &Row, s: &mut Scene, shown: &[Shown], xs: &[f64], times: &[f64]) {
    let m = xs.len();
    let every = |n: usize, most: usize| -> Vec<usize> {
        let step = n.div_ceil(most).max(1);
        (0..n - 1).step_by(step).chain(std::iter::once(n - 1)).collect()
    };
    let (is, js) = (every(m, 160), every(times.len(), 80));
    for q in shown.iter().filter(|q| q.role == Role::Main) {
        let at = |i: usize, j: usize| row.place(&[xs[i], times[j], q.values[j * m + i]]);
        let (mut pts, mut vals) = (Vec::new(), Vec::new());
        for w in js.windows(2) {
            for v in is.windows(2) {
                for (i, j) in [(v[0], w[0]), (v[1], w[0]), (v[1], w[1]), (v[0], w[0]), (v[1], w[1]), (v[0], w[1])] {
                    pts.push(at(i, j));
                    vals.push(q.values[j * m + i] as f32);
                }
            }
        }
        if !pts.is_empty() {
            s.fill(Layer::new(Role::Main, &pts).tone(q.tone).colored(vals, Palette::Value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(line: &str) -> Raw {
        read(line).unwrap_or_else(|| panic!("{line}"))
    }

    #[test]
    fn three_ways_to_write_a_derivative() {
        for line in [
            "u_(t)=u_(xx),u(x,0)=1",
            "@diff(t) u = @diff(x,2) u ,u(x,0)=1",
            "@diff(t) u= @diff(x) ^(2)u,u(x,0)=1",
            "@diff(t) u= @diff(xx) u,u(x,0)=1",
            "((∂u(x,t))/(∂t))=((∂^(2)u(x,t))/(∂x^(2))),u(x,0)=1",
            "u_(t)(x,t)=u_(xx)(x,t),u(x,0)=1",
        ] {
            let r = same(line);
            assert_eq!(r.names, ["u"], "{line}");
            assert!(r.spatial() && r.started(), "{line}: {r:?}");
        }
        assert_eq!(same("@diff(t) u = @diff(x,2) u +u,u(x,0)=1").equations, [("u_(t)".to_string(), "u_(xx) +u".to_string())]);
    }

    #[test]
    fn a_derivative_stops_at_the_symbol() {
        // ∂u/∂x · u は u_x u、∂/∂x (u²) と ∂/∂x uu_x は式の微分
        assert_eq!(named("@diff(x,1) u u", &["u".into()]), "u_(x) u");
        assert_eq!(named("@diff(x,1) u^(2)", &["u".into()]), "@diff(x,1) u^(2)");
        assert_eq!(named("@diff(x,1) uu_(x)", &["u".into()]), "@diff(x,1) uu_(x)");
        assert_eq!(named("-((1)/(2)) @diff(x,2) psi +V(x) psi", &["psi".into()]), "-((1)/(2)) {psi}_(xx) +V(x) {psi}");
        assert_eq!(named("sqrt(t)+t", &["t".into()]), "sqrt(t)+t");
    }

    #[test]
    fn sequences_are_not_taken() {
        // 式そのものの微分の等式は、今までの道（未知の関数ではない）
        for line in ["@diff(t) (e^(-t) sin x)= @diff(x,2) (e^(-t) sin x)", "@diff(t) sin(x+t)= @diff(x) sin(x+t)", "@diff(t) e^(t)= @diff(x) e^(t)", "@diff(t) u^(2)= @diff(x) u"] {
            assert!(read(line).is_none(), "{line}");
        }
        for line in ["u_(t)=1", "u_(n)=2u_(n-1)", "u_(t)=2u_(t-1)", "u_(t)=2u_(t-1),u_1=1", "F_(t)(x)=x^2", "y=x_(t)"] {
            assert!(read(line).is_none_or(|r| !r.started() && !r.spatial()), "{line}");
        }
    }

    #[test]
    fn conditions_are_read() {
        let names = ["u".to_string()];
        let c = |s: &str| condition(s, &names);
        assert_eq!(c("u_(t)(x,0)=x"), Condition::Start("u".into(), 1, "0".into(), "x".into()));
        assert_eq!(c("u_(x)( pi ,t)=0"), Condition::End("u".into(), true, "pi".into(), "0".into()));
        assert_eq!(c("u(0,t)=u(1,t)"), Condition::Periodic("0".into(), "1".into()));
        assert_eq!(c("0<=t<=2 pi"), Condition::Range('t', Some("0".into()), Some("2 pi".into())));
        assert_eq!(c("1>=x>=-1"), Condition::Range('x', Some("-1".into()), Some("1".into())));
        assert_eq!(c("x∈[0,3]"), Condition::Range('x', Some("0".into()), Some("3".into())));
        assert_eq!(c("u(0)=1"), Condition::Unknown("u(0)=1".into()));
        // 初めの形の中の不等号は、範囲でない
        assert!(matches!(c("u(x,0)= @cases(3, x<0; 1, x>=0)"), Condition::Start(..)));
    }

    #[test]
    fn numbers_are_short() {
        for (v, s) in [(0.0, "0"), (5.0, "5"), (std::f64::consts::PI, "3.142"), (-0.25, "−0.25"), (12345.0, "12345"), (2e-7, "2×10^−7"), (10.0, "10")] {
            assert_eq!(number(v), s);
        }
        assert_eq!((small(0.00031), small(0.0123), small(3.1e-6)), ("0.00031".into(), "0.012".into(), "3×10^−6".into()));
    }
}
