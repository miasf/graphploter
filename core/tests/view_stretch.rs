//! 作用素ノルムと条件数の絵（文書 33 の TS3）。専用の名前の行と、定義で書いた行が、同じ値・同じ絵になること。答えは手で求めたもの:
//! A = (3,0;4,5) は AᵀA = (25,20;20,25) なので σ² = 45, 5、向きは (1,1)/√2 と (1,−1)/√2。
//! B = (1,2;2,4) = (1,2)ᵀ(1,2) は σ = 5, 0、核は (2,−1)/√5。W = (1,0,1;0,2,0) は WWᵀ = (2,0;0,4) なので σ = 2, √2
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Scene, Write};
use view::{points, Sheet};

const A: &str = "A= ⟦3,0;4,5⟧";
const B: &str = "B= ⟦1,2;2,4⟧";
const W: &str = "W= ⟦1,0,1;0,2,0⟧";
const NORM: &str = "N(M)= @sup(v; @norm(v) =1) @norm(Mv)";
const KAPPA: &str = "{kappa} (M)= @norm(M) @norm(M^(-1))";
const RATIO: &str = "c(M)=((@max(v; @norm(v) =1) @norm(Mv))/(@min(v; @norm(v) =1) @norm(Mv)))";

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} と {b}");
}

fn long(p: [f64; 3]) -> f64 {
    p.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// 式の値（`y = 式` の x = 0 での高さ）
fn value(defs: &[&str], e: &str) -> f64 {
    let row = format!("y={e}");
    let mut rows = defs.to_vec();
    rows.push(&row);
    Sheet::new(&rows).graph(defs.len(), &[0.0])[0]
}

/// 終わりの行に ⚙ を入れた図
fn sheet(rows: &[&str]) -> Sheet {
    Sheet::new(rows).set("linalg", "norm")
}

fn picture(rows: &[&str]) -> Scene {
    sheet(rows).over(rows.len() - 1)
}

/// 札の始まりが `tag` の矢印の、始まりと終わり
fn arrow(s: &Scene, tag: &str) -> ([f64; 3], [f64; 3]) {
    let a = s.arrows.iter().find(|a| a.tag == tag || a.tag.starts_with(&format!("{tag}（"))).unwrap_or_else(|| panic!("矢印 {tag} が無い: {:?}", s.arrows.iter().map(|a| &a.tag).collect::<Vec<_>>()));
    (a.from, a.to)
}

fn has(s: &Scene, word: &str) {
    assert!(s.notes.iter().any(|n| n.contains(word)), "「{word}」が無い: {:?}", s.notes);
}

/// 向き（符号は問わない）
fn along(p: [f64; 3], q: [f64; 3]) {
    let s = if p.iter().zip(q).map(|(a, b)| a * b).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
    p.iter().zip(q).for_each(|(a, b)| near(*a, s * b));
}

// ---- 値: 専用の名前と定義が同じ ----

#[test]
fn every_way_to_write_the_operator_norm_gives_the_same_number() {
    let want = 45f64.sqrt();
    for e in [
        "@norm(A)",
        "@lpnorm(A,2)",
        "{sigma}_(max)(A)",
        "@sup(v; @norm(v) =1) @norm(Av)",
        "@max(v; @norm(v) =1) @norm(Av)",
        "@sup(v; @norm(v) <=1) @norm(Av)",
        "@sup(w; @norm(w) =1) @norm(Aw)",
        "@sup(v; v≠0) ((@norm(Av))/(@norm(v)))",
        "@max(v; @dot(v,v) =1) @norm(Av)",
        "@max(p,q; p^(2)+q^(2)=1) @norm(A(p,q))",
        "@max(p,q; p^(2)+q^(2)=1) sqrt((3p)^(2)+(4p+5q)^(2))",
        "N(A)",
    ] {
        near(value(&[A, NORM], e), want);
    }
    // 下限・比・逆行列との積
    near(value(&[A], "@min(v; @norm(v) =1) @norm(Av)"), 5f64.sqrt());
    for e in ["{cond}(A)", "@norm(A) @norm(A^(-1))", "((@max(v; @norm(v) =1) @norm(Av))/(@min(v; @norm(v) =1) @norm(Av)))", "{kappa} (A)", "c(A)"] {
        near(value(&[A, KAPPA, RATIO], e), 3.0);
    }
}

/// 前は、名前を付けた κ(M) = ‖M‖‖M⁻¹‖ が |det M||det M⁻¹| = 1、f(v) = Av の f(p) が行列になっていた
#[test]
fn functions_of_matrices_and_vectors() {
    near(value(&[A, "h(M)= @norm(M)"], "h(A)"), 45f64.sqrt());
    near(value(&[A, KAPPA, "k(M)=2{kappa} (M)+1"], "k(A)"), 7.0);
    // 仮引数の名前が、ほかの行列の名前と同じでも、渡した行列の値
    near(value(&[A, B, "N(A)= @sup(v; @norm(v) =1) @norm(Av)"], "N(B)"), 5.0);
    near(value(&[A, B, "h(A)= @norm(A)"], "h(B)"), 5.0);
    // f(1, 2) = (3, 14)
    near(value(&[A, "f(v)=Av"], "@norm(f((1,2)))"), 205f64.sqrt());
    near(value(&[A, "f(v)=Av"], "@sup(v; @norm(v) =1) @norm(f(v))"), 45f64.sqrt());
    near(value(&[A, "g(v)= @norm(Av)"], "@sup(v; @norm(v) =1) g(v)"), 45f64.sqrt());
    // 数を渡す関数は、今までどおり
    near(value(&["h(t)= @norm(t)"], "h(-3)"), 3.0);
    near(value(&["g(v)= @norm(v)"], "g((3,4))"), 5.0);
}

#[test]
fn other_matrix_norms() {
    // 列の和 7, 5・行の和 3, 9・成分の 2 乗の和 50
    near(value(&[A], "@lpnorm(A,1)"), 7.0);
    near(value(&[A], "@lpnorm(A,∞)"), 9.0);
    near(value(&[A], "@lpnorm(A,F)"), 50f64.sqrt());
    near(value(&[A], "@sup(v; @lpnorm(v,1) =1) @lpnorm(Av,1)"), 7.0);
    assert!(Sheet::new(&[A, "y= @lpnorm(A,3)"]).error(1).contains("1・2・∞"));
}

#[test]
fn lost_rank_rotations_and_oblong_matrices() {
    // 階数 1: いちばん縮む向きは 0 倍、比は ∞
    near(value(&[B], "@norm(B)"), 5.0);
    assert_eq!(value(&[B], "@min(v; @norm(v) =1) @norm(Bv)"), 0.0);
    assert_eq!(value(&[B], "((@max(v; @norm(v) =1) @norm(Bv))/(@min(v; @norm(v) =1) @norm(Bv)))"), f64::INFINITY);
    assert!(Sheet::new(&[B, "@norm(B) @norm(B^(-1))"]).error(1).contains("逆行列"));
    // 横長: 核の向きは 0 になるので、球の全体では ∞、cond は √2
    near(value(&[W], "@sup(v; @norm(v) =1) @norm(Wv)"), 2.0);
    assert_eq!(value(&[W], "@min(v; @norm(v) =1) @norm(Wv)"), 0.0);
    near(value(&[W], "{cond}(W)"), 2f64.sqrt());
    near(value(&[W], "@norm(W) @norm(W^(+))"), 2f64.sqrt());
    // 縦長 (1,0;0,2;1,1): CᵀC = (2,1;1,5) の固有値 (7 ± √13)/2
    let c = "C= ⟦1,0;0,2;1,1⟧";
    near(value(&[c], "@sup(v; @norm(v) =1) @norm(Cv)"), ((7.0 + 13f64.sqrt()) / 2.0).sqrt());
    near(value(&[c], "@min(v; @norm(v) =1) @norm(Cv)"), ((7.0 - 13f64.sqrt()) / 2.0).sqrt());
    // 4 成分でも（図は描けないが、値は出る）
    near(value(&["D= ⟦1,0,0,0;0,2,0,0;0,0,3,0;0,0,0,7⟧"], "@sup(v; @norm(v) =1) @norm(Dv)"), 7.0);
    // 端を含まない条件の最大は無い・閉じた円板の最小は中心の 0
    assert!(Sheet::new(&[A, "y= @max(v; @norm(v) <1) @norm(Av)"]).read(1).is_err());
    assert_eq!(value(&[A], "@min(v; @norm(v) <=1) @norm(Av)"), 0.0);
    // 半径 2 の円では 2 倍
    near(value(&[A], "@sup(v; @norm(v) =2) @norm(Av)"), 2.0 * 45f64.sqrt());
    // 小さな特異値の桁を落とさない
    near(value(&["T= ⟦1,0;0,0.0000001⟧"], "@min(v; @norm(v) =1) @norm(Tv)") * 1e7, 1.0);
}

/// 厳密値の欄も同じ。関数に渡した行列は、同じ名前のほかの行列と取り違えない
#[test]
fn exact_values_agree_too() {
    let exact = |e: &str| {
        let params = graph_core::eval::Params::new();
        let defs = [A, B, "D= ⟦1,0;0,2;1,1⟧", NORM, KAPPA, RATIO, "s(A)={sigma}_(max)(A)", "h(A)= @norm(A)", "u(A)= @sup(v; @norm(v) =1) @norm(Av)"].join("\n");
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&defs, &params));
        let r = graph_core::exact::evaluate(e, &params);
        if r.latex.is_empty() { format!("{:?}", r.outcome) } else { r.latex.replace(' ', "") }
    };
    for e in ["{sigma}_(max)(A)", "@norm(A)", "@lpnorm(A,2)", "@sup(v; @norm(v) =1) @norm(Av)", "@max(w; @norm(w) <=1) @norm(Aw)", "@sup(v; v≠0) ((@norm(Av))/(@norm(v)))", "N(A)", "s(A)", "h(A)", "u(A)"] {
        assert_eq!(exact(e), r"3\sqrt{5}", "{e}");
    }
    for e in ["N(B)", "s(B)", "h(B)", "u(B)", "@norm(B)"] {
        assert_eq!(exact(e), "5", "{e}");
    }
    for e in ["{cond}(A)", "{kappa} (A)", "c(A)", "@norm(A) @norm(A^(-1))"] {
        assert_eq!(exact(e), "3", "{e}");
    }
    assert_eq!(exact("@min(v; @norm(v) =1) @norm(Av)"), r"\sqrt{5}");
    assert_eq!(exact("@min(v; @norm(v) =1) @norm(Bv)"), "0");
    assert_eq!(exact("@lpnorm(A,1)"), "7");
    assert_eq!(exact("@lpnorm(A,∞)"), "9");
    assert_eq!(exact("@lpnorm(A,F)"), r"5\sqrt{2}");
}

