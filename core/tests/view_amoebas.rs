//! 複素数の等式の、対数の絶対値の平面・偏角の平面での像（core/src/views/amoebas.rs）。
//! 答えは手計算（$z+w=1$ なら $\lvert e^u-e^v\rvert\le1\le e^u+e^v$ など）。計算の芯のテストは core/fieldnum/src/amoeba/tests.rs

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene, P3};
use std::f64::consts::PI;
use view::{points, Sheet};

const DECLARED: &str = "(z,w)∈ℂ^(2)";
const LOGS: &str = "( ln abs(z), ln abs(w))";
const ARGS: &str = "( arg z, arg w)";

/// 塗った三角形を、n × n の画素の真ん中で調べる
fn painted(s: &Scene, view: [f64; 4], n: usize) -> Vec<bool> {
    let mut out = vec![false; n * n];
    let [x0, x1, y0, y1] = view;
    let (dx, dy) = ((x1 - x0) / n as f64, (y1 - y0) / n as f64);
    for t in s.fills.iter().flat_map(|l| l.points.chunks_exact(9).map(|c| c.to_vec()).collect::<Vec<_>>()) {
        let p = [[t[0], t[1]], [t[3], t[4]], [t[6], t[7]]];
        let range = |k: usize, at: f64, step: f64| {
            let (lo, hi) = (p.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min), p.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max));
            let clamp = |v: f64| v.clamp(0.0, n as f64) as usize;
            clamp(((lo - at) / step - 0.5).ceil())..clamp(((hi - at) / step - 0.5).floor() + 1.0)
        };
        let side = |a: [f64; 2], b: [f64; 2], q: [f64; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        for j in range(1, y0, dy) {
            for i in range(0, x0, dx) {
                let q = [x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy];
                let s = [side(p[0], p[1], q), side(p[1], p[2], q), side(p[2], p[0], q)];
                if s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0) {
                    out[j * n + i] = true;
                }
            }
        }
    }
    out
}

/// 間違えた画素の数（正しい条件 `inside` と比べる）
fn wrong_pixels(s: &Scene, view: [f64; 4], n: usize, inside: &dyn Fn(f64, f64) -> bool) -> usize {
    let got = painted(s, view, n);
    let [x0, x1, y0, y1] = view;
    (0..n * n).filter(|k| got[*k] != inside(x0 + ((k % n) as f64 + 0.5) * (x1 - x0) / n as f64, y0 + ((k / n) as f64 + 0.5) * (y1 - y0) / n as f64)).count()
}

/// $z+w=1$ の対数の像
fn line_inside(u: f64, v: f64) -> bool {
    let (a, b) = (u.exp(), v.exp());
    (a - b).abs() <= 1.0 && 1.0 <= a + b
}

/// $z+w=1$ の偏角の像（縁を除く）
fn line_angles(t: f64, p: f64) -> bool {
    (0.0..PI).contains(&t) && t - PI < p && p < 0.0 || (-PI..0.0).contains(&t) && 0.0 < p && p < t + PI
}

fn seen(mut s: Sheet, half: f64) -> Sheet {
    s.view = [-half, half, -half, half, -half, half];
    s
}

fn last(rows: &[&str]) -> Scene {
    seen(Sheet::new(rows), 5.0).scene(rows.len() - 1)
}

/// 注の中の、`head` を含む 1 行
fn note(s: &Scene, head: &str) -> String {
    let all: Vec<&String> = s.notes.iter().filter(|n| n.contains(head)).collect();
    assert_eq!(all.len(), 1, "「{head}」の注: {:?}", s.notes);
    all[0].clone()
}

/// 縁の誤差: 500 × 500 の画素の真ん中で、間違いは縁に触れる画素のうちのごく一部（全体の 0.02 % 以下）
#[test]
fn edges_are_finer_than_a_pixel() {
    let s = last(&[DECLARED, "z+w=1", LOGS]);
    let bad = wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 500, &line_inside);
    assert!(bad <= 50, "間違えた画素 {bad} / 250000");
    // 拡大しても、画素に対する誤差は同じ
    let near = seen(Sheet::new(&[DECLARED, "z+w=1", LOGS]), 0.05);
    let bad = wrong_pixels(&near.scene(2), [-0.05, 0.05, -0.05, 0.05], 500, &line_inside);
    assert_eq!(bad, 0);
    let s = last(&[DECLARED, "z+w=1", ARGS]);
    let bad = wrong_pixels(&s, [-3.5, 3.5, -3.5, 3.5], 500, &line_angles);
    assert!(bad <= 50, "偏角: 間違えた画素 {bad} / 250000");
}

