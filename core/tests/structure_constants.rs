//! 構造定数で決める積（`core/src/products.rs`）と、対称性での分け方（`core/src/views/symmetry.rs`）。答えは手計算。
//! 式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(structure_constants)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use graph_core::views::look;
use num_complex::Complex64;

/// 前の行（` ;; ` 区切り。`$s=-1` はスライダー）と、読む行
fn read(page: &str, row: &str) -> Result<(String, Option<Scene>), String> {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = page.split(";;").map(str::trim).filter(|r| !r.is_empty()).partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
    }
    let mut lines: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    lines.push(row.to_string());
    let mut own = [row.to_string()];
    let _d = graph_core::generic::install(&lines.join("\n"), &mut own, &params)?;
    let l = look(&own[0], &params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")?;
    Ok(match l.plot {
        Plot::Scene(s) => (l.kind, Some(*s)),
        _ => (l.kind, None),
    })
}

/// 種類の文と注の全部
#[track_caller]
fn all(page: &str, row: &str) -> String {
    let (kind, scene) = read(page, row).unwrap_or_else(|e| panic!("{page} ;; {row}: {e}"));
    format!("{kind} / {}", scene.map_or(String::new(), |s| s.notes.join(" / ")))
}

#[track_caller]
fn says(page: &str, row: &str, words: &[&str]) {
    let t = all(page, row);
    for w in words {
        assert!(t.contains(w), "{page} ;; {row}\n  期待: {w}\n  結果: {t}");
    }
}

#[track_caller]
fn holds(page: &str, row: &str) {
    says(page, row, &["成り立つ（真）"]);
}

#[track_caller]
fn fails(page: &str, row: &str) {
    says(page, row, &["成り立たない（偽）"]);
}

#[track_caller]
fn refuses(page: &str, row: &str, words: &[&str]) {
    let e = read(page, row).map(|r| r.0).expect_err(row);
    for w in words {
        assert!(e.contains(w), "{page} ;; {row}\n  期待: {w}\n  結果: {e}");
    }
}

const COMPLEX: &str = "e_1e_1=e_1, e_1e_2=e_2, e_2e_1=e_2, e_2e_2=-e_1";
const CROSS: &str = "e_1e_2=e_3, e_2e_1=-e_3, e_2e_3=e_1, e_3e_2=-e_1, e_3e_1=e_2, e_1e_3=-e_2, ほかは 0";
const SUMMED: &str = "e_(i)e_(j)= @sumset(k; ⊤) C_(ij)^(k)e_(k)";
const ASSOCIATIVE: &str = "@sumset(l; ⊤) C_(ij)^(l)C_(lk)^(m)= @sumset(l; ⊤) C_(il)^(m)C_(jk)^(l)";
/// $C^k_{ij}=[k\equiv i\pm j\pmod3]$
const PLUS: &str = "C_(ij)^(k)=@iverson( @cases(1, mod((k)-(i+j),3)=0; 0) ) ,0<=i<=2,0<=j<=2,0<=k<=2";
const MINUS: &str = "C_(ij)^(k)=@iverson( @cases(1, mod((k)-(i-j),3)=0; 0) ) ,0<=i<=2,0<=j<=2,0<=k<=2";
const UNITS: &str = "E_(ij)E_(kl)= @cdiff(jk) E_(il),1<=i<=2,1<=j<=2,1<=k<=2,1<=l<=2";

#[test]
fn the_same_table_from_three_ways() {
    let want = ["単位元 e_1・交換する・結合する"];
    says("", COMPLEX, &want);
    says("C_11^(1)=1, C_12^(2)=1, C_21^(2)=1, C_22^(1)=-1, ほかは 0", SUMMED, &want);
    says("C_11^(1)=1, C_12^(2)=1 ;; C_21^(2)=1, C_22^(1)=-1, ほかは 0", SUMMED, &want);
    // e_1 が 1、e_2 が i: (1 + 2i)(3 − i) = 5 + 5i
    says(COMPLEX, "(e_1+2e_2)(3e_1-e_2)", &["値 5e_1 + 5e_2"]);
    holds(COMPLEX, "e_2^(2)=-e_1");
    fails(COMPLEX, "e_2^(2)=e_1");
    // 両側の単位元があるので、数 −1 は −e_1
    holds(COMPLEX, "e_2^(2)=-1");
}

