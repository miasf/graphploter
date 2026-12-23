//! 行列の部分空間・最小二乗・直交化と、値になる名前 A⁺・σ_min・σ_max・cond・ρ（文書 30 の DF4）。答えは手で求めたもの
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Role, Scene, Write};
use view::{points, Sheet};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} と {b}");
}

/// 式の値（`y = 式` のグラフの x = 0.3 での高さ）
fn value(defs: &[&str], e: &str) -> f64 {
    let row = format!("y={e}");
    let mut rows = defs.to_vec();
    rows.push(&row);
    Sheet::new(&rows).graph(defs.len(), &[0.3])[0]
}

/// 行列の式の成分（行の順）
fn entries(defs: &[&str], e: &str, rows: usize, cols: usize) -> Vec<f64> {
    let own = format!("Q={e}");
    let mut all = defs.to_vec();
    all.push(&own);
    (1..=rows).flat_map(|i| (1..=cols).map(move |j| (i, j))).map(|(i, j)| value(&all, &format!("Q_({i},{j})"))).collect()
}

fn same(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).for_each(|(a, b)| near(*a, *b));
}

/// 名前の付いた層の点
fn line(s: &Scene, name: &str) -> Vec<[f64; 3]> {
    points(s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name} の線が無い")))
}

fn arrow(s: &Scene, tag: &str) -> ([f64; 3], [f64; 3]) {
    let a = s.arrows.iter().find(|a| a.tag == tag).unwrap_or_else(|| panic!("矢印 {tag} が無い"));
    (a.from, a.to)
}

// ---- 値になる名前 ----

#[test]
fn pseudo_inverses_by_hand() {
    // 階数 1: A = (1,2)ᵀ(1,2) なので A⁺ = Aᵀ/25
    same(&entries(&["A= ⟦1,2;2,4⟧"], "A^(+)", 2, 2), &[0.04, 0.08, 0.08, 0.16]);
    same(&entries(&["A= ⟦1,2;2,4⟧"], "{pinv} (A)", 2, 2), &[0.04, 0.08, 0.08, 0.16]);
    // 縦長で階数 2 は (AᵀA)⁻¹Aᵀ、可逆なら逆行列、0 の行列は 0
    let (a, b, c) = (17.0 / 12.0, 1.0 / 3.0, -5.0 / 12.0);
    same(&entries(&["A= ⟦1,1;1,2;1,3;1,4⟧"], "A^(+)", 2, 4), &[1.0, 0.5, 0.0, -0.5, -0.3, -0.1, 0.1, 0.3]);
    same(&entries(&["A= ⟦1,2;3,4;5,6⟧"], "A^(+)", 2, 3), &[-4.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0, 13.0 / 12.0, b, c]);
    near(a - b, 13.0 / 12.0);
    same(&entries(&["K= ⟦2,1;1,1⟧"], "K^(+)", 2, 2), &[1.0, -1.0, -1.0, 2.0]);
    same(&entries(&["Z= ⟦0,0,0;0,0,0⟧"], "Z^(+)", 3, 2), &[0.0; 6]);
    // 積にも、行列をじかに書いても。定義の右辺でも、名前を付けたものをまた使っても
    same(&entries(&["A= ⟦1,2;2,4⟧", "P=A A^(+)"], "P", 2, 2), &[0.2, 0.4, 0.4, 0.8]);
    same(&entries(&["A= ⟦1,2;2,4⟧"], "(2A)^(+)", 2, 2), &[0.02, 0.04, 0.04, 0.08]);
    same(&entries(&[], " ⟦3,0;0,0⟧^(+)", 2, 2), &[1.0 / 3.0, 0.0, 0.0, 0.0]);
}