/// ほかの等式も、式の答えと合う: $1+z+w+3zw=0$ は $w=-(1+z)/(1+3z)$。円 $\lvert z\rvert=r$ の像の大きさは $z=\pm r$ が両端
#[test]
fn moebius_image_matches() {
    let s = last(&["f(z,w)=1+z+w+3zw", "{amoeba} (f)"]);
    let inside = |u: f64, v: f64| {
        let r = u.exp();
        let f = |z: f64| ((1.0 + z) / (1.0 + 3.0 * z)).abs().ln();
        let (a, b) = (f(r), f(-r));
        a.min(b) <= v && v <= a.max(b)
    };
    let bad = wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 500, &inside);
    assert!(bad <= 60, "{bad}");
    assert!(note(&s, "有限の穴").contains("ありません"));
}

/// 定義の式のままの行・集合・命令・名前を変えた行が、同じ図になる
#[test]
fn definitions_draw_the_same_picture() {
    let want = last(&[DECLARED, "z+w=1", LOGS]);
    let same = |rows: &[&str]| {
        let got = last(rows);
        assert_eq!(got.fills[0].points, want.fills[0].points, "{rows:?}");
        assert_eq!(got.notes[1..], want.notes[1..], "{rows:?}");
    };
    same(&[DECLARED, "f(z,w)=z+w-1", "f(z,w)=0", LOGS]);
    same(&[DECLARED, "P=z+w-1", "P=0", LOGS]);
    same(&[DECLARED, "( ln abs(z), ln abs(w)),z+w=1"]);
    same(&[DECLARED, "@under z+w=1", LOGS]);
    same(&["z∈ℂ", "w∈ℂ", "z+w=1", LOGS]);
    same(&[DECLARED, "⦃( ln abs(z), ln abs(w))∣z+w=1⦄"]);
    same(&["⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1⦄"]);
    same(&["A= ⦃( ln abs(z), ln abs(w))∣(z,w)∈(ℂ∖⦃0⦄)^(2),z+w=1⦄"]);
    same(&["V= ⦃(z,w)∈ℂ^(2)∣z+w=1⦄", "⦃( ln abs(z), ln abs(w))∣(z,w)∈V⦄"]);
    same(&["V= ⦃(z,w)∈ℂ^(2)∣z+w=1⦄", "{amoeba} (V)"]);
    // 画面の変換が、条件を ∧ と括弧でつないだ形
    same(&["V= ⦃(z,w)∣((z,w)∈ℂ^(2))∧(z+w=1)⦄", "⦃( ln abs(z), ln abs(w))∣(z,w)∈V⦄"]);
    same(&["⦃( ln abs(z), ln abs(w))∣z∈ℂ^(∗),w∈ℂ^(×),z+w=1⦄"]);
    same(&["⦃( ln abs(z), ln abs(w))∣z,w∈ℂ, z+w=1⦄"]);
    same(&["f(z,w)=z+w-1", "⦃( ln abs(z), ln abs(w))∣f(z,w)=0, (z,w)∈ℂ^(2), z≠0, w≠0⦄"]);
    same(&[DECLARED, "z+w=1", "( {Log} abs(z), {Log} abs(w))"]);
    same(&["f(z,w)=z+w-1", "{amoeba} (f)"]);
    same(&["{amoeba} (z+w=1)"]);
    same(&["{amoeba} (z+w-1)"]);
    same(&[DECLARED, "z+w=1", "zw≠0", LOGS]);
    // 文字の名前だけが違う
    let got = last(&["(p,q)∈ℂ^(2)", "p+q=1", "( ln abs(p), ln abs(q))"]);
    assert_eq!(got.fills[0].points, want.fills[0].points);
    let got = last(&["g(x,y)=x+y-1", "{amoeba} (g)"]);
    assert_eq!(got.fills[0].points, want.fills[0].points);

    let want = last(&[DECLARED, "z+w=1", ARGS]);
    for rows in [&["f(z,w)=z+w-1", "{coamoeba} (f)"][..], &["⦃( {Arg} z, {Arg} w)∣(z,w)∈ℂ^(2),z+w=1⦄"], &[DECLARED, "( arg(z), arg(w)),1=z+w"]] {
        assert_eq!(last(rows).fills[0].points, want.fills[0].points, "{rows:?}");
    }
}

