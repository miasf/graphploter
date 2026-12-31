//! 文書 37 の LN9: ブロック行列・もう決めた行列の等式・複素の空間・始域が部分空間の写像・$\forall$ と $\Rightarrow$。
//!
//! 文の答えは手計算で決めた表 `data/linear_rest.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/linear_rest.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexLinearRest.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use sets::Sets;
use view::Sheet;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/linear_rest.tsv"), include_str!("data/linear_rest.txt"));
}

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

const A: &str = "A=⟦1,2;3,5⟧";

/// ブロック行列: 大きさが合わない・逆行列が無いときは、答えを言わない
#[test]
fn blocks_that_do_not_fit_are_refused() {
    let e = with(&[A, "B=⟦1,0,2;2,1,1⟧", "D=⟦2,1;1,3⟧"]).error("@det ⟦A,B;O,D⟧=@det A @det D");
    assert!(e.contains("2 列目に、3 列と 2 列のブロック"), "{e}");
    // A が正則でなければ、シューア補行列の等式は言わない
    let e = with(&["A=⟦1,2;2,4⟧", "B=⟦1,0;2,1⟧", "C=⟦0,1;1,1⟧", "D=⟦2,1;1,3⟧"]).error("@det ⟦A,B;C,D⟧=@det A @det(D-CA^(-1)B)");
    assert!(e.contains("逆行列はありません"), "{e}");
    // det AB は、積の行列式（前は「det(AB) と書いてください」の誤り）
    assert!(with(&[A, "B=⟦2,0;0,3⟧"]).read("@det AB=-6").unwrap().contains("（真）"));
    assert!(with(&[A, "B=⟦2,0;0,3⟧"]).read("@det AB=6").unwrap().contains("（偽）"));
}

/// もう決めた名前が左の行は、新しく打った行だけ等式。保存した行（印 `line` が無い）と、まだ決めていない名前のある分解の行は、今までのまま
#[test]
fn a_name_already_given_makes_an_equation() {
    let defs = [A, "P=⟦1,1;1,-1⟧", "D=⟦3,0;0,1⟧"];
    let saved = Sheet::new(&[defs[0], defs[1], defs[2], "A=PDP^(-1)"]);
    assert!(saved.kind(3).starts_with("A の定義"));
    assert!(with(&defs).read("A=PDP^(-1)").unwrap().contains("（偽）"));
    // 自分しか決めていない名前・まだ決めていない名前
    assert!(Sheet::new(&[defs[0], defs[1], defs[2], "B=PDP^(-1)"]).set("line", true).kind(3).starts_with("B の定義"));
    let new = Sheet::new(&[A, "A=LU"]).set("line", true).kind(1);
    assert!(new.contains("A = LU") && !new.contains("（真）"), "{new}");
    // 自分の行も一覧に入る（画面は、定義の後ろに自分の行を付けて渡す）
    let own = Sheet::new(&[A, "P=⟦1,1;1,-1⟧", "A=PA"]).set("line", true);
    assert!(own.kind(2).contains("（偽）"));
    // スライダーの名前は、今までどおりスライダー
    assert!(with(&[A]).slider("M", 2.0).read("M=3").unwrap().contains("パラメータ"));
    // 成分 A_{12}。行列が無ければスライダー
    assert!(with(&[A]).read("A_12=2").unwrap().contains("（真）"));
    assert!(with(&[A]).read("A_21=2").unwrap().contains("（偽）"));
    assert!(with(&[A]).read("B_12=2").unwrap().contains("パラメータ"));
    assert!(with(&[A]).read("A_33=2").unwrap().contains("パラメータ"));
}

/// 行の文と注、または誤りの文
fn say(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Err(e) => format!("誤り: {e}"),
        Ok(l) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", l.kind)
        }
    }
}

#[track_caller]
fn says(rows: &[&str], parts: &[&str]) {
    let got = say(rows);
    for p in parts {
        assert!(got.contains(p), "{rows:?}\n    「{p}」が無い: {got}");
    }
}

