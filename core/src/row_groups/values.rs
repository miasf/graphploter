//! 文字の値を結論に書いた行 $a=2$（画面ではスライダー。座標の $x=3$ は直線）と、定義を通した条件の下の $a+b=-3$ が、上の行の条件から決まるか。
//!
//! 条件の行は、始めに数の等式へ開く（[`opened`]）: 成分を書いたベクトルの垂直・平行・大きさ、$a_n=a+(n-1)d$ の下の $a_3=7$。
//!
//! 1. 条件の等式（定義した関数の値 $p(1)=0$ は開く）の分母を払い、その文字だけの多項式に消去して、実数の根を全部求める。
//!    不等式の条件に合わない根を除き、残りが全部この行の値なら真、どれでもなければ偽。いくつかの 1 つなら、値を並べるだけ
//! 2. 多項式にならない条件（$\sin\theta=\frac12$・$2^x=8$・$\int_0^ax^2dx=9$）は、$\forall a\,(\text{条件}\Rightarrow a=2)$ と $\Rightarrow a\ne2$ を今までの段に聞く。
//!    それも決まらなければ、同じ意味の等式 $2=a$ を、条件を上の行に置いて聞く
//!
//! 条件だけからは決まらない文字（$a+b=3$ の下の $a=1$）は、値を決めた行なので何も言わない

use super::{ask, equation, filled, names, note_values, number, single, valued, Group, Told};
use crate::critical::num_text;
use crate::exact::num::{rat_of_literal, Int, Rat};
use crate::exact::Budget;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};

/// 変数の数（文字と、分母の逆数）
const MOST: usize = 8;
const WORK: u64 = 1_500_000;

/// 実数の文字か。$\omega$ は 1 の 3 乗根のことが多いので除く
fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "w" | "e" | "i")
        || ["alpha", "beta", "gamma", "delta", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau"].contains(&n)
        || n.len() > 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n[1..].bytes().all(|c| c.is_ascii_digit())
}

/// 調べる主張
enum Claim {
    /// 文字と、書いた値の式
    Value(String, String),
    /// 左辺 − 右辺 の符号（`=`・`<`・`>`・`≤`・`≥`・`≠`）
    Sign(String, String, char),
}

pub(super) fn read(group: &Group) -> Option<Told> {
    // 一般項の行のある数列の a_3=7 は、値でなく条件
    let given_term = |n: &str| term_of(n).is_some_and(|t| sequence(group, &t.0).is_some());
    let own: Vec<(String, String)> = values_above(group).into_iter().filter(|v| !given_term(&v.0)).collect();
    let claim = match equation(group.row).and_then(|(l, r)| Some((single(l)?, r))) {
        Some((name, right)) => {
            let right = filled(right, &own)?;
            number(&right)?;
            if !letter(&name) || own.iter().any(|(n, _)| *n == name) {
                return None;
            }
            Claim::Value(name, right)
        }
        None => {
            let t = group.row.replace("<=", "≤").replace(">=", "≥");
            let at = t.find(['=', '<', '>', '≤', '≥', '≠'])?;
            let sign = t[at..].chars().next()?;
            let (l, r) = (&t[..at], &t[at + sign.len_utf8()..]);
            let used = names(l).into_iter().chain(names(r)).collect::<Vec<_>>();
            // 座標の等式は曲線
            if r.contains(['=', '<', '>', '≤', '≥', '≠', '⇒', '⇔', ',']) || used.is_empty() || !used.iter().all(|n| letter(n) && !axis(n)) {
                return None;
            }
            Claim::Sign(filled(l, &own)?, filled(r, &own)?, sign)
        }
    };
    let conditions: Vec<String> = group.above.iter().filter(|l| valued(l).is_none_or(|v| given_term(&v.0))).map(|l| filled(l, &own)).collect::<Option<_>>()?;
    // 定義の行。値を決めた行は、もう入れてある
    let name = if let Claim::Value(n, _) = &claim { n.as_str() } else { "" };
    let defines = |l: &String| equation(l).and_then(|(l, _)| single(l));
    let lines: Vec<String> = group.lines.iter().filter(|l| defines(l).is_none_or(|n| n != name && !own.iter().any(|v| v.0 == n))).map(|l| filled(l, &own)).collect::<Option<_>>()?;
    let conditions: Vec<String> = conditions.iter().filter_map(|c| opened(c, &lines, group, &own)).flatten().collect();
    if conditions.is_empty() {
        return None;
    }
    let told = match (&claim, solved(&lines, &conditions, &claim)) {
        (Claim::Value(n, right), Some(found)) => compared(&found, right, number(right)?, &crate::expand::screen_name(n)).filter(|t| t.truth.is_some() || !axis(n)),
        (Claim::Sign(_, _, sign), Some(found)) => signed(&found, *sign),
        (Claim::Value(n, right), None) => asked(&lines, &conditions, n, right, group),
        _ => None,
    };
    if told.is_some() {
        note_values(group, &own);
    }
    told
}

