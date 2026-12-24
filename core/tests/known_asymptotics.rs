//! 数論の和・関数の入る漸近の主張（文書 36 の RG9）: 証明された定理の主な項と誤差から。答えは教科書の定理と手計算。
//! 式は計算エンジンの文（`latexToText` の出力）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn read(s: &Sets, row: &str) -> String {
    s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = read(s, row);
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn open(rows: &[&str]) {
    for row in rows {
        let got = read(&Sets::new(), row);
        assert!(got.contains("決められません") && !got.contains("（真）") && !got.contains("（偽）"), "{row}: {got}");
    }
}

/// 素数の個数。x → ∞ の主張の中の π(x) は素数の個数、ほかは π·x（文書 21 の D23）
#[test]
fn prime_counting() {
    let s = Sets::new();
    truths(&s, &[
        ("pi (x)∼((x)/(ln x))", true),
        ("@asymp(x,∞,(pi (x)),(((x)/(ln x))))", true),
        ("@asymp(t,∞,(pi (t)),(((t)/(ln t))))", true),
        ("@asymp(x,∞,(((x)/(ln x))),(pi (x)))", true),
        ("@asymp(x,∞,(pi (x)),(((x)/(2 ln x))))", false),
        ("@asymp(x,∞,(pi (x)),(((x)/(ln x))+1))", true),
        ("@asymp(x,∞,(pi (x)),(sqrt(x)))", false),
        ("@asymp(x,∞,(primepi (x^(2))),(((x^(2))/(2 ln x))))", true),
        ("@asymp(x,∞,(primepi (x^(2))),(((x^(2))/(ln x))))", false),
        ("@asymp(x,∞,(primepi (2x)),(2 primepi (x)))", true),
        ("@asymp(x,∞,(primepi (2x)),(primepi (x)))", false),
        ("@asymp(x,∞,(ln primepi (x)),(ln x))", true),
        ("@asymp(x,∞,(pi (x)),(@int(t,2,x)(((1)/(ln t)))))", true),
        ("@toward(x,∞)pi (x)=O(x)", true),
        ("@toward(x,∞)pi (x)=o(x)", true),
        ("@toward(x,∞)pi (x)=O( sqrt(x))", false),
        ("@toward(x,∞)pi (x)={Theta} (((x)/(ln x)))", true),
        ("@toward(x,∞)pi (x)={Theta} (x)", false),
        ("@toward(x,∞)primepi (x)=((x)/(ln x))+O(((x)/(( ln x)^(2))))", true),
        ("@toward(x,∞)primepi (x)=((x)/(ln x))+o(((x)/(( ln x)^(2))))", false),
        ("@toward(x,∞)primepi (x)=((x)/(ln x))+((x)/(( ln x)^(2)))+o(((x)/(( ln x)^(2))))", true),
        // 0 のそばの話・x そのものでない引数は、今までどおり π·x
        ("@toward(x,0)pi (x)=O(x)", true),
        ("@toward(x,0)pi (x)=o(x)", false),
    ]);
    let got = read(&s, "@asymp(x,∞,(pi (x)),(((x)/(ln x))))");
    assert!(got.contains("素数定理"), "{got}");
    // 誤差の大きさが定理の誤差より小さい主張（リーマン予想と同じ強さ）は、決めない
    open(&["@toward(x,∞)pi (x)=li (x)+O( sqrt(x) ln x)", "@toward(x,∞)@sumset(n; n<=x) mu (n)=O( sqrt(x))", "@toward(x,∞)@sumset(n; n<=x) phi (n)=((3)/(pi ^(2)))x^(2)+O(x)"]);
}

