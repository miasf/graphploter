//! 縮約の「足している項」（`views/tensor_picture.rs` の summands）と、同じことの 3 通りの書き方。答えは手で求めたもの
//!
//! 1. 短い書き方（$T$ の行の ⚙ で軸を「足す」・`einsum`・`M=uA+vB` の混ぜ方） 2. 定義の式のまま（$\sum_kT_{ijk}w_k$・$\det(uA+vB)=0$）
//! 3. 名前・次元・数を変えた例。真の行と偽の行は対にする
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::Sheet;

/// 終わりの行を、足している項の図に（`at` は選ぶ成分の、行と列）
fn terms(rows: &[&str], at: (i32, i32), sets: &[(&str, &str)]) -> Scene {
    let s = Sheet::new(rows).set("tcells", true).set("tcy", -at.0).set("tcx", at.1);
    sets.iter().fold(s, |s, (k, v)| s.set(k, v)).scene(rows.len() - 1)
}

/// 和の内訳の文
#[track_caller]
fn told(rows: &[&str], at: (i32, i32), sets: &[(&str, &str)], want: &str) {
    let s = terms(rows, at, sets);
    assert!(s.notes.iter().any(|n| n == want), "{rows:?}: 「{want}」が無い: {} {:?}", s.kind, s.notes);
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = match Sheet::new(rows).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    };
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{rows:?}: {k}");
}

const T: &str = "T_(ijk)=100i+10j+k,1<=i<=2,1<=j<=3,1<=k<=2";
const W: &str = "w=(3,-1)";

/// Σ_k T_{21k} w_k = 3·211 − 212 = 421
#[test]
fn one_contraction_written_many_ways() {
    let want = "421 = 633 + (−212)";
    told(&[W, T], (2, 1), &[("tax3", "sum"), ("tw3", "3,-1")], want);
    told(&[W, T], (2, 1), &[("tax3", "sum"), ("tw3", "w")], want);
    for sum in ["@sumset(k; ⊤) T_(ijk)w_(k)", "@sum(k,1,2) T_(ijk)w_(k)", "@sumset(k; ⊤) w_(k)T_(ijk)", "{einsum} (\"ijk,k->ij\",T,w)"] {
        told(&[T, W, sum], (2, 1), &[], want);
    }
    for sum in ["S_(ij)=@sumset(k; ⊤) T_(ijk)w_(k)", "S={einsum} (\"ijk,k->ij\",T,w)", "S_(ab)=@sum(c,1,2) T_(abc)w_(c)"] {
        let s = terms(&[T, W, sum], (2, 1), &[]);
        assert!(s.kind.contains("S の足し算の内訳") && s.notes.iter().any(|n| n == want), "{sum}: {} {:?}", s.kind, s.notes);
    }
    // 名前を変えても
    told(&["R_(abc)=100a+10b+c,1<=a<=2,1<=b<=3,1<=c<=2", "q=(3,-1)", "@sumset(c; ⊤) R_(abc)q_(c)"], (2, 1), &[], want);
    // 答えの行の値とも、文で書いた主張とも同じ
    judged(true, &[T, W, "@sumset(k; ⊤) T_(21k)w_(k)=421"]);
    judged(false, &[T, W, "@sumset(k; ⊤) T_(21k)w_(k)=422"]);
    judged(true, &[T, W, "@sumset(k; ⊤) T_(ijk)w_(k)=3T_(ij1)-T_(ij2)"]);
    judged(false, &[T, W, "@sumset(k; ⊤) T_(ijk)w_(k)=3T_(ij1)+T_(ij2)"]);
}

/// ⚙ を入れなければ、今までの答えのまま
#[test]
fn without_the_setting_the_answer_is_the_same() {
    for row in ["@sumset(k; ⊤) T_(ijk)w_(k)", "S_(ij)=@sumset(k; ⊤) T_(ijk)w_(k)"] {
        let k = Sheet::new(&[T, W, row]).kind(2);
        assert!(!k.contains("内訳") && !k.contains("出せません"), "{k}");
    }
}

