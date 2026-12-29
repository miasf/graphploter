//! 中身が整数に近づく切り捨て・切り上げの極限（`core/src/limit/steps.rs`）: 丸めた 1 点の値でなく、そばでの値

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(text: &str) -> String {
    let rows: Vec<&str> = text.split(";;").collect();
    Sheet::new(&rows).kind(rows.len() - 1)
}

#[test]
fn the_value_beside_the_point_is_used() {
    for (body, want, other) in [
        ("@lim(x,0) @gauss(cos x)", "0", "1"),
        ("@lim(x,0) @gauss(((sin x)/(x)))", "0", "1"),
        ("@lim(x,0) @gauss(((tan x)/(x)))", "1", "0"),
        ("@lim(x,0) @gauss(-x^(2))", "-1", "0"),
        ("@lim(x,0) ceil (cos x)", "1", "0"),
        ("@lim(x,1,1) @gauss(x)", "1", "0"),
        ("@lim(x,1,-1) @gauss(x)", "0", "1"),
        ("@lim(x,∞) @gauss(1-e^(-x))", "0", "1"),
        ("f(x)= @gauss(cos x);;@lim(x,0) f(x)", "0", "f(0)"),
    ] {
        let k = kind(&format!("{body}={want}"));
        assert!(k.starts_with("成り立つ（真）"), "{body}={want}: {k}");
        let k = kind(&format!("{body}={other}"));
        assert!(k.starts_with("成り立たない（偽）"), "{body}={other}: {k}");
    }
}

/// 左右で違う整数に落ちるときは、極限は無い
#[test]
fn different_sides_have_no_limit() {
    for body in ["@gauss(x)", "@gauss(1+x^(3))", "@gauss(e^(x))"] {
        for v in ["0", "1"] {
            let k = Sheet::new(&[&format!("@lim(x,0) {body}={v}")]).read(0).map(|l| l.kind).unwrap_or_else(|e| e);
            assert!(!k.contains("（真）"), "{body}={v}: {k}");
        }
    }
}

/// 図の曲線と、近づく先での値 f(a) は、そばの値に替えた中身でなく書いた中身から（$[\cos0]=1$、極限は 0）
#[test]
fn the_panel_keeps_the_written_function() {
    for (row, at, limit) in [("@lim(x,0) @gauss(cos x)", 1.0, 0.0), ("@lim(x,0) @gauss(-x^(2))", 0.0, -1.0), ("@lim(x,1,-1) @gauss(x)", 1.0, 0.0)] {
        let v = Sheet::new(&[row]).mesh(0).limit_values();
        assert_eq!((v[6], v[7]), (at, limit), "{row}: {v:?}");
    }
}

/// 値の決め方の説明は、丸めた 1 点の値では間違う式だけに書く
#[test]
fn the_reason_is_written_only_where_rounding_matters() {
    assert!(kind("@lim(x,0) @gauss(cos x)=0").contains("どちらから近づくか"));
    assert!(!kind("@lim(x,2,-1) @gauss(x)=1").contains("どちらから近づくか"));
}
