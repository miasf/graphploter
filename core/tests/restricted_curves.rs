//! 範囲つきの陽関数 `y=C(x), 0≤x<1` の曲線は、範囲の無い行と同じ細かさで描く（細かい段の角・境目の端・縦の切り取り）。
//! 角の座標と端の高さは手計算。

use graph_core::{definitions, plot, view_settings};

type Runs = Vec<Vec<[f64; 2]>>;

fn draw(defs: &str, row: &str, x: [f64; 2], y: [f64; 2]) -> Runs {
    definitions(defs);
    view_settings("");
    let b = [x[0], x[1], y[0], y[1], -5.0, 5.0];
    let m = plot(row, &b, 150, 80, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{row} が描けない"));
    let p: Vec<[f64; 2]> = m.positions().chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
    p.split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(<[_]>::to_vec).collect()
}

/// 点から折れ線までの距離
fn far(runs: &Runs, q: [f64; 2]) -> f64 {
    let one = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0] * d[0] + d[1] * d[1];
        let t = if l == 0.0 { 0.0 } else { (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) };
        (a[0] + t * d[0] - q[0]).hypot(a[1] + t * d[1] - q[1])
    };
    runs.iter().flat_map(|r| r.windows(2).map(|w| one(w[0], w[1]))).fold(f64::INFINITY, f64::min)
}

/// n 段の階段（真ん中の 3 分の 1 を平らに）
fn stairs(name: &str, v: &str, n: u32) -> String {
    format!(
        "{name}({v})= @sum(k,1,{n}) ((min(1,mod(floor(3^(k)*{v}),3)))/(2^(k))) @prod(j,1,k-1) abs(mod(floor(3^(j)*{v}),3)-1)+((1)/(2^({n}))) mod(3^({n})*{v},1) @prod(j,1,{n}) abs(mod(floor(3^(j)*{v}),3)-1)"
    )
}

/// 段の角: 残った区間の両端 (a, 高さ)。k 番目の区間は、2 進の桁 0・1 を 3 進の桁 0・2 にした所から長さ 3^-n
fn corners(n: u32) -> Vec<[f64; 2]> {
    (0..1u32 << n)
        .flat_map(|k| {
            let left: f64 = (0..n).map(|i| if k >> (n - 1 - i) & 1 == 1 { 2.0 / 3f64.powi(i as i32 + 1) } else { 0.0 }).sum();
            let (h, w) = (f64::from(k) / f64::from(1u32 << n), 3f64.powi(-(n as i32)));
            [[left, h], [left + w, h + 0.5f64.powi(n as i32)]]
        })
        .collect()
}

#[test]
fn stairs_keep_every_corner() {
    for (name, v, n) in [("C", "x", 5), ("F", "t", 4), ("C", "x", 2)] {
        let defs = stairs(name, v, n);
        for wide in [([-0.2, 1.2], [-0.2, 1.2]), ([-3.0, 3.0], [-3.0, 3.0])] {
            let runs = draw(&defs, &format!("y={name}(x), 0<=x<1"), wide.0, wide.1);
            for c in corners(n) {
                assert!(far(&runs, c) < 2e-3 * (wide.0[1] - wide.0[0]), "{name} {n} 段 {wide:?}: 角 {c:?} から {}", far(&runs, c));
            }
            // 右の端で、次の周期の 0 へ落ちる線を引かない
            assert!(runs.iter().flatten().all(|p| p[0] < 0.9 || p[1] > 0.7), "{name} {n} 段の右の端");
            assert!(runs.iter().flatten().all(|p| p[0] > 0.1 || p[1] < 0.3), "{name} {n} 段の左の端");
        }
    }
}

