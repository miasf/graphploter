//! 条件「$\sum\dots$ が収束」（文書 33 の TS4）。教科書の $\{x\mid\sum a_nx^n\text{ が収束}\}$・$\{z\in\mathbb C\mid\sum a_nz^n\text{ が収束}\}$ を、
//! 収束円の計算（[`crate::exact::circle`]）で、$-1\le x<1$・$\lvert z\rvert\le1\land z\ne1$ という、ふつうの条件に直す。
//! 直した後は今までの集合なので、∈・∪・上限・面積・名前を付ける、がそのまま使える。
//!
//! 解析器は「〜が収束」を印 `converges(Σ…) ∈ ℂ` にし、読み終わった所（と、定義の集合を引く所）で [`settle`]・[`settle_set`] が直す。
//! 証明できた答えだけを使う。周の上に確かめられない点がある・数の並びから見ただけの級数は、直さずに残して、使う所で誤り（[`why_not`]）を出す。
//! $\sum\dots\in\mathbb R$・$\sum\dots<\infty$ と書いた、変数のあるべき級数の条件も同じ

use std::cell::Cell;

use super::read::{endless, find, Series};
use crate::exact::circle::{Circle, Edge, Radius};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 印の命令の名前
pub(crate) const CONVERGES: &str = "converges";

thread_local! {
    /// 直さずに読んでいる間（行の級数そのものを取り出すとき）
    static RAW: Cell<bool> = const { Cell::new(false) };
    /// スライダーの今の値で計算した数の入る条件を作ったか（数を uniform にして、GLSL を作り直さないため。`equation.rs` の `LooseNumbers`）
    static MADE: Cell<bool> = const { Cell::new(false) };
}

/// 行を読む前に、印を消す
pub(crate) fn forget() {
    MADE.with(|m| m.set(false));
}

/// この行で、スライダーの値から条件を作ったか
pub(crate) fn made() -> bool {
    MADE.with(Cell::get)
}

/// 「e が収束」
pub(crate) fn mark(e: Expr) -> Formula {
    Formula::In(Expr::Op { op: CONVERGES.into(), args: vec![e] }, SetE::Numbers('ℂ'))
}

/// 文の頭が「が収束」などなら（文字の数, 発散か）。解析器の字句が使う
pub(crate) fn word(rest: &[char]) -> Option<(usize, bool)> {
    const WORDS: [(&str, bool); 12] = [
        ("が収束する", false),
        ("が収束", false),
        ("は収束する", false),
        ("は収束", false),
        ("converges", false),
        ("isconvergent", false),
        ("が発散する", true),
        ("が発散", true),
        ("は発散する", true),
        ("は発散", true),
        ("diverges", true),
        ("isdivergent", true),
    ];
    if !matches!(rest.first(), Some('が' | 'は' | 'c' | 'd' | 'i')) {
        return None;
    }
    WORDS.iter().find_map(|(w, out)| {
        let mut k = 0;
        for c in w.chars() {
            // is convergent の間の空白
            while k > 0 && rest.get(k) == Some(&' ') {
                k += 1;
            }
            if rest.get(k) != Some(&c) {
                return None;
            }
            k += 1;
        }
        Some((k, *out))
    })
}

/// 行の終わりが「〜が収束」「〜が発散」か（[`super::statement`] が早く断るため）
pub(super) fn ends_with_word(text: &str) -> bool {
    let chars: Vec<char> = text.trim_end().chars().collect();
    (0..chars.len()).rev().take(12).any(|k| word(&chars[k..]).is_some_and(|(n, _)| k + n == chars.len()))
}

/// 条件の中の級数（印・∈ ℝ・< ∞）
fn asked(f: &Formula) -> Option<&Expr> {
    match f {
        Formula::In(Expr::Op { op, args }, _) if op == CONVERGES => args.first(),
        Formula::In(e, SetE::Numbers('ℝ' | 'ℂ')) if endless(e).is_some() => Some(e),
        Formula::Chain(c) if c.rels == [Rel::Lt] && c.exprs[1].infinity_sign() == Some(1) && endless(&c.exprs[0]).is_some() => Some(&c.exprs[0]),
        _ => None,
    }
}