/// 点の上の解の数: 正しい数と、縁・外
#[test]
fn solutions_over_a_point() {
    let ln2 = 2f64.ln();
    let base = seen(Sheet::new(&[DECLARED, "z+w=1", LOGS]), 5.0);
    for (at, want) in [([0.0, 0.0], "2 個（たがいに共役）"), ([0.3, 0.5], "2 個（たがいに共役）"), ([-ln2, -ln2], "1 個（縁の上"), ([ln2, 0.0], "1 個（縁の上"), ([2.0, 0.0], "0 個（像の外）"), ([-3.0, -3.0], "0 個（像の外）")] {
        let s = base.clone().set("ampx", at[0]).set("ampy", at[1]).scene(2);
        let n = note(&s, "の上の解: ");
        assert!(n.contains(want), "{at:?}: {n}");
        assert_eq!(s.handles.len(), 1);
    }
    // |z| = |w| = 1 なら z = e^{±iπ/3}
    assert!(note(&base.scene(2), "の上の解: ").contains("0.5 + 0.866i"));
    // 値を書いた行
    let s = last(&[DECLARED, "z+w=1", "( ln abs(z), ln abs(w))=(0,0)"]);
    assert!(note(&s, "の上の解: ").contains("2 個"));
    let s = last(&[DECLARED, "( ln abs(z), ln abs(w))=(2,0),z+w=1"]);
    assert!(note(&s, "の上の解: ").contains("0 個"));
    // 偏角: 1 つの向きの組の上の z + w = 1 の解は 1 つ（z と w が平行でないとき）
    let s = last(&[DECLARED, "z+w=1", "( arg z, arg w)=(1,-1)"]);
    let n = note(&s, "の上の解: ");
    // z = r e^{i}, w = r e^{-i}、2r cos 1 = 1
    assert!(n.contains("1 個") && n.contains("0.5 + 0.7787i"), "{n}");
    let s = last(&[DECLARED, "z+w=1", "( arg z, arg w)=(1,1)"]);
    assert!(note(&s, "の上の解: ").contains("0 個"));
    let s = last(&[DECLARED, "z+w=1", "( arg z, arg w)=(0,0)"]);
    assert!(note(&s, "の上の解: ").contains("限りなく多く"));
}

/// 像を集合として使う: 正しい主張と間違った主張の対・縁の上は決めない
#[test]
fn membership() {
    let kind = |rows: &[&str]| Sheet::new(rows).kind(rows.len() - 1);
    let a = "A= ⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1⦄";
    let b = "B={coamoeba} (z+w-1)";
    for (rows, want) in [
        (&[a, "(0,0)∈A"][..], "真"),
        (&[a, "(2,0)∈A"], "偽"),
        (&[a, "(2,0)∉A"], "真"),
        (&[a, "(0,0)∉A"], "偽"),
        (&[a, "( ln 2, ln 2.9)∈A"], "真"),
        (&[a, "( ln 2, ln 3.1)∈A"], "偽"),
        (&["(0,0)∈{amoeba} (z+w=3)"], "偽"),
        (&["(1,1)∈{amoeba} (z+w=3)"], "真"),
        (&["(0,0)∈⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1,abs(z)>=2⦄"], "偽"),
        (&[b, "(1,-1)∈B"], "真"),
        (&[b, "(1,1)∈B"], "偽"),
        // 主値の範囲の外
        (&[b, "(1,-1+2pi)∈B"], "偽"),
        // 直線になる像の上の点は、丸めで決められない
        (&[a, "( ln 2, ln 3)∈A"], "決められません"),
        (&["(1,2)∈{amoeba} (w=z^(2))"], "決められません"),
        (&["(1,3)∈{amoeba} (w=z^(2))"], "偽"),
    ] {
        let k = kind(rows);
        assert!(k.contains(want), "{rows:?}: {k}");
    }
    let s = Sheet::new(&[a, "(s,0)∈A"]);
    assert!(s.clone().param("s", 0.5).kind(1).contains("真") && s.param("s", 0.8).kind(1).contains("偽"));
}