/// 端は、条件の境目ちょうど。横と縦を入れ替えても、幅が画面の 1 目盛りより狭くても同じ
#[test]
fn ends_are_on_the_border() {
    for (row, a, b) in [
        ("y=x^2, 0<=x<=2", [0.0, 0.0], [2.0, 4.0]),
        ("y=x^2, 0<x<2", [0.0, 0.0], [2.0, 4.0]),
        ("x=y^2, -1<=y<=2", [1.0, -1.0], [4.0, 2.0]),
        ("y=3x, 0.001<=x<=0.004", [0.001, 0.003], [0.004, 0.012]),
        ("y=x^3, x^2<=1", [-1.0, -1.0], [1.0, 1.0]),
    ] {
        let runs = draw("", row, [-5.0, 5.0], [-5.0, 5.0]);
        assert_eq!(runs.len(), 1, "{row}: {runs:?}");
        let mut e = [runs[0][0], runs[0][runs[0].len() - 1]];
        if (e[0][0] + e[0][1]) > (e[1][0] + e[1][1]) {
            e.swap(0, 1);
        }
        for (p, q) in e.iter().zip([a, b]) {
            assert!((p[0] - q[0]).abs() < 1e-5 && (p[1] - q[1]).abs() < 1e-5, "{row}: 端 {p:?} 正解 {q:?}");
        }
    }
}

/// 縦の座標の入った条件・いくつもの条件・離れた範囲
#[test]
fn other_conditions() {
    let runs = draw("", "y=x^2, y<=1", [-5.0, 5.0], [-5.0, 5.0]);
    assert!(runs.iter().flatten().all(|p| p[1] <= 1.0 + 1e-5) && far(&runs, [1.0, 1.0]) < 1e-5 && far(&runs, [-1.0, 1.0]) < 1e-5);
    let runs = draw("", "y=x^2, y<=1, x>=0", [-5.0, 5.0], [-5.0, 5.0]);
    assert!(runs.iter().flatten().all(|p| p[0] >= -1e-6 && p[1] <= 1.0 + 1e-5) && far(&runs, [0.0, 0.0]) < 1e-5 && far(&runs, [1.0, 1.0]) < 1e-5);
    let runs = draw("", "y=x, x^2>=1", [-3.0, 3.0], [-3.0, 3.0]);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs.iter().flatten().all(|p| p[0].abs() >= 1.0 - 1e-6));
    // どこも満たさない
    assert!(draw("", "y=x, x>4", [-3.0, 3.0], [-3.0, 3.0]).is_empty());
}

/// 狭い範囲・細かい刻みでも、頂点の列を抜かない（どの点も式のとおりで、続きは 1 本）
#[test]
fn no_vertex_is_lost() {
    for (row, f) in [("y=sin(30x), 0<=x<=2", (|x: f64| (30.0 * x).sin()) as fn(f64) -> f64), ("y=x^2, 0<=x<=0.05", |x| x * x)] {
        let runs = draw("", row, [-3.0, 3.0], [-3.0, 3.0]);
        assert_eq!(runs.len(), 1, "{row}");
        let end = runs[0][runs[0].len() - 1][0];
        for k in 0..=1000 {
            let x = end * f64::from(k) / 1000.0;
            assert!(far(&runs, [x, f(x)]) < 6e-3, "{row}: x = {x} で {}", far(&runs, [x, f(x)]));
        }
    }
    // 接するだけの点
    for row in ["y=x^2, y<=0", "y=x, x^2<=0"] {
        let runs = draw("", row, [-3.0, 3.0], [-3.0, 3.0]);
        assert!(runs.iter().flatten().all(|p| p[0].hypot(p[1]) < 1e-3), "{row}: {runs:?}");
    }
}

/// 定義域の端が条件の境目と重なっても、端に余分な点を重ねない（√x は x < 0 で値が無い）
#[test]
fn no_point_on_top_of_an_end() {
    for row in ["y=sqrt(x), 0<=x<=2", "y=sqrt(x), x<=2", "y=sqrt(x)+x, 0<=x<=0.7"] {
        let runs = draw("", row, [-3.0, 3.0], [-3.0, 3.0]);
        assert_eq!(runs.len(), 1, "{row}: {runs:?}");
    }
}
