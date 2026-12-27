//! 接する・細かい・あふれる図形（担当 st1）: 線や面が消えない・本当は無い線を出さない・見えない所は言う。答えは手計算。
//!
//! 直したのは `core/src/injective.rs`（両辺の単調な関数を外す）・`saturated.rs`（飽和した所を桁を増やして確かめる）・`touching.rs`（接する線・体積の無い領域）・
//! `crease_regions.rs`（絶対値・max の面積・体積のある解）・`unresolved.rs`（格子・画素より細かい線）・`specks.rs`（見えない大きさの部分の知らせ）。

#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape, P3};
use std::f64::consts::PI;

const EMPTY: &str = "集合が空です。どの点でも成り立ちません";

fn flat(row: &str) -> Shape {
    Sets::new().shape(row)
}

fn solid(row: &str) -> Shape {
    Sets::new().solid().shape(row)
}

#[track_caller]
fn close(got: f64, want: f64, rate: f64, what: &str) {
    assert!((got - want).abs() <= rate * want.abs().max(1.0), "{what}: {got}、正しくは {want}");
}

/// 描いた線・点の座標の全部で f = 0（許しは `tol`）
#[track_caller]
fn all_on(s: &Sets, row: &str, tol: f64, f: impl Fn(P3) -> f64) {
    let mut m = s.mesh(row);
    let mut v = m.positions();
    v.extend(m.take_extra());
    let pts: Vec<P3> = v.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect();
    assert!(!pts.is_empty(), "{row}: 何も無い");
    let worst = pts.iter().map(|p| f(*p).abs()).fold(0.0, f64::max);
    assert!(worst <= tol, "{row}: ずれ {worst}");
}

/// 1 点だけ
#[track_caller]
fn one_point(row: &str, at: P3) {
    let g = solid(row);
    assert!(g.points.len() == 1 && g.solid == 0.0 && g.triangles == 0, "{row}: {g:?}");
    assert!((0..3).all(|c| (g.points[0][c] - at[c]).abs() < 1e-3), "{row}: {:?}", g.points);
}

#[test]
fn spheres_and_planes_touch_at_one_point() {
    one_point("x^2+y^2+z^2=4, (x-3)^2+y^2+z^2=1", [2.0, 0.0, 0.0]);
    // 回した向き・内側から・違う縮尺
    one_point("x^2+y^2+z^2=4, (x-2)^2+(y-2)^2+(z-1)^2=1", [4.0 / 3.0, 4.0 / 3.0, 2.0 / 3.0]);
    one_point("x^2+y^2+z^2=4, x^2+(y-1)^2+z^2=1", [0.0, 2.0, 0.0]);
    one_point("x^2+y^2+z^2=9, (x-1)^2+(y-1)^2+(z-1/2)^2=9/4", [2.0, 2.0, 1.0]);
    one_point("z=x^2+y^2, z=2x+2y-2", [1.0, 1.0, 2.0]);
    // 少し離すと空、近づけると小さい円（半径 √(4 − c²)、c = (d² + 3)/(2d)、d = 2.99）
    let apart = solid("x^2+y^2+z^2=4, (x-3.01)^2+y^2+z^2=1");
    assert!(apart.is_empty() && apart.kind.contains("表示範囲の中にはありません"), "{apart:?}");
    let d: f64 = 2.99;
    let c = (d * d + 3.0) / (2.0 * d);
    close(solid("x^2+y^2+z^2=4, (x-2.99)^2+y^2+z^2=1").solid, 2.0 * PI * (4.0 - c * c).sqrt(), 5e-3, "小さい円");
}

