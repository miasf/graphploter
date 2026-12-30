//! 道に沿って続けた 1 つの根 $W(t)$ を、定義の式のまま読む行: $W(t)^2=\gamma(t),\ W(0)=1$ と $W(2\pi)=-1$。
//!
//! $\operatorname{Mon}(\gamma)$（[`super::circuits`]）と同じ追跡（[`super::track`]。区間の計算で取り違えの無いことを確かめる）で、始めの値の根を 1 本だけ続ける。
//! 条件は同じ行の後ろか、別の行。終わりの値は小数の近似なので、等しいと言うのは「書いた値が、終わりの点での方程式の根で、いちばん近い根がそれ」のとき

use num_complex::Complex64 as C;

use super::track::{self, Kind, Part, Walk};
use super::{complex, parts_of, shown, told, Filled, World};
use crate::complex_rows::{said, Page, Told};
use crate::parser::{BinOp, Expr, Tok};
use crate::views::complex_cuts::{keep, Drawn, Picture};
use crate::views::set_of_sets::{matching, split};

/// 方程式の中の $W(t)$ に替えて置く文字
const HELD: &str = "{liftedroot}";
const NAME: &str = "liftedroot";
/// ほかの機能の行の字
const FOREIGN: [char; 9] = ['@', '⦃', '∈', '\'', '⟦', '<', '>', '≠', '∣'];

struct Lift {
    line: String,
    name: String,
    time: String,
    whole: Expr,
    /// 始めの t と値
    start: (f64, C),
    lines: Vec<String>,
}

/// 文の中の `W(引数)` の、文字の位置と引数
fn calls<'t>(text: &'t str, name: &str) -> Vec<(std::ops::Range<usize>, &'t str)> {
    let mut out = Vec::new();
    for (k, _) in text.match_indices(name) {
        let before = text[..k].chars().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '{' | '_' | '@')) {
            continue;
        }
        let rest = &text[k + name.len()..];
        let open = rest.len() - rest.trim_start().len();
        if let Some(e) = matching(&rest[open..]).filter(|_| rest[open..].starts_with('(')) {
            out.push((k..k + name.len() + open + e + 1, rest[open + 1..open + e].trim()));
        }
    }
    out
}

fn value(page: &Page, text: &str) -> Option<C> {
    page.with(text, |t| crate::equation::eval_constant_complex(t, page.params).map_err(|e| e.to_string())).ok().filter(|c| c.is_finite())
}

/// 条件 `W(0)=1`
fn condition(page: &Page, text: &str, name: &str) -> Option<(f64, C)> {
    let [l, r] = split(text, |c| c == '=')[..] else { return None };
    let at = calls(l, name);
    let [(range, a)] = &at[..] else { return None };
    if *range != (0..l.len()) {
        return None;
    }
    let a = value(page, a).filter(|a| a.im == 0.0)?;
    Some((a.re, value(page, r)?))
}

/// 行が、続けた根を決める方程式なら
fn lift(page: &Page, world: &World, line: &str) -> Option<Lift> {
    if line.contains(FOREIGN) || !line.contains('(') {
        return None;
    }
    let parts = parts_of(line);
    let (first, rest) = parts.split_first()?;
    // 1 文字の名前と、1 文字の引数の呼び出し
    let s = crate::generic::Scan::new(first)?;
    let (name, time) = (0..s.len_tokens()).find_map(|k| match (s.tok(k)?, s.tok(k + 1)?, s.tok(k + 2)?, s.tok(k + 3)?) {
        (Tok::Var(n), Tok::LParen, Tok::Var(t), Tok::RParen) if n.chars().count() == 1 && !page.params.contains_key(n) && page.function(n).is_none() && !page.params.contains_key(t) => Some((n.clone(), t.clone())),
        _ => None,
    })?;
    let mut text = first.clone();
    let own = calls(first, &name);
    if own.iter().any(|c| c.1 != time) {
        return None;
    }
    for (r, _) in own.iter().rev() {
        text.replace_range(r.clone(), HELD);
    }
    let (l, r) = super::equation(&text)?;
    // W(t)=… は、関数の定義
    if [l, r].iter().any(|t| t.trim() == HELD) {
        return None;
    }
    let whole = Expr::Bin(BinOp::Sub, Box::new(super::parse(l)?), Box::new(super::parse(r)?));
    let mut filled = Filled::default();
    let (whole, free) = world.open(&world.fill(&whole, &[], "", &mut Vec::new(), &mut filled)?)?;
    if !free.iter().any(|n| n == NAME) || free.iter().any(|n| *n != NAME && *n != time) {
        return None;
    }
    let near = rest.iter().find_map(|t| condition(page, t, &name)).map(|c| (c, None));
    // 値の行が 2 つ以上なら、始めの値は t = 0 にいちばん近い行（ほかは、続けた値の主張）
    let (start, from) = near.or_else(|| page.lines.iter().filter(|l| *l != line).filter_map(|l| condition(page, l, &name).map(|c| (c, Some(l.clone())))).min_by(|a, b| a.0.0.abs().total_cmp(&b.0.0.abs())))?;
    Some(Lift { line: line.into(), name, time, whole, start, lines: from.into_iter().collect() })
}