/// ‖Av‖ の v を数とみなした答え（|v|‖A‖）を、黙って出さない
#[test]
fn a_vector_is_never_taken_for_a_number() {
    // 2 本の等式（v は u に直角で長さ 1）・座標の残る条件は、まだ計算できないと言う（前からの誤り）。違う値は出さない
    for row in ["y=@min(v; @norm(v) =x) @norm(Av)", "y=@sup(v; @norm(v) =1, @dot(v,u) =0) @norm(Av)", "y=max ⦃@norm(Av)∣@norm(v) =1, @dot(v,u) =0⦄"] {
        let s = Sheet::new(&[A, "u=(1,0)", row]);
        if let Ok(l) = s.read(2) {
            panic!("{row}: {}", l.kind);
        }
    }
    // 数を入れれば計算できる: 半径 2 の円の上の最小は 2√5
    let t = "T(r)= @min(v; @norm(v) =r) @norm(Av)";
    near(value(&[A, t], "T(2)"), 2.0 * 5f64.sqrt());
    assert!(Sheet::new(&[A, t]).kind(1).contains("数を渡して"));
    // 自作の長さ・長さの 2 乗でも
    near(value(&[A, "n(v)=sqrt(@dot(v,v))"], "@min(v; n(v)=1) n(Av)"), 5f64.sqrt());
    near(value(&[A], "@min(v; @norm(v) ^(2)=1) @norm(Av)"), 5f64.sqrt());
    // 左に書いた数の倍は、行列の倍: ‖−2A‖ = 2‖A‖
    near(Sheet::new(&[A, "y= @norm(k A)"]).param("k", -2.0).graph(1, &[0.0])[0], 2.0 * 45f64.sqrt());
    // 名前を付けた集合でも（前は |v|‖A‖ として探していた）
    let set = "S=⦃@norm(Av)∣@norm(v) =1⦄";
    near(value(&[A, set], "@infof(S)"), 5f64.sqrt());
    near(value(&[A], "@norm(-2A)"), 2.0 * 45f64.sqrt());
}