fn axis(n: &str) -> bool {
    matches!(n, "x" | "y" | "z")
}

/// 番号の付いた名前 `a3` の、名前と番号
fn term_of(n: &str) -> Option<(String, String)> {
    let (h, k) = n.split_at(n.char_indices().nth(1)?.0);
    (!k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && h.bytes().all(|b| b.is_ascii_lowercase())).then(|| (h.to_string(), k.to_string()))
}

/// 一般項の行 `a_(n)=…`（右辺に数列が無い）の、番号の文字と右辺
fn sequence(group: &Group, name: &str) -> Option<(String, String)> {
    group.lines.iter().chain(group.above).find_map(|l| {
        let (h, r) = equation(l)?;
        let t = super::squeezed(h);
        let n = t.strip_prefix(name)?.strip_prefix("_(")?.strip_suffix(')')?.to_string();
        (single(&n)? == n && !super::squeezed(r).contains("_(") && !r.contains("@sum")).then(|| (n, r.to_string()))
    })
}

/// 条件の行を、数の等式に。使わない行（一般項を決める行）は None
fn opened(row: &str, lines: &[String], group: &Group, own: &[(String, String)]) -> Option<Vec<String>> {
    let t = super::squeezed(row);
    if let Some((h, r)) = equation(row) {
        // a_3=7
        if let Some((name, k)) = single(h).and_then(|n| term_of(&n)) {
            if let Some((n, body)) = sequence(group, &name) {
                let body = filled(&super::renamed(&body, &|m| (m == n).then(|| format!("({k})")))?, own)?;
                return Some(vec![format!("{body}={r}")]);
            }
        }
        if super::squeezed(h).ends_with(')') && super::squeezed(h).contains("_(") {
            return None;
        }
    }
    let components = |v: &str| -> Option<Vec<String>> {
        let right = lines.iter().find_map(|l| equation(l).filter(|(h, _)| super::squeezed(h) == v).map(|(_, r)| super::squeezed(r)))?;
        let inner = right.strip_prefix('(')?.strip_suffix(')')?;
        let parts = crate::views::set_of_sets::split(inner, |c| c == ',');
        (parts.len() > 1).then(|| parts.iter().map(|p| p.to_string()).collect())
    };
    for sign in ['⟂', '∥'] {
        let Some((a, b)) = t.split_once(sign) else { continue };
        let (Some(a), Some(b)) = (components(a), components(b)) else { break };
        if a.len() != b.len() {
            return None;
        }
        return Some(if sign == '⟂' {
            vec![format!("{}=0", a.iter().zip(&b).map(|(p, q)| format!("({p})*({q})")).collect::<Vec<_>>().join("+"))]
        } else {
            (0..a.len()).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| format!("({})*({})=({})*({})", a[i], b[j], a[j], b[i])).collect()
        });
    }
    // |a|=√5 は、2 乗の等式（右辺は 0 以上の数）
    if let Some((h, r)) = t.split_once('=') {
        if let Some(parts) = h.strip_prefix("abs(").and_then(|v| v.strip_suffix(')')).and_then(components) {
            if number(r).is_some_and(|v| v >= 0.0) {
                return Some(vec![format!("{}=({r})^(2)", parts.iter().map(|p| format!("({p})^(2)")).collect::<Vec<_>>().join("+"))]);
            }
        }
    }
    Some(vec![row.to_string()])
}

