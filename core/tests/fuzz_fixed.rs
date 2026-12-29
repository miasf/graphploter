//! でたらめな行で壊す検査（`core/scripts/fuzz/README.md`）で見つけた、止まる・落ちる・終わらない行の最小の再現。
//! 答えの中身でなく、落ちずに答えか誤りを返すことと、同じ土台を通る正しい行の答えが変わらないことを見る。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;

/// 画面と同じ順に、定義を開いて行を読む。種類の文か、誤りの文
fn row(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.pop().unwrap().to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let look = graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "")?;
    let count = if let Plot::Scene(s) = &look.plot { s.notes.join(" / ") } else { String::new() };
    Ok(format!("{} {count}", look.kind))
}

/// 大きなスタックの糸で流す（テストの糸は 2 MB。画面の WASM は 4 MB）
fn roomy<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(4 << 20).spawn(f).unwrap().join().unwrap()
}

/// 括弧の閉じ間違い・書き落とし・途中で切れた行。前は、文字列を切り出す所や点の座標を作る所で落ちた
#[test]
fn torn_rows_are_refused_without_a_crash() {
    for line in [
        "@forall⦃x∣(x,y)∈D⦄ @norm(Jv)=@norm(v)",
        "@exists⦃e,(1 2)⦄ x^2=1/9",
        "@forall(i∈⦃1,2,3⦄) @exists)j∈⦃1,2,3⦄) i≠j",
        "@lim(x,0⦄ x^(2)",
        "b∈",
        "⦃((a)/(b))∣a∈ℕ, bmℤ, b≠0⦄=ℚ∖⦃0⦄",
        "y=@infof(⦃n∣(n∈ℤ)∧⦃(1+i)t∣0<=t<=1⦄⦄)",
    ] {
        let got = row(line);
        assert!(!got.as_ref().is_ok_and(|k| k.starts_with("成り立つ")), "{line}: {got:?}");
    }
}

/// 上の行の、書き落としの無い形は今までどおり
#[test]
fn whole_rows_still_answer_right() {
    for (line, want) in [
        ("@forall(i∈⦃1,2,3⦄) @exists(j∈⦃1,2,3⦄) i≠j", "成り立つ（真）"),
        ("@forall(i∈⦃1,2,3⦄) @exists(j∈⦃1,2,3⦄) i<j", "成り立たない（偽）"),
        ("@exists(x∈ℝ) x^2=1/9", "成り立つ（真）"),
        ("@exists(x∈ℤ) x^2=1/9", "成り立たない（偽）"),
    ] {
        let got = row(line).unwrap();
        assert!(got.contains(want), "{line}: {got}");
    }
}

/// 指数の分母がとても大きいべき（スライダーを 10^16・10^{-9} にした行）。前は 2^(10^16) を作ろうとしてメモリがあふれた
#[test]
fn roots_of_a_huge_degree_stay_as_powers() {
    let exact = |s: &str| graph_core::exact::evaluate(s, &Params::new());
    for s in ["2^(-1/10000000000000000)", "10000000000000001^(-1/10000000000000000)", "3^(-1/1000000000)", "(2/3)^(1/1000000000)"] {
        let r = exact(s);
        assert!(r.work < 100_000_000, "{s}: {}", r.work);
        let v = graph_core::equation::eval_constant(s).unwrap();
        assert!((v - 1.0).abs() < 1e-8, "{s}: {v}");
    }
    // ふつうの根は、分母を払った形のまま
    let Outcome::Found(_) = exact("2^(-1/2)").outcome else { panic!() };
    assert_eq!(exact("2^(-1/2)").latex, "\\frac{\\sqrt{2}}{2}");
}

/// ⇔ をたくさんつなぐと、「かつ」「または」に開いた形が 2 の何乗にもなる。作る前に数えて断る
#[test]
fn long_chains_of_iff_are_refused_before_memory_runs_out() {
    let chain = |n: usize| vec!["y<x"; n].join("⇔");
    let e = row(&chain(40)).unwrap_err();
    assert!(e.contains("条件が複雑すぎます"), "{e}");
    // A⇔A はいつも真、A⇔A⇔A は A
    assert!(row(&chain(2)).unwrap().contains("成り立つ（真）"));
    assert!(!row(&chain(3)).unwrap().contains("成り立つ（真）"));
}

/// 括弧と項の深さ。前は 120 個の和・200 段の括弧でスタックがあふれた。入る深さは読み、入らない深さは理由を書いて断る
#[test]
fn deep_rows_are_read_or_refused_but_never_overflow() {
    let nested = |open: &str, n: usize| format!("{}x{}", open.repeat(n), ")".repeat(n));
    let got = roomy(move || {
        let ok = [vec!["1"; 300].join("+"), format!("y={}", vec!["x"; 300].join("+")), format!("y={}", nested("sin(", 100)), nested("(", 200), vec!["x>0"; 200].join("∧"), "[0,1]∪".repeat(80) + "[0,1]"];
        let deep = [vec!["1"; 20000].join("+"), nested("(", 5000), format!("y={}", nested("sin(", 5000)), format!("x{}", "^2".repeat(5000)), "a".repeat(5000), format!("{}(x>0)", "¬".repeat(5000)), "⦃".repeat(5000)];
        (ok.map(|s| row(&s).err()), deep.map(|s| row(&s).err().unwrap_or_default()))
    });
    assert_eq!(got.0, [const { None }; 6]);
    assert!(got.1.iter().all(|e| e.contains("深すぎます")), "{:?}", got.1);
    let sum = roomy(|| graph_core::equation::eval_constant(&vec!["1"; 300].join("+")));
    assert_eq!(sum, Ok(300.0));
    // 並べた一覧は、長くても深くない
    let list = format!("⦃{}⦄", (0..3000).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    assert!(!roomy(move || row(&list)).is_err_and(|e| e.contains("深すぎます")));
}

/// 深すぎる行が一覧にあっても、ほかの行は計算できる
#[test]
fn a_row_too_deep_does_not_stop_the_others() {
    let deep = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
    assert!(roomy(move || row(&format!("{deep} ; a=2 ; y=a x"))).is_ok());
}

/// 積分の端に書いたリスト。開いた点ごとに別のリストと数えて、組み合わせが 2^100 個になり終わらなかった
#[test]
fn a_list_at_the_end_of_an_integral_is_one_list() {
    for (line, count) in [("@int(x,0,[1,2])(x)", 2), ("@int(x,0,[1,2,3])(x^2+x)", 3), ("@int(x,0,[1,2])(sqrt(17))", 2)] {
        let got = row(line);
        eprintln!("{line}: {got:?} {count}");
        assert!(got.is_ok(), "{line}: {got:?}");
    }
    // 書いた 2 つのリストは、今までどおり組み合わせの全部
    assert!(row("y=[1,2]x+[1,2]").unwrap().contains("× 4"));
}

/// 階数のとても大きい導関数。前は、式がメモリを使い切るまで微分し続けた
#[test]
fn derivatives_of_a_huge_order_stop_with_a_reason() {
    let f = "f(x)=((2)/(1+x^(2)))+((x)/(4))";
    let e = row(&format!("{f} ; y=f{}(x)", "'".repeat(200))).unwrap_err();
    assert!(e.contains("大きくなりすぎます"), "{e}");
    assert!(row(&format!("{f} ; y=f''(x)")).is_ok());
}
