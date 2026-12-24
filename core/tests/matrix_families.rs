//! 文書 37 の LN2: 大きさが文字 $n$ の行列（行列族）。答えは手計算。式は計算エンジンの文（`latexToText` の出力）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::scene::Role;
use sets::Sets;
use view::Sheet;

fn family(name: &str, entry: &str) -> String {
    format!("{name}_(n)= @matrixof(i,1,n;j,1,n)({entry})")
}

/// 厳密値の欄（LaTeX）と、その下の説明
#[track_caller]
fn exact(defs: &[&str], params: &[(&str, f64)], row: &str) -> (String, String) {
    let params: Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut rows = [row.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap_or_else(|e| panic!("{row}: {e}"));
    let r = graph_core::exact::evaluate(&rows[0], &params);
    assert!(matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)), "{row}: {:?}", r.outcome);
    (r.latex, r.notes.join("／"))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

/// n が文字のままの行列式。名前・番号の文字・成分を変えて
#[test]
fn determinants_for_every_size() {
    for (entry, want) in [
        ("max (i,j)", "(-1)^{n-1}n"),
        ("max (i,j)+2", "(-1)^{n-1}(n+2)"),
        ("min (i,j)", "1"),
        ("abs(i-j)", "(-1)^{n-1}2^{n-2}(n-1)"),
        ("a^(abs(i-j))", "(-1)^{n-1}(a+1)^{n-1}(a-1)^{n-1}"),
        ("@cases(2, i=j; 1)", "n+1"),
        ("@cases(2, i=j; -1, abs(i-j)=1; 0)", "n+1"),
        ("@cases(3, i=j; 1, abs(i-j)=1; 0)", ""),
        ("@cases(i, i<=j; 0)", "n!"),
        ("x_(i)^(j-1)", r"\prod_{1\le i<j\le n}\left(x_{j}-x_{i}\right)"),
        ("gcd (i,j)", r"\prod_{k=1}^{n}\varphi(k)"),
        ("nCr(i+j-2,i-1)", "1"),
        ("@cdiff(ij) +1", "n+1"),
        ("[i=j]+i j", r"\frac{(n+2)(2n^{2}-n+3)}{6}"),
        ("(i+j)^(2)", "0"),
    ] {
        let k = family("K", entry);
        let (latex, _) = exact(&[&k], &[], "@det K_(n)");
        if want.is_empty() {
            assert!(latex.starts_with(r"D_{n}=3D_{n-1}-D_{n-2}"), "{entry}: {latex}");
        } else {
            assert_eq!(latex, want, "{entry}");
        }
    }
    // 番号と大きさの文字を変えても（使う行の文字が違っても）
    let q = "Q_(m)= @matrixof(p,1,m;q,1,m)(max (p,q))";
    assert_eq!(exact(&[q], &[], "@det Q_(m)").0, "(-1)^{m-1}m");
    assert_eq!(exact(&[q], &[], "@det (Q_(n))").0, "(-1)^{n-1}n");
    // 0 から数えた番号
    let z = "Z_(n)= @matrixof(i,0,n-1;j,0,n-1)(max (i,j)+1)";
    assert_eq!(exact(&[z], &[], "@det Z_(n)").0, "(-1)^{n-1}n");
    // 名前を付けない行列
    assert_eq!(exact(&[], &[], "@det @matrixof(i,1,n;j,1,n)(max (i,j))").0, "(-1)^{n-1}n");
}

/// 小さい n の別扱い・文字の重なり・推測を落とさない
#[test]
fn exceptions_are_written() {
    let (latex, notes) = exact(&[&family("S", "(i+j)^(2)")], &[], "@det S_(n)");
    assert_eq!(latex, "0");
    assert!(notes.contains(r"n \ge 4") && notes.contains(r"n = 3 \text{ のとき } -8") && notes.contains(r"n = 2 \text{ のとき } -17"), "{notes}");
    // 重なった根 a = b
    let t = family("T", "@cases(a+b, i=j; a b, j=i+1; 1, i=j+1; 0)");
    let (latex, notes) = exact(&[&t], &[], "@det T_(n)");
    assert!(latex.contains(r"\frac{") && latex.contains("a^{n+1}") && latex.contains("b^{n+1}"), "{latex}");
    assert!(notes.contains(r"のときは $b^{n}(n+1)$") || notes.contains(r"のときは $a^{n}(n+1)$"), "{notes}");
    // 縁の付いた三重対角は規則に無い: 推測と書く
    let g = family("G", "@cases(1, i=1; 1, j=1; 3, i=j; 1, abs(i-j)=1; 0)");
    let got = with(&[&g]).read("@det G_(n)");
    assert!(got.as_ref().is_ok_and(|k| k.contains("推測")) || got.is_err(), "{got:?}");
    // 規則も当て推量も無いもの
    let bad = with(&[&family("B", "gcd(i+1,j)+i!")]).read("@det B_(n)");
    assert!(bad.as_ref().is_err_and(|e| e.contains("見つかりません")), "{bad:?}");
}