/// 印そのものか（∈ ℝ・< ∞ と書いたものは、直せなければ今までの道）
fn marked(f: &Formula) -> bool {
    matches!(f, Formula::In(Expr::Op { op, .. }, _) if op == CONVERGES)
}

/// 式を見る前に、級数の条件があるかを木を 1 度見て決める
fn mentions(f: &Formula) -> bool {
    match f {
        f if asked(f).is_some() => true,
        Formula::In(_, s) | Formula::Set(s) => inside(s),
        Formula::Not(a) => mentions(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(mentions),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => mentions(a) || mentions(b),
        Formula::Big { cond, body, .. } => mentions(cond) || mentions(body),
        Formula::Quant { body, range, .. } => mentions(body) || range.as_ref().is_some_and(|r| inside(r)),
        _ => false,
    }
}

fn inside(s: &SetE) -> bool {
    match s {
        SetE::Builder { cond, .. } => mentions(cond),
        SetE::Product(v) => v.iter().any(inside),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => inside(a) || inside(b),
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) | SetE::Inverse(a) => inside(a),
        SetE::Image(_, a) | SetE::Preimage(_, a) | SetE::Order(_, a, _) => inside(a),
        _ => false,
    }
}

/// 書いたままの条件を読んでいるか（[`written`]）
pub(crate) fn raw() -> bool {
    RAW.with(Cell::get)
}

/// 論理式の中の「〜が収束」を直したもの（無ければ None）
pub(crate) fn settle(f: &Formula) -> Option<Formula> {
    if raw() || super::super::complex_sets::is_later() || !mentions(f) {
        return None;
    }
    Some(formula(f, &[]))
}

/// [`settle`] の、集合 1 つ
pub(crate) fn settle_set(s: &SetE) -> Option<SetE> {
    if raw() || super::super::complex_sets::is_later() || !inside(s) {
        return None;
    }
    Some(set(s, &[]))
}

/// `letters` は、複素数の文字（$z\in\mathbb C$ と書いたもの）
fn formula(f: &Formula, letters: &[String]) -> Formula {
    let go = |f: &Formula| Box::new(formula(f, letters));
    if asked(f).is_some() {
        return decided(f, letters).unwrap_or_else(|| if marked(f) { refused(asked(f)) } else { f.clone() });
    }
    match f {
        Formula::In(p, s) => Formula::In(p.clone(), set(s, letters)),
        Formula::Set(s) => Formula::Set(set(s, letters)),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => {
            let own = [letters, &complex_letters(v)].concat();
            Formula::And(v.iter().map(|g| formula(g, &own)).collect())
        }
        Formula::Or(v) => Formula::Or(v.iter().map(|g| formula(g, letters)).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Nand(a, b) => Formula::Nand(go(a), go(b)),
        Formula::Nor(a, b) => Formula::Nor(go(a), go(b)),
        Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: go(cond), body: go(body) },
        Formula::Quant { exists, var, range, body } => {
            let mut own = letters.to_vec();
            if matches!(range.as_deref(), Some(SetE::Numbers('ℂ'))) {
                own.push(var.clone());
            }
            Formula::Quant { exists: *exists, var: var.clone(), range: range.as_ref().map(|r| Box::new(set(r, letters))), body: Box::new(formula(body, &own)) }
        }
        f => f.clone(),
    }
}

