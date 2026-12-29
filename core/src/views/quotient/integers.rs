//! 整数・自然数の台を関係で割った商 $\mathbb Z/{\sim}$・$\mathbb N_0/{\sim}$・$\mathbb Z/(a\equiv b\pmod4)$・$\mathbb Z/(n\sim-n)$。文は有限集合の商と同じ
//! `{quotient}(ℤ,∼)`（`textbook/quotients.rs` が作る）。
//!
//! - 台は並べ切れないので、**周期**を探す: $a\sim a+m$ がどの整数 $a$ でも成り立つと示せて、∼ が同値関係と示せれば、類の数は
//!   $0,\dots,m-1$ を分けた数でちょうど決まる（標本では決めない）
//! - 周期が見つからなければ、0 の近くの元だけを分けて見せ、類の数は言わない
//! - 図は有限集合の商と同じ `quotient/groups.rs`

use super::super::{Row, Shaped};
use super::finite::{self, Classes};
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::relation::{class, Declared, Relation, Side};
use crate::scene::Scene;

/// 探す周期の上限
const PERIODS: i64 = 60;
/// 周期の無い商で見せる元（0 から左右に）
const NEAR: i64 = 6;
/// 一覧に並べる類の数
const SHOWN: usize = 12;

/// 台が整数の集合なら、いちばん小さい元（ℤ は None）
pub(crate) fn carrier(set: &str) -> Option<Option<i64>> {
    let t: String = super::super::set_of_sets::bare(set).chars().filter(|c| !c.is_whitespace()).collect();
    match t.as_str() {
        "ℤ" => Some(None),
        "ℕ" => Some(Some(1)),
        "ℤ∩[0,∞)" => Some(Some(0)),
        _ => None,
    }
}

/// 関係の文を [`Relation`] に。名前・記号か、2 つ組の集合
fn relation(rel: &str) -> Result<Relation, String> {
    if let SetE::Builder { point: Expr::Tuple(v), cond } = finite::parse(rel)? {
        if let [Expr::Var(a), Expr::Var(b)] = v.as_slice() {
            let side = |n: &String| Side { vars: vec![n.clone()], set: None };
            return Ok(Relation { name: "R".into(), left: side(a), right: side(b), cond: *cond, declared: Declared::Set });
        }
    }
    class::relation_of(rel)
}

fn listed(points: impl Iterator<Item = i64>) -> String {
    format!("⦃{}⦄", points.map(|k| if k < 0 { format!("({k})") } else { k.to_string() }).collect::<Vec<_>>().join(","))
}

/// 整数の台の商
struct Found {
    /// 示せた周期と、類の数
    period: Option<(i64, usize)>,
    /// 絵と一覧に使う元の類
    near: Classes,
    lawful: Option<bool>,
}

fn find(low: Option<i64>, set: &str, rel: &str, params: &crate::eval::Params) -> Result<Found, String> {
    let r = relation(rel)?;
    if r.left.vars.len() != 1 {
        return Err("整数の集合を割る関係は、2 つの数の関係にしてください".into());
    }
    let within = SetE::Numbers('ℤ');
    let whole = finite::parse(set)?;
    let over = Relation { left: Side { set: Some(whole.clone()), ..r.left.clone() }, right: Side { set: Some(whole), ..r.right.clone() }, ..r.clone() };
    let lawful = super::classes::equivalence(&r, params).or_else(|| super::classes::equivalence(&over, params));
    let first = low.unwrap_or(0);
    let holds = |a: i64, b: i64| class::settled(&class::related(&r, &[Expr::Num(a as f64)], &[Expr::Num(b as f64)]), params) == Some(true);
    let proved = |m: i64| {
        let a = Expr::Var("a′".into());
        let later = Expr::Bin(crate::parser::BinOp::Add, Box::new(a.clone()), Box::new(Expr::Num(m as f64)));
        let body = class::related(&r, &[a], &[later]);
        crate::judge::truth(&Formula::Quant { exists: false, var: "a′".into(), range: Some(Box::new(within.clone())), body: Box::new(body) }, params) == Some(true)
    };
    let job = crate::timing::job();
    let period = if lawful == Some(true) {
        (1..=PERIODS).take_while(|_| !job.out_of_time()).find(|&m| (0..=NEAR).all(|k| holds(first + k, first + k + m)) && proved(m))
    } else {
        None
    };
    // 絵は、周期の 3 つ分（多ければ 1 つ分）か、0 の近く
    let (from, to) = match (period, low) {
        (Some(m), None) if 3 * m <= 24 => (-m, 2 * m - 1),
        (Some(m), _) if 3 * m <= 24 => (first, first + 3 * m - 1),
        (Some(m), _) => (first, first + m - 1),
        (None, None) => (-NEAR, NEAR),
        (None, Some(k)) => (k, k + 2 * NEAR),
    };
    let near = finite::classes(&listed(from..=to), rel)?;
    if lawful == Some(false) {
        return Err(format!("{} は整数の全体の上では同値関係でないので、類に分けられません（{from} から {to} までの中では、壊れた組は見つかっていません）", finite::sign(rel)));
    }
    let period = period.map(|m| (m, near.count));
    Ok(Found { period, near, lawful })
}

/// 台の書き方
fn shown_carrier(low: Option<i64>) -> &'static str {
    match low {
        None => "ℤ",
        Some(1) => "ℕ",
        _ => "ℕ₀",
    }
}

