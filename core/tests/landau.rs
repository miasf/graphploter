//! 漸近の記法 O・o・Θ・≪・∼（文書 36 の RG3）。答えは手計算（比の極限・振動する因子の幅）。
//! 式は計算エンジンの文（`latexToText` の出力）: 向き (x → a) は、行の頭の `@toward(x,a)`

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Role, Write};
use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
        assert!(!got.contains("#landau") && !got.contains("の定義"), "{row}: {got}");
    }
}

#[test]
fn ratios_with_limits() {
    truths(&Sets::new(), &[
        ("@toward(x,0)sin x=O(x)", true),
        ("@toward(x,0)sin x=O(x^(2))", false),
        ("@toward(x,0)sin x=x+o(x^(2))", true),
        ("@toward(x,0)sin x=x+o(x^(3))", false),
        ("@toward(x,0)sin x=x+O(x^(3))", true),
        ("@toward(x,0)sin x=x-((x^(3))/(6))+O(x^(5))", true),
        ("@toward(x,0)sin x=x+((x^(3))/(6))+O(x^(5))", false),
        ("@toward(x,∞)ln x=o(x^(0.1))", true),
        ("@toward(x,∞)x^(0.1)=o( ln x)", false),
        ("@toward(x,-∞)e^(x)=o(((1)/(x^(5))))", true),
        ("@toward(x,-∞)((1)/(x^(5)))=o(e^(x))", false),
        ("@toward(x,1)ln x={Theta} (x-1)", true),
        ("@toward(x,1)ln x={Theta} ((x-1)^(2))", false),
        // 前の因子は中に入れる: x·O(x) = O(x²)
        ("@toward(x,0)e^(x)=1+x+x O(x)", true),
        ("@toward(x,0)e^(x)=1+x+x^(2) O(x)", false),
        ("@toward(x,0)e^(x)-1=2 {Theta} (x)", true),
        // 片側
        ("@toward(x,0,1)sqrt(x)=O(x)", false),
        ("@toward(x,0,1)x=O(sqrt(x))", true),
        ("@toward(x,0)abs(x)=O(x)", true),
        ("@toward(x,0)abs(x)=o(x)", false),
    ]);
}

/// 極限の無い比: 有界か・0 に戻るか・いくらでも大きくなるか
#[test]
fn oscillating_ratios() {
    truths(&Sets::new(), &[
        ("@toward(x,∞)x sin x=O(x)", true),
        ("@toward(x,∞)x^(2) sin x=O(x)", false),
        ("@toward(x,∞)x sin x=o(x)", false),
        ("@toward(x,∞)x sin x=o(x^(2))", true),
        ("@toward(x,∞)x sin x={Theta} (x)", false),
        ("@toward(x,∞)x(2+ sin x)={Theta} (x)", true),
        ("@toward(x,∞)x(2+ sin x)=o(x)", false),
        ("@toward(x,∞)2x+ cos x={Theta} (x)", true),
        ("@toward(x,∞)x(0.3-0.1 sin x-0.1 cos x)={Theta} (x)", true),
        ("@toward(x,0)x sin ((1)/(x))=o(1)", true),
        ("@toward(x,0)sin ((1)/(x))=O(1)", true),
        ("@toward(x,0)sin ((1)/(x))=o(1)", false),
        ("@toward(x,0)((1)/(x)) sin ((1)/(x))=O(1)", false),
    ]);
}

/// 囲んだ端がちょうど 0 になる比（0 に戻るかは、囲むだけでは分からない）を、丸めの差で Θ と言わない
#[test]
fn rounding_does_not_decide() {
    for row in ["@toward(x,∞)x(0.3-0.1 sin x-0.2 sin x)={Theta} (x)", "@toward(x,∞)x(1- sin x)={Theta} (x)", "@toward(x,∞)x(0.3-0.1 sin x-0.2 sin (2x))={Theta} (x)"] {
        let got = Sets::new().read(row).unwrap();
        assert!(!got.contains("（真）"), "{row}: {got}");
    }
    let got = Sets::new().read("@toward(x,∞)x(2+ sin x)={Theta} (x)").unwrap();
    assert!(got.contains("1 以上 3 以下"), "{got}");
}

/// 番号の列: 向きを書かなければ n → ∞。標本では決めず、sin n の列は言い切らない
#[test]
fn sequences() {
    let s = Sets::new();
    truths(&s, &[
        ("n!∼ sqrt(2 pi n)(((n)/(e)))^(n)", true),
        ("n!∼ sqrt(pi n)(((n)/(e)))^(n)", false),
        ("@asymp(n,∞,(n!),(sqrt(2 pi n)(((n)/(e)))^(n)))", true),
        ("@asymp(n,∞,(n!),((((n)/(e)))^(n)))", false),
        ("n!=O(n^(n))", true),
        ("n^(n)=O(n!)", false),
        ("2^(n)=O(n^(3))", false),
        ("n^(3)=o(2^(n))", true),
        ("sqrt(n+1)- sqrt(n)= {Theta} (((1)/(sqrt(n))))", true),
        ("sqrt(n+1)- sqrt(n)= {Theta} (((1)/(n)))", false),
        ("@ll((n),(n^(2)))", true),
        ("@ll((n^(2)),(n))", false),
        ("@toward(x,∞)@ll(( ln x),(x))", true),
        ("@toward(x,0,1)@ll(( ln x),(x))", false),
    ]);
    assert!(s.read("n!=O(n^(n))").unwrap().contains("n → ∞ と読みました"));
    assert!(s.read("@ll((n),(n^(2)))").unwrap().contains("O と同じ意味"));
    // 角が n そのものなら広がり、nπ ならいつも 0（文書 36 の RG9）。n² の角は言い切らない
    truths(&s, &[("n sin n=O(1)", false), ("sin (n pi )=o(1)", true)]);
    let got = s.read("n sin (n^(2))=O(1)").unwrap();
    assert!(got.contains("決められません"), "{got}");
}