/// 上の、値を決めた行（同じ文字が 2 度あれば、始めの行）
pub(super) fn values_above(group: &Group) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (n, t) in group.above.iter().filter_map(|l| valued(l)) {
        if !out.iter().any(|(m, _)| *m == n) {
            out.push((n, t));
        }
    }
    out
}

/// 消去して求めた、文字の値
struct Found {
    /// その文字だけの多項式（係数は低い次数から）
    poly: Vec<Rat>,
    roots: Vec<f64>,
}

fn shown_value(v: f64) -> String {
    let t = num_text(v);
    let back: Option<f64> = t.replace('−', "-").parse().ok();
    if back.is_some_and(|b| (b - v).abs() > 1e-12 * (1.0 + v.abs())) { format!("約 {t}") } else { t }
}

fn compared(found: &Found, right: &str, value: f64, shown: &str) -> Option<Told> {
    let near = |r: &f64| (r - value).abs() <= 1e-6 * (1.0 + value.abs());
    let list = || found.roots.iter().map(|r| shown_value(*r)).collect::<Vec<_>>().join("、");
    match (found.roots.len(), found.roots.iter().filter(|r| near(r)).count()) {
        (0, _) => None,
        (1, 1) => {
            // 根は近似なので、値を入れて 0 になることを正確に確かめる
            exactly_zero(&found.poly, right)?.then(|| Told::new(true, format!("上の行の条件から、{shown} はこの値に決まります（真）")))
        }
        (1, 0) => Some(Told::new(false, format!("上の行の条件から決まる {shown} は {} なので、成り立たない（偽）", list()))),
        (_, 0) => Some(Told::new(false, format!("上の行の条件を満たす {shown} は {} だけなので、成り立たない（偽）", list()))),
        _ => Some(Told { truth: None, firm: false, text: format!("上の行の条件を満たす {shown} は {} で、1 つには決まりません", list()) }),
    }
}

fn exactly_zero(poly: &[Rat], right: &str) -> Option<bool> {
    let v = crate::parser::parse(right).ok()?;
    let mut sum = Expr::Num(0.0);
    for c in poly.iter().rev() {
        let n = c.to_f64().value();
        (rat_of_literal(n).as_ref() == Some(c)).then_some(())?;
        sum = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, Box::new(sum), Box::new(v.clone()))), Box::new(Expr::Num(n)));
    }
    crate::belongs::equal(&sum, &Expr::Num(0.0), &crate::eval::Params::new())
}

/// 不等式の条件 1 つ
struct Bound {
    left: Expr,
    right: Expr,
    sign: char,
    strict: bool,
}

impl Bound {
    fn read(line: &str) -> Option<Bound> {
        let t = line.replace("<=", "≤").replace(">=", "≥");
        let at = t.find(['<', '>', '≤', '≥', '≠'])?;
        let sign = t[at..].chars().next()?;
        let (l, r) = (&t[..at], &t[at + sign.len_utf8()..]);
        if r.contains(['<', '>', '≤', '≥', '≠', '=']) || l.contains('=') {
            return None;
        }
        let all = crate::expand::names();
        let side = |t: &str| crate::expand::expand(&crate::parser::parse_with(t.trim(), &all).ok()?, &crate::eval::Params::new()).ok();
        Some(Bound { left: side(l)?, right: side(r)?, sign: if sign == '≤' { '<' } else if sign == '≥' { '>' } else { sign }, strict: !matches!(sign, '≤' | '≥') })
    }

