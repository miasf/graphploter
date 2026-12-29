//! 縮約の順とテンソルネットワークの図（`core/src/tensors/networks.rs`・`core/src/views/networks.rs`）の行のテスト。
//! 届く文は `latexToText` の出力（`web/src/lib/latexNetworks.test.ts` が同じ文を留めている）。答えは手で計算した値

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Role, Scene, Target};
use view::Sheet;

/// 最後の行の絵
fn last(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

fn notes(rows: &[&str]) -> String {
    let s = last(rows);
    format!("{}\n{}", s.kind, s.notes.join("\n"))
}

fn error(rows: &[&str]) -> String {
    Sheet::new(rows).error(rows.len() - 1)
}

/// 文が全部入っているか
fn says(rows: &[&str], words: &[&str]) {
    let text = notes(rows);
    for w in words {
        assert!(text.contains(w), "「{w}」が無い: {rows:?}\n{text}");
    }
}

fn denies(rows: &[&str], words: &[&str]) {
    let text = notes(rows);
    for w in words {
        assert!(!text.contains(w), "「{w}」がある: {rows:?}\n{text}");
    }
}

const SHAPES: [&str; 3] = ["A∈ℝ^(50×3)", "B∈ℝ^(3×80)", "C∈ℝ^(80×2)"];
const TWO: [&str; 3] = ["A=⟦1,2;3,4⟧", "B=⟦0,1;1,1⟧", "C=⟦2,0;1,1⟧"];

fn with<'a>(rows: &[&'a str], last: &'a str) -> Vec<&'a str> {
    rows.iter().copied().chain([last]).collect()
}

// ---------------------------------------------------------------------------
// 費用
// ---------------------------------------------------------------------------

#[test]
fn the_example_of_three_matrices() {
    // (AB)C: 50·3·80 + 50·80·2 = 20000、A(BC): 3·80·2 + 50·3·2 = 780
    for line in ["{contractionorder}(A,B,C)", "{contractionorder}(ABC)", "{contractionorder} ( @sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))"] {
        says(&with(&SHAPES, line), &["① A(BC): 掛け算 780 回、途中の最大 6 個、同時に持つ数 556 個", "② (AB)C: 掛け算 20,000 回、途中の最大 4,000 個、同時に持つ数 4,550 個", "③ (AC)B: 掛け算 48,000 回"]);
    }
    says(&with(&SHAPES, "{network}(ABC)"), &["掛け算が最小の順は A(BC)（780 回）。途中の最大 6 個も、いちばん小さい"]);
    // 括弧を書いた式は、書いたとおりに
    says(&with(&SHAPES, "{network}((AB)C)"), &["式の括弧のとおり (AB)C）: 掛け算 20,000 回", "最小の順は A(BC)（780 回）"]);
    says(&with(&SHAPES, "{network}(A(BC))"), &["式の括弧のとおり A(BC)）: 掛け算 780 回"]);
}

#[test]
fn fewest_products_is_not_always_the_smallest_middle() {
    let rows = ["P∈ℝ^(1×3)", "Q∈ℝ^(3×10)", "R∈ℝ^(10×3)", "{contractionorder}(P,Q,R)"];
    says(&rows, &["掛け算が最小の順は (PQ)R（60 回、途中 10 個）、途中が最小の順は P(QR)（99 回、途中 9 個）で、2 つは違います"]);
    denies(&with(&SHAPES, "{contractionorder}(A,B,C)"), &["2 つは違います"]);
    // ボタンで順を替える
    let sheet = Sheet::new(&rows);
    let shown = |key: &str| sheet.clone().set("order", key).scene(3);
    assert!(shown("middle").notes[1].contains("途中が最小の順 P(QR)）: 掛け算 99 回"));
    assert!(shown("products").notes[1].contains("掛け算が最小の順 (PQ)R）: 掛け算 60 回"));
    assert!(shown("left").notes[1].contains("左から順に (PQ)R"));
    let s = shown("left");
    let sets: Vec<&Act> = s.actions.iter().map(|a| &a.what).collect();
    assert_eq!(sets, [&Act::Set("order".into(), "products".into()), &Act::Set("order".into(), "middle".into()), &Act::Set("order".into(), "left".into())]);
}

