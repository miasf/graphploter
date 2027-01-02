//! 注目する点の印（極値・切片・零点）・段の中身が座標にもよる重ねた領域・極のある面の投影・複素数の色が、式と合っているか
//! （点検の道具 `examples/figure_check/marks.rs` で見つけた形）。答えは手計算。正しい形と、少し変えて結果の違う形を対にする

use graph_core::{definitions, last_poi, mesh, plot, MeshResult};

const MAX: u8 = 0;
const MIN: u8 = 1;
const ZERO: u8 = 3;
const YINT: u8 = 4;
const XINT: u8 = 6;
const XMAX: u8 = 7;
const XMIN: u8 = 8;
const YMAX: u8 = 9;
const YMIN: u8 = 10;
const PI: f64 = std::f64::consts::PI;

/// 2D 表示で描く。`stack` は範囲で重ねる文字 a の範囲、`uv` は媒介変数 u・v の範囲、`mode` は複素数の色分け
fn draw(src: &str, half: f64, stack: Option<[f64; 2]>, uv: [f64; 4], mode: u32, flags: u32) -> MeshResult {
    mesh::set_fixed_timing(true);
    definitions(src);
    let view = [-half, half, -half, half, -half, half];
    let (name, range) = stack.map_or(("", vec![]), |r| ("a", r.to_vec()));
    let m = plot(
        src, &view, 150, 80, "u,v", &uv, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], name, &range, 24, &[0.0; 10], &[0.0; 5], 0.0, mode, false, true, 1, false, flags,
    );
    m.ok().unwrap_or_else(|| panic!("{src} が描けない"))
}

/// 注目する点（種類, x, y）
fn marks(src: &str, half: f64) -> Vec<(u8, f64, f64)> {
    draw(src, half, None, [0.0, 1.0, 0.0, 1.0], 0, 16);
    last_poi().chunks_exact(6).map(|p| (p[3] as u8, p[0], p[1])).collect()
}

/// `kinds` の種類の印が、`want` の全部にあり、ほかに無い
fn only(src: &str, half: f64, kinds: &[u8], want: &[(u8, f64, f64)]) {
    let got: Vec<_> = marks(src, half).into_iter().filter(|m| kinds.contains(&m.0)).collect();
    for w in want {
        assert!(got.iter().any(|g| g.0 == w.0 && (g.1 - w.1).abs() < 1e-7 * half && (g.2 - w.2).abs() < 1e-7 * half), "{src}: {w:?} の印が無い: {got:?}");
    }
    assert_eq!(got.len(), want.len(), "{src}: 余分な印がある: {got:?}、正しくは {want:?}");
}

/// 微分の無い尖った極値にも印が付く。跳びの端・抜けた点・平らな所には付かない
#[test]
fn corners_are_extrema_and_jumps_are_not() {
    let both = &[MAX, MIN];
    only("y=abs(x-1)-2", 5.0, both, &[(MIN, 1.0, -2.0)]);
    only("y=1-abs(x-0.3)", 5.0, both, &[(MAX, 0.3, 1.0)]);
    only("y=abs(x^(2)-4)", 5.0, both, &[(MIN, -2.0, 0.0), (MIN, 2.0, 0.0), (MAX, 0.0, 4.0)]);
    only("y=max(x,1-x)", 5.0, both, &[(MIN, 0.5, 0.5)]);
    only("y=abs(abs(x)-1)", 5.0, both, &[(MIN, -1.0, 0.0), (MIN, 1.0, 0.0), (MAX, 0.0, 1.0)]);
    only("y=@cases(x+1, x<=1; 4-2x)", 5.0, both, &[(MAX, 1.0, 2.0)]);
    let r = 17f64.sqrt();
    only("y=min(x^(2),4-x)", 5.0, both, &[(MIN, 0.0, 0.0), (MAX, (r - 1.0) / 2.0, (9.0 - r) / 2.0)]);
    only("y=arcsin(sin(x))", 4.0, both, &[(MAX, PI / 2.0, PI / 2.0), (MIN, -PI / 2.0, -PI / 2.0)]);
    // 折れても、山でも谷でもない
    only("y=x+abs(x)/2", 5.0, both, &[]);
    only("y=max(abs(x),1)", 5.0, both, &[]);
    // 跳びの端（0 の左の値は −1）・抜けた点（sin x/x の 0）・のこぎり波の上限
    only("y=x^(2)+floor(x)", 0.9, both, &[]);
    only("y=x-floor(x)", 5.0, both, &[]);
    only("y=sign(x)", 5.0, both, &[]);
    only("y=((sin(x))/(x))", 4.0, both, &[]);
    // なめらかな極値は 1 つずつのまま
    only("y=x^(3)-3x", 5.0, both, &[(MAX, -1.0, 2.0), (MIN, 1.0, -2.0)]);
    only("y=x^(3)", 5.0, both, &[]);
}