/// 接する線は 1 本だけ（同じ所に重なった線は長さに出る）
#[test]
fn surfaces_touch_along_lines() {
    let r2 = 2f64.sqrt();
    for (row, len) in [
        ("x^2+y^2=1, z=x^2+y^2", 2.0 * PI),
        ("z=y^2, z=0", 10.0),
        ("z=(x-y)^2, z=0", 10.0 * r2),
        ("z=(x^2+y^2-4)^2, z=0", 4.0 * PI),
        ("x^2+z^2=1, z=1", 10.0),
        ("x^2+y^2+z^2=4, x^2+y^2=4", 4.0 * PI),
        ("(sqrt(x^2+y^2)-2)^2+z^2=1, z=1", 4.0 * PI),
        ("z=1+y^4, z=1", 10.0),
        // 交わる線（z = 1 の円）と接する線（z = 0 の円）の両方
        ("x^2+y^2+z^2=4, (x^2+y^2-4)(z-1)=0", 4.0 * PI + 2.0 * PI * 3f64.sqrt()),
    ] {
        close(solid(row).solid, len, 0.015, row);
    }
    let s = Sets::new().solid();
    all_on(&s, "x^2+y^2+z^2=4, x^2+y^2=4", 1e-3, |p| (p[0].hypot(p[1]) - 2.0).abs() + p[2].abs());
    // 離れた面は空、食い込んだ面は 2 本
    assert!(solid("z=y^2+0.001, z=0").is_empty());
    all_on(&s, "z=y^2-0.001, z=0", 1e-3, |p| p[1].abs() - 0.001f64.sqrt());
}

#[test]
fn saturation_makes_no_false_lines() {
    let diagonal = 10.0 * 2f64.sqrt();
    for row in [
        "e^(40x)=e^(40y)",
        "tanh(50x)=tanh(50y)",
        "e^(200x)=e^(200y)",
        "arctan(10^9x)=arctan(10^9y)",
        "1/(1+e^(-60x))=1/(1+e^(-60y))",
        "2-3tanh(40x)=2-3tanh(40y)",
        "sinh(100x)=sinh(100y)",
        "tanh(50x)-tanh(50y)=0",
    ] {
        close(flat(row).solid, diagonal, 1e-3, row);
        all_on(&Sets::new(), row, 1e-3, |p| p[0] - p[1]);
    }
    close(flat("tanh(50(x-1))+tanh(50y)=0").solid, 9.0 * 2f64.sqrt(), 1e-3, "x + y = 1");
    all_on(&Sets::new(), "tanh(50(x-1))+tanh(50y)=0", 1e-3, |p| p[0] + p[1] - 1.0);
    // 値の範囲の外: 空。範囲の中・端のすぐ内側は、線がある
    for row in ["tanh(9x)=1", "tanh(50x)=1", "tanh(9x)=-1", "arctan(x)=2", "e^(-50x^2)=0", "1/(1+e^(-60x))=1", "e^x+e^y=0", "x^2+y^2=-1"] {
        let g = flat(row);
        assert!(g.is_empty() && g.kind.contains(EMPTY), "{row}: {g:?}");
    }
    all_on(&Sets::new(), "tanh(9x)=0.999", 1e-3, |p| p[0] - 0.999f64.atanh() / 9.0);
    // スライダーの値でも
    let s = Sets::new().slider("a", 50.0);
    all_on(&s, "tanh(a x)=tanh(a y^2)", 1e-3, |p| p[0] - p[1] * p[1]);
}

#[test]
fn saturation_in_space_and_in_inequalities() {
    // 平面 x = y（箱は 1.25 % 広い）
    for row in ["e^(40x)=e^(40y)", "tanh(50x)=tanh(50y)"] {
        close(solid(row).area, 100.0 * 2f64.sqrt() * 1.0125 * 1.0125, 0.02, row);
        all_on(&Sets::new().solid(), row, 1e-3, |p| p[0] - p[1]);
    }
    let g = solid("tanh(9x)=1");
    assert!(g.is_empty() && g.kind.contains(EMPTY), "{g:?}");
    close(flat("tanh(50x)<tanh(50y)").area, 50.0, 0.01, "y > x の半分");
    close(flat("tanh(50x)>=tanh(50y)").area, 50.0, 0.01, "y ≤ x の半分");
    close(flat("tanh(50x)<1").area, 100.0, 0.01, "全体");
    assert!(flat("tanh(50x)>=1").area.abs() < 1e-9);
}