impl Lift {
    /// `to` まで続けた値と、そこの根の全部・通った点
    fn carry(&self, world: &World, to: f64) -> Result<(C, Vec<C>, Vec<C>), String> {
        let (w, t) = (shown(&self.name), shown(&self.time));
        let (from, first) = self.start;
        let bad = || format!("{w}({t}) の方程式の係数を計算できません");
        let end = if to == from { from + 1.0 } else { to };
        let part = Part::new(&self.whole, NAME, &self.time, world.params, from, end).ok_or_else(bad)?;
        let d = track::degree(std::slice::from_ref(&part));
        if d == 0 {
            return Err(bad());
        }
        let part = part.up_to(d);
        let roots = track::roots(&part.at_time(from), None).ok_or_else(bad)?;
        let size = 1.0 + first.norm();
        let k = (0..roots.len()).min_by(|a, b| (roots[*a] - first).norm().total_cmp(&(roots[*b] - first).norm())).ok_or_else(bad)?;
        if (roots[k] - first).norm() > 1e-7 * size {
            return Err(format!("{w}({}) = {} は、{t} = {} での方程式を満たしません（根は {}）", super::number(from), complex(first, size), super::number(from), roots.iter().map(|r| complex(*r, 1.0 + r.norm())).collect::<Vec<_>>().join(", ")));
        }
        if to == from {
            return Ok((roots[k], roots.clone(), vec![roots[k]]));
        }
        let mut walk = Walk::default();
        walk.run(std::slice::from_ref(&part), || false);
        if let Some(s) = walk.stops.first() {
            return Err(match s.kind {
                Kind::Merge(z) => format!("{t} {} で根が重なる（{w} = {}）ので、その先の {w}({t}) は 1 つに決まりません", told(s.t), complex(z, 1.0 + z.norm())),
                Kind::Lead => format!("{t} {} で根が無限遠へ行くので、その先を続けられません", told(s.t)),
                Kind::Pole | Kind::Jump => format!("{t} {} で係数が飛ぶか無限大になるので、その先を続けられません", told(s.t)),
                Kind::Unsure => format!("{t} {} の近くで根が近づきすぎて、どちらがどちらかを確かめられません", told(s.t)),
            });
        }
        if walk.sampled {
            return Err(format!("係数の動く幅を区間の計算で押さえられない関数があるので、{w}({t}) を言い切れません"));
        }
        let (a, b) = (walk.samples.first().ok_or_else(bad)?, walk.samples.last().ok_or_else(bad)?);
        let k = (0..a.z.len()).min_by(|p, q| (a.z[*p] - first).norm().total_cmp(&(a.z[*q] - first).norm())).ok_or_else(bad)?;
        Ok((b.z[k], b.z.clone(), walk.samples.iter().map(|s| s.z[k]).collect()))
    }
}

/// `W(t)^(2)=…` の形の等式の、`W`
fn power_of(line: &str) -> Option<String> {
    if !line.contains('=') || line.contains(FOREIGN) {
        return None;
    }
    let s = crate::generic::Scan::new(line)?;
    (0..s.len_tokens()).find_map(|k| match (s.tok(k)?, s.tok(k + 1)?, s.tok(k + 2)?, s.tok(k + 3)?, s.tok(k + 4)) {
        (Tok::Var(n), Tok::LParen, Tok::Var(_), Tok::RParen, Some(Tok::Caret)) if n.chars().count() == 1 => Some(n.clone()),
        _ => None,
    })
}

/// 行のどこかの項が、数での値の条件 `W(0)=…` か
fn starts(line: &str, name: &str) -> bool {
    !line.contains(FOREIGN) && parts_of(line).iter().any(|p| {
        let Some((l, _)) = p.split_once('=') else { return false };
        matches!(&calls(l.trim(), name)[..], [(r, a)] if *r == (0..l.trim().len()) && crate::generic::Scan::new(a).is_some_and(|s| s.names().is_empty()))
    })
}

/// 1 行目が、続けた根 `name` の行（方程式の行か、値の行 `W(2π)=-1`）か。`text` は、行と一覧の定義
pub(crate) fn names_root(text: &str, name: &str) -> bool {
    let Some(line) = text.lines().next().filter(|l| l.contains(name)) else { return false };
    let shaped = |l: &str| power_of(l).is_some_and(|n| n == name) && text.lines().any(|m| starts(m, name));
    if !text.lines().any(shaped) {
        return false;
    }
    let left = line.split(['=', '≠']).next().unwrap_or(line).trim();
    shaped(line) || matches!(&calls(left, name)[..], [(r, _)] if *r == (0..left.len()))
}

