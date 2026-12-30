//! 解を式で書けない方程式の解がある文（`core/src/judge/crossing.rs`）: 中間値の定理で真、解の無い範囲では真と言わない

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    let rows: Vec<&str> = rows.split(";;").collect();
    Sheet::new(&rows).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[test]
fn a_change_of_sign_has_a_root_between() {
    for (row, at) in [
        ("@exists(c∈(0,1)) cos c=c", "0.739085"),
        ("@exists(c,0,1) cos c=c", "0.739085"),
        ("@exists(x) cos x=x", "0.739085"),
        ("@exists(x∈(0,1)) e^(-x)=x", "0.567143"),
        ("@exists(x∈(0,∞)) ln x=-x", "0.567143"),
        ("@exists(x) (e^(-x)=x∧x>((1)/(2)))", "0.567143"),
        ("f(s)=s+sin s;;@exists(s∈(0,2)) f(s)=1", "0.510973"),
    ] {
        let k = kind(row);
        assert!(k.starts_with("成り立つ（真）") && k.contains(at) && k.contains("中間値の定理"), "{row}: {k}");
    }
}

/// 解の無い範囲・極をまたぐ符号の変わり目・条件に合わない解では、真と言わない
#[test]
fn no_root_is_claimed_without_one() {
    for row in [
        "@exists(c∈(1,2)) cos c=c",
        "@exists(x∈(1,2)) ((1)/(x-1.5))=0",
        "@exists(x∈(1,2)) tan x=0",
        "@exists(x) e^(x)=x",
        "@exists(x) (e^(-x)=x∧x>((3)/(5)))",
        "@exists(x∈(0,1)) floor(x+((1)/(2)))=((1)/(2))",
        "@exists(x∈(0,3)) x-1-abs(x-1)=((1)/(100)) sin x+1",
    ] {
        let k = kind(row);
        assert!(!k.contains("（真）"), "{row}: {k}");
    }
}

/// ただ 1 つという文: 離れた 2 つの解があれば偽、差が単調か、範囲を細かく分けて 1 つと分かれば真
/// （$x^3-3x+3$ の極小値は 1 なので、$\frac{\sin x}{10}$ とは負の側でだけ交わる）
#[test]
fn a_single_root() {
    for row in ["@unique(x) cos x=x", "@unique(x∈(0,∞)) ln x=1", "@unique(x) x+e^(x)=0", "@unique(x) x+ sin x=1", "@unique(x) atan(x)=((1)/(2))", "@unique(x) x^(3)-3x+3= sin(x)/10"] {
        let k = kind(row);
        assert!(k.starts_with("成り立つ（真）") , "{row}: {k}");
    }
    for row in ["@unique(x) cos x=x^(2)", "@unique(x) e^(x)=x+2", "@unique(x∈(0,∞)) sin x=((x)/(10))"] {
        let k = kind(row);
        assert!(k.starts_with("成り立たない（偽）") && k.contains("2 つ以上"), "{row}: {k}");
    }
    // 全部で定義されていない（解は限りなくある）
    for row in ["@unique(x) tan x=1"] {
        assert!(!kind(row).starts_with("成り立つ（真）"), "{row}: {}", kind(row));
    }
}