/// 4 つの性質: AXA = A・XAX = X・AX と XA は対称
#[test]
fn the_four_properties_of_the_pseudo_inverse() {
    for (a, r, c) in [("⟦1,2;2,4⟧", 2, 2), ("⟦1,2,3;4,5,6⟧", 2, 3), ("⟦1,0,1;2,0,2;0,1,1⟧", 3, 3), ("⟦sqrt(2),1;2,sqrt(2)⟧", 2, 2), ("⟦1,2,3,4;2,4,6,8;1,1,1,1⟧", 3, 4)] {
        let def = format!("A= {a}");
        let d = [def.as_str(), "X=A^(+)"];
        same(&entries(&d, "A X A", r, c), &entries(&d, "A", r, c));
        same(&entries(&d, "X A X", c, r), &entries(&d, "X", c, r));
        same(&entries(&d, "A X", r, r), &entries(&d, "(A X)^(T)", r, r));
        same(&entries(&d, "X A", c, c), &entries(&d, "(X A)^(T)", c, c));
    }
}

/// 座標・スライダーが入った行列。スライダーで階数が落ちる所も続けて使える
#[test]
fn pseudo_inverses_with_letters() {
    // (x, x)ᵀ の A⁺ は (1, 1)/(2x)、(x,2x;2x,4x) は Aᵀ/(25x²)
    near(value(&["A= ⟦x,2x;2x,4x⟧", "B=A^(+)"], "B_(1,2)"), 2.0 / (25.0 * 0.3));
    let at = |a: f64| Sheet::new(&["A= ⟦a,1;1,1⟧", "B=A^(+)", "y=B_(1,1)"]).param("a", a).graph(2, &[0.0])[0];
    near(at(2.0), 1.0);
    near(at(1.0), 0.25);
    near(at(3.0), 0.5);
    // 複素数: (1, i) の A⁺ は共役転置の半分。A A⁺ = 1
    near(value(&["A= ⟦1,i;2,2i⟧", "P=A A^(+)A"], "abs(P_(1,2))"), 1.0);
    near(value(&["A= ⟦1,i;2,2i⟧", "B=A^(+)"], "Im(B_(2,1))"), -0.1);
}

#[test]
fn the_plus_belongs_to_matrices_only() {
    // 今までどおりの誤り・正の数の集合
    assert!(Sheet::new(&["y=x^(+)"]).error(0).contains("値が必要"));
    assert!(Sheet::new(&["f(x)=x^2", "y=f^(+)"]).read(1).is_err());
    // 同じ名前のスライダーがあれば、pinv・cond も今までどおり積
    assert_eq!(Sheet::new(&["y={cond}(x+1)"]).param("cond", 2.0).graph(0, &[1.0]), [4.0]);
}

#[test]
fn singular_values_and_condition_numbers() {
    let m = ["M= ⟦3,0;4,5⟧"];
    near(value(&m, "{sigma}_(min)(M)"), 5f64.sqrt());
    near(value(&m, "{sigma}_(max)(M)"), 45f64.sqrt());
    near(value(&m, "{sigma}_(min)M"), 5f64.sqrt());
    near(value(&m, "{cond}(M)"), 3.0);
    near(value(&m, "{sigma}_(min)(M)^(2)+1"), 6.0);
    // 正方でない・階数が落ちた・1 × 1・ベクトル
    near(value(&[], "{sigma}_(max)( ⟦1,2;2,4;2,4⟧)"), 45f64.sqrt());
    assert_eq!(value(&[], "{sigma}_(min)( ⟦1,2,3;4,5,6;7,8,9⟧)"), 0.0);
    near(value(&["p=(3,4)"], "{sigma}_(min)(p)"), 5.0);
    near(value(&["D= ⟦2,0,0;0,3,0;0,0,8⟧"], "{cond}(D)"), 4.0);
    assert!(Sheet::new(&["A= ⟦1,2;2,4⟧", "{cond}(A)"]).kind(1).contains("= ∞"));
    assert!(Sheet::new(&["M= ⟦3,0;4,5⟧", "{cond}(M)"]).kind(1).starts_with("条件数 cond = 3（"));
}

