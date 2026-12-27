//! 流れに乗った微分: $(\mathbf u\cdot\nabla)T$・$\mathbf u\cdot\nabla T$（$T$ に時刻 $t$ があれば $\nabla$ は場所だけ）・
//! 物質微分 $\frac{DT}{Dt}=\frac{\partial T}{\partial t}+(\mathbf u\cdot\nabla)T$。
//!
//! 速度の場は、式の一覧で決めたもの（$\mathbf u(x,y,t)=(\dots)$・$\mathbf u(x,y)$・決まったベクトル）。$\frac{D}{Dt}$ には速度が
//! 書かれないので、$\mathbf u$・$\mathbf v$・$u$・$v$ のうち、場所の数だけ成分のあるものを使い、どれを使ったかを注に書く

use super::direction::{components, listed};
use super::{function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 微分する場: 引数の名前と、成分の式（数の場は 1 つ）
struct Field {
    args: Vec<String>,
    parts: Vec<String>,
    vector: bool,
}

impl Field {
    /// 場所の文字
    fn space(&self) -> Vec<&String> {
        self.args.iter().filter(|a| *a != "t").collect()
    }
}

fn field(sheet: &Sheet, name: &str) -> Option<Field> {
    let (args, right) = function(sheet, name)?;
    let s = Scan::new(&right)?;
    let last = s.len_tokens().checked_sub(1)?;
    let parts = if s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last) { s.arguments(0, last) } else { vec![right.clone()] };
    let vector = parts.len() > 1;
    let call = |k: usize| if vector { format!("({})", parts[k]) } else { format!("{}({})", crate::views::written(name), args.join(",")) };
    Some(Field { parts: (0..parts.len()).map(call).collect(), args: args.clone(), vector })
}

/// 速度の成分（`args` の文字の式）。`name` は場か、決まったベクトルの名前
fn velocity(sheet: &Sheet, name: &str, args: &[String], n: usize) -> Option<Vec<String>> {
    if let Some(u) = field(sheet, name) {
        // 引数の名前が違う場は、並びが読めないので使わない
        return ((u.vector || n == 1) && u.parts.len() == n && u.args.iter().all(|a| args.contains(a))).then_some(u.parts);
    }
    taken(sheet, name).then(|| components(&[crate::views::written(name)], n, sheet))?
}

/// $\sum_i u_i\,\partial_ig$（時刻もあれば $\partial_tg$ も）を成分ごとに
fn carried(f: &Field, u: &[String], time: bool) -> String {
    let one = |g: &String| {
        let mut terms: Vec<String> = if time && f.args.iter().any(|a| a == "t") { vec![format!("(@diff(t) {g})")] } else { Vec::new() };
        terms.extend(f.space().iter().zip(u).map(|(x, u)| format!("({u})*(@diff({x}) {g})")));
        format!("({})", terms.join("+"))
    };
    let all: Vec<String> = f.parts.iter().map(one).collect();
    if f.vector { format!("({})", all.join(",")) } else { all[0].clone() }
}

/// 場の名前（字句 `k`）と、後ろの点 `(1,2,3)`。終わりの字句も
fn target(s: &Scan, k: usize, sheet: &Sheet) -> Option<(Field, Option<Vec<String>>, usize)> {
    let Tok::Var(name) = s.tok(k)? else { return None };
    let f = field(sheet, name)?;
    if s.tok(k + 1) != Some(&Tok::LParen) {
        return Some((f, None, k));
    }
    let e = s.close(k + 1)?;
    let at = components(&s.arguments(k + 1, e), f.args.len(), sheet)?;
    Some((f, Some(at), e))
}

/// 点での値
fn placed(text: String, f: &Field, at: Option<Vec<String>>) -> String {
    let Some(at) = at.filter(|a| a.iter().zip(&f.args).any(|(a, n)| a.trim() != n)) else { return text };
    let point: String = f.args.iter().zip(&at).map(|(n, a)| format!(",{n},{a}")).collect();
    // 組は成分ごとに
    if f.vector {
        if let Some(parts) = listed(&text, f.parts.len()) {
            return format!("({})", parts.iter().map(|p| format!("@at({p}{point})")).collect::<Vec<_>>().join(","));
        }
    }
    format!("@at({text}{point})")
}

/// 速度の名前（注に書く形も）を決めて、物質微分の式に
fn material(f: &Field, own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    let n = f.space().len();
    let known: Vec<(&str, Vec<String>)> = ["vec_u", "vec_v", "u", "v"].into_iter().filter_map(|u| Some((u, velocity(sheet, u, &f.args, n)?))).collect();
    let picked = match known.as_slice() {
        [one] => one,
        [] => return Err(format!("D/Dt の速度の場が決まっていません。\\mathbf u({}) = (…) のように、成分が {n} つの行を足してください", f.args.join(", "))),
        // 速度そのものの D𝐯/Dt は、その速度で運ぶ
        many => many.iter().find(|k| k.0 == own).ok_or_else(|| "D/Dt の速度の場が 1 つに決まりません（u と v の両方があります）。∂T/∂t + (u·∇)T の形で書いてください".to_string())?,
    };
    let shown = crate::expand::screen_name(picked.0);
    let note = format!("D/Dt は、速度 {shown} で運ばれる点から見た変わり方 ∂/∂t + ({shown}·∇) と読みました");
    if !notes.contains(&note) {
        notes.push(note);
    }
    Ok(carried(f, &picked.1, true))
}

