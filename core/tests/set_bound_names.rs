//! 束縛の名前（文書 26 の SN3）。集合の要素の名前・∃・⋃ の番号が、スライダー・座標・虚数単位・定義と同じ名前でも同じ図になる。
//! 答えは手で計算した値。式は latex.ts が作る文

use graph_core::parser::{parse, parse_formula, Formula, SetE};

#[path = "common/sets.rs"]
mod sets;
use sets::{same_points, Sets, P3};

/// 指示書の表のスライダー b = 1・s = 1/2
fn sliders() -> Sets {
    Sets::new().slider("b", 1.0).slider("s", 0.5)
}

fn flat(v: &[(f64, f64)]) -> Vec<P3> {
    v.iter().map(|&(x, y)| [x, y, 0.0]).collect()
}

/// 点だけの図で、点の並びが同じ
#[track_caller]
fn points(s: &Sets, row: &str, want: &[(f64, f64)]) {
    let g = s.shape(row);
    assert!(same_points(&g.points, &flat(want)), "{row}\n  期待 {want:?}\n  実際 {:?}", g.points);
    assert!(g.solid == 0.0 && g.dashed == 0.0 && g.triangles == 0, "{row}: 点のほかの図がある {g:?}");
}

/// 線の長さと端
#[track_caller]
fn line(s: &Sets, row: &str, length: f64, ends: &[(f64, f64)]) {
    let g = s.shape(row);
    assert!((g.solid + g.dashed - length).abs() < 5e-3 * length, "{row}: 長さ {}（期待 {length}）", g.solid + g.dashed);
    assert!(same_points(&g.ends, &flat(ends)), "{row}: 端 {:?}（期待 {ends:?}）", g.ends);
}

#[track_caller]
fn area(s: &Sets, row: &str, want: f64) {
    let g = s.shape(row);
    assert!((g.area - want).abs() < 0.02 * want, "{row}: 面積 {}（期待 {want}）", g.area);
}

/// 2 つの集合の式が同じ構文木（連鎖の中の位置だけは、書き方で違ってよい）
#[track_caller]
fn reads(a: &str, b: &str) {
    fn tree(s: &str) -> String {
        let f = parse_formula(s, &[]).unwrap_or_else(|e| panic!("{s}: {}", e.message));
        let text = format!("{f:?}");
        let mut parts = text.split("pos: [");
        let mut out = parts.next().unwrap_or("").to_string();
        parts.for_each(|p| out.push_str(p.split_once(']').map_or("", |r| r.1)));
        out
    }
    assert_eq!(tree(a), tree(b), "{a}\n{b}");
}

// ---- 指示書の表 ----

#[test]
fn image_points() {
    let s = sliders();
    points(&s, "⦃( cos bk, sin bk)∣k∈⦃0,1,2⦄⦄", &[(1.0, 0.0), (1f64.cos(), 1f64.sin()), (2f64.cos(), 2f64.sin())]);
    points(&s, "⦃( cos k pi ,k)∣k∈⦃0,1,2,3⦄⦄", &[(1.0, 0.0), (-1.0, 1.0), (1.0, 2.0), (-1.0, 3.0)]);
    points(&s, "⦃( sin ((k pi)/(2)),k)∣k∈⦃0,1,2,3⦄⦄", &[(0.0, 0.0), (1.0, 1.0), (0.0, 2.0), (-1.0, 3.0)]);
}

#[test]
fn imaginary_unit_as_an_element_name() {
    points(&Sets::new().half(10.0), "⦃(i,i^(2))∣i∈⦃1,2,3⦄⦄", &[(1.0, 1.0), (2.0, 4.0), (3.0, 9.0)]);
    line(&Sets::new(), "⦃(i,1)∣0<=i<=2⦄", 2.0, &[(0.0, 1.0), (2.0, 1.0)]);
}

#[test]
fn quantified_coordinate() {
    let s = sliders();
    s.member("⦃x∣@exists(y,0,2) x=y^(2)-1⦄", &[-1.0, 0.0, 3.0], &[-1.1, 3.1]);
    s.same("⦃x∣@exists(y,0,2) x=y^(2)-1⦄", "⦃x∣-1<=x<=3⦄");
    s.same("⦃x∣@exists(i,0,2) x=i-1⦄", "⦃x∣-1<=x<=1⦄");
}

