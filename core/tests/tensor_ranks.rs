//! テンソルの階数と分解の行（`core/src/tensors/ranks/`）。答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(tensor_ranks)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use graph_core::views::{look, Look};
use num_complex::Complex64;

/// 行の集まり（` ;; ` 区切り。最後が見る行。`$s=2` はスライダー）を、画面と同じ入口で読む
fn read(text: &str) -> Result<Look, String> {
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = text.split(";;").map(str::trim).partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.pop().unwrap().to_string()];
    let all = [rows.clone(), vec![own[0].as_str()]].concat().join("\n");
    let _d = graph_core::generic::install(&all, &mut own, &params)?;
    look(&own[0], &params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")
}

#[track_caller]
fn kind(text: &str) -> String {
    read(text).unwrap_or_else(|e| panic!("{text}: {e}")).kind
}

#[track_caller]
fn scene(text: &str) -> Scene {
    match read(text).unwrap_or_else(|e| panic!("{text}: {e}")).plot {
        Plot::Scene(s) => *s,
        _ => panic!("{text} は図の行でない"),
    }
}

#[track_caller]
fn holds(text: &str) {
    let k = kind(text);
    assert!(k.starts_with("成り立つ（真）"), "{text} が真でない: {k}");
}

#[track_caller]
fn fails(text: &str) {
    let k = kind(text);
    assert!(k.starts_with("成り立たない（偽）"), "{text} が偽でない: {k}");
}

#[track_caller]
fn open(text: &str) {
    let k = kind(text);
    assert!(k.starts_with("真か偽か、ここでは決められません"), "{text}: {k}");
}

#[track_caller]
fn refuses(text: &str, why: &str) {
    match read(text) {
        Err(e) => assert!(e.contains(why), "{text}: {e}"),
        Ok(l) => panic!("{text} を断らなかった: {}", l.kind),
    }
}

/// $e_1^{\otimes3}+e_2^{\otimes3}$
const GHZ: &str = "T=(1,0)⊗(1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,1);;";
/// 判別式が 0 で、展開の階数が全部 2
const W: &str = "T=e_1⊗e_1⊗e_2+e_1⊗e_2⊗e_1+e_2⊗e_1⊗e_1;;";
/// 断面が恒等行列と 90° の回転
const TURN: &str = "T=(1,0)⊗(1,0)⊗(1,0)+(1,0)⊗(0,1)⊗(0,1)-(0,1)⊗(1,0)⊗(0,1)+(0,1)⊗(0,1)⊗(1,0);;";

#[test]
fn rank_depends_on_the_field() {
    for (t, real, complex) in [(GHZ, 2, 2), (TURN, 3, 2), (W, 3, 3)] {
        holds(&format!("{t}{{rankreal}} (T)={real}"));
        fails(&format!("{t}{{rankreal}} (T)={}", 5 - real));
        holds(&format!("{t}{{rankcomplex}} (T)={complex}"));
        fails(&format!("{t}{{rankcomplex}} (T)={}", 5 - complex));
        holds(&format!("{t}@rank (T)={real}"));
    }
    holds(&format!("{TURN}{{rankreal}}(T)>{{rankcomplex}}(T)"));
    fails(&format!("{W}{{rankreal}}(T)>{{rankcomplex}}(T)"));
    fails(&format!("{GHZ}@rank (T)≠2"));
}

#[test]
fn zero_and_simple_tensors_have_discriminant_zero_too() {
    let simple = "S=(1,2)⊗(3,1)⊗(1,-1);;";
    holds(&format!("{simple}{{Det}}(S)=0"));
    holds(&format!("{simple}@rank (S)=1"));
    fails(&format!("{simple}@rank (S)=3"));
    // スライダーで 0 になる
    let moving = |s: &str| format!("$s={s};;T=(1,0)⊗(1,0)⊗(1,0)+s(0,1)⊗(0,1)⊗(0,1);;@rank (T)");
    assert!(kind(&moving("0")).starts_with("実数の上の CP 階数 1"));
    assert!(kind(&moving("0.5")).starts_with("実数の上の CP 階数 2"));
    assert_eq!(scene(&moving("0")).notes.len(), scene(&moving("0.5")).notes.len());
    assert!(kind("$s=0;;T=s(1,0)⊗(1,0)⊗(1,0);;@rank (T)").starts_with("実数の上の CP 階数 0"));
}