/// 等式の真偽。真の行と、数・符号・大きさを変えた偽の行を同じ数だけ
#[test]
fn statements_about_every_size() {
    let defs = [family("K", "max (i,j)"), family("M", "min (i,j)"), family("L", "@cases(1, i>=j; 0)"), family("T", "@cases(2, i=j; -1, abs(i-j)=1; 0)"), family("J", "1"), family("F", "@cases(1, i=j; -1, abs(i-j)=1; 0)"), family("C", "@cases(a, i=j; b)"), family("R", "i+j")];
    let s = with(&defs.iter().map(String::as_str).collect::<Vec<_>>());
    truths(&s, &[
        ("@det K_(n)=(-1)^(n-1)n", true),
        ("@det K_(n)=(-1)^(n)n", false),
        ("@forall(n∈ℕ) @det K_(n)=(-1)^(n+1)n", true),
        ("@forall(n∈ℕ) @det K_(n)=n", false),
        ("@det (2K_(n))=2^(n) @det K_(n)", true),
        ("@det (2K_(n))=2 @det K_(n)", false),
        ("L_(n)L_(n)^(T)=M_(n)", true),
        ("L_(n)^(T)L_(n)=M_(n)", false),
        ("K_(n)+M_(n)=R_(n)", true),
        ("K_(n)-M_(n)=R_(n)", false),
        ("J_(n)^(2)=nJ_(n)", true),
        ("J_(n)^(2)=J_(n)", false),
        ("J_(n)^(3)=n^(2)J_(n)", true),
        ("J_(n)^(3)=n^(3)J_(n)", false),
        ("K_(n)^(T)=K_(n)", true),
        ("K_(n)=K_(n)^(T)", true),
        ("K_(n)=M_(n)", false),
        ("L_(n)^(T)=L_(n)", false),
        ("L_(n)L_(n)^(-1)=I_(n)", true),
        ("L_(n)L_(n)^(T)=I_(n)", false),
        ("@det T_(n)=n+1", true),
        ("@det T_(n)=n+2", false),
        ("@det C_(n)=(a-b)^(n-1)(a+(n-1)b)", true),
        ("@det C_(n)=(a-b)^(n)(a+(n-1)b)", false),
        ("@tr K_(n)=n(n+1)/2", true),
        ("@tr K_(n)=n^(2)", false),
        ("@rank K_(n)=n", true),
        ("@rank J_(n)=n", false),
        ("@rank J_(n)=1", true),
        ("@rank R_(n)=1", false),
        ("@rank R_(n)=2,n>=2", true),
        ("@rank R_(n)=2", false),
        ("@det R_(n)=0,n>=3", true),
        ("@det R_(n)=0,n>=2", false),
        ("@det K_(n+1)=-((n+1)/n) @det K_(n)", true),
        ("@det K_(n+1)=-@det K_(n)", false),
        ("K_(n)M_(n)=M_(n)K_(n)", false),
        ("J_(n)+I_(n)=I_(n)+J_(n)", true),
        ("@det K_(n)≠0", true),
        ("@det R_(n)≠0", false),
        ("@forall(n∈ℤ∩[3,∞)) @det R_(n)=0", true),
        ("@forall(n∈ℤ∩[2,∞)) @det R_(n)=0", false),
        ("@tr (M_(n)^(-1))=2n-1", true),
        ("@tr (M_(n)^(-1))=2n", false),
        ("K_(n)K_(n)^(-1)=I_(n)", true),
        ("@submat(K_(n)^(2),1,1)=n(n+1)(2n+1)/6", true),
        ("@submat(K_(n)^(2),1,1)=n^(2)", false),
    ]);
    // 偽の行は、違う n と値を書く
    let k = s.read("@det K_(n)=n").unwrap();
    assert!(k.contains("n = 2（左 −2、右 2）"), "{k}");
    let k = s.read("L_(n)^(T)L_(n)=M_(n)").unwrap();
    assert!(k.contains("n = 2 の (1, 1) 成分（左 2、右 1）"), "{k}");
    // 端の行の別扱いが重なる n = 1 でも、反例の値は行列からじかに
    let k = s.read("T_(n)^(2)=T_(n)").unwrap();
    assert!(k.contains("n = 1 の (1, 1) 成分（左 4、右 2）"), "{k}");
    // 式が n ≥ 3 からの行列式を、ほかの式に入れても
    truths(&s, &[("2 @det R_(n)=0", false), ("2 @det R_(n)=0,n>=3", true), ("@det R_(n+2)=0", true), ("@det R_(n+1)=0", false)]);
    // 閉じた式の無い積でも、小さい n の反例は言う。合うだけなら、真と言わない
    let p = with(&[&family("P", "[i+j=n+1]"), &defs[0]]);
    truths(&p, &[("P_(n)^(2)=P_(n)", false), ("P_(n)K_(n)=K_(n)", false)]);
    let k = p.read("P_(n)^(2)=I_(n)").unwrap();
    assert!(k.contains("決められません"), "{k}");
    // フィボナッチ数の行列式は漸化式のまま。初めの 8 個が合うだけの式を、真と言わない
    let f = s.read("@det F_(n)=1").unwrap();
    assert!(f.contains("（偽）"), "{f}");
    let (latex, _) = exact(&[&defs[5]], &[], "@det F_(n)");
    assert_eq!(latex, r"D_{n}=D_{n-1}-D_{n-2},\quad D_{0}=1,\ D_{1}=1");
}