/// 使った行の名前を知らせる（その行を直したら、この行も計算し直す）
#[test]
fn rows_tell_what_they_use() {
    let used = |rows: &[&str]| Sheet::new(rows).read(rows.len() - 1).unwrap().used;
    let a = "A= ⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1⦄";
    assert!(used(&[a, "(2,0)∈A"]).contains(&"A".to_string()));
    assert!(used(&["V= ⦃(z,w)∈ℂ^(2)∣z+w=1⦄", "{amoeba} (V)"]).contains(&"V".to_string()));
    assert!(used(&["f(z,w)=z+w-1", "{amoeba} (f)"]).contains(&"f".to_string()));
    assert!(used(&["f(z,w)=1+z+w", "p=(1,2)", "{termpolygon} (f,p)"]).contains(&"p".to_string()));
    let own = Sheet::new(&[a]).read(0).unwrap();
    assert!(own.def.as_deref() == Some("A") && own.kind.contains("A の定義") && own.kind.contains("対数の像"), "{:?} {}", own.def, own.kind);
    assert!(!used(&[a, "{amoeba} (z+w-1)"]).contains(&"A".to_string()));
}

/// 図に出ない解（z = 0・w = 0）
#[test]
fn solutions_on_the_axes_are_told() {
    let n = |rows: &[&str]| note(&last(rows), "= 0 の解");
    let t = n(&[DECLARED, "z+w=1", LOGS]);
    assert!(t.contains("(0, 1)") && t.contains("(1, 0)") && t.contains("図に出ません"), "{t}");
    let t = n(&["{amoeba} (1+z+w+3zw)"]);
    assert!(t.contains("(0, −1)") && t.contains("(−1, 0)"), "{t}");
    let t = n(&["{amoeba} (z^(2)+w^(2)+4zw+1)"]);
    assert!(t.contains("(0, i)") && t.contains("(0, −i)") && t.contains("(i, 0)"), "{t}");
    let t = n(&["{amoeba} (zw=1)"]);
    assert!(t.contains("ありません"), "{t}");
    let t = n(&["{amoeba} (z^(2)=w^(3))"]);
    assert!(t.contains("(0, 0)"), "{t}");
    let t = n(&["{amoeba} (z(z+w-1))"]);
    assert!(t.contains("z = 0 の全体"), "{t}");
}

/// 有限の穴: ある・無い
#[test]
fn holes() {
    let n = |src: &str| note(&last(&[src]), "有限の穴");
    assert!(n("{amoeba} (z^(2)+w^(2)+4zw+1)").contains("ありません"));
    // z + 1/z + w + 1/w = c: 実数の c では |c| > 4 で穴が開く
    let open = n("{amoeba} (z+((1)/(z))+w+((1)/(w))=5)");
    assert!(open.contains("1 個見つかりました"), "{open}");
    let shut = n("{amoeba} (z+((1)/(z))+w+((1)/(w))=3)");
    assert!(shut.contains("見つかりません"), "{shut}");
    assert!(n("{amoeba} (1+z^(3)+w^(3)+6zw)").contains("1 個見つかりました"));
    assert!(n("{amoeba} (1+z^(3)+w^(3)-3zw)").contains("見つかりません"));
    // 穴の中（原点）に解が無く、塗りも無い
    let s = last(&["{amoeba} (z+((1)/(z))+w+((1)/(w))=5)"]);
    assert!(note(&s, "の上の解: ").contains("0 個"));
    assert!(!painted(&s, [-0.1, 0.1, -0.1, 0.1], 4).iter().any(|p| *p));
    assert!(painted(&last(&["{amoeba} (z+((1)/(z))+w+((1)/(w))=3)"]), [-0.1, 0.1, -0.1, 0.1], 4).iter().all(|p| *p));
}