/// ℂ の上か ℝ の上かを、いつも書く
#[test]
fn complex_spaces_say_their_scalars() {
    says(&["@dim ℂ^(3)"], &["= 3", "ℂ の上の次元。ℝ の上では 6 次元"]);
    says(&["U=@span((1,i),(i,-1))", "U"], &["span_ℂ{(1, i)}", "1 次元"]);
    says(&["U={scalars}(ℝ)@span((1,i),(i,-1))", "U"], &["span_ℝ{", "2 次元", "ℝ の上の次元"]);
    says(&["{scalars}(ℂ)@span((1,i),(i,-1))"], &["span_ℂ((1,i),(i,-1)) = span_ℂ{(1, i)}", "1 次元"]);
    // エルミート行列は、i 倍すると外へ出る
    let h = "H=⦃A∣(A∈M_2(ℂ))∧(A^(∗)=A)⦄";
    says(&[h, "@dim H"], &["= 4", "ℝ の上の次元", "ℂ の上の部分空間ではない"]);
    says(&[h, "@dim {scalars}(ℂ)H=4"], &["誤り", "i 倍で閉じていない"]);
    says(&["@dim {scalars}(ℂ)ℝ^(2)"], &["誤り", "ℂ の上の空間ではありません"]);
    // 共役の入った写像は、ℝ の上でだけ線型
    let half = "@spacemap(T;ℂ^(2);ℂ;z,w;z+conj(w))";
    says(&[half], &["線型写像 T: ℂ² → ℂ", "ℂ の上では線型ではない", "階数 2"]);
    says(&["@spacemap(T;ℂ^(2);ℂ;z,w;z+i w)"], &["階数 1", "核は 1 次元", "全射", "[1 i]", "ℂ の上でも線型"]);
    says(&[half, "B=((1,0),(0,1))", "C=(1)", "{repr}(T,B,C)"], &["誤り", "ℂ の上では線型でない"]);
}

/// 商空間から出る写像は、代表の取り方で変わらないことを確かめてから
#[test]
fn maps_from_quotients_are_checked() {
    let w = "W=@span((1,1))";
    says(&[w, "@spacemap(f;ℝ^(2)/W;ℝ;x,y;x+y)"], &["誤り", "代表の取り方で値が変わる", "(0, 0) と (1, 1)", "0 と 2"]);
    says(&[w, "@spacemap(f;ℝ^(2)/W;ℝ;x,y;(x-y)^(2))"], &["線型でない写像"]);
    says(&[w, "@spacemap(f;ℝ^(2)/W;ℝ;x,y;x y)"], &["誤り", "代表の取り方で値が変わる"]);
    let f = "@spacemap(f;ℝ^(2)/W;ℝ;x,y;2x-2y)";
    says(&[w, f], &["階数 1、核は 0 次元。全単射", "代表の取り方によらない"]);
    says(&[w, f, "[f]=2"], &["誤り", "決まった基底がありません"]);
    // 始域は、商のまま書く。図は、W に平行な層が 1 点に写る図
    says(&[w, f], &["線型写像 f: ℝ²/span{(1, 1)} → ℝ"]);
    assert!(!Sheet::new(&[w, f]).set("line", true).scene(1).lines.is_empty());
    says(&["U=@span((1,0,1),(0,1,1))", "W=@span((1,1,2))", "@spacemap(g;U/W;ℝ;x,y,z;x-y)"], &["g: span{(1, 0, 1), (0, 1, 1)}/span{(1, 1, 2)} → ℝ", "階数 1"]);
    // 終域が商なら、分母の元の違いは同じ値
    says(&[w, "@spacemap(f;ℝ^(2)/W;ℝ^(2)/W;x,y;(y,x))"], &["階数 1", "全単射"]);
    says(&["V=@span((1,0))", w, "@spacemap(f;ℝ^(2)/W;ℝ^(2)/V;x,y;(y,x))"], &["誤り", "代表の取り方で値が変わる"]);
}

