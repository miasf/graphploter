//! #380: 小さな円の和集合（フォード円）の、図形と注目する点と、それに掛かる時間。

use graph_core::eval::{Params, Program};
use graph_core::mesh::Domain;
use graph_core::parser::parse;
use graph_core::system::flat_points;
use graph_core::{definitions, last_poi, plot};

/// フォード円 14 個（q ≤ 4。p/q が約分できるものは大きい円の中に入る）
const FORD: &str = "@bigcup(q; 1<=q<=4) @bigcup(p; 0<=p<=q) ⦃(x,y)∣(x-((p)/(q)))^(2)+(y-((1)/(2q^(2))))^(2)<=((1)/(4q^(4)))⦄";

/// 縦横の比がいろいろな表示範囲（比 1.6 を超えると、前は接点の候補が曲線の頂点の数だけ出た）
const VIEWS: [[f64; 4]; 5] = [[-0.6, 1.6, -0.6, 1.6], [-0.5, 1.5, 0.0, 1.0], [-2.0, 3.0, -0.1, 1.1], [-0.6, 1.6, -3.0, 3.0], [-5.0, 5.0, -5.0, 5.0]];

/// 注目する点も頼んで描く（flags のビット 4）。戻り値は (注目する点, 境界の長さ)
fn draw(src: &str, v: &[f64; 4]) -> (Vec<[f64; 2]>, f64) {
    definitions("");
    let dom = [v[0], v[1], v[2], v[3], -1.0, 1.0];
    let m = plot(src, &dom, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 16)
        .unwrap_or_else(|_| panic!("描けない"));
    (last_poi().chunks_exact(6).map(|p| [p[0], p[1]]).collect(), m.set_info()[1])
}

/// 円ごとの、いちばん上の点（注目する点）と、周の長さの和 π Σ 1/q²（約分できない p/q だけ。±5 では 1 番小さい円が 2 マスなので 0.9 倍まで）
#[test]
fn ford_circles_keep_their_points_and_length() {
    let circles = [(0, 1), (1, 1), (1, 2), (1, 3), (2, 3), (1, 4), (3, 4)];
    let want: f64 = circles.iter().map(|&(_, q)| std::f64::consts::PI / f64::from(q * q)).sum();
    for v in &VIEWS {
        let (got, len) = draw(FORD, v);
        // ±5 では、いちばん小さい円は 1 マスほどで、注目する点は粗くしか求まらない
        for (p, q) in circles.into_iter().filter(|&(_, q)| v[1] < 5.0 || q <= 2) {
            let top = [f64::from(p) / f64::from(q), 1.0 / f64::from(q * q)];
            assert!(got.iter().any(|g| (g[0] - top[0]).hypot(g[1] - top[1]) < 1e-6), "{v:?}: {top:?} が無い: {got:?}");
        }
        assert!(len > 0.88 * want && len < 1.001 * want, "{v:?}: 周 {len}（正解 {want}）");
    }
}

/// 縦横のマスの比が変わっても、符号を変えずに接する点は見つかる: フォード円 0/1 と 1/1 の接点 (1/2, 1/2)、0/1 と 1/2 の接点 (2/5, 1/5)
#[test]
fn touching_points_are_found_in_any_aspect() {
    let vars = ["x", "y", "z"];
    let circle = |src: &str| Program::compile_with(&parse(src).expect("読める"), &vars, &Params::new()).expect("計算できる");
    let big = circle("x^2+(y-1/2)^2-1/4");
    for (other, want) in [("(x-1)^2+(y-1/2)^2-1/4", [0.5, 0.5]), ("(x-1/2)^2+(y-1/8)^2-1/64", [0.4, 0.2])] {
        for v in &VIEWS {
            let dom = Domain { lo: [v[0], v[2], -1.0], hi: [v[1], v[3], 1.0] };
            let got = flat_points(&big, &circle(other), dom, 160);
            assert!(got.len() == 1 && (got[0][0] - want[0]).hypot(got[0][1] - want[1]) < 1e-6, "{v:?} {other}: {got:?}");
        }
    }
}

/// 時間: どの表示範囲でも、図形と注目する点を合わせて 1 秒以内（2026-12-22 に 0.11〜0.14 秒。前は −0.5〜1.5 × 0〜1 で 0.99 秒）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで node scripts/timing.mjs")]
fn ford_circles_are_fast() {
    for v in &VIEWS {
        let t = std::time::Instant::now();
        draw(FORD, v);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        eprintln!("{v:?}: {ms:.0} ms");
        assert!(ms < 400.0, "{v:?}: {ms:.0} ms");
    }
}