/// 逆行列・積・階数の答え
#[test]
fn matrices_for_every_size() {
    let l = family("L", "@cases(1, i>=j; 0)");
    assert_eq!(exact(&[&l], &[], "L_(n)^(-1)").0, r"\left(\begin{cases}1 & i=j\\0 & j=i+1\\-1 & j=i-1\\0 & |i-j|>1\end{cases}\right)_{i,j=1}^{n}");
    let t = family("T", "@cases(2, i=j; -1, abs(i-j)=1; 0)");
    let got = exact(&[&t], &[], "T_(n)^(-1)").0;
    assert!(got.contains("i(n-j+1)}{n+1}"), "{got}");
    let c = family("C", "@cases(2, i=j; 1)");
    assert_eq!(exact(&[&c], &[], "C_(n)^(-1)").0, r"\left(\begin{cases}\frac{n}{n+1} & i=j\\-\frac{1}{n+1} & i\ne j\end{cases}\right)_{i,j=1}^{n}");
    // 端の行だけ違う逆行列・値の後ろにカンマのある場合分け・ギリシャ文字の後ろの文字
    let m = family("M", "min (i,j)");
    let got = exact(&[&m], &[], "M_(n)^(-1)").0;
    assert!(got.contains("1 & i=j=n") && got.contains("2 & i=j") && got.contains("-1 & |i-j|=1"), "{got}");
    let t = family("T", "@cases(2,, i=j; 1,, abs(i-j)=1; 0)");
    assert_eq!(exact(&[&t], &[], "@det T_(n)").0, "n+1");
    let got = exact(&[&family("J", "1")], &[], "@det (J_(n)- {lambda} I_(n))").0;
    assert!(!got.contains(r"\lambdan"), "{got}");
    let r = family("R", "i+j");
    let e = with(&[&r]).read("R_(n)^(-1)").unwrap_err();
    assert!(e.contains("行列式が 0"), "{e}");
    assert_eq!(exact(&[&r], &[], "@rank R_(n)").0, r"\min(n,2)");
    // 式で決めた行列族
    let a = "A_(n)=2I_(n)+3J_(n)";
    let j = family("J", "1");
    assert_eq!(exact(&[&j, a], &[], "@det A_(n)").0, r"2^{n-1}(3n+2)");
    truths(&with(&[&j, a]), &[("A_(n)^(2)=4I_(n)+(9n+12)J_(n)", true), ("A_(n)^(2)=4I_(n)+9J_(n)", false)]);
}