#[test]
fn maps_on_subspaces_need_a_basis_of_the_subspace() {
    let rows = ["U=@span((1,0,1),(0,1,1))", "@spacemap(T;U;ℝ^(2);x,y,z;(x+z,y))"];
    let with = |more: &[&'static str]| [&rows[..], more].concat();
    says(&with(&["B=((1,0,0),(0,1,0))", "C=((1,0),(0,1))", "{repr}(T,B,C)"]), &["誤り", "B は", "基底ではありません"]);
    says(&with(&["@det T"]), &["誤り", "始域と終域が同じ写像"]);
    says(&with(&["[T]"]), &["誤り", "決まった基底がありません"]);
}

#[test]
fn dual_basis_vectors_are_functions() {
    let b = "{cal_B}=((1,1),(1,-1))";
    says(&[b, "b_1^(∗)(3,1)=2"], &["（真）", "b₁* は基底 B の双対基底の 1 本目", "b₁*(x,y) = (1/2)x + (1/2)y"]);
    // 基底にならない並び・複素の並びでは、言わない
    says(&["{cal_B}=((1,1),(2,2))", "b_1^(∗)(3,1)=2"], &["誤り", "基底ではない"]);
    assert!(!say(&["{cal_B}=((1,i),(1,-i))", "b_1^(∗)(3,1)=2"]).contains("（真）"));
    // 基底の並びが無ければ、今までの共役転置
    says(&["b_1=(1,2)", "b_1^(∗)(3,1)=5"], &["（真）", "共役転置"]);
}

/// 途中までの調べで「真」と言わない
#[test]
fn implications_over_spaces() {
    says(&["@spaceall(p;{polys}(ℝ,t,2);;p(0)p(0)=3⇒p(1)=0)"], &["決められません"]);
    says(&["@spaceall(p;{polys}(ℝ,t,2);;p(0)=0⇒p(1)<1)"], &["誤り", "等式"]);
    says(&["@spaceall(p;{polys}(ℝ,t,2);;p(0)=p(1)⇒p'=0)"], &["（偽）", "反例 p = "]);
    // 部分空間の中だけを動く
    says(&["U=⦃p∣(p∈{polys}(ℝ,t,2))∧(p(0)=0)⦄", "@spaceall(p;U;;p(1)=0∧p(2)=0⇒p=0)"], &["（真）"]);
    says(&["U=⦃p∣(p∈{polys}(ℝ,t,3))∧(p(0)=0)⦄", "@spaceall(p;U;;p(1)=0∧p(2)=0⇒p=0)"], &["（偽）", "t³"]);
}

/// 数の全体 ℂ だけを動く文は、今までの判定のまま（絶対値・∃・不等式・集合の ∈ も読む）。ℂ² からは、空間を動く文
#[test]
fn statements_over_the_numbers_keep_their_reading() {
    says(&["@forall(z∈ℂ)@exists(w∈ℂ)z+w=0"], &["（真）"]);
    says(&["@forall(z∈ℂ)@exists(w∈ℂ)zw=1"], &["（偽）"]);
    says(&["@forall(z∈ℂ)abs(z)>=0"], &["（真）"]);
    says(&["@forall(z∈ℂ)abs(z)>0"], &["（偽）"]);
    says(&["@forall(z∈ℂ)@forall(w∈ℂ)(zw=0⇒z=0∨w=0)"], &["（真）"]);
    says(&["@forall(z∈ℂ^(2))(z_1=0∧z_2=0⇒z=0)"], &["（真）"]);
    says(&["@forall(z∈ℂ^(2))(z_1=0⇒z=0)"], &["（偽）"]);
}

/// 行の厳密値の欄（LaTeX）
fn exact(rows: &[&str]) -> String {
    let params = graph_core::eval::Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    graph_core::exact::evaluate(&own[0], &params).latex
}

/// 大きさが n+1・2n の行列族、2 つの文字の長方形、帯・端の規則
#[test]
fn families_of_other_shapes() {
    let k = "K_(n)=@matrixof(i,1,n+1;j,1,n+1)(max(i,j))";
    says(&[k], &["n+1 次の正方行列"]);
    assert_eq!(exact(&[k, "@det K_(n)"]), "(-1)^{n}(n+1)");
    says(&[k, "K_(n)+I_(n)"], &["誤り", "大きさ"]);
    // 漸化式の番号は、大きさの文字と混ぜない
    let p = "P_(n)=@matrixof(i,0,n;j,0,n)(@cases(1,i=j;-1,j=i+1;1,i=j+1;0))";
    let got = exact(&[p, "@det P_(n)"]);
    assert!(got.starts_with("D_{k}=D_{k-1}+D_{k-2}"), "{got}");
    says(&[p, "@det P_(n)"], &["n+1 次"]);
    let b = "B_(m,n)=@matrixof(i,1,m;j,1,n)(i+j)";
    says(&[b, "@rank B_(m,n)"], &["階数は m と n と 2 の最小値"]);
    says(&[b, "B_(m,n)B_(m,n)"], &["誤り", "m×n の行列と m×n の行列は掛けられません"]);
    says(&[b, "B_(m,n)=B_(n,m)"], &["誤り", "比べられません"]);
    // 場合分けの成分は、小さい大きさで合っても「真」と言わない
    let d = "D_(m,n)=@matrixof(i,1,m;j,1,n)(@cases(1,i=j;0))";
    says(&[d, "D_(m,n)^(T)=D_(n,m)"], &["決められません"]);
    assert!(!say(&[d, "D_(m,n)D_(n,m)=I_(m)"]).contains("（真）"));
    // 幅 2 の帯は、係数の一定な漸化式
    let w = "W_(n)=@matrixof(i,1,n;j,1,n)(@cases(2,i=j;1,j=i+1;1,i=j+2;0))";
    assert!(exact(&[w, "@det W_(n)"]).starts_with("D_{n}=2D_{n-1}+D_{n-3}"), "{}", exact(&[w, "@det W_(n)"]));
    // 番号の入った帯は、規則に無い
    assert!(!say(&["V_(n)=@matrixof(i,1,n;j,1,n)(@cases(i,i=j;1,abs(i-j)=2;0))", "@det V_(n)"]).contains("どの n でも"));
    // 文字のべきは、等式の行だけ
    let j = "J_(n)=@matrixof(i,1,n;j,1,n)(1)";
    says(&[j, "J_(n)^(m)"], &["誤り", "数学的帰納法"].map(|t| if t == "数学的帰納法" { "帰納法" } else { t }));
    says(&[j, "J_(n)^(m)=n^(m-1)J_(n)"], &["（真）", "m（1 以上の整数）", "帰納法"]);
    says(&["N_(n)=@matrixof(i,1,n;j,1,n)([j=i+1])", "N_(n)^(m)=@matrixof(i,1,n;j,1,n)([j=i+m])"], &["決められません"]);
}
