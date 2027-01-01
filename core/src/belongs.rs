//! 点 1 つの所属 `p ∈ S` の真偽（文書 26 の SN6）。集合の条件を木のままたどり、数の比べは元の式から決める。
//!
//! - 数の比べ（[`Judge::compare`]）: 差を厳密値の道の式にして、有理数・平方根の和ならちょうど、ほかは高い精度の値で符号を決める。
//!   値が 0 と見分けられず、記号でも 0 と示せないときは「決められない」（差が小さいだけでは、等しいとも、どちらが大きいとも言わない）
//! - ℚ（[`rational`]）: 小数の近さでなく式の形で決める（平方根の和・累乗根・π や e の多項式・有理数の対数・有理数の角の三角関数など）。
//!   π + e のように知られていない・式から決められないものは「決められない」
//! - ∃（像の内包 {f(t) ∣ t ∈ S}・合成・⋃）: 有限集合は要素ごと、等式を解いた値を代入（正確）、2 次以下などの消去（[`crate::logic::eliminate`]）、
//!   数直線の計算（[`crate::line_set`]。数値）、整数の変数は 0 に近い順に調べる（時間で区切る）
//!
//! 真偽は 3 つ目の「決められない」を持って「かつ・または・でない」を計算するので、片方だけで決まるときは答えが出る

mod near;
pub(crate) mod regions;

use crate::eval::{Params, Program};
use crate::exact::num::{self, Int, Rat};
use crate::exact::term::{Atom, Term};
use crate::exact::{algebraic, assume, ball, convert, simplify, zero_test, Budget};
use crate::functions::Func;
use crate::line_set::{self, LineSet};
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;
use std::cell::{Cell, RefCell};

/// 数の式 1 つを厳密値の道にする仕事の量の上限（打つたびに計算するので小さく）
const WORK: u64 = 300_000;
/// 整数の変数を順に調べる時間 [ms] と、時間を固定したテストでの個数
const SEARCH_MS: f64 = 200.0;
const SEARCH_STEPS: usize = 4_000;
/// 集合の定義・∃ の入れ子の深さ（自分自身を使う定義で止まらないように。定義 1 段で、名前と中身の 2 つ進む）
const MAX_DEPTH: usize = 4 * crate::expand::cycles::MAX_NESTING;

/// 所属の答え。`Unsure` は、その理由
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Yes,
    No,
    Unsure(String),
}

impl Answer {
    fn of(b: bool) -> Answer {
        if b { Answer::Yes } else { Answer::No }
    }

    fn not(self) -> Answer {
        match self {
            Answer::Yes => Answer::No,
            Answer::No => Answer::Yes,
            u => u,
        }
    }
}

enum Stop {
    /// 点の外の変数（座標など）が残る。真偽の行ではない
    Free,
    Fail(String),
}

impl From<String> for Stop {
    fn from(e: String) -> Stop {
        Stop::Fail(e)
    }
}

type Eliminate<'a> = &'a dyn Fn(&Formula) -> Result<(Formula, Vec<String>), String>;

/// 点 `p` が集合 `set` に入るか。点か条件に、座標などの決まらない変数があれば None
pub fn judge(p: &Expr, set: &SetE, params: &Params, eliminate: Eliminate) -> Option<Result<Answer, String>> {
    // 選んだ元 c は、選んだ値の式で
    let chosen = if crate::views::choice::mentioned(p) { crate::expand::expand(p, params).ok() } else { None };
    let p = chosen.as_ref().unwrap_or(p);
    let point = match p {
        Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| p.clone()),
        _ => p.clone(),
    };
    let j = Judge { params, eliminate, numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    // 値が組の関数の呼び出し F(1, 2) は、成分の組に
    let point = match (&point, crate::expand::expand(&point, params)) {
        (Expr::Tuple(_), _) => point,
        (_, Ok(t @ Expr::Tuple(_))) => t,
        _ => point,
    };
    let items = crate::relation::order::flat_points(&point);
    for e in &items {
        match j.number(e) {
            Ok(n) if n.value.is_none() && !n.huge => {
                crate::expand::add_note("左辺に値がありません");
                return Some(Ok(Answer::No));
            }
            Ok(_) => {}
            // 1 文字の名前だけの左辺は、点の定義の忘れかもしれないので、集合の側の誤りに任せる
            Err(Stop::Fail(e)) if e.starts_with("変数 '") && !matches!(p, Expr::Var(_)) => return Some(Err(e)),
            Err(_) => return None,
        }
    }
    let answer = match j.set(&point, set, 0) {
        Ok(a) => a,
        Err(Stop::Free) => return None,
        Err(Stop::Fail(e)) => return Some(Err(e)),
    };
    if j.numeric.get() && !matches!(answer, Answer::Unsure(_)) {
        crate::expand::add_note("数値で確かめた");
    }
    Some(Ok(answer))
}

/// 数とパラメータだけの式の、丸めていない有理数の値（分からなければ None）
pub(crate) fn exact_rational(e: &Expr, params: &Params) -> Option<Rat> {
    let judge = Judge { params, eliminate: &|_| Err(String::new()), numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    let n = judge.number(e).ok().filter(|n| !n.rounded)?;
    n.term.as_ref().and_then(Term::as_rat).cloned()
}

/// 分母・分子の小さい有理数か、その π 倍か。集合の端の値と、小数の近さで取り違えない数（1 + 10⁻²⁰・erf(10)・10²⁰π は違う）
pub(crate) fn short_number(e: &Expr, params: &Params) -> bool {
    let most = Int::from(1_000_000);
    let by_pi = Expr::Bin(crate::parser::BinOp::Div, Box::new(e.clone()), Box::new(Expr::Const(crate::parser::Constant::Pi)));
    let short = |q: &Rat| Int::from(q.denominator().clone()) <= most && *q.numerator() <= most && -q.numerator().clone() <= most;
    exact_rational(e, params).as_ref().is_some_and(short) || simple_term(&by_pi, params).as_ref().and_then(Term::as_rat).is_some_and(short)
}

/// 数の式の、簡約した厳密な形
fn simple_term(e: &Expr, params: &Params) -> Option<Term> {
    let t = exact(e, params)?.0;
    Some(crate::exact::with_work_limit(WORK, || simplify::simplify(&t, &assume::Assumptions::new(), simplify::Prefer::Expanded, &Budget::new(WORK))).0)
}

/// 座標の無い文の真偽。決まらない・数値の近さでしか分からなければ None
pub(crate) fn holds(f: &Formula, params: &Params) -> Option<bool> {
    let judge = Judge { params, eliminate: &|_| Err(String::new()), numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    let answer = judge.formula(f, 0).ok()?;
    match answer {
        _ if judge.numeric.get() => None,
        Answer::Yes => Some(true),
        Answer::No => Some(false),
        Answer::Unsure(_) => None,
    }
}

/// 数とスライダーだけの式 a と b の大小（−1・0・1。±∞ も）。丸めた値の近さでしか分からなければ None
pub(crate) fn order(a: &Expr, b: &Expr, params: &Params) -> Option<i32> {
    match (a.infinity_sign(), b.infinity_sign()) {
        (None, None) => {}
        (p, q) => return Some((p.unwrap_or(0) - q.unwrap_or(0)).signum()),
    }
    let judge = Judge { params, eliminate: &|_| Err(String::new()), numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    let (a, b) = (judge.number(a).ok()?, judge.number(b).ok()?);
    let sign = judge.compare(&a, &b)?;
    (!judge.numeric.get() && a.value?.im == 0.0 && b.value?.im == 0.0).then_some(sign)
}

/// 数とスライダーだけの式 a と b（複素数でもよい）が等しいか。丸めた値の近さでしか分からなければ None
pub(crate) fn equal(a: &Expr, b: &Expr, params: &Params) -> Option<bool> {
    let judge = Judge { params, eliminate: &|_| Err(String::new()), numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    let (x, y) = (judge.number(a).ok()?, judge.number(b).ok()?);
    let (p, q) = (x.value?, y.value?);
    // 離れていれば、違う
    if (p - q).norm() > 1e-6 * (1.0 + p.norm().max(q.norm())) {
        return Some(false);
    }
    let sign = judge.compare(&x, &y);
    (!judge.numeric.get()).then_some(sign == Some(0))
}

/// 数の式の値
struct Number {
    /// 厳密値の道の式（作れなければ None）
    term: Option<Term>,
    /// 近似値（値が無い・有限でなければ None）
    value: Option<C>,
    /// 16 桁以上の小数の字句がある（計算の途中で丸めた値。厳密に比べない）
    rounded: bool,
    /// 値はあるが、大きすぎて近似値が無い（$2^{10^9}$）。値が無い（1/0）のとは違う
    huge: bool,
}

const HUGE: &str = "途中の数が大きすぎて、計算できません";
pub(crate) const CLOSE: &str = "左右の差は 10⁻⁹ より小さい。等しいかは確かめていません";

/// 数・文字の四則と整数乗の大小だけでできた、実数を動く ∃・∀ か
fn plain_reals(f: &Formula) -> bool {
    fn plain(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Var(_) => true,
            Expr::Neg(a) => plain(a),
            Expr::Bin(BinOp::Pow, a, k) => plain(a) && matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (0.0..=4.0).contains(&k)),
            Expr::Bin(BinOp::Div, a, b) => plain(a) && matches!(**b, Expr::Num(b) if b != 0.0),
            Expr::Bin(_, a, b) => plain(a) && plain(b),
            _ => false,
        }
    }
    match f {
        Formula::True | Formula::False => true,
        Formula::Chain(c) => c.exprs.iter().all(plain),
        Formula::Ne(a, b) => plain(a) && plain(b),
        Formula::Not(a) => plain_reals(a),
        Formula::And(v) | Formula::Or(v) => v.iter().all(plain_reals),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => plain_reals(a) && plain_reals(b),
        Formula::Quant { range, body, .. } => {
            let real = match range.as_deref() {
                None | Some(SetE::Numbers('ℝ')) => true,
                Some(SetE::Interval { lo, hi, .. }) => [lo, hi].into_iter().all(|e| e.infinity_sign().is_some() || plain(e)),
                _ => false,
            };
            real && plain_reals(body)
        }
        _ => false,
    }
}

/// 途中の値が倍精度の範囲を超える（大きすぎて ∞・小さすぎて 0 になる）式か。0 で割るなど、値の無い式は [`Judge::has_value`] が見る
fn passes_limits(e: &Expr, params: &Params) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|x| {
        if !found.get() && matches!(x, Expr::Call(..) | Expr::Bin(..)) {
            if let Ok(p) = Program::compile_with(x, &[], params) {
                let mut out = [C::new(0.0, 0.0)];
                p.eval_batch(&[], &mut out);
                let small = matches!(x, Expr::Call(Func::Exp, _) | Expr::Bin(BinOp::Pow, ..)) && out[0] == C::new(0.0, 0.0);
                found.set(out[0].re.is_infinite() || out[0].im.is_infinite() || small && !is_exact_zero(x, params));
            }
        }
        None
    });
    found.get()
}