/// 両辺の関数を外せない形は、桁を増やして確かめる
#[test]
fn saturated_mixtures_are_checked() {
    let g = flat("tanh(50x)tanh(50y)=1");
    assert!(g.is_empty() && g.kind.contains("桁を増やして確かめ"), "{g:?}");
    all_on(&Sets::new(), "tanh(20x)+tanh(20y)^3=tanh(20y)+tanh(20x)^3", 0.02, |p| {
        // T = tanh(20x)・S = tanh(20y) の T − T³ = S − S³: x = y と、T² + TS + S² = 1（第 1・第 3 象限の、軸に貼り付く線）
        if p[0].abs().max(p[1].abs()) > 0.3 { (p[0] - p[1]).abs().min(p[0].abs()).min(p[1].abs()) } else { 0.0 }
    });
    close(flat("tanh(20x)+tanh(20y)^3=tanh(20y)+tanh(20x)^3").solid, 14.142 + 4.0 * 5.0 - 0.4, 0.01, "対角線と、軸に貼り付く線 2 本");
}

/// 画素より細かい線は帯にして、そう言う。格子より細かいだけの線は 1 本ずつ
#[test]
fn fine_waves_are_not_other_curves() {
    for row in ["sin(200(x^2+y^2))=0", "sin(1000x)=0", "cos(500x)cos(500y)=0", "sin(3000x+1000y)=1/2", "sin(1000x)=0, y>0"] {
        let k = flat(row).kind;
        assert!(k.contains("細かすぎて"), "{row}: {k}");
    }
    let g = flat("sin(150x)=0");
    assert!(!g.kind.contains("細かすぎて") && g.points.is_empty(), "{:?}", g.points);
    assert!(flat("sin(50x)sin(50y)=1/2").points.is_empty());
    close(g.solid, 4770.0, 0.01, "477 本の縦線");
    all_on(&Sets::new(), "sin(150x)=0", 2e-3, |p| {
        let t = p[0] * 150.0 / PI;
        (t - t.round()) * PI / 150.0
    });
    for row in ["sin(300x)=2", "sin(3x)sin(3y)=0.1", "x^2+y^2=1", "tan(x)=y^2"] {
        let k = flat(row).kind;
        assert!(!k.contains("細か"), "{row}: {k}");
    }
    // 陽関数の曲線（箱 ±5 の 1 画素は 0.011。sin(300x) は半周期 0.0105、sin(900x) は 0.0035）
    for (row, fine) in [("sin(900x)=y", true), ("y=sin(1200x)", true), ("x=cos(900y)", true), ("y=sin(50x)", false), ("y=x^2", false), ("y=tan(x)", false)] {
        let k = flat(row).kind;
        assert_eq!(k.contains("細かすぎて") || k.contains("塗った帯"), fine, "{row}: {k}");
    }
    let k = Sets::new().half(12.0).shape("sin(300x)=y").kind;
    assert!(k.contains("細かすぎて") || k.contains("塗った帯"), "{k}");
    let k = solid("sin(200(x^2+y^2+z^2))=0").kind;
    assert!(k.contains("正しい形ではありません"), "{k}");
    let k = solid("sin(x)+sin(y)+sin(z)=0").kind;
    assert!(!k.contains("細か"), "{k}");
}

/// 含む縁は実線・含まない縁は破線・等号だけの点と線
#[test]
fn edges_of_unions() {
    let disk = "⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    let open = "⦃(x,y)∣x^(2)+y^(2)<1⦄";
    for (row, line, dashed, marks) in [
        (format!("{disk} ∪ ⦃(x,y)∣x>1⦄"), 2.0 * PI, 10.0, 1),
        (format!("{open} ∪ ⦃(x,y)∣x>=1⦄"), 10.0, 2.0 * PI, 1),
        (format!("{open} ∪ ⦃(x,y)∣x>1⦄"), 0.0, 10.0 + 2.0 * PI, 0),
        (format!("{open}∪⦃(1,0)⦄"), 0.0, 2.0 * PI, 1),
        (format!("{open} ∪ ⦃(x,y)∣x^(2)+y^(2)=1⦄"), 2.0 * PI, 0.0, 0),
        (format!("{disk} ∪ ⦃(x,y)∣x=2⦄"), 2.0 * PI + 10.0, 0.0, 0),
        (format!("{disk} ∖ ⦃(x,y)∣x^(2)+y^(2)=1⦄"), 0.0, 2.0 * PI, 0),
        ("⦃(x,y)∣x<0⦄ ∪ ⦃(x,y)∣x=0⦄ ∪ ⦃(x,y)∣x>0⦄".to_string(), 0.0, 0.0, 0),
    ] {
        let g = flat(&row);
        close(g.solid, line, 2e-3, &format!("{row} の実線"));
        close(g.dashed, dashed, 2e-3, &format!("{row} の破線"));
        assert_eq!(g.marks.len(), marks, "{row}: {:?}", g.marks);
    }
}

