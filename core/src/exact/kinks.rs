//! 折れ目のある関数の導関数（文書 33）: $\frac d{dx}|x|$・$\frac d{dx}\max(x,x^2)$ の、区間ごとの式と、微分できない点。
//!
//! 1. 絶対値の中身・$\max$ と $\min$ の引数の差が 0 になる点を、方程式の道（[`super::solve`]）で全部求める
//! 2. 点と点の間では符号が変わらないので、間の 1 点の符号で、絶対値・$\max$・$\min$ の無い式に直して微分する
//! 3. 点の左と右の式の、値と微分の値を比べる。同じなら、その点でも微分できる。違えば、左右の微分係数を注に書く
//!
//! 点を全部は求められない式（$|\sin x|$ のように限りなく続くもの）は、式の表と注を出さない

use super::diff::{diff, subst, subst_checked};
use super::latex::{to_latex, Style};
use super::num::{Int, Rat};
use super::solve::{contains, solve_zero};
use super::term::{call, mul, neg, sub, Term};
use super::{ball, values, Budget};
use crate::functions::Func;

/// 点の数の上限
const MAX: usize = 12;

/// 入れ子の $\max(\max(a,b),c)$ は、引数を並べた $\max(a,b,c)$ に（差を、絶対値などの無い式で解けるように）
fn flat(f: Func, a: &[Term]) -> Vec<Term> {
    let same = |t: &Term| matches!(t, Term::Fn(g, _) if *g == f && matches!(f, Func::Max | Func::Min));
    a.iter().flat_map(|t| if let (true, Term::Fn(_, v)) = (same(t), t) { flat(f, v) } else { vec![t.clone()] }).collect()
}

/// 折れ目の候補の式（0 になる点が候補）
fn switches(t: &Term, x: &str, out: &mut Vec<Term>) {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => {}
        Term::Fn(f, a) => {
            a.iter().for_each(|u| switches(u, x, out));
            match f {
                Func::Abs if a.len() == 1 => out.push(a[0].clone()),
                Func::Max | Func::Min => {
                    let a = &flat(*f, a);
                    for i in 0..a.len() {
                        out.extend(a[..i].iter().map(|b| sub(a[i].clone(), b.clone())));
                    }
                }
                _ => {}
            }
        }
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().for_each(|u| switches(u, x, out)),
        Term::Pow(b, e) => {
            switches(b, x, out);
            switches(e, x, out);
        }
    }
}

/// 点 `at` のある区間での、絶対値・max・min の無い式
fn opened(t: &Term, x: &str, at: &Term) -> Option<Term> {
    let all = |v: &[Term]| v.iter().map(|u| opened(u, x, at)).collect::<Option<Vec<_>>>();
    Some(match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(v) => super::term::add(all(v)?),
        Term::Mul(v) => mul(all(v)?),
        Term::Pow(b, e) => super::term::pow(opened(b, x, at)?, opened(e, x, at)?),
        Term::Fn(f, a) => {
            let here = |u: &Term| subst_checked(u, x, at).ok();
            let v = all(&flat(*f, a))?;
            match f {
                Func::Abs if v.len() == 1 => if values::real_sign(&here(&v[0])?)? < 0 { neg(v[0].clone()) } else { v[0].clone() },
                Func::Max | Func::Min => {
                    let mut best = v[0].clone();
                    for u in &v[1..] {
                        let s = values::real_sign(&here(&sub(u.clone(), best.clone()))?)?;
                        if (s > 0) == (*f == Func::Max) && s != 0 {
                            best = u.clone();
                        }
                    }
                    best
                }
                _ => call(*f, v),
            }
        }
        _ => return None,
    })
}

/// 導関数の、区間ごとの式と、微分できない点
pub struct Kinked {
    /// 場合分けの LaTeX。式が 1 つで足りれば None
    pub cases: Option<String>,
    /// 微分できない点の注（LaTeX の混ざった文）
    pub notes: Vec<String>,
    /// 区間ごとの式（1 つなら全体の式）
    pub pieces: Vec<Term>,
    /// 微分の規則だけで、全体を 1 つの式に書ける（$\frac{x}{|x|}$）
    pub single: bool,
}