#[test]
fn labels_are_written_as_in_the_row() {
    for (row, word) in [("@norm(2A)", "‖2A‖"), ("@norm(A+B)", "(A + B)v₁"), ("@norm(A+B)", "‖A + B‖"), ("@norm(A^(T)A)", "‖AᵀA‖"), ("@norm(A^(-1))", "‖A⁻¹‖"), ("@sup(v; @norm(v) =1) @norm(Av-Bv)", "作用素ノルム = 3")] {
        has(&picture(&[A, B, row]), word);
    }
}

// ---- 絵 ----

#[test]
fn the_switch_is_off_at_first() {
    // 切のときは、⚙ を出すための空の絵だけ。値の行は今までどおり
    for row in ["@norm(A)", "{cond} (A)", "@sup(v; @norm(v) =1) @norm(Av)"] {
        let s = Sheet::new(&[A, row]).over(1);
        assert_eq!(s.feature, "subspaces");
        assert!(s.lines.is_empty() && s.arrows.is_empty() && s.notes.is_empty() && s.handles.is_empty() && !s.value_only);
    }
    // 行列の長さと関係の無い行には付かない
    for row in ["@det(A)", "@sup(v; @norm(v) =1) 1", "@norm(A)-@tr(A)x", "y=x^(2)"] {
        assert!(Sheet::new(&[A, row]).read(1).map_or(true, |l| l.over.is_none_or(|s| s.feature != "subspaces")), "{row}");
    }
}