#[test]
fn sizes_written_in_other_ways() {
    // 1 行に並べた宣言・M_{m,n}(ℝ)・Σ の範囲・スライダーの大きさ
    says(&["A∈ℝ^(50×3),B∈ℝ^(3×80),C∈ℝ^(80×2)", "{network}(ABC)"], &["780 回"]);
    says(&["A∈M_(50,3)(ℝ)", "B∈M_(3,80)(ℝ)", "C∈M_(80,2)(ℝ)", "{network}(ABC)"], &["780 回"]);
    says(&["{network}(@sum(i,1,50) @sum(j,1,3) @sum(k,1,80) @sum(l,1,2) A_(ij)B_(jk)C_(kl))"], &["番号の大きさ: i = 50、j = 3、k = 80、l = 2", "外に出る番号なし"]);
    says(&["{network}(@sumset((j,k); 1<=j<=3,1<=k<=80) A_(ij)B_(jk)C_(kl))"], &["j = 3、k = 80。番号 i, l の大きさが決まっていません"]);
    for a in ["M_(50×3)(ℝ)", "{Mat}_(50,3)(ℝ)", " {Mat} (50,3;ℝ)"] {
        let own = format!("A∈{a}");
        declares(&own, "50×3 の行列");
        says(&[&own, "B∈M_(3×80)(ℝ)", "C∈M_(80×2)(ℝ)", "{contractionorder}(A,B,C)"], &["A(BC): 掛け算 780 回", "(AB)C: 掛け算 20,000 回"]);
    }
    let sheet = Sheet::new(&["A∈ℝ^(n×n)", "B∈ℝ^(n×2)", "C∈ℝ^(2×7)", "{contractionorder}(ABC)"]);
    // (AB)C: 2n² + 14n、A(BC): 14n + 7n²
    let at = |n: f64| sheet.clone().param("n", n).scene(3);
    assert!(at(4.0).notes.iter().any(|t| t.contains("① (AB)C: 掛け算 88 回")));
    assert!(at(9.0).notes.iter().any(|t| t.contains("① (AB)C: 掛け算 288 回")));
    // スライダーを動かしても、説明の行とボタンの数は変わらない
    let lines = |n: f64| (at(n).notes.len(), at(n).actions.len());
    assert!((1..=12).all(|n| lines(n as f64) == lines(4.0)));
    assert!(sheet.clone().param("n", 4.0).read(3).unwrap().used_params.contains(&"n".to_string()));
}

#[test]
fn letters_for_the_sizes_give_a_formula() {
    let rows = ["A∈ℝ^(m×n)", "B∈ℝ^(n×p)", "C∈ℝ^(p×q)", "{contractionorder}(ABC)"];
    says(&rows, &["(AB)C: 掛け算 m·n·p + m·p·q 回、途中の成分 m·p 個", "A(BC): 掛け算 n·p·q + m·n·q 回", "どの順が最小かは決められません"]);
    denies(&rows, &["最小の順は"]);
    // 大きさの無い式
    says(&["{network}(@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))"], &["番号 i, j, k, l の大きさが決まっていません", "d_i·d_j·d_k + d_i·d_k·d_l", "決められません"]);
}

#[test]
fn huge_sizes_are_counted_exactly() {
    let n = "100000000000000000000";
    let rows = [format!("A∈ℝ^({n}×3)"), format!("B∈ℝ^(3×{n})"), format!("C∈ℝ^({n}×5)"), "{network}(ABC)".to_string()];
    // 3·10²⁰·5 + 10²⁰·3·5 = 3·10²¹
    says(&rows.iter().map(String::as_str).collect::<Vec<_>>(), &["A(BC)（3,000,000,000,000,000,000,000 回）"]);
}