#[test]
fn unfoldings_are_matrices() {
    // 行が 1 つ目の番号、列は (1,1),(1,2),(2,1),(2,2)
    holds(&format!("{W}T_((1))=⟦0,1,1,0;1,0,0,0⟧"));
    fails(&format!("{W}T_((1))=⟦1,0,0,1;0,1,0,0⟧"));
    // 形 2×3×2 の 2 番目の展開: 列は (i,k)
    let t = "R=(1,0)⊗(1,2,3)⊗(1,0)+(0,1)⊗(0,1,0)⊗(1,5);;";
    holds(&format!("{t}R_((2))=⟦1,0,0,0;2,0,1,5;3,0,0,0⟧"));
    fails(&format!("{t}R_((2))=⟦1,0,0,0;2,1,0,5;3,0,0,0⟧"));
    holds(&format!("{t}@rank (R_((2)))=2"));
    holds(&format!("{t}{{mlrank}}(R)=(2,2,2)"));
    fails(&format!("{t}{{mlrank}}(R)=(2,3,2)"));
    refuses(&format!("{t}R_((4))"), "軸は 3 本");
}

#[test]
fn determinants_are_ordinary_numbers() {
    holds(&format!("{TURN}{{Det}}(T)=-4"));
    fails(&format!("{TURN}{{Det}}(T)>0"));
    holds(&format!("{GHZ}2{{Det}}(T)+1=3"));
    // 断面の行列式の判別式（教科書の定義の式）と同じ
    let sheets = "A=⟦1,2;3,4⟧;;B=⟦0,1;1,5⟧;;T=(1,0)⊗((1,0)⊗(1,2)+(0,1)⊗(3,4))+(0,1)⊗((1,0)⊗(0,1)+(0,1)⊗(1,5));;";
    // det(uA+vB) = -2u² + 0uv − v²: 4 + 5 = 9 から 2 + 3 = 5 を引くと、q = 1·5 + 0·4 − 2·1 − 1·3 = 0
    holds(&format!("{sheets}{{Det}}(T)=0^(2)-4@det A @det B"));
    fails(&format!("{sheets}{{Det}}(T)=8"));
    refuses("T=(1,0,0)⊗(1,0)⊗(1,0);;{Det}(T)", "2×2×2");
}

#[test]
fn written_decompositions_are_checked() {
    let rows = "a_1=(1,1);;b_1=(1,0);;c_1=(1,2);;a_2=(0,1);;b_2=(1,1);;c_2=(1,0);;";
    let t = "T=(1,1)⊗(1,0)⊗(1,2)+(0,1)⊗(1,1)⊗(1,0);;";
    holds(&format!("{rows}{t}T=a_1⊗b_1⊗c_1+a_2⊗b_2⊗c_2"));
    holds(&format!("{rows}{t}T=@sum(r,1,2) a_(r)⊗b_(r)⊗c_(r)"));
    fails(&format!("{rows}{t}T=a_1⊗b_1⊗c_1-a_2⊗b_2⊗c_2"));
    fails(&format!("{rows}{t}T=a_1⊗b_1⊗c_1"));
    // 項の順・ベクトルの倍率は違ってよい
    holds(&format!("{rows}{t}T=a_2⊗b_2⊗c_2+(1/2)a_1⊗(4b_1)⊗((1/2)c_1)"));
    // 3 項でも書けるが、階数は 2 のまま
    let three = scene(&format!("{GHZ}T=(1,0)⊗(1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,2)-(0,1)⊗(0,1)⊗(0,1)"));
    assert!(three.kind.contains("3 項の分解") && three.notes[0].contains("階数は 2 なので、もっと少ない項でも書ける"), "{:?}", three.notes);
}

