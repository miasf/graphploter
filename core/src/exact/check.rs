//! 照らし合わせ（計画 `docs/plan-exact-core.md` の 2.4）。
//!
//! 厳密値の道が出した答えを、元の問題を別の道で計算した値と比べる。相手は、元の積分・∞ までの和・極限を規則を使わずに
//! 高い精度の数値で計算した値（EX10。[`against_hiprec`]。基準 $10^{-30}$）があればそれ、無ければ今の f64 の道
//! （`equation::eval_constant_complex`。基準 $10^{-8}$）。

use super::ball;
use super::term::Term;
use crate::eval::Params;

/// 照らし合わせの結果
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// 一致した
    Agree,
    /// 食い違った（厳密値の道の値, 相手の値）
    Disagree { exact: (f64, f64), other: (f64, f64) },
    /// 相手の値が無い（今の道で計算できない。理由つき）
    NoPartner(String),
    /// 厳密値の道の答えの値を計算できない
    NoValue(String),
}

/// f64 の相手との一致の基準: |A − B| ≤ 10^{−8} max(1, |B|)
pub const F64_TOLERANCE: f64 = 1e-8;

/// 四則と整数の関数だけ（極限・積分・微分などの規則を使わない）の答えの基準。規則の誤りは大きくずれるが、
/// 今の道の f64 は桁落ち（ヒルベルト行列の逆行列で 4 × 10^{−8}）でずれるので、少し緩める
pub const F64_TOLERANCE_ARITHMETIC: f64 = 1e-6;

thread_local! {
    static TOLERANCE: std::cell::Cell<f64> = const { std::cell::Cell::new(F64_TOLERANCE) };
}

/// 照らし合わせの基準を決めて `f` を動かす
pub fn with_tolerance<T>(tol: f64, f: impl FnOnce() -> T) -> T {
    let before = TOLERANCE.with(|t| t.replace(tol));
    let r = f();
    TOLERANCE.with(|t| t.set(before));
    r
}

fn tolerance() -> f64 {
    TOLERANCE.with(|t| t.get())
}

/// 組・リストの答えを、成分ごとに今の f64 の道の値と比べる
pub fn items_against_f64(items: &[Term], source: &str, params: &Params) -> Check {
    let mut a = Vec::new();
    for t in items {
        match ball::value(t, 64) {
            Ok(b) => a.push(b.to_f64()),
            Err(e) => return Check::NoValue(format!("{e:?}")),
        }
    }
    let b: Vec<(f64, f64)> = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::equation::eval_constant_items(source, params))) {
        Ok(Ok(v)) => v.iter().map(|c| (c.re, c.im)).collect(),
        Ok(Err(e)) => return Check::NoPartner(e),
        Err(_) => return Check::NoPartner("今の道でパニック".into()),
    };
    if a.len() != b.len() {
        return Check::NoPartner(format!("成分の数が違います（{} と {}）", a.len(), b.len()));
    }
    for (x, y) in a.iter().zip(&b) {
        let d = ((x.0 - y.0).powi(2) + (x.1 - y.1).powi(2)).sqrt();
        if d > tolerance() * (y.0 * y.0 + y.1 * y.1).sqrt().max(1.0) {
            return Check::Disagree { exact: *x, other: *y };
        }
    }
    Check::Agree
}

/// 答え `t`（文字を含まない）を、`source` を今の f64 の道で計算した値と比べる
pub fn against_f64(t: &Term, source: &str, params: &Params) -> Check {
    let a = match ball::value(t, 64) {
        Ok(b) => b.to_f64(),
        Err(e) => return Check::NoValue(format!("{e:?}")),
    };
    let b = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::equation::eval_constant_complex(source, params))) {
        Ok(Ok(c)) => (c.re, c.im),
        Ok(Err(e)) => return Check::NoPartner(e),
        Err(_) => return Check::NoPartner("今の道でパニック".into()),
    };
    let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let m = (b.0 * b.0 + b.1 * b.1).sqrt().max(1.0);
    if d <= tolerance() * m {
        Check::Agree
    } else {
        Check::Disagree { exact: a, other: b }
    }
}

/// 答え `t`（数・組・行列）が、`source` を分数で直接計算した値（[`super::fractions`]）と同じか。分数で計算できない式・答えが分数でないときは None
pub fn against_fractions(t: &Term, source: &str, params: &Params) -> Option<bool> {
    use super::fractions::Value;
    let v = super::fractions::value(source, params)?;
    match (t, v) {
        (Term::Tuple(a) | Term::List(a), Value::Matrix(_, 1, m)) | (Term::Matrix(_, _, a), Value::Matrix(_, _, m)) => {
            Some(a.len() == m.len() && a.iter().zip(&m).all(|(x, y)| x.as_rat() == Some(y)))
        }
        (t, Value::Number(q)) => Some(t.as_rat() == Some(&q)),
        _ => None,
    }
}

