//! 縁の積分と中の積分を並べる図（`core/src/views/both_sides.rs`）と、ベクトル場で書いた積分定理の行の真偽・厳密値。答えは手計算
//!
//! 真偽は、短い書き方（$\nabla\times F$）・成分と偏微分のまま（$P\,dx+Q\,dy$・$\partial_xQ-\partial_yP$）・名前や形を変えた例の 3 通りで見る

#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::Sheet;

const DISC: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
const RING: &str = "D=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
const CORNER: &str = "D=⦃(x,y)∣x>=0,y>=0,x+y<=1⦄";
const BOWL: &str = "D=⦃(x,y)∣x^(2)<=y<=1⦄";
const TURN: &str = "F(x,y)=(-y,x)";
const RIM: &str = "@intset((x,y),(x,y)∈∂(D); {vec},{d_r})(F)";
const CURL: &str = "@intset((x,y),(x,y)∈D; {d_A})(@rot F)";
const PLATE: &str = "S=⦃(x,y,z)∣x^(2)+y^(2)<=1,z=0⦄";
const DOME: &str = "S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1,z>=0⦄";
const SPIN: &str = "F(x,y,z)=(-y,x,0)";
const EDGE: &str = "@intset((x,y),(x,y)∈∂(S); {vec},{d_r})(F)";
const FLUX: &str = "@intset((x,y),(x,y)∈S; {vec},{d_S})((@rot F))";
const BALL: &str = "V=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄";
const OUT: &str = "@intset((x,y,z),(x,y,z)∈∂(V); {vec},{d_S})(F)";
const DIV: &str = "@intset((x,y,z),(x,y,z)∈V; {d_V})(@div F)";

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

fn scene(rows: &[&str], flip: bool) -> Scene {
    let k = rows.len() - 1;
    let mut s = Sheet::new(rows).set("sides", true);
    if flip {
        s = s.set("sideflip", true);
    }
    s.view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    match s.read(k).unwrap_or_else(|e| panic!("{rows:?}: {e}")) {
        l if l.over.is_some() => l.over.unwrap(),
        _ => s.scene(k),
    }
}

/// 図の 2 つの値の文（縁・中）
fn told(s: &Scene) -> [String; 2] {
    let find = |w: &[&str]| s.notes.iter().find(|n| w.iter().any(|w| n.starts_with(w))).cloned().unwrap_or_else(|| panic!("{:?}", s.notes));
    [find(&["縁の積分", "表面の積分"]), find(&["中の積分", "面の上の積分", "立体の中の積分"])]
}

/// ∇×F で書いた行と、成分のまま書いた行・定理の形でない偽の行
#[test]
fn green_in_three_spellings() {
    let (p, q) = ("P(x,y)=-y", "Q(x,y)=x");
    let forms = "(@intset((x,y),(x,y)∈∂(D); {d_x})(P)+@intset((x,y),(x,y)∈∂(D); {d_y})(Q))";
    for d in [DISC, RING, CORNER, BOWL] {
        judged(true, &[d, TURN, &format!("{RIM}={CURL}")]);
        judged(true, &[d, TURN, &format!("{CURL}={RIM}")]);
        judged(true, &[d, p, q, &format!("{forms}=@intset((x,y),(x,y)∈D; {{d_A}})((@diff(x) Q-@diff(y) P))")]);
        judged(false, &[d, p, q, &format!("{forms}=@intset((x,y),(x,y)∈D; {{d_A}})((@diff(x) Q+@diff(y) P))")]);
        judged(false, &[d, TURN, &format!("{RIM}=-{CURL}")]);
    }
    // 数との等式: 円板 2π・円環 6π・三角形 1・放物線の椀 8/3
    for (d, right, wrong) in [(DISC, "2pi", "-2pi"), (RING, "6pi", "10pi"), (CORNER, "1", "2"), (BOWL, "8/3", "4/3")] {
        judged(true, &[d, TURN, &format!("{RIM}={right}")]);
        judged(false, &[d, TURN, &format!("{RIM}={wrong}")]);
    }
}

/// 名前・場・範囲を変える
#[test]
fn green_with_other_names() {
    let g = "G(x,y)=(-y^(2),x*y)";
    let (l, r) = ("@intset((x,y),(x,y)∈∂(K); {vec},{d_r})(G)", "@intset((x,y),(x,y)∈K; {d_A})(@rot G)");
    for k in ["K=⦃(x,y)∣x^(2)<=y<=1⦄", "K=⦃(x,y)∣0<=x<=2,0<=y<=x⦄", "K=⦃(x,y)∣x^(2)/4+y^(2)<=1⦄"] {
        judged(true, &[k, g, &format!("{l}={r}")]);
        judged(false, &[k, g, &format!("{l}={r}+1")]);
    }
    // ∮ = ∬ 3y dA。椀では 12/5
    let bowl = "K=⦃(x,y)∣x^(2)<=y<=1⦄";
    judged(true, &[bowl, g, &format!("{l}=@intset((x,y),(x,y)∈K; {{d_A}})(3y)")]);
    judged(false, &[bowl, g, &format!("{l}=@intset((x,y),(x,y)∈K; {{d_A}})(2y)")]);
    judged(true, &[bowl, g, &format!("{l}=12/5")]);
    // 場をその場に書く・向きの逆の縁
    judged(true, &[DISC, "@intset((x,y),(x,y)∈∂(D); {vec},{d_r})((-y,x))=2pi"]);
    judged(true, &[DISC, TURN, "@intset((x,y),(x,y)∈∂(D); {vec},{d_r},{rev})(F)=-2pi"]);
    judged(false, &[DISC, TURN, "@intset((x,y),(x,y)∈∂(D); {vec},{d_r},{rev})(F)=2pi"]);
}