/// 行列の積・対角の和・内積・ベクトルとの積
#[test]
fn products_of_matrices_show_their_terms() {
    let (a, b) = ("A=⟦1,2;3,4⟧", "B=⟦5,6;7,8⟧");
    // (AB)₂₁ = 3·5 + 4·7
    for sum in ["@sumset(j; ⊤) A_(ij)B_(jk)", "C_(ik)=@sumset(j; ⊤) A_(ij)B_(jk)", "@sum(j,1,2) A_(ij)B_(jk)", "{einsum} (\"ij,jk->ik\",A,B)"] {
        told(&[a, b, sum], (2, 1), &[], "43 = 15 + 28");
    }
    judged(true, &[a, b, "D=A B", "@sumset(j; ⊤) A_(ij)B_(jk)=D_(ik)"]);
    judged(false, &[a, b, "D=B A", "@sumset(j; ⊤) A_(ij)B_(jk)=D_(ik)"]);
    // 和の前の係数は、項ごとに掛ける
    told(&[a, b, "2@sumset(j; ⊤) A_(ij)B_(jk)"], (2, 1), &[], "86 = 30 + 56");
    told(&[a, b, "C_(ik)=-@sum(j,1,2) A_(ij)B_(jk)"], (2, 1), &[], "−43 = (−15) + (−28)");
    // 縦の番号で足す AᵀB: (1,2) は 1·6 + 3·8
    told(&[a, b, "@sumset(k; ⊤) A_(ki)B_(kj)"], (1, 2), &[], "30 = 6 + 24");
    // 対角の和は 1 つの数
    for sum in ["@sumset(i; ⊤) A_(ii)", "{einsum} (\"ii\",A)", "@sum(n,1,2) A_(nn)"] {
        told(&[a, sum], (1, 1), &[], "5 = 1 + 4");
    }
    // 行列とベクトル: (Av)₂ = 3·5 − 4·2
    let v = "v=(5,-2)";
    told(&[a, v, "@sumset(j; ⊤) A_(ij)v_(j)"], (2, 1), &[], "7 = 15 + (−8)");
    // 2 つの番号で足す ⟨A,B⟩ = 5 + 12 + 21 + 32
    told(&[a, b, "@sumset((i,j); ⊤) A_(ij)B_(ij)"], (1, 1), &[], "70 = 5 + 12 + 21 + 32");
    told(&[a, b, "@sumset(i; ⊤) @sumset(j; ⊤) A_(ij)B_(ij)"], (1, 1), &[], "70 = 5 + 12 + 21 + 32");
    judged(true, &[a, b, "@sumset((i,j); ⊤) A_(ij)B_(ij)=70"]);
    judged(false, &[a, b, "@sumset((i,j); ⊤) A_(ij)B_(ij)=71"]);
}

/// 答えが 3 軸から: 固定した番号の断面で。範囲の外はすり替えない
#[test]
fn answers_with_more_axes() {
    let four = "R_(ijkl)=i+2j+4k+8l,1<=i<=2,1<=j<=2,1<=k<=2,1<=l<=2";
    // (1,1,2): (1+2+8+8) + (1+2+8+16) = 19 + 27
    told(&[four, "@sumset(l; ⊤) R_(ijkl)"], (1, 1), &[("tat3", "2")], "46 = 19 + 27");
    told(&[four], (1, 1), &[("tax4", "sum"), ("tat3", "2")], "46 = 19 + 27");
    let s = terms(&[four, "@sumset(l; ⊤) R_(ijkl)"], (1, 1), &[("tat3", "3")]);
    assert!(s.cells.is_none() && s.notes[0].contains("範囲の外"), "{:?}", s.notes);
    judged(true, &[four, "@sumset(l; ⊤) R_(112l)=46"]);
    judged(false, &[four, "@sumset(l; ⊤) R_(112l)=45"]);
}

/// 分数・スライダー・未定
#[test]
fn fractions_sliders_and_undecided_terms() {
    told(&["A=⟦1/2,1/3;-1,0⟧", "v=(1,1)", "@sumset(j; ⊤) A_(ij)v_(j)"], (1, 1), &[], "5/6 = 0.5 + 1/3");
    let s = Sheet::new(&["A=⟦1,p;0,2⟧", "v=(4,3)", "@sumset(j; ⊤) A_(ij)v_(j)"]).param("p", -2.0).set("tcells", true).scene(2);
    assert!(s.notes.iter().any(|n| n == "−2 = 4 + (−6)"), "{:?}", s.notes);
    // 1 つ目の断面だけを決めた T。足す項に未定があれば、和も未定（0 を足したことにしない）
    let rows = ["A=⟦1,2;3,4⟧", "T∈ℝ^(2×2×2)", "T_(ij1)=A_(ij)", "S=2T"];
    let s = Sheet::new(&rows).set("tcells", true).set("tax3", "sum").scene(3);
    assert!(s.notes.iter().any(|n| n.contains("和も未定")), "{:?}", s.notes);
}

/// 複素数の成分: 整数・分数なら i のまま厳密に
#[test]
fn complex_terms() {
    told(&["A=⟦i,2;3,4i⟧", "@sumset(k; ⊤) A_(kk)"], (1, 1), &[], "5i = i + 4i");
    told(&["A=⟦1+i,2;0,1/2⟧", "v=(1-i,i)", "@sumset(j; ⊤) A_(ij)v_(j)"], (1, 1), &[], "2+2i = 2 + 2i");
    told(&["A=⟦1+i,2;0,1⟧", "@sumset(k; ⊤) A_(kk)"], (1, 1), &[], "2+i = (1+i) + 1");
}