/// 表示範囲の幅の 1/10000 しか離れていない 2 つの零点も、両方に印が付く
#[test]
fn close_zeros_are_both_marked() {
    only("y=1000(x-1)(x-1.001)", 5.0, &[ZERO], &[(ZERO, 1.0, 0.0), (ZERO, 1.001, 0.0)]);
    only("y=x^(2)-0.000001", 5.0, &[ZERO], &[(ZERO, -0.001, 0.0), (ZERO, 0.001, 0.0)]);
    only("y=abs(x-0.5)-0.0005", 5.0, &[ZERO], &[(ZERO, 0.4995, 0.0), (ZERO, 0.5005, 0.0)]);
    only("y=x^(2)+0.000001", 5.0, &[ZERO], &[]);
    only("y=x^(2)", 5.0, &[ZERO], &[(ZERO, 0.0, 0.0)]);
}

/// 双曲線の頂点が格子の点にちょうど乗っても、切片と端の印が付く
#[test]
fn hyperbola_vertices_are_marked() {
    let kinds = &[XINT, YINT, XMAX, XMIN, YMAX, YMIN];
    only("x^(2)-y^(2)=1", 5.0, kinds, &[(XINT, 1.0, 0.0), (XINT, -1.0, 0.0), (XMIN, 1.0, 0.0), (XMAX, -1.0, 0.0)]);
    only("y^(2)-x^(2)=1", 5.0, kinds, &[(YINT, 0.0, 1.0), (YINT, 0.0, -1.0), (YMIN, 0.0, 1.0), (YMAX, 0.0, -1.0)]);
    only("((x^(2))/(4))-y^(2)=1", 5.0, kinds, &[(XINT, 2.0, 0.0), (XINT, -2.0, 0.0), (XMIN, 2.0, 0.0), (XMAX, -2.0, 0.0)]);
    only("x^(2)-y^(2)=2", 5.0, &[XINT, YINT], &[(XINT, 2f64.sqrt(), 0.0), (XINT, -(2f64.sqrt()), 0.0)]);
    only("x y=1", 5.0, kinds, &[]);
}

/// x = f(y) の行でも、x 軸の上の点が x 切片、y 軸の上の点が y 切片
#[test]
fn sideways_graphs_name_their_intercepts() {
    only("x=y^(2)-1", 5.0, &[XINT, YINT], &[(XINT, -1.0, 0.0), (YINT, 0.0, 1.0), (YINT, 0.0, -1.0)]);
    only("x=abs(y)-2", 5.0, &[XINT, YINT, MIN], &[(XINT, -2.0, 0.0), (MIN, -2.0, 0.0), (YINT, 0.0, 2.0), (YINT, 0.0, -2.0)]);
    only("y=x^(2)-1", 5.0, &[XINT, YINT], &[(YINT, 0.0, -1.0)]);
}

// ───────── 塗り ─────────

struct Fill(Vec<[[f64; 2]; 3]>);

impl Fill {
    fn of(m: &MeshResult) -> Fill {
        let p = m.positions();
        let at = |k: u32| [f64::from(p[3 * k as usize]), f64::from(p[3 * k as usize + 1])];
        Fill(m.indices().chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect())
    }
    fn has(&self, x: f64, y: f64) -> bool {
        let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
        self.0.iter().any(|[a, b, c]| {
            let (u, v, w) = (side(*a, *b), side(*b, *c), side(*c, *a));
            (u + v + w).abs() > 1e-14 && ((u >= 0.0 && v >= 0.0 && w >= 0.0) || (u <= 0.0 && v <= 0.0 && w <= 0.0))
        })
    }
}

/// 段の値だけが残る式は、塗りでなく、段ごとの線になる。線は、その段になる a がある所だけ
#[test]
fn steps_of_the_coordinates_are_lines() {
    // y = ⌊a/(1+x²)⌋, 0 ≤ a ≤ 3.5: 高さ k の線は 3.5/(1+x²) ≥ k、つまり |x| ≤ √(3.5/k − 1)
    let m = draw("y=floor(a/(1+x^2))", 5.0, Some([0.0, 3.5]), [0.0, 1.0, 0.0, 1.0], 0, 0);
    assert!(m.indices().is_empty(), "塗りになっている");
    let pts: Vec<[f64; 2]> = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
    for (k, reach) in [(0.0, 5.0), (1.0, 2.5f64.sqrt()), (2.0, 0.75f64.sqrt()), (3.0, (0.5f64 / 3.0).sqrt())] {
        let row: Vec<f64> = pts.iter().filter(|p| (p[1] - k).abs() < 1e-6).map(|p| p[0].abs()).collect();
        let far = row.iter().fold(0.0, |a: f64, b| a.max(*b));
        assert!((far - reach).abs() < 0.02, "高さ {k} の線の端 {far}、正しくは {reach}");
    }
    assert!(pts.iter().all(|p| (p[1] - p[1].round()).abs() < 1e-6), "段の間に線がある");
}