#[test]
fn spectral_radii_and_the_letter_rho() {
    let m = ["M= ⟦0,-2;2,0⟧", "T= ⟦2,5,7;0,-3,1;0,0,1⟧"];
    near(value(&m, "rho (M)"), 2.0);
    near(value(&m, "rho (T)"), 3.0);
    near(value(&m, "2rho (M)+rho (T)^(2)"), 13.0);
    near(value(&m, "rho (x M)"), 0.6);
    near(value(&["Z= ⟦0,1;0,0⟧"], "rho (Z)"), 0.0);
    // 正方でなければ誤り。ρ のスライダーがあるか、行列でなければ、今までどおり積
    assert!(Sheet::new(&["y=rho ( ⟦1,2,3;4,5,6⟧)"]).error(0).contains("正方行列"));
    assert_eq!(Sheet::new(&["y=rho (x+1)^(2)"]).param("rho", 3.0).graph(0, &[1.0]), [12.0]);
    assert_eq!(Sheet::new(&["k=(1,2)", "y=rho (k_1+x)^(2)"]).param("rho", 3.0).graph(1, &[1.0]), [12.0]);
    assert_eq!(Sheet::new(&["M= ⟦1,2;3,4⟧", "B=rho (M)", "y=B_(2,1)"]).param("rho", 2.0).graph(2, &[0.0]), [6.0]);
}

/// 閉じた式（2 × 2）と、点ごとの数（3 × 3 に広げたもの）が同じ値。複素数も
#[test]
fn closed_forms_agree_with_the_numbers() {
    for x in [-1.3, 0.2, 0.9, 2.7] {
        let at = |defs: &[&str], e: &str| {
            let row = format!("y={e}");
            let mut rows = defs.to_vec();
            rows.push(&row);
            Sheet::new(&rows).graph(defs.len(), &[x])[0]
        };
        let small = ["A= ⟦x,2+x;x^2-1,3⟧", "C= ⟦x+i,2;1-i,x^2⟧"];
        // 大きい σ・ρ は、0 か大きい数を足した行列でも変わらない
        let big = ["A= ⟦x,2+x,0;x^2-1,3,0;0,0,0⟧", "C= ⟦x+i,2,0;1-i,x^2,0;0,0,0⟧"];
        let wide = ["A= ⟦x,2+x,0;x^2-1,3,0;0,0,99⟧", "C= ⟦x+i,2,0;1-i,x^2,0;0,0,99⟧"];
        for n in ["A", "C"] {
            near(at(&small, &format!("{{sigma}}_(max)({n})")), at(&big, &format!("{{sigma}}_(max)({n})")));
            near(at(&small, &format!("{{sigma}}_(min)({n})")), at(&wide, &format!("{{sigma}}_(min)({n})")));
            near(at(&small, &format!("rho ({n})")), at(&big, &format!("rho ({n})")));
        }
    }
}