#[test]
fn products_not_written_are_undecided() {
    let half = "e_1e_1=e_1, e_1e_2=e_2";
    says("", half, &["4 個の組のうち 2 個", "単位元は未定", "0 とは限りません"]);
    refuses(half, "e_2e_1", &["e_2e_1", "決まっていません"]);
    // 決まっている所だけなら答える
    says(half, "e_1(e_1+e_2)", &["値 e_1 + e_2"]);
    refuses(half, "e_2e_1=0", &["決まっていません"]);
    refuses("", "e_1e_1=e_1, e_1e_1=e_2", &["2 つあります"]);
    // 決まっている所だけで、両側の単位元と分かる
    says("e_(i)e_(j)=e_(i+j),0<=i<=4,0<=j<=4", "(1+2e_1+3e_2)(4+5e_1+6e_2)", &["値 4e_0 + 13e_1 + 28e_2 + 27e_3 + 18e_4"]);
    // 閉じていない積
    says("", "e_(i)e_(j)=e_(i+j),0<=i<=2,0<=j<=2", &["9 個の組のうち 6 個", "閉じていません"]);
    refuses("", SUMMED, &["C が決まっていません"]);
    // C の足りない成分も
    says("C_11^(1)=1, C_12^(2)=1, C_21^(2)=1, C_22^(1)=-1", SUMMED, &["まだ決まっていない積があります"]);
}

#[test]
fn laws_name_the_first_failure() {
    says("", CROSS, &["単位元は無い", "e_1e_2 = e_3 と e_2e_1 = −e_3", "(e_1e_1)e_2 = 0 と e_1(e_1e_2) = −e_2"]);
    says(CROSS, "e_(i)(e_(j)e_(k))=(e_(i)e_(j))e_(k)", &["偽", "(i, j, k) = (1, 1, 2)"]);
    // Σ_k ε_{ijk} e_k も同じ積
    says("", "e_(i)e_(j)= @sum(k,1,3) {varepsilon}_(ijk)e_(k)", &["(e_1e_1)e_2 = 0 と e_1(e_1e_2) = −e_2"]);
    refuses(CROSS, "e_1e_1e_2", &["括弧"]);
    says(CROSS, "(e_1e_1)e_2", &["値 0"]);
    says(CROSS, "e_1(e_1e_2)", &["値 −e_2"]);
}

#[test]
fn one_sided_units() {
    says("", "e_(i)e_(j)=e_(j),1<=i<=2,1<=j<=2", &["左の単位元だけ", "右の単位元は無い", "自由に選べる数が 1 個", "交換しない", "結合する"]);
    says("", "e_(i)e_(j)=e_(i),1<=i<=2,1<=j<=2", &["右の単位元だけ", "左の単位元は無い"]);
}

#[test]
fn index_equations() {
    let (plus, minus) = (format!("{PLUS} ;; {SUMMED}"), format!("{MINUS} ;; {SUMMED}"));
    says(PLUS, SUMMED, &["積の表（3 次元）", "単位元 e_0・交換する・結合する"]);
    says(&plus, ASSOCIATIVE, &["成り立つ（真）", "81 通り"]);
    holds(&plus, "C_(ij)^(k)=C_(ji)^(k)");
    // (0 − 0) − 1 = 2、0 − (0 − 1) = 1
    says(&minus, ASSOCIATIVE, &["偽", "(i, j, k, m) = (0, 0, 1, 1) で、左 0、右 1"]);
    says(&minus, "C_(ij)^(k)=C_(ji)^(k)", &["偽", "(i, j, k) = (0, 1, 1) で、左 0、右 1"]);
    // 元で書いた法則も同じ答え
    holds(&plus, "e_(i)(e_(j)e_(k))=(e_(i)e_(j))e_(k)");
    fails(&minus, "e_(i)(e_(j)e_(k))=(e_(i)e_(j))e_(k)");
    fails(&minus, "e_(i)e_(j)=e_(j)e_(i)");
    // 係数の条件にスライダーが入るときは、今の値で
    let turned = "C_(ij)^(k)=@iverson( @cases(1, mod((k)-(i+cj),6)=0; 0) ) ,0<=i<=5,0<=j<=5,0<=k<=5";
    says(&format!("$c=1 ;; {turned}"), SUMMED, &["単位元 e_0・交換する・結合する", "今の値"]);
    says(&format!("$c=1 ;; {turned} ;; {SUMMED}"), ASSOCIATIVE, &["成り立つ（真）。スライダーの今の値で"]);
    fails(&format!("$c=2 ;; {turned} ;; {SUMMED}"), ASSOCIATIVE);
    // 番号の式の中のスライダー n
    let cyclic = "$n=4 ;; e_(i)e_(j)=e_((i+j)%%n),0<=i<=n-1,0<=j<=n-1";
    says(cyclic, "(e_0+e_1)^(3)", &["値 e_0 + 3e_1 + 3e_2 + e_3"]);
    holds(cyclic, "e_1^(4)=e_0");
    fails(cyclic, "e_1^(3)=e_0");
    // スライダー i があっても、番号の i は番号
    holds(&cyclic.replace("$n=4", "$n=4 ;; $i=2"), "e_(i)e_(j)=e_(j)e_(i)");
    // 定義の行
    says(&format!("{SUMMED} ;; {PLUS}"), PLUS, &["C の定義", "27 個", "0 でないのは 9 個"]);
    // 決めた後の行は、確かめる等式
    says(&plus, "C_11^(2)=1", &["成り立つ（真）"]);
    fails(&plus, "C_(ij)^(k)=0");
    fails(COMPLEX, "e_1e_2=e_1");
}

