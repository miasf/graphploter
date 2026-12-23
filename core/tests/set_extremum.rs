//! 最小・最大の開いた端（文書 26 の SN13）: 最小・最大が、内側か閉じた端で取られるか。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::eval_constant;
use sets::{openings, Sets};
use std::f64::consts::{E, PI};

fn value(src: &str) -> Result<f64, String> {
    graph_core::mesh::set_fixed_timing(true);
    eval_constant(src)
}

#[track_caller]
fn is(src: &str, want: f64) {
    let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!(v == want || (v - want).abs() <= 1e-9 * want.abs().max(1.0), "{src}: {v}（答えは {want}）");
}

/// 取られない: `bound` は文に出る下限・上限
#[track_caller]
fn none(src: &str, bound: &str) {
    let e = value(src).expect_err(src);
    let (word, side) = if src.contains("min") { ("最小値", "下限") } else { ("最大値", "上限") };
    let want = format!("{word}は無い（{side}は {bound}。");
    assert!(e.contains(&want), "{src}: {e}（答えは {want}）");
}

/// 上限・下限が ±∞: 線は引けないので、値を文で言う
#[track_caller]
fn endless(src: &str, want: &str) {
    let text = Sets::new().read(&format!("y={src}")).unwrap_or_else(|e| e);
    assert!(text.contains(want), "{src}: {text}");
}

/// 節の表（値）
#[test]
fn the_table() {
    none("@min(t∈(0,1)) t", "0");
    is("@inf(t∈(0,1)) t", 0.0);
    none("@max(t∈[0,1)) t", "1");
    is("@sup(t∈[0,1)) t", 1.0);
    is("@min(t∈(-1,2)) t^2", 0.0);
    none("@max(t∈(-1,2)) t^2", "4");
    is("@sup(t∈(-1,2)) t^2", 4.0);
    is("@min(t∈(0,1]) (1/t)", 1.0);
    endless("@sup(t∈(0,1]) (1/t)", "上限は ∞");
    none("@max(t∈(0,1]) (1/t)", "∞");
    is("@inf(t∈ℝ) e^t", 0.0);
    none("@min(t∈ℝ) e^t", "0");
    is("@min(t∈ℝ) (t^2-2t)", -1.0);
    is("@max(t∈ℝ) (t/(1+t^2))", 0.5);
    is("@min(t,0,1) t", 0.0);
}

/// 文の形（D10）
#[test]
fn the_sentence() {
    assert_eq!(value("@min(t∈(0,1)) t").unwrap_err(), "最小値は無い（下限は 0。取られない）");
    assert_eq!(value("@max(t∈(0,1]) (1/t)").unwrap_err(), "最大値は無い（上限は ∞。上に限りが無い）");
    // 画面の行でも同じ文
    assert!(Sets::new().error("y=@min(t∈(0,1)) t").contains("最小値は無い（下限は 0。取られない）"));
}