/// 行列の値が入った曲線・面・集合: zI − A の最小の特異値
#[test]
fn level_curves_of_the_smallest_singular_value() {
    // A = 0 なら |z|。A = (0,1;0,0) の原点では 0、(z = 1) では (√5 − 1)/2
    let s = Sheet::new(&["A= ⟦0,1;0,0⟧", "{sigma}_(min)(zI-A)=0.5"]);
    assert!(s.kind(1).contains("z は x + iy と読みました"), "{}", s.kind(1));
    near(value(&["A= ⟦0,1;0,0⟧"], "{sigma}_(min)(I-A)"), (5f64.sqrt() - 1.0) / 2.0);
    // 描いた曲線の点が、本当に σ_min = 1/2 の上: 円 |z| = r で r√(r²+…) … 正規でない行列なので σ_min(z) = (√(4r²+1) − 1)/2 → r = √3/2
    for (defs, r) in [("A= ⟦0,1;0,0⟧", 3f64.sqrt() / 2.0), ("A= ⟦0,0;0,0⟧", 0.5), ("A= ⟦0,1,0;0,0,0;0,0,0⟧", 0.0)] {
        let mut s = Sheet::new(&[defs, "{sigma}_(min)(zI-A)=0.5"]);
        s.view = [-2.0, 2.0, -2.0, 2.0, -2.0, 2.0];
        let m = s.mesh(1);
        let p: Vec<f64> = m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| (p[0] as f64).hypot(p[1] as f64)).collect();
        assert!(!p.is_empty(), "{defs}");
        if r > 0.0 {
            let (lo, hi) = p.iter().fold((f64::MAX, 0f64), |(a, b), v| (a.min(*v), b.max(*v)));
            // 線の帯の幅の分だけ外れる
            assert!(lo > r - 0.03 && hi < r + 0.03, "{defs}: {lo}〜{hi}、正しくは {r}");
        }
    }
    // 名前を付けた関数・複素数の集合・x, y で書いた式でも同じ
    assert!(Sheet::new(&["A= ⟦0,1;0,0⟧", "g(z)={sigma}_(min)(zI-A)", "g(x+i y)=0.5"]).kind(2).starts_with("陰関数"));
    assert!(Sheet::new(&["A= ⟦0,1;0,0⟧", "S=⦃z∣(z∈ℂ)∧( {sigma}_(min)(zI-A)<0.5)⦄"]).kind(1).contains("複素平面の集合"));
    assert!(Sheet::new(&["A= ⟦0,1;0,0⟧", "abs(z)<1,{sigma}_(min)(zI-A)<0.5"]).kind(1).contains("読みました"));
    // z に行の x・y が混じる行と、左辺の z は、座標のまま
    assert!(!Sheet::new(&["{sigma}_(min)( ⟦x,z;1,y⟧)=1"]).kind(0).contains("読みました"));
    assert!(!Sheet::new(&["z={sigma}_(min)( ⟦1,z;1,2⟧)"]).kind(0).contains("読みました"));
}

#[test]
fn sliders_do_not_rebuild_the_shader() {
    for (rows, k) in [
        (vec!["A= ⟦0,a;0,1⟧", "{sigma}_(min)(zI-A)<b"], 1),
        (vec!["A= ⟦0,a;b,1⟧", "rho (xA+yI)<1"], 1),
        (vec!["A= ⟦0,a;b,1⟧", "{cond}(xA+yI)<3"], 1),
        (vec!["A= ⟦a,1;b,2⟧", "B=A^(+)", "x B_(1,1)+y B_(1,2)<1"], 2),
    ] {
        let mut seen: Vec<String> = Vec::new();
        for a in [-1.7, -0.6, 0.0, 0.5, 1.0, 2.0] {
            for b in [0.1, 0.45, 1.0] {
                let g = Sheet::new(&rows).param("a", a).param("b", b).mesh(k).gpu2d_glsl();
                assert!(!g.is_empty(), "{} は GPU で描けるはず", rows[k]);
                if !seen.contains(&g) {
                    seen.push(g);
                }
            }
        }
        // A⁺ だけは、階数が落ちる値（a = 1/2, b = 1）でもう 1 通り
        assert!(seen.len() <= if k == 2 { 2 } else { 1 }, "{}: {} 通り", rows[k], seen.len());
    }
}

/// 導関数: σ_max(xA) の傾きは σ_max(A)（x > 0）。3 × 3 の数で求める道も
#[test]
fn values_can_be_differentiated() {
    near(Sheet::new(&["M= ⟦3,0;4,5⟧", "f(x)={sigma}_(max)(xM)", "y=f'(x)"]).graph(2, &[0.7])[0], 45f64.sqrt());
    let v = Sheet::new(&["D= ⟦2,0,0;0,3,0;0,0,8⟧", "f(x)={sigma}_(min)(xD)", "y=f'(x)"]).graph(2, &[0.7])[0];
    assert!((v - 2.0).abs() < 1e-6, "{v}");
}

// ---- 4 つの部分空間 ----