fn set(s: &SetE, letters: &[String]) -> SetE {
    let go = |s: &SetE| Box::new(set(s, letters));
    match s {
        SetE::Builder { point, cond } => SetE::Builder { point: point.clone(), cond: Box::new(formula(cond, letters)) },
        SetE::Product(v) => SetE::Product(v.iter().map(|s| set(s, letters)).collect()),
        SetE::Union(a, b) => SetE::Union(go(a), go(b)),
        SetE::Inter(a, b) => SetE::Inter(go(a), go(b)),
        SetE::Diff(a, b) => SetE::Diff(go(a), go(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a), go(b)),
        SetE::Complement(a) => SetE::Complement(go(a)),
        SetE::Boundary(a) => SetE::Boundary(go(a)),
        SetE::Closure(a) => SetE::Closure(go(a)),
        SetE::Interior(a) => SetE::Interior(go(a)),
        SetE::Exterior(a) => SetE::Exterior(go(a)),
        SetE::Image(n, a) => SetE::Image(n.clone(), go(a)),
        SetE::Preimage(n, a) => SetE::Preimage(n.clone(), go(a)),
        SetE::Order(op, a, r) => SetE::Order(*op, go(a), r.clone()),
        s => s.clone(),
    }
}

/// 「かつ」の中の $z\in\mathbb C$ の文字
fn complex_letters(v: &[Formula]) -> Vec<String> {
    v.iter().filter_map(|f| if let Formula::In(Expr::Var(n), SetE::Numbers('ℂ')) = f { Some(n.clone()) } else { None }).collect()
}

/// 計算の道具を作って `f` を呼ぶ（読んでいる途中に付いた注は捨てる）
fn with_reader<T>(f: impl FnOnce(&mut Expander) -> T) -> T {
    let defs = crate::expand::current_defs();
    let params = crate::expand::sliders();
    let mut x = Expander::new(&defs, &params);
    crate::expand::isolated(|| f(&mut x))
}

fn decided(f: &Formula, letters: &[String]) -> Option<Formula> {
    let e = asked(f)?;
    with_reader(|x| {
        match find(x, e, false) {
            Ok((series, _)) => {
                let circle = series.circle.as_ref().filter(|c| c.proven)?;
                if letters.contains(&series.letter) { disc(&series, circle) } else if series.complex { None } else { interval(&series, circle) }
            }
            // 変数の無い級数 Σ 1/n² が収束（印を書いたときだけ）
            Err(_) if marked(f) => super::read::settles(x, e).map(|v| if v { Formula::True } else { Formula::False }),
            Err(_) => None,
        }
    })
}

/// 決められない条件: 値を頼むと、わけの誤りになる式（[`super::undecided`]）との比べ。黙って、入る・入らないのどちらかにしない
fn refused(e: Option<&Expr>) -> Formula {
    let why = e.map_or(String::new(), |e| with_reader(|x| why_not(x, e)));
    chain(vec![Expr::Op { op: CONVERGES.into(), args: vec![Expr::Text(why)] }, Expr::Num(1.0)], vec![Rel::Eq])
}