/// 続けた根の行の答え
pub(crate) fn row(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    // 早い帰り道: W(t)^2=… と W(0)=… の形が、どこにも無い（一覧の定義を開き直すのは、ほかの段の覚え書きも消すので、要るときだけ）
    let shaped = |l: &String| power_of(l).is_some_and(|n| page.lines.iter().chain([&line.to_string()]).any(|m| starts(m, &n)));
    if line.contains(['⦃', '∣', '\n']) || !line.contains('(') || !page.lines.iter().any(shaped) {
        return None;
    }
    // 値の行 W(2π)=-1・方程式の行を除いた一覧の定義の中で（γ(t) を、文字の積でなく関数の値と読む）
    let plain = super::circuits::definitions(page, |l| !shaped(&l.to_string()) && l.trim() != line);
    let found = plain.with("0", |_| Ok(answer(page, line, &shaped)));
    found.unwrap_or(None)
}

fn answer(page: &Page, line: &str, shaped: &dyn Fn(&String) -> bool) -> Option<Result<(String, Told), String>> {
    {
        let world = World { lines: page.lines.iter().map(String::as_str).collect(), params: page.params };
        let found: Vec<Lift> = page.lines.iter().filter(|l| shaped(l)).filter_map(|l| lift(page, &world, l)).collect();
        let mut told = Told::default();
        let sliders = |l: &Lift, told: &mut Told| {
            l.lines.iter().chain([&l.line]).for_each(|t| told.uses(crate::views::complex_cuts::uses(page, t)));
        };
        let from = |l: &Lift| format!("{}({}) = {}", shown(&l.name), super::number(l.start.0), complex(l.start.1, 1.0 + l.start.1.norm()));
        // 方程式の行そのもの
        if let Some(l) = found.iter().find(|l| l.line == line) {
            sliders(l, &mut told);
            let (w, t) = (shown(&l.name), shown(&l.time));
            let to = world.span(&l.time, &[]).map_or(l.start.0 + std::f64::consts::TAU, |s| s.1);
            let (end, _, path) = match l.carry(&world, to) {
                Ok(x) => x,
                Err(e) => return Some(Err(e)),
            };
            let picture = Picture { lines: vec![(format!("{w}({t})"), path.iter().map(|z| vec![z.re, z.im]).collect())], marks: vec![("始めの値".into(), vec![l.start.1.re, l.start.1.im])], ..Picture::default() };
            let kind = format!("{} から道に沿って続けた {w}({t})", from(l));
            let notes = vec![format!("{w}({}) ≈ {}（図は {w} の平面で、{} ≤ {t} ≤ {}）", super::number(to), crate::complex_rows::short(end), super::number(l.start.0), super::number(to))];
            return Some(Ok((keep(Drawn { kind, notes, uses: told.names.clone(), picture }), told)));
        }
        let l = found.iter().find(|l| !calls(line, &l.name).is_empty())?;
        // 条件だけの行
        if l.lines.iter().any(|c| c == line) {
            return Some(Ok((said(format!("{}({}) の始めの値", shown(&l.name), shown(&l.time)), String::new()), told)));
        }
        let sides = split(line, |c| matches!(c, '=' | '≠'));
        let at = calls(sides[0], &l.name);
        let [(range, a)] = &at[..] else { return None };
        if *range != (0..sides[0].len()) || sides.len() > 2 {
            return None;
        }
        let to = value(page, a).filter(|a| a.im == 0.0)?.re;
        let (end, roots, _) = match l.carry(&world, to) {
            Ok(x) => x,
            Err(e) => return Some(Err(e)),
        };
        sliders(l, &mut told);
        told.note(format!("{} から、根を取り違えないことを区間の計算で確かめて続けました", from(l)));
        let face = format!("{}({}) ≈ {}", shown(&l.name), super::number(to), crate::complex_rows::short(end));
        let Some(right) = sides.get(1) else { return Some(Ok((said(face, String::new()), told))) };
        let c = value(page, right)?;
        let size = 1.0 + c.norm();
        // 書いた値にいちばん近い根が、続けた根か
        let nearest = roots.iter().copied().min_by(|a, b| (a - c).norm().total_cmp(&(b - c).norm()))?;
        let equal = if (nearest - c).norm() > 1e-6 * size {
            false
        } else if (nearest - c).norm() > 1e-9 * size {
            return Some(Ok((said(format!("真偽は決められません（{face}。近似の値の差が小さすぎます）"), String::new()), told)));
        } else {
            nearest == end
        };
        let kind = if equal != line.contains('≠') { "成り立つ（真）" } else { "成り立たない（偽）" };
        Some(Ok((said(format!("{kind}（{face}）"), String::new()), told)))
    }
}