/// 値のある式 `e` の途中の値が、倍精度の範囲を超えるか（$\frac1{\cosh^2a}$ の a = 1000）
pub(crate) fn overflows(e: &Expr, params: &Params) -> bool {
    let judge = Judge { params, eliminate: &|_| Err(String::new()), numeric: Cell::new(false), close: Cell::new(false), names: Cell::new(0), until: RefCell::new(None) };
    passes_limits(e, params) && judge.has_value(e)
}

/// 値が実数か（丸めだけの虚部は実数とみる）
fn on_real_line(v: C) -> bool {
    crate::eval::as_real(v).is_finite()
}

struct Judge<'a> {
    params: &'a Params,
    eliminate: Eliminate<'a>,
    /// 数値の近さで決めた所がある
    numeric: Cell<bool>,
    /// 直前の比べ（[`Judge::compare`]）は、値が近すぎて決まらなかった
    close: Cell<bool>,
    /// 束縛した変数の付け替えの番号
    names: Cell<usize>,
    /// 整数を順に調べる締め切り（時刻, 残りの個数）
    until: RefCell<Option<(f64, usize)>>,
}

/// 番号で並べた集合の読み（[`Judge::indexed`]）
enum Indexed {
    Lattice(crate::logic::lattice::Lattice, Formula),
    Set(SetE),
}

/// 所属の判定が付け替えた ∃ の変数の名前か
pub(crate) fn is_quantified(name: &str) -> bool {
    name.strip_prefix("#e").is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

fn chain(l: Expr, rel: Rel, r: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, r], rels: vec![rel], pos: vec![0, 0] })
}

/// 「かつ」を平らに並べる。組どうしの等式・3 つ以上の連鎖は 1 つずつに分ける
fn flatten(f: &Formula, out: &mut Vec<Formula>) {
    match f {
        Formula::True => {}
        Formula::And(v) => v.iter().for_each(|g| flatten(g, out)),
        Formula::Chain(c) => {
            for (k, rel) in c.rels.iter().enumerate() {
                match (&c.exprs[k], &c.exprs[k + 1]) {
                    (Expr::Tuple(a), Expr::Tuple(b)) if *rel == Rel::Eq && a.len() == b.len() => {
                        out.extend(a.iter().zip(b).map(|(a, b)| chain(a.clone(), Rel::Eq, b.clone())));
                    }
                    (a, b) => out.push(chain(a.clone(), *rel, b.clone())),
                }
            }
        }
        f => out.push(f.clone()),
    }
}

fn uses(f: &Formula, var: &str) -> bool {
    // 外側の ∃ の変数は、中の集合 {k/2ⁿ ∣ k ∈ ℤ} の要素の式に出てきても外の名前（`logic.rs` の `bound_names`）
    if is_quantified(var) {
        let found = Cell::new(false);
        f.rewrite_exprs(&|e| {
            found.set(found.get() || matches!(e, Expr::Var(v) if v == var));
            None
        });
        return found.get();
    }
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    vars.iter().any(|v| v == var)
}

/// 整数の条件 sin(πu) = 0（`logic.rs` の ℤ の書き直し）の u
fn integer_argument<'a>(l: &'a Expr, r: &Expr) -> Option<&'a Expr> {
    match (l, r) {
        (Expr::Call(Func::Sin, a), Expr::Num(0.0)) => match a.as_slice() {
            [Expr::Bin(BinOp::Mul, k, u)] if **k == Expr::Const(Constant::Pi) => Some(u),
            _ => None,
        },
        _ => None,
    }
}

/// 「かつ」の項が、変数 v は整数と言っているか
fn is_whole(terms: &[Formula], v: &str) -> bool {
    terms.iter().any(|t| match t {
        Formula::In(Expr::Var(n), SetE::Numbers('ℤ' | 'ℕ')) => n == v,
        Formula::Chain(c) => c.rels == [Rel::Eq] && matches!(integer_argument(&c.exprs[0], &c.exprs[1]), Some(Expr::Var(n)) if n == v),
        _ => false,
    })
}