    /// 点 `at` で成り立つか。値が出なければ、除かない
    fn holds(&self, at: &[(&str, f64)]) -> bool {
        let value = |e: &Expr| crate::late::value_at(e, at, &crate::eval::Params::new());
        let (Some(l), Some(r)) = (value(&self.left), value(&self.right)) else { return true };
        let (d, slack) = (l - r, 1e-9 * (1.0 + l.abs() + r.abs()));
        match self.sign {
            '<' if self.strict => d < -slack,
            '<' => d <= slack,
            '>' if self.strict => d > slack,
            '>' => d >= -slack,
            _ => d.abs() > slack,
        }
    }
}

/// 主張の 左辺 − 右辺 に付ける名前
const GAP: &str = "#v";

/// 条件の等式を、文字 1 つ（か、主張の両辺の差）だけの多項式に消去して解く。消去しても決まらなければ None
fn solved(lines: &[String], conditions: &[String], claim: &Claim) -> Option<Found> {
    let name = if let Claim::Value(n, _) = claim { n.as_str() } else { GAP };
    crate::expand::isolated(|| {
        let mut own = ["0=0".to_string()];
        let none = crate::eval::Params::new();
        let _defs = crate::generic::install(&lines.join("\n"), &mut own, &none).ok()?;
        let all = crate::expand::names();
        let leaf = |n: &str| letter(n).then(|| Frac::of(Poly::var(n)));
        let side = |t: &str| fraction(&crate::expand::expand(&crate::parser::parse_with(t.trim(), &all).ok()?, &none).ok()?, &leaf);
        let mut rows: Vec<Frac> = Vec::new();
        for c in conditions {
            if let Some(d) = equation(c).and_then(|(l, r)| side(l)?.sub(&side(r)?)) {
                if !d.0.is_zero() && !d.letters().is_empty() {
                    rows.push(d);
                }
            }
        }
        if rows.is_empty() {
            return None;
        }
        // 両辺の差 v: v d = n
        if let Claim::Sign(l, r, _) = claim {
            let d = side(l)?.sub(&side(r)?)?;
            rows.push(Frac(d.1.mul(&Poly::var(GAP))?.sub(&d.0), d.1.clone()));
        }
        // 文字でつながる行だけ
        let mut letters = vec![name.to_string()];
        let mut used = vec![false; rows.len()];
        while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].letters().iter().any(|n| letters.contains(n))) {
            used[k] = true;
            for n in rows[k].letters() {
                if !letters.contains(&n) {
                    letters.push(n);
                }
            }
        }
        let rows: Vec<Frac> = rows.into_iter().zip(used).filter(|(_, u)| *u).map(|(r, _)| r).collect();
        if rows.len() <= usize::from(name == GAP) {
            return None;
        }
        let bounds: Vec<Bound> = conditions.iter().flat_map(|c| chained(c).split(" ∧ ").filter_map(Bound::read).collect::<Vec<_>>()).collect();
        // 分母 d には u d = 1
        let mut ps: Vec<Poly> = rows.iter().map(|r| r.0.clone()).collect();
        let mut order: Vec<String> = Vec::new();
        for (k, d) in rows.iter().filter(|r| !r.1.letters().is_empty()).map(|r| &r.1).enumerate() {
            let u = format!("#u{k}");
            ps.push(d.mul(&Poly::var(&u))?.sub(&Poly::num(Rat::ONE)));
            order.push(u);
        }
        // 前の変数から消えるので、求める文字は最後
        order.extend(letters[1..].iter().cloned());
        order.push(name.to_string());
        if order.len() > MOST {
            return None;
        }
        let poly = last_only(&ps, &order)?;
        let mut roots = crate::groebner::real_roots(&poly.iter().map(|c| c.to_f64().value()).collect::<Vec<_>>());
        // ほかの文字の条件も使えるように、文字が 2・3 個なら組ごとに
        if order.len() == letters.len() && (2..=3).contains(&letters.len()) && bounds.iter().any(|b| !b.holds(&[]) || uses_other(b, name)) {
            let terms: Vec<_> = ps.iter().map(|p| integral::<3>(p, &order)).collect::<Option<_>>()?;
            if let Some(points) = crate::groebner::solve_terms(&terms, order.len(), &Budget::new(WORK), f64::INFINITY) {
                let at = |p: &[f64; 3]| order.iter().enumerate().map(|(k, n)| (n.as_str(), p[k])).collect::<Vec<_>>();
                let fits: Vec<f64> = points.iter().filter(|p| bounds.iter().all(|b| b.holds(&at(p)))).map(|p| p[order.len() - 1]).collect();
                roots.retain(|r| fits.iter().any(|f| (f - r).abs() <= 1e-5 * (1.0 + r.abs())));
            }
        }
        roots.retain(|r| bounds.iter().all(|b| b.holds(&[(name, *r)])));
        Some(Found { poly, roots })
    })
}

