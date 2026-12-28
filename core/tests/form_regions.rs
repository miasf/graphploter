//! 形式を積分する範囲を広げる（文書 39 の「残したもの」の続き）: 斜めの楕円・$x^4+y^4\le1$・$\cup$・$\cap$・$\setminus$ の範囲と、その縁の向き。
//! 文は `latexToText` の出力。答えは手計算（面積・モーメントの公式）。真の行には、係数か符号を 1 つ変えた偽の行を対で置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use std::f64::consts::PI;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const W: &str = "{omega}=x dy";

fn sheet(rows: &[&str], ps: &[(&str, f64)]) -> Sheet {
    ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v))
}

/// 種類の文と、式の下の注
fn told(rows: &[&str], ps: &[(&str, f64)]) -> (String, String) {
    let s = sheet(rows, ps);
    let scene = s.scene(rows.len() - 1);
    (s.kind(rows.len() - 1), scene.notes.join("\n"))
}

fn value(rows: &[&str], ps: &[(&str, f64)]) -> Result<f64, String> {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0)
}

fn is(rows: &[&str], want: f64) {
    let v = value(rows, &[]).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-8 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

fn over(set: &str, body: &str) -> String {
    format!("@intset((x,y),(x,y)∈{set}; {{form}})({body})")
}

fn stokes(set: &str, by: &str) -> String {
    format!("{} = {by}{}", over(&format!("∂({set})"), "{omega}"), over(set, "d {omega}"))
}

/// 種類の文の「左 = 約 5.05」の数
fn side(k: &str, name: &str) -> f64 {
    let rest = k.split(&format!("{name} = ")).nth(1).unwrap_or_else(|| panic!("{k}"));
    let word: String = rest.trim_start_matches("約 ").chars().take_while(|c| "0123456789.−".contains(*c)).collect();
    word.replace('−', "-").parse().unwrap_or(f64::NAN)
}

/// $\oint_{\partial M}\omega=\int_Md\omega$ が真、右を 2 倍・逆にすると偽。`want` は左右の値の文
fn balances(defs: &[&str], set: &str, want: &str) -> String {
    let row = |by: &str| {
        let last = stokes(set, by);
        let mut rows = defs.to_vec();
        rows.push(&last);
        told(&rows, &[])
    };
    let (k, notes) = row("");
    assert!(k.starts_with(TRUE) && k.contains(&format!("左 = {want}、右 = {want}（")), "{defs:?} {set}: {k}\n{notes}");
    for by in ["2 ", "-"] {
        let k = row(by).0;
        assert!(k.starts_with(FALSE), "{by}{defs:?} {set}: {k}");
    }
    notes
}

// ---- 斜めの 2 次式 ----

#[test]
fn slanted_ellipses_have_exact_values() {
    // 行列式 3/4: 面積 π/√(3/4) = 2√3π/3
    for (cond, want) in [
        ("x^(2)+x y+y^(2)<=1", 2.0 * PI / 3f64.sqrt()),
        // 行列 (2, −1; −1, 5) の行列式は 9、右辺 9: 9π/3
        ("2x^(2)-2x y+5y^(2)<=9", 3.0 * PI),
        ("9>=5y^(2)-2x y+2x^(2)", 3.0 * PI),
        // 中心 (1, −2)
        ("(x-1)^(2)+(x-1)(y+2)+(y+2)^(2)<=3", 2.0 * 3f64.sqrt() * PI),
        // 斜めの円環: (4 − 1) 倍
        ("1<=x^(2)+x y+y^(2)<=4", 6.0 * PI / 3f64.sqrt()),
    ] {
        let d = format!("D=⦃(x,y)∣{cond}⦄");
        is(&[&d, &over("D", "dx∧dy")], want);
        is(&[&d, &over("3D", "dx∧dy")], 3.0 * want);
        is(&[&d, W, &over("∂(D)", "{omega}")], want);
        is(&[&d, &over("∂(D)", "y dx")], -want);
    }
    balances(&["D=⦃(x,y)∣2x^(2)-2x y+5y^(2)<=9⦄", W], "D", "3π");
    balances(&["D=⦃(q,p)∣2q^(2)-2q p+5p^(2)<=9⦄", "{omega}=q dp"], "D", "3π");
    let notes = balances(&["M=⦃(x,y)∣9<=2x^(2)-2x y+5y^(2)<=36⦄", W], "M", "9π");
    assert!(notes.contains("→ 12π") && notes.contains("→ −3π"), "{notes}");
    // ∫(x² の 2 次モーメント): 逆行列 (5, 1; 1, 2)/9 の (1,1) 成分 × 9 × 面積/4 = 5 · 3π/4
    is(&["D=⦃(x,y)∣2x^(2)-2x y+5y^(2)<=9⦄", &over("D", "x^(2) dx∧dy")], 15.0 * PI / 4.0);
    is(&["D=⦃(x,y)∣2x^(2)-2x y+5y^(2)<=9⦄", &over("D", "x y dx∧dy")], 3.0 * PI / 4.0);
    // 空間: 4π/3 ÷ √(3/4)
    let notes = balances(&["V=⦃(x,y,z)∣x^(2)+x y+y^(2)+z^(2)<=1⦄", "{omega}=x dy∧dz"], "V", "8√3π/9");
    assert!(notes.contains("外へ向く"), "{notes}");
    // 斜めの双曲線の側は、どこまでも続くので、楕円とは読まない
    assert!(value(&["D=⦃(x,y)∣x^(2)+3x y+y^(2)<=1⦄", &over("D", "dx∧dy")], &[]).is_err());
}

#[test]
fn a_slider_leans_the_ellipse() {
    // 面積 π/√(1 − a²/4)
    let d = "D=⦃(x,y)∣x^(2)+a x y+y^(2)<=1⦄";
    for a in [-1.5, -0.6, 0.0, 1.2] {
        let want = PI / (1.0 - a * a / 4.0f64).sqrt();
        let (k, _) = told(&[d, W, &stokes("D", "")], &[("a", a)]);
        assert!(k.starts_with(TRUE) && k.contains("a = "), "{a}: {k}");
        let v = value(&[d, &over("2D", "dx∧dy")], &[("a", a)]).unwrap();
        assert!((v - 2.0 * want).abs() < 1e-8, "{a}: {v}");
    }
}

/// 斜めの楕円の中の、決まらない点
#[test]
fn a_hole_in_a_slanted_ellipse() {
    let turn = "{omega}=((x dy-y dx)/(x^(2)+y^(2)))";
    let (k, notes) = told(&["D=⦃(x,y)∣x^(2)+x y+y^(2)<=1⦄", turn, &stokes("D", "")], &[]);
    assert!(k.starts_with(FALSE) && notes.contains("原点 (0, 0)") && notes.contains("定理は使えません"), "{k}\n{notes}");
    assert!((side(&k, "左") - 2.0 * PI).abs() < 1e-3 || k.contains("左 = 2π"), "{k}");
    let (k, notes) = told(&["D=⦃(x,y)∣1<=x^(2)+x y+y^(2)<=2⦄", turn, &stokes("D", "")], &[]);
    assert!(k.starts_with(TRUE) && notes.contains("定理が使えます"), "{k}\n{notes}");
}

/// 斜めの楕円を 1 周した角は、どの a でも式の値 2π。式の値なので、右下の欄にも出る
#[test]
fn a_turn_around_the_origin_is_exact() {
    let turn = "((x dy-y dx)/(x^(2)+y^(2)))";
    let d = "D=⦃(x,y)∣x^(2)+a x y+y^(2)<=1⦄";
    let k = |rows: &[&str], a: f64| sheet(rows, &[("a", a)]).kind(rows.len() - 1);
    for a in [-1.7, -0.7, 0.1, 1.2, 1.9] {
        let k = k(&[d, &over("∂(D)", turn)], a);
        assert!(k.contains("→ 2π（合計 2π）"), "{a}: {k}");
    }
    // 向きを逆に・別の楕円・別の分母 x² + xy + y²（行列式 3/4 で 2π/√(3/4) = 4√3π/3）・分子が 3 倍
    for (cond, body, want) in [
        ("2x^(2)-2x y+5y^(2)<=9", "((y dx-x dy)/(x^(2)+y^(2)))", "−2π"),
        ("x^(2)+x y+3y^(2)<=1", "((x dy-y dx)/(x^(2)+x y+y^(2)))", "4√3π/3"),
        ("x^(2)+x y+3y^(2)<=1", "3((x dy-y dx)/(x^(2)+y^(2)))", "6π"),
    ] {
        let k = k(&[&format!("D=⦃(x,y)∣{cond}⦄"), &over("∂(D)", body)], 0.0);
        assert!(k.contains(&format!("→ {want}（合計 {want}）")), "{cond} {body}: {k}");
    }
    // 1 周の角が 2π でない形式は、2π と言わない: x²/(x²+y²)² (x dy − y dx) は π
    let k = k(&[&"D=⦃(x,y)∣x^(2)+x y+3y^(2)<=1⦄", &over("∂(D)", "((x^(2)(x dy-y dx))/((x^(2)+y^(2))^(2)))")], 0.0);
    assert!(!k.contains("→ 2π"), "{k}");
}

/// 円の端が小数の所（x = 2.3 など）に、長さ 0 の縁を作らない
#[test]
fn no_edge_of_length_zero() {
    let c = "C=⦃(x,y)∣(x-c)^(2)+y^(2)<=1⦄";
    for v in [0.1, 0.3, 0.7, 1.1, 1.3, 1.7, 1.9, 2.1, 2.3, 2.9] {
        for set in ["D∪C", "D∩C", "D∖C"] {
            if v > 2.0 && set == "D∩C" {
                continue;
            }
            let (k, notes) = told(&[D, c, W, &stokes(set, "")], &[("c", v)]);
            assert!(k.starts_with(TRUE), "{v} {set}: {k}");
            assert!(!notes.contains("、x = ") && !notes.contains(": x = "), "{v} {set}: {notes}");
        }
    }
    // 長さのある縦の縁は、残る
    let (_, notes) = told(&["A=[0,2]×[0,2]", "B=[1.3,3]×[1,3]", W, &stokes("A∪B", "")], &[]);
    assert!(notes.contains("x = 0 → 0") && notes.contains("x = 3 → 6"), "{notes}");
}

// ---- 同次式の範囲 ----

#[test]
fn quartic_ranges() {
    // x⁴+y⁴ ≤ 1 の面積 Γ(1/4)²/(2√π) = 3.70814935460274
    let one = 3.708_149_354_602_743_8;
    for (cond, want) in [
        ("x^(4)+y^(4)<=1", one),
        ("x^(4)+y^(4)<=16", 4.0 * one),
        ("1<=x^(4)+y^(4)<=16", 3.0 * one),
        ("16x^(4)+y^(4)<=16", 2.0 * one),
        ("(x-1)^(4)+(y+2)^(4)<=1", one),
        ("x^(4)+y^(4)<=1,x>=0", one / 2.0),
    ] {
        let d = format!("D=⦃(x,y)∣{cond}⦄");
        is(&[&d, &over("2D", "dx∧dy")], 2.0 * want);
        let (k, notes) = told(&[&d, W, &stokes("D", "")], &[]);
        assert!(k.starts_with(TRUE) && (side(&k, "左") - want).abs() < 1e-4 && (side(&k, "右") - want).abs() < 1e-4, "{cond}: {k}\n{notes}");
        // 近いだけの数を、等しいと言わない
        for by in ["1.00000000001", "2 ", "-"] {
            let (k, _) = told(&[&d, W, &stokes("D", by)], &[]);
            assert!(!k.starts_with(TRUE), "{cond} {by}: {k}");
        }
    }
    let (_, notes) = told(&["D=⦃(x,y)∣1<=x^(4)+y^(4)<=16⦄", W, &stokes("D", "")], &[]);
    assert!(notes.contains("x⁴+y⁴ = 16 → 約 14.832") && notes.contains("x⁴+y⁴ = 1 → 約 −3.708"), "{notes}");
}

// ---- ∪・∩・∖ ----

const D: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
const E: &str = "E=⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄";

#[test]
fn overlaps_are_counted_once() {
    let lens = 2.0 * PI / 3.0 - 3f64.sqrt() / 2.0;
    for (set, want) in [("D∪E", 2.0 * PI - lens), ("D∩E", lens), ("D∖E", PI - lens), ("E∖D", PI - lens), ("D∪D", PI), ("D∩D", PI), ("(D∪E)∖(D∩E)", 2.0 * (PI - lens)), ("(D∖E)∪E", 2.0 * PI - lens)] {
        is(&[D, E, &over(set, "dx∧dy")], want);
        is(&[D, E, W, &over(&format!("∂({set})"), "{omega}")], want);
        let (k, notes) = told(&[D, E, W, &stokes(set, "")], &[]);
        assert!(k.starts_with(TRUE), "{set}: {k}\n{notes}");
        assert!(notes.contains("定理が使えます") || notes.contains("縁を足した範囲でストークスの定理を使います"), "{set}: {notes}");
        for by in ["2 ", "-", "1.00000000001"] {
            let (k, _) = told(&[D, E, W, &stokes(set, by)], &[]);
            assert!(!k.starts_with(TRUE), "{by}{set}: {k}");
        }
    }
    // 名前を付けた和・じかに書いた集合
    is(&[D, E, "M=D∪E", &over("∂(M)", "x dy")], 2.0 * PI - lens);
    is(&[&over("∂(⦃(x,y)∣x^(2)+y^(2)<=1⦄∩⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄)", "x dy")], lens);
    // 円板 D∪E の外の縁は、2 つの弧
    let (_, notes) = told(&[D, E, W, &stokes("D∪E", "")], &[]);
    assert!(notes.contains("x² + y² = 1"), "{notes}");
    // 鎖の和とは別（重なりを 2 度数える）
    is(&[D, E, &over("D+E", "dx∧dy")], 2.0 * PI);
}

#[test]
fn a_hole_is_left_the_other_way() {
    // 中心のずれた穴: 外 +π、内 −π/16
    let hole = "H=⦃(x,y)∣(x-1/2)^(2)+y^(2)<1/16⦄";
    let notes = balances(&[D, hole, W], "D∖H", "0.9375π");
    assert!(notes.contains("x² + y² = 1 → π") && notes.contains("(x − 1/2)² + y² = 0.0625 → −0.0625π"), "{notes}");
    // 中心のそろった穴は、円環と同じ
    let notes = balances(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "H=⦃(x,y)∣x^(2)+y^(2)<1⦄", W], "D∖H", "3π");
    assert!(notes.contains("r = 2 → 4π") && notes.contains("r = 1 → −π"), "{notes}");
    // 穴が、決まらない点を抜く: 使える。抜かなければ使えない
    let away = "{omega}=(((x-1/2) dy-y dx)/((x-1/2)^(2)+y^(2)))";
    let (k, notes) = told(&[D, hole, away, &stokes("D∖H", "")], &[]);
    assert!(!k.starts_with(FALSE) && notes.contains("定理が使えます"), "{k}\n{notes}");
    let turn = "{omega}=((x dy-y dx)/(x^(2)+y^(2)))";
    let (k, notes) = told(&[D, hole, turn, &stokes("D∖H", "")], &[]);
    assert!(!k.starts_with(TRUE) && notes.contains("使えません"), "{k}\n{notes}");
    // 離れた 2 つ
    let far = "F=⦃(x,y)∣(x-3)^(2)+y^(2)<=1⦄";
    balances(&[D, far, W], "D∪F", "2π");
    // 重ならなければ、どちらの側も 0（A ∩ B が空のときの積分は 0。文書 33）
    let k = sheet(&[D, far, W, &stokes("D∩F", "")], &[]).kind(3);
    assert!(k.starts_with(TRUE), "{k}");
}