#[test]
fn set_equalities_at_the_edge() {
    let s = Sets::new();
    let verdict = |row: &str, want: &str| {
        let k = s.read(row).unwrap_or_else(|e| e);
        assert!(k.contains(want), "{row}: {k}");
        k
    };
    let yes = "成り立つ（真）";
    let no = "成り立たない（偽）";
    let k = verdict("⦃(x,y)∣x^(2)+y^(2)<=1⦄=⦃(x,y)∣x^(2)+y^(2)<1⦄", no);
    assert!(k.contains("(−1, 0)"), "反例は縁の点: {k}");
    verdict("⦃(x,y,z)∣z>=0⦄∩⦃(x,y,z)∣z<=0⦄=⦃(x,y,z)∣z=0⦄", yes);
    verdict("⦃(x,y,z)∣z>0⦄∩⦃(x,y,z)∣z<=0⦄=⦃(x,y,z)∣z=0⦄", no);
    verdict("⦃(x,y)∣x+y>=0⦄∩⦃(x,y)∣x+y<=0⦄=⦃(x,y)∣y=-x⦄", yes);
    verdict("⦃(x,y,z)∣x^(2)+y^(2)<=0⦄=⦃(x,y,z)∣x=0∧y=0⦄", yes);
    verdict("⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄∩⦃(x,y,z)∣z>=1⦄=⦃(0,0,1)⦄", yes);
    verdict("⦃(x,y)∣x^(2)+y^(2)<=1⦄∩⦃(x,y)∣x>=1⦄=∅", no);
    verdict("⦃(x,y)∣(x-0.123)^(2)+(y-0.456)^(2)<=0⦄=∅", no);
    verdict("⦃(x,y)∣x^(2)+y^(2)<1⦄=⦃(x,y)∣x^(2)+y^(2)<1.0001⦄", no);
    verdict("⦃(x,y)∣x^(2)+y^(2)>=1⦄=⦃(x,y)∣x^(2)+y^(2)>1⦄∪⦃(x,y)∣x^(2)+y^(2)=1⦄", yes);
    verdict("⦃(x,y)∣x<y⦄∪⦃(x,y)∣x>y⦄=ℝ^(2)", no);
}

/// 絶対値・max・min の、面積のある解と線の解
#[test]
fn flat_parts_in_the_plane() {
    for (row, area, line) in [
        // |x| ≥ 1, |y| ≤ |x| と、|x| < 1 の y = ±1
        ("max(abs(x),abs(y))=max(abs(x),1)", 48.0, 4.0),
        ("max(abs(y),abs(x))=max(1,abs(x))", 48.0, 4.0),
        ("max(abs(x),abs(y))=max(abs(x),2)", 42.0, 8.0),
        ("min(x,y)=min(x,1)", 42.0, 4.0),
        ("max(x,y)=max(x,-y)", 25.0, 5.0),
        ("max(x,y)=max(y,2)", 25.5, 7.0),
        ("abs(x)+abs(y)=abs(x+y)", 50.0, 0.0),
        ("abs(x-y)=x-y", 50.0, 0.0),
        ("abs(abs(x)-1)=1-abs(x)", 20.0, 0.0),
    ] {
        let g = flat(row);
        assert!(g.kind.contains("面積のある解"), "{row}: {}", g.kind);
        close(g.area, area, 5e-3, &format!("{row} の面積"));
        close(g.solid, line, 5e-3, &format!("{row} の線"));
    }
    // 線だけの解に、塗りは付かない
    for row in ["max(abs(x),abs(y))=1", "abs(x)=abs(y)", "abs(x)+abs(y)=1"] {
        assert_eq!(flat(row).triangles, 0, "{row}");
    }
}