fn uses_other(b: &Bound, name: &str) -> bool {
    let seen = std::cell::Cell::new(false);
    for e in [&b.left, &b.right] {
        let _ = e.clone().rewrite(&|e| {
            if matches!(e, Expr::Var(n) if n != name) {
                seen.set(true);
            }
            None
        });
    }
    seen.get()
}

/// 係数を整数にした項
fn integral<const N: usize>(p: &Poly, order: &[String]) -> Option<Vec<([u16; N], Int)>> {
    let mut scale = Int::ONE;
    for c in p.0.values() {
        let d: Int = c.denominator().clone().into();
        if (&scale % &d) != Int::ZERO {
            scale *= d;
        }
    }
    p.0.iter()
        .map(|(k, c)| {
            let mut at = [0u16; N];
            for (n, e) in k {
                at[order.iter().position(|m| m == n)?] = u16::try_from(*e).ok()?;
            }
            let v = c.clone() * Rat::from(scale.clone());
            v.is_int().then(|| (at, v.numerator().clone()))
        })
        .collect()
}

/// 最後の変数だけの多項式（消去イデアルの生成元）
fn last_only(ps: &[Poly], order: &[String]) -> Option<Vec<Rat>> {
    let terms: Vec<_> = ps.iter().map(|p| integral::<MOST>(p, order)).collect::<Option<_>>()?;
    let basis = crate::groebner::reduced_basis::<MOST>(terms, &Budget::new(WORK), f64::INFINITY, 200)?;
    let last = order.len() - 1;
    let alone = basis.iter().find(|p| p.iter().all(|(m, _)| m.iter().enumerate().all(|(k, e)| k == last || *e == 0)))?;
    let degree = alone.iter().map(|(m, _)| m[last]).max().filter(|d| (1..=12).contains(d))?;
    let mut out = vec![Rat::ZERO; usize::from(degree) + 1];
    for (m, c) in alone {
        out[usize::from(m[last])] = Rat::from(c.clone());
    }
    Some(out)
}

/// 両辺の差の値の符号で決まる主張
fn signed(found: &Found, sign: char) -> Option<Told> {
    if found.roots.is_empty() {
        return None;
    }
    let zero = |v: f64| v.abs() <= 1e-7;
    let holds = |v: f64| match sign {
        '=' => zero(v),
        '≠' => !zero(v),
        '<' => v < 0.0 && !zero(v),
        '>' => v > 0.0 && !zero(v),
        '≤' => v < 0.0 || zero(v),
        _ => v > 0.0 || zero(v),
    };
    // 0 に近い根は、多項式が本当に 0 を根に持つときだけ
    if found.roots.iter().any(|r| zero(*r)) && found.poly.first() != Some(&Rat::ZERO) {
        return None;
    }
    let yes = found.roots.iter().filter(|r| holds(**r)).count();
    if yes == found.roots.len() {
        Some(Told::new(true, "上の行の条件を満たす値では、いつでも成り立つ（真）".into()))
    } else if yes == 0 {
        let list = found.roots.iter().map(|r| shown_value(*r)).collect::<Vec<_>>().join("、");
        Some(Told::new(false, format!("上の行の条件を満たす値では、左辺 − 右辺 = {list} なので、成り立たない（偽）")))
    } else {
        None
    }
}