#[test]
fn a_rank_three_tensor_is_a_limit_of_rank_two() {
    let ab = "a=(1,0);;b=(0,1);;";
    let near = "@lim(h,0) ((1)/(h))((a+hb)^(⊗3)-a^(⊗3))";
    holds(&format!("{ab}{near}=a⊗a⊗b+a⊗b⊗a+b⊗a⊗a"));
    fails(&format!("{ab}{near}=a⊗a⊗b+a⊗b⊗a"));
    let s = scene(&format!("{ab}{near}"));
    assert!(s.notes[0].contains("CP 階数は 3") && s.notes[1].ends_with("境界階数は 2"), "{:?}", s.notes);
    // 誤差は 0 へ、いちばん長い項は無限大へ
    let [error, size] = &s.graphs[0].series[..] else { panic!() };
    assert!(error.ys[32] < 2e-4 && size.ys[32] > 9e3, "{} {}", error.ys[32], size.ys[32]);
    // 束縛した h は、同じ名前のスライダーの値にならない
    assert_eq!(scene(&format!("$h=2;;{ab}{near}")).kind, s.kind);
    // 割る冪が大きいと、収束しない
    assert!(kind(&format!("{ab}@lim(h,0) ((1)/(h^(2)))((a+hb)^(⊗3)-a^(⊗3))")).starts_with("収束しない"));
    fails(&format!("{ab}@lim(h,0) ((1)/(h^(2)))((a+hb)^(⊗3)-a^(⊗3))=a⊗a⊗b"));
    // 関数の行に分けても同じ
    assert_eq!(kind(&format!("{ab}S(h)=((1)/(h))((a+hb)^(⊗3)-a^(⊗3));;@lim(h,0) S(h)")), s.kind);
    holds(&format!("{ab}S(h)=((1)/(h))((a+hb)^(⊗3)-a^(⊗3));;@rank (S(0.01))=2"));
}

#[test]
fn border_rank_is_said_only_with_both_sides() {
    holds(&format!("{W}{{borderrank}}(T)=2"));
    fails(&format!("{W}{{borderrank}}(T)=3"));
    holds(&format!("{W}{{borderrank}}(T)<@rank (T)"));
    holds(&format!("{TURN}{{borderrankcomplex}}(T)=2"));
    // 実数の上では、下界 2 と上界 3 が離れている
    open(&format!("{TURN}{{borderrankreal}}(T)=3"));
    holds(&format!("{TURN}{{borderrankreal}}(T)≥2"));
    fails(&format!("{TURN}{{borderrankreal}}(T)=5"));
}

#[test]
fn larger_shapes_give_bounds() {
    // 3×3×3 の、4 項の和: 展開の階数 3 以上
    let t = "T=(1,0,0)⊗(1,0,0)⊗(1,0,0)+(0,1,0)⊗(0,1,0)⊗(0,1,0)+(0,0,1)⊗(0,0,1)⊗(0,0,1)+(1,1,1)⊗(1,2,3)⊗(1,-1,2);;";
    open(&format!("{t}@rank (T)=4"));
    fails(&format!("{t}@rank (T)=2"));
    holds(&format!("{t}@rank (T)≥3"));
    fails(&format!("{t}@rank (T)>9"));
    refuses(&format!("{t}2@rank (T)"), "決まらない");
    // 2 枚の断面なら、大きくても決まる: 恒等と回転 ⊕ 1
    let t = "T=(1,0)⊗((1,0,0)⊗(1,0,0)+(0,1,0)⊗(0,1,0)+(0,0,1)⊗(0,0,1))+(0,1)⊗((0,1,0)⊗(1,0,0)-(1,0,0)⊗(0,1,0)+(0,0,1)⊗(0,0,1));;";
    holds(&format!("{t}{{rankreal}}(T)=4"));
    holds(&format!("{t}{{rankcomplex}}(T)=3"));
    // 軸 4 本: 2 本ずつに分けると 3
    let t = "u=(1,0);;v=(0,1);;T=u⊗u⊗v⊗v+v⊗v⊗u⊗u+u⊗v⊗u⊗v;;";
    holds(&format!("{t}@rank (T)=3"));
    holds(&format!("{t}{{mlrank}}(T)=(2,2,2,2)"));
    holds(&format!("{t}{{ttrank}}(T)=(2,3,2)"));
    fails(&format!("{t}{{ttrank}}(T)=(2,2,2)"));
}

#[test]
fn nothing_is_guessed() {
    refuses("T=(1,0)⊗( sin 1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,1);;@rank (T)", "ちょうどの数");
    refuses("T=(c,0)⊗(1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,1);;@rank (T)", "値が決まっていない");
    refuses("T=(1,i)⊗(1,0)⊗(1,0);;{rankreal}(T)", "実数でない");
    refuses("T=(1,0)⊗(1,0)⊗(1,0)+(1,0)⊗(1,0);;@rank (T)", "足せません");
    // 係数が行列式でも、1 列の行列とみなして階数 1 と言わない
    holds("A=⟦1,2;2,5⟧;;T=@det (A)(1,0)⊗(1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,1);;@rank (T)=2");
}