/// 商の行。台が整数の集合でなければ None
pub(super) fn row(row: &Row, set: &str, rel: &str) -> Option<Result<Shaped, String>> {
    let low = carrier(set)?;
    Some(find(low, set, rel, row.params).and_then(|f| scene(row, low, rel, f)))
}

fn scene(row: &Row, low: Option<i64>, rel: &str, f: Found) -> Result<Shaped, String> {
    let (name, sign) = (shown_carrier(low), finite::sign(rel));
    let c = &f.near;
    let mut s = Scene::new(match f.period {
        Some((_, n)) => format!("商 {name}/{sign}（{n} 個の類）"),
        None => format!("商 {name}/{sign}（{} の近くの {} 個の元を類に分けた図）", if low == Some(1) { 1 } else { 0 }, c.points.len()),
    });
    let one = |k: usize| {
        let v: Vec<String> = c.points.iter().zip(&c.class).filter(|p| *p.1 == k).map(|p| finite::text(p.0)).collect();
        let before = if f.period.is_some() && low.is_none() { "…, " } else { "" };
        let after = if f.period.is_some() { ", …" } else { "" };
        format!("{{{before}{}{after}}}", v.join(", "))
    };
    let mut list: Vec<String> = (0..c.count.min(SHOWN)).map(one).collect();
    if c.count > SHOWN || f.period.is_none() {
        list.push("…".into());
    }
    s.note(list.join("・"));
    match f.period {
        Some((m, _)) => s.note(format!("どの a でも a {sign} a + {m} なので、類は連続する {m} 個の元ですべて出そろいます")),
        None if f.lawful == Some(true) => s.note("くり返しの周期が見つからないので、類の数は言えません"),
        None => s.note(format!("{sign} が全体で同値関係かは、確かめられていません（図の元の中では成り立ちます）")),
    }
    if row.draw {
        super::groups::draw(row, &finite::sorted(f.near)?, &sign, &mut s);
    }
    Ok(Shaped::Scene(s))
}

/// 類の数を使った行 $\lvert\mathbb Z/{\sim}\rvert$・$\lvert\mathbb Z/{\sim}\rvert=4$ を、数にした文
pub(crate) fn count(row: &Row, source: &str) -> Option<Result<Shaped, String>> {
    let inner = source.trim_start().strip_prefix("abs(")?;
    let at = source.len() - inner.len() - 1;
    let end = at + super::super::set_of_sets::matching(&source[at..])?;
    let (set, rel, _) = finite::parts(&source[at + 1..end]).filter(|p| p.2.trim().is_empty())?;
    let low = carrier(set)?;
    let rest = source[end + 1..].trim();
    if !(rest.is_empty() || rest.starts_with(['=', '≠', '<', '>', '≤', '≥'])) {
        return None;
    }
    Some(find(low, set, rel, row.params).and_then(|f| match f.period {
        Some((_, n)) => {
            crate::expand::add_note(&format!("{}/{} の類は {n} 個です", shown_carrier(low), finite::sign(rel)));
            Ok(Shaped::Rewrite(format!("{n}{rest}")))
        }
        None => Err(format!("{}/{} の類の数は、くり返しの周期が見つからないので決められません", shown_carrier(low), finite::sign(rel))),
    }))
}

/// 割る側にその場で書いた条件 `a≡b`・`n∼-n` を、2 つ組の集合の文に
pub(crate) fn inline(text: &str) -> Option<String> {
    let t = super::super::set_of_sets::bare(text);
    if let Some((left, right)) = t.split_once('∼') {
        return generated(left.trim(), right.trim());
    }
    let Ok(Formula::Chain(c)) = crate::parser::parse_formula(t, &crate::expand::names()) else { return None };
    if c.rels.as_slice() != [Rel::Eq] {
        return None;
    }
    let mut seen: Vec<String> = Vec::new();
    for tok in crate::parser::tokenize(t).ok()? {
        if let crate::parser::Tok::Var(v) = &tok.tok {
            if v.chars().count() == 1 && !seen.contains(v) {
                seen.push(v.clone());
            }
        }
    }
    let [a, b] = seen.as_slice() else { return None };
    Some(format!("⦃({a},{b})∣{t}⦄"))
}

/// 1 つの式で書いた同一視 $n\sim n+4$・$n\sim-n$ が作る同値関係
fn generated(left: &str, right: &str) -> Option<String> {
    if left.chars().count() != 1 || !left.chars().all(char::is_alphabetic) {
        return None;
    }
    let f = crate::eval::Program::compile_with(&crate::parser::parse_with(right, &[]).ok()?, &[left], &Default::default()).ok()?;
    let at = |x: f64| {
        let mut out = [f64::NAN];
        f.eval_batch_real(&[&[x]], &mut out);
        out[0]
    };
    let (c, slope) = (at(0.0) + 0.0, at(1.0) - at(0.0));
    let straight = [2.0, 5.0, -3.0].iter().all(|&x| at(x) == c + slope * x);
    if !(straight && c.fract() == 0.0 && c.abs() < 1e6) {
        return None;
    }
    match slope {
        1.0 if c != 0.0 => Some(format!("⦃(a,b)∣mod(a-b,{})=0⦄", c.abs())),
        -1.0 => Some(format!("⦃(a,b)∣a=b∨a+b={c}⦄")),
        _ => None,
    }
}
