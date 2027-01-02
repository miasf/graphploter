//! 数値で求めた積分の値を覚えておく。
//!
//! 1 つの行を読む間に、種類の文・厳密値の照らし合わせ・値の欄が、同じ積分 $\iint_{x^2+y^2\le1}\frac{dx\,dy}{\sqrt{1-x^2-y^2}}$ を 3 回ずつ計算していた
//! （1 回に 1 秒かかる積分は 3 秒）。値は、式・端・スライダーの値だけで決まるので、時間のかかったものを覚えて使い回す。「発散します」などの、値の無い理由も同じ。
//!
//! 覚えるのは、数・文字・四則・関数だけの式の積分。定義した名前・命令・∞ までの和の入った式は、覚えない
//! （文の後ろで決まるものが、式に現れない）。計算の途中で付いた注・近似の印・使ったスライダーも一緒に覚えて、使うときに付け直すので、
//! 前に何を計算したかで答えの文は変わらない

use super::*;
use num_complex::Complex64;

/// 覚える値
#[derive(Clone)]
pub(super) enum Value {
    /// 1 変数（入れ子も）の積分: 値・誤差が目標に届かなかったか・端に ∞ があるか。値の無い理由（発散など）も
    Line(Option<Result<(Complex64, bool, bool), String>>),
    /// 領域の積分
    Region(Result<Option<Expr>, String>),
    /// ∞ までの和
    Sum(Result<Expr, String>),
    /// 極限
    Limit(Result<Expr, String>),
}

#[derive(Clone)]
struct Kept {
    key: String,
    value: Value,
    notes: Vec<String>,
    /// 近似・数値・丸めの印
    marks: [bool; 3],
    doubts: Vec<crate::claim::doubt::Doubt>,
    params: Vec<String>,
}

/// 覚える数（極限 1 つの標本は、数十個）
const MOST: usize = 512;
/// これより早く終わった計算は覚えない [ms]
const SHORT: f64 = 10.0;
/// ∞ までの和は 1 つが短く、番号を変えて何百回も出てくる（$D_{n+1}=\sum_k\binom nkD_k$ に n を入れて確かめると、どの $D_k$ も毎回足し直す） [ms]
const SHORT_SUM: f64 = 0.05;
/// 極限の標本ごとの積分 [ms]
const SHORT_SAMPLE: f64 = 1.0;

thread_local! {
    static KEPT: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

/// 式に使ったスライダーを集めながら、覚えてよい形かを見る
fn plain(e: &Expr, bound: &mut Vec<String>, params: &Params, used: &mut Vec<String>) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) => true,
        Expr::Var(v) => {
            if bound.contains(v) {
                return true;
            }
            if params.contains_key(v) && !used.contains(v) {
                used.push(v.clone());
            }
            params.contains_key(v)
        }
        Expr::Neg(a) => plain(a, bound, params, used),
        Expr::Bin(_, a, b) => plain(a, bound, params, used) && plain(b, bound, params, used),
        Expr::Call(_, v) => v.iter().all(|e| plain(e, bound, params, used)),
        Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
            args.iter().all(|e| plain(e, bound, params, used)) && {
                bound.push(var.clone());
                let ok = plain(body, bound, params, used);
                bound.pop();
                ok
            }
        }
        _ => false,
    }
}

/// 極限の中身として覚えてよい形か: [`plain`] のものと、端が有限の和・積
fn plain_limit(e: &Expr, bound: &mut Vec<String>, params: &Params, used: &mut Vec<String>) -> bool {
    match e {
        Expr::Neg(a) => plain_limit(a, bound, params, used),
        Expr::Bin(_, a, b) => plain_limit(a, bound, params, used) && plain_limit(b, bound, params, used),
        Expr::Call(_, v) => v.iter().all(|e| plain_limit(e, bound, params, used)),
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod" | "int") && args.len() == 2 && (op == "int" || args.iter().all(|a| a.infinity_sign().is_none())) => {
            args.iter().all(|e| plain(e, bound, params, used)) && {
                bound.push(var.clone());
                let ok = plain_limit(body, bound, params, used);
                bound.pop();
                ok
            }
        }
        e => plain(e, bound, params, used),
    }
}

impl Expander<'_> {
    /// 積分の変数 `vars` と、端・条件・中身の式 `parts` で決まる計算 `run` の値。`what` は計算の種類
    pub(super) fn kept<T>(&mut self, what: &str, vars: &[String], parts: &[&Expr], wrap: impl Fn(&T) -> Option<Value>, open: impl Fn(Value) -> Option<T>, run: impl FnOnce(&mut Self) -> T) -> T {
        let (mut bound, mut params) = (vars.to_vec(), Vec::new());
        let form = if what.starts_with("limit") { plain_limit } else { plain };
        if !parts.iter().all(|e| form(e, &mut bound, self.params, &mut params)) {
            return run(self);
        }
        // 極限の標本は粗い目標で計算するので、ふつうの積分とは別に覚える（1 つの行が、同じ極限を、種類の文・主張・厳密値の照らし合わせで何度も調べる）
        let sample = (self.probing_limit, self.limit_sample_depth);
        let values: Vec<String> = params.iter().map(|n| format!("{n}={:?}", self.params.get(n))).collect();
        let key = format!("{what}\u{1}{sample:?}\u{1}{}\u{1}{}\u{1}{vars:?}\u{1}{parts:?}\u{1}{}", self.int_depth, self.whole_tails, values.join(","));
        if let Some(k) = KEPT.with(|k| k.borrow().iter().find(|k| k.key == key).cloned()) {
            if let Some(out) = open(k.value) {
                k.notes.iter().for_each(|n| add_note(n));
                note_params(&k.params);
                raise(k.marks);
                k.doubts.iter().for_each(|d| crate::claim::doubt::mark_within(d.side, d.why, d.width));
                return out;
            }
        }
        // 今までの注と印を取っておき、この計算で付いたものだけを見る
        let notes = NOTES.take();
        let marks = [APPROX.replace(false), NUMERIC.replace(false), ROUNDED.replace(false)];
        let start = crate::timing::now_ms();
        let (out, doubts) = crate::claim::doubt::within(|| run(self));
        let slow = crate::timing::now_ms() - start > if what == "sum" { SHORT_SUM } else if sample.1 > 0 { SHORT_SAMPLE } else { SHORT };
        let (own, raised) = (NOTES.replace(notes), [APPROX.replace(marks[0]), NUMERIC.replace(marks[1]), ROUNDED.replace(marks[2])]);
        own.iter().for_each(|n| add_note(n));
        raise(raised);
        if let Some(value) = wrap(&out).filter(|_| slow && !crate::timing::is_paused() && !crate::timing::overtime()) {
            KEPT.with(|k| {
                let mut k = k.borrow_mut();
                if k.len() >= MOST {
                    k.remove(0);
                }
                k.push(Kept { key, value, notes: own, marks: raised, doubts, params });
            });
        }
        out
    }
}

fn raise(marks: [bool; 3]) {
    if marks[0] {
        APPROX.set(true);
    }
    if marks[1] {
        mark_numeric();
    }
    if marks[2] {
        mark_rounded();
    }
}
