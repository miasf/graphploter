//! 複素数・四元数・高い次元の宣言の、まだ読めなかった書き方（`core/src/high_rows/`・`core/src/textbook/quaternion_rows.rs`・`core/src/exact/known_poles.rs`）。
//! 分野ごとに、短い書き方・教科書の定義の式のまま・名前と数を変えた例の 3 通りを、真と偽の対で。答えは手計算
#[path = "common/view.rs"]
mod view;
use graph_core::equation::Space;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).solid().read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// n 次元の表示での種類の文
fn within(dims: usize, lines: &[&str]) -> String {
    let params = Default::default();
    let mut own = [lines[lines.len() - 1].to_string()];
    let _defs = match graph_core::generic::install(&lines.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    match graph_core::views::look(&own[0], &params, &Space::basic(dims, [0, 1, 2], vec![0.0; dims]), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "") {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

#[track_caller]
fn has(lines: &[&str], word: &str) {
    let k = kind(lines);
    assert!(k.contains(word), "{lines:?}: {k}");
}

// ---- 文字の範囲だけの行 ----

#[test]
fn ranges_are_declarations() {
    for (row, word) in [("{varepsilon} >0", "ε > 0"), ("a>0", "a > 0"), ("Re s>1", "Re s > 1"), ("0<r<1", "0 < r < 1"), ("abs(q)<1", "|q| < 1"), ("a,b>0", "a > 0、b > 0"), ("a≠0", "a ≠ 0")] {
        has(&[row], "範囲の宣言");
        has(&[row], word);
    }
    // 座標なら領域、スライダーなら真偽
    has(&["x>0"], "不等式の領域");
    let slider = |v: f64| Sheet::new(&["a>0"]).param("a", v).read(0).unwrap().kind;
    assert!(slider(2.0).starts_with("成り立つ（真）") && slider(-2.0).starts_with("成り立たない（偽）"));
}

/// 範囲の行・後ろの条件・⇒ の前・∀a>0 の 4 通りが同じ答え
#[test]
fn ranges_are_conditions() {
    // (条件, ∀ の範囲, 真の主張, 偽の主張)
    for (cond, letter, set, yes, no) in [
        ("a>0", "a", "(0,∞)", "sqrt(a^(2))=a", "sqrt(a^(2))=-a"),
        ("b<0", "b", "(-∞,0)", "abs(b)=-b", "abs(b)=b"),
        ("a>0", "a", "(0,∞)", "a+((1)/(a))>=2", "a+((1)/(a))>=3"),
        ("0<p<1", "p", "(0,1)", "p^(2)<p", "p^(2)>p"),
        ("a>0", "a", "(0,∞)", "@int(x,0,∞)(e^(-ax)) =((1)/(a))", "@int(x,0,∞)(e^(-ax)) =a"),
        ("abs(r)<1", "r", "(-1,1)", "@sum(n,0,∞) r^(n)=((1)/(1-r))", "@sum(n,0,∞) r^(n)=((1)/(1+r))"),
    ] {
        for (claim, truth) in [(yes, true), (no, false)] {
            judged(truth, &[cond, claim]);
            judged(truth, &[&format!("{claim},{cond}")]);
            judged(truth, &[&format!("{cond}⇒{claim}")]);
            judged(truth, &[&format!("@forall({letter}∈{set}) {claim}")]);
        }
    }
    judged(true, &["a,b>0", "ln (ab)= ln a+ ln b"]);
    judged(true, &["a>0,b>0", "((a+b)/(2))>= sqrt(ab)"]);
    judged(false, &["a>0,b>0", "((a+b)/(2))<= sqrt(ab)"]);
    judged(true, &["n>=1", "@sum(k,1,n) k=((n(n+1))/(2))"]);
    judged(false, &["n>=1", "@sum(k,1,n) k=((n(n+2))/(2))"]);
    // 教科書の ∀r ∈ ℝ, |r| < 1 ⇒ …
    judged(true, &["@forall(r) abs(r)<1⇒ @sum(n,0,∞) r^(n)=((1)/(1-r))"]);
    judged(false, &["@forall(r) abs(r)<1⇒ @sum(n,0,∞) r^(n)=((1)/(1+r))"]);
    // 値だけの行
    has(&["a>0", "@int(x,0,∞)(e^(-ax))"], "値 1/a");
    has(&["a<0", "@int(x,0,∞)(e^(-ax))"], "値 +∞");
    // 範囲の文字を使う ∃
    judged(true, &["{varepsilon} >0", "@exists({delta}∈(0,∞)) {delta} < {varepsilon}"]);
    judged(false, &["{varepsilon} >0", "@exists({delta}∈(1,∞)) {delta} < {varepsilon}"]);
    // 条件の無い文字の値は、決めない
    has(&["a>0", "abs(x)< {varepsilon}"], "誤り");
}

/// 文字どうしの条件 0 < a < b と、両立しない範囲（場合分けの一覧）
#[test]
fn ranges_between_letters() {
    has(&["0<a<b"], "範囲の宣言（0 < a < b）");
    has(&["Im tau >0"], "範囲の宣言（Im τ > 0）");
    has(&["A≠B"], "誤り");
    for (cond, yes, no) in [("0<a<b", "((1)/(a))>((1)/(b))", "((1)/(a))<((1)/(b))"), ("0<a<b", "a<((a+b)/(2))", "b<((a+b)/(2))"), ("a>b", "a-b>0", "a-b>1"), ("0<p<q", "p^(2)<q^(2)", "p^(2)>q^(2)")] {
        judged(true, &[cond, yes]);
        judged(false, &[cond, no]);
        judged(true, &[&format!("{cond}⇒{yes}")]);
        judged(false, &[&format!("{cond}⇒{no}")]);
    }
    // 0 を挟むと、2 乗の順番は決まらない
    judged(false, &["a<b", "a^(2)<b^(2)"]);
    judged(true, &["a>0", "a<2", "a^(2)<4"]);
    judged(false, &["a>0", "a<2", "a^(2)<1"]);
    // a > 0 と a < 0 の両方は満たせないので、「真」と言わない
    for rows in [&["a>0", "a<0", "sqrt(a^(2))=a"][..], &["0<a<b", "b<0", "a^(2)=b"]] {
        let k = kind(rows);
        assert!(!k.contains("（真）"), "{rows:?}: {k}");
    }
    judged(true, &["a∈ℝ, a>0", "sqrt(a^(2))=a"]);
    judged(false, &["a∈ℝ, a<0", "sqrt(a^(2))=a"]);
}

/// Re s > 1: 実数で確かめて、正則な式だけ複素数でも真と言う
#[test]
fn real_parts_as_conditions() {
    judged(true, &["Re s>1", "@sum(n,1,∞) ((1)/(n^(s)))= zeta (s)"]);
    judged(false, &["Re s>1", "@sum(n,1,∞) ((1)/(n^(s)))= zeta (s)+1"]);
    judged(true, &["Re s>0", "@int(x,0,∞)(x^(s-1)e^(-x)) = gamma (s)"]);
    judged(true, &["Re s>0", "@int(t,0,∞)(e^(-st)) =((1)/(s))"]);
    judged(false, &["Re s>0", "@int(t,0,∞)(e^(-st)) =s"]);
    // |s| = s は、実数では真でも、複素数では偽
    let k = kind(&["Re s>1", "abs(s)=s"]);
    assert!(!k.contains("（真）") && k.contains("複素数"), "{k}");
}

// ---- 四元数の値の行 ----

const HALF: &str = "q=((1+j)/(sqrt(2)))";
const POLAR: &str = "q= cos theta + {vec_n} sin theta";

#[test]
fn quaternions_without_the_field() {
    has(&[HALF], "q の定義");
    has(&[HALF], "軸 (0, 1, 0) のまわりの回転。角は π/2（90°）");
    has(&["q=((1+i+j+k)/(2))"], "角は 2π/3（120°）");
    for (yes, no) in [("abs(q)=1", "abs(q)=2"), ("q conj(q)=1", "q conj(q)=2"), ("q^(-1)=conj(q)", "q^(-1)=q"), ("q^(2)=j", "q^(2)=k"), ("qiq^(-1)=-k", "qiq^(-1)=k")] {
        // 印を付けた今までの書き方と同じ
        judged(true, &[HALF, yes]);
        judged(false, &[HALF, no]);
        let marked = "q=((1+j)/(sqrt(2)))∈ {vec_H}";
        judged(true, &[marked, &format!("{yes} in {{vec_H}}")]);
        judged(false, &[marked, &format!("{no} in {{vec_H}}")]);
    }
    let v = "v=i";
    judged(true, &[HALF, v, "qvq^(-1)=-k"]);
    judged(false, &[HALF, v, "qvq^(-1)=k"]);
    has(&[HALF, v, "qvq^(-1)"], "値 −k");
    let arrow = "{vec_v}=(1,0,0)";
    judged(true, &[HALF, arrow, "q {vec_v} q^(-1)=(0,0,-1)"]);
    judged(false, &[HALF, arrow, "q {vec_v} q^(-1)=(0,0,1)"]);
    let (p, q) = ("p=((1+i)/(sqrt(2)))", "q=((1+j)/(sqrt(2)))");
    judged(true, &[p, q, "pq=((1+i+j+k)/(2))"]);
    judged(false, &[p, q, "qp=((1+i+j+k)/(2))"]);
}

#[test]
fn polar_quaternions() {
    has(&[POLAR], "角は 2θ");
    let double = "q^(2)=cos 2 theta + {vec_n} sin 2 theta";
    for (yes, no) in [("abs(q)=1", "abs(q)=2"), (double, "q^(2)=cos theta + {vec_n} sin theta"), ("q^(-1)=cos theta - {vec_n} sin theta", "q^(-1)=q"), ("q {vec_n} q^(-1)= {vec_n}", "q {vec_n} q^(-1)=- {vec_n}")] {
        judged(true, &[POLAR, yes]);
        judged(false, &[POLAR, no]);
    }
    // 同じ軸の積は角の足し算。軸が違えば、積の順番で変わる
    let p = "p= cos {alpha} + {vec_n} sin {alpha}";
    let same = "q= cos {beta} + {vec_n} sin {beta}";
    judged(true, &[p, same, "pq=cos({alpha}+{beta})+ {vec_n} sin({alpha}+{beta})"]);
    judged(false, &[p, same, "pq=cos({alpha}-{beta})+ {vec_n} sin({alpha}-{beta})"]);
    judged(true, &[p, same, "pq=qp"]);
    judged(false, &[p, "q= cos {beta} + {vec_m} sin {beta}", "pq=qp"]);
    // e^{θn} = cos θ + n sin θ
    let power = "q=e^(theta {vec_n})";
    judged(true, &[power, "abs(q)=1"]);
    judged(true, &[power, "q=cos theta + {vec_n} sin theta"]);
    judged(false, &[power, "q=cos theta - {vec_n} sin theta"]);
    has(&["q= cos ((theta)/(2))+k sin ((theta)/(2))"], "角は θ");
    // p i p⁻¹ は、文では円周率の pi と p に見える
    judged(true, &["p=((i+j)/(sqrt(2)))", "pip^(-1)=j"]);
    judged(false, &["p=((i+j)/(sqrt(2)))", "pip^(-1)=i"]);
    // 決めていない q は、実数とも四元数とも言えない（実数と読むと pq = qp が真になる）
    for p in ["p=2i+3j", "p=cos theta + {vec_n} sin theta"] {
        let k = kind(&[p, "pq=qp"]);
        assert!(!k.contains("（真）"), "{p}: {k}");
    }
    // z 軸のまわりの角 θ の回転
    let turn = ["{vec_n}=(0,0,1)", "q= cos ((theta)/(2))+ {vec_n} sin ((theta)/(2))", "{vec_v}=(1,0,0)"];
    judged(true, &[turn[0], turn[1], turn[2], "q {vec_v} q^(-1)=(cos theta,sin theta,0)"]);
    judged(false, &[turn[0], turn[1], turn[2], "q {vec_v} q^(-1)=(cos theta,-sin theta,0)"]);
}

/// j・k が数の文字の一覧、ベクトルの一覧は、四元数と読まない
#[test]
fn letters_and_vectors_stay() {
    for lines in [&["p=2k+1"][..], &["a=1+k"], &["{vec_v}=(1,2,3)", "{vec_a}= {vec_v}+(1,0,0)"], &["{vec_a}=(1,0,0)", "{vec_b}=(0,1,0)", "c=1+ {vec_a}* {vec_b}"], &["{vec_a}=(1,0,0)", "c=1+abs({vec_a})"], &["p=j+1", "@sum(j,1,3) j"]] {
        let k = kind(lines);
        assert!(!k.contains("四元数"), "{lines:?}: {k}");
    }
    let sheet = Sheet::new(&["q=1+j"]).param("j", 2.0).read(0).unwrap().kind;
    assert!(!sheet.contains("四元数"), "{sheet}");
}

// ---- 球面 ----

#[test]
fn three_spheres_are_the_same() {
    for lines in [
        &["(z,w)∈S^(3)"][..],
        &["(z,w)∈ℂ^(2), abs(z)^(2)+ abs(w)^(2)=1"],
        &["(z,w)∈ℂ^(2)", "abs(z)^(2)+ abs(w)^(2)=1"],
        &["(z_1,z_2)∈S^(3)"],
        &["p∈ℝ^(4), @norm(p) =1"],
        &["p∈ℝ^(4)", "@norm(p) =1"],
        &["v∈ℝ^(4), v_1^(2)+v_2^(2)+v_3^(2)+v_4^(2)=1"],
        &["p∈S^(3)"],
        &["(a,b,c,d)∈S^(3)"],
        &["q∈ {vec_H} , abs(q)=1"],
        &["S^(3)"],
        &["abs(z)^(2)+ abs(w)^(2)=1, (z,w)∈ℂ^(2)"],
    ] {
        let k = within(4, lines);
        assert!(k.starts_with("陰関数"), "{lines:?}: {k}");
        // 3 次元の表示では、足りない次元を言う
        assert!(within(3, lines).contains("次元を 4 以上"), "{lines:?}: {}", within(3, lines));
    }
    assert!(within(6, &["(z_1,z_2,z_3)∈S^(5)"]).starts_with("陰関数"));
    assert!(within(5, &["(z,w)∈S^(4)"]).starts_with("誤り"));
    // 球面と、ほかの等式の交わり
    let k = within(4, &["(z,w)∈S^(3), z=w"]);
    assert!(k.starts_with("連立方程式"), "{k}");
}

#[test]
fn sphere_claims() {
    judged(true, &["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+ abs(w)^(2)=1)⦄=S^( 3)"]);
    judged(false, &["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+ abs(w)^(2)=2)⦄=S^( 3)"]);
    judged(true, &["⦃p∣(p∈ℝ^(4))∧(@norm(p) =1)⦄=S^( 3)"]);
    judged(false, &["⦃p∣(p∈ℝ^(4))∧(@norm(p) =2)⦄=S^( 3)"]);
    judged(true, &["S^(3)⊂ℝ^(4)"]);
    judged(false, &["S^(3)⊂ℝ^(5)"]);
    judged(true, &["(((3)/(5)),((4i)/(5)))∈S^(3)"]);
    judged(false, &["(((3)/(5)),((3i)/(5)))∈S^(3)"]);
}

// ---- 正定値 ----

#[test]
fn definite_matrices_with_letters() {
    let m = "M= ⟦a,1;1,b⟧";
    let want = "a > 0 かつ ab−1 > 0 のとき";
    for lines in [&["⟦a,1;1,b⟧ ≻0"][..], &[m, "M≻0"], &[m, "@forall(v∈ℝ∖⦃0⦄) v^(T)Mv>0"], &[m, "@forall(v∈[-∞,∞]×[-∞,∞]∖⦃0⦄) v^(T)Mv>0"], &[m, "@forall(v∈[-∞,∞]×[-∞,∞]) v≠0⇒v^(T)Mv>0"], &[m, "0≺M"]] {
        has(lines, want);
    }
    // 半正定値は、対角の全部を見る（[0,0;0,−1] を通さない）
    for lines in [&["⟦a,1;1,b⟧ ≽0"][..], &[m, "@forall(v∈[-∞,∞]×[-∞,∞]) v^(T)Mv>=0"]] {
        has(lines, "a ≥ 0 かつ b ≥ 0 かつ ab−1 ≥ 0 のとき");
    }
    has(&["⟦x,1;1,y⟧ ≻0"], "x > 0 かつ xy−1 > 0");
    has(&["⟦p,i;-i,q⟧ ≻0"], "p > 0 かつ pq−1 > 0");
    // ≺ 0 は負定値、行列どうしは差
    has(&["⟦s,1;1,s⟧ ≺0"], "負定値になるのは −s > 0 かつ s²−1 > 0");
    has(&["⟦a,1;1,b⟧ ≻ ⟦1,0;0,1⟧"], "差が正定値になるのは");
    has(&["⟦1, rho ; rho ,1⟧ ≽0"], "1−ρ² ≥ 0");
    judged(true, &["⟦s,1;1,s⟧ ≺0⇔s<-1"]);
    judged(false, &["⟦s,1;1,s⟧ ≺0⇔s<1"]);
    // 対称でなければ、決めない
    has(&["⟦a,1;2,b⟧ ≻0"], "真偽が決まりません");
    judged(true, &["⟦a^(2)+1,0;0,1⟧ ≻0"]);
    judged(false, &["⟦a,1;1,-a⟧ ≻0"]);
    judged(true, &["⟦a,b;c,d⟧ ⟦a,c;b,d⟧ ≽0"]);
    // 数の行列は、今までどおり
    judged(true, &["⟦2,1;1,2⟧ ≻0"]);
    judged(false, &["⟦1,2;2,1⟧ ≻0"]);
}

#[test]
fn definiteness_and_conditions() {
    judged(true, &["⟦a,1;1,b⟧ ≻0⇔a>0∧ab>1"]);
    judged(false, &["⟦a,1;1,b⟧ ≻0⇔a>0∧ab>2"]);
    judged(true, &["⟦1,a;a,1⟧ ≻0⇔ abs(a)<1"]);
    judged(false, &["⟦1,a;a,1⟧ ≻0⇔ abs(a)<=1"]);
    judged(true, &["⟦1,c;c,1⟧ ≽0⇔ abs(c)<=1"]);
    // 条件の集合の図
    for cond in ["⟦a,1;1,b⟧ ≻0", "@forall(v∈[-∞,∞]×[-∞,∞]∖⦃0⦄) v^(T) ⟦a,1;1,b⟧ v>0"] {
        has(&[&format!("⦃(a,b)∣((a,b)∈[-∞,∞]×[-∞,∞])∧({cond})⦄")], "像集合");
    }
}

// ---- とびとびの座標・直交する列 ----

#[test]
fn curves_for_each_integer() {
    has(&["(x,k)∈ℝ×ℤ", "y=x^(2)+k"], "番号ごとに 1 つの曲線の族（k ∈ ℤ）");
    has(&["(t,n)∈ℝ×ℕ", "y=nt"], "番号ごとに 1 つの曲線の族（n ∈ ℕ）");
    has(&["(x,k)∈ℝ×ℤ, y=x^(2)+k"], "番号ごとに 1 つの曲線の族（k ∈ ℤ）");
    has(&["(x,k)∈ℝ×⦃0,1,2⦄", "y=x^(2)+k"], "番号ごとに 1 つの曲線の族（k ∈ {0,1,2}）");
    has(&["(x,y,n)∈[-∞,∞]×[-∞,∞]×ℤ", "z=x^(2)+y^(2)+n"], "曲面の族");
    // 組の中だけの行は、今までの読み
    has(&["(x,k)∈ℝ×ℤ", "x^(2)+k^(2)=4"], "宣言 (x, k)");
}

#[test]
fn orthonormal_columns() {
    let dim = |rows: usize, cols: usize| format!("次元 {}", rows * cols - cols * (cols + 1) / 2);
    has(&["U∈ℝ^(4×2), U^(T)U=I"], "次元 5（");
    has(&["U∈ℝ^(4×2)", "U^(T)U=I"], "次元 5（");
    has(&["⦃U∣(U∈ℝ^(4×2))∧(U^(T)U=I)⦄"], "次元 5（");
    has(&["Q∈ℝ^(5×3), Q^(T)Q=I"], &dim(5, 3));
    has(&["Q∈ℝ^(3×3), Q^(T)Q=I"], "直交群 O(3)");
    has(&["U∈ℂ^(4×2), U^(∗)U=I"], "次元 12（");
    has(&["U∈ℝ^(2×3), U^(T)U=I"], "空集合");
    judged(true, &["@dim ⦃U∣(U∈ℝ^(4×2))∧(U^(T)U=I)⦄=5"]);
    judged(false, &["@dim ⦃U∣(U∈ℝ^(4×2))∧(U^(T)U=I)⦄=8"]);
    judged(true, &["@dim V_2(ℝ^(4))=5"]);
    judged(true, &["@dim SO(3)=3"]);
    judged(false, &["@dim O(4)=10"]);
    judged(true, &["@dim U(2)=4"]);
    judged(true, &["@dim SU(2)=3"]);
    judged(false, &["@dim SU(3)=9"]);
    has(&["W∈ℝ^(6×3), W^(T)W=I_2"], "空集合");
    // 決めた行列が満たすか
    judged(true, &["U= ⟦1,0;0,1;0,0;0,0⟧", "U∈ℝ^(4×2), U^(T)U=I"]);
    judged(false, &["U= ⟦1,0;0,1;0,1;0,0⟧", "U∈ℝ^(4×2), U^(T)U=I"]);
    judged(false, &["U= ⟦1,0;0,1;0,0⟧", "U∈ℝ^(4×2), U^(T)U=I"]);
}

// ---- 厳密値 ----

#[test]
fn matrix_exponentials_with_pi() {
    let a = "A= ⟦0,-1;1,0⟧";
    for left in ["e^(pi A)", "exp ( pi A)", "@sum(n,0,∞) ((( pi A)^(n))/(n!))"] {
        judged(true, &[a, &format!("{left}=-I")]);
        judged(false, &[a, &format!("{left}=I")]);
    }
    judged(true, &[a, "e^(((pi)/(2))A)=A"]);
    judged(true, &[a, "e^(((pi)/(4))A)=((1)/(sqrt(2)))(I+A)"]);
    let b = "B= ⟦0,-1,0;1,0,0;0,0,0⟧";
    judged(true, &[b, "e^(2 pi B)=I"]);
    judged(false, &[b, "e^(pi B)=I"]);
}

/// Γ の留数 (−1)ⁿ/n!: 記法・極限の定義・コーシーの積分
#[test]
fn residues_of_gamma_and_zeta() {
    for (yes, no) in [
        ("@res(z,-2) gamma (z)=((1)/(2))", "@res(z,-2) gamma (z)=-((1)/(2))"),
        ("@lim(z,-2) (z+2) gamma (z)=((1)/(2))", "@lim(z,-2) (z+2) gamma (z)=1"),
        ("((1)/(2 pi i)) @intset((z),abs(z+2)=((1)/(2)); {d_z})(gamma (z)) =((1)/(2))", "((1)/(2 pi i)) @intset((z),abs(z+2)=((1)/(2)); {d_z})(gamma (z)) =1"),
        ("@res(s,-3) gamma (s)=-((1)/(6))", "@res(s,-3) gamma (s)=((1)/(6))"),
        ("@res(z,-1) gamma (z)z^(2)=-1", "@res(z,-1) gamma (z)z^(2)=1"),
        ("@res(s,1) zeta (s)=1", "@res(s,1) zeta (s)=2"),
        ("@res(z,0) gamma (z) zeta (z)=-((1)/(2))", "@res(z,0) gamma (z) zeta (z)=((1)/(2))"),
        // 円の中の極 0, −1, −2 の留数の和 1 − 1 + 1/2
        ("@intset((z),abs(z)=((5)/(2)); {d_z})(gamma (z)) = pi i", "@intset((z),abs(z)=((5)/(2)); {d_z})(gamma (z)) =0"),
    ] {
        judged(true, &[yes]);
        judged(false, &[no]);
    }
    // 番号を文字のまま
    judged(true, &["@res(z,-n) gamma (z)=(((-1)^(n))/(n!))"]);
    judged(true, &["@forall(n∈ℕ) @res(z,-n) gamma (z)=(((-1)^(n))/(n!))"]);
    judged(false, &["@forall(n∈ℕ) @res(z,-n) gamma (z)=((1)/(n!))"]);
    // 0 の極が重なる形は、読まない
    has(&["@res(z,-n) ((gamma (z))/(z))"], "誤り");
}

#[test]
fn volumes_in_n_dimensions() {
    let ball = "⦃x∣(x∈ℝ^(4))∧(@norm(x) <=1)⦄";
    for left in ["{vol} (B^(4))".to_string(), format!("{{vol}} ({ball})"), format!("mu ({ball})"), "@boxint(x;-∞;∞;4)(@indicator( @cases(1, @norm(x) <=1; 0) ))".into(), "@intset((x),x_1^(2)+x_2^(2)+x_3^(2)+x_4^(2)<=1; {d_x})(1)".into()] {
        judged(true, &[&format!("{left}=((pi ^(2))/(2))")]);
        judged(false, &[&format!("{left}=((pi ^(2))/(3))")]);
    }
    let named = "A=⦃p∣(p∈ℝ^(5))∧(@norm(p) <=2)⦄";
    judged(true, &[named, "{vol} (A)=((256 pi ^(2))/(15))"]);
    judged(false, &[named, "{vol} (A)=((8 pi ^(2))/(15))"]);
    judged(true, &["{vol} ([0,2]^(5))=32"]);
    judged(false, &["{vol} ([0,2]^(5))=10"]);
    judged(true, &["{vol} ([-1,1]^(n))=2^(n)"]);
    judged(true, &["{vol} (B^(n))=((pi ^(n/2))/(gamma (n/2+1)))"]);
    judged(true, &["{vol} (B^(6))=((pi ^(3))/(6))"]);
    judged(false, &["{vol} (B^(6))=((pi ^(3))/(3))"]);
    judged(true, &["{vol} (S^(3))=2 pi ^(2)"]);
    judged(true, &["{vol} (⦃x∣(x∈ℝ^(4))∧(@lpnorm(x,1) <=1)⦄)=((2)/(3))"]);
    judged(true, &["{vol} (B^(4)(r))=((pi ^(2))/(2))r^(4)"]);
    judged(false, &["{vol} (B^(2)(r))=2 pi r"]);
    judged(true, &["@sum(n,0,∞) {vol} (B^(2n))=e^(pi)"]);
    // 殻と、3 次元までのほかの集合・まだ計算できない集合
    judged(true, &["{vol} (⦃x∣(x∈ℝ^(4))∧(1<= @norm(x) <=2)⦄)=((15 pi ^(2))/(2))"]);
    judged(false, &["{vol} (⦃x∣(x∈ℝ^(4))∧(1<= @norm(x) <=2)⦄)=8 pi ^(2)"]);
    judged(true, &["{vol} (⦃(x,y)∣0<=x<=1, 0<=y<=x⦄)=((1)/(2))"]);
    has(&["{vol} (⦃x∣(x∈ℝ^(4))∧(@norm(x) >=1)⦄)"], "誤り");
    // 不連続点の集合 D_(f)・集合の面積の命令は、今までどおり
    has(&["f(x)=floor(x)", "{lambda} (D_(f))"], "z = f(x, y)");
    assert!(!kind(&["{area}(⦃(x,y)∣x^2+4y^2<1⦄)"]).contains("面積で測りました"));
    // 自分で決めた vol は、その関数
    has(&["{vol} (r)=2r", "{vol} (3)"], "z = f(x, y)");
}

/// 複素の等式の跡と、値の式を合わせた 5・6 次元の宣言
#[test]
fn complex_relations_with_values() {
    let pair = "(z,w,u,v)∈ℂ^(2)×[-∞,∞]×[-∞,∞]";
    for (dims, decl, row) in [
        (5, "(z,w,u)∈ℂ^(2)×ℝ", "w^(2)=z, u= ln abs(z)"),
        (5, "(z,w,u)∈ℂ^(2)×ℝ", "zw=1, u= ln abs(z)"),
        (6, pair, "w^(2)=z, u= ln abs(z), v= arg z"),
        (6, pair, "w=e^(z), u= abs(w), v= arg w"),
        (6, pair, "z^(2)+w^(2)=1, u= Re (zw), v= Im (zw)"),
    ] {
        for lines in [&[decl, row][..], &[&format!("{decl}, {row}")]] {
            let k = within(dims, lines);
            assert!(k.contains("ふつう 2 次元の図形"), "{lines:?}: {k}");
        }
    }
}