/// 巡回する畳み込み: (1, 2, 3) と (4, 5, 6)
#[test]
fn convolution_and_entrywise() {
    let cyclic = "e_(i)e_(j)=e_((i+j)%%3), i,j∈ℤ/3ℤ";
    says(cyclic, "(e_0+2e_1+3e_2)(4e_0+5e_1+6e_2)", &["値 31e_0 + 31e_1 + 28e_2"]);
    says("", cyclic, &["単位元 e_0・交換する・結合する"]);
    let each = "e_(i)e_(j)= @cdiff(ij) e_(i),1<=i<=3,1<=j<=3";
    says(each, "(e_1+2e_2+3e_3)(4e_1+5e_2+6e_3)", &["値 4e_1 + 10e_2 + 18e_3"]);
    says("", each, &["単位元 e_1 + e_2 + e_3"]);
    // 多項式の積: 名前を付けた元
    let named = format!("{cyclic} ;; u=e_0+e_1 ;; v=e_0-e_1");
    says(&named, "uv", &["値 e_0 − e_2"]);
    holds(&named, "uv=vu");
    fails(&named, "uv=u");
}

#[test]
fn matrix_units() {
    says("", UNITS, &["4 次元", "単位元 E_11 + E_22・交換しない・結合する"]);
    says(UNITS, "(E_11+2E_12)E_21", &["値 2E_11"]);
    says(UNITS, "E_12E_21=E_21E_12", &["偽", "左は E_11、右は E_22"]);
    holds(UNITS, "E_12E_21=E_11");
}

/// 括弧積: 書いていない側は [y, x] = −[x, y] から
#[test]
fn brackets() {
    let so3 = "[e_1,e_2]=e_3, [e_2,e_3]=e_1, [e_3,e_1]=e_2";
    says("", so3, &["括弧積の表（3 次元）", "交代・ヤコビの恒等式が成り立つ"]);
    says(so3, "[e_2,e_1]", &["値 −e_3"]);
    holds(so3, "[e_1,[e_1,e_2]]=-e_2");
    fails(so3, "[e_1,[e_1,e_2]]=e_2");
    holds(so3, "[e_(i),[e_(j),e_(k)]]+[e_(j),[e_(k),e_(i)]]+[e_(k),[e_(i),e_(j)]]=0");
    refuses(so3, "e_1e_2", &["並べて書いた積"]);
    // [e_1,[e_2,e_3]] + [e_2,[e_3,e_1]] + [e_3,[e_1,e_2]] = 0 + 0 + [e_3, e_1] = e_2
    says("", "[e_1,e_2]=e_1, [e_2,e_3]=0, [e_3,e_1]=e_2", &["ヤコビの恒等式が壊れる", "x, y, z = e_1, e_2, e_3 で、左辺は e_2"]);
    says("", "[e_1,e_2]=e_3", &["9 個の組のうち 5 個"]);
    // 決まり終わった組の逆の順だけの行は、表の続きでなく、確かめる等式（1 行ずつ書いた表でも、名前を変えても）
    let rows = "[e_1,e_2]=e_3 ;; [e_2,e_3]=e_1 ;; [e_3,e_1]=e_2";
    holds(rows, "[e_2,e_1]=-e_3");
    fails(rows, "[e_2,e_1]=e_3");
    holds(so3, "[e_2,e_1]=-e_3");
    fails(so3, "[e_2,e_1]=e_3");
    says("[e_1,e_2]=e_3 ;; [e_3,e_1]=e_2", "[e_2,e_3]=e_1", &["積の表の続き"]);
    says("C_12^(1)=1, C_21^(1)=-1, ほかは 0", "[e_(i),e_(j)]= @sumset(k; ⊤) C_(ij)^(k)e_(k)", &["ヤコビの恒等式が成り立つ"]);
    // ふつうの積の表では、交換子
    says(UNITS, "[E_12,E_21]", &["値 E_11 − E_22"]);
}

