//! 連分数の記法 `[a₀; a₁, a₂, …]`（計画 `docs/plan-ellipsis.md` = 文書 19 の EL6・D16）。
//!
//! 角括弧の中にセミコロンがあれば正則連分数 $a_0 + \cfrac{1}{a_1 + \cfrac{1}{a_2 + \cdots}}$ として読む（`parser.rs` が項を集めて
//! [`continued_fraction`] を呼ぶ）。書き直した先は今の記法だけなので、値・判定・厳密値は今の道がそのまま出す。
//!
//! - 有限 `[3; 7, 15, 1, 292]`: 分数の式 $3 + \frac{1}{7 + \frac{1}{15 + \cdots}}$（厳密値は分数）
//! - 周期の上線 `[1; \overline{2}]`・`[2; \overline{1, 4}]`（`latex.ts` は上線を `conj(…)` にするので、計算エンジンの文字では
//!   `[1; conj(2) ]`。連分数の括弧の中の上線は共役でなく周期）: 自分に似た入れ子（B）。$g_a(T) = \frac{1}{a + T}$ として、
//!   周期 $b_1, \dots, b_p$ の文脈 $F = g_{b_1} \circ \cdots \circ g_{b_p}$、前置き $P(T) = a_0 + g_{a_1}(\cdots g_{a_s}(T))$、種 0
//! - … `[1; 2, 2, 2, …]`・`[2; 1, 2, 1, 1, 4, 1, 1, 6, …]`: $a_1, a_2, \dots$ に EL2 の族（[`fit`]）を当て、
//!   同じ数なら B（文脈 $\frac{1}{a + T}$）、違えば番号の進む入れ子（C。文脈 $\frac{1}{a_j + T}$）。前置き $a_0 + T$、種 0
//!
//! どれも $m$ 段の打ち切りは $m$ 番目の近似分数 $[a_0; a_1, \dots, a_m]$。`[1; 1, 1, …]`・`[1; \overline{1}]` は
//! `1+\cfrac{1}{1+\cfrac{1}{1+\cdots}}`（EL3 は $T = 1 + \frac1T$、種 1）と、段ごとの値も極限もビットまで同じ
//! （$y_{m+1} = \mathrm{fl}(1/\mathrm{fl}(1 + y_m))$ の $\mathrm{fl}(1 + y_m)$ が EL3 の $x_m$ そのもの）。

use super::fit::{fit, lin_expr, Family, Index, Q};
use super::{close, const_value, free_name, nest, record, show, Reading, Shape};
use crate::nest::{HOLE, INDEX, OP};
use crate::parser::{BinOp, Expr};

/// `[1;]` の誤りの文
pub const EMPTY: &str = "連分数の項を書いてください（[1; 2, 2, 2, …] のように、; の後に a₁, a₂, … を書きます）";
/// 上線・… の後ろに項を書いたときの誤りの文
pub const AFTER_TAIL: &str = "連分数の周期の上線と … は、いちばん後ろに書いてください（[1; 2, \\overline{3, 4}]・[1; 2, 2, …]）";
/// 項の中に … があるときの誤りの文
pub const DOTS_FORM: &str = "連分数の … は「, …」の形で、いちばん後ろに書いてください（[1; 2, 2, 2, …]）";

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $g_a(T) = \frac{1}{a + T}$
fn step(a: Expr, inner: Expr) -> Expr {
    bin(BinOp::Div, Expr::Num(1.0), bin(BinOp::Add, a, inner))
}

/// 連分数の項から式を作る。`terms` は $a_1, a_2, \dots$（上線の前まで）、`period` は上線の中の項、`dots` は … があるか
pub fn continued_fraction(a0: Expr, terms: Vec<Expr>, period: Option<Vec<Expr>>, dots: bool) -> Result<Expr, String> {
    if terms.is_empty() && period.as_ref().is_none_or(Vec::is_empty) {
        return Err(EMPTY.into());
    }
    if let Some(block) = period {
        if block.is_empty() {
            return Err(EMPTY.into());
        }
        // 周期: F = g_{b_1} ∘ ⋯ ∘ g_{b_p}（重ね書きの … は同じ値）
        let mut context = Expr::Var(HOLE.into());
        for b in block.into_iter().rev() {
            context = step(b, context);
        }
        return Ok(nest_limit(context, prefix(a0, terms), Reading::periodic));
    }
    if !dots {
        // 有限: a₀ + 1/(a₁ + 1/(⋯ + 1/aₙ))
        let mut rest = terms.into_iter().rev();
        let mut v = rest.next().unwrap_or(Expr::Num(0.0));
        for a in rest {
            v = bin(BinOp::Add, a, bin(BinOp::Div, Expr::Num(1.0), v));
        }
        return Ok(bin(BinOp::Add, a0, bin(BinOp::Div, Expr::Num(1.0), v)));
    }
    let rule = rule(&terms)?;
    let term = match &rule {
        Rule::Fixed(e) => e.clone(),
        Rule::Family(f) => f.expr(Index { a: 1, b: -1 }, &Expr::Var(INDEX.into())),
    };
    let context = step(term, Expr::Var(HOLE.into()));
    let a0_shown = a0.clone();
    let out = nest_limit(context, bin(BinOp::Add, a0, Expr::Var(HOLE.into())), |_, _, _, used| Reading::terms(&a0_shown, &rule, used));
    Ok(out)
}