#[test]
fn flat_parts_in_space() {
    // 縁: x = ±1（|y| ≤ 1）2 枚・y = ±x（|x| ≥ 1）4 枚・残りの面 y = ±1（|x| ≤ 1）2 枚。z は −5 〜 5
    let g = solid("max(abs(x),abs(y))=max(abs(x),1)");
    assert!(g.kind.contains("体積のある解"), "{}", g.kind);
    close(g.area, 80.0 + 160.0 * 2f64.sqrt(), 0.03, "縁と残りの面");
    for (row, area) in [("abs(x)=x", 100.0), ("max(x^2+y^2+z^2,4)=4", 16.0 * PI)] {
        let g = solid(row);
        assert!(g.kind.contains("体積のある解"), "{row}: {}", g.kind);
        close(g.area, area, 0.03, row);
    }
    let g = solid("max(abs(x),abs(y))=1");
    assert!(!g.kind.contains("体積"), "{}", g.kind);
}

/// 体積の無い領域: 線・面・点
#[test]
fn regions_without_volume() {
    let r2 = 2f64.sqrt();
    for (row, len) in [
        ("x^2+y^2<=0, -1<=z<=1", 2.0),
        ("(x-1)^2+(y+2)^2<=0", 10.0),
        ("x^2+y^2-2x+1<=0", 10.0),
        ("(x-y)^2+(z-1/3)^2<=0", 10.0 * r2),
        ("(x^2+y^2-4)^2+z^2<=0", 4.0 * PI),
        ("sqrt(x^2+y^2)<=0", 10.0),
        ("0>=x^2+y^2, x+z<=1", 6.0),
        ("x^2+y^2<=1, x>=1", 10.0),
        ("⦃(x,y,z)∣x^(2)+y^(2)<=0, 0<=z<=3⦄", 3.0),
    ] {
        let g = solid(row);
        assert_eq!(g.triangles, 0, "{row}");
        close(g.solid, len, 0.01, row);
    }
    one_point("x^2+y^2+z^2<=0", [0.0; 3]);
    let ball = solid("x^2+y^2+z^2<=4, (x-3)^2+y^2+z^2<=1");
    assert_eq!((ball.points.len(), ball.triangles), (1, 0), "{ball:?}");
    // 平面・円板
    close(solid("(x-1)^2<=0").area, 100.0, 0.03, "平面 x = 1");
    close(solid("x^2<=0, y^2+z^2<=1").area, PI, 0.01, "円板");
    // 等号の無い・届かない領域は空
    for row in ["x^2+y^2<0", "(x-1)^2<0", "x^2+y^2+0.0001<=0", "x^2+y^2+z^2<=4, (x-3.01)^2+y^2+z^2<=1"] {
        let g = solid(row);
        assert!(g.is_empty(), "{row}: {g:?}");
    }
}

/// 大きい図形と一緒の、見えないほど小さい部分: 描いた上で、あることと場所を言う
#[test]
fn small_parts_are_announced() {
    for (row, words) in [
        ("((x-1)^2+y^2-10^(-6))(x^2+y^2-4)=0", vec!["(1, 0) のまわり", "幅 約 0.002"]),
        ("((x-1.0123)^2+(y-0.4567)^2-10^(-8))(x^2+y^2-4)=0", vec!["(1.0123, 0.4567) のまわり", "幅 約 0.0002"]),
        ("((x-1.0123)^2+(y-0.4567)^2-10^(-6))(y-x^2)=0", vec!["(1.0123, 0.4567) のまわり"]),
        ("((x+2)^2+(y-1)^2-10^(-7))((x-1)^2+(y+3)^2-10^(-6))(y-x)=0", vec!["(−2, 1) のまわり", "(1, −3) のまわり"]),
    ] {
        let k = flat(row).kind;
        assert!(k.contains("とても小さい閉じた曲線") && words.iter().all(|w| k.contains(w)), "{row}: {k}");
    }
    let k = solid("((x-1)^2+y^2+z^2-10^(-6))(x^2+y^2+z^2-4)=0").kind;
    assert!(k.contains("とても小さい閉じた面") && k.contains("(1, 0, 0) のまわり"), "{k}");
    // 無いものは言わない・見える大きさのものも言わない
    for row in ["((x-1.0123)^2+(y-0.4567)^2+10^(-8))(x^2+y^2-4)=0", "((x-1)^2+y^2-0.01)(x^2+y^2-4)=0", "x^2+y^2=4", "sin(x)=sin(y)"] {
        let k = flat(row).kind;
        assert!(!k.contains("小さい"), "{row}: {k}");
    }
}
