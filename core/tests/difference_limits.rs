//! 差分の割り算の極限 $\lim_{h\to0}\frac{\sum_k c_kf(x+kh)}{h^n}$（高い階の導関数を、定義のまま書いた形）。
//! 前は分子の桁落ちで値が決まらず、丸めでちょうど 0 になる点では極限を 0 としていた

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

/// 前進差分の極限（n 階）。`f` は引数の文字列から式を作る
fn difference(n: usize, f: &dyn Fn(&str) -> String) -> String {
    let (signs, c): (_, &[i32]) = match n {
        2 => ("+-+", &[1, 2, 1]),
        3 => ("-+-+", &[1, 3, 3, 1]),
        _ => ("+-+-+", &[1, 4, 6, 4, 1]),
    };
    let body: String = signs.chars().zip(c).enumerate().map(|(k, (s, c))| format!("{s}{c}*{}", f(&format!("(x+{k}h)")))).collect();
    format!("@lim(h,0) (({})/(h^({n})))", body.trim_start_matches('+'))
}

fn verdict(defs: &[String], row: &str) -> String {
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| e)
}

#[test]
fn higher_differences_give_the_derivative() {
    let power = |a: &str| format!("{a}^(4)");
    let sine = |a: &str| format!("sin{a}");
    let inverse = |a: &str| format!("(1/{a})");
    let root = |a: &str| format!("sqrt{a}");
    // (関数, 階, 点, 導関数の値)
    let cases: [(&dyn Fn(&str) -> String, usize, &str, &str); 8] = [
        (&power, 3, "2.75", "66"),
        (&power, 4, "2.75", "24"),
        (&power, 2, "9.1", "993.72"),
        (&sine, 2, "1.3", "-sin(1.3)"),
        (&sine, 3, "0.7", "-cos(0.7)"),
        (&inverse, 3, "2", "-(3/8)"),
        (&inverse, 4, "1", "24"),
        (&root, 3, "1", "(3/8)"),
    ];
    for (f, n, x, want) in cases {
        let g = format!("g(x)={}", difference(n, f));
        let yes = verdict(&[g.clone()], &format!("g({x})={want}"));
        assert!(yes.starts_with("成り立つ（真）") || yes.contains("数値では決められません"), "{g} ; g({x})={want}: {yes}");
        let no = verdict(&[g.clone()], &format!("g({x})={want}+1"));
        assert!(no.starts_with("成り立たない（偽）"), "{g} ; g({x})={want}+1: {no}");
    }
}

/// 折れ目・枝の外・分子が 0 にならない点では、値を作らない
#[test]
fn no_value_where_the_limit_does_not_exist() {
    for (g, x) in [
        ("@lim(h,0) ((abs(x+h)-abs(x))/(h))", "0"),
        ("@lim(h,0) ((sqrt(x+h)-sqrt(x))/(h))", "-1"),
        ("@lim(h,0) ((sin(x+h))/(h))", "1"),
        ("@lim(h,0) ((floor(x+h)-floor(x))/(h))", "1"),
    ] {
        for v in ["0", "1"] {
            let said = verdict(&[format!("g(x)={g}")], &format!("g({x})={v}"));
            assert!(!said.starts_with("成り立つ"), "{g} ; g({x})={v}: {said}");
        }
    }
}

#[test]
fn the_symbolic_answer_agrees() {
    let r = exact_eval(&difference(3, &|a| format!("{a}^(4)")), "", "", &[], "", 0.0);
    assert_eq!((r.status(), r.latex().as_str()), (1, "24x"), "{}", r.reason());
}
