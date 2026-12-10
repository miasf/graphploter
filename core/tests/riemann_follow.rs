//! 経路に沿って値を続ける（文書 1 `docs/plan-riemann-topology.md` の R5 の完了の条件）。
//! 軌跡の L7（交点で決まる点）と複素積分の Z5（多価関数を経路に沿って続ける）が使う形（[`follow`]・[`continue_along`]・[`follow_all`]）。

use graph_core::branch::monodromy::{cycles, monodromy};
use graph_core::branch::{continue_along, enumerate, follow, follow_all, Algebraic, Branches, StopWhy, ValueFn, ValueSet};
use graph_core::eval::Params;
use graph_core::parser::{parse, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};

const DOM: [(f64, f64); 2] = [(-3.0, 3.0), (-3.0, 3.0)];

fn in_z(src: &str) -> Expr {
    let z = parse("(x + i*y)").unwrap();
    parse(src).unwrap().substitute(&|n| (n == "z").then(|| z.clone()))
}

fn branches(src: &str, log_sheets: usize) -> Branches {
    enumerate(&in_z(src), &["x", "y"], &Params::new(), log_sheets, &DOM).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 中心 c・半径 r の円を `turns` 周（始めの角 θ0、反時計回り。点は 1 周 `per` 個、終わりの点も入れる）
fn circle(c: C, r: f64, theta0: f64, turns: f64, per: usize) -> Vec<C> {
    let m = (per as f64 * turns.abs()).round() as usize;
    (0..=m).map(|i| c + C::from_polar(r, theta0 + turns.signum() * TAU * i as f64 / per as f64)).collect()
}

/// 主値（枝 0）の値
fn principal(br: &Branches, z: C) -> C {
    br.values(&[z.re], &[z.im])[0]
}

/// $\sqrt z$ を単位円に沿って 1 周続けると、始めの値の符号が逆になる（途中の値は $e^{i\theta/2}$）。
/// 原点を囲まない円（主値の切れ目はまたぐ）では元に戻る
#[test]
fn square_root_changes_sign_around_the_unit_circle() {
    let br = branches("sqrt(z)", 3);
    let path = circle(C::new(0.0, 0.0), 1.0, 0.0, 1.0, 4096);
    let f = follow(&br, &path, C::new(1.0, 0.0));
    assert!(f.stop.is_none(), "{:?}", f.stop);
    for (i, w) in f.values.iter().enumerate() {
        let want = C::from_polar(1.0, PI * i as f64 / 4096.0);
        assert!((w - want).norm() < 1e-12, "{i}: {w} {want}");
    }
    assert!((f.values[4096] + 1.0).norm() < 1e-12);
    // 逆向き・始めの値が −1
    let back = circle(C::new(0.0, 0.0), 1.0, 0.0, -1.0, 64);
    let v = continue_along(&br, &back, C::new(-1.0, 0.0));
    assert!((v[64] - 1.0).norm() < 1e-12, "{}", v[64]);
    // 原点を囲まない（負の実軸をまたぐ）円: 1 周で元の値
    let off = circle(C::new(-2.0, 0.0), 1.0, 0.0, 1.0, 64);
    let start = principal(&br, off[0]);
    let v = continue_along(&br, &off, start);
    assert!((v[64] - start).norm() < 1e-12, "{} {start}", v[64]);
    // 方程式の根（R4。並びは点ごとに変わる）でも同じ
    let alg = Algebraic::new(&parse("w^2 - z").unwrap(), "z", "w", &Params::new(), &DOM).unwrap();
    let v = continue_along(&alg, &path, C::new(1.0, 0.0));
    assert!((v[4096] + 1.0).norm() < 1e-9, "{}", v[4096]);
}

/// $\log z$ を 1 周すると $2\pi i$ 増える。窓の端の枝に来たら窓を動かすので、何周しても・枚数が 1 や 2 でも・窓の外の値から出発しても続けられる
#[test]
fn log_gains_two_pi_i_per_turn() {
    for sheets in [1, 2, 3, 9] {
        let br = branches("ln(z)", sheets);
        for (turns, start) in [(1.0, 0.0), (3.0, 0.0), (-2.0, 0.0), (1.0, TAU), (-1.0, -3.0 * TAU)] {
            let path = circle(C::new(0.0, 0.0), 1.0, 0.0, turns, 512);
            let f = follow(&br, &path, C::new(0.0, start));
            assert!(f.stop.is_none(), "{sheets} 枚 {turns} 周: {:?}", f.stop);
            let end = f.values.last().unwrap();
            let want = C::new(0.0, start + TAU * turns);
            assert!((end - want).norm() < 1e-12, "{sheets} 枚 {turns} 周: {end} {want}");
            // 途中も連続（隣どうしの差が小さい）
            assert!(f.values.windows(2).all(|w| (w[1] - w[0]).norm() < 0.02), "{sheets} 枚 {turns} 周");
        }
    }
    // 合成した打ち切りの関数: √(log z) を、log z が 0 にならない円（|z| = 2）で 1 周 → √(log 2 + 2πi)
    let br = branches("sqrt(ln(z))", 3);
    let path = circle(C::new(0.0, 0.0), 2.0, 0.0, 1.0, 1024);
    let start = principal(&br, path[0]);
    let v = continue_along(&br, &path, start);
    let want = C::new(2f64.ln(), TAU).sqrt();
    assert!((v[1024] - want).norm() < 1e-12, "{} {want}", v[1024]);
}

/// 全部の値の入れ替わり（R3 の `monodromy` は [`follow_all`] の円の場合）
#[test]
fn permutations_along_paths() {
    let br = branches("cbrt(z^3 - 1)", 3);
    // 1 の周りの小さな円で 3 つの値が巡回する
    let l = monodromy(&br, C::new(1.0, 0.0), 0.1).expect("1 周");
    assert_eq!(cycles(&l.perm), vec![3]);
    // 3 つの分岐点を全部囲む円では入れ替わらない（無限遠で分岐しない）
    let l = follow_all(&br, &circle(C::new(0.0, 0.0), 2.0, 0.3, 1.0, 64)).expect("1 周");
    assert!(l.trivial(), "{l:?}");
    // 閉じていない経路: 置換として読む（並びは終わりの点の並び）
    let sq = branches("sqrt(z)", 3);
    let half = circle(C::new(0.0, 0.0), 1.0, 0.0, 0.5, 64);
    let l = follow_all(&sq, &half).expect("半周");
    let (a, b) = (sq.values(&[1.0], &[0.0]), sq.values(&[-1.0], &[1e-300]));
    for k in 0..2 {
        // 1 の値 a[k] を上半分に沿って続けると、−1 で i·a[k]
        assert!((b[l.perm[k]] - C::i() * a[k]).norm() < 1e-12, "{l:?}");
    }
}

/// L7 の形: 単位円と直線 $y = t$ の交点 $\{\pm\sqrt{1 - t^2} + it\}$（$|t| > 1$ では空）を、実の $t$ に沿って続ける。
/// 2 つの値は $t = \pm 1$ で合流して空になり、そこで止まる。4 本（出発の値 2 つ × 向き 2 つ）が $\pm i$ でつながって 1 つの円になる
#[test]
fn meet_points_vanish_past_the_tangent() {
    let meet = ValueFn {
        sheets: 2,
        f: |ts: &[f64], _: &[f64]| {
            ts.iter()
                .flat_map(|&t| {
                    let d = 1.0 - t * t;
                    if d < 0.0 {
                        [C::new(f64::NAN, f64::NAN); 2]
                    } else {
                        [C::new(d.sqrt(), t), C::new(-d.sqrt(), t)]
                    }
                })
                .collect::<Vec<_>>()
        },
    };
    let mut ends = Vec::new();
    for dir in [1.0, -1.0] {
        // t = 0 から ±1.5 まで（t = ±1 は点に無い）
        let path: Vec<C> = (0..=300).map(|i| C::new(dir * 1.5 * i as f64 / 300.0 + dir * 1e-3, 0.0)).collect();
        for side in [1.0, -1.0] {
            let t0 = path[0].re;
            let f = follow(&meet, &path, C::new(side * (1.0 - t0 * t0).sqrt(), t0));
            let stop = f.stop.unwrap_or_else(|| panic!("{dir} {side}: 止まらない"));
            assert!(matches!(stop.why, StopWhy::Vanished | StopWhy::Ambiguous), "{stop:?}");
            assert!((stop.z.re.abs() - 1.0).abs() < 1e-6, "{stop:?}");
            assert!((stop.w - C::new(0.0, dir)).norm() < 1e-2, "{stop:?}");
            for (p, w) in path.iter().zip(&f.values) {
                let t = p.re;
                if t.abs() < 1.0 && p.re.abs() <= stop.z.re.abs() {
                    // 枝を取り違えない（ずっと同じ側）
                    assert!((w - C::new(side * (1.0 - t * t).sqrt(), t)).norm() < 1e-12, "{dir} {side} t = {t}: {w}");
                } else if t.abs() > 1.0 {
                    assert!(w.re.is_nan(), "{dir} {side} t = {t}: {w}");
                }
            }
            ends.push((dir, stop.w));
        }
    }
    // 同じ向きの 2 本は同じ点（±i）で止まる: そこで 1 本につなぐと円になる
    for pair in ends.chunks(2) {
        assert!((pair[0].1 - pair[1].1).norm() < 2e-2, "{pair:?}");
    }
    // t = ±1 が経路の点のときも同じ所で止まる
    let path: Vec<C> = (0..=150).map(|i| C::new(i as f64 / 100.0, 0.0)).collect();
    let f = follow(&meet, &path, C::new(1.0, 0.0));
    let stop = f.stop.expect("止まる");
    assert_eq!(stop.seg, 99, "{stop:?}");
    assert!((stop.w - C::i()).norm() < 1e-2, "{stop:?}");
    assert!(f.values[99].re > 0.0 && f.values[100].re.is_nan());
    // 空の所から出発はできない
    assert_eq!(follow(&meet, &[C::new(2.0, 0.0)], C::new(0.0, 0.0)).stop.map(|s| s.why), Some(StopWhy::Start));
}

/// Z5 の形: $\oint_{|z|=1} \sqrt z\,dz$ を、経路に沿って続けた値で計算すると $-4/3$（出発は主値。主値のままだと 0 の近くの別の値）
#[test]
fn contour_integral_of_the_continued_square_root() {
    let br = branches("sqrt(z)", 3);
    let m = 4096;
    let path = circle(C::new(0.0, 0.0), 1.0, 0.0, 1.0, m);
    let v = continue_along(&br, &path, principal(&br, path[0]));
    // シンプソン則（θ で。dz = i z dθ）
    let h = TAU / m as f64;
    let f = |i: usize| v[i] * C::i() * path[i];
    let mut s = f(0) + f(m);
    for i in 1..m {
        s += f(i) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    let integral = s * h / 3.0;
    assert!((integral - C::new(-4.0 / 3.0, 0.0)).norm() < 1e-8, "{integral}");
}
