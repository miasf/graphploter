//! 鎖と境界・ストークスの等式の行（文書 39 の WF3）: 鎖の和・$-C$・$2C$・$\partial$・$\partial\partial=0$・縁の片ごとの寄与・定理が使えない理由・極限。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexChains.test.ts）。答えは手計算。真の行には、係数か符号を 1 つ変えた偽の行を対で置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use std::f64::consts::PI;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect()
}

fn sheet(rows: &[&str], ps: &[(&str, f64)]) -> Sheet {
    ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v))
}

fn kind_with(rows: &[&str], ps: &[(&str, f64)]) -> String {
    sheet(rows, ps).kind(rows.len() - 1)
}

/// 種類の文と、式の下の注
fn told_with(rows: &[&str], ps: &[(&str, f64)]) -> (String, String) {
    let s = sheet(rows, ps);
    let scene = s.scene(rows.len() - 1);
    (s.kind(rows.len() - 1), scene.notes.join("\n"))
}

fn told(rows: &[&str]) -> (String, String) {
    told_with(rows, &[])
}

fn error(rows: &[&str]) -> String {
    sheet(rows, &[]).error(rows.len() - 1)
}

fn value(rows: &[&str], ps: &[(&str, f64)]) -> Result<f64, String> {
    let params = params(ps);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0)
}

fn is(rows: &[&str], want: f64) {
    is_with(rows, &[], want);
}