fn chain(exprs: Vec<Expr>, rels: Vec<Rel>) -> Formula {
    Formula::Chain(Chain { pos: vec![0; exprs.len()], exprs, rels })
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 中心と半径の式
fn exprs(series: &Series, circle: &Circle) -> Option<(Expr, Expr)> {
    // スライダーで変わる級数は、式の形がいつも同じになるように数で
    if series.moving {
        MADE.with(|m| m.set(true));
        let a = series.center();
        let i = |v: f64| bin(BinOp::Mul, Expr::Num(v), Expr::Const(Constant::I));
        let center = if a.im == 0.0 && !series.complex { Expr::Num(a.re) } else { bin(BinOp::Add, Expr::Num(a.re), i(a.im)) };
        return Some((center, Expr::Num(circle.value().min(f64::MAX))));
    }
    let write = |t: &crate::exact::term::Term| crate::parser::parse(&crate::exact::latex::to_engine(t)).ok();
    let center = write(&series.split.center)?;
    let radius = match &circle.radius {
        Radius::At(Some(t), _) => write(t)?,
        Radius::At(None, v) => Expr::Num(*v),
        _ => Expr::Num(0.0),
    };
    Some((center, radius))
}

/// $a+R$・$a-R$（中心が 0 なら $R$・$-R$）
fn shifted(center: &Expr, op: BinOp, r: Expr) -> Expr {
    match (center, op) {
        (Expr::Num(0.0), BinOp::Add) => r,
        (Expr::Num(0.0), _) => Expr::Neg(Box::new(r)),
        _ => bin(op, center.clone(), r),
    }
}

/// 実数の変数の条件
fn interval(series: &Series, circle: &Circle) -> Option<Formula> {
    use crate::exact::circle::Verdict;
    let x = Expr::Var(series.letter.clone());
    let (center, radius) = exprs(series, circle)?;
    let everywhere = || Formula::In(x.clone(), SetE::Numbers('ℝ'));
    match (&circle.radius, circle.inside()) {
        (Radius::Infinite, true) => return Some(everywhere()),
        (Radius::Zero, true) => return Some(chain(vec![x, center], vec![Rel::Eq])),
        (Radius::Zero, false) => return Some(Formula::Ne(x, center)),
        (Radius::Infinite, false) => return Some(Formula::False),
        _ => {}
    }
    let (lo, hi) = (shifted(&center, BinOp::Sub, radius.clone()), shifted(&center, BinOp::Add, radius));
    let closed = |turn: f64| match circle.judge(turn).0 {
        Verdict::Converges => Some(true),
        Verdict::Diverges => Some(false),
        Verdict::Unknown => None,
    };
    let (left, right) = (closed(0.5)?, closed(0.0)?);
    let less = |closed: bool| if closed { Rel::Le } else { Rel::Lt };
    Some(if circle.inside() {
        chain(vec![lo, x, hi], vec![less(left), less(right)])
    } else {
        Formula::Or(vec![chain(vec![x.clone(), lo], vec![less(left)]), chain(vec![hi, x], vec![less(right)])])
    })
}

/// 複素数の変数の条件
fn disc(series: &Series, circle: &Circle) -> Option<Formula> {
    let z = Expr::Var(series.letter.clone());
    let (center, radius) = exprs(series, circle)?;
    match (&circle.radius, circle.inside()) {
        (Radius::Infinite, true) => return Some(Formula::In(z, SetE::Numbers('ℂ'))),
        (Radius::Zero, true) => return Some(chain(vec![z, center], vec![Rel::Eq])),
        (Radius::Zero, false) => return Some(Formula::Ne(z, center)),
        (Radius::Infinite, false) => return Some(Formula::False),
        _ => {}
    }
    let gap = Expr::Call(Func::Abs, vec![if center == Expr::Num(0.0) && !series.moving { z.clone() } else { bin(BinOp::Sub, z.clone(), center.clone()) }]);
    let bounded = |closed: bool| {
        let rel = if closed { Rel::Le } else { Rel::Lt };
        if circle.inside() { chain(vec![gap.clone(), radius.clone()], vec![rel]) } else { chain(vec![radius.clone(), gap.clone()], vec![rel]) }
    };
    match &circle.edge {
        Edge::All => Some(bounded(true)),
        Edge::Nowhere => Some(bounded(false)),
        Edge::Except(turns) => {
            let mut all = vec![bounded(true)];
            all.extend(turns.iter().map(|t| Formula::Ne(z.clone(), rim(&center, &radius, *t))));
            Some(Formula::And(all))
        }
        Edge::Partly | Edge::Unknown => None,
    }
}

/// 周の上の点 $a+Re^{2\pi it}$ の式
fn rim(center: &Expr, radius: &Expr, turn: f64) -> Expr {
    let i = Expr::Const(Constant::I);
    let quarter = turn * 4.0;
    if (quarter - quarter.round()).abs() < 1e-12 {
        let k = (quarter.round() as i64).rem_euclid(4);
        let r = if k % 2 == 0 { radius.clone() } else { bin(BinOp::Mul, radius.clone(), i) };
        return shifted(center, if k < 2 { BinOp::Add } else { BinOp::Sub }, r);
    }
    // 角が 2π の分数なら、分数のまま
    let q = (1..=720).find(|q| (turn * *q as f64 - (turn * *q as f64).round()).abs() < 1e-11 * *q as f64);
    let angle = match q {
        Some(q) => bin(BinOp::Div, bin(BinOp::Mul, Expr::Num(2.0 * (turn * q as f64).round()), Expr::Const(Constant::Pi)), Expr::Num(q as f64)),
        None => Expr::Num(turn * std::f64::consts::TAU),
    };
    let part = |f: Func| bin(BinOp::Mul, radius.clone(), Expr::Call(f, vec![angle.clone()]));
    let z = bin(BinOp::Add, part(Func::Cos), bin(BinOp::Mul, part(Func::Sin), i));
    shifted(center, BinOp::Add, z)
}

/// 直せなかったわけ
pub(super) fn why_not(x: &mut Expander, e: &Expr) -> String {
    match find(x, e, false) {
        Err(why) => format!("この Σ が収束する所を決められません: {why}"),
        Ok((s, _)) => match &s.circle {
            Some(c) if c.proven && matches!(c.edge, Edge::Partly | Edge::Unknown) => "収束円の周の上に、収束するかを確かめられない点があるので、集合を決められません（級数の行の ⚙「収束円と部分和」で、円と、点ごとの答えを見られます）".into(),
            Some(c) if c.proven => format!("{} が複素数の級数です（{} ∈ ℂ と書いてください）", s.letter, s.letter),
            Some(_) => "収束半径を、数の並びから見ただけで、証明できないので、集合を決められません（級数の行の ⚙「収束円と部分和」で見られます）".into(),
            None => "この Σ の収束半径を決められません".into(),
        },
    }
}

// ---------------------------------------------------------------------------
// 集合の行から級数を取り出す（⚙ の絵）
// ---------------------------------------------------------------------------

/// 行の全体が、級数の条件 1 つの集合 `⦃z∣…⦄`・`A=⦃z∣…⦄` なら、（名前, 集合）
pub(super) fn written(source: &str) -> Option<(Option<String>, SetE)> {
    let text = source.trim();
    let (name, right) = match text.strip_prefix('⦃') {
        Some(_) => (None, text),
        None => {
            let (left, right) = text.split_once('=')?;
            (Some(crate::expand::set_def_name(left)), right.trim())
        }
    };
    if !right.starts_with('⦃') {
        return None;
    }
    let before = RAW.with(|r| r.replace(true));
    let read = crate::parser::parse_set(right, &crate::expand::names());
    RAW.with(|r| r.set(before));
    read.ok().filter(inside).map(|s| (name, s))
}

/// [`written`] の集合の級数と、複素数の集合か
pub(super) fn series(x: &mut Expander, s: &SetE) -> Result<(Series, bool), String> {
    let SetE::Builder { cond, .. } = s else { return Err("Σ … が収束する点の集合 1 つの行で使えます".into()) };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let mut all = parts.iter().filter_map(asked);
    let (Some(e), None) = (all.next(), all.next()) else { return Err("Σ … が収束する条件 1 つの集合で使えます".into()) };
    let (series, _) = find(x, e, true)?;
    let complex = complex_letters(&parts).contains(&series.letter);
    Ok((series, complex))
}

/// 行の全体が「e が収束」「e が発散」なら、（e, 発散か）
pub(super) fn whole(source: &str) -> Option<(Expr, bool)> {
    let before = RAW.with(|r| r.replace(true));
    let read = crate::parser::parse_formula(source, &crate::expand::names());
    RAW.with(|r| r.set(before));
    let (f, apart) = match read.ok()? {
        Formula::Not(f) => (*f, true),
        f => (f, false),
    };
    match f {
        Formula::In(Expr::Op { op, mut args }, _) if op == CONVERGES => args.pop().map(|e| (e, apart)),
        _ => None,
    }
}