#[test]
fn names_and_definitions_draw_the_same_picture() {
    let defs = [A, NORM, KAPPA, RATIO, "S=⦃@norm(Av)∣@norm(v) =1⦄", "K= @norm(A) @norm(A^(-1))", "f(v)=Av"];
    let of = |row: &str| {
        let mut rows = defs.to_vec();
        rows.push(row);
        picture(&rows)
    };
    let first = of("@norm(A)");
    // いちばん伸びる向き (1,1)/√2 → (3,9)/√2、縮む向き (1,−1)/√2 → (3,−1)/√2
    let h = 0.5f64.sqrt();
    along(arrow(&first, "v₁").1, [h, h, 0.0]);
    along(arrow(&first, "Av₁").1, [3.0 * h, 9.0 * h, 0.0]);
    along(arrow(&first, "v₂").1, [h, -h, 0.0]);
    along(arrow(&first, "Av₂").1, [3.0 * h, -h, 0.0]);
    has(&first, "6.708204");
    has(&first, "2.236068");
    has(&first, "条件数 = 3");
    assert!(first.value_only);
    for row in [
        "{sigma}_(max)(A)",
        "{sigma}_(min)(A)",
        "{cond} (A)",
        "@lpnorm(A,2)",
        "@sup(v; @norm(v) =1) @norm(Av)",
        "@min(w; @norm(w) =1) @norm(Aw)",
        "max ⦃@norm(Av)∣@norm(v) =1⦄",
        "max ⦃@norm(Av)∣v∈[-∞,∞]×[-∞,∞], @norm(v) =1⦄",
        "@supof(S)",
        "((@supof(S))/(@infof(S)))",
        "N(A)/N(A^(-1))",
        "@sup(v; v≠0) ((@norm(Av))/(@norm(v)))",
        "@sup(v; @norm(v) <=1) @norm(Av)",
        "((@max(v; @norm(v) =1) @norm(Av))/(@min(v; @norm(v) =1) @norm(Av)))",
        "@norm(A) @norm(A^(-1))",
        "@norm(A^(-1)) @norm(A)",
        "@norm(A) @norm(A^(+))",
        "N(A)",
        "2N(A)+1",
        "{kappa} (A)",
        "c(A)",
        "K",
        "@max(p,q; p^(2)+q^(2)=1) @norm(A(p,q))",
    ] {
        let s = of(row);
        let shape = |s: &Scene| (s.lines.iter().map(points).collect::<Vec<_>>(), s.arrows.iter().map(|a| (a.tag.clone(), a.from, a.to)).collect::<Vec<_>>(), s.notes.clone());
        let (a, b) = (shape(&first), shape(&s));
        assert_eq!(a.2, b.2, "{row}");
        assert_eq!(format!("{:?}", a.1), format!("{:?}", b.1), "{row}");
        assert_eq!(format!("{:?}", a.0), format!("{:?}", b.0), "{row}");
    }
    // f(v) = Av で書いても、同じ向きと長さ（行列の名前が無いので、呼び名だけ違う）
    for row in ["@sup(v; @norm(v) =1) @norm(f(v))", "@max(p,q; p^(2)+q^(2)=1) sqrt((3p)^(2)+(4p+5q)^(2))"] {
        let s = of(row);
        along(arrow(&s, "v₁").1, [h, h, 0.0]);
        near(long(arrow(&s, "v₂").1), 1.0);
        has(&s, "6.708204");
    }
    // 逆行列だけの行は、逆行列の絵（いちばん伸びるのは 1/√5 倍）
    has(&of("@norm(A^(-1))"), "0.447214");
}