/// 不等式の中（節の表の終わりの 2 つと、その向きを替えたもの）
#[test]
fn inside_inequalities() {
    let s = Sets::new();
    s.member("⦃x∣@min(t∈(0,1)) (x+t)<1⦄", &[0.99, -3.0], &[1.0, 1.5]);
    s.member("⦃x∣@min(t∈(0,1)) (x+t)<=1⦄", &[0.99], &[1.0, 1.5]);
    s.member("⦃x∣@min(t,0,1) (x+t)<=1⦄", &[1.0, 0.5], &[1.01]);
    // ¬（min < 1）・¬（min ≤ 1）: どの t でも x + t ≥ 1・> 1
    s.member("⦃x∣@min(t∈(0,1)) (x+t)>=1⦄", &[1.0, 2.0], &[0.99]);
    s.member("⦃x∣@min(t∈(0,1)) (x+t)>1⦄", &[1.0, 2.0], &[0.99]);
    s.member("⦃x∣@max(t∈(0,1)) (x+t)>1⦄", &[0.01], &[0.0]);
    s.member("⦃x∣1>@min(t∈(0,1)) (x+t)⦄", &[0.99], &[1.0]);
    s.member("⦃x∣-1<@max(t∈(0,1)) (x-t)<=1⦄", &[0.0, 1.0], &[-1.0, 1.01]);
    // 最小に足した式・掛けた数・符号
    s.member("⦃x∣@min(t∈(0,1)) t+x<1⦄", &[0.99], &[1.0]);
    s.member("⦃x∣2@min(t∈(0,1)) t<x⦄", &[0.01], &[0.0]);
    s.member("⦃x∣-@min(t∈(0,1)) t>=x⦄", &[-0.01], &[0.0]);
    // 外の名前と同じ束縛の名前
    s.member("⦃x∣@min(x∈(0,1)) x<x⦄", &[0.01], &[0.0]);
    // 下限は、値として読む
    s.member("⦃x∣@inf(t∈(0,1)) t<=x⦄", &[0.0], &[-0.01]);
    s.same("⦃x∣@min(t∈(0,1)) (x+t)<1⦄", "⦃x∣x<1⦄");
    s.same("⦃x∣@min(t∈(0,1)) (x+t)<=1⦄", "⦃x∣x<1⦄");
    s.same("⦃x∣@min(t,0,1) (x+t)<=1⦄", "⦃x∣x<=1⦄");
    // 線分の近く: ∃ で正確に決まるので、「下限を描いている」とは言わない
    let k = s.read("@min(t∈(0,2)) ((x-t)^2+y^2)<=1").unwrap();
    assert!(!k.contains("確かめ") && !k.contains("近似"), "{k}");
    s.same("@min(t∈(0,2)) ((x-t)^2+y^2)<=1", "⦃(x,y)∣@exists(t∈(0,2)) (x-t)^2+y^2<=1⦄");
    // 平面の領域の行も、集合で書いたときと同じ
    s.same("@min(t∈(0,1)) (x+t)<y", "⦃(x,y)∣x<y⦄");
}

/// 端の開閉の 4 通り: 単調な式は、その側の端だけで決まる
#[test]
fn the_four_openings() {
    for (r, lo_open, hi_open) in openings("1", "3") {
        let (min, max) = (format!("@min(t∈{r}) t^3"), format!("@max(t∈{r}) t^3"));
        if lo_open { none(&min, "1") } else { is(&min, 1.0) }
        if hi_open { none(&max, "27") } else { is(&max, 27.0) }
        is(&min.replace("min", "inf"), 1.0);
        is(&max.replace("max", "sup"), 27.0);
    }
}

/// 束縛の名前を替えても同じ
#[test]
fn names() {
    for v in ["t", "s", "k", "y", "x", "a", "i"] {
        none(&format!("@min({v}∈(0,1)) ({v}^2+{v})"), "0");
        is(&format!("@max({v}∈(0,1)) ({v}(1-{v}))"), 0.25);
    }
    // 同じ名前のスライダーがあっても同じ
    assert!(Sets::new().slider("a", 3.0).error("y=@min(a∈(0,1)) a").contains("下限は 0"));
}

/// f を −f にすると最小と最大が入れ替わり、定数を足すと値も同じだけずれ、2 倍すると 2 倍になる
#[test]
fn negate_shift_scale() {
    is("@min(t∈(-1,2)) (t^2-2t)", -1.0);
    is("@max(t∈(-1,2)) (-(t^2-2t))", 1.0);
    is("@min(t∈(-1,2)) (t^2-2t+5)", 4.0);
    is("@min(t∈(-1,2)) (2(t^2-2t))", -2.0);
    none("@max(t∈(-1,2)) (t^2-2t)", "3");
    none("@min(t∈(-1,2)) (-(t^2-2t))", "−3");
    none("@max(t∈(-1,2)) (t^2-2t+5)", "8");
    // 値の幅がとても小さくても・大きくても
    none("@min(t∈(0,1)) (10^(-12) t)", "0");
    is("@max(t∈(0,1)) (10^(-12) t(1-t))", 0.25e-12);
    assert!((value("@max(t∈(0,1)) (10^(-12) t(1-t))").unwrap() / 0.25e-12 - 1.0).abs() < 1e-9);
    is("@min(t∈(0,1)) (10^9 (t-1/2)^2)", 0.0);
}

