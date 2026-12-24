//! 行列式の定義式（文書 35 の DT1）: 置換の和・余因子展開・成分で決めた行列・行列を引数に取る関数。答えは手計算。
//! 式は計算エンジンの文（`latexToText` の出力）

#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;
use view::Sheet;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 厳密値の LaTeX
#[track_caller]
fn exact(defs: &[&str], params: &[(&str, f64)], row: &str) -> String {
    let params: Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut rows = [row.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
    let r = graph_core::exact::evaluate(&rows[0], &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: {:?}", r.outcome);
    r.latex
}

const A: &str = "A= ⟦2,0,1;1,3,-1;0,5,4⟧";
const B: &str = "B=⟦1,2;3,4⟧";

// ---------------------------------------------------------------------------
// 置換
// ---------------------------------------------------------------------------

/// 2 行の書き方・巡回・場合分けで決めた置換と、その値・逆・積・符号
#[test]
fn named_permutations() {
    let s = Sets::new().def("sigma = ⟦1,2,3;2,3,1⟧").def("tau =(1 2)").def("rho= sigma ∘ tau");
    truths(&s, &[
        ("sigma (1)=2", true),
        ("sigma (3)=1", true),
        ("sigma (3)=2", false),
        ("sigma ^(-1)(2)=1", true),
        ("sigma ^(-1)(2)=3", false),
        // 右から順に: 1 → 2 → 3
        ("( sigma ∘ tau )(1)=3", true),
        ("( tau ∘ sigma )(1)=1", true),
        ("( sigma ∘ tau )(1)=1", false),
        ("rho (1)=3", true),
        ("(1 3)= rho", true),
        ("(2 3)= rho", false),
        ("sigma ∘ tau = tau ∘ sigma", false),
        ("sigma ∘ tau ≠ tau ∘ sigma", true),
        ("sigma ^(3)={id}", true),
        ("sigma ^(2)={id}", false),
        ("sigma ^(2)= sigma ^(-1)", true),
        ("sign ( sigma )=1", true),
        ("sign ( tau )=-1", true),
        ("sign sigma =-1", false),
        ("sign ( sigma ∘ tau )= sign ( sigma ) sign ( tau )", true),
        ("sign ( sigma ∘ tau )= sign ( sigma )", false),
        ("sigma ∈S_3", true),
        ("sigma ∈S_2", false),
        ("tau ∈S_2", true),
    ]);
    // 名前が違っても、上の行の並びが 1, 2, 3 の順でなくても
    let p = Sets::new().def("p=⟦3,1,2;1,2,3⟧").def("q=(1 4)(2 3)");
    truths(&p, &[("sign (p)=1", true), ("(p∘q)(1)=4", true), ("(p∘q)(1)=2", false), ("(q∘p)(3)=4", true), ("sign (q)=-1", false)]);
    // 場合分けの関数
    let c = Sets::new().def("sigma (k)= @cases(2, k=1; 1, k=2; 3, k=3)");
    truths(&c, &[("sign ( sigma )=-1", true), ("sign ( sigma )=1", false), ("sigma (2)=1", true), ("sigma (2)=2", false)]);
    // 名前を付けない
    truths(&Sets::new(), &[("sign ⟦1,2,3;2,1,3⟧=-1", true), ("sign (⟦1,2,3;2,3,1⟧)=-1", false), ("sign (1 2 3 4)=-1", true), ("sign (1 2 3)=-1", false)]);
}

/// 符号は、転倒の数の (−1)^…・差の比の積と同じ
#[test]
fn signs_by_the_definition() {
    let s = Sets::new().def("sigma = ⟦1,2,3,4;3,1,4,2⟧");
    // 転倒は (1,2)・(1,4)・(3,4) の 3 個
    truths(&s, &[
        ("{count} (⦃(i,j)∣i<j, sigma (i)> sigma (j)⦄)=3", true),
        ("{count} (⦃(i,j)∣1<=i<j<=4, sigma (i)> sigma (j)⦄)=2", false),
        ("(-1)^({count} (⦃(i,j)∣i<j, sigma (i)> sigma (j)⦄))= sign ( sigma )", true),
        ("@prodset(i; i<j) (( sigma (j)- sigma (i))/(j-i))=-1", true),
        ("@prodset(i; 1<=i<j<=4) (( sigma (j)- sigma (i))/(j-i))=1", false),
        ("{ell} ( sigma )=3", true),
        ("{ell} ( sigma )=4", false),
    ]);
    truths(&Sets::new(), &[
        ("@forall(sigma∈S_4) sign ( sigma )=(-1)^({count} (⦃(i,j)∣i<j, sigma (i)> sigma (j)⦄))", true),
        ("@forall(tau∈S_4) sign ( tau )=@prodset(i; i<j) (( tau (j)- tau (i))/(j-i))", true),
        ("@forall(sigma∈S_4) sign ( sigma )={count} (⦃(i,j)∣i<j, sigma (i)> sigma (j)⦄)", false),
        ("@forall(tau∈S_3) sign ( tau )=-@prodset(i; i<j) (( tau (j)- tau (i))/(j-i))", false),
    ]);
}

#[test]
fn symmetric_groups() {
    truths(&Sets::new(), &[
        ("{count} (S_4) =24", true),
        ("abs(S_3)=6", true),
        ("abs(S_3)=3", false),
        ("{count} ( {frak_S}_5)=120", true),
        ("{count} (S_4) =12", false),
        ("{count} (⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=1)⦄)=12", true),
        ("{count} (⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=1)⦄)=11", false),
        // σ² = id は 恒等 1・互換 6・互換 2 つ 3
        ("{count} (⦃sigma∣(sigma∈S_4)∧( sigma ∘ sigma ={id})⦄)=10", true),
        // 動かさない番号の無い置換
        ("{count} (⦃sigma∣(sigma∈S_4)∧(@forall(k∈⦃1,2,3,4⦄) sigma (k)≠k)⦄)=9", true),
        ("{count} (⦃sigma∣(sigma∈S_4)∧( sigma (1)=1)⦄)=24", false),
        ("@forall(sigma∈S_3) @forall(tau∈S_3) sign ( sigma ∘ tau )= sign ( sigma ) sign ( tau )", true),
        ("@forall(sigma∈S_3) @forall(tau∈S_3) sigma ∘ tau = tau ∘ sigma", false),
        ("@forall(sigma∈S_2) @forall(tau∈S_2) sigma ∘ tau = tau ∘ sigma", true),
        ("@forall(a∈S_4) a^(12)={id}", true),
        ("@forall(a∈S_4) a^(6)={id}", false),
        ("@forall(sigma∈S_4) sigma ∘ sigma ^(-1)={id}", true),
        ("@exists(sigma∈S_3) sigma ^(2)= sigma ^(-1)∧ sigma ≠{id}", true),
        ("@exists(sigma∈S_2) sigma ^(3)={id}∧ sigma ≠{id}", false),
        ("@sumset(sigma; sigma ∈S_4) sign ( sigma )=0", true),
        ("@sumset(sigma; sigma ∈S_4) 1=23", false),
    ]);
    // 反例は、番号でなく置換で言う
    let why = Sets::new().read("@forall(sigma∈S_3) @forall(tau∈S_3) sigma ∘ tau = tau ∘ sigma").unwrap();
    assert!(why.contains("σ = (2 3)、τ = (1 2)"), "{why}");
    // 置換でない文字の x∈S_2 は、置換と読まない
    assert!(Sets::new().read("x∈S_2").is_err());
    // べきの回数がスライダー
    let turn = |k: f64| Sheet::new(&["sigma =(1 2 3)", "sigma ^(k)"]).param("k", k);
    assert!(turn(2.0).kind(1).contains("(1 3 2)") && turn(3.0).kind(1).contains("id") && turn(-1.0).kind(1).contains("(1 3 2)"));
    assert!(turn(1.5).error(1).contains("整数"));
    assert_eq!(turn(2.0).read(1).unwrap().used_params, ["k"]);
    // 部分集合に名前を付ける
    let g = Sets::new().def("G=⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=1)⦄").def("H=⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=-1)⦄");
    truths(&g, &[
        ("@forall(sigma∈G) @forall(tau∈G) sigma ∘ tau ∈G", true),
        ("@forall(sigma∈H) @forall(tau∈H) sigma ∘ tau ∈H", false),
        ("@sumset(sigma; sigma ∈G) sign ( sigma )=12", true),
        ("@sumset(sigma; sigma ∈H) sign ( sigma )=12", false),
        ("(1 2 3)∈G", true),
        ("(1 2)∈G", false),
        ("G⊆S_4", true),
        ("S_4⊆G", false),
    ]);
    let all = g.read("G⊆S_4").unwrap();
    assert!(all.contains("12 組の全部で確かめた"), "{all}");
    assert!(Sheet::new(&["K=S_3", "K"]).kind(1).contains("置換 6 個"));
}

/// 同じ名前の数列・値・スライダーの行があれば、今までの読みのまま
#[test]
fn names_already_in_use() {
    let sums = Sets::new().def("S_(n)=@sum(k,1,n) k");
    truths(&sums, &[("6=S_3", true), ("24=S_4", false), ("10=S_4", true)]);
    truths(&Sets::new().slider("S3", 5.0), &[("5=S_3", true), ("6=S_3", false)]);
    truths(&Sets::new().slider("sigma", 2.0), &[("sigma ^(2)=4", true), ("sigma ^(2)=1", false), ("sign ( sigma )=1", true), ("sign (- sigma )=1", false)]);
    truths(&Sets::new().def("{varepsilon}_(n)=1/n"), &[("1/12={varepsilon}_12", true), ("1={varepsilon}_12", false)]);
    // 乱数の ε_k ∼ N(0,1) の 12 番は、交代記号 ε_{12} ではない
    let noise = |k: &str| Sheet::new(&["{varepsilon}_(k)∼N(0,1)", &format!("y={{varepsilon}}_{k}")]).graph(1, &[0.0])[0];
    assert!(noise("12") != noise("21") && noise("12") != 1.0 && noise("123") != 1.0);
    // 置換でない行列・数はそのまま
    let m = Sets::new().def("P=⟦1,2;2,1⟧").def("sigma=⟦1,2;3,4⟧");
    truths(&m, &[("@det(P)=-3", true), ("@det(sigma)=-2", true), ("@det(P)=1", false), ("2=P_(1,2)", true), ("sign (-3)=-1", true), ("sign (5)=-1", false)]);
    // a_12 は、a の行があれば 12 番の項、スライダーがあればその値
    truths(&Sets::new().def(A).def("a_(n)=n^2"), &[("144=a_12", true), ("0=a_12", false)]);
    truths(&Sets::new().def(A).slider("a12", 7.0), &[("7=a_12", true), ("0=a_12", false)]);
    // 偏微分の添字
    assert!(Sets::new().def("f(x,y)=x^2 y").def(A).read("y=f_(xy)").is_ok());
    // 番号が 2 つの集合の族・関係の合成は、行列でない
    assert!(Sheet::new(&["F_(a,b)=⦃x∣a<x<b⦄"]).kind(0).contains("集合"));
    assert!(!Sets::new().read("Q_(ij)=R∘S").unwrap_err().contains("大きさ"));
    // 小文字 1 つの帽子・番号 1 つの ε は、今までの名前
    truths(&Sets::new().slider("hat_x", 3.0).slider("varepsilon", 0.5), &[("3={hat_x}", true), ("2 {varepsilon} =1", true)]);
}

#[test]
fn sizes_are_told() {
    let e = |s: Sets, row: &str| s.read(row).unwrap_err();
    let far = e(Sets::new().slider("n", 9.0), "@sumset(sigma; sigma ∈S_(n)) sign ( sigma )");
    assert!(far.contains("362880") && far.contains("det"), "{far}");
    assert!(e(Sets::new(), "@sumset(sigma; sigma ∈S_(n)) sign ( sigma )").contains("n の値が決まっていません"));
    assert!(e(Sets::new().slider("n", 2.5), "{count} (S_(n))=2").contains("整数"));
    // 項の多い 7 次も、最後まで足す
    truths(&Sets::new().slider("n", 7.0), &[("@sumset(sigma; sigma ∈S_(n)) 1=5040", true), ("@sumset(sigma; sigma ∈S_(n)) sign ( sigma )=1", false)]);
}

/// 行の絵: 置換 1 つは矢印と交わり、集合は小さな図の並び
#[test]
fn permutation_pictures() {
    let s = Sheet::new(&["sigma = ⟦1,2,3;3,2,1⟧", "sigma ^(-1)", "S_3", "G=⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=1)⦄"]);
    let one = s.scene(0);
    assert_eq!((one.arrows.len(), view::points(&one.points[0]).len()), (3, 3), "交わりは転倒の 3 個");
    assert!(s.kind(0).contains("符号 −1") && s.kind(0).contains("(1 3)"), "{}", s.kind(0));
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("sigma"));
    assert!(s.kind(1).contains("(3, 2, 1)"), "{}", s.kind(1));
    assert!(s.kind(2).contains("置換 6 個（偶置換 3 個・奇置換 3 個）"), "{}", s.kind(2));
    assert_eq!(s.scene(2).labels.len(), 6);
    assert!(s.kind(3).contains("置換 12 個（偶置換 12 個・奇置換 0 個）"), "{}", s.kind(3));
    assert_eq!(s.read(3).unwrap().def.as_deref(), Some("G"));
}

// ---------------------------------------------------------------------------
// 定義式
// ---------------------------------------------------------------------------

/// 定義のままの行と det が同じ値（対になる偽の行も）
#[test]
fn the_sum_over_permutations() {
    let s = Sets::new().def(A).def(B).slider("n", 3.0);
    truths(&s, &[
        ("@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) A_(i, sigma (i))=39", true),
        ("@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) A_(i, sigma (i))=-39", false),
        ("@sumset(sigma; sigma ∈S_(n)) sign sigma @prod(i,1,n) a_(i sigma (i))= @det (A)", true),
        ("@sumset(tau; tau ∈ {frak_S}_3) sign tau @prodset(i; ⊤) a_( tau (i)i)= @det A", true),
        ("@det A= @sumset(sigma; sigma ∈S_3) sign ( sigma )a_(1 sigma (1))a_(2 sigma (2))a_(3 sigma (3))", true),
        ("@det A= @sumset(sigma; sigma ∈S_3) a_(1 sigma (1))a_(2 sigma (2))a_(3 sigma (3))", false),
        ("@det A= @sumset(sigma; sigma ∈S_3) sign ( sigma )a_(1 sigma (1))a_(2 sigma (2))", false),
        ("@sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(k,1,2) B_(k, sigma (k))=-2", true),
        ("@sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(k,1,2) B_(k, sigma (k))=10", false),
        // 符号を転倒の数で書く
        ("@sumset(sigma; sigma ∈S_2) (-1)^({ell} ( sigma )) @prod(k,1,2) B_(k, sigma (k))=-2", true),
        // 符号を付けないと、別の値
        ("@sumset(sigma; sigma ∈S_2) @prod(k,1,2) B_(k, sigma (k))=10", true),
        ("@sumset(sigma; sigma ∈S_2) @prod(k,1,2) B_(k, sigma (k))={perm} (B)", true),
        ("{perm} (B)=-2", false),
        // 24 + 10 + 5 の符号を外す: 24 − 10 + 5
        ("{perm} (A)=19", true),
        ("{perm} (A)=39", false),
    ]);
    // 数のスライダー a と、行列 A の成分 a_{ij} は別のもの
    truths(&Sets::new().slider("a", 2.0).def("A=⟦a,0,1;1,3,-1;0,5,4⟧"), &[
        ("@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) a_(i sigma (i))=39", true),
        ("38=@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) a_(i sigma (i))", false),
    ]);
    // 厳密値の道
    let sum = "@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) A_(i, sigma (i))";
    assert_eq!(exact(&[A], &[], sum), "39");
    assert_eq!(exact(&["A=⟦1/2,1/3,0;1,1/5,2;0,1,3⟧"], &[], sum), exact(&["A=⟦1/2,1/3,0;1,1/5,2;0,1,3⟧"], &[], "@det(A)"));
    assert_eq!(exact(&[B], &[], "{perm} (B)"), "10");
}

/// 4 次と、文字の入った行列
#[test]
fn larger_and_symbolic() {
    let m = "M=⟦1,2,0,1;3,1,1,0;0,2,1,4;1,0,2,1⟧";
    let s = Sets::new().def(m);
    truths(&s, &[
        ("@sumset(sigma; sigma ∈S_4) sign ( sigma ) @prod(i,1,4) M_(i, sigma (i))= @det (M)", true),
        ("@sumset(sigma; sigma ∈S_4) @prod(i,1,4) M_(i, sigma (i))= @det (M)", false),
    ]);
    // 成分に x: y = 2·3 − x·1
    let g = Sheet::new(&["A=⟦2,x;1,3⟧", "y= @sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(i,1,2) A_(i, sigma (i))"]);
    assert_eq!(g.graph(1, &[0.0, 1.0, 6.0, 10.0]), [6.0, 5.0, 0.0, -4.0]);
}

/// 項の図: 駒は行と列に 1 つずつ、▶ で 6 項、途中の和の終わりが行列式
#[test]
fn terms_on_the_board() {
    let row = "@sumset(sigma; sigma ∈S_3) sign ( sigma ) @prod(i,1,3) A_(i, sigma (i))";
    let s = Sheet::new(&[A, row]);
    let o = s.over(1);
    let f = o.frames.as_ref().expect("コマ");
    assert_eq!((f.times.len(), f.tracks.len()), (6, 2));
    // 辞書順の項: 2·3·4・−2·(−1)·5・−0・+0・+1·1·5・−0
    let mut sums: Vec<f64> = o.graphs[0].series[0].ys.clone();
    assert_eq!(sums, [24.0, 34.0, 34.0, 34.0, 39.0, 39.0]);
    sums.dedup();
    assert!(f.texts[1].contains("符号 −") && f.texts[1].contains("項 10"), "{}", f.texts[1]);
    assert_eq!(o.labels.len(), 9);
    // 駒の数は、いつも 3 つ（出ていない色は 1 点につぶす）
    assert!(o.fills.iter().all(|l| l.len() == 18));
    // サラスの線は、右に 2 列を足すだけで、もとのマス目は動かない
    let line = s.clone().set("sarrus", true).over(1);
    assert_eq!(line.labels.len(), 15);
    assert!(line.lines.iter().any(|l| l.name == "サラスの線"));
    assert!(o.labels.iter().all(|a| line.labels.iter().any(|b| a.at == b.at && a.text == b.text)));
    // 左右の役を替えた書き方・符号の無い和でも同じ図
    let t = Sheet::new(&[A, "@sumset(tau; tau ∈S_3) @prod(k,1,3) A_( tau (k),k)"]).over(1);
    assert_eq!(t.graphs[0].series[0].ys.last(), Some(&19.0));
}

// ---------------------------------------------------------------------------
// ε と、余因子展開
// ---------------------------------------------------------------------------

#[test]
fn levi_civita() {
    let s = Sets::new().def(A);
    truths(&s, &[
        ("1={varepsilon}_123", true),
        ("-1={varepsilon}_(1,3,2)", true),
        ("0={varepsilon}_113", true),
        ("1={varepsilon}_321", false),
        ("-1={epsilon}_2341", true),
        ("-1={epsilon}_2143", false),
        ("@sum(i,1,3) @sum(j,1,3) @sum(k,1,3) {varepsilon}_(ijk)a_(1i)a_(2j)a_(3k)=39", true),
        ("@sumset((i,j,k); ⊤) {varepsilon}_(ijk)a_(1i)a_(2j)a_(3k)= @det (A)", true),
        ("@sumset((i,j,k); ⊤) {varepsilon}_(ijk)a_(1i)a_(2j)a_(2k)= @det (A)", false),
        ("@forall(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) @forall(k∈⦃1,2,3⦄) {varepsilon}_(ijk)=-{varepsilon}_(jik)", true),
        ("@forall(i∈⦃1,2,3⦄) @forall(j∈⦃1,2,3⦄) @forall(k∈⦃1,2,3⦄) {varepsilon}_(ijk)={varepsilon}_(jik)", false),
        // ε の縮約 Σ_k ε_{ijk}ε_{ijk} = 6
        ("@sumset((i,j,k); ⊤) {varepsilon}_(ijk) {varepsilon}_(ijk)=6", true),
        ("@sumset((i,j,k); ⊤) {varepsilon}_(ijk)=6", false),
    ]);
}

/// どの行・列で展開しても同じ値。別の行の成分と組にすると 0
#[test]
fn cofactor_expansions() {
    let s = Sets::new().def(A);
    for k in 1..=3 {
        for row in [
            format!("@sum(j,1,3) (-1)^({k}+j)a_({k}j)M_({k}j)=39"),
            format!("@sum(i,1,3) (-1)^(i+{k})a_(i{k})M_(i{k})=39"),
            format!("@sum(j,1,3) (-1)^({k}+j)A_({k},j) @det A_({{hat_{k}}} {{hat_j}})= @det (A)"),
            format!("@sumset(i; ⊤) (-1)^(i+{k})A_(i,{k}) @det (A_({{hat_i}} , {{hat_{k}}}))= @det (A)"),
            format!("@sum(j,1,3) (-1)^({k}+j)a_({k}j) @det M_({k}j)= @det (A)"),
        ] {
            truths(&s, &[(&row, true)]);
        }
        let other = k % 3 + 1;
        truths(&s, &[(&format!("@sum(j,1,3) (-1)^({k}+j)a_({other}j)M_({k}j)=0"), true), (&format!("@sum(j,1,3) (-1)^({k}+j)a_({other}j)M_({k}j)=39"), false)]);
    }
    truths(&s, &[
        ("4=M_12", true),
        ("4=M_21", false),
        ("@det (A_({hat_1} {hat_1}))=17", true),
        ("@sum(j,1,3) a_(2j)M_(2j)=39", false),
        ("A_({hat_1} {hat_2})=⟦1,-1;0,4⟧", true),
        ("A_({hat_1} {hat_2})=⟦1,3;0,5⟧", false),
    ]);
    assert_eq!(exact(&[A], &[], "@sum(j,1,3) (-1)^(1+j)a_(1j)M_(1j)"), "39");
    // 小行列式に自分で名前を付ける・余因子にする
    let own = s.clone().def("M_(ij)= @det (A_({hat_i} {hat_j}))").def("C_(ij)=(-1)^(i+j)M_(ij)");
    truths(&own, &[
        ("4=M_(12)", true),
        ("-4=C_(12)", true),
        ("4=C_(12)", false),
        ("@sum(j,1,3) a_(1j)C_(1j)=39", true),
        ("@sum(j,1,3) a_(1j)C_(2j)=39", false),
    ]);
    // M が行列の名前なら、その成分
    truths(&Sets::new().def("M=⟦7,8;9,1⟧").def(A), &[("8=M_(1,2)", true), ("8=M_12", true), ("4=M_12", false)]);
}

// ---------------------------------------------------------------------------
// 成分で決めた行列
// ---------------------------------------------------------------------------

#[test]
fn matrices_by_entries() {
    let h = Sets::new().def("H_(ij)=((1)/(i+j-1)),1<=i<=3,1<=j<=3");
    truths(&h, &[("@det (H)=1/2160", true), ("@det (H)=1/2161", false), ("1/4=H_(23)", true), ("1/2=h_12", true), ("1/2=H_(1,3)", false), ("@tr(H)=23/15", true)]);
    assert_eq!(exact(&["H_(ij)=((1)/(i+j-1)),1<=i<=3,1<=j<=3"], &[], "@det(H)"), r"\frac{1}{2160}");
    // 番号の文字・範囲の書き方を変えて
    for def in ["H_(kl)=((1)/(k+l-1)),1<=k<=3,1<=l<=3", "H_(i,j)=((1)/(i+j-1)) (i,j=1,…,3)", "H_(mn)=((1)/(m+n+1)),0<=m<3,0<=n<3", "H= @matrixof(a,1,3;b,1,3)(((1)/(a+b-1)))"] {
        truths(&Sets::new().def(def), &[("@det (H)=1/2160", true), ("@det (H)=1/12", false)]);
    }
    // 大きさがスライダー: 2 次は 1/12
    for (n, det) in [(1.0, "1"), (2.0, "1/12"), (3.0, "1/2160"), (4.0, "1/6048000")] {
        let s = Sets::new().def("H_(ij)=((1)/(i+j-1)),1<=i<=n,1<=j<=n").slider("n", n);
        truths(&s, &[(&format!("@det (H)={det}"), true), (&format!("@det (H)=2*{det}"), false)]);
    }
    // 範囲を書かなければ、スライダー n
    truths(&Sets::new().def("H_(ij)=((1)/(i+j-1))").slider("n", 2.0), &[("@det (H)=1/12", true), ("@det (H)=1/2160", false)]);
    // 正方でない
    let r = Sets::new().def("R_(ij)=i-2j,1<=i<=2,1<=j<=3");
    truths(&r, &[("-4=R_(2,3)", true), ("-4=R_(1,3)", false)]);
    assert!(r.read("R_(3,1)=1").unwrap_err().contains("2×3"));
}

#[test]
fn vandermonde_and_friends() {
    let v = Sets::new().def("x_(i)=i").def("V= @matrixof(i,1,4;j,1,4)(x_(i)^(j-1))");
    truths(&v, &[("@det (V)=12", true), ("@det (V)=-12", false), ("27=V_(3,4)", true), ("27=V_(4,3)", false)]);
    // 番号の付いたスライダー x_1, x_2, x_3 = 1, 2, 4 なら (2−1)(4−1)(4−2) = 6
    let s = Sets::new().slider("x1", 1.0).slider("x2", 2.0).slider("x3", 4.0);
    truths(&s, &[("@det @matrixof(i,1,3;j,1,3)(x_(i)^(j-1))=6", true), ("@det @matrixof(i,1,3;j,1,3)(x_(i)^(j-1))=-6", false)]);
    // ほかの行の数列
    truths(&Sets::new().def("a_(n)=2n"), &[("@det @matrixof(i,1,3;j,1,3)(a_(i)^(j-1))=16", true), ("@det @matrixof(i,1,3;j,1,3)(a_(i)^(j-1))=2", false)]);
    // min(i, j) は 1、i − j は 3 次で 0
    truths(&Sets::new().slider("n", 5.0), &[
        ("@det @matrixof(i,1,n;j,1,n)(min (i,j))=1", true),
        ("@det @matrixof(i,1,n;j,1,n)(max (i,j))=1", false),
        ("@det @matrixof(i,1,3;j,1,3)(i-j)=0", true),
        ("@det @matrixof(i,1,2;j,1,2)(i-j)=0", false),
    ]);
    // 成分の決め方を別の行に置く・転置・積
    let t = Sets::new().def(A).def("b_(ij)=a_(ji)").def("C_(ij)=@sum(k,1,3) a_(ik)b_(kj)");
    truths(&t, &[("1=b_12", true), ("0=b_12", false), ("@det (C)=1521", true), ("@det (C)=39", false), ("5=C_(1,1)", true), ("4=C_(1,1)", false)]);
    let own = Sets::new().def("a_(ij)=i j+1").def("A= @matrixof(i,1,2;j,1,2)(a_(ij))");
    // (2, 3; 3, 5) → 1
    truths(&own, &[("@det (A)=1", true), ("@det (A)=2", false), ("5=a_22", true), ("5=a_21", false)]);
}

/// 大きさが番号で決まる列 D_n と、漸化式
#[test]
fn determinants_by_size() {
    let s = Sets::new()
        .def("D_(n)= @det @matrixof(i,1,n;j,1,n)(@cases(2, i=j; -1, abs(i-j)=1; 0))")
        .def("E_(n)=2E_(n-1)-E_(n-2),E_1=2,E_2=3");
    truths(&s, &[("5=D_4", true), ("2=D_1", true), ("4=D_4", false), ("0=D_5-E_5", true), ("0=D_5-E_4", false), ("@sum(k,1,4) D_(k)=14", true)]);
    // 番号で決めた E_n・I_n は、単位行列 E_5・I_4 と読まない
    let s = Sets::new().slider("E1", 2.0).def("E_(n+1)=E_(n)+1").def("I_(n)=n^(2)");
    truths(&s, &[("6=E_5", true), ("5=E_5", false), ("16=I_4", true), ("15=I_4", false)]);
}

#[test]
fn functions_of_a_matrix() {
    for def in [
        "D(M)=M_(1,1)M_(2,2)-M_(1,2)M_(2,1)",
        "D(M)=M_11M_22-M_12M_21",
        "D(X)= @sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(i,1,2) X_(i, sigma (i))",
        "D(A)= @sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(i,1,2) a_(i sigma (i))",
        "D(M)=@sumset(j; 1<=j<=2) (-1)^(1+j)M_(1,j) @det (M_({hat_1} {hat_j}))",
    ] {
        let s = Sets::new().def(def).def(B).def("P=⟦0,1;1,1⟧");
        truths(&s, &[
            ("D(B)=-2", true),
            ("D(B)=10", false),
            ("D(B)= @det (B)", true),
            ("D(B P)=D(B)D(P)", true),
            ("D(B+P)=D(B)+D(P)", false),
            ("D(⟦1,2;3,5⟧)=-1", true),
            ("D(2B)=2D(B)", false),
            ("D(2B)=4D(B)", true),
            ("D(B^(T))=D(B)", true),
            ("D(B^(T))=-D(B)", false),
        ]);
    }
    let s = Sets::new().def("D(M)=M_11M_22-M_12M_21").def(B);
    assert!(s.read("D(3)=1").unwrap_err().contains("行列を渡してください"));
    let kind = Sheet::new(&["D(M)=M_11M_22-M_12M_21"]).kind(0);
    assert!(kind.contains("M に行列を渡して"), "{kind}");
    // 数の関数は今までどおり
    let f = Sets::new().def("D(p)=p^2+1").def("E(M)=2 @det (M)+1").def(B);
    truths(&f, &[("D(3)=10", true), ("D(3)=9", false), ("E(B)=-3", true), ("E(B)=3", false)]);
}

/// 使ったスライダーと定義を数える（動かしたら計算し直す）
#[test]
fn dependencies() {
    let s = Sheet::new(&["H_(ij)=((1)/(i+j-1)),1<=i<=n,1<=j<=n", "@det (H)", "sigma =(1 2 3)", "sigma (1)", "@sumset(tau; tau ∈S_(n)) sign ( tau )"]).param("n", 3.0);
    let used = |k: usize| {
        let l = s.read(k).unwrap();
        (l.used, l.used_params)
    };
    assert_eq!(used(0).1, ["n"]);
    assert!(used(1).0.contains(&"H".to_string()) && used(1).1 == ["n"], "{:?}", used(1));
    assert!(used(3).0.contains(&"sigma".to_string()));
    assert_eq!(used(4).1, ["n"]);
}