#[test]
fn the_curves_are_the_unit_circle_and_its_image() {
    let s = picture(&[A, "{cond} (A)"]);
    let line = |name: &str| points(s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>())));
    let (circle, image) = (line("単位円"), line("像"));
    assert_eq!(circle.len(), image.len());
    assert!(circle.len() > 90);
    for (p, q) in circle.iter().zip(&image) {
        near(long(*p), 1.0);
        near(q[0], 3.0 * p[0]);
        near(q[1], 4.0 * p[0] + 5.0 * p[1]);
    }
}

/// 名前を付けた定義の行 `N(A) = …`・`s = …` でも
#[test]
fn definition_rows_draw_too() {
    let s = sheet(&[A, "s= {sigma}_(max)(A)"]);
    has(&s.over(1), "6.708204");
    assert!(s.kind(1).starts_with("s の定義"));
    // 仮引数と同じ名前の行列があれば、それを写した絵
    let own = sheet(&[A, "N(A)= @sup(v; @norm(v) =1) @norm(Av)"]);
    has(&own.scene(1), "条件数 = 3");
    assert!(own.kind(1).contains("N の定義"), "{}", own.kind(1));
    // 無ければ、行列を渡して使う定義（前は「決められません」の誤り）
    for (defs, row, word) in [(vec![], NORM, "行列"), (vec![A], "f(v)=Av", "ベクトル")] {
        let mut rows = defs.clone();
        rows.push(row);
        let kind = Sheet::new(&rows).kind(rows.len() - 1);
        assert!(kind.contains("の定義") && kind.contains(word), "{kind}");
    }
}

#[test]
fn the_grabbed_vector_stays_on_the_circle() {
    // (3, 4) まで引いても、円の上の (0.6, 0.8)。写した先は (1.8, 6.4)
    let s = Sheet::new(&[A, "@norm(A)"]).set("linalg", "norm").set("cx", 3.0).set("cy", 4.0).over(1);
    along(arrow(&s, "v").1, [0.6, 0.8, 0.0]);
    let to = arrow(&s, "Av").1;
    near(to[0], 1.8);
    near(to[1], 6.4);
    let h = &s.handles[0];
    near(h.at[0], 0.6);
    assert_eq!(h.write[0], Write::Setting("cx".into()));
    has(&s, "(0.6, 0.8)");
    // 真ん中まで引いても、向きは残る
    let s = Sheet::new(&[A, "@norm(A)"]).set("linalg", "norm").set("cx", 0.0).set("cy", 0.0).over(1);
    near(long(s.handles[0].at), 1.0);
    // 切れる
    let s = Sheet::new(&[A, "@norm(A)"]).set("linalg", "norm").set("vector", false).over(1);
    assert!(s.handles.is_empty());
}

#[test]
fn a_lost_rank_is_told() {
    let s = picture(&[B, "{cond} (B)"]);
    along(arrow(&s, "v₂").1, [(0.8f64).sqrt(), -(0.2f64).sqrt(), 0.0]);
    assert!(!s.arrows.iter().any(|a| a.tag == "Bv₂"));
    has(&s, "0 につぶれる");
    has(&s, "条件数 = ∞");
    has(&s, "線分");
    let t = picture(&[B, "((@max(v; @norm(v) =1) @norm(Bv))/(@min(v; @norm(v) =1) @norm(Bv)))"]);
    assert_eq!(s.notes, t.notes);
    // 0 の行列
    let z = picture(&["Z= ⟦0,0;0,0⟧", "@norm(Z)"]);
    has(&z, "全部 0");
}

#[test]
fn a_rotation_has_no_special_direction() {
    for (def, k, cond) in [("R= ⟦0,-1;1,0⟧", "1 倍", "条件数 = 1"), ("R= ⟦cos(0.3),-sin(0.3);sin(0.3),cos(0.3)⟧", "1 倍", "条件数 = 1"), ("R= ⟦0,3;3,0⟧", "3 倍", "条件数 = 1")] {
        let s = picture(&[def, "@norm(R)"]);
        has(&s, "どの向きも");
        has(&s, k);
        has(&s, cond);
        assert!(!s.arrows.iter().any(|a| a.tag == "v₁"));
        assert!(s.arrows.iter().any(|a| a.tag == "v"));
    }
}

