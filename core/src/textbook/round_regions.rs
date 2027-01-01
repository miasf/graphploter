//! 半径が文字の円・円板・球面・球の上の積分: $C\colon x^2+y^2=a^2$ の下の $\oint_C-y\,dx+x\,dy=2\pi a^2$、$S\colon x^2+y^2+z^2=R^2$ の下の $\iint_S dS=4\pi R^2$・
//! $\iint_S\mathbf F\cdot\mathbf n\,dS$、$V\colon x^2+y^2+z^2\le R^2$ の下の $\iiint_V dV=\frac43\pi R^3$。
//!
//! - 境界の積分は [`super::boundary_theorems`] と同じ定理で中の積分に直し、中身（$x,y,z$ の多項式）を項ごとに積分する:
//!   $\int_{|x|\le R}x^ay^bz^c=\frac{R^{a+b+c+n}}{a+b+c+n}\,\sigma(a,b,c)$、球面の上は $R^{a+b+c+n-1}\sigma(a,b,c)$。$\sigma$ は単位円・単位球面の上の積分で、
//!   どれかが奇数なら 0、ほかは $\frac{2\,\Gamma(\frac{a+1}2)\Gamma(\frac{b+1}2)\cdots}{\Gamma(\frac{a+b+c+n}2)}$
//! - 半径の文字は正の数。スライダーか行で値が決まっていれば、今までの道で計算する。曲線の向きは反時計回り、面の向きは外向き

use super::boundary_theorems::{terms, Kind, World};
use super::motions::{judged, Ask};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::assume::{Assumptions, Props};
use crate::exact::term::{add, mul, neg, pow, sub, Atom, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::views::set_of_sets::{bare, matching};
use crate::views::unwritten;

/// 中心が原点の丸い領域: 名前・次元・境界だけか・半径の文
struct Round {
    name: String,
    solid: bool,
    hollow: bool,
    radius: String,
}

/// 行 `C= ⦃(x,y)∣x^(2)+y^(2)=a^(2)⦄`。半径に、値の決まっていない文字のあるものだけ
fn round(line: &str, sheet: &Sheet) -> Option<Round> {
    let (name, set) = line.split_once('=')?;
    let body = set.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (_, rule) = body.split_once('∣')?;
    let t: String = rule.chars().filter(|c| !c.is_whitespace()).collect();
    let (rest, solid) = match t.strip_prefix("x^(2)+y^(2)+z^(2)") {
        Some(r) => (r, true),
        None => (t.strip_prefix("x^(2)+y^(2)")?, false),
    };
    let (right, hollow) = match rest.strip_prefix("<=").or_else(|| rest.strip_prefix('≤')) {
        Some(r) => (r, false),
        None => (rest.strip_prefix('=')?, true),
    };
    let radius = right.strip_suffix("^(2)").filter(|r| Scan::new(r).is_some_and(|s| s.len_tokens() == 1))?;
    let letter = unwritten(radius);
    let open = !sheet.params.contains_key(&letter) && !crate::derivatives::taken(sheet, &letter) && !letter.starts_with(|c: char| c.is_ascii_digit());
    (open && !matches!(letter.as_str(), "x" | "y" | "z" | "t")).then(|| Round { name: unwritten(name.trim()), solid, hollow, radius: letter })
}

/// $\Gamma(\frac k2)$（$k\ge1$）
fn gamma_half(k: i64) -> Term {
    let mut out = if k % 2 == 0 { vec![] } else { vec![pow(Term::Atom(Atom::Pi), Term::rat(1, 2))] };
    let mut at = if k % 2 == 0 { 2 } else { 1 };
    while at < k {
        out.push(Term::rat(at, 2));
        at += 2;
    }
    mul(out.into_iter().chain([Term::one()]).collect())
}

/// 多項式の、半径 `r` の球（`shell` なら球面）の上の積分
fn integrated(t: &Term, solid: bool, shell: bool, r: &Term) -> Option<Term> {
    use crate::exact::solve::poly_in;
    let axes: &[&str] = if solid { &["x", "y", "z"] } else { &["x", "y"] };
    let mut parts: Vec<(Vec<i64>, Term)> = vec![(Vec::new(), crate::exact::commands::expand(t))];
    for a in axes {
        parts = parts.into_iter().map(|(p, t)| {
            Some(poly_in(&t, a)?.into_iter().enumerate().map(|(k, c)| (p.iter().copied().chain([k as i64]).collect::<Vec<i64>>(), c)).collect::<Vec<_>>())
        }).collect::<Option<Vec<_>>>()?.into_iter().flatten().collect();
    }
    let n = axes.len() as i64;
    let mut out = Vec::new();
    for (p, c) in parts {
        if c.is_zero() || p.iter().any(|k| k % 2 != 0) {
            continue;
        }
        let total: i64 = p.iter().sum::<i64>() + n;
        let sigma = mul(std::iter::once(Term::int(2)).chain(p.iter().map(|k| gamma_half(k + 1))).chain([pow(gamma_half(total), Term::int(-1))]).collect());
        let size = if shell { pow(r.clone(), Term::int(total - 1)) } else { mul(vec![pow(r.clone(), Term::int(total)), Term::rat(1, total as u64)]) };
        out.push(mul(vec![c, sigma, size]));
    }
    Some(add(out))
}

struct Rounds<'a> {
    sheet: &'a Sheet<'a>,
    line: &'a str,
    all: Vec<Round>,
}