#[test]
fn arc_with_a_slider_of_the_same_name() {
    // ∫_{-1}^{1} √(1 + 4t²) dt = √5 + asinh(2)/2
    let length = 5f64.sqrt() + 2f64.asinh() / 2.0;
    line(&Sets::new().slider("s", 0.5), "⦃(s,s^(2))∣s∈[-1,1]⦄", length, &[(-1.0, 1.0), (1.0, 1.0)]);
}

#[test]
fn one_sided_conditions_declare() {
    for s in [Sets::new(), Sets::new().slider("p", 0.3), Sets::new().slider("p", 0.3).slider("q", 2.0)] {
        area(&s, "⦃(p,q)∣p>=0, q>=0, p+2q<=2⦄", 1.0);
    }
    for s in [Sets::new(), Sets::new().slider("s", 0.5), Sets::new().slider("s", 0.5).slider("t", 1.0)] {
        area(&s, "⦃(s,t)∣s>=0, t>=0, s+t<=2⦄", 2.0);
    }
}

#[test]
fn composing_three_times() {
    let s = Sets::new().def("R=⦃(0,1),(1,2),(2,3),(3,4)⦄");
    points(&s, "R∘R∘R", &[(0.0, 3.0), (1.0, 4.0)]);
    s.member("R∘R∘R", &[(0.0, 3.0), (1.0, 4.0)], &[(0.0, 4.0), (0.0, 1.0), (0.0, 2.0)]);
    let g = Sets::new().def("g=⦃(x,y)∣y=2x⦄");
    g.member("g∘g∘g", &[(1.0, 8.0), (0.5, 4.0)], &[(1.0, 4.0), (1.0, 2.0)]);
}

#[test]
fn union_index_reaches_the_element() {
    let s = Sets::new();
    let six = [(1.0, 0.0), (1.0, 1.0), (2.0, 0.0), (2.0, 1.0), (3.0, 0.0), (3.0, 1.0)];
    points(&s, "@bigcup(n; 1<=n<=3) ⦃(n,k)∣k∈⦃0,1⦄⦄", &six);
    points(&s.clone().slider("n", 7.0).slider("k", 7.0), "@bigcup(n; 1<=n<=3) ⦃(n,k)∣k∈⦃0,1⦄⦄", &six);
    points(&s, "@bigcup(i; 1<=i<=3) ⦃(i,k)∣k∈⦃0,1⦄⦄", &six);
    let fractions = [(0.0, 0.0), (1.0 / 3.0, 0.0), (0.5, 0.0), (2.0 / 3.0, 0.0), (1.0, 0.0)];
    points(&s, "@bigcup(n; 1<=n<=3) ⦃k/n∣0<=k<=n, k∈ℤ⦄", &fractions);
    points(&s.slider("k", 0.25), "@bigcup(n; 1<=n<=3) ⦃k/n∣0<=k<=n, k∈ℤ⦄", &fractions);
}

// ---- 表のほかの例 ----

#[test]
fn one_component_images() {
    let s = Sets::new();
    for (n, t) in [("k", &s), ("y", &s), ("i", &s), ("a", &Sets::new().slider("a", 9.0))] {
        points(t, &format!("⦃2{n}-1∣{n}∈⦃0,1,2⦄⦄"), &[(-1.0, 0.0), (1.0, 0.0), (3.0, 0.0)]);
    }
}

/// 番号が係数と条件の両方: 傾き m の線分 0 ≤ x ≤ m（m = 1, 2）。番号が媒介変数の名前 t でも同じ
#[test]
fn union_index_in_the_element_and_the_condition() {
    for n in ["m", "t"] {
        for s in [Sets::new(), Sets::new().slider(n, 0.5)] {
            let g = s.shape(&"@bigcup($; 1<=$<=2) ⦃(x,$x)∣0<=x<=$⦄".replace('$', n));
            assert!((g.solid + g.dashed - (2f64.sqrt() + 2.0 * 5f64.sqrt())).abs() < 2e-2, "{n}: {g:?}");
        }
    }
}

/// 外の番号は、条件に出てきても束縛にしない: n = 1, 2 の格子の点 (n, k)、0 ≤ k ≤ n
#[test]
fn union_index_as_a_bound() {
    let want = [(1.0, 0.0), (1.0, 1.0), (2.0, 0.0), (2.0, 1.0), (2.0, 2.0)];
    points(&Sets::new(), "@bigcup(n; 1<=n<=2) ⦃(n,k)∣0<=k<=n, k∈ℤ⦄", &want);
    points(&Sets::new().slider("k", 1.0).slider("n", 1.0), "@bigcup(n; 1<=n<=2) ⦃(n,k)∣0<=k<=n, k∈ℤ⦄", &want);
}