/// 曲線になる像・縦と横の線・退化した等式
#[test]
fn thin_images() {
    // w = 2z²: 直線 v = ln 2 + 2u
    let s = last(&["{amoeba} (w=2z^(2))"]);
    assert!(s.fills.is_empty());
    let p: Vec<P3> = s.lines.iter().flat_map(points).filter(|p| p[0].is_finite() && p[1].abs() < 5.0).collect();
    assert!(p.len() > 2 && p.iter().all(|p| (p[1] - 2f64.ln() - 2.0 * p[0]).abs() < 1e-6));
    // (z − 2)(w − 3) = 0: 縦の線と横の線
    let s = last(&["{amoeba} ((z-2)(w-3))"]);
    let p: Vec<P3> = s.lines.iter().flat_map(points).filter(|p| p[0].is_finite()).collect();
    assert!(p.iter().any(|p| (p[0] - 2f64.ln()).abs() < 1e-9) && p.iter().any(|p| (p[1] - 3f64.ln()).abs() < 1e-9));
    assert!(p.iter().all(|p| (p[0] - 2f64.ln()).abs() < 1e-6 || (p[1] - 3f64.ln()).abs() < 1e-6));
    // z = 2 だけ
    let s = last(&[DECLARED, "z=2", LOGS]);
    assert!(s.fills.is_empty() && s.lines.iter().flat_map(points).filter(|p| p[0].is_finite()).all(|p| (p[0] - 2f64.ln()).abs() < 1e-9));
    // 解が無い: zw = 0 は図に出る点が無い
    let s = last(&["{amoeba} (zw=0)"]);
    assert!(s.fills.is_empty() && s.lines.is_empty());
    assert!(note(&s, "の上の解: ").contains("0 個"));
}

/// 偏角の正方形の端の線は、つながっている端どうしで同じ所に、途切れずに出る
#[test]
fn seam_lines_are_whole() {
    // 1 + z + w + bzw（b < 1）の像は、4 つの辺の全部に触れる
    let s = last(&["{coamoeba} (1+z+w+((2)/(5))zw)"]);
    let on = |axis: usize, at: f64| {
        let mut len = 0.0;
        for l in s.lines.iter().filter(|l| l.role == Role::Main) {
            let p = points(l);
            len += p.windows(2).filter(|w| w.iter().all(|q| (q[axis] - at).abs() < 1e-6)).map(|w| (w[1][1 - axis] - w[0][1 - axis]).abs()).sum::<f64>();
        }
        len
    };
    // 辺の長さ 2π の全部が、像の縁
    for (axis, at) in [(0, -PI), (0, PI), (1, -PI), (1, PI)] {
        assert!((on(axis, at) - 2.0 * PI).abs() < 0.05, "{axis} {at}: {}", on(axis, at));
    }
}

/// 成分の書き方: 10 を底にした対数・入れ替え・積の対数
#[test]
fn other_components() {
    let s = last(&[DECLARED, "z+w=1", "( log abs(z), log abs(w))"]);
    let ten = 10f64.ln();
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &|u, v| line_inside(u * ten, v * ten)) <= 40);
    let s = last(&[DECLARED, "z+w=1", "( @logbase(2) abs(z), @logbase(2) abs(w))"]);
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &|u, v| line_inside(u * 2f64.ln(), v * 2f64.ln())) <= 40);
    let s = last(&[DECLARED, "1+z+w+3zw=0", "( ln abs(w), ln abs(z))"]);
    let t = last(&[DECLARED, "1+w+z+3zw=0", LOGS]);
    let (a, b) = (painted(&s, [-5.0, 5.0, -5.0, 5.0], 200), painted(&t, [-5.0, 5.0, -5.0, 5.0], 200));
    assert!((0..40000).filter(|k| a[*k] != b[(k % 200) * 200 + k / 200]).count() <= 40);
    let s = last(&[DECLARED, "z+w=1", "( ln abs(z w), ln abs(w))"]);
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &|x, y| line_inside(x - y, y)) <= 40);
}

/// 範囲の条件で切る
#[test]
fn bounds_cut_the_image() {
    let want = |u: f64, v: f64| line_inside(u, v) && u <= 2f64.ln();
    let s = last(&["⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1,abs(z)<=2⦄"]);
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &want) <= 40);
    let s = last(&[DECLARED, "z+w=1", "@within(z)abs(z)<=2", LOGS]);
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &want) <= 40);
    let s = last(&["⦃( ln abs(z), ln abs(w))∣(z,w)∈ℂ^(2),z+w=1,-1<= ln abs(w)<=0⦄"]);
    assert!(wrong_pixels(&s, [-5.0, 5.0, -5.0, 5.0], 400, &|u, v| line_inside(u, v) && (-1.0..=0.0).contains(&v)) <= 40);
}