/// 厳密値が見つからなかった問題の高い精度の数値（推定・50 桁の元）を、今の f64 の道が否定しないか。
/// f64 の道に値があれば相対 $10^{-5}$ で比べ（今の道の積分・外挿の誤差より広く。0 のそばでは、極限を含まない式は $10^{-10}$ まで見る:
/// 高い精度の求積が狭い山を見落とした 0 を、$10^{-6}$ の値と「合う」と言わない）、値が無ければ、理由が「振動」か「左右の極限が違う」のときだけ否定とみなす
pub fn fallback_agrees(v: (f64, f64), source: &str, params: &Params) -> bool {
    let run = |f: &dyn Fn() -> Result<(f64, f64), String>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(String::new()));
    match run(&|| crate::equation::eval_constant_complex(source, params).map(|c| (c.re, c.im))) {
        Ok(b) => {
            let near_zero = if source.contains("lim") { 1e-5 } else { 1e-10 };
            (v.0 - b.0).hypot(v.1 - b.1) <= (1e-5 * b.0.hypot(b.1)).max(near_zero)
        }
        // eval_constant_complex は理由をまとめてしまうので、理由は実数の値の道で読む
        Err(_) => match run(&|| crate::equation::eval_constant_with(source, params).map(|(x, _)| (x, 0.0))) {
            Err(e) => !e.contains("振動") && !e.contains("左極限と右極限"),
            Ok(_) => true,
        },
    }
}

/// 高い精度の相手（EX10）との一致の基準: $|A - B| \le 10^{-30}\max(1, |B|)$（計画の 2.4 の 3）
pub const HIPREC_TOLERANCE: f64 = 1e-30;

/// 答え `t`（文字を含まない）を、元の問題の高い精度の数値 `b`（EX10）と比べる。
/// 両方の誤差（答えの半径・数値の誤差の見積もり）を足した上で、差が $10^{-30}\max(1, |B|)$ 以下なら一致
pub fn against_hiprec(t: &Term, b: &super::hiprec::HiValue) -> Check {
    let a = match ball::value(t, 256) {
        Ok(a) => a,
        Err(e) => return Check::NoValue(format!("{e:?}")),
    };
    let bb = ball::Ball::new(b.re.clone(), b.im.clone(), b.err, 256);
    let d = ball::add(&a, &ball::neg(&bb));
    let one = ball::Mag::from_f64(1.0);
    let scale = if bb.mag().lt(&one) { one } else { bb.mag() };
    let tol = scale.mul(ball::Mag::from_f64(HIPREC_TOLERANCE)).add(d.rad);
    if d.mag().lt(&tol) || d.mag().is_zero() {
        Check::Agree
    } else {
        Check::Disagree { exact: a.to_f64(), other: b.to_f64() }
    }
}

/// 原始関数 g を微分した式と、中身 f の差が、いくつかの点で 0 か（値が計算できる点が 3 つ以上要る）
pub fn antiderivative(g: &Term, f: &Term, x: &str) -> Check {
    antiderivative_at(g, f, x, &[(3, 7), (5, 8), (4, 5), (7, 5), (11, 5), (13, 4), (-2, 3), (-9, 4)])
}

/// [`antiderivative`] を、点 $\frac{n}{d}$ を選んで（定義域の狭い中身を、テストで多くの点で確かめるため。IG0）
pub fn antiderivative_at(g: &Term, f: &Term, x: &str, points: &[(i64, u64)]) -> Check {
    let d = match super::diff::diff(g, x) {
        Ok(d) => super::term::add(vec![d, super::term::neg(f.clone())]),
        Err(e) => return Check::NoValue(format!("{e:?}")),
    };
    let mut ok = 0;
    for &(n, dd) in points {
        let v = Term::rat(n, dd);
        let Ok(t) = super::diff::subst_checked(&d, x, &v) else { continue };
        if !t.is_number() {
            return Check::NoValue("文字が残ります".into());
        }
        let Ok(b) = ball::residue(&t) else { continue };
        // 実数の点で中身が複素数になる所（定義域の外）は数えない
        let fv = super::diff::subst(f, x, &v);
        if let Ok(fb) = ball::value(&fv, 64) {
            if !fb.is_real() {
                continue;
            }
        } else {
            continue;
        }
        if !b.contains_zero() {
            let (re, im) = b.to_f64();
            return Check::Disagree { exact: (re, im), other: (0.0, 0.0) };
        }
        ok += 1;
    }
    if ok >= 3 {
        Check::Agree
    } else {
        Check::NoValue("確かめられる点が足りません".into())
    }
}