#[test]
fn boxes_and_lines() {
    let (a, b) = ("A=[0,2]×[0,2]", "B=[1,3]×[1,3]");
    let notes = balances(&[a, b, W], "A∪B", "7");
    // 左を見て進む縁: x = 2 の下半分は 2、x = 3 は 6、x = 1 の上は −1、x = 0 は 0
    assert!(notes.contains("x = 3 → 6") && notes.contains("x = 2 → 2") && notes.contains("x = 1 → −1") && notes.contains("x = 0 → 0"), "{notes}");
    balances(&[a, b, W], "A∩B", "1");
    balances(&[a, b, W], "A∖B", "3");
    balances(&[a, b, "{omega}=x^(2) dy"], "A∖B", "5");
    balances(&["R=⦃(x,y)∣abs(x)+abs(y)<=1⦄", W], "R", "2");
    balances(&["R=⦃(x,y)∣abs(x-1)+2abs(y)<=2⦄", W], "R", "4");
    // 放物線と直線、横向きの放物線
    balances(&["R=⦃(x,y)∣y^(2)<=x,x<=4⦄", W], "R", "32/3");
    balances(&["R=⦃(x,y)∣x^(2)<=y⦄", "S=⦃(x,y)∣y<=x+2⦄", W], "R∩S", "9/2");
    // 円板と半平面 y ≥ x（中心を通る）: 半分
    balances(&["R=⦃(x,y)∣x^(2)+y^(2)<=2,y>=x⦄", W], "R", "π");
    // レムニスケート (x²+y²)² ≤ x²−y² の面積は 1
    let l = "L=⦃(x,y)∣(x^(2)+y^(2))^(2)<=x^(2)-y^(2)⦄";
    let (k, notes) = told(&[l, W, &stokes("L", "")], &[]);
    assert!(k.starts_with(TRUE) || !k.starts_with(FALSE) && (side(&k, "左") - 1.0).abs() < 1e-6, "{k}\n{notes}");
    assert!(told(&[l, W, &stokes("L", "2 ")], &[]).0.starts_with(FALSE));
}