impl Judge<'_> {
    fn note_numeric(&self) {
        self.numeric.set(true);
    }

    // ------------------------------------------------------------ 数

    fn number(&self, e: &Expr) -> Result<Number, Stop> {
        let open = crate::expand::expand(e, self.params).map_err(Stop::Fail)?;
        let mut vars = Vec::new();
        open.collect_vars(&mut vars);
        if vars.iter().any(|v| !self.params.contains_key(v)) {
            // 座標でも束縛でもない、決めていない名前: その名前の誤り（画面が「スライダーを追加」を出す）
            let unknown = vars.iter().all(|v| self.params.contains_key(v) || !(crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || v.starts_with(['#', ' '])));
            return Err(match crate::eval::param_error_in(&open, &[], self.params) {
                Some(e) if unknown => Stop::Fail(e),
                _ => Stop::Free,
            });
        }
        // 使ったスライダーを数える
        crate::expand::numbers(std::slice::from_ref(&open), self.params);
        // 書いたままで読めない記法（下限 inf・集合までの距離など）は、丸めずに展開した式で
        let read = exact(e, self.params).or_else(|| match crate::expand::expand_exactly(e, self.params) {
            (Ok(e), false) => exact(&e, self.params),
            _ => None,
        });
        // 厳密に読めた式は、読んだ数に丸めた小数があるか（展開で畳んだ 0.1 + 0.2 は、元の式からは丸めていない）
        let coarse = read.as_ref().map(|t| t.1);
        let term = read.map(|t| t.0);
        let mut beyond = false;
        let value = Program::compile_with(&open, &[], self.params).ok().and_then(|p| {
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            beyond = out[0].re.is_infinite() || out[0].im.is_infinite() || out[0].re.is_nan() && passes_limits(&open, self.params);
            (out[0].re.is_finite() && out[0].im.is_finite()).then_some(out[0])
        });
        // √(−1) は、実数の計算では値が無い。複素数の値があるかは厳密値の道の式で
        let value = value.or_else(|| {
            let (re, im) = ball::value(term.as_ref()?, 64).ok()?.to_f64();
            (re.is_finite() && im.is_finite()).then_some(C::new(re, im))
        });
        // tan(π/2) のように、丸めで有限の値になる所: 値のある条件を、元の式で確かめる
        let value = match value {
            Some(_) if term.is_none() && !self.has_value(&open) => None,
            v => v,
        };
        let rounded = coarse.unwrap_or_else(|| has_rounded_number(&open) || vars.iter().any(|v| self.params.get(v).is_some_and(|c| is_rounded(c.re) || is_rounded(c.im)) && convert::written_term(v, self.params).is_none()));
        let huge = value.is_none() && beyond && e.infinity_sign().is_none() && self.has_value(&open);
        Ok(Number { term, value, rounded, huge })
    }

    /// 割る数・対数の中・極などが 0 でないか（ちょうど 0 と分かるときだけ偽）
    fn has_value(&self, e: &Expr) -> bool {
        match e {
            Expr::Neg(a) => self.has_value(a),
            Expr::Bin(op, a, b) => self.has_value(a) && self.has_value(b) && !(*op == BinOp::Div && is_exact_zero(b, self.params)),
            Expr::Call(f, args) => {
                let pole = |g: Func| is_exact_zero(&Expr::Call(g, args.clone()), self.params);
                args.iter().all(|a| self.has_value(a))
                    && match f {
                        Func::Tan | Func::Sec => !pole(Func::Cos),
                        Func::Cot | Func::Csc => !pole(Func::Sin),
                        Func::Ln | Func::Log10 => !is_exact_zero(&args[0], self.params),
                        _ => true,
                    }
            }
            _ => true,
        }
    }

    /// 値が近すぎて、等しいかどうかも大小も決まらない比べだった
    fn note_close(&self) {
        self.close.set(true);
        self.note_numeric();
    }

    /// 2 つの数の差の符号（同じなら 0）。複素数なら、同じときだけ Some(0)。`close` が立てば、0 は「近い」だけ
    fn compare(&self, a: &Number, b: &Number) -> Option<i32> {
        self.close.set(false);
        let (x, y) = (a.value?, b.value?);
        let scale = 1.0 + x.norm().max(y.norm());
        let near = (x - y).norm() <= 1e-9 * scale;
        let sign = |d: f64| if d < 0.0 { -1 } else { 1 };
        let real = |z: C| crate::eval::as_real(z).is_finite();
        let approximate = || {
            if near {
                self.note_close();
                Some(0)
            } else if real(x) && real(y) {
                Some(sign(x.re - y.re))
            } else {
                None
            }
        };
        if (a.rounded || b.rounded) && near {
            // 丸めた小数でも、同じ数から同じ値になるもの（格子の点 a の a < a）は、差がちょうど 0
            if let (Some(s), Some(t)) = (&a.term, &b.term) {
                if crate::exact::term::sub(s.clone(), t.clone()).is_zero() {
                    self.note_numeric();
                    return Some(0);
                }
            }
            return approximate();
        }
        let (Some(s), Some(t)) = (&a.term, &b.term) else { return approximate() };
        let d = crate::exact::term::sub(s.clone(), t.clone());
        if let Some(q) = d.as_rat() {
            return Some(num::sign(q));
        }
        if let Some(q) = algebraic::of_term(&d) {
            return Some(q.sign());
        }
        // 0 らしい差は、桁を 8000 まで増やす前に、式の計算で 0 と示せるか（同じ値の辺を比べるたびに、いちばん重い計算をしていた）
        if ball::eval(&d, 160).is_ok_and(|v| v.contains_zero()) && zero_test::is_zero(&d, "x") == zero_test::Verdict::Zero {
            return Some(0);
        }
        if let Some((s, _)) = crate::claim::sure_sign(&d) {
            return Some(s);
        }
        match ball::value(&d, 64) {
            Ok(v) if !v.contains_zero() => approximate().filter(|s| *s != 0),
            Ok(_) => {
                if zero_test::is_zero(&d, "x") != zero_test::Verdict::Zero {
                    self.note_close();
                }
                Some(0)
            }
            Err(_) => approximate(),
        }
    }

    /// 倍精度に収まらない数との差の符号を、厳密値の道の式で（決まらなければ None）
    fn beyond(&self, a: &Number, b: &Number) -> Option<i32> {
        if a.rounded || b.rounded || a.value.is_none() && !a.huge || b.value.is_none() && !b.huge {
            return None;
        }
        let d = crate::exact::term::sub(a.term.clone()?, b.term.clone()?);
        if let Some(q) = d.as_rat() {
            return Some(num::sign(q));
        }
        if let Some((s, _)) = crate::claim::sure_sign(&d) {
            return Some(s);
        }
        (zero_test::is_zero(&d, "x") == zero_test::Verdict::Zero).then_some(0)
    }

    /// 倍精度に収まらない数が、実数か（決まらなければ None）
    fn huge_real(&self, n: &Number) -> Option<bool> {
        n.term.as_ref().and_then(|t| ball::value(t, 64).ok()).map(|v| v.is_real())
    }

    /// 値が実数でない数か（i・1 + i）
    fn off_line(&self, p: &Expr) -> bool {
        self.number(p).is_ok_and(|n| n.value.is_some_and(|v| !on_real_line(v)))
    }

    fn holds(&self, l: &Expr, op: Op, r: &Expr) -> Result<Answer, Stop> {
        if op == Op::Eq || op == Op::Ne {
            if let Some(u) = integer_argument(l, r) {
                let whole = self.integer(&self.number(u)?);
                return Ok(if op == Op::Eq { whole } else { whole.not() });
            }
        }
        // ±∞ との比べ
        match (l.infinity_sign(), r.infinity_sign()) {
            (None, None) => {}
            (Some(a), Some(b)) => return Ok(Answer::of(if a == b { matches!(op, Op::Le | Op::Eq) } else { op == Op::Ne || (a < b && op != Op::Eq) })),
            // 大小は実数どうしだけ（i < ∞ は成り立たない。文書 34 の NS1）
            (Some(a), None) if self.number(r)?.huge => return Ok(self.huge_real(&self.number(r)?).map_or_else(|| Answer::Unsure(HUGE.into()), |real| Answer::of(op == Op::Ne || real && a < 0 && op != Op::Eq))),
            (None, Some(b)) if self.number(l)?.huge => return Ok(self.huge_real(&self.number(l)?).map_or_else(|| Answer::Unsure(HUGE.into()), |real| Answer::of(op == Op::Ne || real && b > 0 && op != Op::Eq))),
            (Some(a), None) => return Ok(Answer::of(self.number(r)?.value.is_some_and(|v| op == Op::Ne || (a < 0 && op != Op::Eq && on_real_line(v))))),
            (None, Some(b)) => return Ok(Answer::of(self.number(l)?.value.is_some_and(|v| op == Op::Ne || (b > 0 && op != Op::Eq && on_real_line(v))))),
        }
        let (a, b) = (self.number(l)?, self.number(r)?);
        if a.huge || b.huge {
            return Ok(match self.beyond(&a, &b) {
                Some(s) => Answer::of(match op {
                    Op::Ne => s != 0,
                    Op::Eq => s == 0,
                    Op::Le => s <= 0,
                    Op::Lt => s < 0,
                }),
                None => Answer::Unsure(HUGE.into()),
            });
        }
        // 値の無い条件は成り立たない
        if a.value.is_none() || b.value.is_none() {
            return Ok(Answer::No);
        }
        let sign = self.compare(&a, &b);
        if self.close.get() {
            return Ok(Answer::Unsure(CLOSE.into()));
        }
        Ok(Answer::of(match (op, sign) {
            (Op::Ne, s) => s != Some(0),
            (_, None) => false,
            (Op::Eq, Some(s)) => s == 0,
            (Op::Le, Some(s)) => s <= 0,
            (Op::Lt, Some(s)) => s < 0,
        }))
    }

    /// 整数か。丸めた値しか無ければ、整数からのずれが丸めの幅に埋もれる大きな数では決めない
    /// （0.333… × 2⁴⁰ は、大きさに比べれば「ほぼ整数」。1/3 ∈ {k/2ⁿ} を真としていた。文書 26 の SN14）
    fn integer(&self, n: &Number) -> Answer {
        if n.huge {
            return match n.term.as_ref().and_then(Term::as_rat) {
                Some(q) if !n.rounded => Answer::of(num::as_int(q).is_some()),
                _ => Answer::Unsure(HUGE.into()),
            };
        }
        let Some(v) = n.value else { return Answer::No };
        if let Some(q) = n.term.as_ref().and_then(Term::as_rat) {
            if !n.rounded {
                return Answer::of(num::as_int(q).is_some());
            }
        }
        let k = v.re.round();
        if n.rounded || n.term.is_none() {
            if v.norm() > 1e11 {
                return Answer::Unsure("大きな数の丸めた値からは、整数かどうかが分かりません".into());
            }
            let near = (v - C::new(k, 0.0)).norm() <= (1e-9 * (1.0 + v.norm())).min(1e-3);
            return if near { Answer::Unsure("整数にとても近い値ですが、ちょうど整数かは確かめていません".into()) } else { Answer::No };
        }
        let whole = Number { term: num::rat_of_literal(k).map(Term::Num), value: Some(C::new(k, 0.0)), rounded: false, huge: false };
        // 倍精度で整数を 1 つに決められない大きさ: 代数的数なら有理数かどうかから。ほか（π·10²⁰ など）は決めない
        if v.norm() > 1e15 {
            return match n.term.as_ref().and_then(algebraic::of_term) {
                Some(q) => Answer::of(q.as_rational().is_some_and(|q| num::as_int(&q).is_some())),
                None => Answer::Unsure("大きな数が整数かどうかは分かりません".into()),
            };
        }
        let same = self.compare(n, &whole) == Some(0);
        if self.close.get() { Answer::Unsure(CLOSE.into()) } else { Answer::of(same) }
    }

    fn numbers(&self, p: &Expr, c: char) -> Result<Answer, Stop> {
        let n = self.number(p)?;
        if n.huge && c != 'ℂ' {
            return Ok(match c {
                'ℤ' => self.integer(&n),
                'ℝ' => self.huge_real(&n).map_or_else(|| Answer::Unsure(HUGE.into()), Answer::of),
                _ => Answer::Unsure(HUGE.into()),
            });
        }
        let Some(v) = n.value else { return Ok(Answer::No) };
        let real = crate::eval::as_real(v).is_finite();
        Ok(match c {
            'ℂ' => Answer::Yes,
            _ if !real => Answer::No,
            'ℝ' => Answer::Yes,
            'ℤ' => self.integer(&n),
            'ℕ' => if v.re > 0.5 { self.integer(&n) } else { Answer::No },
            // 途中で丸めた小数（スライダー c = √2 の値など）からは、元の数が分からない
            _ if n.rounded => Answer::Unsure(ROUNDED.into()),
            _ => match rational_term(n.term.as_ref()) {
                Ok(b) => Answer::of(b),
                Err(why) => Answer::Unsure(why.into()),
            },
        })
    }

    // ------------------------------------------------------------ 集合

    fn set(&self, p: &Expr, s: &SetE, depth: usize) -> Result<Answer, Stop> {
        if depth > MAX_DEPTH {
            return Err(Stop::Fail("集合の定義の入れ子が深すぎます（自分自身を使っていませんか）".into()));
        }
        let lookup = crate::expand::set_def;
        let sub = |t: &SetE| self.set(p, t, depth);
        match s {
            SetE::Union(a, b) => self.any(&[a, b], |t| sub(t)),
            SetE::Inter(a, b) => self.all(&[a, b], |t| sub(t)),
            SetE::Diff(a, b) => self.all(&[(a, true), (b, false)], |(t, yes)| sub(t).map(|x| if *yes { x } else { x.not() })),
            SetE::SymDiff(a, b) => Ok(xor(sub(a)?, sub(b)?)),
            SetE::Complement(a) => Ok(sub(a)?.not()),
            SetE::Numbers('ℂ') if crate::views::complex_sets::is_mark(p) => Ok(Answer::Yes),
            SetE::Numbers(c) if !matches!(p, Expr::Tuple(_)) => self.numbers(p, *c),
            // 区間と、ℂ を書かない {x ∣ 条件} は実数の集合（条件の ±∞ の端や終わりの無い ⋃ は、点が実数かを見ない。文書 34 の NS1）
            SetE::Interval { .. } | SetE::Builder { point: Expr::Var(_), .. } if !matches!(p, Expr::Tuple(_)) && self.off_line(p) => Ok(Answer::No),
            // 名前の定義。点の成分の数が合わない・点の中の点などは、下の [`crate::logic::member`] が見る
            SetE::Named(n) if self.same_size(p, s) => match lookup(n) {
                Some(d) => self.set(p, &crate::logic::endless::judged(&d, self.params), depth + 1),
                None => self.formula(&self.condition(p, s)?, depth + 1),
            },
            SetE::Product(parts) if self.same_size(p, s) => self.product(p, parts, depth),
            // 平面・空間の集合の位相の演算は、点の近くの様子から（#388）。数直線の集合は [`crate::logic::member`] が区間と点に直す
            SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_)
                if matches!(crate::logic::arity(s, &lookup), Ok(2..=4)) && self.same_size(p, s) =>
            {
                self.near(p, s)
            }
            // 分数の格子 {k/10ⁿ}・番号の消せる ⋃・⋂（文書 34 の NS2）
            SetE::Builder { .. } if !matches!(p, Expr::Tuple(_)) && self.indexed(s).is_some() => match self.indexed(s) {
                Some(Indexed::Lattice(l, f)) => self.on_lattice(p, &l, &f, depth),
                Some(Indexed::Set(t)) => self.set(p, &t, depth + 1),
                None => return Err(Stop::Free),
            },
            // 複素数の像 {f(z) ∣ z ∈ A} は、f(z) = p の解ごとに（文書 26 の SN19）
            SetE::Builder { cond, .. } => {
                if let Some((conds, complete)) = crate::views::complex_sets::preimages(p, cond, self.params) {
                    let answer = self.any(&conds, |f| self.formula(f, depth + 1))?;
                    if complete || answer == Answer::Yes {
                        return Ok(answer);
                    }
                }
                self.formula(&self.condition(p, s)?, depth + 1)
            }
            _ => self.formula(&self.condition(p, s)?, depth + 1),
        }
    }

    fn indexed(&self, s: &SetE) -> Option<Indexed> {
        use crate::logic::endless;
        if let Some((l, f)) = endless::lattice(s, self.params).filter(|(l, _)| l.dense()) {
            return Some(Indexed::Lattice(l, f));
        }
        (s.has_big() || crate::views::nets::nested(s)).then(|| endless::judged(s, self.params)).filter(|t| t != s).map(Indexed::Set)
    }

    /// 数 p が格子に入り、ほかの条件も満たすか
    #[inline(never)]
    fn on_lattice(&self, p: &Expr, l: &crate::logic::lattice::Lattice, f: &Formula, depth: usize) -> Result<Answer, Stop> {
        let n = self.number(p)?;
        if n.huge {
            return Ok(Answer::Unsure(HUGE.into()));
        }
        if !n.value.is_some_and(on_real_line) {
            return Ok(Answer::No);
        }
        if n.rounded {
            return Ok(Answer::Unsure(ROUNDED.into()));
        }
        let inside = match n.term.as_ref().and_then(Term::as_rat) {
            Some(q) => Answer::of(l.contains(q)),
            None => match rational_term(n.term.as_ref()) {
                Ok(false) => Answer::No,
                // 式の形から有理数とだけ分かるもの
                Ok(true) => match n.term.as_ref().and_then(algebraic::of_term).and_then(|a| a.as_rational()) {
                    Some(q) => Answer::of(l.contains(&q)),
                    None => Answer::Unsure("分母の素因数が、式からは分かりません".into()),
                },
                Err(why) => Answer::Unsure(why.into()),
            },
        };
        if inside == Answer::No {
            return Ok(inside);
        }
        let x = crate::logic::endless::element();
        let rest = self.formula(&f.rewrite_exprs(&|e| (*e == x).then(|| p.clone())), depth + 1)?;
        self.all(&[inside, rest], |a| Ok(a.clone()))
    }

    /// 所属の条件。内包は、式を展開・逆行列で丸めずに開く
    #[inline(never)]
    fn condition(&self, p: &Expr, s: &SetE) -> Result<Formula, Stop> {
        let lookup = crate::expand::set_def;
        if let SetE::Builder { point, cond } = s {
            let sizes = |e: &Expr| crate::logic::components(e).len();
            if self.same_size(p, s) && sizes(p) == sizes(point) && !matches!((p, point), (Expr::Tuple(_), Expr::Var(_))) {
                return Ok(crate::logic::builder_member(&crate::logic::components(p), &crate::logic::components(point), point, cond, &lookup, false));
            }
        }
        Ok(crate::logic::member(p, s, &lookup)?)
    }

    #[inline(never)]
    fn product(&self, p: &Expr, parts: &[SetE], depth: usize) -> Result<Answer, Stop> {
        let lookup = crate::expand::set_def;
        let ps = crate::logic::components(p);
        let mut k = 0;
        let mut pairs = Vec::new();
        for part in parts {
            let n = crate::logic::arity(part, &lookup)?;
            pairs.push((if n == 1 { ps[k].clone() } else { Expr::Tuple(ps[k..k + n].to_vec()) }, part));
            k += n;
        }
        self.all(&pairs, |(q, part)| self.set(q, part, depth))
    }

    fn same_size(&self, p: &Expr, s: &SetE) -> bool {
        let items = crate::logic::components(p);
        let nested = |e: &Expr| matches!(e, Expr::Tuple(_)) || matches!(e, Expr::Var(v) if crate::expand::defined_point(v).is_some());
        !items.iter().any(nested) && crate::logic::arity(s, &crate::expand::set_def).is_ok_and(|k| k == items.len())
    }

    fn all<T>(&self, items: &[T], f: impl Fn(&T) -> Result<Answer, Stop>) -> Result<Answer, Stop> {
        let mut out = Answer::Yes;
        for x in items {
            match f(x)? {
                Answer::No => return Ok(Answer::No),
                Answer::Unsure(why) if out == Answer::Yes => out = Answer::Unsure(why),
                _ => {}
            }
        }
        Ok(out)
    }

    fn any<T>(&self, items: &[T], f: impl Fn(&T) -> Result<Answer, Stop>) -> Result<Answer, Stop> {
        self.all(items, |x| f(x).map(Answer::not)).map(Answer::not)
    }

    // ------------------------------------------------------------ 条件

    fn formula(&self, f: &Formula, depth: usize) -> Result<Answer, Stop> {
        if crate::timing::overtime_now_and_then() {
            return Ok(Answer::Unsure(crate::timing::OVERTIME.into()));
        }
        let go = |g: &Formula| self.formula(g, depth);
        Ok(match f {
            Formula::True => Answer::Yes,
            Formula::False => Answer::No,
            // 値がベクトルの ∇f(3,2) = (6,12) は、成分ごとに（数として比べると「値が無い」になる）
            Formula::Chain(_) | Formula::Ne(..) if depth <= MAX_DEPTH && crate::logic::vectors::split(f, self.params).is_some() => {
                let split = crate::logic::vectors::split(f, self.params).unwrap_or(Formula::False);
                self.formula(&split, depth + 1)?
            }
            Formula::Chain(c) => self.chain(c)?,
            Formula::Ne(a, b) => self.differ(a, b)?,
            Formula::Not(a) => go(a)?.not(),
            Formula::And(v) => self.all(v, go)?,
            Formula::Or(v) => self.any(v, go)?,
            Formula::Xor(a, b) => xor(go(a)?, go(b)?),
            Formula::Iff(a, b) => xor(go(a)?, go(b)?).not(),
            Formula::Implies(a, b) => self.any(&[(a, false), (b, true)], |(g, yes)| go(g).map(|x| if *yes { x } else { x.not() }))?,
            Formula::Nand(a, b) => self.all(&[a, b], |g| go(g))?.not(),
            Formula::Nor(a, b) => self.any(&[a, b], |g| go(g))?.not(),
            Formula::In(p, s) => match p {
                Expr::Var(n) => self.set(&crate::expand::defined_point(n).unwrap_or_else(|| p.clone()), s, depth)?,
                _ => self.set(p, s, depth)?,
            },
            Formula::Set(_) => return Err(Stop::Free),
            Formula::Big { .. } => self.big(f, depth)?,
            Formula::Quant { exists, .. } => self.quantified(*exists, f, depth)?,
        })
    }

    // 入れ子の深い定義でスタックを使いすぎないように、重い所は [`Self::formula`]・[`Self::set`] の外に分ける
    #[inline(never)]
    fn chain(&self, c: &Chain) -> Result<Answer, Stop> {
        let pairs: Vec<usize> = (0..c.rels.len()).collect();
        self.all(&pairs, |&k| {
            let (l, r) = (&c.exprs[k], &c.exprs[k + 1]);
            if let (Rel::Eq, Expr::Tuple(a), Expr::Tuple(b)) = (c.rels[k], l, r) {
                let pairs: Vec<(&Expr, &Expr)> = a.iter().zip(b).collect();
                return if a.len() == b.len() { self.all(&pairs, |(a, b)| self.holds(a, Op::Eq, b)) } else { Ok(Answer::No) };
            }
            match c.rels[k] {
                Rel::Lt => self.holds(l, Op::Lt, r),
                Rel::Le => self.holds(l, Op::Le, r),
                Rel::Gt => self.holds(r, Op::Lt, l),
                Rel::Ge => self.holds(r, Op::Le, l),
                Rel::Eq => self.holds(l, Op::Eq, r),
            }
        })
    }

    #[inline(never)]
    fn differ(&self, a: &Expr, b: &Expr) -> Result<Answer, Stop> {
        let open = |e: &Expr| match e {
            Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| e.clone()),
            e => e.clone(),
        };
        match (open(a), open(b)) {
            (Expr::Tuple(a), Expr::Tuple(b)) => {
                let pairs: Vec<(Expr, Expr)> = a.into_iter().zip(b).collect();
                self.any(&pairs, |(a, b)| self.holds(a, Op::Ne, b))
            }
            (a, b) => self.holds(&a, Op::Ne, &b),
        }
    }

    #[inline(never)]
    fn big(&self, f: &Formula, depth: usize) -> Result<Answer, Stop> {
        let Formula::Big { or, vars, cond, body } = f else { return Err(Stop::Free) };
        match crate::expand::expand_big(f, self.params) {
            Ok(g) => self.formula(&g, depth + 1),
            // 番号が多すぎて並べられない・終わりが無い: 番号を整数の変数とする ∃・∀
            Err(e) => {
                if **cond == Formula::True {
                    return Err(e.into());
                }
                if let Some(a) = self.along(f, depth) {
                    return Ok(a);
                }
                if let Some(g) = crate::views::limits::decided(f, self.params) {
                    // 「ちょうど等しい番号がある」は、極限からは言えない（[`Self::quantified`]）
                    let before = self.numeric.get();
                    let answer = self.formula(&g, depth + 1)?;
                    if answer != Answer::of(*or) || !equates(body) {
                        return Ok(answer);
                    }
                    self.numeric.set(before);
                }
                let mut names = Vec::new();
                vars.collect_vars(&mut names);
                let whole = names.iter().map(|n| Formula::In(Expr::Var(n.clone()), SetE::Numbers('ℤ')));
                let inner = if *or { (**body).clone() } else { negate(body) };
                let mut g = Formula::And(whole.chain([(**cond).clone(), inner]).collect());
                for n in names.iter().rev() {
                    g = Formula::Quant { exists: true, var: n.clone(), range: None, body: Box::new(g) };
                }
                let a = self.formula(&g, depth + 1)?;
                Ok(if *or { a } else { a.not() })
            }
        }
    }

    /// 漸化式の段の、終わりの無い ⋃・⋂（文書 26 の SN17）
    #[inline(never)]
    fn along(&self, f: &Formula, depth: usize) -> Option<Answer> {
        let mut test = |p: &Expr, s: &SetE| match self.set(p, s, depth + 1) {
            Ok(Answer::Yes) => Some(true),
            Ok(Answer::No) => Some(false),
            _ => None,
        };
        Some(match crate::views::limits::along(f, self.params, &mut test)? {
            Ok(b) => Answer::of(b),
            Err(why) => Answer::Unsure(why),
        })
    }

    #[inline(never)]
    fn quantified(&self, exists: bool, f: &Formula, depth: usize) -> Result<Answer, Stop> {
        if depth > MAX_DEPTH {
            return Err(Stop::Fail("∃・∀ の入れ子が深すぎます".into()));
        }
        // 複素数を動く ∃・∀ は、実部と虚部に直してから来る（views/complex_sets/region.rs）。直せずに残ったものを、実数だけで調べない
        if matches!(f, Formula::Quant { range: Some(r), .. } if crate::views::complex_sets::is_complex(r)) {
            return Ok(Answer::Unsure("複素数を動く ∃・∀ の条件を、実部と虚部の式に直せません".into()));
        }
        // 四則だけの実数の条件は、先に分数のまま消す（前は ∃s (s < 1−2y ∧ s > y) の y = 1/3 で、端を小数で比べて「ある」と答えた。検算 qa6）
        // 整数が数を割り切る条件の文は、調べる整数が有限個（{k ∈ {1,…,n} ∣ ∀d∈ℕ (d∣k ∧ d∣n ⇒ d=1)}。検算 qa9）
        if plain_reals(f) || crate::judge::whole_points::divides(f) {
            if let Some(b) = crate::judge::truth(f, self.params) {
                return Ok(Answer::of(b));
            }
        }
        // 終わりの無い番号で、条件が 1 つの向きに変わる（近づく）もの・漸化式の段（文書 26 の SN17）
        if let Some(a) = self.along(f, depth) {
            return Ok(a);
        }
        // 等式の ∃ で、式の種類から違うと分かるもの（番号の極限の計算は、大きい番号の丸めで「等しい」と言う）
        if self.never_equal(if exists { f.clone() } else { negate(f) }) {
            return Ok(Answer::of(!exists));
        }
        if let Some(g) = crate::views::limits::decided(f, self.params) {
            let answer = self.formula(&g, depth + 1)?;
            // 「ちょうど等しい番号がある」は、番号を大きくした極限からは言えない（tanh n は 1 に近づくだけ）。等式を解くか、その番号を見つけたときだけ
            if answer != Answer::of(exists) || !equates(f) {
                return Ok(answer);
            }
            let before = self.numeric.replace(false);
            let exact = if exists { self.exists(&[], f, depth + 1)? } else { self.exists(&[], &negate(f), depth + 1)?.not() };
            let sure = !self.numeric.get();
            self.numeric.set(before);
            return Ok(match exact {
                Answer::Yes | Answer::No if sure => exact,
                _ => Answer::Unsure("番号を大きくすると限りなく近づきますが、ちょうどその値になるかは数値では分かりません".into()),
            });
        }
        let before = self.numeric.get();
        let answer = if exists { self.exists(&[], f, depth + 1)? } else { self.exists(&[], &negate(f), depth + 1)?.not() };
        if !matches!(answer, Answer::Unsure(_)) {
            return Ok(answer);
        }
        // 文の行と同じ、変数の厳密な消去（√(s²+t²) ≥ as+bt が全部の s・t で成り立つか）
        if let Some(b) = crate::judge::truth(f, self.params) {
            self.numeric.set(before);
            return Ok(Answer::of(b));
        }
        // 決まらなければ、描く道と同じ消去の答え（近似なら注記つきで）
        let Ok((g, notes)) = (self.eliminate)(f) else { return Ok(answer) };
        // 終わりの無い範囲を表示範囲に切って、等分した点で近似した消去からは、どちらとも言えない
        if notes.iter().any(|n| n.contains("範囲を表示範囲の") && n.contains("等分した点")) {
            self.numeric.set(before);
            return Ok(answer);
        }
        // 整数を途中まで調べた消去なら、∃ は「見つかった」、∀ は「反例があった」だけを信じる。残りの整数にあるかもしれない
        if notes.iter().any(|n| n.contains(crate::logic::PARTIAL_NOTE)) {
            let seen = self.formula(&g, depth + 1)?;
            if seen == Answer::of(exists) && one_sided(f, exists) {
                return Ok(seen);
            }
            self.numeric.set(before);
            return Ok(answer);
        }
        // 整数の番号の等式は、近似の消去で「ある」と出ても、丸めで近く見えただけかもしれない
        if !notes.is_empty() && equates(f) && whole_index(f) && self.formula(&g, depth + 1)? == Answer::of(exists) {
            self.numeric.set(before);
            return Ok(answer);
        }
        self.numeric.set(before || !notes.is_empty());
        notes.iter().filter(|n| !n.contains('#')).for_each(|n| crate::expand::add_note(n));
        self.formula(&g, depth + 1)
    }

    /// 重なった ∃ をまとめて外し、変数（ほかとぶつからない名前に付け替える）と中身にする。範囲は中身の条件に
    fn prefix(&self, f: &Formula, vars: &mut Vec<String>) -> Formula {
        match f {
            Formula::Quant { exists: true, var, range, body } => {
                let k = self.names.get();
                self.names.set(k + 1);
                let fresh = format!("#e{k}");
                let to = Expr::Var(fresh.clone());
                let mut inner = crate::logic::substitute(body, &|v: &str| (v == var).then(|| to.clone()));
                if let Some(r) = range {
                    inner = Formula::And(vec![Formula::In(to, (**r).clone()), inner]);
                }
                vars.push(fresh);
                self.prefix(&inner, vars)
            }
            Formula::And(v) => Formula::And(v.iter().map(|g| self.prefix(g, vars)).collect()),
            f => f.clone(),
        }
    }

    // ------------------------------------------------------------ ∃

    /// ∃（変数の並び `vars`、どれも実数）
    fn exists(&self, vars: &[String], body: &Formula, depth: usize) -> Result<Answer, Stop> {
        if depth > 4 * MAX_DEPTH {
            return Ok(Answer::Unsure("∃ の計算が深すぎます".into()));
        }
        let mut vars = vars.to_vec();
        let body = self.prefix(body, &mut vars);
        let mut terms = Vec::new();
        flatten(&body, &mut terms);
        // 変数を使わない条件を先に: 偽ならそこで決まる
        let (free, terms): (Vec<Formula>, Vec<Formula>) = terms.into_iter().partition(|t| !vars.iter().any(|v| uses(t, v)));
        let first = self.all(&free, |g| self.formula(g, depth))?;
        if first == Answer::No || terms.is_empty() {
            return Ok(first);
        }
        let rest = self.exists_in(&vars, terms, depth)?;
        self.all(&[first, rest], |a| Ok(a.clone()))
    }

    /// ∃（整数の番号）の中の等式で、片方がいつも有理数・もう片方がいつも無理数のもの（√3 = ⌊10ⁿ√3⌋/10ⁿ・1 = tanh n）があるか
    fn never_equal(&self, f: Formula) -> bool {
        let mut vars = Vec::new();
        let body = self.prefix(&f, &mut vars);
        let mut terms = Vec::new();
        flatten(&body, &mut terms);
        if vars.is_empty() || !vars.iter().all(|v| is_whole(&terms, v)) {
            return false;
        }
        let positive = |v: &str| terms.iter().any(|t| matches!(t, Formula::In(Expr::Var(n), SetE::Numbers('ℕ')) if n == v));
        let fraction = |e: &Expr| self.always_rational(e, &vars);
        let irrational = |e: &Expr| {
            if !vars.iter().any(|v| e.uses_var(v)) {
                return self.number(e).is_ok_and(|n| !n.rounded && n.value.is_some_and(|v| crate::eval::as_real(v).is_finite()) && rational_term(n.term.as_ref()) == Ok(false));
            }
            self.always_transcendental(e, &positive)
        };
        terms.iter().any(|t| {
            let Formula::Chain(c) = t else { return false };
            c.rels == [Rel::Eq] && integer_argument(&c.exprs[0], &c.exprs[1]).is_none() && {
                let (a, b) = (&c.exprs[0], &c.exprs[1]);
                fraction(a) && irrational(b) || fraction(b) && irrational(a)
            }
        })
    }

    /// 整数の変数 `vars` のどの値でも、値があれば有理数か（四則・整数乗・床・天井）
    fn always_rational(&self, e: &Expr, vars: &[String]) -> bool {
        let go = |e: &Expr| self.always_rational(e, vars);
        // 整数の値だけの式（指数）
        fn whole(e: &Expr, vars: &[String]) -> bool {
            match e {
                Expr::Num(v) => v.fract() == 0.0,
                Expr::Var(v) => vars.contains(v),
                Expr::Neg(a) => whole(a, vars),
                Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => whole(a, vars) && whole(b, vars),
                _ => false,
            }
        }
        if !vars.iter().any(|v| e.uses_var(v)) {
            return exact_rational(e, self.params).is_some();
        }
        match e {
            Expr::Var(v) => vars.contains(v),
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Pow, a, b) => go(a) && whole(b, vars),
            Expr::Bin(_, a, b) => go(a) && go(b),
            Expr::Call(Func::Floor | Func::Ceil | Func::Round, _) => true,
            Expr::Call(Func::Abs, a) => a.iter().all(go),
            _ => false,
        }
    }

    /// 0 でない有理数の指数関数・三角関数・双曲線関数の値（リンデマン・ワイエルシュトラスの定理で、いつも超越数）か
    fn always_transcendental(&self, e: &Expr, positive: &dyn Fn(&str) -> bool) -> bool {
        // 0 にならない有理数: 正の番号の積と、0 でない有理数の倍
        let moving = |a: &Expr| {
            fn go(j: &Judge, a: &Expr, positive: &dyn Fn(&str) -> bool) -> bool {
                match a {
                    Expr::Var(v) => positive(v),
                    Expr::Neg(a) => go(j, a, positive),
                    Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => go(j, a, positive) && go(j, b, positive),
                    a => exact_rational(a, j.params).is_some_and(|q| !q.is_zero()),
                }
            }
            go(self, a, positive)
        };
        match e {
            Expr::Neg(a) => self.always_transcendental(a, positive),
            Expr::Bin(BinOp::Pow, b, n) => **b == Expr::Const(Constant::E) && moving(n),
            Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh, a) => a.len() == 1 && moving(&a[0]),
            _ => false,
        }
    }

    /// 整数 v をどう選んでも、項の中の c·bᵛ（c は有理数・b は整数。bᵛ が分母にあってもよい）が整数にならないか。
    /// c の分母に、b を割らない素因数があれば、何乗しても消えない（1/3 ∈ {k/2ⁿ} は偽）。c が無理数でも同じ（π・√2 ∈ {k/10ⁿ} は偽）
    fn never_whole(&self, v: &str, terms: &[Formula]) -> bool {
        if !is_whole(terms, v) {
            return false;
        }
        terms.iter().any(|t| {
            let p = match t {
                Formula::In(p, SetE::Numbers('ℕ' | 'ℤ')) => p,
                Formula::Chain(c) if c.rels == [Rel::Eq] => match integer_argument(&c.exprs[0], &c.exprs[1]) {
                    Some(u) => u,
                    None => return false,
                },
                _ => return false,
            };
            let (mut factor, mut base, mut irrational) = (Rat::ONE, None, false);
            if !self.powers(p, v, &mut factor, &mut base, &mut irrational) {
                return false;
            }
            if irrational {
                return base.is_some() && !factor.is_zero();
            }
            let (Some(base), Some(mut d)) = (base, num::as_int(&Rat::from(factor.denominator().clone()))) else { return false };
            loop {
                let g = num::gcd(&d, &base);
                if g == Int::ONE {
                    return d != Int::ONE;
                }
                d /= g;
            }
        })
    }

    /// 式を（有理数）×（整数）ᵛ の形に読む（無理数 1 個を掛けてもよい）。読めなければ false
    fn powers(&self, e: &Expr, v: &str, factor: &mut Rat, base: &mut Option<Int>, irrational: &mut bool) -> bool {
        if !e.uses_var(v) {
            if let Some(q) = exact_rational(e, self.params) {
                *factor *= q;
                return true;
            }
            // 積の中の無理数
            if let Expr::Bin(BinOp::Mul, a, b) = e {
                return self.powers(a, v, factor, base, irrational) && self.powers(b, v, factor, base, irrational);
            }
            let known = matches!(e, Expr::Const(Constant::Pi | Constant::E))
                || self.number(e).ok().filter(|n| !n.rounded).and_then(|n| algebraic::of_term(n.term.as_ref()?)).is_some_and(|q| q.as_rational().is_none());
            return known && !std::mem::replace(irrational, true);
        }
        // 指数の v・−v
        let is_v = |n: &Expr| matches!(n, Expr::Var(n) if n == v);
        let turns = |n: &Expr| is_v(n) || matches!(n, Expr::Neg(n) if is_v(n));
        match e {
            Expr::Neg(a) => self.powers(a, v, factor, base, irrational),
            Expr::Bin(BinOp::Mul, a, b) => self.powers(a, v, factor, base, irrational) && self.powers(b, v, factor, base, irrational),
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => {
                let Some(q) = exact_rational(b, self.params).filter(|q| !q.is_zero()) else { return false };
                *factor /= q;
                self.powers(a, v, factor, base, irrational)
            }
            // 分母だけに bᵛ がある（(1/5)/(1/2ⁿ)）
            Expr::Bin(BinOp::Div, a, b) if base.is_none() && !a.uses_var(v) => {
                let mut under = Rat::ONE;
                if !self.powers(b, v, &mut under, base, irrational) || under.is_zero() {
                    return false;
                }
                *factor /= under;
                self.powers(a, v, factor, base, irrational)
            }
            Expr::Bin(BinOp::Pow, b, n) if base.is_none() && turns(n) => {
                *base = exact_rational(b, self.params).and_then(|q| num::as_int(&q)).filter(|b| !b.is_zero());
                base.is_some()
            }
            _ => false,
        }
    }

    fn exists_in(&self, vars: &[String], mut terms: Vec<Formula>, depth: usize) -> Result<Answer, Stop> {
        let lookup = crate::expand::set_def;
        // 値がベクトルの等式 ∇f = λ∇g は、成分ごとに
        if let Some(split) = crate::logic::vectors::split(&Formula::And(terms.clone()), self.params) {
            return self.exists(vars, &split, depth + 1);
        }
        let vars: Vec<String> = vars.iter().filter(|v| terms.iter().any(|t| uses(t, v))).cloned().collect();
        let is_var = |e: &Expr| matches!(e, Expr::Var(n) if vars.contains(n));
        // 所属を条件に開く。数の集合・有限集合を動く変数はそのまま（下で使う）
        for _ in 0..MAX_DEPTH {
            let found = terms.iter().enumerate().find_map(|(k, t)| match t {
                Formula::In(p, SetE::Finite(_)) if is_var(p) => None,
                Formula::In(_, SetE::Numbers(_)) => None,
                Formula::In(p, s) => Some((k, p.clone(), s.clone())),
                _ => None,
            });
            let Some((k, p, s)) = found else { break };
            terms.remove(k);
            let s = crate::logic::endless::judged(&s, self.params);
            let opened = match &s {
                SetE::Named(n) => match lookup(n) {
                    Some(d) if self.same_size(&p, &d) => Formula::In(p, d),
                    _ => crate::logic::member(&p, &s, &lookup)?,
                },
                SetE::Union(a, b) => Formula::Or(vec![Formula::In(p.clone(), (**a).clone()), Formula::In(p, (**b).clone())]),
                SetE::Inter(a, b) => Formula::And(vec![Formula::In(p.clone(), (**a).clone()), Formula::In(p, (**b).clone())]),
                SetE::Product(parts) if self.same_size(&p, &s) && parts.len() == crate::logic::components(&p).len() => {
                    Formula::And(crate::logic::components(&p).into_iter().zip(parts).map(|(q, t)| Formula::In(q, t.clone())).collect())
                }
                SetE::Builder { point, cond } if self.same_size(&p, &s) && !matches!((&p, point), (Expr::Tuple(_), Expr::Var(_))) => {
                    crate::logic::builder_member(&crate::logic::components(&p), &crate::logic::components(point), point, cond, &lookup, false)
                }
                _ => crate::logic::member(&p, &s, &lookup)?,
            };
            let mut more = vars.clone();
            let opened = self.prefix(&opened, &mut more);
            flatten(&opened, &mut terms);
            if more.len() > vars.len() {
                return self.exists(&more, &Formula::And(terms), depth + 1);
            }
        }
        if vars.iter().any(|v| self.never_whole(v, &terms)) {
            return Ok(Answer::No);
        }
        let without = |k: usize| -> Vec<Formula> { terms.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, t)| t.clone()).collect() };
        // 有限集合を動く変数: 要素ごとに代入（正確）
        for (k, t) in terms.iter().enumerate() {
            if let Formula::In(Expr::Var(v), SetE::Finite(items)) = t {
                let rest = Formula::And(without(k));
                return self.any(items, |e| {
                    let put = crate::logic::substitute(&rest, &|n: &str| (n == v).then(|| e.clone()));
                    self.exists(&vars, &put, depth + 1)
                });
            }
        }
        // 解ける等式: 解を代入（正確）。解の少ないものを選ぶ
        // 1 次の変数を先に（1/5 = k/2ⁿ を n = log₂ 5k と解くと、値が整数に近いだけの k で「入る」と言う）
        let linear = |l: &Expr, r: &Expr, v: &str| {
            let slope = |e: &Expr| crate::diff::diff(e, v).is_ok_and(|d| !d.uses_var(v));
            slope(l) && slope(r)
        };
        let mut best: Option<(usize, String, Vec<crate::solve::Root>, bool)> = None;
        for (k, t) in terms.iter().enumerate() {
            let Formula::Chain(c) = t else { continue };
            if c.rels != [Rel::Eq] || integer_argument(&c.exprs[0], &c.exprs[1]).is_some() {
                continue;
            }
            // 書いたままの式で解けなければ、定義を展開してから（展開は 1/3 などを丸めた小数にする）
            let written = Lit { l: c.exprs[0].clone(), op: Op::Eq, r: c.exprs[1].clone() };
            let open = || Some(Lit { l: crate::expand::expand(&written.l, self.params).ok()?, op: Op::Eq, r: crate::expand::expand(&written.r, self.params).ok()? });
            for v in vars.iter().filter(|v| uses(t, v)) {
                let solve = |lit: &Lit| crate::logic::solve_for(lit, v, self.params);
                if let Some(roots) = solve(&written).or_else(|| solve(&open()?)) {
                    let bent = !linear(&written.l, &written.r, v);
                    if best.as_ref().is_none_or(|b| (roots.len(), bent) < (b.2.len(), b.3)) {
                        best = Some((k, v.clone(), roots, bent));
                    }
                }
            }
        }
        if let Some((k, v, roots, _)) = best {
            let rest = without(k);
            return self.any(&roots, |root| {
                let conds = root.conds.iter().map(|(e, c)| crate::logic::lit_formula(crate::logic::cond_lit(e.clone(), *c)));
                let all = Formula::And(conds.chain(rest.iter().cloned()).collect());
                match &root.value {
                    // 変数は実数を動く: 解が数なら、実数かも見る
                    Some(value) => {
                        if let Ok(n) = self.number(value) {
                            let Some(x) = n.value.map(crate::eval::as_real).filter(|x| x.is_finite()) else { return Ok(Answer::No) };
                            // 丸めた解（ln 8 / 0.693…）が整数に近ければ、その整数を元の条件に入れてちょうど確かめる
                            let k = x.round();
                            if n.rounded && (x - k).abs() <= 1e-9 * (1.0 + x.abs()) {
                                let put = crate::logic::substitute(&Formula::And(terms.clone()), &|n: &str| (n == v).then_some(Expr::Num(k + 0.0)));
                                let answer = self.exists(&vars, &put, depth + 1)?;
                                if answer == Answer::Yes || is_whole(&terms, &v) {
                                    return Ok(answer);
                                }
                            }
                        }
                        self.exists(&vars, &crate::logic::substitute(&all, &|n: &str| (n == v).then(|| value.clone())), depth + 1)
                    }
                    None => self.exists(&vars, &all, depth + 1),
                }
            });
        }
        // 「または」は分ける
        if let Some(k) = terms.iter().position(|t| matches!(t, Formula::Or(_))) {
            let Formula::Or(parts) = &terms[k] else { return Ok(Answer::No) };
            let rest = without(k);
            return self.any(parts, |part| self.exists(&vars, &Formula::And(rest.iter().cloned().chain([part.clone()]).collect()), depth + 1));
        }
        let body = Formula::And(terms.clone());
        let mut quantified = body.clone();
        for v in vars.iter().rev() {
            quantified = Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(quantified) };
        }
        // 残りの条件の正確な消去
        if let Some((g, _)) = (self.eliminate)(&quantified).ok().filter(|(_, notes)| notes.is_empty()) {
            return self.formula(&g, depth + 1);
        }
        if let [v] = vars.as_slice() {
            if let Some(a) = self.integers(v, &terms, depth)? {
                return Ok(a);
            }
            if self.small_whole(v, &terms, &body, depth)? {
                return Ok(Answer::Yes);
            }
            if let Some(a) = self.on_line(v, &body, depth)? {
                return Ok(a);
            }
        }
        if let Some(a) = self.search(&vars, &terms, depth)? {
            return Ok(a);
        }
        Ok(Answer::Unsure("∃ の変数について解けず、数値でも確かめられません".into()))
    }

    /// 変数 1 つの条件の成り立つ所（数直線の計算が使えなければ None）。`turn` なら、三角関数の中にだけ出る変数は 1 周期だけを調べる
    fn line(&self, v: &str, body: &Formula, turn: bool) -> Option<LineSet> {
        let clauses = crate::logic::clauses(body, &[], &crate::expand::set_def).ok()?;
        let mut open = Vec::with_capacity(clauses.len());
        for c in clauses {
            let mut out = Vec::with_capacity(c.len());
            for l in c {
                let side = |e: &Expr| crate::expand::expand(e, self.params).ok().filter(|e| Program::compile_with(e, &[v], self.params).is_ok());
                out.push(Lit { l: side(&l.l)?, op: l.op, r: side(&l.r)? });
            }
            open.push(out);
        }
        let sides = open.iter().flatten().flat_map(|l| [&l.l, &l.r]);
        let period = if turn { self.period(sides, v).map(|p| (0.0, p)) } else { None };
        Some(line_set::solve_all(&open, v, self.params, period))
    }

    /// 変数 v が sin・cos・tan などの中に a·v + b の形でだけ出て、a の比がどれも有理数なら、共通の周期
    fn period<'e>(&self, exprs: impl Iterator<Item = &'e Expr>, v: &str) -> Option<f64> {
        fn slopes(e: &Expr, v: &str, out: &mut Vec<Expr>) -> Option<()> {
            if !e.uses_var(v) {
                return Some(());
            }
            match e {
                Expr::Neg(a) => slopes(a, v, out),
                Expr::Bin(_, a, b) => slopes(a, v, out).and_then(|()| slopes(b, v, out)),
                Expr::Call(Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot, a) => {
                    let d = crate::diff::diff(&a[0], v).ok().filter(|d| !d.uses_var(v))?;
                    out.push(d);
                    Some(())
                }
                Expr::Call(_, a) => a.iter().try_for_each(|a| slopes(a, v, out)),
                _ => None,
            }
        }
        let mut found = Vec::new();
        for e in exprs {
            slopes(e, v, &mut found)?;
        }
        let terms: Vec<Term> = found.iter().map(|e| exact(e, self.params).map(|t| t.0)).collect::<Option<_>>()?;
        let first = terms.first().filter(|t| nonzero(t))?;
        let mut times = Int::ONE;
        for t in &terms {
            let q = crate::exact::term::div(t.clone(), first.clone()).as_rat()?.clone();
            times = num::lcm(&times, &Int::from(q.denominator().clone()));
        }
        let (a, _) = ball::value(first, 64).ok()?.to_f64();
        let period = std::f64::consts::TAU * times.to_f64().value() / a.abs();
        (period < 1e6).then_some(period)
    }

    /// 整数の変数 1 つの ∃: ほかの条件の成り立つ範囲（7 − b² ≥ 0 など）が限られていれば、その中の整数を全部代入してちょうど決める。
    /// 整数の条件が無い・範囲が限られないなら None
    fn integers(&self, v: &str, terms: &[Formula], depth: usize) -> Result<Option<Answer>, Stop> {
        if !is_whole(terms, v) {
            return Ok(None);
        }
        let plain = |t: &&Formula| match t {
            Formula::Chain(c) => !(c.rels == [Rel::Eq] && integer_argument(&c.exprs[0], &c.exprs[1]).is_some()),
            Formula::Ne(..) => true,
            _ => false,
        };
        let bounds: Vec<Formula> = terms.iter().filter(plain).cloned().collect();
        let Some(found) = self.line(v, &Formula::And(bounds), false).filter(|l| l.complete) else { return Ok(None) };
        const FAR: f64 = 1e15;
        if found.spans.iter().any(|s| s.lo.abs() > FAR || s.hi.abs() > FAR) {
            return Ok(None);
        }
        let body = Formula::And(terms.to_vec());
        let until = crate::timing::now_ms() + SEARCH_MS;
        let (mut steps, mut unsure) = (0usize, None);
        for s in &found.spans {
            // 端は丸めの幅だけ広げ、代入で確かめる
            let slack = 1e-9 * (1.0 + s.lo.abs().max(s.hi.abs()));
            let (mut k, last) = ((s.lo - slack).ceil(), (s.hi + slack).floor());
            while k <= last {
                steps += 1;
                if if crate::mesh::fixed_timing() { steps > SEARCH_STEPS } else { crate::timing::now_ms() > until } {
                    return Ok(None);
                }
                let put = crate::logic::substitute(&body, &|n: &str| (n == v).then_some(Expr::Num(k + 0.0)));
                match self.formula(&put, depth + 1)? {
                    Answer::Yes => return Ok(Some(Answer::Yes)),
                    Answer::Unsure(why) => {
                        unsure.get_or_insert(why);
                    }
                    Answer::No => {}
                }
                k += 1.0;
            }
        }
        Ok(Some(unsure.map_or(Answer::No, Answer::Unsure)))
    }

    /// 整数の変数 v の、0 に近い値のどれかが、条件をちょうど満たすか（3/8 = k/2ⁿ の n = 3）
    fn small_whole(&self, v: &str, terms: &[Formula], body: &Formula, depth: usize) -> Result<bool, Stop> {
        if !is_whole(terms, v) {
            return Ok(false);
        }
        let before = self.numeric.get();
        for k in (0..=64).flat_map(|k| [f64::from(k), -f64::from(k)]).skip(1) {
            let put = crate::logic::substitute(body, &|n: &str| (n == v).then_some(Expr::Num(k + 0.0)));
            self.numeric.set(false);
            let hit = self.formula(&put, depth + 1)? == Answer::Yes && !self.numeric.get();
            self.numeric.set(before);
            if hit {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 変数 1 つの ∃ を数直線の計算で決める。見つからず、見落としが無いと言えなければ Unsure
    fn on_line(&self, v: &str, body: &Formula, depth: usize) -> Result<Option<Answer>, Stop> {
        let Some(found) = self.line(v, body, true) else { return Ok(None) };
        // 代入してちょうど確かめる: 整数の点と、幅のある答えの中の数
        let exact = |x: f64| -> Result<Answer, Stop> {
            let put = crate::logic::substitute(body, &|n: &str| (n == v).then_some(Expr::Num(x)));
            let before = self.numeric.get();
            let answer = self.formula(&put, depth + 1)?;
            if answer != Answer::Yes {
                self.numeric.set(before);
            }
            Ok(answer)
        };
        let whole = |s: &line_set::Span| s.is_point() && s.lo.fract() == 0.0;
        // 丸めで等しく見えただけの答えか: 幅のある答えの中の数か、調べる範囲の端の点が、代入すると違う（1 = t/√(1+t²) は t = 10⁹ で差が消える）
        let mut near = 0;
        for s in found.spans.iter().filter(|s| whole(s)).take(8).chain(found.spans.iter().filter(|s| !s.is_point()).take(8)) {
            match exact(if s.is_point() { s.lo } else { inside(s) })? {
                Answer::Yes => return Ok(Some(Answer::Yes)),
                Answer::No if !s.is_point() || s.lo.abs() >= line_set::image::FAR => near += 1,
                // 幅のある所の中の数でも等しいと言えない: 値が近づくだけ（$\tanh t=1$ は t > 19 でどれも同じ小数）
                Answer::Unsure(_) if !s.is_point() => near += 1,
                _ => {}
            }
        }
        if near > 0 && near == found.spans.len() {
            return Ok(Some(Answer::Unsure("限りなく近づきますが、ちょうどその値になるかは数値では分かりません".into())));
        }
        // 整数の変数: ちょうど成り立つ整数が見つからなければ、丸めで整数に見えただけかもしれない（1/5 = k/2ⁿ の大きい n）
        let mut terms = Vec::new();
        flatten(body, &mut terms);
        if !found.spans.is_empty() && is_whole(&terms, v) {
            return Ok(Some(Answer::Unsure("番号が大きい所で近い値になりますが、ちょうど等しいかは数値では分かりません".into())));
        }
        self.note_numeric();
        Ok(Some(if !found.spans.is_empty() {
            Answer::Yes
        } else if found.complete {
            Answer::No
        } else {
            Answer::Unsure("数値で調べた範囲には見つかりませんが、すべては調べきれていません".into())
        }))
    }

    /// 整数の変数に 0 に近い順の値を入れて、残りの変数の ∃ を調べる。整数の変数が無ければ None
    fn search(&self, vars: &[String], terms: &[Formula], depth: usize) -> Result<Option<Answer>, Stop> {
        if vars.len() < 2 {
            return Ok(None);
        }
        let Some(v) = vars.iter().find(|v| is_whole(terms, v)) else { return Ok(None) };
        // この変数だけの条件の範囲
        let own: Vec<Formula> = terms.iter().filter(|t| uses(t, v) && !vars.iter().any(|w| w != v && uses(t, w))).cloned().collect();
        let bounds: Vec<Formula> = own.iter().filter(|t| matches!(t, Formula::Chain(c) if c.rels != [Rel::Eq])).cloned().collect();
        let (lo, hi) = match self.line(v, &Formula::And(bounds), false) {
            Some(l) if l.complete && !l.spans.is_empty() => (l.spans[0].lo.ceil(), l.spans[l.spans.len() - 1].hi.floor()),
            Some(l) if l.complete => return Ok(Some(Answer::No)),
            _ => (f64::NEG_INFINITY, f64::INFINITY),
        };
        let body = Formula::And(terms.to_vec());
        let outer = self.until.borrow().is_some();
        if !outer {
            *self.until.borrow_mut() = Some((crate::timing::now_ms() + SEARCH_MS, SEARCH_STEPS));
        }
        let start = 0.0f64.clamp(lo.min(hi), hi.max(lo));
        let (mut up, mut down) = (start, start - 1.0);
        let mut unsure = None;
        let mut answer = None;
        while answer.is_none() && (up <= hi || down >= lo) {
            for (x, inside) in [(up, up <= hi), (down, down >= lo)] {
                if !inside || answer.is_some() {
                    continue;
                }
                if self.late() {
                    unsure.get_or_insert_with(|| format!("整数を 0 から ±{} まで調べて見つかりませんでした", up.abs().max(down.abs())));
                    answer = unsure.clone().map(Answer::Unsure);
                    continue;
                }
                let put = crate::logic::substitute(&body, &|n: &str| (n == v).then_some(Expr::Num(x)));
                match self.exists(vars, &put, depth + 1) {
                    Ok(Answer::Yes) => answer = Some(Answer::Yes),
                    Ok(Answer::Unsure(why)) => {
                        unsure.get_or_insert(why);
                    }
                    Ok(Answer::No) => {}
                    Err(e) => {
                        *self.until.borrow_mut() = None;
                        return Err(e);
                    }
                }
            }
            up += 1.0;
            down -= 1.0;
        }
        if !outer {
            *self.until.borrow_mut() = None;
        }
        Ok(Some(answer.unwrap_or_else(|| unsure.map_or(Answer::No, Answer::Unsure))))
    }

    fn late(&self) -> bool {
        let mut until = self.until.borrow_mut();
        let Some((time, steps)) = until.as_mut() else { return false };
        *steps = steps.saturating_sub(1);
        if crate::mesh::fixed_timing() { *steps == 0 } else { crate::timing::now_ms() > *time }
    }
}

/// 式の中に、等式か ≠ の比べ・式の値が整数という条件があるか
fn equates(f: &Formula) -> bool {
    match f {
        Formula::Ne(..) => true,
        // 番号そのものが整数、の条件は除く（2ⁿ/7 が整数、は除かない）
        Formula::Chain(c) => c.rels.iter().enumerate().any(|(k, r)| *r == Rel::Eq && !matches!(integer_argument(&c.exprs[k], &c.exprs[k + 1]), Some(Expr::Var(_)))),
        Formula::In(p, SetE::Numbers('ℕ' | 'ℤ' | 'ℚ')) => !matches!(p, Expr::Var(_)),
        Formula::Not(a) => equates(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(equates),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => equates(a) || equates(b),
        Formula::Quant { body, .. } | Formula::Big { body, .. } => equates(body),
        Formula::In(_, s) => equates_set(s, 0),
        _ => false,
    }
}

/// 整数を動く変数（v ∈ ℤ・ℕ）があるか
fn whole_index(f: &Formula) -> bool {
    match f {
        Formula::In(Expr::Var(_), SetE::Numbers('ℕ' | 'ℤ')) => true,
        Formula::Quant { range, body, .. } => matches!(range.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ'))) || whole_index(body),
        Formula::Not(a) => whole_index(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(whole_index),
        Formula::Implies(a, b) => whole_index(a) || whole_index(b),
        _ => false,
    }
}

/// 集合の要素に、式の値との等しさ（{f(n)}・{x ∣ x = 1/n}）があるか
fn equates_set(s: &SetE, depth: usize) -> bool {
    let go = |s: &SetE| equates_set(s, depth + 1);
    match s {
        _ if depth > 16 => true,
        SetE::Numbers(_) | SetE::Interval { .. } | SetE::Empty => false,
        SetE::Named(n) => crate::expand::set_def(n).is_none_or(|d| go(&d)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Complement(a) | SetE::Closure(a) | SetE::Interior(a) => go(a),
        SetE::Product(v) => v.iter().any(go),
        SetE::Builder { point, cond } => crate::bound::distinct_names(point).is_none() || equates(cond),
        _ => true,
    }
}

/// 中の量化が全部 `exists` と同じ向きで、否定も無いか（途中まで調べた答えを片方だけ信じてよい形。違う量化の入れ子では、どちらも信じない）
fn one_sided(f: &Formula, exists: bool) -> bool {
    let text = format!("{f:?}");
    !text.contains(&format!("exists: {}", !exists)) && !["Not(", "Implies(", "Iff(", "Xor(", "Nand(", "Nor(", "or: false"].iter().any(|k| text.contains(k))
}

fn xor(a: Answer, b: Answer) -> Answer {
    match (a, b) {
        (Answer::Unsure(w), _) | (_, Answer::Unsure(w)) => Answer::Unsure(w),
        (a, b) => Answer::of(a != b),
    }
}

/// 否定を ∀・⋂ の中へ（∀ は ∃ に）。ほかは「でない」を付けるだけ
fn negate(f: &Formula) -> Formula {
    match f {
        Formula::True => Formula::False,
        Formula::False => Formula::True,
        Formula::Not(a) => (**a).clone(),
        Formula::And(v) => Formula::Or(v.iter().map(negate).collect()),
        Formula::Or(v) => Formula::And(v.iter().map(negate).collect()),
        Formula::Implies(a, b) => Formula::And(vec![(**a).clone(), negate(b)]),
        // ∀t ∈ S φ は ¬∃t ∈ S ¬φ（範囲はそのまま）
        Formula::Quant { exists, var, range, body } => {
            Formula::Quant { exists: !exists, var: var.clone(), range: range.clone(), body: Box::new(negate(body)) }
        }
        f => Formula::Not(Box::new(f.clone())),
    }
}

// ---------------------------------------------------------------- 厳密な数

/// 数の式を厳密値の道の式に（作れない・仕事が多すぎれば None）。2 つ目は、途中で丸めたかもしれない小数を読んだか
fn exact(e: &Expr, params: &Params) -> Option<(Term, bool)> {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(WORK, || {
        let mut c = convert::Converter::new(&defs, params);
        c.as_written = true;
        let t = c.term(e).ok()?;
        (!crate::exact::exhausted() && t.is_number()).then_some((t, c.rounded))
    })
    .0
}

pub(crate) fn is_exact_zero(e: &Expr, params: &Params) -> bool {
    exact(e, params).is_some_and(|t| t.0.is_zero())
}

/// 計算の途中で丸めた数（有効数字 16 桁以上の小数）か
pub(crate) fn is_rounded(v: f64) -> bool {
    v.fract() != 0.0 && format!("{v:e}").split('e').next().is_some_and(|m| m.bytes().filter(u8::is_ascii_digit).count() >= 16)
}

pub(crate) fn has_rounded_number(e: &Expr) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Num(v) if is_rounded(*v)));
        None
    });
    found.get()
}

/// 数の式 `p` が有理数か。座標などの変数があれば None、決められなければ誤りの文
pub fn rational(p: &Expr) -> Option<Result<bool, String>> {
    let sliders = crate::expand::sliders();
    let open = crate::expand::expand(p, &sliders).ok()?;
    // 任意の元（文書 28 の 2.3a）は、有理数のとき・無理数のときに分けて考えている
    if let Some(answer) = crate::views::choice::reach::assumed(&open) {
        return Some(answer);
    }
    let mut vars = Vec::new();
    open.collect_vars(&mut vars);
    if vars.iter().any(|v| !sliders.contains_key(v)) {
        return None;
    }
    if has_rounded_number(&open) || vars.iter().any(|v| sliders.get(v).is_some_and(|c| is_rounded(c.re)) && convert::written_term(v, &sliders).is_none()) {
        return Some(Err(ROUNDED.into()));
    }
    // 選んだ元 c・ζ_k は、選んだ値の式（分数・√2 の倍数）から決める
    let written = if crate::views::choice::mentioned(p) { open.clone() } else { p.clone() };
    let value = crate::expand::numbers(&[open], &sliders);
    Some(if value.is_none() { Ok(false) } else { rational_term(exact(&written, &sliders).map(|t| t.0).as_ref()).map_err(String::from) })
}

const ROUNDED: &str = "丸めた小数なので、元の数が有理数かどうかは分かりません";
const UNKNOWN: &str = "有理数かどうかが、式からは分かりません";

fn rational_term(t: Option<&Term>) -> Result<bool, &'static str> {
    let t = t.ok_or(UNKNOWN)?;
    let kind = |t: &Term| match kind_of(t) {
        Kind::Rational => Some(true),
        Kind::Irrational | Kind::Transcendental => Some(false),
        Kind::Algebraic | Kind::Unknown => algebraic::of_term(t).map(|q| q.as_rational().is_some()),
    };
    if let Some(b) = kind(t) {
        return Ok(b);
    }
    // 簡約してから（(1 + √2)² − 2√2 は 3）
    let simple = crate::exact::with_work_limit(WORK, || simplify::simplify(t, &assume::Assumptions::new(), simplify::Prefer::Expanded, &Budget::new(WORK))).0;
    kind(&simple).ok_or(UNKNOWN)
}