impl Rounds<'_> {
    /// 場と座標の式の値
    fn value(&self, text: &str, flat: bool) -> Option<Term> {
        let claim = format!("{text}=0");
        let v = judged(&Ask { row: self.line, before: super::boundary_theorems::UNITS.iter().filter(|u| claim.contains(u.0)).map(|u| u.1.to_string()).collect(), claims: vec![claim], poisson: false, space: true, flat, alone: true, raw: true }, self.sheet)?;
        if let [t] = v.gaps.as_slice() { Some(t.clone()) } else { None }
    }

    fn side(&self, text: &str) -> Option<Term> {
        let mut out = Vec::new();
        for (plus, t) in terms(bare(text)) {
            let v = match t.find("@intset(") {
                None => self.value(&t, false)?,
                Some(at) if t[..at].matches('(').count() > t[..at].matches(')').count() => {
                    // (1/2)(∮…−∮…) の外の係数
                    let mut depth = 0i32;
                    let open = t[..at].char_indices().find(|(k, c)| {
                        depth += i32::from(*c == '(') - i32::from(*c == ')');
                        *c == '(' && matching(&t[*k..]).is_some_and(|e| k + e > at)
                    })?.0;
                    let end = open + matching(&t[open..])?;
                    if !t[end + 1..].trim().is_empty() {
                        return None;
                    }
                    mul(vec![self.factor(&t[..open])?, self.side(&t[open..=end])?])
                }
                Some(at) => {
                    let open = at + "@intset".len();
                    let end = open + matching(&t[open..])?;
                    let rest = t[end + 1..].trim_start();
                    let last = matching(rest).filter(|_| rest.starts_with('('))?;
                    if !rest[last + 1..].trim().is_empty() {
                        return None;
                    }
                    mul(vec![self.factor(&t[..at])?, self.integral(&t[open + 1..end], bare(&rest[..=last]))?])
                }
            };
            out.push(if plus { v } else { neg(v) });
        }
        Some(add(out))
    }

    fn factor(&self, before: &str) -> Option<Term> {
        let t = before.trim().trim_end_matches('*');
        if t.is_empty() { Some(Term::one()) } else { self.value(t, false) }
    }

    fn integral(&self, inside: &str, body: &str) -> Option<Term> {
        let (place, marks) = inside.rsplit_once(';')?;
        let region = place.rsplit_once('∈')?.1.trim();
        let edge = region.strip_prefix("∂(").and_then(|r| r.strip_suffix(')')).or_else(|| region.strip_prefix('∂'));
        let name = unwritten(edge.unwrap_or(region).trim());
        let r = self.all.iter().find(|r| r.name == name)?;
        // 円板・球の ∂ か、円・球面
        if edge.is_some() == r.hollow && edge.is_some() {
            return None;
        }
        let border = edge.is_some() || r.hollow;
        let radius = Term::Sym(r.radius.clone());
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        let normal = body.contains("{vec_n}") || body.contains("@diff(n)");
        // 円・球面の上の、向きの無い積分
        if border && !normal && matches!((r.solid, marks.as_slice()), (false, ["{d_s}"]) | (true, ["{d_S}"])) {
            let on = self.value(&format!("({body})"), false)?;
            return integrated(&on, r.solid, true, &radius);
        }
        let mut w = World::new(self.sheet, self.line, !r.solid);
        let marks = match (r.solid, marks.as_slice()) {
            // 平面の上の ∮F·dr は P dx+Q dy
            (false, ["{vec}", "{d_r}" | "{d_s}"]) => {
                let curl = self.value(&format!("((@rot ({body}))*(0,0,1))"), false)?;
                return border.then(|| integrated(&curl, false, false, &radius)).flatten();
            }
            (_, m) => m.join(","),
        };
        let (kind, text) = w.opened(border, &marks, body)?;
        if (kind == Kind::Volume) != r.solid || kind == Kind::Flux {
            return None;
        }
        integrated(&self.value(&text, !r.solid)?, r.solid, false, &radius)
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains("@intset(") || line.matches('=').count() != 1 || line.contains(['⇒', '⇔', '∨', '∧', '¬', '≠', '<', '>', '≤', '≥', '⦃', '[', '∪', '∩', '∖']) {
        return Ok(None);
    }
    let all: Vec<Round> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).filter_map(|l| round(l, sheet)).collect();
    if all.is_empty() {
        return Ok(None);
    }
    Ok(crate::expand::isolated(|| told(line, sheet, all, notes)))
}

fn told(line: &str, sheet: &Sheet, all: Vec<Round>, notes: &mut Vec<String>) -> Option<String> {
    let (l, r) = line.split_once('=')?;
    let w = Rounds { sheet, line, all };
    let gap = sub(w.side(l)?, w.side(r)?);
    let mut assume = Assumptions::default();
    w.all.iter().for_each(|r| {
        assume.set(&r.radius, Props::POSITIVE.closed());
    });
    let names: Vec<String> = w.all.iter().filter(|r| line.contains(&r.name)).map(|r| crate::expand::screen_name(&r.radius)).collect();
    let plain = crate::exact::commands::expand(&gap);
    let kind = match if plain.is_zero() { Zero::Always(false) } else { vanish::decide(&plain, &assume, &[], sheet.params) } {
        Zero::Always(_) => "成り立つ（真）。積分を文字のまま計算した式が、もう片方と同じです".to_string(),
        Zero::Never(p, d) => format!("成り立たない（偽）。反例: {} で 左 − 右 = {}", vanish::point_text(&p), crate::critical::num_text(d)),
        Zero::Unknown => return None,
    };
    notes.push(format!("{} は正の数、円の向きは反時計回り、球面の向きは外向きと読みました", names.join("・")));
    crate::derivatives::remember(w.all.iter().map(|r| r.name.clone()).collect());
    Some(answer(Answer { kind, latex: String::new() }))
}