/// 縁の弧はどれもつながっていて、縁の縁は空
#[test]
fn the_edge_of_an_edge_is_empty() {
    for (rows, truth) in [
        (&[D, E, "∂∂(D∪E)=0"][..], true),
        (&[D, E, "∂(D∪E)=0"], false),
        (&["R=⦃(x,y)∣abs(x)+abs(y)<=1⦄", "∂(∂R)=0"], true),
    ] {
        let (k, _) = told(rows, &[]);
        assert!(k.starts_with(if truth { TRUE } else { FALSE }), "{rows:?}: {k}");
    }
}

/// 写像で写した範囲・倍・スライダーで動く 2 つの円
#[test]
fn ranges_can_be_moved_and_mapped() {
    let lens = 2.0 * PI / 3.0 - 3f64.sqrt() / 2.0;
    is(&[D, E, "F(u,v)=(2u,3v)", "M=D∩E", &over("F(M)", "dx∧dy")], 6.0 * lens);
    is(&[D, E, "F(u,v)=(v,u)", "M=D∩E", &over("∂(F(M))", "x dy")], -lens);
    is(&[D, E, &over("2(D∩E)", "dx∧dy")], 2.0 * lens);
    let c = "C=⦃(x,y)∣(x-c)^(2)+y^(2)<=1⦄";
    for v in [0.0, 0.7, 1.3, 2.5] {
        let (k, _) = told(&[D, c, W, &stokes("D∪C", "")], &[("c", v)]);
        let cut: f64 = if v >= 2.0 { 0.0 } else { 2.0 * (v / 2.0f64).acos() - v / 2.0 * (4.0 - v * v).sqrt() };
        assert!(k.starts_with(TRUE) && k.contains("c = "), "{v}: {k}");
        let got = value(&[D, c, &over("∂(D∪C)", "x dy")], &[("c", v)]).unwrap();
        assert!((got - (2.0 * PI - cut)).abs() < 1e-7, "{v}: {got}");
    }
}