#[test]
fn four_subspaces_of_a_square_matrix() {
    let sheet = Sheet::new(&["A= ⟦1,2;2,4⟧"]);
    // ⚙ を入れなければ、今までの図
    assert!(!matches!(sheet.read(0).unwrap().plot, Plot::Scene(_)));
    let s = sheet.clone().set("linalg", "four").set("side", "input").scene(0);
    assert_eq!(s.feature, "subspaces");
    assert!(s.notes[0].contains("行空間 = span{(1, 2)}（1 次元）、核 = span{(2, −1)}（1 次元）"), "{}", s.notes[0]);
    // 行空間は y = 2x、核は x + 2y = 0 の上。原点が中心
    for p in line(&s, "行空間") {
        near(p[1], 2.0 * p[0]);
    }
    for p in line(&s, "核") {
        near(p[0], -2.0 * p[1]);
    }
    // 直角の印の 3 点
    let mark = points(s.lines.iter().find(|l| l.role == Role::Aux && l.len() == 3).unwrap());
    near((mark[0][0] - mark[1][0]) * (mark[2][0] - mark[1][0]) + (mark[0][1] - mark[1][1]) * (mark[2][1] - mark[1][1]), 0.0);
    // 並べると、左右に同じだけずれる
    let s = sheet.clone().set("linalg", "four").scene(0);
    let mid = |p: &[[f64; 3]]| (p[0][0] + p[1][0]) / 2.0;
    near(mid(&line(&s, "行空間")), -mid(&line(&s, "像")));
    assert!(mid(&line(&s, "像")) > 0.0);
    assert_eq!(sheet.set("linalg", "four").kind(0), "A の定義（A の 4 つの部分空間（2×2、階数 1））");
}

#[test]
fn four_subspaces_of_other_shapes() {
    // 2 × 3: 入力側は 3 次元で、行空間は平面、核は (1,−2,1)
    let sheet = Sheet::new(&["A= ⟦1,2,3;4,5,6⟧", "A"]).set("linalg", "four");
    let s = sheet.scene(1);
    assert!(s.notes.iter().any(|n| n.contains("入力側は 3 次元なので描けません（3D 表示にすると描けます）")), "{:?}", s.notes);
    let s = sheet.clone().solid().set("side", "input").scene(1);
    let k = line(&s, "核");
    near(k[1][1], -2.0 * k[1][0]);
    near(k[1][2], k[1][0]);
    assert_eq!(s.fills.len(), 1);
    // 平面の角は、どれも核に直角
    for p in points(&s.fills[0]) {
        near(p[0] * k[1][0] + p[1] * k[1][1] + p[2] * k[1][2], 0.0);
    }
    // 4 次元の側は描かず、数だけ書く
    let s = Sheet::new(&["A= ⟦1,0,0,0;0,1,0,0⟧"]).set("linalg", "four").solid().scene(0);
    assert!(s.notes.iter().any(|n| n == "入力側は 4 次元なので描けません"), "{:?}", s.notes);
    assert!(s.notes[0].contains("（2 次元）"));
    // 可逆: 核は {0}、行空間は全体。0 の行列: 核が全体
    let s = Sheet::new(&["A= ⟦2,1;1,1⟧"]).set("linalg", "four").scene(0);
    assert!(s.notes[0].contains("行空間 = ℝ²の全体、核 = {0}"), "{}", s.notes[0]);
    let s = Sheet::new(&["A= ⟦0,0;0,0⟧"]).set("linalg", "four").scene(0);
    assert!(s.kind.contains("階数 0") && s.notes[0].contains("行空間 = {0}、核 = ℝ²の全体"), "{}", s.notes[0]);
    // スライダーで階数が変わる
    let s = Sheet::new(&["A= ⟦a,2;2,4⟧"]).set("linalg", "four");
    assert!(s.clone().param("a", 1.0).kind(0).contains("階数 1") && s.param("a", 1.5).kind(0).contains("階数 2"));
}

#[test]
fn a_vector_splits_into_two_parts() {
    // x = (3, 1) = (1, 2) + (2, −1)。A x = A(1, 2) = (5, 10)
    let s = Sheet::new(&["A= ⟦1,2;2,4⟧"]).set("linalg", "four").set("side", "input").set("qx", 3).set("qy", 1).scene(0);
    let (_, r) = arrow(&s, "xᵣ");
    let (_, n) = arrow(&s, "xₙ");
    near(r[0], 1.0);
    near(r[1], 2.0);
    near(n[0], 2.0);
    near(n[1], -1.0);
    assert!(s.notes.iter().any(|t| t.contains("x = (3, 1) → Ax = (5, 10)")), "{:?}", s.notes);
    assert_eq!(s.handles[0].write[0], Write::Setting("qx".into()));
    assert!(Sheet::new(&["A= ⟦1,2;2,4⟧"]).set("linalg", "four").set("vector", false).scene(0).arrows.is_empty());
}

