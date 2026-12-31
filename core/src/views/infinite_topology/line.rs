//! 数直線の集合がコンパクト・開・閉・有界・連結か。
//!
//! - 集合の形は `views/topology.rs` が正確に決める（区間・点・$\{\frac1n\}$ のような点の列・$\mathbb Z$・$\mathbb Q$）。コンパクトは「閉で有界」（ハイネ・ボレル）
//! - 平面・空間の集合は、条件の形から言えることだけ: $\le$・$\ge$・$=$ だけの条件は閉、$<$・$>$・$\ne$ だけなら開（どこでも連続な式のとき）。
//!   全体は開かつ閉な集合に分かれないので、入る点と入らない点が 1 つずつ見つかれば、もう片方ではない

use super::words::{Said, Trait};
use super::{lines, told, unknown};
use crate::functions::Func;
use crate::logic::components;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, SetE};
use crate::textbook::named_intervals::{as_set, opened};
use crate::views::set_of_sets::{bare, number_text, outside};
use crate::views::setmath::shape;
use crate::views::topology::{traits, Traits};
use crate::views::{Row, Shaped};

/// 主語の集合の文。数直線の話だと決まっているので、`U=(0,1)`・`K=[0,1]` と決めた名前は、点や数の並びでなく区間。横線は閉包
fn subject(text: &str) -> String {
    let t = as_set(bare(text)).or_else(|| as_set(text)).unwrap_or_else(|| text.to_string());
    let t = opened(&t, &lines()).map_or(t, |(t, used)| {
        used.iter().for_each(|n| crate::expand::note_used(n));
        t
    });
    t.replace("conj(", "@cl(")
}

/// 性質の真偽と、その理由
fn judged(t: &Traits, what: Trait) -> (Option<bool>, String) {
    let at = |p: &Option<crate::views::setmath::convex::Num>| p.as_ref().map(number_text);
    let closed = || match (t.closed, at(&t.missing)) {
        (Some(false), Some(p)) => format!("閉でない（{p} は、集合の点がいくらでも近くにあるのに、集合に入っていません）"),
        (Some(false), None) => "閉でない".into(),
        (Some(true), _) => "閉".into(),
        _ => "閉かどうかが決まりません".into(),
    };
    let open = || match (t.open, at(&t.edge)) {
        (Some(false), Some(p)) => format!("開でない（{p} のどんな近くにも、集合の外の点があります）"),
        (Some(false), None) => "開でない".into(),
        (Some(true), _) => "開".into(),
        _ => "開かどうかが決まりません".into(),
    };
    let bounded = || match t.bounded {
        Some(true) => "有界",
        Some(false) => "有界でない（いくらでも遠くに点があります）",
        None => "有界かどうかが決まりません",
    };
    let both = |a: Option<bool>, b: Option<bool>| match (a, b) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    };
    match what {
        Trait::Compact | Trait::Tight => {
            let v = both(t.closed, t.bounded);
            let reason = format!("{}・{}", closed(), bounded());
            (v, if what == Trait::Compact { format!("{reason}。ℝ の部分集合がコンパクトなのは、閉で有界なとき、そのときだけです") } else { reason })
        }
        Trait::Open => (t.open, open()),
        Trait::Closed => (t.closed, closed()),
        Trait::Clopen => (both(t.open, t.closed), format!("{}・{}", open(), closed())),
        Trait::Bounded => (t.bounded, bounded().into()),
        _ => (
            t.connected,
            match (t.connected, at(&t.gap)) {
                (Some(true), _) => "切れ目がありません（ℝ の連結な集合は、区間・1 点・空集合だけ）".into(),
                (Some(false), Some(p)) => format!("{p} の左右に、つながらない 2 つの部分に分かれます"),
                (Some(false), None) => "離れた部分に分かれます".into(),
                _ => "ひと続きかどうかが決まりません".into(),
            },
        ),
    }
}

/// どこでも連続な式か（分母・平方根・対数・床のないもの）
fn smooth(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(_) | Expr::Const(_) => true,
        Expr::Neg(a) => smooth(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => smooth(a) && smooth(b),
        Expr::Bin(BinOp::Div, a, b) => smooth(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, k) => smooth(a) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0),
        Expr::Call(Func::Abs | Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh, a) => a.iter().all(smooth),
        _ => false,
    }
}

/// 条件（「または」でつないだ「かつ」の並び）の形から、（開・閉）と言えるか。偽は「開でない」という意味ではない
fn by_form(f: &[Vec<Lit>]) -> Option<(bool, bool)> {
    let all: Vec<&Lit> = f.iter().flatten().collect();
    all.iter().all(|l| smooth(&l.l) && smooth(&l.r)).then(|| (all.iter().all(|l| matches!(l.op, Op::Lt | Op::Ne)), all.iter().all(|l| matches!(l.op, Op::Le | Op::Eq))))
}