#[test]
fn surds_stay_exact() {
    let t = "T=((1)/(sqrt(2)))(e_1⊗e_1⊗e_1+e_2⊗e_2⊗e_2);;";
    holds(&format!("{t}{{Det}}(T)=1/4"));
    holds(&format!("{t}@rank (T)=2"));
    assert!(kind(&format!("{t}{{hosvd}}(T)")).contains("(1/2)√2（2 重）"));
    let s = scene("A=⟦1,2;2,5⟧;;{hosvd}(A)");
    assert!(s.kind.contains("3 + 2√2, 3 − 2√2"), "{}", s.kind);
}

#[test]
fn symmetric_tensors_and_forms() {
    let s = scene("T=(1,2)⊗(1,2)⊗(1,2);;{symform}(T)");
    assert!(s.notes[0].ends_with("x³ + 6x²y + 12xy² + 8y³"), "{:?}", s.notes);
    let s = scene("{symtensor}(x^(3)+3x^(2)y)");
    assert!(s.notes[0].contains("t_111 = 1, t_112 = 1, t_121 = 1, t_211 = 1"), "{:?}", s.notes);
    refuses("{symtensor}(x^(3)+y)", "次数も同じ");
    // 交代: e1∧e2 + e3∧e4 は 1 つの外積にならない
    let two = scene("P=⟦0,1,0,0;-1,0,0,0;0,0,0,1;0,0,-1,0⟧;;{symform}(P)");
    assert!(two.notes[0].contains("1 つの u∧v では書けない"));
    let one = scene("P=⟦0,1,2,0;-1,0,0,0;-2,0,0,0;0,0,0,0⟧;;{symform}(P)");
    assert!(one.notes[0].contains("u∧v = u⊗v − v⊗u と書ける"));
    // 関係の式をそのまま書いた行も、同じ答え
    let relation = "P_12P_34-P_13P_24+P_14P_23=0";
    holds(&format!("P=⟦0,1,2,0;-1,0,0,0;-2,0,0,0;0,0,0,0⟧;;{relation}"));
    fails(&format!("P=⟦0,1,0,0;-1,0,0,0;0,0,0,1;0,0,-1,0⟧;;{relation}"));
}

#[test]
fn numbers_found_by_search_are_not_proofs() {
    let s = scene(&format!("{W}{{cp}}(T,2)"));
    assert!(s.kind.contains("までしか近づけませんでした") && s.notes[0].contains("証明ではありません"), "{} {:?}", s.kind, s.notes);
    let s = scene(&format!("{GHZ}{{cp}}(T,2)"));
    assert!(s.kind.contains("候補") && s.notes[1].contains("更新"), "{} {:?}", s.kind, s.notes);
    let s = scene("T=3(1,0)⊗(1,0)⊗(1,0)+(0,1)⊗(0,1)⊗(0,1);;{lowrank}(T,(1,1,1))");
    assert!(s.kind.contains("残差 約 1（"), "{}", s.kind);
    // 0 のテンソルでも止まらない
    for c in ["{hosvd}(T)", "{tt}(T)", "{cp}(T,2)", "{lowrank}(T,(1,1,1))", "{borderrank}(T)", "{mlrank}(T)"] {
        kind(&format!("T=0(1,0)⊗(1,0)⊗(1,0);;{c}"));
    }
}

#[test]
fn moving_tensors_have_a_row_of_their_own() {
    let k = kind("$s=0.5;;T=(1,0)⊗(1,0)⊗(1,0)+s(0,1)⊗(0,1)⊗(0,1)");
    assert!(k.starts_with("T の定義") && k.contains("2×2×2"), "{k}");
    let k = scene("a=(1,0);;b=(0,1);;S(h)=((1)/(h))((a+hb)^(⊗3)-a^(⊗3))");
    assert!(k.kind.starts_with("S(h) の定義。形 2×2×2") && k.notes[0].contains("h の式"), "{k:?}");
}