/// 前置き $P(T) = a_0 + g_{a_1}(\cdots g_{a_s}(T))$
fn prefix(a0: Expr, pre: Vec<Expr>) -> Expr {
    let mut inner = Expr::Var(HOLE.into());
    for a in pre.into_iter().rev() {
        inner = step(a, inner);
    }
    bin(BinOp::Add, a0, inner)
}

/// … の前の項 $a_1, a_2, \dots$ の規則
enum Rule {
    /// 同じ項のくり返し（書いた項のまま。同じ値を `\cfrac` で書いた行とビットをそろえるため）
    Fixed(Expr),
    /// 族（番号 j = k − 1。0 から）
    Family(Family),
}

/// … の前の項 $a_1, \dots, a_n$ の規則（[`fit`]。確かめの項の無い族は使わず（D4）、決まらなければ誤り（D6））
fn rule(terms: &[Expr]) -> Result<Rule, String> {
    // 同じ項（文字の式でも）がくり返すなら、書いた項のまま
    if terms.len() >= 2 && terms.iter().all(|t| *t == terms[0]) {
        return Ok(Rule::Fixed(terms[0].clone()));
    }
    let shown = || terms.iter().map(show::plain).collect::<Vec<_>>().join(", ");
    let values: Option<Vec<f64>> = terms.iter().map(const_value).collect();
    let qs: Option<Vec<Q>> = values.as_ref().and_then(|vs| vs.iter().map(|&v| Q::from_f64(v)).collect());
    let Some(qs) = qs else { return Err(format!("連分数の項 {}, … の規則を読み取れません（… の前の項は数で書いてください）", shown())) };
    if terms.len() < 3 {
        return Err(format!("連分数の項 {}, … の規則を決めるには、… の前に項を 3 つ以上書いてください（同じ数のくり返しなら 2 つ）", shown()));
    }
    let families = fit(&qs, 0, 0);
    let Some(best) = families.first().cloned() else { return Err(format!("連分数の項 {}, … の規則を読み取れません", shown())) };
    // D6: 同じ鍵の族で、次の値が食い違うものがあれば決めない
    let from = qs.len() as i64;
    let next = best.next(from, 5);
    if families[1..].iter().any(|f| f.key() == best.key() && f.next(from, 5).iter().zip(&next).any(|(x, y)| !close(*x, *y))) {
        return Err(format!("連分数の項 {}, … の規則が 1 つに決まりません（もう 1 項書いてください）", shown()));
    }
    Ok(Rule::Family(best))
}

/// `@seqlim(m, ∞) #nest(m, 文脈, 0, 前置き, 0)`（EL3 と同じ形）。読み方の文を残す
fn nest_limit(context: Expr, prefix: Expr, reading: impl Fn(&Expr, &Expr, &Expr, &[String]) -> Reading) -> Expr {
    let seed = Expr::Num(0.0);
    let mut used = Vec::new();
    for e in [&context, &prefix] {
        e.collect_vars(&mut used);
    }
    record(reading(&context, &seed, &prefix, &used));
    let m = free_name(&used, &["m", "n", "N", "M", "l"]);
    let body = Expr::Op { op: OP.into(), args: vec![Expr::Var(m.clone()), context, seed, prefix, Expr::Num(0.0)] };
    Expr::Binder { op: "seqlim".into(), var: m, args: vec![Expr::Num(f64::INFINITY)], body: Box::new(body) }
}

impl Reading {
    /// 周期の上線: 入れ子の読み方（「$a_0 + T,\ T = \frac{1}{b + T}$（種 0）」。同じ値を `\cfrac` で書いた行と同じ文）
    fn periodic(context: &Expr, seed: &Expr, prefix: &Expr, used: &[String]) -> Reading {
        nest::reading(context, seed, prefix, true, used, Shape::ContinuedFraction)
    }

    /// …: 項の規則（「$a_0 = 2,\ a_k = 2^k\ (k = 1, 2, 3, \ldots)$」）。交互の族は余りごとに
    /// 「$a_{3j+1} = 1,\ a_{3j+2} = 2j + 2,\ a_{3j+3} = 1\ (j = 0, 1, 2, \ldots)$」（$e$ の連分数）
    fn terms(a0: &Expr, rule: &Rule, used: &[String]) -> Reading {
        let a = free_name(used, &["a", "b", "c", "u"]);
        let mut latex = format!("{a}_{{0}}={}", show::tex(a0));
        match rule {
            Rule::Family(Family::Interleave(subs)) => {
                let j = free_name(used, &["j", "i", "n", "k"]);
                let v = Expr::Var(j.clone());
                for (r, sub) in subs.iter().enumerate() {
                    let at = lin_expr(Q::int(subs.len() as i64), &v, Q::int(r as i64 + 1));
                    latex += &format!(",\\quad {a}_{{{}}}={}", show::tex(&at), show::tex(&sub.expr(Index { a: 1, b: 0 }, &v)));
                }
                latex += &format!("\\quad\\left({j}=0,1,2,\\ldots\\right)");
            }
            _ => {
                let k = free_name(used, &["k", "j", "i", "n"]);
                let general = match rule {
                    Rule::Fixed(e) => e.clone(),
                    Rule::Family(f) => f.expr(Index { a: 1, b: -1 }, &Expr::Var(k.clone())),
                };
                latex += &format!(",\\quad {a}_{{{k}}}={}\\quad\\left({k}=1,2,3,\\ldots\\right)", show::tex(&general));
            }
        }
        Reading { shape: Shape::ContinuedFraction, latex, rewritten: String::new() }
    }
}