/// 定義の文 ∃C>0 ∃δ>0 ∀x と同じ答え
#[test]
fn same_as_the_definition() {
    let s = Sets::new();
    let both = [("sin x", "x", true), ("sin x", "x^(2)", false), ("x^(3)", "x^(2)", true), ("x", "x^(2)", false)];
    for (f, g, v) in both {
        truths(&s, &[(&format!("@toward(x,0){f}=O({g})"), v)]);
        let long = format!("@exists(C∈(0,∞)) @exists({{delta}}∈(0,∞)) @forall(x) 0< abs(x)< {{delta}} ⇒ abs({f})<=C abs({g})");
        let got = s.read(&long).unwrap();
        // 長い文は、決められないことがある。逆の答えは出さない
        assert!(!got.contains(if v { "（偽）" } else { "（真）" }), "{long}: {got}");
    }
}

/// f(x) = Θ(x²) は f の定義でない: 決めてあれば主張、無ければ案内
#[test]
fn not_a_definition() {
    let s = Sets::new().def("f(x)=3x^(2)+x").def("f(x)= {Theta} (x^(2))");
    // f の定義は、もとの行のまま
    truths(&s, &[("f(1)=4", true), ("@toward(x,∞)f(x)={Theta} (x^(2))", true), ("@toward(x,∞)f(x)={Theta} (x)", false), ("@toward(x,0)f(x)={Theta} (x)", true)]);
    let e = Sets::new().read("f(x)= {Theta} (x^(2))").unwrap_err();
    assert!(e.contains("f が決まっていません"), "{e}");
    let e = Sets::new().def("f(x)= {Theta} (x^(2))").read("f(1)").unwrap_err();
    assert!(e.contains("'f'"), "{e}");
    // 向きの案内
    let e = s.read("f(x)= {Theta} (x^(2))").unwrap_err();
    assert!(e.contains("(x → 0)"), "{e}");
    let e = Sets::new().read("x^(2)=O(x)").unwrap_err();
    assert!(e.contains("(x → ∞)"), "{e}");
}

/// O・o・Θ を自分で決めていれば、そちら
#[test]
fn own_letters() {
    let s = Sets::new().def("O(x)=x^(2)");
    assert!(!s.read("y=O(x)").unwrap().contains("真"));
    assert!(!Sets::new().slider("O", 2.0).read("y=O(x)").unwrap().contains("真"));
    let got = Sets::new().def("f(x)= {Theta} (x^(2))").slider("Theta", 2.0).read("f(3)=18").unwrap();
    assert!(got.contains("（真）"), "{got}");
    let e = s.read("@toward(x,0)sin x=O(x)").unwrap_err();
    assert!(e.contains("O はほかの行"), "{e}");
}

fn scene(settings: &str, row: &str) -> graph_core::scene::Scene {
    let look = graph_core::views::look(row, &Default::default(), &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, settings).unwrap();
    let Plot::Scene(s) = look.plot else { panic!("{row}: {}", look.kind) };
    s.check().unwrap();
    *s
}

/// 図: 帯 C|g| と、つかめる C。C を小さくすると、f が帯の外へ出る
#[test]
fn band() {
    let row = "@toward(x,0)sin x=O(x)";
    let s = scene("", row);
    let [handle] = s.handles.as_slice() else { panic!("つまみ {}", s.handles.len()) };
    // 既定の C = 1.2（比の極限 1 より少し大きい）: つまみは直線 y = 1.2x の上、右へ 3 割の所（x = 1.5）
    let Write::Slide { key, value, slope, .. } = &handle.write[1] else { panic!("{:?}", handle.write) };
    assert_eq!((key.as_str(), *value), ("landauC", 1.2));
    assert!((handle.at[1] - 1.2 * handle.at[0]).abs() < 1e-9 && (handle.at[0] - 1.5).abs() < 0.02, "{:?}", handle.at);
    // 上へ 1 動かすと C は 1/|g| だけ増える
    assert!((slope[1] - 1.0 / handle.at[0]).abs() < 1e-9);
    let outside = |s: &graph_core::scene::Scene| s.lines.iter().filter(|l| l.role == Role::Warn).flat_map(|l| &l.points).filter(|v| v.is_finite()).count();
    // |sin x| ≤ 1.2|x| はどこでも成り立つ。C = 0.5 では 0 のそばで外に出る
    assert_eq!(outside(&s), 0);
    assert!(outside(&scene("landauC=0.5", row)) > 0);
    // C を変えても、つまみは横へ動かない
    assert_eq!(scene("landauC=0.5", row).handles[0].at[0], s.handles[0].at[0]);
    assert_eq!(scene("landauC=2.5", row).handles[0].at[0], s.handles[0].at[0]);
    // h のある主張は、帯が h のまわり
    let s = scene("landauC=1", "@toward(x,0)sin x=x+O(x^(3))");
    let top: Vec<[f64; 2]> = s.lines[0].points.chunks(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect();
    assert!(top.iter().all(|p| (p[1] - (p[0] + p[0].abs().powi(3))).abs() < 1e-9), "{:?}", &top[..3]);
    // 番号の列は点
    let s = scene("", "n=O(n^(2))");
    assert_eq!(s.points.iter().map(|l| l.points.len() / 3).sum::<usize>(), 5);
}