// ---- Ax = b ----

#[test]
fn least_squares_when_there_is_no_solution() {
    // 直線の当てはめ: (0,1), (1,2), (2,4) に p + q t。正規方程式 3p+3q=7, 3p+5q=10 → p = 5/6, q = 3/2
    let rows = ["A= ⟦1,0;1,1;1,2⟧", "b=(1,2,4)", "Ax=b"];
    let s = Sheet::new(&rows).solid().scene(2);
    assert!(s.kind.contains("解けない。最小二乗解 x⁺ = (0.833333, 1.5)"), "{}", s.kind);
    // 残差 (1/6, −1/3, 1/6) は像に直角
    let a = s.arrows.iter().find(|a| a.role == Role::Warn).unwrap();
    let (from, to) = (a.from, a.to);
    let r = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    near(r[0] + r[1] + r[2], 0.0);
    near(r[1] + 2.0 * r[2], 0.0);
    near(r[0], 1.0 / 6.0);
    // 2D でも、入力側は描いて、出力側は知らせる
    assert!(Sheet::new(&rows).scene(2).notes.iter().any(|n| n.contains("出力側は 3 次元")));
    // 太い字の x・じかに書いた b
    assert_eq!(Sheet::new(&["A= ⟦1,0;1,1;1,2⟧", "{vec_b}=(1,2,4)", "A {vec_x} = {vec_b}"]).solid().scene(2).kind, s.kind);
    assert_eq!(Sheet::new(&["A= ⟦1,0;1,1;1,2⟧", "Ax=(1,2,4)"]).solid().scene(1).kind, s.kind);
}

#[test]
fn all_the_solutions_are_parallel_to_the_kernel() {
    // x + 2y = 5 の解: 最小の長さは (1, 2)、向きは (2, −1)
    let s = Sheet::new(&["A= ⟦1,2;2,4⟧", "b=(5,10)", "Ax=b"]).set("side", "input").scene(2);
    assert!(s.kind.contains("解の全部（1 次元。最小の長さの解は (1, 2)）"), "{}", s.kind);
    for p in line(&s, "解の全部") {
        near(p[0] + 2.0 * p[1], 5.0);
    }
    near(arrow(&s, "x⁺").1[1], 2.0);
    // 解けないときも、最小にする x の全部は同じ向き: b = (5, 0) の射影は (1, 2)。x + 2y = 1
    let s = Sheet::new(&["A= ⟦1,2;2,4⟧", "b=(5,0)", "Ax=b"]).set("side", "input").scene(2);
    for p in line(&s, "最小二乗解の全部") {
        near(p[0] + 2.0 * p[1], 1.0);
    }
    assert!(s.kind.contains(&format!("残差の長さ {}", "4.472136")), "{}", s.kind);
    // 1 つに決まる
    assert!(Sheet::new(&["A= ⟦2,1;1,1⟧", "b=(3,2)", "Ax=b"]).kind(2).contains("の解 x = (1, 1)"));
    // 3 次元で、解が平面（x + y + z = 3）
    let s = Sheet::new(&["A= ⟦1,1,1;2,2,2⟧", "Ax=(3,6)"]).solid().set("side", "input").scene(1);
    for p in points(s.fills.iter().find(|l| l.name == "解の全部").unwrap()) {
        near(p[0] + p[1] + p[2], 3.0);
    }
}