#[test]
fn many_matrices() {
    // 20 個の 2×2: どの括弧の付け方でも 19 手 × 8 回
    says(&["A=⟦1,1;1,0⟧", "{network}(A^(20))"], &["行列 20 個の積", "括弧の付け方の中で掛け算が最小の順: 152 回", "値: (10946, 6765; 6765, 4181)"]);
    denies(&["A=⟦1,1;1,0⟧", "{network}(A^(20))"], &["全部の順を調べた"]);
    // 番号で書いた 15 個の環は候補だけ
    let letters = "abcdefghjkmnopq";
    let ring: String = (0..15).map(|k| format!("T_({}{})", &letters[k..k + 1], &letters[(k + 1) % 15..(k + 1) % 15 + 1])).collect();
    let line = format!("{{network}}(@sumset(({}); ⊤) {ring})", letters.chars().map(String::from).collect::<Vec<_>>().join(","));
    says(&["T=⟦1,1;1,0⟧", &line], &["候補", "最小とは言えません"]);
    // 14 個なら厳密
    says(&["A=⟦1,1;1,0⟧", "{network}(A^(14))"], &["掛け算が最小の順は", "全部の順を調べた"]);
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

#[test]
fn values_do_not_depend_on_the_order() {
    says(&with(&TWO, "{network}(ABC)"), &["値: (7, 3; 15, 7)。まとめる順 3 通りの全部で計算して、同じ値でした"]);
    says(&with(&TWO, "{network}(@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ki))"), &["値は数 1 つ", "値: 14。"]);
    says(&with(&TWO, "{network}( @tr (ABC))"), &["値は数 1 つ", "値: 14。"]);
    // 並びを変えると違う値: BAC = (3 4; 4 6)(2 0; 1 1)
    says(&with(&TWO, "{network}(BAC)"), &["値: (10, 4; 14, 6)"]);
    // 転置・逆行列・ベクトル・べき・前に掛けた数
    says(&with(&TWO, "{network}(A^(T)BC)"), &["値: (10, 4; 14, 6)"]);
    says(&["A=⟦1,2;3,4⟧", "u=(1,2)", "v=(3,4)", "{network}(u^(T)Av)"], &["値: 61"]);
    says(&["M=⟦1,2;3,4⟧", "{network}(M^(4))"], &["値: (199, 290; 435, 634)"]);
    says(&with(&TWO, "{network}(3ABC)"), &["値: (21, 9; 45, 21)", "前に掛けた数は、掛け算の数に入れません"]);
    // 分数・根号のまま
    says(&["A=⟦1/2,1;0,1⟧", "B=⟦sqrt(2),0;0,1⟧", "C=⟦1,0;0,3⟧", "{network}(ABC)"], &["値: (√2/2, 3; 0, 3)"]);
    // 番号を数で書いた成分
    says(&with(&TWO, "{network}(@sumset((j,k); ⊤) A_(1j)B_(jk)C_(k2))"), &["値: 3。"]);
}

#[test]
fn tensors_with_three_letters() {
    // T_ijk = i + j + k（2×2×2）、w = (1, 1): Σ_k T_ijk w_k = 2i + 2j + 3、もう一度 w で 4i + 12
    let rows = ["T_(ijk)=i+j+k, 1<=i<=2,1<=j<=2,1<=k<=2", "w=(1,1)", "{network}(@sumset((j,k); ⊤) T_(ijk)w_(j)w_(k))"];
    says(&rows, &["外に出る番号 i", "値: (16, 20)。まとめる順 3 通り"]);
    // 鎖の 3 つ（真ん中は番号 3 つ）に、R と R⁻¹ を挟んでも同じ。R = (2 1; 1 1)、逆は (1 −1; −1 2)
    let chain = ["G=⟦1,2;0,1⟧", "K=⟦1,0;1,1⟧", "H_(aqb)=a+q*b, 1<=a<=2,1<=q<=2,1<=b<=2", "R=⟦2,1;1,1⟧", "S=⟦1,-1;-1,2⟧"];
    let plain = "{network}(@sumset((a,b); ⊤) G_(pa)H_(aqb)K_(br))";
    let mixed = "{network}(@sumset((a,b,c,d); ⊤) G_(pc)R_(cd)S_(da)H_(aqb)K_(br))";
    let broken = "{network}(@sumset((a,b,c,d); ⊤) G_(pc)R_(cd)R_(da)H_(aqb)K_(br))";
    let value = |line: &str| last(&with(&chain, line)).notes.iter().find_map(|n| n.strip_prefix("値: ").and_then(|v| v.split('。').next()).map(str::to_string)).unwrap();
    assert_eq!(value(plain), value(mixed));
    assert_ne!(value(plain), value(broken));
    // p = q = r = 1: Σ G_1a H_a1b K_b1 = (2 + 3) + 2(3 + 4) = 19
    assert!(value(plain).contains("）19, "), "{}", value(plain));
    // 決めていない成分があるテンソルは、値を出さない
    let part = ["T_(ij1)=A_(ij)", "A=⟦1,2;3,4⟧", "T∈ℝ^(2×2×2)", "w=(1,1)", "{network}(@sumset((j,k); ⊤) T_(ijk)w_(j)w_(k))"];
    let text = notes(&part);
    assert!(text.contains("値は") && !text.contains("値: "), "{text}");
}

#[test]
fn sliders_inside_the_matrices_are_followed() {
    let sheet = Sheet::new(&["A=⟦1,a;0,1⟧", "B=⟦2,1;1,1⟧", "{network}(ABA)"]);
    let look = sheet.clone().param("a", 2.0).read(2).unwrap();
    assert!(look.used_params.contains(&"a".to_string()), "{:?}", look.used_params);
    assert!(look.used.contains(&"A".to_string()));
    // (1 a; 0 1)(2 1; 1 1)(1 a; 0 1) = (2+a, a(2+a)+1+a; 1, a+1)
    for (a, want) in [(2.0, "値: (4, 11; 1, 3)"), (-1.0, "値: (1, −1; 1, 0)")] {
        let s = sheet.clone().param("a", a).scene(2);
        assert!(s.notes.iter().any(|n| n.starts_with(want)), "{:?}", s.notes);
    }
}

#[test]
fn a_letter_shared_by_three() {
    // Σ_j A_ij B_jk C_jl: (1,1,1) は 1·0·2 + 2·1·1 = 2、(2,2,1) は 3·1·2 + 4·1·1 = 10
    let shared = with(&TWO, "{network}(@sumset(j; ⊤) A_(ij)B_(jk)C_(jl))");
    says(&shared, &["番号 i, k, l の", "2, 2, 4, 2, 4, 4, 10, 4", "1 つの点に集まる線"]);
    // δ_{abc} を入れた式と、同じ図・同じ値
    let delta = with(&TWO, "{network}(@sumset((a,b,c); ⊤) @cdiff(abc) A_(ia)B_(bk)C_(cl))");
    says(&delta, &["2, 2, 4, 2, 4, 4, 10, 4", "δ は、番号 a, b, c を 1 つの点にまとめたもの"]);
    let (a, b) = (last(&shared), last(&delta));
    assert_eq!(a.points.len(), 1);
    assert_eq!(a.points[0].len(), 1);
    assert_eq!(a.points[0].points, b.points[0].points);
    let paths = |s: &Scene| s.lines.iter().map(|l| l.points.iter().map(|v| v.to_bits()).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(paths(&a), paths(&b));
    // 2 つだけがつながる番号には、共有の点が無い
    assert!(last(&with(&TWO, "{network}(@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))")).points.is_empty());
}

#[test]
fn a_matrix_and_its_inverse_in_the_middle() {
    let rows = ["A=⟦1,2;3,4⟧", "R=⟦2,1;1,1⟧", "B=⟦0,1;1,1⟧", "{network}((AR)(R^(-1)B))"];
    // AB = (2 3; 4 7)
    says(&rows, &["値: (2, 3; 4, 7)"]);
    // R を 2 度掛ければ変わる: AR = (4 3; 10 7)、ARR = (11 7; 27 17)、ARRB = (7 18; 17 44)
    says(&["A=⟦1,2;3,4⟧", "R=⟦2,1;1,1⟧", "B=⟦0,1;1,1⟧", "{network}((AR)(RB))"], &["値: (7, 18; 17, 44)"]);
    // 逆行列の無い R
    assert!(error(&["A=⟦1,2;3,4⟧", "R=⟦2,1;4,2⟧", "B=⟦0,1;1,1⟧", "{network}((AR)(R^(-1)B))"]).contains("行列式が 0"));
}

#[test]
fn letters_are_summed_only_when_written() {
    // Σ_k だけなら、j は外に出る番号
    says(&with(&TWO, "{network}(@sumset(k; ⊤) A_(ij)B_(jk)C_(kl))"), &["足す番号 k、外に出る番号 i, j, l", "番号 j は 3 つ以上の所で使う"]);
    // Σ が無ければ、2 度出る番号を足す
    says(&with(&TWO, "{network}(A_(ij)B_(jk)C_(kl))"), &["足す番号 j, k、外に出る番号 i, l", "縮約の約束", "値: (7, 3; 15, 7)"]);
    // 入れ子の Σ は、括弧の順
    says(&with(&TWO, "{network}(@sumset(k; ⊤) (@sumset(j; ⊤) A_(ij)B_(jk))C_(kl))"), &["式の括弧のとおり (AB)C", "値: (7, 3; 15, 7)"]);
    // 内側の Σ と外側の Σ が同じ字でも、別の番号
    says(&with(&TWO, "{network}(@sumset(j; ⊤) (@sumset(j; ⊤) A_(1j)B_(j2))C_(j1))"), &["値: 9"]);
}

// ---------------------------------------------------------------------------
// 断る形
// ---------------------------------------------------------------------------

#[test]
fn what_cannot_be_drawn_is_said() {
    assert!(error(&["A=⟦1,2,3;3,4,5⟧", "B=⟦0,1;1,1⟧", "C=⟦2,0;1,1⟧", "{network}(ABC)"]).contains("大きさが合いません（A では 3、B では 2）"));
    assert!(error(&["A∈ℝ^(2×3)", "B∈ℝ^(4×2)", "{network}(@sumset(j; ⊤) A_(ij)B_(jk))"]).contains("番号 j の大きさが合いません（A では 3、B では 4）"));
    assert!(error(&["A∈ℝ^(2×3)", "{network}(@sum(j,1,4) A_(ij)B_(jk))"]).contains("番号 j は 4 まで動きますが、A のその軸の大きさは 3"));
    assert!(error(&["{network}(@sumset(j; ⊤) A_(i,j)B_(j+1,k))"]).contains("番号の式"));
    assert!(error(&["{network}(@sumset(j; ⊤) A_(ij)^(1/2)B_(jk))"]).contains("べき"));
    // Σ の無い式では、2 度出る番号を足す約束と紛れる
    assert!(error(&["{network}(A_(ij)^(2)B_(jk))"]).contains("べき"));
    // 共役か共役転置か決められない書き方・答えの番号の食い違い
    assert!(error(&with(&TWO, "{network}(@sumset(j; ⊤) A_(ij)^(∗)B_(jk))")).contains("共役転置の成分とも読めます"));
    assert!(error(&with(&TWO, "{network}(D_(mi)=@sumset(j; ⊤) A_(ij)B_(jk))")).contains("答えに書いた番号（m, i）と、外に出る番号（i, k）が違います"));
    assert!(error(&with(&TWO, "{network}({einsum}(\"ij,jk->iz\",A,B))")).contains("-> の右には、左にある番号だけ"));
    assert!(error(&with(&TWO, "{contractionorder}(\"ij,jk->ik\",A,B,C)")).contains("番号の組は 2 つ、テンソルは 3 つ"));
    assert!(error(&with(&TWO, "{network}((ABC)^(-1))")).contains("行列 1 つの逆行列だけ"));
    assert!(error(&with(&TWO, "{network}(@sumset(k; ⊤) @falling(AB,ijk)C_(kl))")).contains("軸が 2 本の式に、番号が 3 個"));
    assert!(error(&["{network}()"]).contains("書いてください"));
    assert!(error(&["{network}(A+B)"]).contains("図にできません"));
    assert!(error(&["T∈ℝ^(2×3×4)", "{network}(@sumset(k; ⊤) T_(jk)u_(k))"]).contains("軸が 3 本なのに、番号が 2 個"));
    assert!(error(&["A∈ℝ^(2×2)", "{network}(A_(3j)B_(jk))"]).contains("番号 3 はありません"));
    assert!(error(&["u=(1,2)", "A=⟦1,2;3,4⟧", "{network}(uAA)"]).contains("転置"));
}

// ---------------------------------------------------------------------------
// 式だけの行・宣言の行
// ---------------------------------------------------------------------------

#[test]
fn a_sum_with_free_letters_has_a_value_and_a_picture() {
    // 決まっていれば、値はテンソルの行（tensors.rs）が答え、ボタンが付く
    let rows = with(&TWO, "@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl)");
    let look = Sheet::new(&rows).read(3).unwrap();
    assert!(look.over.is_some_and(|s| s.actions.len() == 1), "{}", look.kind);
    says(&["@sum(j,1,3) @sum(k,1,4) A_(ij)B_(jk)C_(kl)"], &["値は出せません（A、B、C の成分が決まっていません）"]);
    // 決めた行列と決めていない行列が混ざる行は、今までの誤りのまま
    assert!(Sheet::new(&["A=⟦1,2;3,4⟧", "@sum(j,1,2) @sum(k,1,2) A_(ij)B_(jk)C_(kl)"]).read(1).is_err());
}

#[test]
fn rows_with_an_answer_only_get_a_button() {
    let button = |rows: &[&str]| -> Option<String> {
        let look = Sheet::new(rows).read(rows.len() - 1).unwrap();
        assert!(!matches!(look.plot, Plot::Scene(_)), "{rows:?} が別の絵になった");
        look.over.and_then(|s| match &s.actions.first()?.what {
            Act::AddRows(v) => Some(v[0].clone()),
            _ => None,
        })
    };
    assert_eq!(button(&with(&TWO, "ABC")).unwrap(), r"\operatorname{network}\left(ABC\right)");
    assert_eq!(button(&with(&TWO, "(AB)C")).unwrap(), r"\operatorname{network}\left(\left(AB\right)C\right)");
    assert_eq!(button(&with(&TWO, "D=ABC")).unwrap(), r"\operatorname{network}\left(ABC\right)");
    assert_eq!(button(&with(&TWO, "@tr (ABC)")).unwrap(), r"\operatorname{network}\left(\operatorname{tr}\left(ABC\right)\right)");
    assert_eq!(button(&with(&TWO, "@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ki)")).unwrap(), r"\operatorname{network}\left(\sum_{i,j,k}A_{i j}B_{j k}C_{k i}\right)");
    assert_eq!(button(&with(&TWO, "@sum(i,1,2) @sum(j,1,2) @sum(k,1,2) A_(ij)B_(jk)C_(ki)")).unwrap(), r"\operatorname{network}\left(\sum_{i=1}^{2}\sum_{j=1}^{2}\sum_{k=1}^{2}A_{i j}B_{j k}C_{k i}\right)");
    assert_eq!(button(&with(&TWO, "D_(il)=@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl)")).unwrap(), r"\operatorname{network}\left(\sum_{j,k}A_{i j}B_{j k}C_{k l}\right)");
    // 2 つの積・行列でないもの・Σ の番号の計算がある式には付かない
    for line in ["AB", "@sumset((i,j); ⊤) A_(ij)B_(ji)", "ABC+A", "@sum(i,1,3) i^2"] {
        assert_eq!(button(&with(&TWO, line)), None, "{line}");
    }
}

/// 行列の宣言だけの行（図は無い。`matrix_letters.rs`）
#[track_caller]
fn declares(row: &str, part: &str) {
    let kind = Sheet::new(&[row]).read(0).unwrap().kind;
    assert!(kind.contains(part), "{row}: {kind}");
}

#[test]
fn shapes_alone() {
    declares("A∈ℝ^(50×3)", "50×3 の行列（決めていない）");
    says(&["T∈ℝ^(2×3×4),u∈ℝ^(4)"], &["T は 2×3×4 のテンソル"]);
    // 決めた行列なら、今までどおり所属の行
    let look = Sheet::new(&["A=⟦1,2;3,4⟧", "A∈ℝ^(2×2)"]).read(1);
    assert!(!look.is_ok_and(|l| l.kind.contains("形だけ")));
}

#[test]
fn a_name_of_the_user_wins() {
    let look = Sheet::new(&["{network}(x)=x+1", "y={network}(2)"]).read(1);
    assert!(!look.is_ok_and(|l| l.kind.contains("テンソルネットワーク")));
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

#[test]
fn the_frames_follow_the_order() {
    let s = last(&with(&SHAPES, "{network}((AB)C)"));
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times, [0.0, 1.0, 2.0]);
    assert!(f.texts[1].contains("A と B をまとめる。番号 j について足す → 50×80。掛け算 12,000 回、ここまで 12,000 回"), "{}", f.texts[1]);
    assert!(f.texts[2].contains("AB と C をまとめる。番号 k について足す → 50×2。掛け算 8,000 回、ここまで 20,000 回"), "{}", f.texts[2]);
    assert_eq!(s.graphs[0].series[0].ys, [0.0, 12000.0, 20000.0]);
    // 手で足す番号の線は、その手だけ目立つ色の層に出る
    let k = s.lines.iter().position(|l| l.role == Role::Result).unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Lines(k)).unwrap();
    let unit = t.data.len() / 3;
    let wide = |at: usize| {
        let frame: Vec<f64> = t.data[at * unit..(at + 1) * unit].to_vec();
        frame.split(|v| v.is_nan()).filter(|p| p.len() > 3 && p.chunks(3).any(|q| q[0] != p[0] || q[1] != p[1])).count()
    };
    assert_eq!([wide(0), wide(1), wide(2)], [0, 1, 1]);
    // 絵の要らない頼みでも、文は同じ
    assert_eq!(s.labels.iter().filter(|l| l.role == Role::Main).map(|l| l.text.as_str()).collect::<Vec<_>>(), ["A", "B", "C"]);
}

#[test]
fn the_ring_closes_with_a_trace() {
    let s = last(&with(&TWO, "{network}(@sumset((i,j,k); ⊤) (A_(ij)B_(jk))C_(ki))"));
    let f = s.frames.unwrap();
    assert!(f.texts[2].contains("番号 i, k について足す → 数 1 つ"), "{}", f.texts[2]);
}

#[test]
fn trees_chains_rings_and_grids_are_drawn() {
    let shape = |line: &str| {
        let s = last(&[line]);
        // 丸の名前が重ならず、第 1 象限に収まる
        let at: Vec<[f64; 3]> = s.labels.iter().filter(|l| l.role == Role::Main).map(|l| l.at).collect();
        for (k, a) in at.iter().enumerate() {
            assert!((0.0..=10.0).contains(&a[0]) && (0.0..=10.0).contains(&a[1]), "{line} {a:?}");
            assert!(at[..k].iter().all(|b| (a[0] - b[0]).hypot(a[1] - b[1]) > 0.5), "{line}");
        }
        (at.len(), s.lines.iter().find(|l| l.role == Role::Main).unwrap().points.chunks(3).filter(|p| p[0].is_nan()).count())
    };
    // 鎖（右と左の番号・出る番号）: 線は 結び 3 + 外 4
    assert_eq!(shape("{network}(@sumset((a,b,c); ⊤) G_(pa)H_(aqb)K_(brc)L_(cs))"), (4, 7));
    // 環
    assert_eq!(shape("{network}(@sumset((a,b,c,d,e); ⊤) A_(ab)B_(bc)C_(cd)D_(de)E_(ea))"), (5, 5));
    // 木: 根 R の下に 2 つ、その下に 4 つの外の番号
    assert_eq!(shape("{network}(@sumset((a,b); ⊤) R_(ab)U_(apq)V_(brs))"), (3, 6));
    // 2×2 の格子
    assert_eq!(shape("{network}(@sumset((a,b,c,d); ⊤) P_(ab)Q_(bc)R_(cd)S_(da))"), (4, 4));
    // 同じ 2 つを 2 本でつなぐ・自分につながる輪・片方だけの足す番号
    assert_eq!(shape("{network}(@sumset((i,j); ⊤) A_(ij)B_(ij))"), (2, 2));
    assert_eq!(shape("{network}(@sumset((i,j); ⊤) A_(ii)B_(jk))"), (2, 3));
}

#[test]
fn labels_above_and_greek_letters() {
    says(&["{network}( @sumset(({alpha},{beta}); ⊤) A_(i {alpha})^((1))A_({alpha} j {beta})^((2))A_({beta} k)^((3)))"], &["足す番号 α, β、外に出る番号 i, j, k", "A⁽¹⁾A⁽²⁾"]);
    says(&["A=⟦1,2;3,4⟧", "{network}( @sumset((i_1,i_2); ⊤) A_(i_1i_2)A_(i_2i_1))"], &["足す番号 i_1, i_2", "値: 29"]);
    // 上に書いた番号
    says(&["{network}(T_(k)^(ij)u_(i)v_(j))"], &["足す番号 i, j、外に出る番号 k"]);
}

// ---------------------------------------------------------------------------
// 短い書き方・定義の式のまま・名前と次元を変えた式が、同じ答えになる
// ---------------------------------------------------------------------------

/// 値の文（まとめる順の数の前まで）
fn value(rows: &[&str]) -> String {
    let s = last(rows);
    s.notes.iter().find_map(|n| n.strip_prefix("値: ")).unwrap_or_else(|| panic!("値が無い: {rows:?} {:?}", s.notes)).split('。').next().unwrap().to_string()
}

fn judged(truth: bool, rows: &[&str]) {
    let k = Sheet::new(rows).read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

#[test]
fn one_product_in_every_notation() {
    // ABC = (7 3; 15 7)
    for line in [
        "{network}(ABC)",
        "{network}(D=ABC)",
        "{network}(@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))",
        "{network}(@sum(j,1,2) @sum(k,1,2) A_(ij)B_(jk)C_(kl))",
        "{network}(D_(il)=@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))",
        "{network}(@sumset(k; ⊤) @falling(AB,ik) C_(kl))",
        "{network}(@sumset(j; ⊤) A_(ij) @falling(BC,jl))",
        "{network}({einsum}(\"ij,jk,kl->il\",A,B,C))",
        "{network}(\"pq,qr,rs->ps\",A,B,C)",
        "{contractionorder}( ij,jk,kl->il ,A,B,C)",
        "{contractionorder}(\"ij,jk,kl\",A,B,C)",
        "{network}((C^(T)B^(T)A^(T))^(T))",
    ] {
        assert_eq!(value(&with(&TWO, line)), "(7, 3; 15, 7)", "{line}");
    }
    // 答えの番号の順を逆に書けば、転置
    for line in ["{network}(D_(li)=@sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))", "{network}({einsum}(\"ij,jk,kl->li\",A,B,C))", "{network}((ABC)^(T))", "{network}(C^(T)B^(T)A^(T))"] {
        assert_eq!(value(&with(&TWO, line)), "(7, 15; 3, 7)", "{line}");
    }
    // 真と偽の対: 順を変えない括弧・並びを変えた積・Σ の番号の付け方
    for (truth, line) in [
        (true, "(AB)C=A(BC)"),
        (false, "(AB)C=(AC)B"),
        (true, "@tr(ABC)=@tr(CAB)"),
        (false, "@tr(ABC)=@tr(BAC)"),
        (true, "@tr(ABC)=@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ki)"),
        (false, "@tr(ABC)=@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ik)"),
        (true, "@forall(i∈⦃1,2⦄) @forall(l∈⦃1,2⦄) @falling(ABC,il)=@sum(j,1,2) @sum(k,1,2) A_(ij)B_(jk)C_(kl)"),
        (false, "@forall(i∈⦃1,2⦄) @forall(l∈⦃1,2⦄) @falling(ABC,il)=@sum(j,1,2) @sum(k,1,2) A_(ij)B_(jk)C_(lk)"),
        (true, "@sumset(k; ⊤) (@sumset(j; ⊤) A_(ij)B_(jk))C_(kl)=@sumset(j; ⊤) A_(ij)(@sumset(k; ⊤) B_(jk)C_(kl))"),
        (false, "@sumset(k; ⊤) (@sumset(j; ⊤) A_(ij)B_(jk))C_(kl)=@sumset(j; ⊤) A_(ij)(@sumset(k; ⊤) B_(jk)C_(lk))"),
        (true, "@sumset(j; ⊤) A_(ij)B_(jk)C_(jl)=@sumset((a,b,c); ⊤) @cdiff(abc) A_(ia)B_(bk)C_(cl)"),
        (false, "@sumset(j; ⊤) A_(ij)B_(jk)C_(jl)=@sumset((a,b,c); ⊤) @cdiff(abc) A_(ai)B_(bk)C_(cl)"),
    ] {
        judged(truth, &with(&TWO, line));
    }
}

#[test]
fn other_names_and_sizes() {
    // u(1×2)·M(2×3)·v(3×1): (1 2)(1 0 2; 0 1 1) = (1 2 4)、(3,1,1) と掛けて 9
    let rows = ["M=⟦1,0,2;0,1,1⟧", "p=(1,2)", "q=(3,1,1)"];
    for line in ["{network}(p^(T)Mq)", "{network}(@sumset((s,t); ⊤) p_(s)M_(st)q_(t))", "{network}(\"s,st,t->\",p,M,q)", "{network}(p_(s)M_(st)q_(t))"] {
        assert_eq!(value(&with(&rows, line)), "9", "{line}");
        // どちらから: 2·3 + 3 = 9 回、または 2·3 + 2 = 8 回
        says(&with(&rows, line), &["（8 回"]);
    }
    judged(true, &with(&rows, "@sumset((s,t); ⊤) p_(s)M_(st)q_(t)=9"));
    judged(false, &with(&rows, "@sumset((s,t); ⊤) p_(s)M_(st)q_(t)=8"));
    // 形だけでも、3 通りの書き方で同じ費用: 6·2·5 + 6·5·3 = 150、2·5·3 + 6·2·3 = 66
    let shapes = ["U∈ℝ^(6×2)", "V∈ℝ^(2×5)", "W∈ℝ^(5×3)"];
    for line in ["{contractionorder}(U,V,W)", "{contractionorder}(@sumset((b,c); ⊤) U_(ab)V_(bc)W_(cd))", "{contractionorder}(\"ab,bc,cd->ad\",U,V,W)", "UVW", "{contractionorder}(UVW)"] {
        says(&with(&shapes, line), &["掛け算が最小の順は U(VW)（66 回）"]);
    }
    says(&with(&shapes, "{contractionorder}(U,V,W)"), &["(UV)W: 掛け算 150 回"]);
    // 手計算の式の真偽
    judged(true, &["min(6*2*5+6*5*3,2*5*3+6*2*3)=66"]);
    judged(false, &["min(6*2*5+6*5*3,2*5*3+6*2*3)=150"]);
}

#[test]
fn inverses_with_letters() {
    // Σ A_ia R_ab (R⁻¹)_bc B_ck = AB = (2 3; 4 7)
    let rows = ["A=⟦1,2;3,4⟧", "R=⟦2,1;1,1⟧", "B=⟦0,1;1,1⟧"];
    for line in ["{network}(ARR^(-1)B)", "{network}(@sumset((a,b,c); ⊤) A_(ia)R_(ab) @falling(R^(-1),bc) B_(ck))"] {
        assert_eq!(value(&with(&rows, line)), "(2, 3; 4, 7)", "{line}");
    }
    judged(true, &with(&rows, "(AR)(R^(-1)B)=AB"));
    judged(false, &with(&rows, "(AR)(RB)=AB"));
    // 特異な R
    assert!(error(&["A=⟦1,2;3,4⟧", "R=⟦2,1;4,2⟧", "B=⟦0,1;1,1⟧", "{network}(@sumset((a,b,c); ⊤) A_(ia)R_(ab) @falling(R^(-1),bc) B_(ck))"]).contains("行列式が 0"));
    // 転置と逆行列は、どちらを先に書いても同じ: (A⁻¹)ᵀ = (−2 3/2; 1 −1/2)
    for line in ["{network}((A^(T))^(-1)R)", "{network}((A^(-1))^(T)R)", "{network}(A^(-1)^(T)R)"] {
        assert_eq!(value(&with(&rows, line)), "(−5/2, −1/2; 3/2, 1/2)", "{line}");
    }
}

#[test]
fn conjugates() {
    // A = (1 i; 2 1): A*AA = (9+2i, 2+6i; 6−i, 3+2i)、Σ|A_ij|² = 7
    let a = ["A=⟦1,i;2,1⟧"];
    for line in ["{network}(A^(∗)AA)", "{network}(A^(†)AA)", "{network}(conj(A) ^(T)AA)", "{network}(@sumset((j,k); ⊤) @falling(A^(∗),ij) A_(jk)A_(kl))", "{network}(@sumset((j,k); ⊤) conj(A_(ji))A_(jk)A_(kl))"] {
        assert_eq!(value(&with(&a, line)), "(9+2i, 2+6i; 6−i, 3+2i)", "{line}");
    }
    assert_eq!(value(&with(&a, "{network}(@sumset((i,j); ⊤) A_(ij) conj(A_(ij)))")), "7");
    assert_eq!(value(&with(&a, "{network}(@tr(A^(∗)A))")), "7");
    // 共役にしない 2 乗の和は 1 − 1 + 4 + 1 = 5
    assert_eq!(value(&with(&a, "{network}(@sumset((i,j); ⊤) A_(ij)^(2))")), "5");
    assert_eq!(value(&with(&a, "{network}(@sumset((i,j); ⊤) A_(ij)A_(ij))")), "5");
}

#[test]
fn the_new_buttons_write_the_same_formula() {
    let button = |rows: &[&str]| {
        let look = Sheet::new(rows).read(rows.len() - 1).unwrap();
        look.over.and_then(|s| match &s.actions.first()?.what {
            Act::AddRows(v) => Some(v[0].clone()),
            _ => None,
        })
    };
    assert_eq!(button(&with(&TWO, "(AB)^(T)C")).unwrap(), r"\operatorname{network}\left(\left(B^{T}A^{T}\right)C\right)");
    assert_eq!(button(&with(&TWO, "A^(∗)BC")).unwrap(), r"\operatorname{network}\left(A^{*}BC\right)");
    assert_eq!(button(&with(&TWO, "@sumset((a,b,c); ⊤) A_(ia)B_(ab) @falling(B^(-1),bc) C_(ck)")).unwrap(), r"\operatorname{network}\left(\sum_{a,b,c}A_{i a}B_{a b}\left(B^{-1}\right)_{b c}C_{c k}\right)");
    assert_eq!(button(&with(&TWO, "{einsum}(\"ij,jk,kl->il\",A,B,C)")).unwrap(), r"\operatorname{network}\left(\sum_{j,k}A_{i j}B_{j k}C_{k l}\right)");
    // 答えの番号の順を変えた einsum は、Σ の式にすると別の値になるので付けない
    assert_eq!(button(&with(&TWO, "{einsum}(\"ij,jk,kl->li\",A,B,C)")), None);
}

#[test]
fn the_sign_of_a_permutation() {
    // u×v = (2·6 − 3·5, 3·4 − 1·6, 1·5 − 2·4)、並びを変えると符号が変わる
    let rows = ["u=(1,2,3)", "v=(4,5,6)"];
    assert_eq!(value(&with(&rows, "{network}(@sumset((j,k); ⊤) {varepsilon}_(ijk)u_(j)v_(k))")), "(−3, 6, −3)");
    assert_eq!(value(&with(&rows, "{network}(@sumset((j,k); ⊤) {varepsilon}_(ikj)u_(j)v_(k))")), "(3, −6, 3)");
    judged(true, &with(&rows, "@sumset((j,k); ⊤) {varepsilon}_(2jk)u_(j)v_(k)=6"));
    judged(false, &with(&rows, "@sumset((j,k); ⊤) {varepsilon}_(2jk)u_(j)v_(k)=-6"));
    // 2 次の行列式 Σ ε_ij A_1i A_2j = 1·4 − 2·3
    assert_eq!(value(&["A=⟦1,2;3,4⟧", "{network}(@sumset((i,j); ⊤) {epsilon}_(ij)A_(1i)A_(2j))"]), "−2");
    // 自分で決めた ε なら、その成分
    assert_eq!(value(&["{epsilon}=⟦1,0;0,1⟧", "A=⟦1,2;3,4⟧", "{network}(@sumset((i,j); ⊤) {epsilon}_(ij)A_(1i)A_(2j))"]), "11");
}

#[test]
fn numbers_in_front_and_negative_powers() {
    // A² = (7 10; 15 22)、A⁻² = (22 −10; −15 7)/4
    let a = ["A=⟦1,2;3,4⟧"];
    for (line, want) in [
        ("{network}(((1)/(2))A^(2))", "(7/2, 5; 15/2, 11)"),
        ("{network}(((1)/(2)) @sumset(j; ⊤) A_(ij)A_(jk))", "(7/2, 5; 15/2, 11)"),
        ("{network}(sqrt(4)AA)", "(14, 20; 30, 44)"),
        ("{network}(((1)/(2))^(2)AA)", "(7/4, 5/2; 15/4, 11/2)"),
        ("{network}(A^(-2))", "(11/2, −5/2; −15/4, 7/4)"),
        ("{network}(A^(-1)A^(-1))", "(11/2, −5/2; −15/4, 7/4)"),
        ("{network}(A_(ij)A^(jk))", "(7, 10; 15, 22)"),
    ] {
        assert_eq!(value(&with(&a, line)), want, "{line}");
    }
    // 数だけの式は図にならない
    assert!(error(&with(&a, "{network}(((1)/(2)))")).contains("テンソルがありません"));
}
