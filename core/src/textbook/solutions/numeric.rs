//! 式で書けない解の値 $h(\frac12)$（$h'=x+h^2,\ h(0)=0$）: 初期条件の点から数値で解いた値 `@odeat(値,誤差)`。
//!
//! 厳密値の道はこの命令を読まないので、近似の値を正確な数と取り違えない（等式は、近いだけでは真と言わない）。次のときだけ値にする:
//!
//! - 条件が、1 つの点に、成分の数だけそろっている（足りない条件を、図のための既定の値で補わない）
//! - 許しの違う 2 回の解き方が、点まで届いて同じ値になる（途中で発散する解の、先の値は出さない）
//! - 通り道で、右辺が状態について急に変わらない（$y'=\sqrt y,\ y(0)=0$ のように、解が 1 つに決まらないことがある点を通らない）

use crate::equation::{Ode, Space};
use crate::eval::Params;
use crate::ode::{solve_with_tol, Options, Step, MAX_STEPS};
use crate::parser::Expr;

/// 値の命令
const COMMAND: &str = "@odeat(";
/// 2 回の解き方の許し（絶対, 相対）
const FINE: (f64, f64) = (1e-14, 1e-13);
const LOOSE: (f64, f64) = (1e-12, 1e-11);
/// 値として出す誤差の上限（大きさに比べて）
const ROUGH: f64 = 1e-8;

/// 解いた答え
pub(super) enum Value {
    Found(f64, f64),
    /// 条件の点からその点まで、届かないか 1 つに決まらない
    Broken,
}

/// 文字を替えた方程式 `text`（未知関数は y か x, y, z）の、成分 `name` の `order` 階の導関数の、`at` での値。方程式の形・条件が合わなければ `None`
pub(super) fn value(text: &str, name: &str, order: usize, at: f64, params: &Params) -> Option<Value> {
    let ode = system(text, params)?;
    let from = ode.t0?;
    let n = ode.rhs.len();
    let base = if order == 0 { name.to_string() } else { format!("#{name}{order}") };
    let states = &ode.vars[..n];
    // いちばん高い階の導関数は、右辺の値
    let (index, top) = match states.iter().position(|s| *s == base) {
        Some(k) => (k, false),
        None => {
            let below = if order == 1 { name.to_string() } else { format!("#{name}{}", order.checked_sub(1)?) };
            (states.iter().position(|s| *s == below)?, true)
        }
    };
    let slope = |t: f64, y: &[f64], dy: &mut [f64]| {
        let cols: Vec<[f64; 1]> = y.iter().chain([&t]).map(|v| [*v]).collect();
        let refs: Vec<&[f64]> = cols.iter().map(<[f64; 1]>::as_slice).collect();
        for (d, p) in dy.iter_mut().zip(&ode.rhs) {
            let mut out = [0.0];
            p.eval_batch_real(&refs, &mut out);
            *d = out[0];
        }
    };
    let start = ode.inits.first()?;
    if ode.span.is_some_and(|(a, b)| at < a || at > b) {
        return None;
    }
    let run = |tol: (f64, f64)| -> Option<Vec<f64>> {
        let mut last = (from, start.clone());
        let mut smooth = steady(&slope, from, start);
        if at != from {
            let opt = Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: MAX_STEPS };
            solve_with_tol(&mut |t, y, dy| slope(t, y, dy), from, start, at, opt, tol, &mut |s: &Step| {
                last = (s.t1, s.y1.to_vec());
                smooth = smooth && steady(&slope, s.t1, s.y1);
                smooth
            });
        }
        let there = (at - last.0).abs() <= 1e-12 * (1.0 + (at - from).abs());
        (smooth && there && last.1.iter().all(|v| v.is_finite())).then_some(last.1)
    };
    let (Some(a), Some(b)) = (run(FINE), run(LOOSE)) else { return Some(Value::Broken) };
    let pick = |y: &[f64]| {
        if !top {
            return y[index];
        }
        let mut dy = vec![0.0; n];
        slope(at, y, &mut dy);
        dy[index]
    };
    let (p, q) = (pick(&a), pick(&b));
    let error = (p - q).abs().max(1e-13 * p.abs());
    if !p.is_finite() || error > ROUGH * p.abs().max(1.0) {
        return Some(Value::Broken);
    }
    Some(Value::Found(p, error))
}

/// 右辺が、状態の小さなずれに比例してしか変わらないか（$\sqrt y$ の $y=0$ では、ずれより急に変わる）
fn steady(slope: &dyn Fn(f64, &[f64], &mut [f64]), t: f64, y: &[f64]) -> bool {
    let n = y.len();
    let mut here = vec![0.0; n];
    slope(t, y, &mut here);
    if here.iter().any(|v| !v.is_finite()) {
        return false;
    }
    let size = 1.0 + y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    (0..n).all(|k| {
        let change = |d: f64| {
            [-d, d].iter().map(|d| {
                let mut p = y.to_vec();
                p[k] += d * size;
                let mut dy = vec![0.0; n];
                slope(t, &p, &mut dy);
                // 片側に値が無ければ（√ の中が負）、端にいる
                dy.iter().zip(&here).map(|(a, b)| if a.is_finite() { (a - b).abs() } else { f64::INFINITY }).fold(0.0f64, f64::max) / (d.abs() * size)
            }).fold(0.0f64, f64::max)
        };
        let (near, far) = (change(1e-8), change(1e-5));
        near.is_finite() && near <= 10.0 * far + 1.0
    })
}

/// 条件のそろった、初期値問題
fn system(text: &str, params: &Params) -> Option<Ode> {
    let ode = crate::expand::isolated(|| crate::equation::ode_of(text, params, &Space::basic(3, [0, 1, 2], vec![0.0; 3])))?;
    // 書いた条件の数（既定の値で補った成分があれば使わない）
    let conditions = crate::views::split_outside(text, ',')?.iter().filter(|p| {
        let head: String = p.text.chars().filter(|c| *c != ' ').collect();
        let head = head.trim_start_matches(['x', 'y', 'z']).trim_start_matches(['\'', '′']);
        head.starts_with('(') && head.split_once(")=").is_some()
    }).count();
    (ode.boundary.is_none() && ode.inits.len() == 1 && conditions == ode.rhs.len()).then_some(ode)
}

/// 値の命令の文
pub(super) fn written(v: f64, error: f64) -> String {
    format!("{COMMAND}{v:?},{error:?})")
}

/// `@odeat(値,誤差)`
pub(crate) fn at(_: &mut crate::expand::Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    let number = |e: &Expr| match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => if let Expr::Num(v) = &**a { Some(-v) } else { None },
        _ => None,
    };
    let [v, _] = args else { return Err("内部エラー: 数値解の値の形".into()) };
    let v = number(v).ok_or("内部エラー: 数値解の値")?;
    crate::expand::mark_numeric();
    crate::expand::mark_rounded();
    crate::expand::add_note("解の式が無いので、数値で解いた近似の値です");
    Ok(crate::expand::Val::S(Expr::Num(v)))
}