/// 2 か所で取られる・内側と開いた端が同じ高さ
#[test]
fn taken_twice() {
    is("@min(t∈(-2,2)) ((t^2-1)^2)", 0.0);
    none("@max(t∈(-2,2)) ((t^2-1)^2)", "9");
    // t²(3 − t) は t = 2 で 4、開いた端 −1 でも 4 に近づく: 内側で取られる
    is("@max(t∈(-1,3)) (t^2 (3-t))", 4.0);
    // 端の片方だけが閉じている: t² は −1 で取られる
    is("@max(t∈[-1,1)) t^2", 1.0);
    none("@max(t∈(-1,1)) t^2", "1");
}

/// 折れる関数・とぶ関数・端で値の無い関数・定数
#[test]
fn bent_and_undefined() {
    is("@min(t∈(-1,2)) abs(t)", 0.0);
    is("@max(t∈(0,3)) floor(t)", 2.0);
    // t − ⌊t⌋ は 1 に近づくだけ
    none("@max(t∈(0,3)) (t-floor(t))", "1");
    is("@min(t∈(0,3)) (t-floor(t))", 0.0);
    // 0 で値が無いが、極限はある
    none("@max(t∈(0,1)) (sin(t)/t)", "1");
    none("@min(t∈(0,1)) (t^2/(1-t))", "0");
    is("@min(t∈(0,1)) (t ln(t))", -1.0 / E);
    none("@max(t∈(0,1)) (t ln(t))", "0");
    none("@min(t∈(0,1]) ln(t)", "−∞");
    is("@max(t∈(0,1]) ln(t)", 0.0);
    is("@min(t∈(0,1)) 7", 7.0);
}

/// 無限の範囲
#[test]
fn infinite_ranges() {
    is("@min(t∈(0,∞)) (t+1/t)", 2.0);
    none("@max(t∈(0,∞)) (t+1/t)", "∞");
    none("@min(t∈(0,∞)) (1/t)", "0");
    is("@max(t∈[0,∞)) (t e^(-t))", 1.0 / E);
    is("@min(t∈[0,∞)) (t e^(-t))", 0.0);
    none("@min(t∈(0,∞)) (t e^(-t))", "0");
    none("@max(t∈ℝ) atan(t)", &format!("{:.6}", PI / 2.0));
    is("@max(t∈(-∞,0]) e^t", 1.0);
    none("@min(t∈ℝ) t^3", "−∞");
    endless("@inf(t∈ℝ) t^3", "下限は −∞");
}

/// 周期関数の ℝ での最大（1 周期で決まる）
#[test]
fn periodic() {
    is("@max(t∈ℝ) sin(t)", 1.0);
    is("@min(t∈(0,∞)) cos(3t)", -1.0);
    // sin t + sin 2t の最大は 1.7601725930…
    is("@max(t∈ℝ) (sin(t)+sin(2t))", 1.7601725930460869);
    is("@max(t∈(5,∞)) (sin(t)^2+3)", 4.0);
    none("@max(t∈ℝ) tan(t)", "∞");
    // 周期の比が無理数: 上限 2 は取られない。決められないので、断定しない
    let e = Sets::new().read("y=@max(t∈ℝ) (sin(t)+sin(2^(1/2) t))");
    let text = e.unwrap_or_else(|e| e);
    assert!(text.contains("確かめられていません") && !text.contains("最大値は無い"), "{text}");
}