/// 階段の和。係数・項を 1 つ変えた偽の行と対
#[test]
fn sums() {
    truths(&Sets::new(), &[
        ("@asymp(x,∞,(@sumset(p; p<=x) ln p),(x))", true),
        ("@asymp(x,∞,(@sumset(p; p<=x) ln p),(2x))", false),
        ("@asymp(x,∞,(@sumset(p; p<=x) 3 ln p),(3x))", true),
        ("@asymp(x,∞,(@sumset(p; p<=x) p),(((x^(2))/(2 ln x))))", true),
        ("@asymp(x,∞,(@sumset(p; p<=x) p),(((x^(2))/(ln x))))", false),
        ("@asymp(x,∞,(@sumset(p; p<=x) ((1)/(p))),(ln ln x))", true),
        ("@asymp(x,∞,(@sumset(p; p<=x) ((1)/(p))),(ln x))", false),
        ("@toward(x,∞)@sumset(p; p<=x) ((1)/(p))=ln ln x+O(1)", true),
        ("@asymp(x,∞,(@sumset(n; n<=x) ((1)/(n))),(ln x))", true),
        ("@toward(x,∞)@sumset(n; n<=x) ((1)/(n))=ln x+O(1)", true),
        ("@toward(x,∞)@sumset(n; n<=x) ((1)/(n))=ln x+o(1)", false),
        ("@asymp(x,∞,(@sumset(n; n<=x) phi (n)),(((3)/(pi ^(2)))x^(2)))", true),
        ("@asymp(x,∞,(@sumset(n; n<=x) phi (n)),(((6)/(pi ^(2)))x^(2)))", false),
        ("@toward(x,∞)@sumset(n; n<=x) phi (n)=((3)/(pi ^(2)))x^(2)+O(x ln x)", true),
        ("@asymp(x,∞,(@sumset(n; n<=x) sigma (n)),(((pi ^(2))/(12))x^(2)))", true),
        ("@asymp(x,∞,(@sumset(n; n<=x) sigma (n)),(((pi ^(2))/(6))x^(2)))", false),
        ("@asymp(x,∞,(@sumset(n; n<=x) d(n)),(x ln x))", true),
        ("@asymp(x,∞,(@sumset(n; n<=x) d(n)),(2x ln x))", false),
        ("@toward(x,∞)@sumset(n; n<=x) mu (n)=o(x)", true),
        // 番号の和・向きを書かない ∼
        ("@sum(k,1,n) ((1)/(k))∼ ln n", true),
        ("@sum(k,1,n) ((1)/(k))∼ 2 ln n", false),
        ("@sum(k,1,n) k∼((n^(2))/(2))", true),
        ("@sum(k,1,n) k∼n^(2)", false),
        ("@sum(k,1,n) phi (k)∼((3n^(2))/(pi ^(2)))", true),
        ("@sum(k,1,n) phi (k)∼((n^(2))/(pi ^(2)))", false),
    ]);
    // 自分で決めた関数の中の和
    truths(&Sets::new().def("f(x)= @sumset(p; p<=x) ln p"), &[
        ("@asymp(x,∞,(f(x)),(x))", true),
        ("@asymp(x,∞,(f(x)),(x ln x))", false),
        ("@toward(x,∞)f(x)=pi (x) ln x+o(x)", true),
        ("@toward(x,∞)f(x)=pi (x)+o(x)", false),
    ]);
}

/// 番号ごとに揺れる関数の大きさ
#[test]
fn wild_functions() {
    truths(&Sets::new(), &[
        ("phi (n)=O(n)", true),
        ("phi (n)=o(n)", false),
        ("phi (n)=o(n^(2))", true),
        ("phi (n)=O( sqrt(n))", false),
        ("d(n)=O( sqrt(n))", true),
        ("d(n)=O(1)", false),
        ("sigma (n)=o(n^(2))", true),
        ("sigma (n)=O(n)", false),
        ("mu (n)=o(n)", true),
        ("mu (n)=o(1)", false),
        ("phi (n)∼n", false),
        ("phi (n)={Theta} (((n)/(ln n)))", false),
        // 角が番号で広がる sin と、いつも 0 の sin
        ("n sin n=O(1)", false),
        ("n sin n=O(n)", true),
        ("sin n=o(1)", false),
        ("sin (n pi )=o(1)", true),
        ("n sin (2 pi n)=O(1)", true),
        ("n cos (2 pi n)=O(1)", false),
    ]);
    open(&["n sin (n^(2))=O(1)"]);
}

/// 極限の値も、定理の主な項から
#[test]
fn limits() {
    truths(&Sets::new(), &[
        ("@lim(x,∞) ((primepi (x) ln x)/(x))=1", true),
        ("@lim(x,∞) ((primepi (x) ln x)/(x))=2", false),
        ("@lim(x,∞) ((1)/(x)) @sumset(p; p<=x) ln p=1", true),
        ("@lim(x,∞) ((1)/(x^(2))) @sumset(n; n<=x) phi (n)=((3)/(pi ^(2)))", true),
        ("@lim(x,∞) ((1)/(x^(2))) @sumset(n; n<=x) phi (n)=((1)/(3))", false),
    ]);
}
