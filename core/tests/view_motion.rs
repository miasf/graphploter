//! 複素の時間・経路の変形・随伴族の曲面・複素ベクトルの回転の図（`core/src/views/motion.rs`）。式は計算エンジンの文、答えは手計算

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Scene, Write};
use view::{points, Sheet};

fn layer<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    s.fills.iter().chain(&s.lines).chain(&s.points).find(|l| l.name.contains(name)).unwrap_or_else(|| panic!("{name} が無い: {:?}", s.lines.iter().chain(&s.points).map(|l| &l.name).collect::<Vec<_>>()))
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6 * (1.0 + b.abs()))
}

const SQUARE: &str = "@diff(t) w=w^(2), w(0)=1";
const ROOT: &str = "w'=((1)/(2w)), w(0)=1";

/// 経路の行が無いときの、上下 2 つの半円（行き先はつまめる）
#[test]
fn two_ways_round_a_pole() {
    let s = Sheet::new(&[SQUARE]).set("motion", true).scene(0);
    assert_eq!(s.problem, None);
    // 初めの行き先は、いちばん近い特異点 t = 1 の向こう側
    assert!(s.keep.contains(&("timex".into(), "2".into())), "{:?}", s.keep);
    let ends: Vec<_> = s.points.iter().filter(|l| l.name == "w の終わりの値").map(|l| points(l)[0]).collect();
    assert_eq!(ends.len(), 2);
    assert!(ends.iter().all(|p| near(p, &[-1.0, 0.0, 0.0])), "{ends:?}");
    assert!(near(&points(layer(&s, "特異点"))[0], &[1.0, 0.0, 0.0]));
    assert!(s.notes[0].ends_with("終わりの値は同じ"), "{:?}", s.notes);
    assert!(s.notes[1].contains("t = 1（1 位の極"), "{:?}", s.notes);
    assert_eq!(s.notes.len(), 3);
    assert!(matches!(&s.handles[0].write, [Write::Setting(a), Write::Setting(b), Write::None] if a == "timex" && b == "timey"));
    // √(1+t): −1 の向こう側では、経路によって ±i
    let s = Sheet::new(&[ROOT]).set("motion", true).scene(0);
    assert!(s.keep.contains(&("timex".into(), "-2".into())), "{:?}", s.keep);
    let mut ends: Vec<_> = s.points.iter().filter(|l| l.name == "w の終わりの値").map(|l| points(l)[0]).collect();
    ends.sort_by(|a, b| a[1].total_cmp(&b[1]));
    assert!(near(&ends[0], &[0.0, -1.0, 0.0]) && near(&ends[1], &[0.0, 1.0, 0.0]), "{ends:?}");
    assert!(s.notes[0].contains("経路によって終わりの値が違う") && s.notes[1].contains("符号が変わる"), "{:?}", s.notes);
    // 行き先を動かしても、説明の行の数は同じ。特異点をはさまなければ同じ値
    for (x, y) in [(0.5, 0.5), (-3.0, 0.1), (1.0, 0.0), (0.0, 0.0)] {
        let s = Sheet::new(&[ROOT]).set("motion", true).set("timex", x).set("timey", y).scene(0);
        assert_eq!(s.notes.len(), 3, "{x}, {y}: {:?}", s.notes);
    }
    let s = Sheet::new(&[ROOT]).set("motion", true).set("timex", 1.0).set("timey", 0.0).scene(0);
    assert!(s.notes[0].ends_with("終わりの値は同じ"), "{:?}", s.notes);
}

/// 経路の行があれば、その経路の全部
#[test]
fn own_paths() {
    let rows = [SQUARE, "C_1(s)=@cases(2s+i sin(pi s),0<=s<=1)", "C_2(s)=@cases(2s,0<=s<=1)"];
    let s = Sheet::new(&rows).set("motion", true).scene(0);
    assert!(near(&points(layer(&s, "w の終わりの値"))[0], &[-1.0, 0.0, 0.0]));
    assert!(s.notes[0].contains("特異点 t = 1 に当たる"), "{:?}", s.notes);
    assert!(s.handles.is_empty());
    // 途中の点も解の式 1/(1−t) の上
    let f = s.frames.as_ref().unwrap();
    assert!(f.texts[60].contains("t = 1+i、w = i"), "{}", f.texts[60]);
    // 閉じた経路
    let s = Sheet::new(&["w'=((1)/(2w)), w(0)=1", "C(s)=@cases(-1+e^(is),0<=s<=2pi)"]).set("motion", true).scene(0);
    assert!(s.notes[0].contains("値は戻らない") && s.notes[1].contains("経路が囲む") && s.notes[2].contains("一致"), "{:?}", s.notes);
    // t ∈ ℂ と断った行は、初めから
    let s = Sheet::new(&["w'=w^(2), w(0)=1, t∈ℂ"]).scene(0);
    assert!(s.kind.starts_with("複素の時間"), "{}", s.kind);
    let off = Sheet::new(&["w'=w^(2), w(0)=1, t∈ℂ"]).set("motion", false);
    assert!(off.kind(0).contains("微分方程式"), "{}", off.kind(0));
    // 未知関数が z（座標と同じ字）でも
    let s = Sheet::new(&["z'=iz(t), z(0)=1", "C(s)=@cases(s pi,0<=s<=1)"]).set("motion", true).scene(0);
    assert!(near(&points(layer(&s, "z の終わりの値"))[0], &[-1.0, 0.0, 0.0]), "{:?} {:?}", s.problem, s.notes);
    // 切ってあれば、今までの図
    assert!(!Sheet::new(&[SQUARE]).kind(0).contains("複素の時間"));
    // 正則でない右辺は、理由を言う
    let s = Sheet::new(&["w'=conj(w), w(0)=1"]).set("motion", true).scene(0);
    assert!(s.problem.is_some_and(|p| p.contains("微分できない関数")));
}