/// スライダーを含む範囲・中身
#[test]
fn sliders() {
    let at = |a: f64, row: &str| Sets::new().slider("a", a).read(row);
    // t² − 2t の頂点 1 が範囲に入るかどうかで変わる
    let row = "y=@min(t∈(0,a)) (t^2-2t)";
    assert!(at(3.0, row).is_ok());
    assert!(at(0.5, row).unwrap_err().contains("最小値は無い（下限は −0.75。取られない）"));
    assert!(at(1.0, row).unwrap_err().contains("最小値は無い（下限は −1。取られない）"));
    assert!(at(-1.0, row).unwrap_err().contains("空"));
    let g = Sets::new().slider("a", 3.0).shape(row);
    assert!(g.ends.iter().all(|p| (p[1] + 1.0).abs() < 1e-6) && !g.ends.is_empty(), "{g:?}");
    // 中身のスライダー
    assert!(at(2.0, "y=@max(t∈(0,1)) (a t)").unwrap_err().contains("上限は 2。"));
    assert!(at(0.0, "y=@max(t∈(0,1)) (a t)").is_ok());
}

/// 座標を含む中身: t の項だけで決まるなら、どの x でも同じに決まる。決められなければ、断定せずに書く
#[test]
fn with_coordinates() {
    let s = Sets::new();
    let e = s.error("y=@min(t∈(0,1)) (x+t)");
    assert!(e.contains("最小値は無い") && e.contains("取られない"), "{e}");
    s.same("y=@inf(t∈(0,1)) (x+t)", "y=x");
    s.same("y=@min(t∈(-1,2)) (x+t^2)", "y=x");
    s.same("y=@min(t∈ℝ) (t^2-2x t)", "y=-x^2");
    let k = s.read("y=@min(t∈(0,1)) (x t)").unwrap();
    // 最小が取られるのは x = 0 だけ（文書 33 の TI9）
    assert!(k.contains("x ≠ 0 では最小の元が無い"), "{k}");
    // 閉じた範囲には何も足さない
    let k = s.read("y=@min(t,0,1) (x t)").unwrap();
    assert!(!k.contains("元が無い") && !k.contains("等分"), "{k}");
    // 無限の範囲で、x ごとに変わる最小は、黙って違う図を出さない
    assert!(s.error("y=@max(t∈ℝ) (x t-e^t)").contains("有限の範囲"));
}

/// 名前を並べた最小は、組で決まる
#[test]
fn two_names() {
    none("@min(s∈(0,1)) @min(t∈(0,1)) (s-t)", "−1");
    is("@inf(s∈(0,1)) @inf(t∈(0,1)) (s-t)", -1.0);
    is("@min(s∈(-1,1)) @min(t∈(-1,1)) (s^2+t^2)", 0.0);
    is("@min(s,0,1) @min(t,0,1) (s-t)", -1.0);
}

/// 関数の定義を通しても同じ
#[test]
fn through_definitions() {
    let s = Sets::new().def("f(x)=x^2-2x");
    assert!(s.error("y=@max(t∈(0,3)) f(t)").contains("上限は 3。取られない"));
    let g = s.shape("y=@min(t∈(0,3)) f(t)");
    assert!(g.ends.iter().all(|p| (p[1] + 1.0).abs() < 1e-6) && !g.ends.is_empty(), "{g:?}");
}

/// 下限・上限の不等式。上限が ∞ でも、どの x も入る
#[test]
fn bounds_inside_inequalities() {
    let s = Sets::new();
    s.member("⦃x∣@inf(t∈(0,1)) (x+t)<1⦄", &[0.99], &[1.0]);
    s.member("⦃x∣@inf(t∈(0,1)) (x+t)<=1⦄", &[0.99, 1.0], &[1.01]);
    s.member("⦃x∣@inf(t∈(0,1)) (x+t)>=1⦄", &[1.0], &[0.99]);
    s.member("⦃x∣@inf(t∈(0,1)) (x+t)>1⦄", &[1.01], &[1.0]);

    // 値が決まる式は、∃ の等分点の近似でなく値で（16 等分では 1/t は 16 まで）
    for row in ["⦃x∣x<@max(t∈(0,1]) (1/t)⦄", "⦃x∣x<@sup(t∈(0,1]) (1/t)⦄"] {
        s.same(row, "⦃x∣x<∞⦄");
    }
    s.member("⦃x∣x<=@max(t∈(0,1)) t⦄", &[0.99], &[1.0]);
    s.same("y>@min(t∈(0,1)) (x+t^2-t)", "y>x-1/4");
}