/// 平面・空間の集合
fn wider(s: &SetE, row: &Row) -> Option<Traits> {
    let mut set = s.clone();
    for _ in 0..16 {
        let SetE::Named(n) = &set else { break };
        crate::expand::note_used(n);
        set = crate::expand::set_def(n)?;
    }
    // 直積は、因数ごとに
    if let Some(parts) = shape::factors(&set).filter(|p| p.len() > 1) {
        let parts: Vec<Traits> = parts.iter().map(traits).collect::<Result<_, _>>().ok()?;
        if parts.iter().any(|p| p.empty) {
            return Some(Traits { open: Some(true), closed: Some(true), bounded: Some(true), connected: Some(true), empty: true, ..Traits::default() });
        }
        let all = |f: fn(&Traits) -> Option<bool>| parts.iter().map(f).fold(Some(true), |a, b| if a == Some(false) || b == Some(false) { Some(false) } else { a.and(b) });
        return Some(Traits { open: all(|t| t.open), closed: all(|t| t.closed), bounded: all(|t| t.bounded), connected: all(|t| t.connected), ..Traits::default() });
    }
    let SetE::Builder { point, cond } = &set else { return None };
    let vars: Vec<String> = components(point).iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
    if vars.len() < 2 {
        return None;
    }
    // 有界: ある M で、どの点も |p|² ≤ M（多項式の条件なら、文の判定が決める）
    let within = || {
        let square = vars.iter().map(|v| Expr::Bin(crate::parser::BinOp::Pow, Box::new(Expr::Var(v.clone())), Box::new(Expr::Num(2.0)))).reduce(|a, b| Expr::Bin(crate::parser::BinOp::Add, Box::new(a), Box::new(b)))?;
        let under = |m: Expr| crate::parser::Formula::Chain(crate::parser::Chain { exprs: vec![square.clone(), m], rels: vec![crate::parser::Rel::Le], pos: vec![0; 2] });
        let quant = |exists: bool, var: &str, body: crate::parser::Formula| crate::parser::Formula::Quant { exists, var: var.into(), range: None, body: Box::new(body) };
        let all = |m: Expr| vars.iter().rev().fold(crate::parser::Formula::Implies(cond.clone(), Box::new(under(m))), |f, v| quant(false, v, f));
        // 数を 1 つ入れて成り立てば、有界
        if crate::judge::tried(&all(Expr::Num(10_000.0)), row.params) == Some(true) {
            return Some(true);
        }
        crate::judge::tried(&quant(true, "m′", all(Expr::Var("m′".into()))), row.params)
    };
    let whole = within;
    let cond = &shape::clauses(cond, &vars)?;
    let (open, closed) = by_form(cond).filter(|f| f.0 || f.1)?;
    // 入る点と入らない点（分数の格子の上で。等号は当たらないことが多いので、見つかったときだけ使う）
    let steps = [0.0, 0.5, 1.0, -0.5, -1.0, 2.0, -2.0, 5.0, -5.0, 100.0];
    let total = steps.len().pow(vars.len().min(3) as u32);
    let (mut inside, mut out) = (false, false);
    for k in 0..total {
        let p: Vec<f64> = (0..vars.len()).scan(k, |k, _| { let v = steps[*k % steps.len()]; *k /= steps.len(); Some(v) }).collect();
        let v = holds(cond, &vars, &p, row)?;
        inside |= v;
        out |= !v;
        if inside && out {
            break;
        }
    }
    let proper = inside && out;
    Some(Traits {
        open: if open { Some(true) } else { proper.then_some(false) },
        closed: if closed { Some(true) } else { proper.then_some(false) },
        bounded: if ringed(cond, &vars) { Some(true) } else if stretched(cond, &vars) { Some(false) } else { whole() },
        ..Traits::default()
    })
}

/// 点が条件に入るか（格子の点の座標は、浮動小数で正確な数だけを使う）
fn holds(f: &[Vec<Lit>], vars: &[String], p: &[f64], row: &Row) -> Option<bool> {
    let value = |e: &Expr| -> Option<f64> {
        let at = e.substitute(&|v: &str| vars.iter().position(|w| w == v).map(|k| Expr::Num(p[k])));
        crate::views::measure::number(&at, row.params).filter(|v| v.is_finite())
    };
    let one = |l: &Lit| -> Option<bool> {
        let (a, b) = (value(&l.l)?, value(&l.r)?);
        Some(match l.op {
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Eq => a == b,
            Op::Ne => a != b,
        })
    };
    let each: Vec<Vec<bool>> = f.iter().map(|c| c.iter().map(one).collect::<Option<_>>()).collect::<Option<_>>()?;
    Some(each.iter().any(|c| c.iter().all(|v| *v)))
}