fn is_with(rows: &[&str], ps: &[(&str, f64)], want: f64) {
    let v = value(rows, ps).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-9 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

/// ∫_範囲 中身
fn over(set: &str, body: &str) -> String {
    format!("@intset((x,y),(x,y)∈{set}; {{form}})({body})")
}

/// ∫_{∂M} ω = by ∫_M dω
fn stokes(set: &str, by: &str) -> String {
    format!("{} = {by}{}", over(&format!("∂({set})"), "{omega}"), over(set, "d {omega}"))
}

/// 等式の行が、真（by = 1）と偽（by = 2・−1）になる。左右の値は `want`
fn balances(defs: &[&str], set: &str, want: &str) -> String {
    let row = |by: &str| {
        let last = stokes(set, by);
        let mut rows = defs.to_vec();
        rows.push(&last);
        told(&rows)
    };
    let (k, notes) = row("");
    assert!(k.starts_with(TRUE) && k.contains(&format!("左 = {want}、右 = {want}（")), "{defs:?}: {k}\n{notes}");
    for by in ["2 ", "-"] {
        let k = row(by).0;
        assert!(k.starts_with(FALSE), "{by}{defs:?}: {k}");
    }
    notes
}

const C1: &str = "C_1=⦃(x,y)∣x^(2)+y^(2)=1⦄";
const C2: &str = "C_2=⦃(x,y)∣x^(2)+y^(2)=4⦄";
const W: &str = "{omega}=x dy";

// ---- 鎖の型 ----

#[test]
fn chains_add_and_reverse() {
    for (set, want) in [("C_1+C_2", 5.0), ("C_2-C_1", 3.0), ("-C_1-C_2", -5.0), ("2C_1", 2.0), ("3C_2-2C_1", 10.0), ("((1)/(2))(C_1+C_2)", 2.5), ("C_1-C_1", 0.0), ("-(C_1-C_2)", 3.0)] {
        is(&[C1, C2, W, &over(set, "{omega}")], want * PI);
    }
    // 重みはスライダーでも。別の書き方の中身・逆向きの印
    is_with(&[C1, W, &over("a C_1", "{omega}")], &[("a", -1.5)], -1.5 * PI);
    is(&[C1, C2, "@intset((x,y),(x,y)∈C_1+C_2; {d_y})(x)"], 5.0 * PI);
    is(&[C1, C2, W, "@intset((x,y),(x,y)∈C_1+C_2; {form},{rev})({omega})"], -5.0 * PI);
    // 名前を付けた鎖（写像の行・曲線）
    is(&["P(t)=(cos t,sin t)", "Q(s)=(2 cos s,2 sin s)", "K=P-2Q", W, &over("K", "{omega}")], -7.0 * PI);
    is(&[C1, C2, "K=C_1+C_2", W, &over("K", "{omega}")], 5.0 * PI);
    // 行の下に、片ごとの値
    let k = kind_with(&[C1, C2, W, &over("C_1-C_2", "{omega}")], &[]);
    assert!(k.contains("C_1 → π") && k.contains("C_2 → −4π") && k.contains("合計 −3π"), "{k}");
}

/// 鎖を決める行。数の関数の差・集合の和の行は、今までの読み
#[test]
fn a_row_may_define_a_chain() {
    let (p, q) = ("P(t)=(cos t,sin t)", "Q(t)=(2cos t,2sin t)");
    let k = kind_with(&[p, q, "K=P-2Q"], &[]);
    assert!(k.contains("鎖") && k.contains("1 次元の片 2 個"), "{k}");
    let k = kind_with(&["phi(u,v)=(u,v,u v)", "S=phi([0,1]^(2))"], &[]);
    assert!(k.contains("2 次元の片 1 個"), "{k}");
    for rows in [&["f(x)=x^(2)", "g(x)=x", "h=f-2g"][..], &[C1, C2, "K=C_1+C_2"], &["a=(1,2)", "b=(3,4)", "c=a-2b"], &["f(x)=x^(2)", "y=2f(x)"]] {
        assert!(!sheet(rows, &[]).read(rows.len() - 1).is_ok_and(|l| l.kind.contains("鎖")), "{rows:?}");
    }
}

/// 写像の名前の入った数の行・自分や互いを使う行を、たどり続けない
#[test]
fn rows_that_mention_themselves_end_quickly() {
    let f = "F(x,y)=(x^(2)-y^(2),2x y)";
    let s = sheet(&[f, "y=@int(y,0,1)(@int(x,0,1)(@det J_(F)(x,y)))"], &[]);
    assert!((s.graph(1, &[0.0])[0] - 8.0 / 3.0).abs() < 1e-9);
    for rows in [&[f, "y=2F(x,y) y+3y"][..], &[f, "K=2K-F"], &[f, "K=2L-F", "L=2K+F"], &[f, "K=2(L+K)-F", "L=2(K+L)+F", "M=K+L"]] {
        for k in 0..rows.len() {
            let _ = sheet(rows, &[]).read(k);
        }
    }
}

/// 名前の行 K = D+E・K = 2D は集合の計算（点どうしの和・拡大）。∫ の下にじかに書いた D+E は鎖の和
#[test]
fn a_sum_of_solid_sets_keeps_its_meaning() {
    let (d, e) = ("D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "E=⦃(x,y)∣x^(2)+y^(2)<=4⦄");
    is(&[d, e, "K=D+E", &over("K", "dx∧dy")], 9.0 * PI);
    is(&[d, "K=2D", &over("K", "dx∧dy")], 4.0 * PI);
    is(&[d, e, &over("D+E", "dx∧dy")], 5.0 * PI);
    is(&[d, &over("2D", "dx∧dy")], 2.0 * PI);
    is(&[d, e, &over("E-D", "dx∧dy")], 3.0 * PI);
}

#[test]
fn chains_of_different_shapes_are_refused() {
    let d = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    let e = error(&[C1, d, W, &over("C_1+D", "{omega}")]);
    assert!(e.contains("次元の違う範囲"), "{e}");
    let e = error(&[C1, "S=⦃(cos t,sin t,t)∣0<=t<=1⦄", W, &over("C_1+S", "{omega}")]);
    assert!(e.contains("成分の数の違う"), "{e}");
    let e = error(&[C1, C2, &over("C_1+C_2", "dx∧dy")]);
    assert!(e.contains("範囲は 1 次元なので"), "{e}");
}

// ---- 範囲から片を作る ----

/// 鎖の道（3 倍の鎖）の向きと値が、今までの線積分・面積分・重積分（1 倍）と同じ
#[test]
fn ranges_have_the_orientation_of_the_old_integrals() {
    let plane = ["x dy", "y^(2) dx+x y dy"];
    let curve = ["x dy+y dz", "z dx+x^(2) dy"];
    let surface = ["x dy∧dz+y^(2) dx∧dy", "z dx∧dy+x dz∧dx"];
    let area = ["x dx∧dy", "(1+y) dy∧dx"];
    let solid = ["z dx∧dy∧dz", "(1+x) dx∧dz∧dy"];
    let cases: &[(&str, &[&str])] = &[
        ("⦃(x,y)∣y=x^(2),0<=x<=1⦄", &plane),
        ("⦃(x,y)∣x=y^(2),0<=y<=1⦄", &plane),
        ("⦃(x,y)∣x+2y=2,0<=x<=2⦄", &plane),
        ("⦃(x,y)∣x^(2)+4y^(2)=4⦄", &plane),
        ("⦃(x,y)∣4=x^(2)+4y^(2)⦄", &plane),
        ("⦃(x,y)∣x^(2)+y^(2)=4,y>=0⦄", &plane),
        ("⦃(x,y)∣x^(2)+y^(2)=2x⦄", &plane),
        ("⦃(1-t,t^(2))∣0<=t<=1⦄", &plane),
        ("⦃(x,y)∣x^(2)<=y,y<=x⦄", &area),
        ("⦃(x,y)∣x^(2)+4y^(2)<=4,x>=0⦄", &area),
        ("⦃(x,y)∣x>=0,y>=0,x+2y<=2⦄", &area),
        ("⦃(x,y)∣1<=x^(2)+y^(2)<=9,y<=0⦄", &area),
        ("⦃(x,y,z)∣x^(2)+y^(2)=1,z=x⦄", &curve),
        ("⦃(x,y,z)∣x=y,y=z,0<=x<=1⦄", &curve),
        ("⦃(x,y,z)∣x^(2)+z^(2)=1,y=2⦄", &curve),
        ("⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=4⦄", &surface),
        ("⦃(x,y,z)∣x^(2)+y^(2)+4z^(2)=4,z>=0⦄", &surface),
        ("⦃(x,y,z)∣y=x^(2)+z^(2),x^(2)+z^(2)<=1⦄", &surface),
        ("⦃(x,y,z)∣x=y+z,0<=y<=1,0<=z<=1⦄", &surface),
        ("⦃(x,y,z)∣2x+y+3z=6,x>=0,y>=0,z>=0⦄", &surface),
        ("⦃(x,y,z)∣x^(2)+z^(2)=1,0<=y<=2⦄", &surface),
        ("⦃(u,v,u v)∣0<=v<=1,0<=u<=1⦄", &surface),
        ("⦃(u,v,u^(2))∣u^(2)+v^(2)<=1⦄", &surface),
        ("⦃(x,y,z)∣x^(2)+y^(2)<=z,z<=1⦄", &solid),
        ("⦃(x,y,z)∣x^(2)+z^(2)<=1,0<=y<=x+2⦄", &solid),
        ("⦃(x,y,z)∣x>=0,y>=0,z>=0,x+y+z<=1⦄", &solid),
    ];
    for (set, forms) in cases {
        for w in *forms {
            let def = format!("S={set}");
            let old = value(&[&def, &over("S", w)], &[]).unwrap_or_else(|e| panic!("{set} {w}: {e}"));
            let new = value(&[&def, &over("3S", w)], &[]).unwrap_or_else(|e| panic!("{set} {w}: {e}"));
            assert!((3.0 * old - new).abs() < 1e-6 * (1.0 + new.abs()), "{set} の上の {w}: 3 × {old} ≠ {new}");
        }
    }
}

#[test]
fn the_image_of_a_map_is_a_range() {
    let p = "phi(u,v)=(u,v,u v)";
    // d(x dy) = dx∧dy を [0,1]² に引き戻すと 1
    is(&[p, W, &over("phi([0,1]^(2))", "d {omega}")], 1.0);
    is(&[p, W, "S=phi([0,1]^(2))", &over("S", "d {omega}")], 1.0);
    // 引数を入れ替えた写像は、向きが逆
    is(&["q(u,v)=(v,u)", &over("q([0,1]×[0,2])", "dx∧dy")], -2.0);
    // 円板の像: 面積 det = 6 倍
    is(&["L(u,v)=(2u,3v)", "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", &over("L(D)", "dx∧dy")], 6.0 * PI);
    is(&["P(t)=(t,t^(2))", W, &over("P([0,1])-P([1,2])", "{omega}")], 2.0 / 3.0 - 14.0 / 3.0);
    // 区間のついた写像の行
    is(&["c(t)=(@cases(cos t,0<=t<=pi),@cases(sin t,0<=t<=pi))", W, &over("c", "{omega}")], PI / 2.0);
    is(&["c(t)=(@cases(cos t,0<=t<=pi),@cases(sin t,0<=t<=pi))", W, &over("2c", "{omega}")], PI);
}

// ---- 境界 ----

#[test]
fn the_boundary_of_a_boundary_is_empty() {
    let delta = "{Delta}=⦃(x_1,x_2,x_3,x_4)∣x_1>=0,x_2>=0,x_3>=0,x_4>=0,x_1+x_2+x_3+x_4<=1⦄";
    let cases: &[(&[&str], bool)] = &[
        (&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "∂∂D=0"], true),
        (&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "∂D=0"], false),
        (&["V=⦃(x,y,z)∣1<=x^(2)+y^(2)+z^(2)<=4⦄", "∂(∂V)=0"], true),
        (&["V=⦃(x,y,z)∣1<=x^(2)+y^(2)+z^(2)<=4⦄", "0=∂V"], false),
        (&["∂∂([0,1]^(4))=0"], true),
        (&["∂([0,1]^(4))=0"], false),
        (&["∂(∂[0,2]^(5))=0"], true),
        (&[delta, "∂∂{Delta}=0"], true),
        (&[delta, "∂{Delta}=0"], false),
        (&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄", "∂S=0"], true),
        (&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1,z>=0⦄", "∂S=0"], false),
        (&[C1, "∂C_1=0"], true),
        (&["P(t)=(@cases(t,0<=t<=1),@cases(t^(2),0<=t<=1))", "∂P=0"], false),
    ];
    for (rows, truth) in cases {
        let (k, notes) = told(rows);
        assert!(k.starts_with(if *truth { TRUE } else { FALSE }), "{rows:?}: {k}");
        assert!(notes.contains("鎖の境界"), "{rows:?}: {notes}");
    }
    is(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "f(x,y)=x+3", &over("∂(∂D)", "f")], 0.0);
}

/// 集合としての境界は、別の読み
#[test]
fn the_topological_boundary_stays() {
    let d = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    assert!(!sheet(&[d, "∂∂D"], &[]).kind(1).contains("鎖"));
    assert!(!sheet(&[d, "∂D"], &[]).kind(1).contains("鎖"));
    assert!(!sheet(&[d, "∂D=∅"], &[]).read(1).is_ok_and(|l| l.kind.contains("鎖")));
}

#[test]
fn two_surfaces_with_one_edge() {
    let s = "S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1,z>=0⦄";
    let t = "T=⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄";
    let u = "U=⦃(x,y,z)∣z=3(1-x^(2)-y^(2)),x^(2)+y^(2)<=1⦄";
    let w = "{omega}=x dy+z^(2) dx";
    for (row, truth) in [("∂(S-T)=0", true), ("∂(S+T)=0", false), ("∂(U-T)=0", true), ("∂(U-2T)=0", false), ("∂(S-T)=∂S-∂T", true), ("∂(S-T)=∂S+∂T", false)] {
        let k = told(&[s, t, u, row]).0;
        assert!(k.starts_with(if truth { TRUE } else { FALSE }), "{row}: {k}");
    }
    for (set, truth) in [("S", true), ("T", true), ("U", true)] {
        let k = told(&[s, t, u, w, &format!("{} = {}", over("∂(S)", "{omega}"), over(set, "d {omega}"))]).0;
        assert!(k.starts_with(TRUE) == truth && k.contains("左 = π、右 = π"), "{set}: {k}");
    }
    is(&[s, t, w, &over("S-T", "d {omega}")], 0.0);
    let notes = |set: &str| told(&[s, t, "V=⦃(x,y,z)∣z=1,x^(2)+y^(2)<=1⦄", w, &format!("{} = {}", over("∂(S)", "{omega}"), over(set, "d {omega}"))]).1;
    assert!(notes("T").contains("縁が同じです") && notes("V").contains("範囲が違うので"), "{}\n{}", notes("T"), notes("V"));
}

// ---- ストークスの等式 ----

/// 次元 1・2・3・4 で、同じ形の行
#[test]
fn stokes_in_every_dimension() {
    // 1: 端の値の差 f(3) − f(0) = 9
    let f = "f(x)=x^(2)";
    for (by, truth) in [("", true), ("2 ", false)] {
        let row = format!("{} = {by}@intset(f,0<=f<=3; {{d_f}})(1)", over("∂([0,3])", "f"));
        let (k, notes) = told(&[f, &row]);
        assert!(k.starts_with(if truth { TRUE } else { FALSE }), "{k}");
        assert!(notes.contains("x = 3 → 9") && notes.contains("x = 0 → 0"), "{notes}");
    }
    // 曲線の端: f(1,1) − f(0,0) = 4
    let row = |by: &str| format!("{} = {by}@intset((x,y),(x,y)∈C; {{d_f}})(1)", over("∂(C)", "f"));
    let c = ["C=⦃(t,t^(2))∣0<=t<=1⦄", "f(x,y)=x y+3y"];
    assert!(told(&[c[0], c[1], &row("")]).0.starts_with(TRUE));
    assert!(told(&[c[0], c[1], &row("-")]).0.starts_with(FALSE));
    // 2: 三角形 1/2、箱 2、放物線と直線の間 1/6
    let notes = balances(&["T=⦃(x,y)∣x>=0,y>=0,x+y<=1⦄", W], "T", "1/2");
    assert!(notes.contains("縁の片ごとの寄与") && notes.contains("定理が使えます"), "{notes}");
    balances(&[W], "[0,1]×[0,2]", "2");
    balances(&["R=⦃(x,y)∣x^(2)<=y,y<=x⦄", W], "R", "1/6");
    // 3: 球 4π/3、球殻 28π/3、単体 1/6、放物面の椀 π/2
    let w = "{omega}=x dy∧dz";
    balances(&["V=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄", w], "V", "4π/3");
    let notes = balances(&["V=⦃(x,y,z)∣1<=x^(2)+y^(2)+z^(2)<=4⦄", w], "V", "28π/3");
    assert!(notes.contains("r = 2 → 32π/3") && notes.contains("r = 1 → −4π/3"), "{notes}");
    balances(&["V=⦃(x,y,z)∣x>=0,y>=0,z>=0,x+y+z<=1⦄", w], "V", "1/6");
    balances(&["V=⦃(x,y,z)∣x^(2)+y^(2)<=z,z<=1⦄", w], "V", "π/2");
    // 4: 箱 [0,2]⁴ の x₁² x₃: 2∫x₁ ∫x₃ · 4 = 32、単体 1/24
    let notes = balances(&["{omega}=x_1^(2) x_3 dx_2∧dx_3∧dx_4"], "[0,2]^(4)", "32");
    assert!(notes.contains("x_1 = 2 → 32") && notes.contains("x_4 = 0 → 0"), "{notes}");
    let delta = "{Delta}=⦃(x_1,x_2,x_3,x_4)∣x_1>=0,x_2>=0,x_3>=0,x_4>=0,x_1+x_2+x_3+x_4<=1⦄";
    balances(&[delta, "{omega}=x_1 dx_2∧dx_3∧dx_4"], "{Delta}", "1/24");
    // 5 次元の縁（6 次元の箱）
    balances(&["{omega}=x_1 dx_2∧dx_3∧dx_4∧dx_5∧dx_6"], "[0,1]^(6)", "1");
    // 座標の文字を変えて（x, y, z, w・q, p）
    balances(&["{omega}=w dx∧dy∧dz"], "[0,1]^(4)", "−1");
    balances(&["E=⦃(q,p)∣q^(2)+p^(2)<=1⦄", "{omega}=q dp"], "E", "π");
}

/// 名前を付けずに、形式をじかに書いた等式。くり返しの積分・面積の要素とも比べられる
#[test]
fn the_forms_may_be_written_in_place() {
    let d = "D=⦃(x,y)∣x^(2)+4y^(2)<=4⦄";
    let edge = "@intset((x,y),(x,y)∈∂(D); {d_y})(x)";
    for (right, truth) in [(over("D", "dx∧dy"), true), (over("D", "dy∧dx"), false), ("@intset((x,y),(x,y)∈D; {d_A})(1)".into(), true), ("@intset((x,y),(x,y)∈D; {d_y},{d_x})(1)".into(), true), ("2pi".into(), true), ("3pi".into(), false)] {
        let k = told(&[d, &format!("{edge}={right}")]).0;
        assert!(k.starts_with(if truth { TRUE } else { FALSE }) && k.contains("左 = 2π"), "{right}: {k}");
    }
    let v = "V=⦃(x,y,z)∣x^(2)+y^(2)<=1,0<=z<=3⦄";
    for (body, truth) in [("dx∧dy∧dz", true), ("dx∧dz∧dy", false)] {
        let k = told(&[v, &format!("{}={}", over("∂(V)", "z dx∧dy"), over("V", body))]).0;
        assert!(k.starts_with(if truth { TRUE } else { FALSE }) && k.contains("左 = 3π"), "{body}: {k}");
    }
}

/// 曲面の縁（古典のストークス）
#[test]
fn stokes_on_surfaces() {
    let w = "{omega}=x dy+z dx";
    balances(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1,z>=0⦄", w], "S", "π");
    // 帯 −1 ≤ z ≤ 1（半径 2 の球）: 縁は半径 √3 の円 2 本で、x dy の分が打ち消し合う
    let (k, notes) = told(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=4,-1<=z<=1⦄", W, &stokes("S", "")]);
    assert!(k.starts_with(TRUE) && k.contains("左 = 0、右 = 0"), "{k}");
    assert!(notes.contains("→ 3π") && notes.contains("→ −3π"), "{notes}");
    balances(&["S=⦃(r cos t,r sin t,r)∣0<=r<=1,0<=t<=2pi⦄", W], "S", "π");
    balances(&["phi(u,v)=(u,v,u v)", W], "phi([0,1]^(2))", "1");
    // 閉じた曲面: 縁の片は無い
    let (k, notes) = told(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄", w, &stokes("S", "")]);
    assert!(k.starts_with(TRUE) && notes.contains("縁の片は残りません"), "{k}\n{notes}");
}

/// 円環: 外は +4π、内は −a²π。穴はスライダーで 0 になる
#[test]
fn the_hole_of_an_annulus() {
    let m = "M=⦃(x,y)∣a^(2)<=x^(2)+y^(2)<=4⦄";
    let row = stokes("M", "");
    let (k, notes) = told_with(&[m, W, &row], &[("a", 1.0)]);
    assert!(k.starts_with(TRUE) && k.contains("左 = 3π、右 = 3π") && k.contains("a = 1"), "{k}");
    assert!(notes.contains("r = 2 → 4π") && notes.contains("r = 1 → −π"), "{notes}");
    let (k, notes) = told_with(&[m, W, &row], &[("a", 0.0)]);
    assert!(k.starts_with(TRUE) && k.contains("左 = 4π"), "{k}");
    assert!(notes.contains("1 点に縮んだ縁"), "{notes}");
    let (k, _) = told_with(&[m, W, &row], &[("a", 1.3)]);
    assert!(k.starts_with(TRUE) && k.contains("2.31π"), "{k}");
    // a = 3 では M が空: 両辺とも 0 で成り立つ（空と書く）。0 でない値との等式は偽
    let k = sheet(&[m, W, &row], &[("a", 3.0)]).kind(2);
    assert!(k.starts_with(TRUE) && k.contains("空"), "{k}");
    let k = sheet(&[m, W, "@intset((x,y),(x,y)∈M; {form})(d {omega}) =1"], &[("a", 3.0)]).kind(2);
    assert!(k.starts_with(FALSE), "{k}");
}

// ---- 定理が使えないとき ----

#[test]
fn reasons_the_theorem_does_not_apply() {
    let turn = "{omega}=((x dy-y dx)/(x^(2)+y^(2)))";
    // 穴の無い円板: 縁は 2π、中は 0。原点で決まらない
    let (k, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", turn, &stokes("D", "")]);
    assert!(k.starts_with(FALSE) && k.contains("左 = 2π、右 = 0"), "{k}");
    assert!(notes.contains("原点 (0, 0)") && notes.contains("定理は使えません"), "{notes}");
    // 穴があれば使える
    let (k, notes) = told(&["M=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", turn, &stokes("M", "")]);
    assert!(k.starts_with(TRUE) && notes.contains("定理が使えます") && notes.contains("→ −2π"), "{k}\n{notes}");
    // 決まらない点が原点でない・範囲の外にある
    let moved = "{omega}=(((x-1) dy-y dx)/((x-1)^(2)+y^(2)))";
    let (_, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", moved, &stokes("D", "")]);
    assert!(notes.contains("点 (1, 0)") && notes.contains("使えません"), "{notes}");
    let away = "{omega}=(((x-3) dy-y dx)/((x-3)^(2)+y^(2)))";
    let (k, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", away, &stokes("D", "")]);
    assert!(!k.starts_with(FALSE) && notes.contains("定理が使えます"), "{k}\n{notes}");
    // 縁の点を含まない範囲
    let (k, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<1⦄", W, &stokes("D", "")]);
    assert!(k.starts_with(TRUE) && notes.contains("縁の点を含まない"), "{k}\n{notes}");
    // 次数が合わない
    let e = error(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "{omega}=x dx∧dy", &stokes("D", "")]);
    assert!(e.contains("次元なので"), "{e}");
    // 右が dω でない
    let (_, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", W, &format!("{} = {}", over("∂(D)", "{omega}"), over("D", "2 dx∧dy"))]);
    assert!(notes.contains("d と同じでない"), "{notes}");
}

/// メビウスの帯: 切れ目の辺が、同じ向きに重なる。輪（ひねりなし）なら打ち消し合う
#[test]
fn a_moebius_band_has_no_orientation() {
    let band = "m(u,v)=((2+v cos(u/2))cos u,(2+v cos(u/2))sin u,v sin(u/2))";
    let (_, notes) = told(&[band, W, &stokes("m([0,2pi]×[-1,1])", "")]);
    assert!(notes.contains("向きが付かない"), "{notes}");
    let ring = "m(u,v)=((2+v)cos u,(2+v)sin u,v)";
    let (k, notes) = told(&[ring, W, &stokes("m([0,2pi]×[-1,1])", "")]);
    assert!(k.starts_with(TRUE) && !notes.contains("向きが付かない"), "{k}\n{notes}");
}

// ---- 開いた範囲の極限 ----

#[test]
fn ends_at_infinity_are_limits() {
    let line = |by: &str| format!("{} = {by}@lebint(ℝ; {{dx}}; f)(1)", over("∂(ℝ)", "f"));
    let (k, notes) = told(&["f(x)=arctan(x)", &line("")]);
    assert!(k.starts_with(TRUE) && k.contains("左 = π"), "{k}");
    assert!(notes.contains("x = ∞ → π/2") && notes.contains("x = −∞ → π/2") && notes.contains("極限"), "{notes}");
    assert!(told(&["f(x)=arctan(x)", &line("2 ")]).0.starts_with(FALSE));
    assert!(told(&["f(x)=((1)/(1+x^(2)))", &line("")]).0.contains("左 = 0"));
    // 半分だけ無限の帯: ω = e^{−x} y dy。x = 0 の辺から −1/2
    let w = "{omega}=e^(-x)y dy";
    let (k, notes) = told(&[w, &stokes("[0,∞)×[0,1]", "")]);
    assert!(k.starts_with(TRUE) && k.contains("左 = −1/2"), "{k}");
    assert!(notes.contains("x = ∞ → 0") && notes.contains("x = 0 → −1/2"), "{notes}");
    assert!(told(&[w, &stokes("[0,∞)×[0,1]", "-")]).0.starts_with(FALSE));
}

/// 値が無いときは、真とも偽とも言わず、理由を言う
#[test]
fn sides_without_a_value() {
    // 右の中身 −1/x² が x = 0 で決まらない
    let (k, notes) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "{omega}=((1)/(x)) dy", &stokes("D", "")]);
    assert!(k.starts_with("真か偽かを言えません") && k.contains("中身が決まらない"), "{k}");
    assert!(notes.contains("定理は使えません"), "{notes}");
    // 円 x² + y² = 1/2 の上で決まらない。回る向きの打ち消しで出る 0 を、値と言わない
    let (k, _) = told(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "{omega}=((1)/(x^(2)+y^(2)-1/2)) dy", &stokes("D", "")]);
    assert!(!k.starts_with(TRUE) && !k.starts_with(FALSE), "{k}");
    // 1/√x は、x = 0 で決まらなくても積分できる: ∫∫ y/√x = 1
    let (k, _) = told(&[&format!("{} = 1", over("P([0,1]^(2))", "((y)/(sqrt(x))) dx∧dy")), "P(u,v)=(u,v)"].iter().rev().copied().collect::<Vec<_>>());
    assert!(k.starts_with(TRUE), "{k}");
    // 折れるだけの係数 |x| は、値が出る（前の版も真）
    let k = sheet(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "{omega}=abs(x) dy", &stokes("D", "")], &[]).kind(2);
    assert!(k.starts_with(TRUE) || k.starts_with("真か偽か、数値では"), "{k}");
    // 遠くの辺の寄与が発散する
    let (k, _) = told(&[W, &stokes("[0,∞)×[0,1]", "")]);
    assert!(k.starts_with("真か偽かを言えません") && k.contains("発散"), "{k}");
    // 上半平面: y = 0 の線の寄与 ∫ e^{−x²} dx = √π だけが残る
    let (k, notes) = told(&["H=⦃(x,y)∣y>=0⦄", "{omega}=e^(-x^(2)-y) dx", &stokes("H", "")]);
    assert!(k.starts_with(TRUE) && k.contains("左 = √π"), "{k}\n{notes}");
}

/// 片に直せない範囲（4 次の曲線で囲んだ領域）の和は、範囲ごとの今までの積分の和
#[test]
fn sums_of_other_ranges_are_spread() {
    let (d, e) = ("D=⦃(x,y)∣x^(4)+y^(4)<=1⦄", "E=⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    let one = value(&[d, &over("D", "dx∧dy")], &[]).unwrap();
    assert!((one - 3.7081493546).abs() < 1e-6, "{one}");
    for (set, want) in [("2D", 2.0 * one), ("3D-E", 3.0 * one - PI), ("-D-2E", -one - 2.0 * PI)] {
        let v = value(&[d, e, &over(set, "dx∧dy")], &[]).unwrap_or_else(|e| panic!("{set}: {e}"));
        assert!((v - want).abs() < 1e-6, "{set}: {v} ≠ {want}");
    }
    assert!(error(&[C1, C2, W, "@lebint(C_1∪C_2; {dx}; {auto})({omega})"]).contains("C_1+C_2"));
}

/// 式のまま計算できない中身は、近い数でも真と言わない
#[test]
fn numbers_that_are_only_close_are_not_equal() {
    let w = "{omega}=e^(x^(2) y) dy";
    let (k, _) = told(&[w, &stokes("[0,1]×[0,1]", "")]);
    assert!(!k.starts_with(FALSE), "{k}");
    let (k, _) = told(&[w, &stokes("[0,1]×[0,1]", "2 ")]);
    assert!(k.starts_with(FALSE), "{k}");
}

/// ▶ で動くスライダーの半端な値でも、寄与の文に小数の桁を並べない（−3.5286400000000028π と出ていた）。きれいな値は式のまま
#[test]
fn contributions_of_a_moving_slider_are_rounded() {
    let rows = ["{omega}=x dy", "{gamma}_1(t)=(2cos t,2sin t)", "{gamma}_2(t)=(sqrt(b)cos t,sqrt(b)sin t)", "K={gamma}_1-2{gamma}_2", "@intset((x,y),(x,y)∈K;{form})({omega})"];
    let kind = |b: f64| {
        let scene = sheet(&rows, &[("b", b)]).over(rows.len() - 1);
        let labels: Vec<&str> = scene.labels.iter().map(|l| l.text.as_str()).collect();
        format!("{}\n{}", labels.join("\n"), scene.notes.join("\n"))
    };
    let whole = kind(1.0);
    assert!(whole.contains("4π") && whole.contains("−2π") && whole.contains("合計 +2π"), "{whole}");
    let part = kind(1.7643200000000014);
    assert!(part.contains("4π") && part.contains("−11.08") && part.contains("合計 +1.48"), "{part}");
    assert!(!part.split('.').skip(1).any(|t| t.bytes().take_while(u8::is_ascii_digit).count() > 10), "{part}");
}