const FAMILY: &str = "{gamma}_(s)(t)=@cases((1-s)e^(it)+se^(-it),0<=t<=pi)";

fn deformed(s: f64, f: &str) -> Scene {
    Sheet::new(&[FAMILY, &format!("@intset({{gamma}}_(s); {{d_z}})({f})")]).param("s", s).set("motion", true).scene(1)
}

#[test]
fn a_path_over_a_pole() {
    let s = deformed(0.3, "1/z");
    assert_eq!(s.problem, None);
    assert!(s.notes[0].contains("積分は πi"), "{:?}", s.notes);
    // いちばん近い所は t = π/2 の (1−2s)i
    assert!(s.notes[0].contains("z = 0 まで 約 0.4"), "{:?}", s.notes);
    assert!(s.notes[1].contains("s = 0.5 で1 位の極 z = 0 を越える。値は −2πi だけ変わる"), "{:?}", s.notes);
    assert!(s.notes[2].contains("止まっています"), "{:?}", s.notes);
    // 値のグラフ: 虚部は π から −π へ
    let im = &s.graphs[0].series[1].ys;
    assert!(near(&[im[0], im[im.len() - 1]], &[std::f64::consts::PI, -std::f64::consts::PI]));
    assert!(im.iter().filter(|v| !v.is_nan()).all(|v| (v.abs() - std::f64::consts::PI).abs() < 1e-7), "{im:?}");
    // 長さ: s = 0 は半円 π、s = 1/2 は直径 2
    let long = &s.graphs[1].series[0].ys;
    assert!((long[0] - std::f64::consts::PI).abs() < 1e-4 && (long[24] - 2.0).abs() < 1e-4, "{long:?}");
    assert!(deformed(0.7, "1/z").notes[0].contains("積分は −πi"));
    // 極の真上では値なし。説明の行の数は同じ
    let s = deformed(0.5, "1/z");
    assert!(s.notes[0].contains("値なし"), "{:?}", s.notes);
    // 正則でない中身は、少しずつ: ∫ z̄ dz = π(1−2s)i
    let s = deformed(0.3, "conj(z)");
    assert!(s.notes[1].contains("少しずつ"), "{:?}", s.notes);
    let im = &s.graphs[0].series[1].ys;
    assert!(im.iter().enumerate().all(|(k, v)| (v - std::f64::consts::PI * (1.0 - 2.0 * k as f64 / 48.0)).abs() < 1e-6), "{im:?}");
    // 極が無ければ変わらない
    let s = deformed(0.3, "z^(2)");
    assert!(s.notes[1].contains("見つかっていません"), "{:?}", s.notes);
    for (x, f) in [(0.0, "1/z"), (0.5, "1/z"), (1.0, "1/z"), (0.3, "conj(z)"), (0.9, "e^z")] {
        assert_eq!(deformed(x, f).notes.len(), 3);
    }
}

/// 別の名前・別の動かし方・端の動く経路
#[test]
fn other_deformations() {
    let rows = ["C(t)=@cases(2e^(it)+q,0<=t<=2pi)", "@intset(C; {d_z})(((1)/(z-1)))"];
    let s = Sheet::new(&rows).param("q", 0.0).set("motion", true).scene(1);
    assert!(s.notes[0].contains("積分は 2πi"), "{:?}", s.notes);
    assert!(s.notes[2].contains("動きます"), "{:?}", s.notes);
    // スライダーの無い経路
    let s = Sheet::new(&["C(t)=@cases(e^(it),0<=t<=pi)", "@intset(C; {d_z})(1/z)"]).set("motion", true).scene(1);
    assert!(s.problem.is_some_and(|p| p.contains("スライダー")));
}

