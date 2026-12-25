//! 整数の文字の入った最大公約数・最小公倍数の等式と、∀n の文（文書 36 の RG9）。答えは手計算か、広い範囲を 1 つずつ数えたもの。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn truths(rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = Sets::new().read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[test]
fn statements_about_every_integer() {
    truths(&[
        ("@forall(n∈ℤ) gcd (n,n+1)=1", true),
        ("@forall(n∈ℤ) gcd (n,n+2)=1", false),
        ("@forall(n∈ℕ) gcd (2n+1,n)=1", true),
        ("@forall(n∈ℕ) gcd (2n+1,3n)=1", false),
        ("@forall(k∈ℤ) gcd (3k+1,2k+1)=1", true),
        ("@forall(k∈ℤ) gcd (3k+1,2k+3)=1", false),
        ("@forall(n∈ℤ) gcd (n^(2)+1,n)=1", true),
        ("@forall(n∈ℤ) gcd (n^(2)+3,n)=1", false),
        ("@forall(n∈ℤ) gcd (n,12)∣12", true),
        ("@forall(n∈ℤ) gcd (n,12)∣6", false),
        ("@forall(n∈ℕ) gcd (n,12)= gcd (n+12,12)", true),
        ("@forall(n∈ℕ) gcd (n,12)= gcd (n+6,12)", false),
        ("@forall(n∈ℕ) gcd (n,12)<=n", true),
        ("@forall(n∈ℕ) gcd (n,12)=n", false),
        ("@forall(m∈ℕ) @forall(n∈ℕ) gcd (m,n) lcm (m,n)=mn", true),
        ("@forall(m∈ℕ) @forall(n∈ℕ) gcd (m,n) lcm (m,n)=m+n", false),
        ("@forall(a∈ℤ) @forall(b∈ℤ) gcd (a,b)= gcd (a+b,b)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) gcd (a,b)= gcd (a+b,2b)", false),
        ("@forall(a∈ℕ) @forall(b∈ℕ) gcd (a,b)= gcd (b,a)", true),
        ("@exists(n∈ℕ) gcd (n,12)=5", false),
        ("@exists(n∈ℕ) gcd (n,12)=6", true),
        ("@exists(n∈ℤ) gcd (n^(2)+1,7)=7", false),
        ("@exists(n∈ℤ) gcd (n^(2)+1,5)=5", true),
    ]);
}

/// 数える範囲を広げて、答えた整数と 1 つずつ比べる
#[test]
fn solutions_match_counting() {
    fn gcd(a: i64, b: i64) -> i64 {
        if b == 0 { a.abs() } else { gcd(b, a % b) }
    }
    type Test = fn(i64) -> bool;
    let rows: [(&str, Test); 9] = [
        ("gcd (n,12)=n", |n| gcd(n, 12) == n),
        ("gcd (n,18)=n", |n| gcd(n, 18) == n),
        ("gcd (n,12)=4", |n| gcd(n, 12) == 4),
        ("gcd (m,30)=m^(2)", |n| gcd(n, 30) == n * n),
        ("gcd (2k+1,15)=5", |n| gcd(2 * n + 1, 15) == 5),
        ("gcd (n,12)=5", |n| gcd(n, 12) == 5),
        ("gcd (n,n+6)=6", |n| gcd(n, 6) == 6),
        ("lcm (n,12)=12", |n| n != 0 && 12 % n == 0),
        ("n= gcd (12,8)+ gcd (n,3)", |n| n == 4 + gcd(n, 3)),
    ];
    for (row, test) in rows {
        let got = Sets::new().read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let named = |v: i64| -> bool {
            let body = got.split_once(": ").map_or("", |t| t.1);
            let head = body.split(['（', 'の']).next().unwrap_or("").replace('−', "-");
            match head.split_once(" で割った余りが ") {
                Some((m, list)) => list.split(", ").any(|r| v.rem_euclid(m.parse().unwrap()) == r.trim().parse::<i64>().unwrap()),
                None => head.split(", ").any(|r| r.trim().parse() == Ok(v)),
            }
        };
        for v in -200..=200 {
            assert_eq!(named(v), test(v), "{row}: {got}（n = {v}）");
        }
    }
    let got = Sets::new().read("gcd (n,12)=n").unwrap();
    assert!(got.contains("1, 2, 3, 4, 6, 12") && got.contains("6 個で全部"), "{got}");
    assert!(Sets::new().read("gcd (n,12)=5").unwrap().contains("ありません"));
    // スライダーなら、その値
    assert!(!Sets::new().slider("n", 4.0).read("gcd (n,12)=n").unwrap_or_default().contains("成り立つ整数"));
}

/// 数列・関数の定義は、解く等式ではない
#[test]
fn definitions_are_not_equations() {
    for row in ["a_(n)= gcd (n,12)", "f(n)= gcd (n,12)", "b_(k)= lcm (k,6)"] {
        let got = Sets::new().def(row).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains("定義") && !got.contains("成り立つ整数"), "{row}: {got}");
    }
    // gcd(8, 12) = 4
    let mut own = ["a_(8)".to_string()];
    let none = graph_core::eval::Params::new();
    let _d = graph_core::generic::install("a_(n)= gcd (n,12)", &mut own, &none).unwrap();
    assert_eq!(graph_core::equation::eval_constant_with(&own[0], &none).unwrap().0, 4.0);
}