/// 数の種類。`Algebraic` は代数的だが、有理数かは分からない
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Rational,
    /// 代数的で、有理数でない
    Irrational,
    Algebraic,
    Transcendental,
    Unknown,
}

impl Kind {
    fn algebraic(self) -> bool {
        matches!(self, Kind::Rational | Kind::Irrational | Kind::Algebraic)
    }
}

/// 0 でないと確かめられるか
fn nonzero(t: &Term) -> bool {
    match t.as_rat() {
        Some(q) => !q.is_zero(),
        None => ball::value(t, 64).is_ok_and(|b| !b.contains_zero()),
    }
}

/// 数の種類を、式の形と、よく知られた定理で決める:
/// リンデマン・ワイエルシュトラス（0 でない代数的数 a の eᵃ・sin a・cos a・tan a、0・1 でない代数的数の対数は超越数。π も）、
/// ゲルフォント・シュナイダー（代数的数の、無理数の代数的数乗）、ニーベン（有理数の角の三角関数の値は、0・±1/2・±1 など表にあるもの以外は無理数）
fn kind_of(t: &Term) -> Kind {
    use Kind::*;
    let whole = |q: &Rat| num::as_int(q).is_some();
    match t {
        Term::Num(_) => Rational,
        Term::Atom(Atom::Pi | Atom::E) => Transcendental,
        Term::Atom(Atom::I) => Irrational,
        Term::Atom(_) | Term::Sym(_) | Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => Unknown,
        Term::Pow(b, e) => {
            let (kb, ke) = (kind_of(b), kind_of(e));
            if **b == Term::Atom(Atom::E) {
                return if ke.algebraic() && nonzero(e) { Transcendental } else { Unknown };
            }
            match (kb, ke) {
                (Rational, Rational) => {
                    let (Some(b), Some(e)) = (b.as_rat(), e.as_rat()) else { return Unknown };
                    if whole(e) {
                        return Rational;
                    }
                    if *b < Rat::ZERO {
                        return Algebraic;
                    }
                    // 既約分数 p/q の指数で有理数になるのは、分子も分母も q 乗数のときだけ
                    let Ok(q) = usize::try_from(Int::from(e.denominator().clone())) else { return Unknown };
                    let power = |n: Int| num::exact_root(&n, q).is_some();
                    if power(b.numerator().clone()) && power(Int::from(b.denominator().clone())) { Rational } else { Irrational }
                }
                (b_kind, Rational) if b_kind.algebraic() => Algebraic,
                (Transcendental, Rational) if nonzero(e) => Transcendental,
                (b_kind, Irrational) if b_kind.algebraic() && nonzero(b) && nonzero(&crate::exact::term::sub((**b).clone(), Term::one())) => Transcendental,
                _ => Unknown,
            }
        }
        Term::Mul(v) => {
            // 有理数の対数の比 ln a / ln b
            if let Some(k) = log_ratio(v) {
                return k;
            }
            let kinds: Vec<Kind> = v.iter().map(kind_of).collect();
            let count = |k: Kind| kinds.iter().filter(|x| **x == k).count();
            if kinds.iter().all(|k| k.algebraic()) {
                return match count(Rational) + 1 {
                    n if n > v.len() => Rational,
                    n if n == v.len() && count(Irrational) == 1 => Irrational,
                    _ => Algebraic,
                };
            }
            if count(Transcendental) == 1 && kinds.iter().filter(|k| k.algebraic()).count() + 1 == v.len() && v.iter().all(nonzero) { Transcendental } else { Unknown }
        }
        Term::Add(v) => {
            let kinds: Vec<Kind> = v.iter().map(kind_of).collect();
            if kinds.iter().all(|k| *k == Rational) {
                return Rational;
            }
            if kinds.iter().all(|k| k.algebraic()) {
                let odd = kinds.iter().filter(|k| **k != Rational).count();
                return if odd == 1 && kinds.contains(&Irrational) { Irrational } else { Algebraic };
            }
            let rest: Vec<&Term> = v.iter().zip(&kinds).filter(|(_, k)| !k.algebraic()).map(|(t, _)| t).collect();
            // 超越数が 1 つか、同じ超越数（π か e）の違う累乗の和（代数的な係数の多項式）
            let one = rest.len() == 1 && kinds.contains(&Transcendental);
            let polynomial = |a: Atom| {
                let powers: Option<Vec<Rat>> = rest.iter().map(|t| power_of(t, a)).collect();
                powers.is_some_and(|mut p| {
                    p.sort();
                    p.windows(2).all(|w| w[0] != w[1])
                })
            };
            if one || polynomial(Atom::Pi) || polynomial(Atom::E) { Transcendental } else { Unknown }
        }
        Term::Fn(f, args) => {
            let [a] = args.as_slice() else { return Unknown };
            let k = kind_of(a);
            match f {
                // 表にある角は、式を作るときに平方根の式になっている
                Func::Sin | Func::Cos | Func::Tan if crate::exact::values::as_pi_multiple(a).is_some() => Irrational,
                Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh if k.algebraic() && nonzero(a) => Transcendental,
                Func::Ln | Func::Asin | Func::Acos | Func::Atan | Func::Asinh | Func::Acosh | Func::Atanh if k.algebraic() && nonzero(t) => Transcendental,
                // 10 の整数乗は、式を作るときに整数になっている
                Func::Log10 if k == Rational && nonzero(t) => Transcendental,
                Func::Abs if k == Rational || k == Transcendental || k == Irrational => k,
                Func::Floor | Func::Ceil | Func::Round | Func::Sign => Rational,
                _ => Unknown,
            }
        }
    }
}