/// $f$ の導関数。`f` は `x` だけの式で、絶対値・max・min があるもの。決められなければ None
pub fn derivative(f: &Term, x: &str, budget: &Budget) -> Option<Kinked> {
    let mut on = Vec::new();
    switches(f, x, &mut on);
    if on.is_empty() {
        return None;
    }
    let mut free = Vec::new();
    super::solve::collect_syms(f, &mut free);
    if free.iter().any(|v| v != x) {
        return None;
    }
    let mut points: Vec<(f64, Term)> = Vec::new();
    for h in on.iter().filter(|h| contains(h, x)) {
        // 中身がまた絶対値などを含むもの（||x| − 1|）は、方程式の道が解けるときだけ
        let s = solve_zero(h, x, budget, 0).ok()?;
        if s.all || !s.families.is_empty() || !s.spans.is_empty() {
            return None;
        }
        for p in s.points {
            let (v, im) = ball::value(&p, 64).ok()?.to_f64();
            if im != 0.0 {
                return None;
            }
            match points.iter().find(|q| (q.0 - v).abs() <= 1e-9 * (1.0 + v.abs())) {
                Some(q) if ball::is_zero(&sub(q.1.clone(), p.clone()), &mut Vec::new()) != Some(true) => return None,
                Some(_) => {}
                None => points.push((v, p)),
            }
        }
    }
    if points.is_empty() || points.len() > MAX {
        return None;
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = points.len();
    let mut smooth = Vec::new();
    for k in 0..=n {
        let at = match (k.checked_sub(1).map(|j| points[j].0), points.get(k).map(|p| p.0)) {
            (None, Some(b)) => b.floor() - 1.0,
            (Some(a), None) => a.ceil() + 1.0,
            (Some(a), Some(b)) => a + (b - a) / 2.0,
            (None, None) => return None,
        };
        let at = Term::Num(super::num::rat_of_literal(at)?);
        let g = opened(f, x, &at)?;
        // 間に、書いた関数の値の無い所があるもの（|ln x|）は、区間の書き方が変わるので出さない
        subst_checked(&g, x, &at).ok().filter(|v| ball::value(v, 64).is_ok_and(|b| b.is_real()))?;
        let d = super::commands::expand(&diff(&g, x).ok()?);
        smooth.push((g, d));
    }
    // 点ごとに、左右の式の値と微分の値を比べる
    let same = |a: &Term, b: &Term| -> Option<bool> {
        let gap = sub(a.clone(), b.clone());
        if gap.is_zero() { Some(true) } else { ball::is_zero(&gap, &mut Vec::new()) }
    };
    let st = Style { decimal: false, input: false };
    let tex = |t: &Term| to_latex(t, &st);
    let mut notes = Vec::new();
    let mut fine = Vec::new();
    for (k, (_, p)) in points.iter().enumerate() {
        let at = |t: &Term| subst_checked(t, x, p).ok().filter(|v| !v.has_division_by_zero());
        let ((g, d), (h, e)) = (&smooth[k], &smooth[k + 1]);
        if !same(&at(g)?, &at(h)?)? {
            return None;
        }
        let ok = match (at(d), at(e)) {
            (Some(a), Some(b)) => {
                let ok = same(&a, &b)?;
                if !ok {
                    notes.push(format!("${x}={}$ では微分できません（左からの微分係数は ${}$、右からは ${}$）", tex(p), tex(&a), tex(&b)));
                }
                ok
            }
            // 片側の微分が有限でない（√|x|）
            _ => {
                notes.push(format!("${x}={}$ では微分できません（傾きが限りなく大きくなる）", tex(p)));
                false
            }
        };
        fine.push(ok);
    }
    // 同じ式の続く区間はまとめる（微分できる点をはさむときだけ）
    let mut runs: Vec<(usize, usize)> = vec![(0, 0)];
    for k in 1..=n {
        let last = runs.last_mut()?;
        if fine[k - 1] && smooth[k].1 == smooth[last.0].1 {
            last.1 = k;
        } else {
            runs.push((k, k));
        }
    }
    let pieces: Vec<Term> = runs.iter().map(|r| smooth[r.0].1.clone()).collect();
    let cases = (runs.len() > 1).then(|| {
        let rows: Vec<String> = runs
            .iter()
            .map(|&(a, b)| {
                // 微分できる点は、左の区間に入れる
                let left = a.checked_sub(1).map(|j| format!("{}<", tex(&points[j].1))).unwrap_or_default();
                let right = points.get(b).map(|p| format!("{}{}", if fine[b] { "\\le " } else { "<" }, tex(&p.1))).unwrap_or_default();
                format!("{} & \\left({left}{x}{right}\\right)", tex(&smooth[a].1))
            })
            .collect();
        format!("\\begin{{cases}}{}\\end{{cases}}", rows.join("\\\\"))
    });
    Some(Kinked { cases, notes, pieces, single: diff(f, x).is_ok() })
}

/// 折れ目を除いた、いくつかの点で、区間ごとの式と `value`（今の道の導関数の値）が合うか
pub fn agrees(f: &Term, x: &str, k: &Kinked, value: &dyn Fn(f64) -> Option<f64>) -> bool {
    let mut hits = 0;
    for j in -12..=12i64 {
        // 折れ目に当たりにくい点
        let q = Rat::from(Int::from(j * 7 + 3)) / Rat::from(Int::from(20));
        let at = Term::Num(q.clone());
        let Some(d) = opened(f, x, &at).and_then(|g| diff(&g, x).ok()) else { continue };
        if !k.pieces.iter().any(|p| super::commands::expand(&sub(p.clone(), d.clone())).is_zero()) {
            return false;
        }
        let Some(v) = ball::value(&subst(&d, x, &at), 64).ok().map(|b| b.to_f64().0) else { continue };
        let Some(w) = value(q.to_f64().value()) else { continue };
        if (v - w).abs() > 1e-7 * (1.0 + v.abs()) {
            return false;
        }
        hits += 1;
    }
    hits >= 3
}
