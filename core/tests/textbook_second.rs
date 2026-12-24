//! 教科書の式の残りの組 2（文書 33）: 数列の値の上限・端の振動する集合の極限・条件つきの値域・整数の条件・微分方程式の範囲・点の並びの名前・双曲円。
//! 答えはどれも手計算。式は計算エンジンの文（保存した行の文と、新しく打った行の文の両方）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const E: f64 = std::f64::consts::E;

/// 行の種類の文が `want` を全部含み、`never` をどれも含まない
#[track_caller]
fn says(s: &Sets, row: &str, want: &[&str], never: &[&str]) {
    let kind = s.read(row).unwrap_or_else(|e| panic!("{row} が誤り: {e}"));
    for w in want {
        assert!(kind.contains(w), "{row}: 「{w}」が無い: {kind}");
    }
    for w in never {
        assert!(!kind.contains(w), "{row}: 「{w}」がある: {kind}");
    }
}

/// 上限・下限の行（点 1 つ）の値。無ければ None
fn point(s: &Sets, row: &str) -> Option<f64> {
    s.shape(row).points.first().map(|p| p[0])
}

// ---- 1. 数列の値の上限・下限 ----

/// 値と、集合に入るか（番号の全部についての証明なので、「判定できません」も近似の注も出ない）
#[test]
fn extremes_of_terms_are_proved() {
    let s = Sets::new();
    for (row, value, inside) in [
        // 増えていって e に近づく。取らない
        ("@supof(⦃(1+((1)/(n)))^(n)∣n∈ℕ⦄)", E, false),
        ("@infof(⦃(1+((1)/(n)))^(n)∣n∈ℕ⦄)", 2.0, true),
        // (1 + 1/k)^{k+1} は e へ減る
        ("@infof(⦃(1+((1)/(k)))^(k+1)∣k∈ℕ⦄)", E, false),
        ("@supof(⦃(1+((1)/(k)))^(k+1)∣k∈ℕ⦄)", 4.0, true),
        ("@infof(⦃((1)/(n))-((1)/(m))∣n,m∈ℕ⦄)", -1.0, false),
        ("@supof(⦃((1)/(p))-((1)/(q))∣p,q∈ℕ⦄)", 1.0, false),
        ("@supof(⦃((1)/(p))+((1)/(q))∣p,q∈ℕ⦄)", 2.0, true),
        ("@supof(⦃((n)/(n+1))∣n∈ℕ⦄)", 1.0, false),
        ("@infof(⦃((n)/(n+1))∣n∈ℕ⦄)", 0.5, true),
        // π は無理数: sin n は [−1, 1] に詰まり、1 になる番号は無い
        ("@supof(⦃sin n∣n∈ℕ⦄)", 1.0, false),
        ("@infof(⦃sin n∣n∈ℕ⦄)", -1.0, false),
        ("@supof(⦃cos k∣k∈ℕ⦄)", 1.0, false),
        // n = 0 で cos 0 = 1
        ("@supof(⦃cos k∣k∈ℤ⦄)", 1.0, true),
        ("@infof(⦃cos k∣k∈ℤ⦄)", -1.0, false),
        ("@infof(⦃abs( sin n)∣n∈ℤ⦄)", 0.0, true),
        ("@infof(⦃abs( sin n)∣n∈ℕ⦄)", 0.0, false),
        ("@supof(⦃3-2 sin n∣n∈ℕ⦄)", 5.0, false),
        // 周期 6: sin(π/3) = √3/2
        ("@supof(⦃ sin ((n pi)/(3))∣n∈ℕ⦄)", 0.8660254037844386, true),
        ("@supof(⦃ sin ( sqrt(2) pi n)∣n∈ℕ⦄)", 1.0, false),
        ("@supof(⦃((n)/(2^(n)))∣n∈ℕ⦄)", 0.5, true),
        ("@infof(⦃((n)/(2^(n)))∣n∈ℕ⦄)", 0.0, false),
        // ⁿ√n は n = 3 で最大
        ("@supof(⦃n^(1/n)∣n∈ℕ⦄)", 1.4422495703074083, true),
        ("@infof(⦃n^(1/n)∣n∈ℕ⦄)", 1.0, true),
        ("@infof(⦃((n!)/(n^(n)))∣n∈ℕ⦄)", 0.0, false),
        ("@supof(⦃((n!)/(n^(n)))∣n∈ℕ⦄)", 1.0, true),
        ("@supof(⦃((m)/(m+n))∣m,n∈ℕ⦄)", 1.0, false),
        ("@infof(⦃((m)/(m+n))∣m,n∈ℕ⦄)", 0.0, false),
        ("@supof(⦃(-1)^(n)((n)/(n+1))∣n∈ℕ⦄)", 1.0, false),
        ("@infof(⦃(-1)^(n)(1+((1)/(n)))∣n∈ℕ⦄)", -2.0, true),
        ("@supof(⦃((n)/(n+1)) sin n∣n∈ℕ⦄)", 1.0, false),
        ("@supof(⦃((1)/(n))∣n∈ℕ, n>=3⦄)", 1.0 / 3.0, true),
    ] {
        let got = point(&s, row).unwrap_or_else(|| panic!("{row} の点が無い"));
        assert!((got - value).abs() < 1e-6, "{row}: {got} は {value} でない");
        let word = if row.starts_with("@sup") { "max S" } else { "min S" };
        let (want, never) = if inside { (format!("{word} "), format!("{word} は無い")) } else { (format!("{word} は無い"), format!("{word} =")) };
        says(&s, row, &[&want], &[&never, "判定できません", "決められません", "4096"]);
    }
}