/// 面の上の長さは θ によらない。Φ′·Φ′ ≠ 0 なら変わる
#[test]
fn lengths_on_the_sister_surfaces() {
    let lengths = |s: &Scene| -> Vec<Vec<f64>> { s.graphs[0].series.iter().map(|x| x.ys.clone()).collect() };
    let catenoid = "S(u,v)=Re(e^(-i theta)(cosh(u+iv),-i sinh(u+iv),u+iv))";
    let enneper = "Re(e^(-i theta)(z/2-z^3/6,i(z/2+z^3/6),z^2/2))".replace('z', "(u+iv)");
    // 線は −3/4 ≤ u ≤ 3/4: カテノイドは ∫cosh u du、エネパーは ∫(1 + u²)/2 du
    for (row, u) in [(catenoid.to_string(), 2.0 * 0.75f64.sinh()), (enneper, 0.75 + 0.75f64.powi(3) / 3.0)] {
        for theta in [0.0, 0.7, 1.5] {
            let s = Sheet::new(&[&row]).solid().param("theta", theta).set("motion", true).over(0);
            assert_eq!(s.notes.len(), 3);
            let l = lengths(&s);
            assert!(l[0].iter().all(|v| (v - u).abs() < 1e-6), "{row}: {u} {:?}", l[0]);
            assert!(l[1].iter().all(|v| (v - l[1][0]).abs() < 1e-9));
            assert!(s.notes[1].contains("式のまま確かめた"), "{:?}", s.notes);
            assert!(s.notes[2].contains("平均曲率はどの θ でも 0"), "{:?}", s.notes);
        }
    }
    let other = "Re(e^(-i theta)(cosh(u+iv),-i sinh(u+iv),2(u+iv)))";
    let s = Sheet::new(&[other]).solid().param("theta", 0.7).set("motion", true).over(0);
    let l = lengths(&s);
    assert!((l[0][0] - l[0][24]).abs() > 0.05);
    assert!(s.notes[1].contains("変わります"), "{:?}", s.notes);
    // ζ ∈ ℂ と宣言して、Φ を別の行に書いた面でも同じ
    let rows = ["{zeta}∈ℂ", "{Phi}({zeta})=(cosh({zeta}),-i sinh({zeta}),{zeta})", "S({zeta})=Re(e^(-i theta){Phi}({zeta}))"];
    let s = Sheet::new(&rows).solid().param("theta", 0.7).set("motion", true).over(2);
    assert!(lengths(&s)[0].iter().all(|v| (v - 2.0 * 0.75f64.sinh()).abs() < 1e-6), "{:?}", lengths(&s)[0]);
    assert!(s.notes[0].contains("Re ζ の線") && s.notes[1].contains("式のまま確かめた"), "{:?}", s.notes);
    // 並べた面は、回しても動かない
    let side = |t: f64| points(layer(&Sheet::new(&[catenoid]).solid().param("theta", t).set("motion", true).over(0), "横に並べた"))[5];
    assert!(near(&side(0.0), &side(1.3)));
}

/// 楕円の上を回る矢印
#[test]
fn a_turning_vector() {
    let at = |v: &str, theta: f64| Sheet::new(&[&format!("{{vec_v}}=({v})"), "Re(e^(i theta) {vec_v})"]).solid().param("theta", theta).set("motion", true).scene(1);
    let s = at("1,i,0", 0.5);
    // Re e^{iθ}(1, i, 0) = (cos θ, −sin θ, 0)
    assert!(near(&s.arrows[2].to, &[0.5f64.cos(), -(0.5f64.sin()), 0.0]));
    assert!(near(&s.arrows[0].to, &[1.0, 0.0, 0.0]) && near(&s.arrows[1].to, &[0.0, 1.0, 0.0]));
    assert!(s.notes[2].contains("半径 1 の円"), "{:?}", s.notes);
    // 元の 2 本は止まったまま
    let t = at("1,i,0", 2.0);
    assert!(near(&s.arrows[0].to, &t.arrows[0].to) && near(&s.arrows[1].to, &t.arrows[1].to));
    // (2, i, 0): 半径 2 と 1。‖v‖² = 5、v·v = 3
    let s = at("2,i,0", 0.0);
    assert!(s.notes[2].contains("半径 2 と 1") && s.notes[1].contains("v·v = 3"), "{:?}", s.notes);
    // (1, 1, 0)(1+i): 平行
    assert!(at("1+i,1+i,0", 0.3).notes[2].contains("線分"));
    // 成分ごとに書いた式・決めていない文字（▶）
    let c = Sheet::new(&["(Re(e^(i theta)),Re(ie^(i theta)),0)"]).solid().param("theta", 0.5).set("motion", true).scene(0);
    assert!(near(&c.arrows[2].to, &[0.5f64.cos(), -(0.5f64.sin()), 0.0]));
    let f = Sheet::new(&["P(t)=@cases(Re(e^(it)(1,i,0)),0<=t<=2pi)"]).solid().set("motion", true).scene(0);
    assert_eq!(f.frames.map(|f| f.times.len()), Some(121));
}