#[test]
fn tensors_given_by_entries_and_slices() {
    // t_ijk = i + j + k = (i+j+k): 展開の階数は (2,2,2)、判別式 0（x を 1 つだけ足した和の形）
    let t = "T_(ijk)=i+j+k,1<=i<=2,1<=j<=2,1<=k<=2;;";
    holds(&format!("{t}{{mlrank}}(T)=(2,2,2)"));
    holds(&format!("{t}{{Det}}(T)=0"));
    holds(&format!("{t}@rank (T)=3"));
    holds(&format!("{t}{{borderrank}}(T)=2"));
    holds(&format!("{t}T_((1))=⟦3,4,4,5;4,5,5,6⟧"));
    fails(&format!("{t}T_((1))=⟦3,4,4,5;4,5,6,5⟧"));
    // t_ijk = ijk は階数 1
    let t = "T_(ijk)=ijk,1<=i<=2,1<=j<=3,1<=k<=2;;";
    holds(&format!("{t}@rank (T)=1"));
    holds(&format!("{t}T=(1,2)⊗(1,2,3)⊗(1,2)"));
    fails(&format!("{t}T=(1,2)⊗(1,2,3)⊗(1,1)"));
    // 確かめる等式の行を、T の定義と読まない（読むと、いつも真になる）
    fails(&format!("{t}T=(1,1)⊗(1,1,1)⊗(1,1)"));
    fails("T_(ijk)=i+j+k,1<=i<=2,1<=j<=2,1<=k<=2;;T=(1,2)⊗(1,1)⊗(1,1)+(1,1)⊗(1,2)⊗(1,1)");
    holds("T_(ijk)=i+j+k,1<=i<=2,1<=j<=2,1<=k<=2;;T=(1,2)⊗(1,1)⊗(1,1)+(1,1)⊗(1,2)⊗(1,1)+(1,1)⊗(1,1)⊗(1,2)");
    // スライダーのある成分・成分の番号で書いた、定義の式
    holds("$s=2;;T_(ijk)=i+sj+k,1<=i<=2,1<=j<=2,1<=k<=2;;@rank (T)=3");
    let t = "T_(ijk)=ij+k,1<=i<=2,1<=j<=2,1<=k<=2;;";
    let form = "(T_111T_222+T_211T_122-T_112T_221-T_121T_212)^(2)-4(T_111T_122-T_112T_121)(T_211T_222-T_212T_221)";
    holds(&format!("{t}{{Det}}(T)={form}"));
    fails(&format!("{t}{{Det}}(T)={form}+1"));
    // ε_ijk: 3 ではなく 5 以上と言える
    let e = "T_(ijk)={varepsilon}_(ijk),1<=i<=3,1<=j<=3,1<=k<=3;;";
    holds(&format!("{e}@rank (T)≥5"));
    fails(&format!("{e}@rank (T)=4"));
    open(&format!("{e}@rank (T)=5"));
    // 断面 2 枚。階数は、断面の束の判別式で決まる
    let t = "A=⟦1,0;0,1⟧;;B=⟦0,-1;1,0⟧;;T_(1jk)=A_(jk);;T_(2jk)=B_(jk);;";
    holds(&format!("{t}{{rankreal}}(T)=3"));
    holds(&format!("{t}{{rankcomplex}}(T)=2"));
    holds(&format!("{t}{{Det}}(T)=-4"));
    // 決めていない断面があれば、0 とみなさない
    refuses("A=⟦1,0;0,1⟧;;T_(1jk)=A_(jk);;T∈ℝ^(2×2×2);;@rank (T)", "未定");
}

#[test]
fn other_rows_are_read_as_before() {
    assert!(kind("{xi}=e_1⊗e_2;;{xi}=e_2⊗e_1").contains("e₁⊗e₂ の係数の差"));
    assert!(kind("T=e_1⊗e_1⊗e_2").contains("3 階のテンソル"));
    // 行列の ⊗ はクロネッカー積・行列の階数・近い低い階数・ふつうの極限
    let ab = "A=⟦1,2;2,5⟧;;B=⟦1,2;2,4⟧;;";
    assert!(kind(&format!("{ab}@rank (A)")).starts_with("rank = 2"));
    holds(&format!("{ab}@rank (A⊗B)=@rank A@rank B"));
    assert!(kind(&format!("{ab}{{lowrank}}(A,1)")).contains("いちばん近い近似"));
    assert!(kind("u=(1,2);;v=(3,4);;@rank (u⊗v)").starts_with("rank = 1"));
    assert_eq!(kind("@lim(h,0) ((1)/(1+h))"), "極限");
    holds("@lim(h,0) (( sin h)/(h))=1");
    // 自分で決めた Det は、自分の関数
    holds("{Det}(x)=2x;;{Det}(3)=6");
}