/// 字句 `k` から、`((DT)/(Dt))`・`((D)/(Dt)) T` の: 場の字句・分数の終わり
fn ratio(s: &Scan, k: usize) -> Option<(usize, usize)> {
    let is = |j: usize, n: &str| matches!(s.tok(j), Some(Tok::Var(v)) if v == n);
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && is(k + 2, "D")).then_some(())?;
    let top = s.close(k + 1)?;
    let below = top + 2;
    (s.tok(top + 1) == Some(&Tok::Slash) && s.tok(below) == Some(&Tok::LParen) && is(below + 1, "D") && is(below + 2, "t") && s.tok(below + 3) == Some(&Tok::RParen)).then_some(())?;
    let end = s.close(k).filter(|&e| e == below + 4)?;
    match top - k {
        // D だけ: 場は右
        3 => Some((end + 1, end)),
        4 => Some((k + 3, end)),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let (nabla, big) = (line.contains("@grad"), (line.contains("(Dt)") || line.contains("(D t)")) && !taken(sheet, "D"));
    if !nabla && !big {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let grad = |j: usize| matches!(s.tok(j), Some(Tok::Op(o)) if o == "grad");
    while k < s.len_tokens() {
        let mut put = |text: String, to: usize| {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&text);
            from = s.end(to);
        };
        if let Some((at, end)) = big.then(|| ratio(&s, k)).flatten() {
            if let (Some(Tok::Var(own)), Some((f, _, to))) = (s.tok(at), target(&s, at, sheet)) {
                let text = material(&f, own, sheet, notes)?;
                // DT/Dt (1,2,3) の点は、分数の後ろ
                let (point, to) = if at > end {
                    (target(&s, at, sheet).and_then(|t| t.1), to)
                } else if s.tok(end + 1) == Some(&Tok::LParen) {
                    match s.close(end + 1).and_then(|e| Some((components(&s.arguments(end + 1, e), f.args.len(), sheet)?, e))) {
                        Some((p, e)) => (Some(p), e),
                        None => (None, end),
                    }
                } else {
                    (None, end)
                };
                put(placed(text, &f, point), to);
                k = to + 1;
                continue;
            }
        }
        // (u·∇)T と、時刻のある T の u·∇T
        if let (true, Some(Tok::Var(u))) = (nabla, s.tok(k)) {
            let call = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1)).flatten();
            let after = call.map_or(k + 1, |e| e + 1);
            if s.tok(after) == Some(&Tok::Star) && grad(after + 1) {
                let closed = k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(after + 2) == Some(&Tok::RParen);
                let t = target(&s, if closed { after + 3 } else { after + 2 }, sheet);
                if let Some((f, at, to)) = t {
                    let timed = f.args.iter().any(|a| a == "t");
                    let v = velocity(sheet, u, &f.args, f.space().len());
                    if let Some(v) = v.filter(|_| closed || timed || f.vector) {
                        let text = placed(carried(&f, &v, false), &f, at);
                        if closed {
                            out.push_str(&s.chars(from, s.start(k - 1)));
                            out.push_str(&text);
                            from = s.end(to);
                        } else {
                            put(text, to);
                        }
                        k = to + 1;
                        continue;
                    }
                }
            }
        }
        k += 1;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

/// 時刻のある場の微分を足し引きしただけの式 $\frac{\partial f}{\partial t}+x\frac{\partial f}{\partial x}$（等式でない行）の、引数を省いた関数の名前に引数を付ける。
/// 時刻は図の座標でないので、式のまま計算した答えにする
pub(super) fn timed(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@diff(t)") || line.contains(|c| "=<>≤≥≠∈⦃∣⇔⇒∧∨¬;".contains(c)) {
        return None;
    }
    let s = Scan::new(line).filter(|s| !s.outside(|t| *t == Tok::Comma))?;
    let bare = |k: usize| matches!(s.tok(k), Some(Tok::Var(f)) if !matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)) && function(sheet, f).is_some_and(|(a, _)| a.len() > 2 && a.iter().any(|a| a == "t")));
    let any = (0..s.len_tokens()).any(|k| bare(k) && k > 0 && s.tok(k - 1) == Some(&Tok::RParen));
    any.then(|| super::ratio::called(line, "x", sheet)).flatten()
}

/// 等式の両辺が、時刻のある場の式か（$\frac{Df}{Dt}=x$ は、曲線でなく、どの点・時刻でも成り立つかの文）
pub(super) fn in_time(line: &str, sheet: &Sheet) -> bool {
    line.contains('=') && Scan::new(line).is_some_and(|s| s.names().iter().any(|n| function(sheet, n).is_some_and(|(a, _)| a.len() > 1 && a.iter().any(|a| a == "t"))))
}