#[test]
fn equalities_and_absolute_values_declare() {
    points(&Sets::new().slider("a", 1.0), "⦃(a,a^(2))∣a=2⦄", &[(2.0, 4.0)]);
    line(&Sets::new().slider("a", 3.0), "⦃(a,1)∣abs(a)<=1⦄", 2.0, &[(-1.0, 1.0), (1.0, 1.0)]);
}

/// 片側の条件 0 < a ≤ 2 が宣言した a は、スライダーがあっても束縛（D9）: 放物線 (s, a s²) の全部で、y ≤ 2x²（0 ≤ x ≤ 1）の面積 2/3。
/// 上の端の無い a > 0 も、スライダーで図が変わらない
#[test]
fn a_side_condition_binds() {
    for s in [Sets::new(), Sets::new().slider("a", 1.0)] {
        area(&s, "⦃(s,a s^(2))∣0<=s<=1, a>0, a<=2⦄", 2.0 / 3.0);
    }
    let row = "⦃(s,a s^(2))∣0<=s<=1, a>0⦄";
    let free = Sets::new().shape(row);
    assert!(free.triangles > 0);
    assert_eq!(free.bits, Sets::new().slider("a", 1.0).shape(row).bits);
}

/// 別々の名前だけの組は、宣言が無くても束縛（単位円板）
#[test]
fn a_tuple_of_names_is_bound() {
    for s in [Sets::new(), Sets::new().slider("p", 0.5), Sets::new().slider("q", 0.5), Sets::new().slider("p", 0.5).slider("q", 0.5)] {
        area(&s, "⦃(p,q)∣p^(2)+q^(2)<1⦄", std::f64::consts::PI);
    }
    area(&Sets::new(), "⦃(s,t)∣s^(2)+t^(2)<1⦄", std::f64::consts::PI);
}

#[test]
fn longer_and_mixed_compositions() {
    // x → 3x を 4 回で 81x
    Sets::new().def("h=⦃(x,y)∣y=3x⦄").member("h∘h∘h∘h", &[(1.0, 81.0)], &[(1.0, 27.0), (1.0, 9.0)]);
    // x → x + 1 → 2(x + 1) → 2(x + 1) − 3
    let s = Sets::new().def("A=⦃(x,y)∣y=x+1⦄").def("B=⦃(x,y)∣y=2x⦄").def("C=⦃(x,y)∣y=x-3⦄");
    s.member("C∘B∘A", &[(2.0, 3.0), (0.0, -1.0)], &[(2.0, 1.0), (2.0, 2.0)]);
}

#[test]
fn definitions_with_the_same_name() {
    let s = Sets::new().def("k=5");
    points(&s, "⦃(k,k+1)∣k∈⦃0,1⦄⦄", &[(0.0, 1.0), (1.0, 2.0)]);
    s.same("⦃x∣@exists(k,0,2) x=k-1⦄", "⦃x∣-1<=x<=1⦄");
}

/// 名前の定義の中の集合も同じ
#[test]
fn named_sets_with_a_slider() {
    let plain = Sets::new().def("A=⦃(s,s^(2))∣s∈[-1,1]⦄").def("B=⦃(p,q)∣p>=2, q>=0, p+q<=3⦄");
    let slid = plain.clone().slider("s", 0.5).slider("p", 1.0);
    for row in ["A∪B", "A∪⦃(3,3)⦄", "A=⦃(s,s^(2))∣s∈[-1,1]⦄"] {
        let (a, b) = (plain.shape(row), slid.shape(row));
        assert_eq!(a.differs(&b), None, "{row}\n{a:?}\n{b:?}");
        assert!(a.solid + a.dashed > 2.9, "{row}: {a:?}");
    }
}

/// 説明・誤りの文には、書いた名前が出る（付け替えた名前 ` 0:y` は出ない）
#[test]
fn explanations_show_the_written_name() {
    let s = Sets::new().slider("s", 0.5);
    let k = s.read("⦃x∣@exists(y,0,1) x= sin y+y^(3)⦄").unwrap();
    assert!(k.contains("∃y は中間値の定理（y ∈ [0, 1]"), "{k}");
    let e = s.error("⦃(s,c)∣s∈[-1,1]⦄");
    assert!(e.contains("'c'"), "{e}");
    for t in [k, e] {
        assert!(!t.contains("0:"), "{t}");
    }
}