/// 大きさが数（書いた数・スライダー）
#[test]
fn numbers_for_the_size() {
    let k = family("K", "max (i,j)");
    let h = family("H", "1/(i+j-1)");
    assert_eq!(exact(&[&k], &[], "@det K_5").0, "5");
    assert_eq!(exact(&[&k], &[], "@det K_7").0, "7");
    assert_eq!(exact(&[&k], &[], "@det K_12").0, "-12");
    assert_eq!(exact(&[&k], &[], "@det K_200").0, "-200");
    assert_eq!(exact(&[&k], &[("n", 9.0)], "@det K_(n)").0, "9");
    assert_eq!(exact(&[&h], &[], "@det H_3").0, r"\frac{1}{2160}");
    assert_eq!(exact(&[&k], &[], "@tr K_100").0, "5050");
    assert_eq!(exact(&[&family("J", "i+j")], &[], "@rank J_50").0, "2");
    // 2^{60} の行列式も、下の桁まで
    let c = family("C", "@cases(2, i=j; 0)");
    assert_eq!(exact(&[&c], &[], "@det C_60").0, "1152921504606846976");
    let s = with(&[&k, &h]);
    truths(&s, &[("@det K_30=-30", true), ("@det K_30=30", false), ("K_4^(T)=K_4", true), ("K_4^(2)=K_4", false)]);
    // スライダーの n: 値が変わると答えも変わる
    let s = with(&[&k]).slider("n", 4.0);
    truths(&s, &[("@det K_(n)=-4", true), ("@det K_(n)=4", false)]);
    assert!(s.used_sliders("@det K_(n)").unwrap().contains(&"n".to_string()));
    assert!(s.used("@det K_(n)").unwrap().contains(&"K".to_string()));
    // 大きい行列だけの行・大きすぎる計算・大きさの誤り
    assert!(s.read("K_30").unwrap().contains("30×30 の行列"));
    assert!(s.read("K_30^(2)").unwrap_err().contains("大きすぎ"));
    assert!(with(&[&k]).slider("n", 0.0).read("@det K_(n)").unwrap_err().contains("1 以上"));
    // 長方形
    let b = "B_(m,n)= @matrixof(i,1,m;j,1,n)(i+j)";
    assert_eq!(exact(&[b], &[], "@rank B_(2,5)").0, "2");
    assert_eq!(exact(&[b], &[], "B_(2,3)").0, r"\begin{pmatrix}2 & 3 & 4\\3 & 4 & 5\end{pmatrix}");
}

/// 番号は外の文字を捕まえず、外のスライダーに捕まらない
#[test]
fn letters_do_not_leak() {
    let k = family("K", "max (i,j)");
    let s = with(&[&k]).slider("i", 3.0).slider("j", 2.0);
    truths(&s, &[("@det K_(n)=(-1)^(n-1)n", true), ("@det K_(n)=n", false), ("@det K_4=-4", true)]);
    // 文字がスライダーなら、いつも成り立つ式は文字のまま、ほかは今の値で
    let a = family("A", "a^(abs(i-j))");
    let s = with(&[&a]).slider("a", 1.0);
    truths(&s, &[("@det A_(n)=(1-a^(2))^(n-1)", true), ("@det A_(n)=0,n>=2", true), ("@det A_(n)=0", false)]);
    truths(&with(&[&a]).slider("a", 0.5), &[("@det A_(n)=0,n>=2", false), ("@det A_(n)=(3/4)^(n-1)", true), ("@det A_(n)=(1/4)^(n-1)", false)]);
    // K を使わない行は、そのまま
    let s = with(&[&k]);
    for row in ["y=x^(2)", "a_(n)=n^(2)", "@sum(k,1,4) k"] {
        assert_eq!(s.read(row), Sets::new().read(row), "{row}");
    }
    // Σ の番号と、番号ごとの値の数列
    let v = |defs: &[&str], row: &str| {
        let params = Params::new();
        let mut rows = [row.to_string()];
        let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
        graph_core::equation::eval_constant(&rows[0]).unwrap_or_else(|e| panic!("{row}: {e}"))
    };
    assert_eq!(v(&[&k], "@sum(k,1,4) @det K_(k)"), -2.0);
    // 前は 6 次まで
    assert_eq!(v(&[&k, "a_(n)=@det K_(n)"], "a_9"), 9.0);
    let r = family("R", "i+j");
    assert_eq!([1, 2, 3, 10].map(|m| v(&[&r, "a_(n)=@det R_(n)"], &format!("a_({m})"))), [2.0, -1.0, 0.0, 0.0]);
}

