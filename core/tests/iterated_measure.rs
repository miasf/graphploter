//! 平面の測度・くり返しの積分・順番の入れ替え・測度の関係の否定（文書 41 の CG9）。値は手計算。文は `latexToText` の出力の形。
//!
//! 計算は `core/src/views/lebesgue/iterated.rs`

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

fn with(defs: &str) -> Sets {
    defs.split(" ; ").filter(|d| !d.is_empty()).fold(Sets::new(), |s, d| s.def(d))
}

fn exact(defs: &str, row: &str) -> String {
    let r = exact_eval(row, &defs.replace(" ; ", "\n"), "", &[], "", 0.0);
    if r.status() == 1 { r.latex() } else { format!("{}: {}", r.status(), r.reason()) }
}

#[track_caller]
fn values(defs: &str, rows: &[(&str, &str)]) {
    for (row, want) in rows {
        assert_eq!(exact(defs, row), *want, "{defs} ; {row}");
        with(defs).read(row).unwrap_or_else(|e| panic!("{defs} ; {row}: {e}"));
    }
}

/// 描く道の値
fn value(defs: &str, row: &str) -> f64 {
    let params = graph_core::eval::Params::new();
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&defs.replace(" ; ", "\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &params).unwrap_or_else(|e| panic!("{defs} ; {row}: {e}")).0
}

fn kind(defs: &str, row: &str) -> String {
    with(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn truths(defs: &str, yes: &[&str], no: &[&str]) {
    for (rows, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for row in rows {
            let k = kind(defs, row);
            assert!(k.starts_with(want), "{defs} ; {row}\n  {want} のはず: {k}");
        }
    }
}

const TWO: &str = "mu={lambda}+2{delta}_0 ; nu={lambda}+{delta}_1";

/// 中身に外の文字が残る積分は、その文字の式になる（前は、積む文字と取り違えて $\int xt\,d\lambda(t)=\frac13$ だった）
#[test]
fn the_other_letter_stays_a_letter() {
    values("", &[("@lebint([0,1]; {lambda}; t)(x t)", r"\frac{x}{2}"), ("@lebint([0,1]; {lambda}; t)(x-t)", r"x-\frac{1}{2}")]);
    // λ + 2δ_1: ∫(x − t)dμ = x − 1/2 + 2(x − 1)
    let d = "mu={lambda}+2{delta}_1";
    values(d, &[("@lebint([0,1]; mu; t)(x-t)", r"3x-\frac{5}{2}"), ("@lebint([0,1]; mu; t)(y t^(2))", r"\frac{7y}{3}")]);
    // 関数にして値を入れても、同じ
    for (f, at, want) in [
        ("F(x)=@lebint([0,1]; mu; t)(x t)", "F(3)", r"\frac{15}{2}"),
        ("F(s)=@lebint([0,1]; mu; t)(s t)", "F(3)", r"\frac{15}{2}"),
        ("F(y)=@lebint([0,1]; mu; x)(x+y)", "F(2)", r"\frac{17}{2}"),
        ("F(y)=@lebint([0,1]; mu; x)(x+y)", "@int(y,0,1)(F(y))", "4"),
        // 定義のまま: ∫ + 点の値
        ("F(x)=@int(t,0,1)(x t)+2 x", "F(3)", r"\frac{15}{2}"),
    ] {
        assert_eq!(exact(&format!("{d} ; {f}"), at), want, "{f} ; {at}");
    }
    // 増分 d⌊t⌋ の (0,2]: (x+1)+(x+2)
    assert_eq!(exact("f(x)=floor(x)", "@lebint((0,2]; @increment(t)(f(t)); t)(x+t)"), "2x+3");
}

/// 端が動く積分でも
#[test]
fn moving_ends_keep_the_other_letter() {
    let at = |defs: &str, x: f64| value(defs, &format!("F({x})"));
    let d = |m: &str, f: &str| format!("mu={m} ; F(x)=@lebint([0,x]; mu; t)({f})");
    for (m, f, x, want) in [
        // ∫_0^x (x−t)dt = x²/2
        ("{lambda}", "x-t", 2.0, 2.0),
        ("{lambda}", "x-t", 3.0, 4.5),
        // ∫_0^2 2t dt + 2·2·1
        ("{lambda}+2{delta}_1", "x t", 2.0, 8.0),
        // 点 1 に届かなければ、重みは入らない
        ("{lambda}+2{delta}_1", "x t", 0.5, 0.0625),
    ] {
        let v = at(&d(m, f), x);
        assert!((v - want).abs() < 1e-9, "{m} {f} x={x}: {v} ≠ {want}");
    }
}

/// くり返しの積分は、書いた順に計算する。∫∫(x+y)dμdν: 内側 1/2 + 3y、外側 1/2 + 3/2 + 7/2 = 11/2
#[test]
fn iterated_integrals_with_point_masses() {
    let a = "@lebint([0,1]; nu; y)(@lebint([0,1]; mu; x)(x+y))";
    let b = "@lebint([0,1]; mu; x)(@lebint([0,1]; nu; y)(x+y))";
    let whole = "@lebint([0,1]×[0,1]; mu × nu)(x+y)";
    for row in [a, b, whole] {
        assert!((value(TWO, row) - 5.5).abs() < 1e-9, "{row}");
    }
    truths(TWO, &[&format!("{a}={b}"), &format!("{a}={whole}"), &format!("{a}=11/2")], &[&format!("{a}=5"), &format!("{b}=6")]);
    // 積む順・文字の名前・3 重・数える測度・番号の列
    values("", &[("@lebint([0,1]; {lambda}; r)(@lebint([0,1]; {lambda}; s)(@lebint([0,1]; {lambda}; t)(r s t)))", r"\frac{1}{8}")]);
    values("mu={count}", &[("@lebint(⦃1,2,3⦄; mu; x)(@lebint([0,1]; {lambda}; y)(x y))", "3")]);
    // Σ2^{-n}((1+n) + 2(3+n)) = 7 + 6
    values("mu={delta}_1+2{delta}_3 ; nu=@sum(n,1,∞)(1/2^(n)) @pointmass(n)", &[("@lebint(ℝ; nu; y)(@lebint(ℝ; mu; x)(x+y))", "13")]);
    // dx と混ぜる
    values("mu={lambda}+2{delta}_0", &[("@int(y,0,1)(@lebint([0,1]; mu; x)(x+y))", "2"), ("@lebint([0,1]; mu; x)(@int(y,0,1)(x+y))", "2")]);
}

/// ∬|f| が有限でないときは、値が違うか、同じでも「入れ替えてよい」とは言わない
#[test]
fn swapping_needs_an_integrable_function() {
    let twice = |f: &str, a: &str, first: &str, second: &str| format!("@lebint({a}; {{lambda}}; {second})(@lebint({a}; {{lambda}}; {first})({f}))");
    let f = "(x-y)/((x+y)^(3))";
    let (p, q) = (twice(f, "[0,1]", "y", "x"), twice(f, "[0,1]", "x", "y"));
    values("", &[(&p, r"\frac{1}{2}"), (&q, r"-\frac{1}{2}")]);
    assert!(kind("", &p).contains("∬|f|"), "{}", kind("", &p));
    let k = kind("", &format!("{p}={q}"));
    assert!(k.starts_with("成り立たない（偽）") && k.contains("∬|f|"), "{k}");
    // 奇関数: どちらも 0 だが、∬|f| = ∞
    let g = "x y/((x^(2)+y^(2))^(2))";
    for row in [format!("{}={}", twice(g, "[-1,1]", "y", "x"), twice(g, "[-1,1]", "x", "y")), format!("@int(x,-1,1)(@int(y,-1,1)({g}))=@int(y,-1,1)(@int(x,-1,1)({g}))")] {
        let k = kind("", &row);
        assert!(k.starts_with("両辺の値は") && k.contains("∬|f| = ∞") && !k.contains("（真）"), "{row}: {k}");
    }
    // 有限なら、別々に計算して真
    let h = "x y^(2)";
    truths("", &[&format!("{}={}", twice(h, "[0,1]", "y", "x"), twice(h, "[0,1]", "x", "y"))], &[&format!("{}=2*{}", twice(h, "[0,1]", "y", "x"), twice(h, "[0,1]", "x", "y"))]);
}

/// 三角形の範囲
#[test]
fn ranges_that_move_with_the_outer_letter() {
    // ∫_0^1∫_0^y x dx dy = 1/6
    let a = "@lebint([0,1]; {lambda}; y)(@lebint([0,y]; {lambda}; x)(x))";
    let b = "@lebint([0,1]; {lambda}; x)(@lebint([x,1]; {lambda}; y)(x))";
    values("", &[(a, r"\frac{1}{6}"), (b, r"\frac{1}{6}")]);
    truths("", &[&format!("{a}={b}")], &[&format!("{a}=1/3")]);
}

/// 平面の密度と点の重み
#[test]
fn plane_measures() {
    let d = "mu(A)=@intset((x,y),(x,y)∈A; {d_A})(x+y)";
    values(d, &[("mu([0,1]×[0,1])", "1"), ("mu([0,1]×[0,2])", "3"), ("mu(⦃(x,y)∣x>=0,y>=0,x+y<=1⦄)", r"\frac{1}{3}")]);
    truths(d, &["mu([0,1]×[0,2])=3"], &["mu([0,1]×[0,2])=2"]);
    // 点の重みを足した集合の関数。短い書き方 μ = … と同じ
    let e = "mu(A)=@intset((x,y),(x,y)∈A; {d_A})(x+y)+3 @pointmass((1,1))(A)";
    values(e, &[("mu([0,1]×[0,1])", "4"), ("mu([0,1)×[0,1])", "1"), ("mu([0,2]×[0,2])", "11")]);
    let f = "mu={lambda}+3@pointmass((1,1))";
    values(f, &[("mu([0,1]×[0,1])", "4"), ("mu([0,1)×[0,1])", "1")]);
}

/// $\nu\not\ll\mu$・$\nu\not\perp\mu$
#[test]
fn denied_relations() {
    let d = "mu={lambda} ; nu={lambda}+3{delta}_1";
    truths(d, &["¬(@ll((nu),(mu)))", "@ll((mu),(nu))", "¬(nu ⟂ mu)"], &["¬(@ll((mu),(nu)))", "@ll((nu),(mu))", "nu ⟂ mu"]);
    truths("mu={lambda} ; nu=3{delta}_1", &["nu ⟂ mu"], &["¬(nu ⟂ mu)"]);
}