// ---- 性質（文書 26 の 2.5） ----

#[test]
fn names_do_not_matter() {
    for row in [
        "⦃( cos b$, sin b$)∣$∈⦃0,1,2⦄⦄",
        "⦃( cos $ pi ,$)∣$∈⦃0,1,2,3⦄⦄",
        "⦃( sin (($ pi)/(2)),$)∣$∈⦃0,1,2,3⦄⦄",
        "⦃($,$^(2))∣$∈⦃1,2⦄⦄",
        "⦃($,$^(2))∣$∈[-1,1]⦄",
    ] {
        let s = Sets::new().slider("b", 1.0);
        // 弧の名前 i は [`arc_named_i`]
        let names: &[&str] = if row.contains("[-1,1]") { &["t", "s", "k", "y", "a"] } else { &["t", "s", "k", "i", "y", "a"] };
        s.names(row, names);
        // 同じ名前のスライダーを足しても同じ
        let first = s.shape(&row.replace('$', "k"));
        for n in ["t", "s", "k", "a"] {
            let g = s.clone().slider(n, 0.5).shape(&row.replace('$', n));
            assert_eq!(first.bits, g.bits, "{row}: スライダー {n} で変わる");
        }
    }
    for n in ["t", "s", "k", "i", "y", "a"] {
        let row = "⦃x∣@exists($,0,2) x=$^(2)-1⦄".replace('$', n);
        for s in [Sets::new(), Sets::new().slider("a", 0.5).slider("s", 0.5).slider("t", 0.5)] {
            s.same(&row, "⦃x∣-1<=x<=3⦄");
        }
    }
}

/// i ∈ 区間 の弧。番号の族の見方（`views/family.rs` の `row`）が、族でない i ∈ … の行を「i は虚数単位と読みます」の誤りにする。
/// SN3 の後は誤りにせず今までの道へ渡せばよいが、SN3 の触る所の外なので残した（文書 26 の 0 章の SN3 の記録）
#[test]
#[ignore = "views/family.rs が、族でない i ∈ … の行を先に誤りにする（文書 26 の SN3 の残り）"]
fn arc_named_i() {
    Sets::new().names("⦃($,$^(2))∣$∈[-1,1]⦄", &["k", "i"]);
}

/// 書き方: 像・⋃・∃・直接の条件が同じ
#[test]
fn ways_of_writing() {
    let s = Sets::new().slider("k", 0.5);
    let want = [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)];
    points(&s, "@bigcup(k; k∈⦃0,1,2⦄) ⦃(k-1,0)⦄", &want);
    points(&s, "⦃k-1∣k∈⦃0,1,2⦄⦄", &want);
    s.same("⦃k^(2)∣0<=k<=2⦄", "⦃t∣0<=t<=4⦄");
    s.same("⦃x∣@exists(k,0,2) x=k^(2)⦄", "⦃x∣0<=x<=4⦄");
}

/// 細かさを変えても、点・線の端の数が同じ
#[test]
fn fineness_does_not_matter() {
    let s = Sets::new().slider("s", 0.5).slider("k", 0.5);
    s.steady("⦃(s,s^(2))∣s∈[-1,1]⦄");
    s.steady("⦃( cos k pi ,k)∣k∈⦃0,1,2,3⦄⦄");
}

// ---- 括弧の無い引数 ----