/// 番号ごとの行・関数・名前を決める行は、等式の主張と読まない。番号は、同じ名前のスライダーに捕まらない
#[test]
fn lines_that_name_something() {
    let (k, f) = (family("K", "max (i,j)"), family("F", "@cases(1, i=j; 1, j=i+1; -1, i=j+1; 0)"));
    let value = |defs: &[&str], n: f64, row: &str| {
        let params: Params = [("n".to_string(), num_complex::Complex64::new(n, 0.0))].into();
        let mut rows = [row.to_string()];
        let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
        graph_core::equation::eval_constant(&rows[0]).unwrap_or_else(|e| panic!("{row}: {e}"))
    };
    for n in [2.0, 5.0] {
        assert_eq!(value(&[&k, "a_(n)=@det K_(n)"], n, "a_7"), 7.0);
        assert_eq!(value(&[&k, "a_(n)=@det K_(n)"], n, "a_1+a_2+a_3"), 2.0);
        // 閉じた式の無い数列は、今までどおり 6 次まで
        assert_eq!(value(&[&f, "b_(n)=@det F_(n)"], n, "b_5"), 8.0);
    }
    for (defs, row) in [(vec![&k], "a_(n)=@det K_(n)"), (vec![&f], "b_(n)=@det F_(n)")] {
        let s = with(&defs.iter().map(|d| d.as_str()).collect::<Vec<_>>());
        for s in [s.clone(), s.slider("n", 3.0)] {
            // 同じ名前のスライダーがあると読めないのは、ふつうの数列の行も同じ
            let Ok(got) = s.read(row) else {
                assert!(s.read("a_(n)=n^(2)").is_err(), "{row}");
                continue;
            };
            assert!(!got.contains("（偽）") && !got.contains("（真）"), "{row}: {got}");
        }
    }
    let s = with(&[&k]);
    assert!(!s.read("c=@det K_(n)").is_ok_and(|k| k.contains("（偽）")));
}

#[test]
fn the_picture_grows_with_the_size() {
    let k = family("K", "max (i,j)");
    // n が決まっていなければ ▶ で大きくなる
    let s = Sheet::new(&[&k]).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times.len(), 12);
    assert!(f.texts[2].contains("行列式 3") && f.texts[3].contains("行列式 −4"), "{:?}", f.texts);
    let c = s.cells.as_ref().unwrap();
    // 左上（上の行は後ろ）が 1、右下が 12
    assert_eq!((c.raster.data[11 * 12], c.raster.data[11]), (1.0, 12.0));
    s.check().unwrap();
    // スライダーの大きさ
    let s = Sheet::new(&[&k]).param("n", 5.0).scene(0);
    assert_eq!(s.cells.as_ref().unwrap().raster.w, 5);
    assert!(s.frames.is_none());
    // 押したマス: 2 行 4 列（1 マスの幅は 2）
    let s = Sheet::new(&[&k]).param("n", 5.0).set("famcol", 7.0).set("famrow", 7.0);
    let notes = s.scene(0).notes.join("／");
    assert!(notes.contains("2 行 4 列は 4"), "{notes}");
    // 1 次従属な行: 1·行1 − 2·行2 + 1·行3 = 0
    let s = Sheet::new(&[&family("R", "i+j")]).param("n", 5.0).scene(0);
    let marks: Vec<&str> = s.labels.iter().filter(|l| l.role == Role::Result).map(|l| l.text.as_str()).collect();
    assert_eq!(marks, ["×1", "×−2", "×1"]);
    // 行列式が 0 でなければ、囲まない。説明の行の数は、大きさを変えても同じ
    let count = |n: f64| Sheet::new(&[&family("R", "i+j")]).param("n", n).scene(0).notes.len();
    assert!((1..=45).all(|n| count(n as f64) == count(5.0)));
    assert!(Sheet::new(&[&k]).param("n", 5.0).scene(0).labels.is_empty());
    // 文字のある成分は、スライダーがあれば色を描く
    let a = family("A", "a^(abs(i-j))");
    assert!(Sheet::new(&[&a]).scene(0).cells.is_none());
    assert!(Sheet::new(&[&a]).param("a", 0.5).scene(0).cells.is_some());
    // 見えている大きさが 200 でも描ける
    assert_eq!(Sheet::new(&[&k, "K_200"]).scene(1).cells.unwrap().raster.w, 200);
}