/// スライダーの係数: 値が効き、使ったスライダーに数え、説明の行の数は変わらない
#[test]
fn sliders() {
    let at = |a: f64| seen(Sheet::new(&["{amoeba} (z+((1)/(z))+w+((1)/(w))=a)"]).param("a", a), 5.0);
    assert!(at(5.0).read(0).unwrap().used_params.contains(&"a".to_string()));
    let mut counts: Vec<(usize, bool)> = [-6.0, -1.0, 0.0, 0.5, 3.0, 4.0, 5.0].iter().map(|a| { let s = at(*a).scene(0); (s.notes.len(), note(&s, "有限の穴").contains("1 個見つかり")) }).collect();
    assert_eq!(counts.iter().map(|c| c.1).collect::<Vec<_>>(), [true, false, false, false, false, false, true]);
    counts.dedup_by_key(|c| c.0);
    assert_eq!(counts.len(), 1);
    // 係数が 0 になって形が変わっても、行の数は同じ
    let n = |a: f64| seen(Sheet::new(&["{amoeba} (z+a w=1)"]).param("a", a), 5.0).scene(0).notes.len();
    assert_eq!(n(0.0), n(1.0));
    let n = |a: f64| seen(Sheet::new(&["{dominant} (1+z+w+a zw)"]).param("a", a), 5.0).scene(0).notes.len();
    assert_eq!(n(0.0), n(3.0));
    let n = |a: f64| seen(Sheet::new(&["{termpolygon} (1+z+w,(a,1))"]).param("a", a), 5.0).scene(0).notes.len();
    assert_eq!(n(-2.0), n(3.0));
}

/// 折れ線の端
fn creases(s: &Scene) -> Vec<[f64; 4]> {
    let mut v: Vec<[f64; 4]> = s
        .lines
        .iter()
        .filter(|l| l.role == Role::Result)
        .flat_map(|l| points(l).chunks_exact(3).map(|c| { let (a, b) = (c[0], c[1]); if (a[0], a[1]) <= (b[0], b[1]) { [a[0], a[1], b[0], b[1]] } else { [b[0], b[1], a[0], a[1]] } }).collect::<Vec<_>>())
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

/// 項の大きさの対数の max を直接書いた行が、同じ折れ線になる
#[test]
fn max_row_has_the_same_creases() {
    let same = |a: &[&str], b: &[&str]| {
        let (a, b) = (creases(&last(a)), creases(&last(b)));
        assert_eq!(a.len(), b.len(), "{a:?} {b:?}");
        assert!(a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-9), "{a:?} {b:?}");
        a.len()
    };
    // 原点から左・下・右上へ 3 本
    assert_eq!(same(&["{dominant} (z+w-1)"], &["{dominant} ( max (0,x,y))"]), 3);
    let c = creases(&last(&["{dominant} (z+w=1)"]));
    assert!(c.iter().all(|c| c[0].hypot(c[1]) < 1e-9 || c[2].hypot(c[3]) < 1e-9));
    // 1+z+w+3zw: 辺は 5 本（3zw と 1 が並ぶ斜めの線分）
    assert_eq!(same(&["f(z,w)=1+z+w+3zw", "{dominant} (f)"], &["{dominant} ( max (0,x,y, ln 3+x+y))"]), 5);
    assert_eq!(same(&["{dominant} (z^(2)+w^(2)+4zw+1)"], &["{dominant} ( max (2x,2y, ln 4+x+y,0))"]), 5);
    // max だけの行にも、値の図の上に同じ折れ線が重なる
    for row in [" max (0,x,y, ln 3+x+y)", "z= max (0,x,y, ln 3+x+y)"] {
        let over = seen(Sheet::new(&[row]), 5.0).over(0);
        let (a, b) = (creases(&over), creases(&last(&["{dominant} (1+z+w+3zw)"])));
        assert!(a.len() == 5 && a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-9), "{a:?} {b:?}");
    }
    for row in [" max (0,x)", " max (0,xy,y)", " max (1,2)", "y= max (0,x)"] {
        assert!(seen(Sheet::new(&[row]), 5.0).read(0).unwrap().over.is_none(), "{row}");
    }
    // 違う係数なら、違う線
    let (a, b) = (creases(&last(&["{dominant} (1+z+w+3zw)"])), creases(&last(&["{dominant} ( max (0,x,y, ln 5+x+y))"])));
    assert!(a.iter().flatten().zip(b.iter().flatten()).any(|(x, y)| (x - y).abs() > 1e-3));
    let s = last(&["{dominant} (1+z+w+3zw)"]);
    assert_eq!(s.fills.len(), 4);
    assert!(s.notes.iter().any(|n| n.contains("像そのものではありません")));
    // 1 + z/10 + z²: 真ん中の項は、どこでも最大にならない
    let s = last(&["{dominant} (1+w+((z)/(10))+z^(2))"]);
    assert!(note(&s, "最大にならない項").contains("0.1z"), "{:?}", s.notes);
    assert!(note(&last(&["{dominant} (1+w+10z+z^(2))"]), "最大に").contains("どの項も"));
}