#[test]
fn one_letter_with_a_square() {
    let (page, row) = ("$s=-1 ;; e^(2)=s", "(1+2e)(3-e)");
    says(page, row, &["値 (−s·2 + 3)"].map(|_| "値"));
    for (s, kind) in [("-1", "複素数と同じ種類"), ("0", "二重数と同じ種類"), ("2", "分かれる")] {
        says(&format!("$s={s} ;; $a=1 ;; $b=2 ;; p=a+be"), "e^(2)=s", &[kind]);
        holds(&format!("$s={s} ;; $a=1 ;; $b=2 ;; e^(2)=s"), "(a+be)(a-be)=a^(2)-sb^(2)");
    }
    fails("$s=-1 ;; $a=1 ;; $b=2 ;; e^(2)=s", "(a+be)(a-be)=a^(2)+sb^(2)");
    // 決めていない文字は、どの実数でも
    says("$s=-1 ;; e^(2)=s", "(a+be)(a-be)=a^(2)-sb^(2)", &["真", "どの実数 a, b でも"]);
    says("e^(2)=-1", "(1+2e)(3-e)", &["値 5 + 5e"]);
    says("e^(2)=1", "(1+e)(1-e)", &["値 0"]);
    says("e^(2)=-1", "e^(3)", &["値 −e"]);
    // 逆元: (1 + 2e)/5 の共役。零因子には無い
    says("e^(2)=-1", "((1)/(1+2e))", &["値 1/5 − (2/5)e"]);
    says("e^(2)=0", "(2+3e)^(-1)", &["値 1/2 − (3/4)e"]);
    refuses("e^(2)=1", "((1)/(1+e))", &["逆元がありません"]);
    refuses("$s=4 ;; e^(2)=s", "(2+e)^(-1)", &["逆元がありません", "今の値"]);
    // 黄金比の式
    says("", "e^(2)=e+1", &["分かれる"]);
    says("e^(2)=e+1", "(1+e)(1+e)", &["値 2 + 3e"]);
}

/// 1 つの一覧に、積の表が 2 つ
#[test]
fn two_tables_on_one_page() {
    let page = format!("e^(2)=-1 ;; p=2+3e ;; {COMPLEX} ;; u=2e_1+e_2 ;; f_(i)f_(j)=f_(j),1<=i<=2,1<=j<=2");
    says(&page, "p^(2)", &["値 −5 + 12e"]);
    says(&page, "u^(2)", &["値 3e_1 + 4e_2"]);
    says(&page, "f_1f_2", &["値 f_2"]);
    says(&page, COMPLEX, &["単位元 e_1・交換する・結合する"]);
    says(&page, "e^(2)=-1", &["複素数と同じ種類"]);
    says(&page, "f_(i)f_(j)=f_(j),1<=i<=2,1<=j<=2", &["左の単位元だけ"]);
}

/// 数 e の行・数列・クリフォードの決まりは、今までどおり
#[test]
fn other_rows_are_left_alone() {
    let kind = |page: &str, row: &str| read(page, row).map(|r| r.0);
    assert_eq!(kind("e^(2)=7", "y=e^(x)"), kind("", "y=e^(x)"));
    assert!(!kind("", "e^(2)=1").unwrap_or_default().contains("積"));
    assert!(!kind("a_(n)=2^(n)", "a_(i)a_(j)=a_(i+j)").unwrap_or_default().contains("積の表"));
    says("", "e_1^(2)=1, e_2^(2)=1, e_1e_2=-e_2e_1", &["クリフォード代数", "2² = 4 次元"]);
    assert!(!all("", "e_1^(2)=1, e_2^(2)=1, e_1e_2=-e_2e_1").contains("積の表"));
    // 行列単位の等式は、行列の等式のまま
    holds("", "E_12E_21=E_11");
    assert!(!all("", "E_12E_21=E_11").contains("積の表"));
    assert!(!kind("G=⦃e,a⦄ ;; e⋆e=e, e⋆a=a, a⋆e=a, a⋆a=e", "a⋆a=e").unwrap_or_default().contains("積の表"));
}