#[test]
fn bare_arguments_with_bound_names() {
    for (a, b) in [
        ("⦃cos bk∣k∈⦃0,1⦄⦄", "⦃cos(b*k)∣k∈⦃0,1⦄⦄"),
        ("⦃cos k pi∣k∈⦃0,1⦄⦄", "⦃cos(k*pi)∣k∈⦃0,1⦄⦄"),
        ("⦃cos k pi /3∣k∈⦃0,1⦄⦄", "⦃cos(k*pi/3)∣k∈⦃0,1⦄⦄"),
        ("⦃cos ((k pi)/(3))∣k∈⦃0,1⦄⦄", "⦃cos(k*pi/3)∣k∈⦃0,1⦄⦄"),
        ("⦃cos 2k pi∣k∈⦃0,1⦄⦄", "⦃cos(2*k*pi)∣k∈⦃0,1⦄⦄"),
        ("⦃cos 2 pi k/5∣k∈⦃0,1⦄⦄", "⦃cos(2*pi*k/5)∣k∈⦃0,1⦄⦄"),
        ("⦃cos t pi∣t∈⦃0,1⦄⦄", "⦃cos(t*pi)∣t∈⦃0,1⦄⦄"),
        ("⦃cos nk∣k∈⦃0,1⦄, n∈⦃0,1⦄⦄", "⦃cos(n*k)∣k∈⦃0,1⦄, n∈⦃0,1⦄⦄"),
        ("⦃cos k∣k∈⦃0,1⦄⦄", "⦃cos(k)∣k∈⦃0,1⦄⦄"),
        ("⦃cos k pi sin k∣0<=k<=1⦄", "⦃cos(k*pi)*sin(k)∣0<=k<=1⦄"),
        ("⦃cos ^(2)k pi∣0<=k<=1⦄", "⦃(cos(k*pi))^(2)∣0<=k<=1⦄"),
        ("⦃x∣@exists(k,0,1) x= cos k pi⦄", "⦃x∣@exists(k,0,1) x=cos(k*pi)⦄"),
        ("@bigcup(n; 1<=n<=3) ⦃( cos n pi ,n)⦄", "@bigcup(n; 1<=n<=3) ⦃(cos(n*pi),n)⦄"),
        // 座標に着く積は、束縛の名前が係数でも今までどおり全体（#377）
        ("@bigcup(n; 1<=n<=3) ⦃(x,y)∣y= sin nx⦄", "@bigcup(n; 1<=n<=3) ⦃(x,y)∣y=sin(n*x)⦄"),
        ("⦃(k, sin b)∣k∈⦃0,1⦄⦄", "⦃(k,sin(b))∣k∈⦃0,1⦄⦄"),
        // π の無い割り算・座標の文字の後の割り算は今までどおり
        ("⦃cos k/2∣k∈⦃0,1⦄⦄", "⦃cos(k)/2∣k∈⦃0,1⦄⦄"),
        ("⦃cos 2 pi t/3∣0<=t<=1⦄", "⦃cos(2*pi*t)/3∣0<=t<=1⦄"),
        // 束縛の作用域の外は今までどおり
        ("⦃k∣k∈⦃0,1⦄⦄∪⦃x∣x= cos k pi⦄", "⦃k∣k∈⦃0,1⦄⦄∪⦃x∣x=cos(k)*pi⦄"),
    ] {
        reads(a, b);
    }
}

/// i が番号の集合の 3 乗根は、実数の根（虚数単位の行の主値でない。#332 と同じ）
#[test]
fn roots_with_the_index_i() {
    points(&Sets::new(), "⦃(i/4, cbrt (i))∣i=-8⦄", &[(-2.0, -2.0)]);
}

/// i が束縛でない集合の i は、虚数単位のまま
#[test]
fn imaginary_unit_stays() {
    let Ok(Formula::Set(SetE::Builder { cond, .. })) = parse_formula("⦃z∣abs(z-i)<1⦄", &[]) else { panic!() };
    let mut vars = Vec::new();
    cond.collect_vars(&mut vars);
    assert_eq!(vars, ["z"]);
}

// ---- 変えないもの ----

#[test]
fn free_names_stay_sliders() {
    let s = Sets::new().slider("a", 2.0);
    line(&s, "⦃(x,ax)∣x∈[0,1]⦄", 5f64.sqrt(), &[(0.0, 0.0), (1.0, 2.0)]);
    line(&s, "⦃(a,y)∣0<=y<=1⦄", 1.0, &[(2.0, 0.0), (2.0, 1.0)]);
    // 条件だけに出る名前（円の半径）はスライダーのまま
    area(&s, "⦃(x,y)∣x^(2)+y^(2)<a⦄", 2.0 * std::f64::consts::PI);
}

/// ふつうの行・Σ の行の読み
#[test]
fn ordinary_rows_read_as_before() {
    for (a, b) in [
        ("sin ax", "sin(a*x)"),
        ("sin x cos y", "sin(x)*cos(y)"),
        ("cos k pi", "cos(k)*pi"),
        ("@sum(n,1,5) sin nx", "@sum(n,1,5) sin(n*x)"),
        ("@sum(n,1,5) cos n pi", "@sum(n,1,5) (cos(n)*pi)"),
    ] {
        assert_eq!(parse(a).unwrap(), parse(b).unwrap(), "{a}");
    }
}