/// 名前を付けた集合・スライダー・名前の付いた数列でも同じ
#[test]
fn extremes_of_named_terms() {
    let s = Sets::new().def("S=⦃(1+((1)/(n)))^(n)∣n∈ℕ⦄");
    says(&s, "@supof(S)", &["= e ≈ 2.718282", "max S は無い"], &["4096"]);
    let s = Sets::new().def("a_(n)=((n-1)/(n))");
    assert_eq!(point(&s, "@supof(⦃a_(n)∣n∈ℕ⦄)"), Some(1.0));
    // (1 + a/n)ⁿ → eᵃ
    let s = Sets::new().slider("a", 2.0);
    let v = point(&s, "@supof(⦃(1+((a)/(n)))^(n)∣n∈ℕ⦄)").unwrap();
    assert!((v - E * E).abs() < 1e-5, "{v}");
}

/// 有界でないものは「無い」。決められないものは、調べた個数とその中の最大だけを言う
#[test]
fn undecided_terms_only_tell_what_was_checked() {
    let s = Sets::new();
    says(&s, "@supof(⦃((m)/(n))∣m,n∈ℕ⦄)", &["上に有界でない"], &["決められません"]);
    says(&s, "@supof(⦃n sin (((n pi)/(2)))∣n∈ℕ⦄)", &["上に有界でない"], &["決められません"]);
    for row in ["@supof(⦃ sin (n^(2))∣n∈ℕ⦄)", "@supof(⦃ sin n+ sin ( sqrt(2)n)∣n∈ℕ⦄)"] {
        says(&s, row, &["決められません", "n = 1〜4096 の 4096 個を調べた中では、いちばん大きいのは"], &["sup S =", "sup S ≈", "max S ="]);
    }
}

// ---- 2. 端が振動する集合の極限 ----

fn swinging(body: &str) -> [Sets; 2] {
    // 保存した行と、新しく打った行
    [Sets::new().def(&format!("A_(n)={body}")), Sets::new().def(&format!("A_(n)=({body})"))]
}

#[test]
fn limits_of_turning_ends() {
    for s in swinging("[0,2+ sin ((n pi)/(2))]") {
        // 端は 3, 2, 1, 2, … と回る
        s.same_at("@limsup(n,∞) A_(n)", "⦃x∣0<=x<=3⦄", &[-0.1, 0.0, 1.0, 1.5, 2.0, 2.5, 3.0, 3.1]);
        s.same_at("@liminf(n,∞) A_(n)", "⦃x∣0<=x<=1⦄", &[-0.1, 0.0, 0.5, 1.0, 1.01, 2.0, 3.0]);
        let e = s.error("@lim(n,∞) A_(n)");
        assert!(e.contains("極限はありません") && e.contains("[0,3]") && e.contains("[0,1]"), "{e}");
    }
    // 開いた端・下の端・余り・別の名前
    for s in swinging("(cos (n pi),5)") {
        s.same_at("@limsup(n,∞) A_(n)∩ℝ", "⦃x∣-1<x<5⦄", &[-1.0, -0.9, 0.0, 1.0, 4.9, 5.0]);
        s.same_at("@liminf(n,∞) A_(n)∩ℝ", "⦃x∣1<x<5⦄", &[-0.9, 0.9, 1.0, 1.1, 4.9, 5.0]);
    }
    let s = Sets::new().def("B_(k)=[0,1+ mod(k,3)]");
    s.same_at("@limsup(k,∞) B_(k)", "⦃x∣0<=x<=3⦄", &[0.0, 1.0, 2.5, 3.0, 3.1]);
    s.same_at("@liminf(k,∞) B_(k)", "⦃x∣0<=x<=1⦄", &[0.0, 1.0, 1.5, 3.0]);
}

