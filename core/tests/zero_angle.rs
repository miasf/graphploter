//! 0 の偏角は値なし（$\arg0$）と、2 つの数の偏角 $\operatorname{atan2}(y,x)$（`core/src/textbook/principal.rs`・`core/src/limits_state/undefined.rs`）

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::eval_constant_with;
use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use num_complex::Complex64;
use sets::Sets;
use std::f64::consts::PI;

fn kind(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn value(row: &str) -> Option<f64> {
    eval_constant_with(row, &Params::new()).ok().map(|v| v.0).filter(|v| v.is_finite())
}

/// 厳密値の答え（無ければ空）
fn exact(row: &str) -> String {
    let r = evaluate(row, &Params::new());
    if matches!(r.outcome, Outcome::Found(_)) { r.latex.replace(' ', "") } else { String::new() }
}

#[test]
fn zero_has_no_angle() {
    for row in ["arg 0", "{Arg} 0", "arg(0)", "arg(1-1)", "arg(0i)", "1+arg 0", "2 arg(3-3)", "{atan2}(0,0)", "{arctan2}(1-1,0)", "arg(i^(2)+1)"] {
        assert_eq!(value(row), None, "{row}");
        assert_eq!(exact(row), "", "{row}");
        assert!(kind(&[], row).contains("0 の偏角は決まりません"), "{row}: {}", kind(&[], row));
    }
    let k = kind(&["f(z)=arg z"], "f(0)");
    assert!(k.contains("z = 0 では 0 の偏角が出てくる"), "{k}");
    // スライダーの値が 0 のとき
    let params: Params = [("a".to_string(), Complex64::new(0.0, 0.0))].into_iter().collect();
    assert!(!eval_constant_with("arg a", &params).is_ok_and(|v| v.0.is_finite()));
}

#[test]
fn other_angles_stay() {
    for (row, want) in [("arg(-1)", PI), ("{Arg}(-1)", PI), ("arg(1+i)", PI / 4.0), ("arg 1", 0.0), ("arg(-i)", -PI / 2.0), ("arg(-2+0i)", PI), ("arg(3)+1", 1.0), ("arg(10^(-9))", 0.0)] {
        assert!((value(row).unwrap() - want).abs() < 1e-12, "{row}: {:?}", value(row));
        assert!(!kind(&[], row).contains("決まりません"), "{row}");
    }
    assert_eq!(exact("arg(1+i)"), "\\frac{\\pi}{4}");
}

#[test]
fn an_equation_with_the_angle_of_zero_is_not_true() {
    for row in ["arg 0=0", "arg 0=((pi)/(2))", "{atan2}(0,0)=0", "0=arg(0)"] {
        let k = kind(&[], row);
        assert!(!k.contains("（真）") && !k.contains("（偽）") && k.contains("0 の偏角は決まりません"), "{row}: {k}");
    }
    assert!(kind(&[], "arg(-1)=pi").contains("（真）"));
    assert!(kind(&[], "arg(-1)=-pi").contains("（偽）"));
}

#[test]
fn two_argument_angle() {
    for (y, x) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (0.0, 2.0), (0.0, -1.0), (3.0, -4.0), (-0.5, 0.25)] {
        for name in ["atan2", "arctan2"] {
            let row = format!("{{{name}}}({y},{x})");
            let want = f64::atan2(y, x);
            assert!((value(&row).unwrap_or(f64::NAN) - want).abs() < 1e-12, "{row}: {:?}（{want}）", value(&row));
        }
    }
    assert_eq!(exact("{atan2}(0,-1)"), "\\pi");
    assert_eq!(exact("{atan2}(1,-1)"), "\\frac{3\\pi}{4}");
    let k = kind(&[], "{atan2}(1,-1)");
    assert!(k.contains("引数は y, x の順"), "{k}");
    assert!(kind(&[], "{atan2}(1,-1)=((3pi)/(4))").contains("（真）"));
    // 自分で決めた名前なら、その定義
    let k = kind(&["{atan2}(p,q)=p+q"], "{atan2}(1,2)=3");
    assert!(k.contains("（真）"), "{k}");
    // 引数が 1 つ・3 つなら、偏角と読まない
    for row in ["{atan2}(1)", "{atan2}(1,2,3)"] {
        assert!(value(row).is_none(), "{row}");
    }
}

/// 面の縁（1 つの三角形だけの辺）のうち、原点の近くにあるもの
fn holes(row: &str) -> usize {
    use graph_core::{definitions, mesh, plot, view_settings};
    mesh::set_fixed_timing(true);
    definitions("");
    view_settings("");
    let r = plot(row, &[-3.0, 3.0, -3.0, 3.0, -4.0, 4.0], 60, 40, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{row} が描けない"));
    let (pos, idx) = (r.positions(), r.indices());
    assert!(idx.len() > 300, "{row}: 面が無い");
    // 正の x の側（切れ目 x < 0 と離れた所）で、三角形が 1 つも無い小さなますを数える
    let mut seen = std::collections::HashSet::new();
    for f in idx.chunks_exact(3) {
        let c: [f32; 2] = std::array::from_fn(|k| f.iter().map(|i| pos[3 * *i as usize + k]).sum::<f32>() / 3.0);
        seen.insert(((c[0] / 0.3).floor() as i32, (c[1] / 0.3).floor() as i32));
    }
    (0..3).flat_map(|i| (-3..3).map(move |j| (i, j))).filter(|c| !seen.contains(c)).count()
}

#[test]
fn the_surface_of_the_angle_has_no_ring_around_the_origin() {
    for row in ["z=arg(x+iy)", "z={atan2}(y,x)", "z=2arg(x+iy)"] {
        assert_eq!(holes(row), 0, "{row}");
    }
}