/// 場合分けの条件でも、不等式の中の最小は下限で読む
#[test]
fn inside_cases() {
    let s = Sets::new();
    s.same("y=@cases(2,@min(t∈(0,1)) (x+t)<1;0)", "y=@cases(2,x<1;0)");
    s.same("y=@cases(2,-1<@max(t∈(0,1)) (x+t);0)", "y=@cases(2,x>-2;0)");
    assert!(s.error("y=@cases(2,@min(t∈(0,1)) (x+t)<=1;0)").contains("最小値は無い"));
}

/// 3 次式の全部の端の開閉: 最大は、内側の極大か、閉じた端で取られるときだけある
#[test]
fn cubics() {
    for (b, c) in [(0, -3), (-3, 0), (1, 1), (-1, -5), (2, 0), (0, 0), (3, 3)] {
        let f = |t: f64| t.powi(3) + b as f64 * t * t + c as f64 * t;
        // f′ = 3t² + 2bt + c の、符号の変わる根
        let disc = (4 * b * b - 12 * c) as f64;
        let roots: Vec<f64> = if disc > 0.0 { [-1.0, 1.0].map(|s| (-2.0 * b as f64 + s * disc.sqrt()) / 6.0).to_vec() } else { vec![] };
        for (lo, hi) in [(-2, 2), (-1, 3), (0, 1), (-3, -1)] {
            for (r, lo_open, hi_open) in openings(&lo.to_string(), &hi.to_string()) {
                let (a, z) = (lo as f64, hi as f64);
                let inside: Vec<f64> = roots.iter().copied().filter(|t| a < *t && *t < z).collect();
                let top = |v: &[f64]| v.iter().map(|&t| f(t)).fold(f64::NEG_INFINITY, f64::max);
                let ends: Vec<f64> = [(a, lo_open), (z, hi_open)].iter().filter(|e| !e.1).map(|e| e.0).collect();
                let (all, taken) = (top(&[&inside[..], &[a, z]].concat()), top(&[&inside[..], &ends].concat()));
                let body = format!("(t^3+({b})t^2+({c})t)");
                // 閉じた範囲も、集合で書いた頭で読む
                let src = format!("@max(t∈{r}) {body}");
                if taken >= all - 1e-9 {
                    is(&src, all);
                } else {
                    assert!(value(&src).is_err_and(|e| e.contains("最大値は無い")), "{src}: {:?}（上限 {all} は取られない）", value(&src));
                }
                is(&format!("@sup(t∈{r}) {body}"), all);
            }
        }
    }
}

/// 数だけの主張の行
#[test]
fn claims() {
    let s = Sets::new();
    for (row, holds) in [
        ("@inf(t∈(0,1)) t=0", true),
        ("@sup(t∈[0,1)) t=1", true),
        ("@inf(t∈(0,1)) t=1", false),
        ("@min(t∈(0,1)) t<1", true),
        ("@min(t∈(0,1)) t<0", false),
        ("@min(t∈(0,1)) t>=0", true),
        ("-3<@sup(t∈(0,1]) (1/t)", true),
        ("@min(t∈ℝ) (t^2-2t)=-1", true),
    ] {
        let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.contains(if holds { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
    // 無い最小値は、何とも等しくない。どちらとも言わずに、無いと知らせる
    assert!(s.error("@min(t∈(0,1)) t=0").contains("最小値は無い（下限は 0。取られない）"));
}
