//! 特殊関数の精度の表（`docs/plan-performance.md` の N10）。
//!
//! `tools/special-ref/make_n10.py` が mpmath 40 桁で作った参照値（関数ごとに実数 50 点・複素数 150 点）と比べ、
//! 関数ごとに点の数・相対誤差の最大・そのときの式・計算できなかった点の数を Markdown の表で出す
//! （`cargo test --release --test special_n10 -- --nocapture`）。
//! 上限（D12）: 関数ごとに、表を作ったときの誤差の最大の 10 倍（下限 1e-13）と、計算できなかった点の数。悪くなったら落ちる
//! （直すのは別のステップ）。

use graph_core::equation::eval_constant;
use num_complex::Complex64 as C;

const TABLE: &[(&str, &str, f64, f64)] = include!("data/special_n10.inc");

/// (関数, 相対誤差の上限, 計算できなかった点の数の上限)
const BOUND: &[(&str, f64, usize)] = include!("data/special_n10_bound.inc");

fn value(src: &str) -> Option<C> {
    let re = eval_constant(&format!("Re({src})")).ok()?;
    let im = eval_constant(&format!("Im({src})")).ok()?;
    (re.is_finite() && im.is_finite()).then_some(C::new(re, im))
}

/// 相対誤差（参照値が小さいときは、参照値の大きさ 1e-300 で割らないように絶対誤差との小さい方）
fn rel(got: C, want: C) -> f64 {
    let err = (got - want).norm();
    if want.norm() > 0.0 { err / want.norm() } else { err }
}

struct Stat {
    name: &'static str,
    points: usize,
    worst: f64,
    worst_src: &'static str,
    failed: usize,
}

fn stats() -> Vec<Stat> {
    let mut out: Vec<Stat> = Vec::new();
    for &(name, src, re, im) in TABLE {
        if out.last().map_or(true, |s| s.name != name) {
            out.push(Stat { name, points: 0, worst: 0.0, worst_src: "", failed: 0 });
        }
        let s = out.last_mut().unwrap();
        s.points += 1;
        match value(src) {
            Some(got) => {
                let r = rel(got, C::new(re, im));
                if r.is_nan() || r > s.worst {
                    s.worst = if r.is_nan() { f64::INFINITY } else { r };
                    s.worst_src = src;
                }
            }
            None => s.failed += 1,
        }
    }
    out
}

#[test]
fn special_function_accuracy_table() {
    let st = stats();
    println!("| 関数 | 点の数 | 相対誤差の最大 | そのときの式 | 計算できなかった点 |");
    println!("|---|---|---|---|---|");
    for s in &st {
        println!("| `{}` | {} | {:.1e} | `{}` | {} |", s.name, s.points, s.worst, s.worst_src, s.failed);
    }
    // 上限の表の下書き（表を作り直したら、この出力で special_n10_bound.inc を書き直す）
    if std::env::var("N10_BOUND").is_ok() {
        println!("&[");
        for s in &st {
            println!("    (\"{}\", {:e}, {}),", s.name, (10.0 * s.worst).max(1e-13), s.failed);
        }
        println!("]");
    }
    let mut bad = Vec::new();
    for s in &st {
        match BOUND.iter().find(|b| b.0 == s.name) {
            Some(&(_, tol, failed)) => {
                if !(s.worst <= tol) {
                    bad.push(format!("{}: 相対誤差 {:.1e}（上限 {tol:.0e}。{}）", s.name, s.worst, s.worst_src));
                }
                if s.failed > failed {
                    bad.push(format!("{}: 計算できなかった点 {}（上限 {failed}）", s.name, s.failed));
                }
            }
            None => bad.push(format!("{}: 上限が無い", s.name)),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 1.2 の表 5 で悪かった 2 点が表に入っている
#[test]
fn known_bad_points_are_in_the_table() {
    for src in ["besselY(1, 8.91)", "besselK(1, (0.42-9.58*i))"] {
        assert!(TABLE.iter().any(|r| r.1 == src), "{src} が表に無い");
    }
}