/// 片に直せない範囲の縁は、集合からなぞって積分する。その誤差（10⁻⁸ ほど）より細かい差で「偽」と言わない
#[test]
fn traced_edges_do_not_refute() {
    for set in ["⦃(x,y)∣y<=sin(x),y>=0,1<=x,x<=pi⦄", "⦃(x,y)∣0<=y<=sin(x),1<=x<=pi⦄", "⦃(x,y)∣y^(2)<=x^(2)(1-x),x>=0⦄"] {
        let d = format!("D={set}");
        let k = |by: &str| sheet(&[&d, W, &stokes("D", by)], &[]).kind(2);
        assert!(!k("").starts_with(FALSE), "{set}: {}", k(""));
        for by in ["2 ", "-", "1.001"] {
            assert!(k(by).starts_with(FALSE), "{by}{set}: {}", k(by));
        }
    }
}

// ---- 値の無い積分 ----

#[test]
fn integrals_that_diverge_have_no_value() {
    for (cond, body) in [("x^(2)+x y+y^(2)<=4", "((1)/(x^(2)+y^(2)))dx∧dy"), ("x^(2)+y^(2)<=4", "((1)/(x^(2)+y^(2)))dx∧dy"), ("x^(2)+x y+y^(2)<=4", "((1)/(x)) dx∧dy"), ("x^(4)+y^(4)<=1", "((1)/(x^(2)+y^(2)))dx∧dy")] {
        let d = format!("D=⦃(x,y)∣{cond}⦄");
        let v = value(&[&d, &over("D", body)], &[]);
        assert!(v.is_err(), "{cond} {body}: {v:?}");
    }
    // 1/r は積分できる: 半径 2 の円板で 2π·2
    is(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", &over("D", "((1)/(sqrt(x^(2)+y^(2))))dx∧dy")], 4.0 * PI);
    let (k, _) = told(&["D=⦃(x,y)∣x^(2)+x y+y^(2)<=4⦄", "{omega}=((dy)/(x))", &stokes("D", "")], &[]);
    assert!(k.starts_with("真か偽かを言えません"), "{k}");
}

// ---- 端が ∞ の範囲 ----

#[test]
fn half_planes_are_limits_of_large_ranges() {
    let h = "M=⦃(x,y)∣y>=0⦄";
    // ω = (x dy − y dx)/(1+r²)²: dω = 2(1 − r²)/(1+r²)³ dx∧dy、半平面の上の積分は 0。縁 y = 0 の上も 0
    let w = "{omega}=((x dy-y dx)/((1+x^(2)+y^(2))^(2)))";
    let (k, notes) = told(&[h, w, &stokes("M", "")], &[]);
    assert!(k.starts_with(TRUE) && k.contains("左 = 0、右 = 0"), "{k}\n{notes}");
    // 左辺は、前は大きな範囲の極限で、今は半直線に沿った積分（region_polar.rs）で決まる
    assert!(notes.contains("極限") || notes.contains("縁の片ごとの寄与"), "{notes}");
    // ω = (y dx − x dy)/(1+r²): dω = −2/(1+r²)² dx∧dy → −π
    let w = "{omega}=((y dx-x dy)/(1+x^(2)+y^(2)))";
    let (k, _) = told(&[h, w, &stokes("M", "")], &[]);
    assert!(k.starts_with(TRUE) && k.contains("左 = −π、右 = −π"), "{k}");
    for by in ["2 ", "-"] {
        assert!(told(&[h, w, &stokes("M", by)], &[]).0.starts_with(FALSE), "{by}");
    }
    // 四分の一の平面・全平面・円の外側
    for (set, want) in [("⦃(x,y)∣x>=0,y>=0⦄", "−π/2"), ("⦃(x,y)∣x<=0⦄", "−π"), ("ℝ^(2)", "−2π"), ("[0,∞)×[0,∞)", "−π/2"), ("⦃(x,y)∣x^(2)+y^(2)>=1⦄", "−π")] {
        let (k, notes) = told(&[w, &stokes(set, "")], &[]);
        assert!(k.starts_with(TRUE) && k.contains(&format!("右 = {want}")), "{set}: {k}\n{notes}");
        assert!(told(&[w, &stokes(set, "2 ")], &[]).0.starts_with(FALSE), "{set}");
    }
    is(&[h, &over("M", "((1)/((1+x^(2)+y^(2))^(2))) dx∧dy")], PI / 2.0);
    is(&[&over("ℝ^(2)", "e^(-x^(2)-y^(2)) dx∧dy")], PI);
    is(&["V=⦃(x,y,z)∣z>=0⦄", &over("V", "((1)/((1+x^(2)+y^(2)+z^(2))^(2))) dx∧dy∧dz")], PI * PI / 2.0);
}

/// 落ち着いて見えるだけの積分に、値を言わない
#[test]
fn improper_integrals_must_converge_absolutely() {
    let h = "M=⦃(x,y)∣y>=0⦄";
    for body in ["((1)/(1+x^(2)+y^(2))) dx∧dy", "sin(x) dx∧dy", "x e^(-y) dx∧dy", "((x)/(1+x^(2)+y^(2))) dx∧dy", "dx∧dy", "((x)/((1+x^(2)+y^(2))^(3/2))) dx∧dy"] {
        let v = value(&[h, &over("M", body)], &[]);
        assert!(v.is_err(), "{body}: {v:?}");
        let (k, _) = told(&[h, &format!("{} = 0", over("∂(M)", "0 dx")), &format!("{} = {}", over("∂(M)", "x e^(-x^(2)-y) dx"), over("M", body))], &[]);
        assert!(!k.starts_with(TRUE) && !k.starts_with(FALSE), "{body}: {k}");
    }
    let e = value(&[h, &over("M", "((1)/(1+x^(2)+y^(2))) dx∧dy")], &[]).unwrap_err();
    assert!(e.contains("発散") || e.contains("落ち着く"), "{e}");
    // 縁 y = 0 の上の dx は、どこまでも大きくなる（箱の上の辺と打ち消し合っても、0 と言わない）
    let (k, _) = told(&[h, "{omega}=dx", &stokes("M", "")], &[]);
    assert!(!k.starts_with(TRUE) && !k.starts_with(FALSE), "{k}");
    // 奇関数でも、絶対値で落ち着くなら 0
    is(&[h, &over("M", "((x)/((1+x^(2)+y^(2))^(2))) dx∧dy")], 0.0);
}

// ---- 3 次元・4 次元 ----

#[test]
fn solids_and_four_dimensions() {
    let ball = "B=⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)<=1⦄";
    // 4 次元の球の体積 π²/2、その縁
    is(&[ball, &over("B", "dx∧dy∧dz∧dw")], PI * PI / 2.0);
    is(&[ball, &over("B", "dy∧dx∧dz∧dw")], -PI * PI / 2.0);
    let notes = balances(&[ball, "{omega}=x dy∧dz∧dw"], "B", "π²/2");
    assert!(notes.contains("定理が使えます"), "{notes}");
    balances(&[ball, "{omega}=w dx∧dy∧dz"], "B", "−π²/2");
    balances(&["B=⦃(x,y,z,w)∣1<=x^(2)+y^(2)+z^(2)+w^(2)<=4⦄", "{omega}=y dz∧dx∧dw"], "B", "15π²/2");
    // 半球（w ≥ 0）の w の積分: 2π²∫r⁴dr · 平均 = 2π/15·… = ∫₀¹ w · 4π/3 (1−w²)^{3/2} dw = 4π/15
    is(&["B=⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)<=1,w>=0⦄", &over("B", "w dx∧dy∧dz∧dw")], 4.0 * PI / 15.0);
    // 箱の上の、式のまま積分できない中身: Σ 1/(n!(n+1)⁴)
    let want: f64 = (0..30).map(|n| 1.0 / ((1..=n).map(f64::from).product::<f64>() * f64::from(n + 1).powi(4))).sum();
    is(&[&over("[0,1]^(4)", "e^(x_1 x_2 x_3 x_4) dx_1∧dx_2∧dx_3∧dx_4")], want);
    is(&[&over("[0,1]^(4)", "e^(x_1 x_2 x_3 x_4) dx_2∧dx_1∧dx_3∧dx_4")], -want);
    // 全体の上のガウス関数
    is(&[&over("ℝ^(4)", "e^(-x_1^(2)-x_2^(2)-x_3^(2)-x_4^(2)) dx_1∧dx_2∧dx_3∧dx_4")], PI * PI);
    // 空間: 同心の球を抜く・球と半空間
    let (b, h) = ("B=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=4⦄", "H=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<1⦄");
    let notes = balances(&[b, h, "{omega}=x dy∧dz"], "B∖H", "28π/3");
    assert!(notes.contains("r = 2 → 32π/3") && notes.contains("r = 1 → −4π/3"), "{notes}");
    balances(&[b, "U=⦃(x,y,z)∣z>=0⦄", "{omega}=x dy∧dz"], "B∩U", "16π/3");
}

/// $\mathbb C^2$ の範囲の向きは $x_1,y_1,x_2,y_2$ の順
#[test]
fn ranges_in_two_complex_numbers() {
    let area = "((i)/(2))^(2) dz_1∧d conj(z_1)∧dz_2∧d conj(z_2)";
    let ball = "B=⦃(z_1,z_2)∣abs(z_1)^(2)+abs(z_2)^(2)<=1⦄";
    is(&[ball, &over("B", area)], PI * PI / 2.0);
    is(&["B=⦃(z_1,z_2)∣abs(z_1)<=1,abs(z_2)<=2⦄", &over("B", area)], 4.0 * PI * PI);
    is(&[&over("[0,1]^(4)", area)], 1.0);
    // 並べる順を替えると、2 次の形式どうしなので同じ。1 次を入れ替えると逆
    is(&[ball, &over("B", "((i)/(2))^(2) dz_2∧d conj(z_2)∧dz_1∧d conj(z_1)")], PI * PI / 2.0);
    is(&[ball, &over("B", "((i)/(2))^(2) d conj(z_1)∧dz_1∧dz_2∧d conj(z_2)")], -PI * PI / 2.0);
    // z, w と書いても同じ
    is(&["@intset((z,w),abs(z)^(2)+ abs(w)^(2)<=1; {form})(((i)/(2))^(2) dz∧d conj(z) ∧dw∧d conj(w))"], PI * PI / 2.0);
    // 実の座標の (z, w) は、今までどおり
    is(&["D=⦃(z,w)∣z^(2)+w^(2)<=1⦄", &over("D", "dz∧dw")], PI);
    // ∫|z₁|² = 体積 · 1/3
    is(&[ball, &over("B", "abs(z_1)^(2) ((i)/(2))^(2) dz_1∧d conj(z_1)∧dz_2∧d conj(z_2)")], PI * PI / 6.0);
}

// ---- 数だけの等式・貼り合わせた面 ----

#[test]
fn a_side_may_be_a_number() {
    for (row, truth) in [
        ("(1+dx)∧(1-dx)=1", true),
        ("(1+dx)∧(1-dx)=2", false),
        ("1=(1-dx)∧(1+dx)", true),
        ("(2+dx)∧(2-dx)=4", true),
        ("(2+dx)∧(2-dx)=1", false),
        ("(1+dx)∧(1+dy)=1", false),
        ("(x+dx)∧(x-dx)=x^(2)", true),
        ("(x+dx)∧(x-dx)=x", false),
        ("(1+dx∧dy)∧(1-dx∧dy)=1", true),
        ("(a+dx)∧(a-dx)=a^(2)", true),
        ("(a+dx)∧(a-dx)=2a", false),
        ("dx∧dy=1", false),
    ] {
        let l = sheet(&[row], &[("a", 3.0)]).read(0).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(l.kind.starts_with(if truth { TRUE } else { FALSE }), "{row}: {}", l.kind);
    }
}

/// 何枚も貼った面: 筒（2 枚とも同じ向き・片方が逆）と、ひねって貼った帯
#[test]
fn glued_surfaces() {
    let (a, b) = ("P(u,v)=(cos u,sin u,v)", "Q(u,v)=(cos u,sin u,v)");
    let k = |rows: &[&str]| sheet(rows, &[]).kind(rows.len() - 1);
    let tube = k(&[a, b, "K=P([0,pi]×[0,1])+Q([pi,2pi]×[0,1])"]);
    assert!(tube.contains("向きが付いています") && tube.contains("2 本"), "{tube}");
    // 片方の向きが逆: −1 倍すれば付く
    let tube = k(&[a, "Q(v,u)=(cos u,sin u,v)", "K=P([0,pi]×[0,1])+Q([0,1]×[pi,2pi])"]);
    assert!(tube.contains("向きは付きます") && !tube.contains("メビウス"), "{tube}");
    // 半分ずつの帯を、ひねって貼る
    let m = "((2+v cos(u/2))cos u,(2+v cos(u/2))sin u,v sin(u/2))";
    let band = k(&[&format!("P(u,v)={m}"), &format!("Q(u,v)={m}"), "K=P([0,pi]×[-1,1])+Q([pi,2pi]×[-1,1])"]);
    assert!(band.contains("向きが付きません"), "{band}");
    // 離れた 2 枚は、貼っていない
    let far = k(&[a, b, "K=P([0,1]×[0,1])+Q([2,3]×[0,1])"]);
    assert!(!far.contains("貼った"), "{far}");
}

/// 数値で求めた値を、式で書いた値（右下の欄）として見せない
#[test]
fn numbers_are_not_shown_as_exact_values() {
    let exact = |rows: &[&str]| {
        let params = Params::new();
        let mut own = [rows[rows.len() - 1].to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        matches!(graph_core::exact::evaluate(&own[0], &params).outcome, graph_core::exact::Outcome::Found(_))
    };
    // x⁴ + y⁴ ≤ 1 の面積は、公式で厳密に出るようになった（mi1）: Γ(1/4)²/(2√π)
    let known = "@intset((x,y),(x,y)∈⦃(x,y)∣x^(4)+y^(4)<=1⦄; {d_x},{d_y})(1)";
    assert!(exact(&[known]));
    assert!((value(&[known], &[]).unwrap() - 3.708_149_354_602_744).abs() < 1e-9);
    let q = "Q=⦃(x,y)∣x^(4)+y^(4)+x^(3)/2<=1⦄";
    for rows in [&[q, &over("Q", "dx∧dy")][..], &[q, &over("2Q", "dx∧dy")], &[q, &over("∂(Q)", "x dy")], &[&over("[0,1]^(4)", "e^(x_1 x_2 x_3 x_4) dx_1∧dx_2∧dx_3∧dx_4")]] {
        assert!(!exact(rows), "{rows:?}");
        assert!(value(rows, &[]).is_ok(), "{rows:?}");
    }
    for rows in [&[D, E, &over("D∩E", "dx∧dy")][..], &[D, &over("∂(D)", "x dy")], &["B=⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)<=1⦄", &over("B", "dx∧dy∧dz∧dw")]] {
        assert!(exact(rows), "{rows:?}");
    }
}