#[test]
fn deltas_of_three_indices() {
    let d = "@cdiff(ijk)";
    says("", &format!("{d} =@iverson( @cases(1, i=j=k; 0) )"), &["番号がすべて同じとき 1"]);
    says("", &format!("{d} =@iverson( @cases(1, i=j; 0) )"), &["違います", "(1, 1, 2)"]);
    let uv = "u=(1,2,3) ;; v=(4,5,6)";
    holds(uv, &format!("@sum(j,1,3) @sum(k,1,3) {d} u_(j)v_(k)=u_(i)v_(i)"));
    fails(uv, &format!("@sum(j,1,3) @sum(k,1,3) {d} u_(j)v_(k)=u_(i)+v_(i)"));
}

#[test]
fn parts_of_a_matrix() {
    // 跡 5、交代 ±3/2、残り (−3/2, 7/2; 7/2, 3/2)。46 = 25/2 + 9/2 + 29
    says("T= ⟦1,2;5,4⟧", "{parts} (T)", &["4 = 1 + 1 + 2", "どれも 0 でない", "全体 46 = 跡 25/2 + 交代 9/2 + 跡の無い対称 29"]);
    says("T= ⟦1,2,3;4,5,6;7,8,10⟧", "{parts} (T)", &["9 = 1 + 3 + 5"]);
    says("T= ⟦2,0;0,2⟧", "{parts} (T)", &["0 になる部分: 交代の部分・跡の無い対称の部分"]);
    refuses("T= ⟦1,2,3;4,5,6⟧", "{parts} (T)", &["正方行列"]);
}

#[test]
fn parts_of_three_indices() {
    let ranges = "1<=i<=3,1<=j<=3,1<=k<=3";
    says(&format!("T_(ijk)=i-2j+3k,{ranges}"), "{parts} (T)", &["27 = 10 + 1 + 16", "残りがある"]);
    says(&format!("T_(ijk)=ijk,{ranges}"), "{parts} (T)", &["残りが 0"]);
    says("T_(ijk)=i,1<=i<=2,1<=j<=2,1<=k<=2", "{parts} (T)", &["8 = 4 + 0 + 4", "残りがある"]);
    refuses("T_(ijk)=i,1<=i<=2,1<=j<=3,1<=k<=3", "{parts} (T)", &["大きさが同じ"]);
}

#[test]
fn pauli_strings() {
    let a = "A= ⟦1,2-i;2+i,3⟧";
    says(a, "{pauli} (A)", &["A = 2I + 2X + Y − Z", "エルミート（A* = A）"]);
    let row = |c: &str| format!("A= @sumset(P; ⊤) {{c_P}} P, {{c_P}} ={c} @tr (P^(∗)A)");
    says(a, &row("2^(-1)"), &["真", "A = 2I + 2X + Y − Z"]);
    says(a, &row("2^(-2)"), &["偽"]);
    says("A= ⟦1,2;5,4⟧", "{pauli} (A)", &["エルミートでない"]);
    // 入れ替え = ½(II + XX + YY + ZZ)、条件つきの反転 = ½(II + IX + ZI − ZX)
    says("A= ⟦1,0,0,0;0,0,1,0;0,1,0,0;0,0,0,1⟧", "{pauli} (A)", &["(1/2)I⊗I + (1/2)X⊗X + (1/2)Y⊗Y + (1/2)Z⊗Z"]);
    says("A= ⟦1,0,0,0;0,1,0,0;0,0,0,1;0,0,1,0⟧", "{pauli} (A)", &["(1/2)I⊗I + (1/2)I⊗X + (1/2)Z⊗I − (1/2)Z⊗X"]);
    refuses("A= ⟦1,0,0;0,1,0;0,0,1⟧", "{pauli} (A)", &["2 の累乗"]);
    let xz = "X= ⟦0,1;1,0⟧ ;; Z= ⟦1,0;0,-1⟧";
    holds(xz, "(X⊗X)(Z⊗Z)=(Z⊗Z)(X⊗X)");
    fails(xz, "XZ=ZX");
}