#[test]
fn equations_that_are_not_ours_stay() {
    // b が無い・大きさが合わない
    assert!(Sheet::new(&["A= ⟦1,2;2,4⟧", "Ax=b"]).error(1).contains("b = (…) の行を足す"));
    assert!(Sheet::new(&["A= ⟦1,2;2,4⟧", "b=(1,2,3)", "Ax=b"]).error(2).contains("2 成分のベクトル"));
    // 座標で書いた方程式は、⚙ を入れたときだけ
    let s = Sheet::new(&["A= ⟦1,2;2,4⟧", "A ⟦x;y⟧ = ⟦1;1⟧"]);
    assert!(s.error(1).contains("解がありません"));
    assert!(s.set("linalg", "fit").kind(1).contains("最小二乗解 x⁺ = (0.12, 0.24)"));
    // 大文字の数の係数は、今までどおり
    assert!(!matches!(Sheet::new(&["Ax=y"]).param("A", 2.0).read(0).unwrap().plot, Plot::Scene(_)));
}

// ---- 直交化 ----

#[test]
fn vectors_are_made_orthogonal_step_by_step() {
    let s = Sheet::new(&["B=[(1,1),(2,0)]"]).set("linalg", "qr").scene(0);
    assert_eq!(s.notes[0], "w₁ = (1, 1)、w₂ = (1, −1)");
    near(arrow(&s, "w₂").1[1], -1.0);
    let f = s.frames.as_ref().unwrap();
    // 初めのコマは元の並び、押す前の絵は終わりのコマ
    assert_eq!((f.at, f.texts[0].as_str()), (f.times.len() - 1, "元の並び"));
    assert!(f.texts[1].contains("v₂ から w₁ の向きの射影 (1, 1) を引く"), "{}", f.texts[1]);
    // 途中のどのコマでも、動くベクトル = v₂ − t (1, 1)（矢印 1 本は 6 個。元 2 本 → 今 2 本 → 引く射影）
    let one = 6 * s.arrows.len();
    for k in 1..f.times.len() - 1 {
        let to = &f.tracks[0].data[k * one + 3 * 6 + 3..k * one + 4 * 6];
        near(to[0], 2.0 - f.times[k]);
        near(to[1], -f.times[k]);
    }
    // 長さを 1 に
    let s = Sheet::new(&["B=[(3,4),(1,0)]"]).set("linalg", "qr").set("unit", true).scene(0);
    assert_eq!(s.notes[0], "w₁ = (0.6, 0.8)、w₂ = (0.8, −0.6)");
}

#[test]
fn dependent_vectors_become_zero() {
    let s = Sheet::new(&["B=[(1,0,1),(0,1,1),(1,1,2)]"]).set("linalg", "qr").solid().scene(0);
    assert!(s.kind.contains("3 本 → 直交する 2 本"), "{}", s.kind);
    assert_eq!(s.notes[1], "v₃ は射影を引くと 0 になる（v₁, v₂ の 1 次結合）");
    assert!(s.frames.unwrap().texts.iter().any(|t| t.ends_with("→ 0 になる")));
    // わずかに違えば、残る（有理数で決める）
    let s = Sheet::new(&["B=[(1,0),(1,0.0000000001)]"]).set("linalg", "qr").scene(0);
    assert!(s.kind.contains("直交する 2 本"), "{}", s.kind);
    // 0 ベクトル・行列の列・@gramschmidt・4 成分・成分の数が違う
    assert!(Sheet::new(&["[(0,0),(1,2)]"]).set("linalg", "qr").scene(0).notes.iter().any(|n| n == "v₁ は 0 ベクトルなので除きます"));
    assert_eq!(Sheet::new(&["A= ⟦1,2;1,0⟧"]).set("linalg", "qr").scene(0).notes[0], "w₁ = (1, 1)、w₂ = (1, −1)");
    assert_eq!(Sheet::new(&["@gramschmidt((1,1),(2,0))"]).set("linalg", "qr").scene(0).notes[0], "w₁ = (1, 1)、w₂ = (1, −1)");
    let s = Sheet::new(&["[(1,0,0,1),(1,1,0,0)]"]).set("linalg", "qr").scene(0);
    assert_eq!(s.notes[0], "w₁ = (1, 0, 0, 1)、w₂ = (0.5, 1, 0, −0.5)");
    assert!(s.arrows.is_empty() && s.notes[1].contains("4 次元"));
}

