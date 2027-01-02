//! 拡大・縮小しても、中心をずらしても、横長・縦長の画面でも、図が式と合っているか（点検の道具 `figure_check --views` で見つけた形）。
//! 答えは手計算か、曲線の上の点を式から作って確かめる。正しい形と、少し変えて図が無い・違うはずの形を対にする

use graph_core::{definitions, mesh, plot};

type P = [f64; 2];

struct Figure {
    /// 線分（点は両端が同じ）
    lines: Vec<[P; 2]>,
    kind: String,
    width: f64,
}

/// 画面と同じ細かさで描く。範囲は [横の最小, 最大, 縦の最小, 最大]
fn draw(src: &str, [a, b, c, d]: [f64; 4]) -> Figure {
    mesh::set_fixed_timing(true);
    definitions(src);
    let m = plot(
        src, &[a, b, c, d, -5.0, 5.0], 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 24, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    );
    let mut m = m.ok().expect("描けない");
    let o = m.origin();
    let list = |v: Vec<f32>| -> Vec<P> { v.chunks_exact(3).map(|p| [f64::from(p[0]) + o[0], f64::from(p[1]) + o[1]]).collect() };
    let shown = if m.indices().is_empty() { list(m.positions()) } else { Vec::new() };
    let mut lines = Vec::new();
    for run in [shown, list(m.take_extra()), list(m.take_outline()), list(m.take_outline_dashed())].iter().flat_map(|l| l.split(|p| p[0].is_nan())) {
        lines.extend(run.windows(2).map(|w| [w[0], w[1]]));
    }
    Figure { lines, kind: m.kind(), width: (b - a).min(d - c) }
}

/// 横 ±h・縦 ±0.9h
fn around(h: f64) -> [f64; 4] {
    [-h, h, -0.9 * h, 0.9 * h]
}

/// 画面のはじめの範囲と、その 10 倍・100 倍、1/10、中心をずらしたもの、横長、縦長
fn views() -> Vec<[f64; 4]> {
    let (x, y) = (12.6, 11.2);
    vec![
        [-x, x, -y, y],
        [-10.0 * x, 10.0 * x, -10.0 * y, 10.0 * y],
        [-100.0 * x, 100.0 * x, -100.0 * y, 100.0 * y],
        [-0.1 * x, 0.1 * x, -0.1 * y, 0.1 * y],
        [-0.4 * x, 1.6 * x, -1.4 * y, 0.6 * y],
        [-x, x, -0.45 * y, 0.45 * y],
        [-0.5 * x, 0.5 * x, -1.07 * y, 1.07 * y],
    ]
}