/// t = c·aʳ（c は 0 でない代数的数、a は π か e、r は 0 でない有理数）の r
fn power_of(t: &Term, a: Atom) -> Option<Rat> {
    let atom = |t: &Term| match t {
        Term::Atom(b) if *b == a => Some(Rat::ONE),
        Term::Pow(b, e) if **b == Term::Atom(a) => e.as_rat().cloned(),
        _ => None,
    };
    match t {
        Term::Mul(v) => {
            let mut found = v.iter().filter_map(atom);
            let r = found.next()?;
            (found.next().is_none() && v.iter().all(|x| atom(x).is_some() || (kind_of(x).algebraic() && nonzero(x)))).then_some(r)
        }
        t => atom(t),
    }
}

/// 積が c·ln a / ln b（c は有理数、a, b は正の有理数）なら、その種類。有理数になるのは、a と b の素因数の指数が比例するときだけ
fn log_ratio(v: &[Term]) -> Option<Kind> {
    let (mut up, mut down) = (None, None);
    for t in v {
        let ln = |t: &Term| match t {
            Term::Fn(Func::Ln, a) => a.first().and_then(Term::as_rat).cloned(),
            _ => None,
        };
        match t {
            Term::Num(_) => {}
            Term::Pow(b, e) if **e == Term::int(-1) && down.is_none() => down = Some(ln(b)?),
            t if up.is_none() => up = Some(ln(t)?),
            _ => return None,
        }
    }
    let exponents = |q: &Rat| -> Option<Vec<(Int, i64)>> {
        let mut out = Vec::new();
        for (n, sign) in [(q.numerator().clone(), 1i64), (Int::from(q.denominator().clone()), -1)] {
            let (f, rest) = num::factor_int(&n, &Budget::new(WORK)).ok()?;
            if rest.is_some() {
                return None;
            }
            out.extend(f.into_iter().map(|(p, k)| (p, sign * k as i64)));
        }
        out.sort();
        Some(out)
    };
    let (a, b) = (exponents(&up?)?, exponents(&down?)?);
    let same = a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x.0 == y.0 && x.1 * b[0].1 == y.1 * a[0].1);
    Some(if same { Kind::Rational } else { Kind::Transcendental })
}

/// 幅のある区間の中の数（あれば 0 に近い整数、無ければ真ん中）
fn inside(s: &line_set::Span) -> f64 {
    let whole = 0.0f64.clamp((s.lo + 1e-9).ceil(), (s.hi - 1e-9).floor().max((s.lo + 1e-9).ceil()));
    if whole > s.lo && whole < s.hi {
        whole
    } else {
        s.lo + (s.hi - s.lo) / 2.0
    }
}