/// 表示する軸を替えても、絵の点は画面の軸に合う・基準の広さは覚えさせる
#[test]
fn the_size_of_the_figure_is_kept() {
    let mut s = Sheet::new(&["A= ⟦1,2;2,4⟧"]).set("linalg", "four");
    assert_eq!(s.scene(0).keep, [("reach".to_string(), "4".to_string())]);
    // 覚えた広さは、表示範囲を変えても動かない
    let before = line(&s.clone().set("reach", 4).scene(0), "核");
    s.view = [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0];
    assert_eq!(line(&s.clone().set("reach", 4).scene(0), "核"), before);
    assert_eq!(s.scene(0).keep[0].1, "0.4");
}

// ---- 厳密値 ----

/// 厳密値の道の答え（LaTeX）
fn exact(defs: &str, e: &str) -> String {
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    let r = graph_core::exact::evaluate(e, &params);
    assert!(matches!(r.outcome, graph_core::exact::Outcome::Found(_)), "{e}: {:?}", r.outcome);
    r.latex.replace(' ', "")
}

#[test]
fn exact_values_are_fractions_and_roots() {
    let a = "A= ⟦1,2;2,4⟧\nT= ⟦1,0;1,1;1,2⟧\nM= ⟦3,0;4,5⟧\nG= ⟦1,1;1,0⟧\nR= ⟦0,-2;2,0⟧";
    // A⁺ = Aᵀ/25
    let p = exact(a, "A^(+)");
    for f in [r"\frac{1}{25}", r"\frac{2}{25}", r"\frac{4}{25}"] {
        assert!(p.contains(f), "{p}");
    }
    // 最小二乗: (p, q) = (5/6, 3/2)
    let p = exact(a, "T^(+)(1,2,4)");
    assert!(p.contains(r"\frac{5}{6}") && p.contains(r"\frac{3}{2}"), "{p}");
    assert_eq!(exact(a, "{sigma}_(min)(M)"), r"\sqrt{5}");
    assert_eq!(exact(a, "{sigma}_(max)(M)"), r"3\sqrt{5}");
    assert_eq!(exact(a, "{cond}(M)"), "3");
    assert_eq!(exact(a, "{sigma}_(min)(A)"), "0");
    assert_eq!(exact(a, "rho (R)"), "2");
    // フィボナッチの行列: 黄金比
    let g = exact(a, "rho (G)");
    assert!(g.contains(r"\sqrt{5}") && g.contains('2'), "{g}");
}

/// サンプルの行は、スライダーの範囲の全部で誤りが無い（web/src/lib/samples/views/subspaces.ts）
#[test]
fn sample_rows_work_over_the_whole_range() {
    for k in 0..=20 {
        let t = k as f64 / 20.0;
        let four = Sheet::new(&["A= ⟦0.5,a;0.25,0.5⟧"]).param("a", 2.0 * t).set("linalg", "four").set("reach", 4);
        assert!(four.kind(0).contains(if k == 10 { "階数 1" } else { "階数 2" }), "{}", four.kind(0));
        assert_eq!(four.scene(0).lines.is_empty(), false);
        for e in ["0.1", "0.3", "0.6"] {
            let row = format!("{{sigma}}_(min)(zI-A)={e}");
            let s = Sheet::new(&["A= ⟦0,c;0,1⟧", &row]).param("c", 6.0 * t);
            assert!(!s.mesh(1).positions().is_empty(), "c = {}", 6.0 * t);
        }
        let h = -1.0 + 5.0 * t;
        let fit = Sheet::new(&["A= ⟦1,0;1,1;1,2⟧", "b=(1,h,3)", "Ax=b"]).param("h", h).solid().set("side", "output").set("reach", 3);
        assert_eq!(fit.kind(2).contains("解けない"), (h - 2.0).abs() > 1e-12, "h = {h}: {}", fit.kind(2));
    }
}