/// 中に場の決まらない点があれば、定理は使えない: 角の場は縁で 2π、中の中身は 0
#[test]
fn a_hole_in_the_field_is_not_a_proof() {
    let f = "F(x,y)=(-y/(x^(2)+y^(2)),x/(x^(2)+y^(2)))";
    judged(true, &[DISC, f, &format!("{RIM}=2pi")]);
    judged(false, &[DISC, f, &format!("{RIM}=0")]);
    let k = kind(&[DISC, f, &format!("{RIM}={CURL}")]);
    assert!(!k.starts_with("成り立つ"), "{k}");
    // 穴のあいた円環なら、両辺とも 0
    judged(true, &[RING, f, &format!("{RIM}={CURL}")]);
}

/// 面の縁（ストークス）。向きは法線から右ねじ
#[test]
fn stokes_on_surfaces() {
    for s in [PLATE, DOME] {
        judged(true, &[s, SPIN, &format!("{EDGE}={FLUX}")]);
        judged(true, &[s, SPIN, &format!("{EDGE}=2pi")]);
        judged(false, &[s, SPIN, &format!("{EDGE}=-2pi")]);
        judged(false, &[s, SPIN, &format!("{EDGE}=-{FLUX}")]);
    }
    // ∇×(z, x, y) = (1, 1, 1): 円板では π
    let g = "F(x,y,z)=(z,x,y)";
    judged(true, &[PLATE, g, &format!("{EDGE}={FLUX}")]);
    judged(true, &[PLATE, g, &format!("{EDGE}=pi")]);
    judged(false, &[PLATE, g, &format!("{EDGE}=2pi")]);
}

/// 立体の表面（ガウス）
#[test]
fn gauss_on_solids() {
    let r = "F(x,y,z)=(x,y,z)";
    judged(true, &[BALL, r, &format!("{OUT}={DIV}")]);
    judged(true, &[BALL, r, &format!("{OUT}=4pi")]);
    judged(false, &[BALL, r, &format!("{OUT}=2pi")]);
    let (cube, g) = ("V=([0,1]×[0,1]×[0,1])", "F(x,y,z)=(x^(2),y,z)");
    judged(true, &[cube, g, &format!("{OUT}={DIV}")]);
    judged(true, &[cube, g, &format!("{OUT}=3")]);
    judged(false, &[cube, g, &format!("{OUT}=2")]);
}

/// 厳密値の道の値
#[test]
fn exact_values_of_rims() {
    for (rows, want) in [
        (vec![DISC, TURN], "2\\pi"),
        (vec![RING, TURN], "6\\pi"),
        (vec![CORNER, TURN], "1"),
        (vec![BOWL, "F(x,y)=(-y^(2),x*y)"], "\\frac{12}{5}"),
    ] {
        let defs = rows.join("\n");
        assert_eq!(graph_core::exact_eval(RIM, &defs, "", &[], "", 0.0).latex(), want, "{rows:?}");
    }
    assert_eq!(graph_core::exact_eval(EDGE, &[PLATE, SPIN].join("\n"), "", &[], "", 0.0).latex(), "2\\pi");
}

/// 値だけの行に、もう片方の値が並ぶ。向きを裏返すと、両方の符号が変わる
#[test]
fn both_values_are_shown() {
    let r = "F(x,y,z)=(x,y,z)";
    let parts = "(@intset((x,y),(x,y)∈∂(D); {d_x})(-y)+@intset((x,y),(x,y)∈∂(D); {d_y})(x))";
    for (rows, value) in [
        (vec![DISC, TURN, RIM], "2\\pi"),
        (vec![DISC, TURN, CURL], "2\\pi"),
        (vec![DISC, parts], "2\\pi"),
        (vec![RING, TURN, RIM], "6\\pi"),
        (vec![CORNER, TURN, RIM], "1"),
        (vec![PLATE, SPIN, EDGE], "2\\pi"),
        (vec![DOME, SPIN, FLUX], "2\\pi"),
        (vec![BALL, r, OUT], "4\\pi"),
        (vec![BALL, r, DIV], "4\\pi"),
    ] {
        for (flip, sign) in [(false, ""), (true, "-")] {
            for n in told(&scene(&rows, flip)) {
                assert!(n.contains(&format!("= ${sign}{value}$")), "{rows:?} {flip}: {n}");
            }
        }
    }
}