/// 同じ意味の文を、今までの段に聞く
fn asked(lines: &[String], conditions: &[String], name: &str, right: &str, group: &Group) -> Option<Told> {
    let shown = crate::expand::screen_name(name);
    // 条件にその文字が出てこなければ、決まらない
    let reaches = |l: &String| names(l).iter().any(|n| n == name);
    if !lines.iter().chain(conditions).any(reaches) {
        return None;
    }
    let none = crate::eval::Params::new();
    let word = crate::generic::body::written(name);
    let right_way = || Told::new(true, format!("上の行の条件から、{shown} はこの値に決まります（真）"));
    let wrong = || Told::new(false, format!("上の行の条件を満たす {shown} は、この値にならないので、成り立たない（偽）"));
    // ∀a (条件 ⇒ a=2)。条件の文字が 1 つのとき
    let plain = |c: &String| !c.contains(['⇒', '⇔', '∨', '¬', '∣', '⦃', '⟂', '∥', ';']) && !c.contains("{vec_") && !c.contains("@forall");
    let used: Vec<String> = conditions.iter().flat_map(|c| names(c)).filter(|n| letter(n) && !bound(conditions, n)).collect();
    if conditions.iter().all(plain) && !used.is_empty() && used.iter().all(|n| n == name) {
        let given = conditions.iter().map(|c| chained(c)).collect::<Vec<_>>().join(" ∧ ");
        let says = |sign: &str| ask(lines, &format!("@forall({word}) ( {given} ⇒ {word}{sign}{right})"), &none, group.space).and_then(|s| s.truth);
        return match (says("="), says("≠")) {
            (Some(true), Some(true)) => None,
            (Some(true), _) => Some(right_way()),
            (_, Some(true)) => Some(wrong()),
            _ => None,
        };
    }
    if axis(name) {
        return None;
    }
    let all: Vec<String> = lines.iter().chain(conditions).cloned().collect();
    let equal = ask(&all, &format!("{right}={word}"), &none, group.space)?;
    if equal.truth == Some(true) && equal.text.starts_with("成り立つ（真）") {
        return Some(right_way());
    }
    // 反例が 1 つあるだけの「偽」は、ほかの値もあるという意味。どの値でも成り立たないときだけ
    let never = equal.truth == Some(false) && ["決して成り立ちません", "でも成り立ちません"].iter().any(|w| equal.text.contains(w));
    never.then(wrong)
}

/// 積分・和・極限の中の文字か（$\int_0^ax^2dx=9$ の x）
fn bound(conditions: &[String], n: &str) -> bool {
    let word = crate::generic::body::written(n);
    conditions.iter().any(|c| ["@int(", "@sum(", "@prod(", "@lim("].iter().any(|op| c.contains(&format!("{op}{word},")) || c.contains(&format!("{op}{word})"))))
}

/// 範囲 0<θ<π を、2 つの不等式に
fn chained(c: &str) -> String {
    let t = c.replace("<=", "≤").replace(">=", "≥");
    let parts = crate::views::set_of_sets::split(&t, |c| matches!(c, '<' | '>' | '≤' | '≥'));
    let signs: Vec<char> = crate::views::set_of_sets::outside(&t, |c| matches!(c, '<' | '>' | '≤' | '≥')).iter().filter_map(|(k, ..)| t[*k..].chars().next()).collect();
    if parts.len() == 3 && signs.len() == 2 {
        return format!("{}{}{} ∧ {}{}{}", parts[0], signs[0], parts[1], parts[1], signs[1], parts[2]).replace('≤', "<=").replace('≥', ">=");
    }
    c.to_string()
}