/// 端の値が詰まるもの: 上極限の端は取らず、下極限の端は（もとが開いた端でも）入る
#[test]
fn limits_of_dense_ends() {
    for s in swinging("[0,2+ sin n]") {
        s.same_at("@limsup(n,∞) A_(n)", "⦃x∣0<=x<3⦄", &["-1/10", "0", "1", "2", "29/10", "3", "31/10"]);
        s.same_at("@liminf(n,∞) A_(n)", "⦃x∣0<=x<=1⦄", &["-1/10", "0", "1/2", "1", "11/10", "3"]);
        let e = s.error("@lim(n,∞) A_(n)");
        assert!(e.contains("極限はありません"), "{e}");
    }
    // 平面の点の集合の条件の中でも（前は、収束する端の列でも「決められません」だった）
    let s = Sets::new().def("A_(n)=[0,2+ sin n]").def("P= @limsup(n,∞) A_(n)");
    for row in ["⦃(x,0.6)∣x∈ @limsup(n,∞) A_(n)⦄", "⦃(x,0.6)∣x∈P⦄"] {
        assert!((s.shape(row).solid - 3.0).abs() < 1e-3, "{row}: {}", s.shape(row).solid);
    }
    let s = Sets::new().def("A_(n)=[ cos n,4]");
    s.same_at("@limsup(n,∞) A_(n)", "⦃x∣-1<x<=4⦄", &["-1", "-9/10", "0", "1", "4", "5"]);
    s.same_at("@liminf(n,∞) A_(n)", "⦃x∣1<=x<=4⦄", &["-1", "9/10", "1", "4", "5"]);
    // 両端がいっしょに動く
    let s = Sets::new().def("A_(n)=[ sin n,2+ sin n]");
    s.same_at("@limsup(n,∞) A_(n)", "⦃x∣-1<x<3⦄", &["-1", "-9/10", "1", "29/10", "3"]);
    s.same_at("@liminf(n,∞) A_(n)", "⦃1⦄", &["0", "9/10", "1", "11/10"]);
    // 幅も動くものは、端の値の順番が決まらないので答えない
    let s = Sets::new().def("A_(n)=[0,2+ sin n+((1)/(n))]");
    assert!(s.error("@limsup(n,∞) A_(n)").contains("決められません"));
    let s = Sets::new().def("A_(n)=[0,2+ sin (n^(2))]");
    assert!(s.error("@limsup(n,∞) A_(n)").contains("決められません"));
}

// ---- 3. 条件つきの値域 ----

/// 描いた折れ線の並び（平面）
fn polylines(s: &Sets, row: &str) -> Vec<Vec<(f64, f64)>> {
    let p = s.mesh(row).positions();
    let all: Vec<(f64, f64)> = p.chunks_exact(3).map(|p| (f64::from(p[0]), f64::from(p[1]))).collect();
    all.split(|p| !p.0.is_finite() || !p.1.is_finite()).filter(|r| r.len() > 1).map(<[_]>::to_vec).collect()
}