/// 円や楕円の内側の条件（2 次の部分が正定値の式 ≤ 数）が、どの場合にも「かつ」で入っているか
fn ringed(f: &[Vec<Lit>], vars: &[String]) -> bool {
    let [x, y] = vars else { return false };
    let one = |l: &Lit| {
        // 係数 [1, x, y, x², xy, y²]
        shape::difference(l).and_then(|d| shape::poly(&d, [x, y])).is_some_and(|p| {
            let (a, b, c) = (p[3].v, p[4].v, p[5].v);
            l.op != Op::Ne && (a > 0.0 || l.op == Op::Eq && a < 0.0) && 4.0 * a * c - b * b > 1e-9 * (a * a + b * b + c * c)
        })
    };
    !f.is_empty() && f.iter().all(|c| c.iter().any(one))
}

/// 条件が 2 次以下の式 1 つで、2 次の部分が正と負の両方の値を取る（双曲線）か、1 次式だけ（直線・半平面）なら、有界でない
fn stretched(f: &[Vec<Lit>], vars: &[String]) -> bool {
    let ([x, y], [one]) = (vars, f) else { return false };
    let [l] = one.as_slice() else { return false };
    shape::difference(l).and_then(|d| shape::poly(&d, [x, y])).is_some_and(|p| {
        let (dx, dy, a, b, c) = (p[1].v, p[2].v, p[3].v, p[4].v, p[5].v);
        b * b - 4.0 * a * c > 1e-9 * (a * a + b * b + c * c) || a == 0.0 && b == 0.0 && c == 0.0 && (dx != 0.0 || dy != 0.0)
    })
}

/// 保存した行の、補集合だけの `ℝ∖((-∞,0)∪(1,∞))`: 数直線の集合の内包に（新しく打った行は `views/lines.rs` が読む）
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let t = row.source;
    if crate::views::lines::marked(row.settings) {
        return Ok(Shaped::No);
    }
    // ℝ∖{0}・ℝ∖ℚ・決めた集合の名前は、今までの道。区間を引く形だけ
    if !(t.starts_with("ℝ∖(") || t.starts_with("ℝ∖[")) || t.contains('⦃') || !outside(t, |c| "=≠∈∉⊆⊇⊂⊃∧∨⇒⇔<>≤≥∣,".contains(c)).is_empty() {
        return Ok(Shaped::No);
    }
    let text = subject(t);
    let known = crate::views::setmath::read(&text).is_ok_and(|s| traits(&s).is_ok());
    Ok(if known { Shaped::Rewrite(format!("⦃x∣x∈({text})⦄")) } else { Shaped::No })
}

pub(super) fn said(row: &Row, s: &Said) -> Result<Shaped, String> {
    let text = subject(&s.subject);
    let Ok(set) = crate::views::setmath::read(&text) else {
        // 「ω は閉じている」（微分形式）のような、集合でないものの開・閉は、ほかの機能の行
        if matches!(s.trait_, Trait::Open | Trait::Closed) {
            return Ok(Shaped::No);
        }
        return Ok(unknown(&format!("集合「{}」を読めません", crate::views::unbounded::tidy(&s.subject))));
    };
    // 平面・空間の集合が連結かは、条件の形から
    if s.trait_ == Trait::Connected {
        if let Some((v, why)) = super::connected::judged(&set) {
            return Ok(told(Some(v != s.not), &why));
        }
    }
    let found = match traits(&set) {
        _ if set == SetE::Empty => Traits { open: Some(true), closed: Some(true), bounded: Some(true), connected: Some(true), empty: true, ..Traits::default() },
        Ok(t) => t,
        Err(why) => match wider(&set, row) {
            Some(t) => t,
            None => return Ok(unknown(&why)),
        },
    };
    let flat = matches!(crate::logic::arity(&set, &crate::expand::set_def), Ok(1));
    let (v, mut why) = if found.empty { (Some(true), "空集合です".to_string()) } else { judged(&found, s.trait_) };
    if !flat {
        why = why.replace("ℝ の部分集合が", "ℝⁿ の部分集合が");
        if s.trait_ == Trait::Connected && !found.empty && v.is_none() {
            why = "平面・空間の集合がひと続きかは、直積・2 次以下の式 1 つの条件・凸な条件のときだけ決めます".into();
        }
    }
    Ok(told(v.map(|v| v != s.not), &why))
}
