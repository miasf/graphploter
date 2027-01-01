//! 桁の大きい数・範囲の入った行（$\sum_{d\mid2^{31}}d$・$\sum_{k=1}^{10^9}k^3$・$\mathbb Z/1000\mathbb Z$ の結合則・$\binom{n+1}{20}$・底が文字の対数の大小）。
//! 数えたり足したりせずに答えるので、どの行もすぐ終わる（前は 20 秒で終わらないか、近似の値を正確な数とみなして偽と答えた）。
//!
//! 表 `data/big_numbers.txt`: 1 行 = 真か偽 <TAB> 行（前の行は「 ; 」でつなぎ、終わりが見る行）。真の行と、数を 1 つ変えた偽の行の対

#[path = "common/view.rs"]
mod view;

use view::Sheet;

const TABLE: &str = include_str!("data/big_numbers.txt");

fn kind(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let sheet = sliders.iter().fold(Sheet::new(&rows).set("line", true), |s, p| {
        let (n, v) = p[1..].split_once('=').unwrap();
        s.param(n, v.parse().unwrap())
    });
    match sheet.read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn rows() -> Vec<(&'static str, &'static str)> {
    TABLE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect()
}

#[test]
fn the_table() {
    let bad: Vec<String> = rows().into_iter().map(|(want, r)| (want, r, kind(r))).filter(|(want, _, k)| !k.contains(&format!("（{want}）"))).map(|(w, r, k)| format!("{w}: {r}\n    {k}")).collect();
    assert!(bad.is_empty(), "{} 行:\n{}", bad.len(), bad.join("\n"));
    assert!(rows().len() >= 120);
}

/// 前に読んだ行の覚え書きで、答えが変わらない: 上から・下から・もう 1 度
#[test]
fn the_order_of_reading_does_not_matter() {
    // 積分の値は覚えて使い回すので、注の付く積分も混ぜる
    let more = [
        "@intset((x,y),x^2+y^2<=1; {d_x},{d_y})(1/sqrt(1-x^2-y^2))=2pi",
        "@intset((x,y),x^2+y^2<=1; {d_x},{d_y})(1/sqrt(1-x^2-y^2))",
        "@intset((x,y),x^2+y^2<=1; {d_x},{d_y})(1/(x^2+y^2))",
        "$a=2 ; @int(x,0,1)(x^(a))=1/3",
        "$a=3 ; @int(x,0,1)(x^(a))=1/3",
        "@int(y,0,1)(@int(x,0,1)(abs(x-y)^(-1/2)))",
    ];
    let all: Vec<&str> = rows().into_iter().map(|r| r.1).step_by(3).chain(more).collect();
    let down: Vec<String> = all.iter().map(|r| kind(r)).collect();
    let mut up: Vec<String> = all.iter().rev().map(|r| kind(r)).collect();
    up.reverse();
    for ((r, a), b) in all.iter().zip(&down).zip(&up) {
        assert_eq!(a, b, "{r}");
    }
    assert_ne!(down[all.len() - 3], down[all.len() - 2]);
}

/// 分母が 0 になる番号のある長い和には、値が無い（閉じた形へ端の数を入れるだけだと、値が出てしまう）
#[test]
fn a_long_sum_over_a_pole_has_no_value() {
    for r in ["@sum(k,1,10^(6)) 1/((k-500)*(k-501))=1", "@sum(k,1,10^(6)) (1/(k-500)-1/(k-499))=1"] {
        let k = kind(r);
        assert!(!k.contains("（真）") && !k.contains("（左 −"), "{r}: {k}");
    }
}

/// 足し切れない和の丸めた値から、等しいとも違うとも言わない
#[test]
fn a_rounded_sum_is_not_an_exact_number() {
    let k = kind("@sum(k,1,20000) 1/k^2=@sum(k,1,20000) 1/k^2+10^(-20)");
    assert!(!k.contains("（真）"), "{k}");
    assert!(kind("@sum(k,1,100000) 1/k^2=pi^2/6").contains("（偽）"));
}
