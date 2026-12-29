//! 定義域の縁をまたぐ式（根号の中が負・0 で割る・対数の負の側）を点ごとに分けて計算しても（`core/src/eval/mixed.rs`）、
//! 組み立て直しの答えを使い回しても（`docs/perf/eval.md`）、答えが正しいこと。
//! 1 つの主張を、短い書き方・教科書の定義の式のまま・名前や数を変えた例の 3 通りで書き、真と偽を対にする。答えは手計算

#[path = "common/rows.rs"]
mod rows;

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::parser::parse;
use num_complex::Complex64;

/// （定義, 真の行, 偽の行）
type Pair = (&'static str, &'static str, &'static str);

/// 主張ごとに [短い書き方, 定義の式のまま, 名前・数を変えた例]
const CLAIMS: [[Pair; 3]; 10] = [
    // 半径 2 の上の半円: 高さ・広さ
    [
        ("f(x)=sqrt(4-x^(2))", "f(0)=2", "f(0)=1"),
        ("f(x)=@cases(sqrt(4-x^(2)), abs(x)<=2; 0)", "f(0)+f(3)=2", "f(0)+f(3)=3"),
        ("$r=3 ; g(t)=sqrt(r^(2)-t^(2))", "g(0)=3", "g(0)=2"),
    ],
    [
        ("f(x)=sqrt(4-x^(2))", "@int(x,-2,2) f(x)=2pi", "@int(x,-2,2) f(x)=pi"),
        ("", "@int(x,-2,2) sqrt(4-x^(2))=2pi", "@int(x,-2,2) sqrt(4-x^(2))=6"),
        ("h(s)=sqrt(9-s^(2))", "@int(s,-3,3) h(s)=9pi/2", "@int(s,-3,3) h(s)=9pi"),
    ],
    // ∫₀¹ ln x dx = −1
    [
        ("f(x)=ln(x)", "@int(x,0,1) f(x)=-1", "@int(x,0,1) f(x)=1"),
        ("", "@int(x,0,1) ln(x)=-1", "@int(x,0,1) ln(x)=-2"),
        ("g(u)=ln(2u)", "@int(u,0,1/2) g(u)=-1/2", "@int(u,0,1/2) g(u)=-1"),
    ],
    // 使わない側に値の無い場合分け
    [
        ("f(x)=@cases(sqrt(x), x>=0; -x, x<0)", "f(-3)+f(4)=5", "f(-3)+f(4)=4"),
        ("", "@cases(sqrt(4), 4>=0; -4)+@cases(sqrt(-3), -3>=0; 3)=5", "@cases(sqrt(4), 4>=0; -4)+@cases(sqrt(-3), -3>=0; 3)=4"),
        ("$a=2 ; g(t)=@cases(ln(t), t>=1; a t, t<1)", "g(1)+g(-1)=-2", "g(1)+g(-1)=2"),
    ],
    // √x·√x = x は x ≥ 0 だけ
    [
        ("f(x)=sqrt(x)^(2)", "f(3)=3", "f(3)=-3"),
        ("", "@forall(x∈[0,5]) sqrt(x)sqrt(x)=x", "@forall(x∈[0,5]) sqrt(x)sqrt(x)=x+1"),
        ("", "@forall(t∈[1,7]) sqrt(t-1)^(2)=t-1", "@forall(t∈[1,7]) sqrt(t-1)^(2)=t"),
    ],
    // 半円の高さの上の端
    [
        ("f(x)=sqrt(4-x^(2))", "@forall(x∈[-2,2]) f(x)<=2", "@forall(x∈[-2,2]) f(x)<=1"),
        ("", "@forall(x∈[-2,2]) sqrt(4-x^(2))<=2", "@forall(x∈[-2,2]) sqrt(4-x^(2))<=1.5"),
        ("", "@forall(s∈[-1,1]) sqrt(1-s^(2))<=1", "@forall(s∈[-1,1]) sqrt(1-s^(2))<=0.5"),
    ],
    // 0 で割る点のある逆数
    [
        ("f(x)=1/(x^(2)-1)", "f(2)=1/3", "f(2)=1/4"),
        ("", "@sum(k,2,4) 1/(k^(2)-1)=21/40", "@sum(k,2,4) 1/(k^(2)-1)=1/2"),
        ("$c=2 ; g(u)=1/(u-c)", "g(3)+g(1)=0", "g(3)+g(1)=2"),
    ],
    // 大きさを決めた行列式（終わった答えを使い回す）: det(max(i, j)) = (−1)^{n−1} n
    [
        ("K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_30=-30", "@det K_30=30"),
        ("", "@det @matrixof(i,1,30;j,1,30)(max (i,j))=-30", "@det @matrixof(i,1,30;j,1,30)(max (i,j))=30"),
        ("L_(m)=@matrixof(p,1,m;q,1,m)(max (p,q))", "@det L_31=31", "@det L_31=-31"),
    ],
    // min(i, j) の行列式は 1、対角の和は n(n+1)/2
    [
        ("K_(n)=@matrixof(i,1,n;j,1,n)(min (i,j))", "@det K_25=1", "@det K_25=25"),
        ("", "@det @matrixof(i,1,25;j,1,25)(min (i,j))=1", "@det @matrixof(i,1,25;j,1,25)(min (i,j))=0"),
        ("G_(m)=@matrixof(p,1,m;q,1,m)(3min (p,q))", "@det G_4=81", "@det G_4=27"),
    ],
    // 番号の付いた固有値（同じ文の行列は 1 回だけ読む）: ⟦2,1;1,2⟧ の固有値は 3 と 1
    [
        ("A=⟦2,1;1,2⟧", "{lambda}_1(A)=3", "{lambda}_1(A)=1"),
        ("A=⟦2,1;1,2⟧", "{lambda}_1(A)+{lambda}_2(A)=4", "{lambda}_1(A)+{lambda}_2(A)=3"),
        ("$b=3 ; S=⟦1,b;b,1⟧", "{lambda}_1(S)-{lambda}_2(S)=6", "{lambda}_1(S)-{lambda}_2(S)=4"),
    ],
];

#[test]
fn three_spellings_agree() {
    let mut bad = Vec::new();
    for (k, claim) in CLAIMS.iter().enumerate() {
        for ((defs, yes, no), how) in claim.iter().zip(["短い", "定義のまま", "変えた例"]) {
            for (row, want) in [(yes, "真"), (no, "偽")] {
                if let Some(e) = rows::wrong(defs, row, want) {
                    bad.push(format!("{k} {how} [{defs}] {row}: {want} のはずが {e}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 覚えた答えが、スライダーの値（大きさ・成分）と成分の式を変えても残らない（1 本のスレッドで行き来する）
#[test]
fn kept_answers_follow_the_values() {
    let rows = [
        ("K_(n)=@matrixof(i,1,n;j,1,n)(2min (i,j))", "@det K_20=2^(20)", "真"),
        ("K_(n)=@matrixof(i,1,n;j,1,n)(3min (i,j))", "@det K_20=2^(20)", "偽"),
        ("K_(n)=@matrixof(i,1,n;j,1,n)(3min (i,j))", "@det K_20=3^(20)", "真"),
        ("K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_20=-20", "真"),
        ("K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_21=21", "真"),
        ("K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_21=-20", "偽"),
        ("$m=20 ; K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_(m)=-20", "真"),
        ("$m=21 ; K_(n)=@matrixof(i,1,n;j,1,n)(max (i,j))", "@det K_(m)=-20", "偽"),
        ("$b=1 ; A=⟦2,b;b,2⟧", "{lambda}_1(A)=3", "真"),
        ("$b=2 ; A=⟦2,b;b,2⟧", "{lambda}_1(A)=3", "偽"),
        ("$b=2 ; A=⟦2,b;b,2⟧", "{lambda}_1(A)=4", "真"),
    ];
    let mut bad = Vec::new();
    for (defs, row, want) in rows.iter().chain(rows.iter().rev()).chain(&rows) {
        if let Some(e) = rows::wrong(defs, row, want) {
            bad.push(format!("[{defs}] {row}: {want} のはずが {e}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 縁をまたぐ点の列をまとめて計算した値と、1 点ずつ計算した値が同じ（零の符号のほかはビットまで。1 点だけの計算は、前から −0 を残す）
#[test]
fn columns_and_single_points_agree() {
    let rows = [
        "sqrt(4-x^(2)-y^(2))", "ln(x^(2)+y^(2)-1)", "(1-x y)^(1.5)", "(x+y)^(-0.5)", "1/(x y)", "sqrt(x)/ln(y)", "sqrt(sin(3x)cos(y))", "max(sqrt(x),y)", "abs(x)^(y+0.07)", "abs(sqrt(x)-1)^(0.5)",
        "e^(-1/x)+sqrt(y)", "floor(sqrt(x))-1/y",
    ];
    let side: Vec<f64> = (0..41).map(|k| -3.0 + 0.15 * k as f64).collect();
    let (xs, ys): (Vec<f64>, Vec<f64>) = side.iter().flat_map(|&y| side.iter().map(move |&x| (x, y))).unzip();
    for src in rows {
        let p = graph_core::eval::Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
        let mut all = vec![0.0; xs.len()];
        p.eval_batch_real(&[&xs, &ys], &mut all);
        let mut values = 0;
        for (k, v) in all.iter().enumerate() {
            let mut one = [0.0];
            p.eval_batch_real(&[&xs[k..k + 1], &ys[k..k + 1]], &mut one);
            assert!(*v == one[0] || v.is_nan() && one[0].is_nan(), "{src}（{}, {}）: {v:?} と {:?}", xs[k], ys[k], one[0]);
            values += usize::from(v.is_finite());
        }
        assert!(values > 100 && values < all.len() || src.starts_with("abs") || src.starts_with("1/") || src.starts_with("floor") || src.starts_with("e^"), "{src}: {values}");
    }
}

/// 種類の文が、値の無い点の数で変わらない（スライダーを動かしても下の行が揺れない）
#[test]
fn the_kind_of_the_row_stays() {
    let read = |a: f64| {
        let params: Params = [("a".to_string(), Complex64::new(a, 0.0))].into();
        graph_core::views::look("z=sqrt(a-x^(2)-y^(2))", &params, &Space::basic(3, [0, 1, 2], vec![0.0; 3]), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "").map(|l| l.kind)
    };
    let first = read(4.0).unwrap();
    for a in [0.5, 1.0, 9.0, 40.0] {
        assert_eq!(read(a).unwrap(), first, "a = {a}");
    }
}