impl Figure {
    /// 点から線までの距離（表示範囲の狭いほうの幅に対する割合）
    fn off(&self, [x, y]: P) -> f64 {
        let to = |[a, b]: &[P; 2]| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let s = if l > 0.0 { (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
            (x - a[0] - s * d[0]).hypot(y - a[1] - s * d[1])
        };
        self.lines.iter().map(to).fold(f64::INFINITY, f64::min) / self.width
    }

    /// 点だけの図の、点の並び（横の座標の順）
    fn points(&self) -> Vec<P> {
        assert!(self.lines.iter().all(|[a, b]| a == b), "点でない線がある（{}）", self.kind);
        let mut out: Vec<P> = self.lines.iter().map(|l| l[0]).collect();
        out.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        out
    }
}

/// どの範囲でも、表示範囲の中の曲線の点 `at(0 〜 1)` の近くに線がある
fn follows(src: &str, at: &dyn Fn(f64, [f64; 4]) -> P) {
    let mut views_seen = 0;
    for v in views() {
        let f = draw(src, v);
        let (w, h) = (v[1] - v[0], v[3] - v[2]);
        let inside = |p: &P| p[0] > v[0] + 0.02 * w && p[0] < v[1] - 0.02 * w && p[1] > v[2] + 0.02 * h && p[1] < v[3] - 0.02 * h;
        let mut seen = 0;
        for p in (0..=240).map(|k| at(f64::from(k) / 240.0, v)).filter(inside) {
            seen += 1;
            assert!(f.off(p) < 4e-3, "{src} {v:?}: 曲線の上の点 {p:?} から線まで {}", f.off(p));
        }
        views_seen += usize::from(seen > 0);
    }
    // 1/10 の範囲に曲線が入らない式もある
    assert!(views_seen >= 6, "{src}: 曲線の入る範囲が {views_seen} 通りだけ");
}

/// 値が決まる所の端のすぐ内側を通る曲線
#[test]
fn curves_just_inside_the_edge_of_the_domain() {
    let turn = |s: f64| std::f64::consts::TAU * (s + 0.01);
    // 1 − r² = 0.01・0.0001、4 − x² − 4y² = 0.04
    follows("sqrt(1-x^(2)-y^(2))=0.1", &|s, _| [0.99f64.sqrt() * turn(s).cos(), 0.99f64.sqrt() * turn(s).sin()]);
    follows("sqrt(1-x^(2)-y^(2))=((1)/(100))", &|s, _| [0.9999f64.sqrt() * turn(s).cos(), 0.9999f64.sqrt() * turn(s).sin()]);
    follows("sqrt(4-x^(2)-4y^(2))=0.2", &|s, _| [3.96f64.sqrt() * turn(s).cos(), 0.99f64.sqrt() * turn(s).sin()]);
    // y = x² + 0.0025（表示範囲に入る所だけ）
    follows("sqrt(y-x^(2))=0.05", &|s, v| { let x = (2.0 * s - 1.0) * v[1].min(v[3].sqrt()); [x, x * x + 0.0025] });
    // 値の範囲の外の数には、点が無い
    for v in views() {
        for src in ["sqrt(1-x^(2)-y^(2))=-0.1", "sqrt(4-x^(2)-4y^(2))=2.1", "sqrt(y-x^(2))=-0.05"] {
            assert!(draw(src, v).lines.is_empty(), "{src} {v:?}");
        }
    }
}

/// マスより細い帯（すぐ隣を並んで通る 2 本）。広く縮小すると 1 本に見えるが、線は切れない
#[test]
fn two_lines_closer_than_a_cell() {
    let line = |gap: f64| move |s: f64, v: [f64; 4]| { let x = v[0] + s * (v[1] - v[0]); [x, x + gap] };
    follows("(x-y)^(2)=0.0001", &line(0.01));
    follows("(x-y)^(2)=0.0001", &line(-0.01));
    follows("abs(y-x)=0.01", &line(0.01));
    follows("(y-x)(y-x-0.02)=0", &line(0.02));
    // 傾きを変えたもの: y = −x/2 ± 0.005
    follows("(x+2y)^(2)=0.0001", &|s, v| { let x = v[0] + s * (v[1] - v[0]); [x, -0.5 * x + 0.005] });
    // 2 本の円（半径 2 の内と外）
    follows("(x^(2)+y^(2)-4)^(2)=0.01", &|s, _| { let t = std::f64::consts::TAU * (s + 0.01); [4.1f64.sqrt() * t.cos(), 4.1f64.sqrt() * t.sin()] });
    // 二重の線と、線の無い式
    follows("(x-y)^(2)=0", &line(0.0));
    for v in views() {
        for src in ["(x-y)^(2)=-0.0001", "(x+2y)^(2)+0.0001=0", "abs(y-x)=-0.01"] {
            assert!(draw(src, v).lines.is_empty(), "{src} {v:?}");
        }
    }
    // 帯の外に余分な線を出さない: 全部の頂点が x − y = ±0.01 のどちらかの上
    for v in views() {
        for p in draw("(x-y)^(2)=0.0001", v).lines.iter().flatten() {
            let d = ((p[0] - p[1]).abs() - 0.01).abs();
            assert!(d < 1e-3 * (v[1] - v[0]), "{v:?}: {p:?}");
        }
    }
}

/// 交点の数は、縮小しても変わらない（1 マスに 2 つ入る交点・値が決まる所の端の交点）
#[test]
fn crossings_survive_zooming_out() {
    for (src, want) in [
        ("y= sqrt(x),y=2x", vec![[0.0, 0.0], [0.25, 0.5]]),
        ("y=2x,y= sqrt(x)", vec![[0.0, 0.0], [0.25, 0.5]]),
        ("y= sqrt(x),y=x^(2)", vec![[0.0, 0.0], [1.0, 1.0]]),
        ("y= sqrt(x),y= abs(x)", vec![[0.0, 0.0], [1.0, 1.0]]),
        ("y= sqrt(1-x^(2)),y=((x)/(10))", vec![[1.0 / 1.01f64.sqrt(), 0.1 / 1.01f64.sqrt()]]),
        ("y=x^(3)-x,y=0", vec![[-1.0, 0.0], [0.0, 0.0], [1.0, 0.0]]),
        ("y= abs(x),y=((1)/(2))", vec![[-0.5, 0.5], [0.5, 0.5]]),
        // 交わらない対
        ("y= sqrt(x),y=-x-1", vec![]),
        ("y= sqrt(x)+1,y=x/10", vec![[111.989_795_918_4, 11.198_979_591_8]]),
        ("y=e^(x),y=2x", vec![]),
        ("y=x^(2)+1,y=x", vec![]),
    ] {
        for h in [5.0, 50.0, 500.0, 5000.0] {
            // √x + 1 = x/10 の交点: √x = t とすると t² − 10t − 10 = 0、t = 5 + √35
            let want: Vec<P> = if src.contains("x/10") {
                let t = 5.0 + 35f64.sqrt();
                if h > 200.0 { vec![[t * t, t + 1.0]] } else { vec![] }
            } else {
                want.clone()
            };
            let p = draw(src, around(h)).points();
            assert_eq!(p.len(), want.len(), "{src} ±{h}: {p:?}");
            for (q, w) in p.iter().zip(&want) {
                assert!((q[0] - w[0]).hypot(q[1] - w[1]) < 1e-5 * h, "{src} ±{h}: {q:?} ≠ {w:?}");
            }
        }
    }
}

/// 表示範囲の中で値が何桁も変わる式を、離れた曲線と「同じ」「重なる」と言わない
#[test]
fn steep_curves_are_not_called_the_same() {
    // e^x = 100x の根は 0.010102… と 6.472775…
    for (h, want) in [(50.0, 1), (500.0, 1), (5000.0, 2)] {
        let f = draw("y=e^(x),y=100x", around(h));
        assert!(!f.kind.contains("同じ") && !f.kind.contains("重なる"), "±{h}: {}", f.kind);
        assert_eq!(f.points().len(), want, "±{h}: {:?}", f.points());
    }
    for src in ["y=e^(-x),y=2x", "y= abs(x),y=e^(-x)", "y=-x,y=e^(x)", "y=3^(x),y=-x"] {
        for h in [5.0, 50.0, 500.0] {
            let f = draw(src, around(h));
            assert!(f.points().len() == 1, "{src} ±{h}: {} {:?}", f.kind, f.points());
        }
    }
    // 本当に同じ・一部で重なる
    for h in [5.0, 50.0, 500.0] {
        assert!(draw("y=e^(x),3y=3e^(x)", around(h)).lines.len() > 30, "±{h}");
        let f = draw("y= abs(x),y=x", around(h));
        assert!(f.off([0.5 * h, 0.5 * h]) < 1e-3 && f.off([-0.5 * h, 0.5 * h]) > 0.1, "±{h}: {}", f.kind);
    }
}

/// 波の山に接する点は、縮小しても全部出る
#[test]
fn touching_points_of_waves() {
    let pi = std::f64::consts::PI;
    for h in [20.0, 50.0, 200.0] {
        let want: Vec<f64> = (-100..=100).map(|k| (0.5 + 2.0 * f64::from(k)) * pi).filter(|x| x.abs() < h).collect();
        let p = draw("y= sin x,y=1", around(h)).points();
        assert_eq!(p.len(), want.len(), "±{h}: {p:?}");
        assert!(p.iter().zip(&want).all(|(q, x)| (q[0] - x).abs() < 1e-3 * h), "±{h}: {p:?}");
        assert!(draw("y= sin x,y=1.01", around(h)).points().is_empty(), "±{h}");
    }
}

/// 1 点だけ値の違う点（⌊cos x⌋ の x = 0）から、縦の線を引かない
#[test]
fn a_single_value_is_not_joined() {
    for c in [0.0, 0.0371, -0.2, 0.013] {
        for w in [5.0, 0.5, 0.05] {
            for src in ["y=x^(2)-floor(cos (x))", "y=2x^(2)-floor(cos (3x))", "y=floor(cos (x))+x^(2)"] {
                let up = if src.contains("-floor") { -0.5 } else { 0.5 };
                let f = draw(src, [c - w, c + w, -2.0, 2.0]);
                assert!(f.off([0.0, up]) > 0.1 * w.min(1.0), "{src} {c} ± {w}: {}", f.off([0.0, up]));
            }
            // 本当の細い山は残す（幅 10⁻⁶）
            let f = draw("y=((1)/(1+10^(12)x^(2)))", [c - w, c + w, -2.0, 2.0]);
            assert!(w < c.abs() || f.off([0.0, 0.5]) < 1e-2, "{c} ± {w}");
        }
    }
}

/// 値の無い所を挟みながら細かく振れる曲線（縮小した √(sin x)）は、取る値の帯にする
#[test]
fn unresolved_waves_with_gaps_are_bands() {
    let f = draw("y= sqrt(sin x)", [-1e6, 1e6, -2.0, 2.0]);
    assert!(f.kind.contains('帯'), "{}", f.kind);
    for x in [-7.3e5, 1234.0, 5.1e5] {
        for y in [0.1, 0.5, 0.9] {
            let gap = f.lines.iter().filter(|[a, b]| a[1].min(b[1]) <= y && a[1].max(b[1]) >= y).map(|l| (l[0][0] - x).abs()).fold(f64::INFINITY, f64::min);
            assert!(gap < 5e3, "({x}, {y}): いちばん近い縦の線まで {gap}");
        }
    }
    // ふつうの大きさでは帯にしない
    assert!(!draw("y= sqrt(sin x)", [-20.0, 20.0, -2.0, 2.0]).kind.contains('帯'));
}

/// 値が決まる所の端そのものが解（端の内側では符号が変わらない）
#[test]
fn the_edge_itself_can_be_the_solution() {
    // x ≥ 0 では −√y = y、つまり y = 0。x < 0 では −2x = √y + y
    follows("abs(x)- sqrt(y)=x+y", &|s, v| [s * v[1], 0.0]);
    follows("abs(x)- sqrt(y)=x+y", &|s, v| { let y = s * s * v[3]; [-0.5 * (y.sqrt() + y), y] });
    follows("sqrt(x)+x^(2)=0", &|s, v| [0.0, v[2] + s * (v[3] - v[2])]);
    follows("y^(2)+ sqrt(y-1)=1", &|s, v| [v[0] + s * (v[1] - v[0]), 1.0]);
    // 円の縁: 1 − x² − y² = 0
    follows("sqrt(1-x^(2)-y^(2))(x^(2)+3)=0", &|s, _| { let t = std::f64::consts::TAU * (s + 0.01); [t.cos(), t.sin()] });
    for v in views() {
        // 端で 0 にならない
        for src in ["abs(x)+ sqrt(y)=-0.01", "sqrt(x)+x^(2)+0.01=0", "y^(2)+ sqrt(y-1)=0.9"] {
            assert!(draw(src, v).lines.is_empty(), "{src} {v:?}");
        }
        // x < 0 の側の y = 0 には線が無い
        let f = draw("abs(x)- sqrt(y)=x+y", v);
        assert!(f.off([0.5 * v[0], 0.0]) > 0.05, "{v:?}");
    }
}
