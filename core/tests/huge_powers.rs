//! 1 つの数にすると大きすぎる・小さすぎるべきの等式と大小。指数を切り捨てて「等しい」と言わない・桁を増やし続けて止まらない。
//! 答えは対数で手計算。真の行には、数を 1 つ変えた偽の行を対で置く。

#[path = "common/sets.rs"]
mod sets;

use std::time::{Duration, Instant};

fn answer(s: &sets::Sets, row: &str) -> bool {
    let t = Instant::now();
    let kind = s.read(row).unwrap();
    assert!(t.elapsed() < Duration::from_secs(10), "{row}: 遅い {:?}", t.elapsed());
    match (kind.starts_with("成り立つ（真）"), kind.starts_with("成り立たない（偽）")) {
        (true, false) => true,
        (false, true) => false,
        _ => panic!("{row}: {kind}"),
    }
}

#[test]
fn powers_are_not_cut_to_32_bits() {
    let s = sets::Sets::new();
    // 2³² + 1 = 4294967297
    for no in ["e^(4294967297)=e", "2^(4294967298)=4", "π^(4294967297)=π", "sqrt(2)^(4294967298)=2", "e^(4294967298)<e^2"] {
        assert!(!answer(&s, no), "{no}");
    }
    for yes in ["e^(4294967298)>e^2", "e^(40000000)*e=e^(40000001)", "2^(4294967298)=2^(4294967297)*2", "3^(40000000)=9^(20000000)", "3^(40000000)<9^(20000001)"] {
        assert!(answer(&s, yes), "{yes}");
    }
    for no in ["e^(40000000)*e=e^(40000002)", "2^(4294967298)=2^(4294967297)*3", "3^(40000000)=9^(20000001)"] {
        assert!(!answer(&s, no), "{no}");
    }
}

/// 鋭い山の最大。山が範囲の外にあるとき、最大は 0 でない小さな数（$e^{-3.6\times10^7}$）
#[test]
fn a_tiny_value_is_decided_at_once() {
    for a in [1.6, 1.7, 3.0] {
        let s = sets::Sets::new().slider("a", a).def("f(x)=e^(-(10^(4)(x-a))^(2))");
        assert!(!answer(&s, "f(1)=0"), "a = {a}");
        assert!(answer(&s, "f(1)>0"), "a = {a}");
        assert!(!answer(&s, "@max(x,0,1) f(x)=0"), "a = {a}");
        assert!(answer(&s, "f(a)=1"), "a = {a}");
    }
}