/// 曲線の、横が x の所の高さ（全部）
fn heights(s: &Sets, row: &str, x: f64) -> Vec<f64> {
    let mut out: Vec<f64> = polylines(s, row)
        .iter()
        .flat_map(|l| l.windows(2))
        .filter_map(|w| {
            let t = (x - w[0].0) / (w[1].0 - w[0].0);
            (w[0].0 != w[1].0 && (0.0..=1.0).contains(&t)).then(|| w[0].1 + t * (w[1].1 - w[0].1))
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    out
}

#[test]
fn ranges_under_a_cubic_condition() {
    let s = Sets::new();
    // t³ − t ≤ x のいちばん大きい t は、いちばん大きい根: x = 0 で 1、x = 6 で 2、x = −6 で −2（根は 1 つ）
    let far = Sets::new().half(8.0);
    for row in ["y= max ⦃t∣t^(3)-t<=x⦄", "y= @supof(⦃t∣t^(3)-t<=x⦄)", "y= max ⦃s∣x>=s^(3)-s⦄"] {
        for (x, want) in [(0.0, 1.0), (6.0, 2.0), (-6.0, -2.0)] {
            let got = heights(&far, row, x);
            assert!(got.len() == 1 && (got[0] - want).abs() < 2e-2, "{row} x = {x}: {got:?}");
        }
    }
    // 下の側は、t → −∞ でも成り立つので、どこにも無い
    let e = s.error("y= min ⦃t∣t^(3)-t<=x⦄");
    assert!(e.contains("有界でない"), "{e}");
    // 4 次: t⁴ − t² ≤ x。x < −1/4 では空。x = 12 で t = 2
    let row = "y= max ⦃t∣t^(4)-t^(2)<=x⦄";
    let got = heights(&Sets::new().half(14.0), row, 12.0);
    assert!(got.len() == 1 && (got[0] - 2.0).abs() < 2e-2, "{got:?}");
    assert!(heights(&s, row, -1.0).is_empty());
    let e = s.error("y= max ⦃t∣t^(3)-t>=x⦄");
    assert!(e.contains("有界でない"), "{e}");
}

/// 周期的な条件は、空か有界でないか。範囲を書けば描ける
#[test]
fn periodic_conditions_have_no_maximum() {
    let s = Sets::new();
    let e = s.error("y= max ⦃t∣ sin t<=x⦄");
    assert!(e.contains("周期的") && e.contains("有界でない"), "{e}");
    // t + 3 は [0, 3] で x ≤ 3 まで
    assert!(s.read("y= max ⦃t∣t∈[0,6], sin t<=x⦄").is_ok());
}

// ---- 5. 整数の条件 ----

/// 有限集合の点（数直線）
#[track_caller]
fn integers(s: &Sets, row: &str, want: &[f64]) {
    let mut got: Vec<f64> = s.shape(row).points.iter().map(|p| p[0]).collect();
    got.sort_by(f64::total_cmp);
    assert_eq!(got, want, "{row}");
}

#[test]
fn divisors_from_the_definition() {
    let s = Sets::new().half(15.0);
    integers(&s, "⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 7=dk)⦄", &[-7.0, -1.0, 1.0, 7.0]);
    integers(&s, "⦃d∣(d∈ℕ)∧(@exists(k∈ℤ) 7=dk)⦄", &[1.0, 7.0]);
    integers(&s, "⦃d∣(d∈ℤ)∧(@exists(k∈ℕ) 7=dk)⦄", &[1.0, 7.0]);
    integers(&s, "⦃m∣(m∈ℤ)∧(@exists(q∈ℤ) mq=-12)⦄", &[-12.0, -6.0, -4.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 4.0, 6.0, 12.0]);
    // 因子が 1 次式: d(2k + 1) = 12 → d = ±12, ±4
    integers(&s, "⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 12=d(2k+1))⦄", &[-12.0, -4.0, 4.0, 12.0]);
    integers(&s, "⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 10=d^(2)k)⦄", &[-1.0, 1.0]);
    integers(&s, "⦃d∣(d∈ℤ)∧(((6)/(d))∈ℤ)⦄", &[-6.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 6.0]);
    // スライダーの数
    integers(&Sets::new().half(15.0).slider("n", 9.0), "⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) n=dk)⦄", &[-9.0, -3.0, -1.0, 1.0, 3.0, 9.0]);
    says(&s, "⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 7=dk)⦄", &["有限集合（4 個: −7, −1, 1, 7）"], &["近似", "入っていない"]);
    assert_eq!(s.mesh("abs(⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 7=dk)⦄)").values()[5], 4.0);
    // 解の無いもの: 7 = 2dk
    assert!(s.shape("⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 7=2dk)⦄").points.is_empty());
}

/// 0 = dk は、k = 0 でどの d でも成り立つ
#[test]
fn zero_is_a_multiple_of_every_integer() {
    let s = Sets::new();
    let got: Vec<f64> = s.shape("⦃d∣(d∈ℤ)∧(@exists(k∈ℤ) 0=dk)⦄").points.iter().map(|p| p[0]).filter(|x| x.abs() < 4.5).collect();
    assert_eq!(got.len(), 9, "{got:?}");
}

// ---- 6. 微分方程式の範囲 ----

/// 解曲線（点のいちばん多い線。傾きの場の短い線を除く）の横の範囲と、端の高さ
fn run(s: &Sets, row: &str) -> (f64, f64, f64, f64) {
    let lines = polylines(s, row);
    let best = lines.iter().max_by_key(|l| l.len()).unwrap_or_else(|| panic!("{row} の線が無い"));
    let (a, b) = (best[0], best[best.len() - 1]);
    if a.0 < b.0 { (a.0, b.0, a.1, b.1) } else { (b.0, a.0, b.1, a.1) }
}

#[test]
fn a_written_range_cuts_the_solution() {
    let s = Sets::new();
    // y' = x − y, y(0) = 1: y = x − 1 + 2e^{−x}
    let y = |x: f64| x - 1.0 + 2.0 * (-x).exp();
    for row in ["y'=x-y, y(0)=1, 0<=x<=3", "y'=x-y,y(0)=1,x∈[0,3]", "y'=x-y, 3>=x>=0, y(0)=1", "y'=x-y, y(0)=1, x>=0, x<=3"] {
        let (a, b, ya, yb) = run(&s, row);
        assert!((a - 0.0).abs() < 1e-6 && (b - 3.0).abs() < 1e-6, "{row}: {a}〜{b}");
        assert!((ya - y(0.0)).abs() < 1e-5 && (yb - y(3.0)).abs() < 1e-5, "{row}: {ya} {yb}");
    }
    // 片側だけ・始まりが範囲の外（0 から解いて、1 から描く）
    let (a, b, ya, _) = run(&s, "y'=x-y, y(0)=1, x>=1");
    assert!((a - 1.0).abs() < 1e-6 && b > 4.9 && (ya - y(1.0)).abs() < 1e-4, "{a}〜{b} {ya}");
    // 条件を書かなければ、範囲の始まりから（既定の値 1）
    let (a, _, ya, _) = run(&s, "y'=x-y, 1<=x<=3");
    assert!((a - 1.0).abs() < 1e-6 && (ya - 1.0).abs() < 1e-6, "{a} {ya}");
    // 範囲が無ければ、今までどおり見えている所の全部
    let (a, b, ..) = run(&s, "y'=x-y, y(0)=1");
    assert!(a < 0.0 && b > 4.9, "{a}〜{b}");
}

#[test]
fn ranges_of_other_equations() {
    let s = Sets::new();
    // 連立は t の範囲: 単位円を半周
    let m = s.mesh("x'=-y, y'=x, x(0)=1, y(0)=0, 0<=t<= pi");
    let low = m.positions().chunks_exact(3).map(|p| p[1]).filter(|y| y.is_finite()).fold(f32::INFINITY, f32::min);
    assert!(low > -1e-3, "下の半分まで描いた: {low}");
    // 2 階・スライダーの端
    let s = Sets::new().slider("b", 2.0);
    let (a, b, ..) = run(&s, "y''=-y, y(0)=0, y'(0)=1, 0<=x<=b");
    assert!(a.abs() < 1e-6 && (b - 2.0).abs() < 1e-6, "{a}〜{b}");
    // 違う文字の範囲・空の範囲
    let e = s.error("y'=x-y, 0<=y<=3");
    assert!(e.contains("独立変数 x"), "{e}");
    let e = s.error("y'=x-y, 3<=x<=0");
    assert!(e.contains("空"), "{e}");
}

// ---- 7. 点の並びの名前 ----

#[test]
fn two_named_points_are_a_list() {
    for list in ["L=[A,B]", "L=⦃x∣x∈([A,B])⦄"] {
        let s = Sets::new().def("A=(0,0)").def("B=(2,1)").def(list);
        says(&s, list, &["点の並び（2 個）"], &["誤り"]);
        for (row, want) in [("L_1", (0.0, 0.0)), ("L_2", (2.0, 1.0)), ("L_2+(1,1)", (3.0, 2.0))] {
            let m = s.mesh(row);
            let p = m.positions();
            assert!((f64::from(p[0]) - want.0).abs() < 0.2 && (f64::from(p[1]) - want.1).abs() < 0.2, "{row}: {:?}", &p[..3]);
        }
        let v = s.mesh("{length} (L)").values();
        assert!(v.len() == 7 && v[5] == 2.0, "{v:?}");
        // 線で結ぶ
        assert_eq!(s.shape(list).solid, 0.0);
        let on = s.set("pointline=true");
        assert!((on.shape(list).solid - 5f64.sqrt()).abs() < 1e-6, "{:?}", on.shape(list));
    }
    // 数の区間は、今のまま
    for (a, b) in [(1.0, 3.0), (-2.0, 0.5)] {
        let s = Sets::new().slider("a", a).slider("b", b).def("L=⦃x∣x∈([a,b])⦄");
        let v = s.mesh("{length} (L)").values();
        assert!(v.len() == 7 && (v[5] - (b - a)).abs() < 1e-9, "{v:?}");
        s.member("L", &[a, b], &[a - 0.1, b + 0.1]);
    }
}

// ---- 8. 双曲円 ----

/// 双曲円は、ふつうの円でもある: 中心 0・半径 r なら、原点からの距離 tanh(r/2)
#[test]
fn hyperbolic_circles_are_unchanged() {
    let s = Sets::new();
    for (row, center, radius) in [
        ("⦃z∣(z∈ℂ)∧(@hdist (0,z)=1)⦄", (0.0, 0.0), 0.5f64.tanh()),
        // 中心 c = 1/2・半径 r の双曲円の、実軸の端は (c ± t)/(1 ± ct)、t = tanh(r/2)
        ("⦃z∣(z∈ℂ)∧(@hdist (0.5,z)=1)⦄", {
            let t = 0.5f64.tanh();
            let (p, q) = ((0.5 + t) / (1.0 + 0.5 * t), (0.5 - t) / (1.0 - 0.5 * t));
            ((p + q) / 2.0, 0.0)
        }, {
            let t = 0.5f64.tanh();
            let (p, q) = ((0.5 + t) / (1.0 + 0.5 * t), (0.5 - t) / (1.0 - 0.5 * t));
            (p - q) / 2.0
        }),
    ] {
        let m = s.mesh(row);
        let p = m.positions();
        let far: Vec<f64> = p.chunks_exact(3).map(|p| (f64::from(p[0]) - center.0).hypot(f64::from(p[1]) - center.1)).filter(|d| d.is_finite()).collect();
        assert!(far.len() > 50 && far.iter().all(|d| (d - radius).abs() < 1e-3), "{row}: {} 点 {:?}", far.len(), far.iter().copied().fold(0.0, f64::max));
    }
}

// ---- 4. 自作の測度・積分・確率を包み直す ----

/// 行の数の値
#[track_caller]
fn value(rows: &[&str]) -> f64 {
    let (row, defs) = rows.split_last().unwrap();
    let s = defs.iter().fold(Sets::new(), |s, d| s.def(d));
    if let Err(e) = s.read(row) {
        panic!("{rows:?} が誤り: {e}");
    }
    let v = s.mesh(row).values();
    assert!(v.len() == 7, "{rows:?} が数 1 つでない: {v:?}");
    v[5]
}

/// 名前・密度・集合を替えた 40 行ほど（`data/wrapped_definitions.txt`。1 行に「定義;;…;;式 ⇒ 値」）。値は手計算
#[test]
fn wrapped_definitions_keep_their_values() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for l in include_str!("data/wrapped_definitions.txt").lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let (rows, want) = l.split_once(" ⇒ ").unwrap();
        let rows: Vec<&str> = rows.split(";;").collect();
        let want: f64 = want.trim().parse().unwrap();
        count += 1;
        let got = std::panic::catch_unwind(|| value(&rows)).unwrap_or(f64::NAN);
        if !((got - want).abs() < 1e-6) {
            wrong.push(format!("{l} → {got}"));
        }
    }
    assert!(count >= 40 && wrong.is_empty(), "{count} 行のうち {} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 数の文字を掛けただけの式は、今までどおり積（h(x+1) の h が数のとき）
#[test]
fn numbers_are_still_multiplied() {
    assert!((value(&["T(h,s)=h(s+1)", "T(3,4)"]) - 15.0).abs() < 1e-9);
    assert!((value(&["T(a,s)=a(s)+1", "T(3,4)"]) - 13.0).abs() < 1e-9);
    // 関数を渡せば呼び出し
    assert!((value(&["f(x)=x^(2)", "T(h,s)=h(s+1)", "T(f,4)"]) - 25.0).abs() < 1e-9);
}