/// 範囲を付けた族の定義の行は、自分自身と比べて「真」と言わない
#[test]
fn a_definition_is_not_a_claim() {
    for rows in [vec!["T_(ij)=i+j,1<=i<=2,1<=j<=2"], vec!["G=⟦1,2;3,4⟧", "H_(ij)=G_(ji),1<=i<=2,1<=j<=2"]] {
        let k = Sheet::new(&rows).kind(rows.len() - 1);
        assert!(!k.contains("成り立") && k.contains("の定義"), "{k}");
    }
    // もう決めてある行列との等式は、今までどおり真偽
    judged(false, &["G=⟦1,2;3,4⟧", "G_(ij)=G_(ji),1<=i<=2,1<=j<=2"]);
    judged(true, &["G=⟦1,2;2,4⟧", "G_(ij)=G_(ji),1<=i<=2,1<=j<=2"]);
}

/// 内訳を並べられない和は、答えだけのまま（誤りにしない）
#[test]
fn sums_that_are_not_boxes_stay() {
    // ベクトルの積の和・1 から始まらない和
    for rows in [vec!["a_1=(1,2)", "a_2=(0,1)", "@sum(k,1,2) a_(k)⊗a_(k)⊗a_(k)"], vec!["A=⟦1,2;3,4⟧", "@sum(j,2,2) A_(ij)"]] {
        let last = rows.len() - 1;
        let (on, off) = (Sheet::new(&rows).set("tcells", true).read(last), Sheet::new(&rows).read(last));
        let (on, off) = (on.unwrap().kind, off.unwrap().kind);
        assert!(on.starts_with(off.split('（').next().unwrap()) && on.contains("この行では出せません"), "{on} / {off}");
    }
}

// ---- 2 枚の行列の混ぜ方の 3 通り ----

/// 像がつぶれる ⇔ det(uA+vB)=0 ⇔ 0 でないベクトルが 0 に行く ⇔ 階数が 2 より小さい
#[test]
fn collapsing_in_three_ways() {
    // 例ごとに、つぶれる (u, v) と、つぶれない (u, v)
    let cases: [(&str, &str, (f64, f64), (f64, f64)); 5] = [
        ("⟦1,2;0,1⟧", "⟦1,0;1,-1⟧", (0.0, 0.0), (1.0, 1.0)),   // u² − 2uv − v²
        ("⟦2,1;0,1⟧", "⟦0,1;1,0⟧", (1.0, 1.0), (1.0, 0.5)),    // 2u² − uv − v²
        ("⟦1,0;0,1⟧", "⟦0,1;1,0⟧", (0.7, -0.7), (0.7, -0.6)),  // u² − v²
        ("⟦2,0;0,1⟧", "⟦3,0;0,0⟧", (3.0, -2.0), (3.0, 2.0)),   // u(2u + 3v)
        ("⟦1,0;0,1⟧", "⟦0,1;0,0⟧", (0.0, 1.0), (1.0, 1.0)),    // u²
    ];
    for (a, b, zero, not) in cases {
        for ((u, v), flat) in [(zero, true), (not, false)] {
            for names in [["A", "B", "M", "u", "v"], ["P", "Q", "N", "a", "c"]] {
                let [p, q, m, s, t] = names;
                let (da, db, dm) = (format!("{p}={a}"), format!("{q}={b}"), format!("{m}={s}{p}+{t}{q}"));
                let on = |row: &str, truth: bool| {
                    let k = Sheet::new(&[&da, &db, &dm, row]).param(s, u).param(t, v).kind(3);
                    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{a} {b} ({u}, {v}) {row}: {k}");
                };
                // 図の文
                let picture = Sheet::new(&[&da, &db, &dm]).param(s, u).param(t, v).set("linalg", "mix").scene(2);
                assert_eq!(picture.notes[1].starts_with(&format!("det {m} = 0:")), flat, "{:?}", picture.notes);
                assert_eq!(!picture.notes[0].contains("0 に写る向きはありません"), flat, "{:?}", picture.notes);
                on(&format!("@det ({s}{p}+{t}{q})=0"), flat);
                on(&format!("@det ({m})≠0"), !flat);
                on(&format!("@rank {m}<2"), flat);
                // 平面の図の、今の点の真偽
                let plane = Sheet::new(&[&da, &db, &format!("@det ({s}{p}+{t}{q})=0")]).param(s, u).param(t, v).set("plane", true).scene(2);
                assert_eq!(plane.notes[1].ends_with("成り立ちます"), flat, "{:?}", plane.notes);
            }
        }
    }
}