/// 項の多角形: 矢印は部分和、隙間は f(z₀, w₀)
#[test]
fn term_polygon_is_the_partial_sums() {
    let tips = |s: &Scene| s.arrows.iter().filter(|a| a.role == Role::Main).map(|a| [a.from[0], a.from[1], a.to[0], a.to[1]]).collect::<Vec<_>>();
    // 1 + z + w + 3zw、z = 1+i、w = −1: 1, 1+i, −1, −3−3i → 和 −2−2i
    let s = last(&["f(z,w)=1+z+w+3zw", "{termpolygon} (f,(1+i,-1))"]);
    let close = |a: Vec<[f64; 4]>, b: &[[f64; 4]]| assert!(a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-12), "{a:?}");
    close(tips(&s), &[[0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 2.0, 1.0], [2.0, 1.0, 1.0, 1.0], [1.0, 1.0, -2.0, -2.0]]);
    let gap = s.arrows.iter().find(|a| a.role == Role::Result).unwrap();
    assert_eq!((gap.from, gap.to), ([0.0; 3], [-2.0, -2.0, 0.0]));
    assert!(note(&s, "隙間").contains("−2 − 2i"), "{:?}", s.notes);
    // 点を別の行で決めた形・値を並べた足し算も同じ
    close(tips(&last(&["f(z,w)=1+z+w+3zw", "p=(1+i,-1)", "{termpolygon} (f,p)"])), &tips(&s));
    close(tips(&last(&["f(z,w)=1+z+w+3zw", "{termpolygon} (f(1+i,-1))"])), &tips(&s));
    close(tips(&last(&["{termpolygon} (1+(1+i)-1+3(1+i)(-1))"])), &tips(&s));
    // 解の上では閉じる
    let s = last(&["{termpolygon} (z+w-1,(2,-1))"]);
    assert!(s.arrows.iter().all(|a| a.role == Role::Main) && s.notes.iter().any(|n| n.contains("閉じました")));
}