/// a も残る式は、段ごとの塗り。跳びの間は塗らない
#[test]
fn steps_of_the_coordinates_leave_gaps() {
    // y = a x + ⌊a x⌋, 0 ≤ a ≤ 2 の x = 2: s = a x は 0〜4、y = s + ⌊s⌋ は [0,1) ∪ [2,3) ∪ [4,5) ∪ [6,7) ∪ {8}
    let fill = Fill::of(&draw("y=a x+floor(a x)", 9.0, Some([0.0, 2.0]), [0.0, 1.0, 0.0, 1.0], 0, 0));
    for (x, y, want) in [
        (2.0, 0.5, true), (2.0, 1.5, false), (2.0, 2.5, true), (2.0, 3.5, false), (2.0, 4.5, true), (2.0, 5.5, false), (2.0, 6.5, true), (2.0, 7.5, false),
        (1.0, 2.5, true), (1.0, 4.5, false), (-1.0, 0.5, false), (-1.0, -1.5, true), (-1.0, -0.5, false),
    ] {
        assert_eq!(fill.has(x, y), want, "y = ax + ⌊ax⌋ の ({x}, {y})");
    }
    // 段が無ければ、全部つながる
    let fill = Fill::of(&draw("y=2a x", 9.0, Some([0.0, 2.0]), [0.0, 1.0, 0.0, 1.0], 0, 0));
    for (x, y, want) in [(2.0, 1.5, true), (2.0, 3.5, true), (2.0, 7.5, true), (2.0, 8.5, false), (-1.0, 0.5, false)] {
        assert_eq!(fill.has(x, y), want, "y = 2ax の ({x}, {y})");
    }
}

/// 投影では、使わない縦の成分の極のとなりも塗る。縦の成分が広い所で値を持たないなら、そこは塗らない
#[test]
fn projections_ignore_poles_of_the_hidden_height() {
    // (uv, u − v, u/v) の影: −1 ≤ u, v ≤ 1。v = 0 のそばは x = uv が 0 のそば
    let full = Fill::of(&draw("(u v,u-v,u+v)", 3.0, None, [-1.0, 1.0, -1.0, 1.0], 0, 0));
    for src in ["(u v,u-v,u/v)", "(u v,u-v,1/v^2)", "(u v,u-v,ln(abs(v)))"] {
        let fill = Fill::of(&draw(src, 3.0, None, [-1.0, 1.0, -1.0, 1.0], 0, 0));
        for i in 0..60 {
            for j in 0..60 {
                let (x, y) = (-1.0 + (f64::from(i) + 0.37) / 30.0, -2.0 + (f64::from(j) + 0.41) / 15.0);
                assert_eq!(fill.has(x, y), full.has(x, y), "{src} の ({x}, {y})");
            }
        }
    }
    // √v は v ≥ 0 だけ: (u, v) がそのまま影になる形で見る
    let half = Fill::of(&draw("(u,v,sqrt(v))", 3.0, None, [-1.0, 1.0, -1.0, 1.0], 0, 0));
    assert!(half.has(0.3, 0.5) && !half.has(0.3, -0.5));
}

/// 複素数の色は、偏角の速く変わる所でも、頂点の間でほとんど変わらない（変わる所だけ細かくする）
#[test]
fn complex_colors_are_fine_where_the_angle_turns_fast() {
    let widest = |src: &str, half: f64| -> (f64, usize) {
        let m = draw(src, half, None, [0.0, 1.0, 0.0, 1.0], 4, 0);
        let c = m.complex_values();
        let mut worst = 0.0f64;
        for t in m.indices().chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (3 * a as usize, 3 * b as usize);
                worst = worst.max(f64::from(c[a] * c[b + 1] - c[a + 1] * c[b]).atan2(f64::from(c[a] * c[b] + c[a + 1] * c[b + 1])).abs());
            }
        }
        (worst, m.positions().len() / 3)
    };
    // e^{z²} の偏角は 2xy。1 辺 0.08 のままだと 1 マスで 1 rad を超える
    let (worst, _) = widest("z=e^((x+i y)^2)", 6.0);
    assert!(worst < 0.45, "頂点の間で偏角が {worst} 変わる");
    // ゆっくり変わる式は、今までの格子のまま
    let (worst, count) = widest("z=e^(x+i y)", 3.0);
    assert!(worst < 0.1 && count == 151 * 151, "{worst} {count}");
}