/// 等式の行の図は、行の真偽を変えず、左右の値を並べる。偽の等式でも、両方の値のまま
#[test]
fn equations_keep_their_verdict() {
    for (right, truth) in [(CURL.to_string(), true), (format!("2{CURL}"), false)] {
        let row = format!("{RIM}={right}");
        let rows = [RING, TURN, row.as_str()];
        for flip in [false, true] {
            let mut s = Sheet::new(&rows).set("sides", true);
            if flip {
                s = s.set("sideflip", true);
            }
            let k = s.kind(2);
            assert_eq!(k.starts_with("成り立つ（真）"), truth, "{k}");
            let [a, b] = told(&scene(&rows, flip));
            let sign = if flip { "-" } else { "" };
            assert!(a.contains(&format!("${sign}6\\pi$")) && b.contains(&format!("${sign}{}\\pi$", if truth { 6 } else { 12 })), "{a} {b}");
        }
    }
}

/// 縁の矢印: 外は反時計回り、内の縁は時計回り。裏返すと全部逆
#[test]
fn arrows_follow_the_orientation() {
    for (flip, sense) in [(false, 1.0), (true, -1.0)] {
        let s = scene(&[RING, TURN, RIM], flip);
        let (mut outer, mut inner) = (0, 0);
        for a in &s.arrows {
            let m = [0.5 * (a.from[0] + a.to[0]), 0.5 * (a.from[1] + a.to[1])];
            let turn = m[0] * (a.to[1] - a.from[1]) - m[1] * (a.to[0] - a.from[0]);
            let out = m[0].hypot(m[1]) > 1.5;
            if out { outer += 1 } else { inner += 1 }
            assert!(turn * sense * if out { 1.0 } else { -1.0 } > 0.0, "{flip} {a:?}");
        }
        assert!(outer >= 4 && inner >= 1, "{outer} {inner}");
    }
    // 球の法線は外へ、裏返すと中へ
    for (flip, sense) in [(false, 1.0), (true, -1.0)] {
        let s = scene(&[BALL, "F(x,y,z)=(x,y,z)", OUT], flip);
        assert!(!s.arrows.is_empty());
        for a in &s.arrows {
            let out: f64 = (0..3).map(|k| a.from[k].max(-9.0) * (a.to[k] - a.from[k])).sum();
            assert!(out * sense > 0.0, "{flip} {a:?}");
        }
    }
}

/// 塗りがあり、値の計算の範囲と合う（円環の塗りの面積 3π）
#[test]
fn the_region_is_filled() {
    let s = scene(&[RING, TURN, RIM], false);
    let p = &s.fills[0].points;
    let area: f64 = p.chunks_exact(9).map(|t| 0.5 * ((t[3] - t[0]) * (t[7] - t[1]) - (t[6] - t[0]) * (t[4] - t[1])).abs()).sum();
    assert!((area - 3.0 * std::f64::consts::PI).abs() < 0.1, "{area}");
    assert!(!scene(&[DOME, SPIN, EDGE], false).fills.is_empty() && !scene(&[BALL, "F(x,y,z)=(x,y,z)", OUT], false).fills.is_empty());
}

/// 使えない行には、わけを書く
#[test]
fn refusals() {
    for rows in [vec!["y=x^2"], vec![DISC, "@intset((x,y),(x,y)∈D; {d_A})(x)"], vec![DISC, TURN, "@intset((x,y),(x,y)∈D; {d_A})(@rot F+1)"]] {
        let s = scene(&rows, false);
        assert!(s.notes.len() == 1 && s.notes[0].contains("描けません"), "{rows:?}: {:?}", s.notes);
    }
}

/// 数値の面積分のごく小さいずれ（下半球の上の 0 が 6·10⁻⁹）で、偽と言わない
#[test]
fn small_errors_are_not_a_refutation() {
    let s = "S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=4,z<=0⦄";
    let f = "F(x,y,z)=(y*z,x*z,2x*y)";
    judged(true, &[s, f, &format!("{EDGE}={FLUX}")]);
    judged(true, &[s, f, &format!("{FLUX}=0")]);
    judged(false, &[s, f, &format!("{FLUX}=1/1000")]);
    judged(true, &[s, SPIN, &format!("{EDGE}=-8pi")]);
    judged(false, &[s, SPIN, &format!("{EDGE}=8pi")]);
}

/// 名前の立体（条件が 2 つ以上）の上の積分: 円柱・三角錐・放物面の椀
#[test]
fn gauss_on_named_solids() {
    let g = "F(x,y,z)=(x^(2),y^(2),z^(2))";
    for (v, value, wrong) in [
        ("V=⦃(x,y,z)∣x^(2)+y^(2)<=1,0<=z<=2⦄", "4pi", "2pi"),
        ("V=⦃(x,y,z)∣x>=0,y>=0,z>=0,x+y+z<=1⦄", "1/4", "1/5"),
        ("V=⦃(x,y,z)∣x^(2)+y^(2)<=z,z<=1⦄", "2pi/3", "pi/3"),
    ] {
        judged(true, &[v, g, &format!("{OUT}={DIV}")]);
        judged(true, &[v, g, &format!("{DIV}={value}")]);
        judged(false, &[v, g, &format!("{DIV}={wrong}")]);
    }
}