/// 自分の例: 点 (u, v) が像に入るか（正しい主張と間違った主張の対）。解の数は、別に手で解いた値
#[test]
fn own_examples() {
    let ln = f64::ln;
    // (等式, 中の点, 外の点)
    let cases: [(&str, [f64; 2], [f64; 2]); 16] = [
        ("z+w=3", [ln(2.0), ln(2.0)], [0.0, 0.0]),
        ("z-w=i", [0.0, 0.0], [2.0, 0.0]),
        ("2z+w=1", [0.0, ln(2.0)], [0.0, ln(4.0)]),
        ("zw=4", [ln(2.0), ln(2.0)], [ln(2.0), ln(3.0)]),
        // z² = 1 − w: |w| ≤ 1 + |z|²
        ("z^(2)+w=1", [0.0, ln(1.9)], [0.0, ln(2.1)]),
        // w = 1/(z − 1)
        ("w=((1)/(z-1))", [0.0, ln(0.51)], [0.0, ln(0.49)]),
        // 円 z² + w² = 1 は、|z|² と |w|² で z + w = 1 と同じ
        ("z^(2)+w^(2)=1", [0.0, 0.0], [ln(3.0), 0.0]),
        // w² = z³ は直線 2v = 3u
        ("w^(2)=z^(3)", [ln(4.0), ln(8.0)], [ln(4.0), ln(7.0)]),
        // w² = z(z−1)(z+1): |z| = 2 なら |w|² は 2·3 から 2·5
        ("w^(2)=z(z-1)(z+1)", [ln(2.0), 0.5 * ln(6.1)], [ln(2.0), 0.5 * ln(5.9)]),
        ("w^(2)=z^(3)-z", [ln(2.0), 0.5 * ln(9.9)], [ln(2.0), 0.5 * ln(10.1)]),
        ("(1+z)(1+w)=1", [0.0, ln(0.51)], [0.0, ln(0.49)]),
        ("z^(3)+w=0", [1.0, 3.0], [1.0, 2.9]),
        ("w=z+((1)/(z))", [0.0, ln(1.9)], [0.0, ln(2.1)]),
        ("i z+w=1+i", [0.0, ln(1.4142135623730951 + 0.99)], [0.0, ln(1.4142135623730951 + 1.01)]),
        ("w^(3)=1+z", [0.0, ln(2.0) / 3.0 - 0.01], [0.0, ln(2.0) / 3.0 + 0.01]),
        ("z^(5)w-w=1", [0.0, -ln(1.99)], [0.0, -ln(2.01)]),
    ];
    for (eq, yes, no) in cases {
        for (at, inside) in [(yes, true), (no, false)] {
            let s = seen(Sheet::new(&[DECLARED, eq, LOGS]), 5.0).set("ampx", at[0]).set("ampy", at[1]).scene(2);
            let n = note(&s, "の上の解: ");
            assert_eq!(!n.contains(": 0 個"), inside, "{eq} {at:?}: {n}");
        }
    }
}

/// 分母を払って混ざる点・線は、解に数えない: $\frac{(z-1)(w-2)}{z-1}=0$ は $w=2$ だけ
#[test]
fn cleared_denominators_add_nothing() {
    let s = last(&["{amoeba} ((((z-1)(w-2))/(z-1)))"]);
    let p: Vec<P3> = s.lines.iter().flat_map(points).filter(|p| p[0].is_finite()).collect();
    assert!(!p.is_empty() && p.iter().all(|p| (p[1] - 2f64.ln()).abs() < 1e-6), "{p:?}");
}

/// 決められないもの・像の図でない行は、理由を書いて断る
#[test]
fn refusals() {
    let err = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    assert!(err(&["{amoeba} (e^(z)+w=1)"]).contains("多項式"));
    assert!(err(&[DECLARED, "( ln abs(z), ln abs(w)), abs(z)+w=1"]).contains("多項式"));
    assert!(err(&["{amoeba} ((((z-1)(w-2))/((z-1)(w+5))))"]).contains("同じ因数"));
    assert!(err(&["{amoeba} (z+w+b)"]).contains("b"));
    assert!(err(&["{amoeba} (0)"]).contains("文字"));
    assert!(err(&["{amoeba} (z+w-z-w)"]).contains("いつも成り立つ"));
    assert!(err(&[DECLARED, "z+w=1", "zw=2", LOGS]).contains("2 つ"));
    assert!(err(&["f(z)=z^(2)", "{amoeba} (f)"]).contains("変数は 1 個"));
    assert!(err(&[DECLARED, "( arg z, arg w),z+w=1,abs(z)<=1"]).contains("偏角の像には"));
    assert!(err(&["{dominant} (((1)/(1+z+w)))"]).contains("分母"));
    assert!(err(&["{termpolygon} (1+z+w,(b,1))"]).contains("決ま"));
}

/// 今までの行の読みは変えない: 媒介変数の曲線・実数の組・利用者が決めた同じ名前の関数
#[test]
fn other_rows_are_left_alone() {
    let kind = |rows: &[&str]| Sheet::new(rows).kind(rows.len() - 1);
    for rows in [&["( ln t, ln(1+t))"][..], &["( ln abs(t), arg t)"], &["( ln 2, ln 3)"], &["{amoeba}(x)=x^(2)", "{amoeba}(3)"], &["f(z,w)=1+z+w", "f(1,2)"], &["( ln x, ln y)"]] {
        let k = kind(rows);
        assert!(!k.contains("の像"), "{rows:?}: {k}");
    }
}
