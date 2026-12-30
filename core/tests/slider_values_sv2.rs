//! スライダーをある値にしたときだけ誤りになっていた行（サンプルの検算 sv2）。
//! 1. 差がちょうど 0 になる数（$k=1$ の $f'(1)-1$・$\sin k-\sin1$）を、2D の表示で「桁落ち」と断っていた
//! 2. 成分にスライダーのある行列の $\det$・$\operatorname{rank}$・$\operatorname{tr}$ が、7 次から「6×6 まで」で止まっていた
//! 3. $\mathbf 1_{ab}(x)=\dots$ の $ab$ を、$ab$ が 2 以上の整数になる値で「1 を $ab$ 個並べたベクトル」と読んでいた

#[allow(dead_code)]
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// ` ; ` 区切りの行（`$k=1` はスライダー、最後が読む行）の種類の文
fn kind(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = rows.pop().unwrap();
    let mut s = Sets::new();
    for r in rows {
        s = match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => s.slider(n, v.parse().unwrap()),
            None => s.def(r),
        };
    }
    s.read(row)
}

fn all(rows: &[(&str, &str)]) {
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(want, line)| {
            let got = kind(line);
            let ok = match *want {
                "読める" => got.is_ok(),
                "誤り" => got.is_err(),
                w => got.as_ref().is_ok_and(|k| k.starts_with(w)),
            };
            (!ok).then(|| format!("{line}\n    {want} のはずが {got:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

#[test]
fn a_difference_that_is_zero_now_is_not_a_cancellation() {
    let curl = "K(P,Q)(x,y)= @diff(x) Q - @diff(y) P ; P(x,y)=-y ; Q(x,y)=kx";
    let (at, map) = (format!("$k=-1 ; {curl} ; K(P,Q)(0,0)"), format!("$k=-1 ; {curl} ; z=K(P,Q)(x,y)"));
    all(&[
        ("読める", &at),
        ("読める", &map),
        ("読める", "$k=1 ; f(x)=kx ; f'(1)-1"),
        ("読める", "$m=2 ; g(t)=mt^(3) ; g'(1)-6"),
        ("読める", "$k=1 ; sin (k)- sin (1)"),
        ("読める", "$a=0.6 ; $b=0.6 ; e^(a)-e^(b)"),
        ("読める", "$k=1 ; z=k-1"),
        ("読める", "$k=1 ; z=kx-x"),
        ("読める", "$k=0.3 ; f(x)=kx ; f'(1)-0.3"),
        // 丸めの残り −2.8×10⁻¹⁷ は、高い精度では 0
        ("読める", "$k=0.3 ; z=k-0.1-0.2"),
    ]);
    // 本当に桁の足りない差は、今までどおり断る（初等関数で書けない積分は、厳密の道でまとめられない）
    all(&[("誤り", "$c=0.4 ; y=10^(20)+ @int(t,0,x)(e^(-ct^(4))) -10^(20)")]);
}

#[test]
fn large_matrices_with_sliders() {
    let s = "S_(n)= @matrixof(i,1,n;j,1,n)(a^(abs(i-j)))";
    let t = "T_(n)= @matrixof(i,1,n;j,1,n)(@cases(c, i=j; 1, i≠j))";
    let u = "U_(n)= @matrixof(i,1,n;j,1,n)(b*i+j)";
    let rows = [
        // 0.64⁷ = 0.04398046511104
        ("読める", format!("$a=0.6 ; $n=8 ; {s} ; @det S_(n)")),
        ("読める", format!("$a=0.6 ; $n=10 ; {s} ; @det S_(n)")),
        ("読める", format!("$a=0.6 ; {s} ; @det S_8")),
        (TRUE, format!("$a=0.6 ; {s} ; @det S_8=0.04398046511104")),
        (FALSE, format!("$a=0.6 ; {s} ; @det S_8=0.04398")),
        (TRUE, format!("$a=0.5 ; {s} ; @det S_9=((3)/(4))^(8)")),
        (FALSE, format!("$a=0.5 ; {s} ; @det S_9=((3)/(4))^(9)")),
        (TRUE, format!("$a=-1 ; {s} ; @det S_7=0")),
        // (c−1)⁷(c+7)
        (TRUE, format!("$c=2 ; {t} ; @det T_8=9")),
        (FALSE, format!("$c=2 ; {t} ; @det T_8=8")),
        (TRUE, format!("$c=1 ; {t} ; @rank T_8=1")),
        (TRUE, format!("$c=2 ; {t} ; @rank T_8=8")),
        (FALSE, format!("$c=2 ; {t} ; @rank T_8=1")),
        (TRUE, format!("$c=2.5 ; {t} ; @tr T_12=30")),
        (TRUE, format!("$b=3 ; {u} ; @rank U_9=2")),
        (FALSE, format!("$b=3 ; {u} ; @rank U_9=3")),
    ];
    all(&rows.iter().map(|(w, l)| (*w, l.as_str())).collect::<Vec<_>>());
}

#[test]
fn an_indicator_named_with_two_sliders_is_a_function() {
    let one = "{one_ab} (x)= @cases(1, (a<=x<=b); 0)";
    for (a, b) in [(1, 2), (-1, -3), (-3, -1), (2, 2), (-1, 2), (1, 3)] {
        all(&[("one_ab の定義", &format!("$a={a} ; $b={b} ; {one} ; {one}")), ("y = f(", &format!("$a={a} ; $b={b} ; {one} ; y= {{one_ab}} (x)"))]);
    }
    all(&[
        (TRUE, &format!("$a=1 ; $b=2 ; {one} ; {{one_ab}} (2)=1")),
        (FALSE, &format!("$a=1 ; $b=2 ; {one} ; {{one_ab}} (3)=1")),
        // 𝟏_n は、今までどおり 1 を n 個並べたベクトル
        (TRUE, "$n=3 ; {one_n} * {one_n} =3"),
        (FALSE, "$n=3 ; {one_n} * {one_n} =2"),
    ]);
}