#[test]
fn oblong_matrices_and_space() {
    // 縦長: 平面の円が、空間の楕円に
    let c = "C= ⟦1,0;0,2;1,1⟧";
    let s = sheet(&[c, "@norm(C)"]).solid().over(1);
    near(long(arrow(&s, "Cv₁").1), ((7.0 + 13f64.sqrt()) / 2.0).sqrt());
    assert!(arrow(&s, "Cv₁").1[2].abs() > 0.1);
    // 横長: 球が平面の楕円の板に。核の向きは 0、条件数は √2 と、球の全体では ∞ と言う
    let s = sheet(&[W, "{cond} (W)"]).solid().over(1);
    near(long(arrow(&s, "Wv₁").1), 2.0);
    has(&s, "条件数 = 1.414214");
    has(&s, "核");
    has(&s, "∞");
    // 2D 表示では、描けない側を言う
    has(&picture(&[W, "{cond} (W)"]), "描けません");
    // 3 次: 対角 (2, 3, 8) の向きは座標軸
    let s = sheet(&["E= ⟦2,0,0;0,3,0;0,0,8⟧", "@sup(v; @norm(v) =1) @norm(Ev)"]).solid().over(1);
    along(arrow(&s, "Ev₁").1, [0.0, 0.0, 8.0]);
    along(arrow(&s, "Ev₂").1, [2.0, 0.0, 0.0]);
    has(&s, "条件数 = 4");
    // いちばん伸びる向きだけ決まらない（2, 2, 1）
    let s = sheet(&["E= ⟦2,0,0;0,2,0;0,0,1⟧", "@norm(E)"]).solid().over(1);
    assert!(!s.arrows.iter().any(|a| a.tag == "v₁"));
    along(arrow(&s, "v₂").1, [0.0, 0.0, 1.0]);
    has(&s, "1 つに決まりません");
}

/// ほかのノルムで書いた定義: 円の代わりに、その条件の形（1 ノルムならひし形）
#[test]
fn other_norms_draw_their_own_circle() {
    let s = picture(&[A, "@sup(v; @lpnorm(v,1) =1) @lpnorm(Av,1)"]);
    // いちばん大きいのは頂点 (1, 0) で 3 + 4 = 7
    along(arrow(&s, "v₁").1, [1.0, 0.0, 0.0]);
    has(&s, "7");
    let ball = points(s.lines.iter().find(|l| l.name == "条件の形").unwrap());
    ball.iter().filter(|p| p[0].is_finite()).for_each(|p| near(p[0].abs() + p[1].abs(), 1.0));
    let t = picture(&[A, "@lpnorm(A,1)"]);
    along(arrow(&t, "v₁").1, [1.0, 0.0, 0.0]);
    assert_eq!(s.notes, t.notes);
}

#[test]
fn sliders_move_the_picture() {
    let at = |a: f64| Sheet::new(&["A= ⟦1,a;0,1⟧", "@sup(v; @norm(v) =1) @norm(Av)"]).param("a", a).set("linalg", "norm").over(1);
    // せん断 (1,1;0,1) の σ_max は黄金比
    near(long(arrow(&at(1.0), "Av₁").1), (1.0 + 5f64.sqrt()) / 2.0);
    has(&at(0.0), "どの向きも");
    let l = Sheet::new(&["A= ⟦1,a;0,1⟧", "@norm(A)"]).param("a", 1.0).set("linalg", "norm").read(1).unwrap();
    assert!(l.used_params.contains(&"a".to_string()));
}

/// サンプルの動く範囲の、階数が落ちる値（b = 1・h = 0）でも誤りにならず、∞ と言う
#[test]
fn sliders_pass_through_a_lost_rank() {
    let s = |b: f64| Sheet::new(&["A= ⟦1,1;1,b⟧", RATIO, "c(A)"]).param("b", b).set("linalg", "norm");
    for k in -10..=20 {
        s(k as f64 / 10.0).over(2);
    }
    has(&s(1.0).over(2), "条件数 = ∞");
    let y = Sheet::new(&["A= ⟦1,1;1,b⟧", RATIO, "y=c(A)"]).param("b", 1.0).graph(2, &[0.0])[0];
    assert_eq!(y, f64::INFINITY);
    let ball = |h: f64| Sheet::new(&["A= ⟦2,0.5,0;0,1.5,0;0,0,h⟧", "max ⦃@norm(Av)∣@norm(v) =1⦄"]).param("h", h).set("linalg", "norm").solid().over(1);
    has(&ball(0.0), "楕円の板");
    has(&ball(0.6), "楕円体");
}