#[test]
fn sums_of_powers() {
    says("", "{powersum} (6x^(2)y)", &["3 個", "実数でも複素数でも 3 個が最小"]);
    says("", "{powersum} (x^(3)-3xy^(2))", &["実数では 3 個が最小、複素数なら 2 個"]);
    says("", "{powersum} (x^(3)+3xy^(2))", &["2 個", "2 個が最小"]);
    says("", "{powersum} ((x+2y)^(3))", &["1 個が最小"]);
    says("", "{powersum} (xy)", &["2 個が最小", "階数"]);
    says("", "{powersum} (3x^(2)+5xy+7y^(2))", &["2 個が最小"]);
    says("", "{powersum} (x^(2)+2xy+y^(2))", &["1 個が最小", "(x + y)²"]);
    // xy + yz + zx の行列は固有値 1, −1/2, −1/2
    says("", "{powersum} (xy+yz+zx)", &["3 個が最小"]);
    says("$s=0", "{powersum} (sx^(2)y)", &["この式は 0 なので、0 個"]);
    says("", "{powersum} (16x^(4))", &["1 個が最小"]);
    says("", "{powersum} (xyz)", &["4 個", "最小かは調べていません"]);
    says("$s=1", "{powersum} (x^(3)-3sxy^(2))", &["今の値では", "複素数なら 2 個"]);
    refuses("", "{powersum} (x^(2)+y)", &["斉次"]);
    // 恒等式の行は、そう注に書く
    let noted = |row: &str| all("", row).contains("両辺を展開すると同じ式");
    assert!(!noted("6x^(2)y=(x+y)^(3)-(x-y)^(3)+2y^(3)"));
    says("", "@dim {Sym} ^(3)(ℝ^(3))=10", &["真"]);
}

/// 回数が文字の累乗。伸び λ^n とせん断
#[test]
fn powers_with_a_letter() {
    let a = "A= ⟦2,1;0,2⟧";
    says(a, "A^(n)", &["λ^nI + nλ^(n−1)N", "λ = 2、N² = 0"]);
    says(a, "A^(n)= ⟦2^(n),n2^(n-1);0,2^(n)⟧", &["成り立つ（真）", "帰納法"]);
    says(a, "A^(n)= ⟦2^(n),n2^(n);0,2^(n)⟧", &["偽", "n = 1"]);
    // n = 1 では合って、n = 2 で外れる
    says("A= ⟦1,1;1,0⟧", "A^(n)= ⟦n,1;1,n-1⟧", &["偽", "n = 3"]);
    let k = "$k=1.2 ;; N= ⟦0,1;0,0⟧ ;; A=kI+N";
    holds(k, "A^(n)=k^(n)I+nk^(n-1)N");
    fails(k, "A^(n)=k^(n)I+k^(n-1)N");
    holds("$s=1 ;; R= ⟦cos s,- sin s;sin s,cos s⟧", "R^(n)= ⟦cos(ns),- sin(ns);sin(ns),cos(ns)⟧");
    fails("$s=1 ;; R= ⟦cos s,- sin s;sin s,cos s⟧", "R^(n)= ⟦cos(ns), sin(ns);sin(ns),cos(ns)⟧");
    // N を決めずに、N² = 0・N³ = 0 だけから
    holds("N^(2)=0", "( {lambda} I+N)^(n)= {lambda} ^(n)I+n {lambda} ^(n-1)N");
    fails("N^(2)=0", "( {lambda} I+N)^(n)= {lambda} ^(n)I+ {lambda} ^(n-1)N");
    fails("N^(3)=0", "( {lambda} I+N)^(n)= {lambda} ^(n)I+n {lambda} ^(n-1)N");
    holds("N^(3)=0", "( {lambda} I+N)^(n)= {lambda} ^(n)I+n {lambda} ^(n-1)N+((n(n-1))/(2)) {lambda} ^(n-2)N^(2)");
    // スライダーの n は、今までどおり
    assert!(!all("$n=3 ;; A= ⟦2,1;0,2⟧", "A^(n)").contains("λ"));
    says(a, "e^(tA)", &["伸びと、せん断 I + tN"]);
}
