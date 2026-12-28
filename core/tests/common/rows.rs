//! 行の答え合わせの表: （ほかの行の定義, 行, 期待する答え）。定義は ` ; ` 区切りで、`$a=0.3` はスライダー。答えの書き方:
//! 真・偽／`=` 厳密値の LaTeX／`~` 近似値／`図` 同じ図になる行／`無` 値が無い（発散・存在しない・定義されない）

#[path = "sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, exact_eval, generic, mesh};
use num_complex::Complex64;
#[allow(unused_imports)]
pub use sets::{check_table as check_statements, Sets};

/// 定義の行とスライダー
fn split(defs: &str) -> (Vec<&str>, Vec<(&str, f64)>) {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = defs.split(" ; ").filter(|d| !d.is_empty()).partition(|d| d.starts_with('$'));
    let sliders = sliders.iter().map(|s| s[1..].split_once('=').map(|(n, v)| (n, v.parse().unwrap())).unwrap()).collect();
    (rows, sliders)
}

/// 描く道の数の値（有限のときだけ）
fn number(rows: &[&str], sliders: &[(&str, f64)], row: &str) -> Option<f64> {
    mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let mut own = [row.to_string()];
    let _defs = generic::install(&rows.join("\n"), &mut own, &params).ok()?;
    let v = equation::eval_constant_with(&own[0], &params).ok()?.0;
    v.is_finite().then_some(v)
}

/// 頂点の位置の最小と最大（面の図は、広さだけでは高さの違いが分からないので）
fn extent(s: &Sets, row: &str) -> Vec<f64> {
    let mut out = vec![f64::INFINITY; 3];
    out.extend([f64::NEG_INFINITY; 3]);
    for p in s.mesh(row).positions().chunks(3) {
        for k in 0..3 {
            if p[k].is_finite() {
                out[k] = out[k].min(p[k] as f64);
                out[k + 3] = out[k + 3].max(p[k] as f64);
            }
        }
    }
    out
}

/// 1 行を確かめ、違えば理由を返す
pub fn wrong(defs: &str, row: &str, want: &str) -> Option<String> {
    let (rows, sliders) = split(defs);
    let base = rows.iter().fold(Sets::new(), |s, d| s.def(d));
    let base = sliders.iter().fold(base, |s, (n, v)| s.slider(n, *v));
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let exact = || exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
    let mark = want.chars().next().unwrap();
    let rest = &want[mark.len_utf8()..];
    match mark {
        // 保存した行と、新しく打った行（⚙ の line）の両方で
        '真' | '偽' => {
            let head = if mark == '真' { "成り立つ（真）" } else { "成り立たない（偽）" };
            [base.clone(), base.set("line=true")].iter().find_map(|s| match s.read(row) {
                Ok(k) if k.starts_with(head) => None,
                other => Some(format!("{other:?}")),
            })
        }
        '=' => {
            let r = exact();
            (r.status() != 1 || r.latex() != rest).then(|| format!("{} {} {}", r.status(), r.latex(), r.reason()))
        }
        '~' => {
            let (v, w) = (number(&rows, &sliders, row), rest.parse::<f64>().unwrap());
            (!v.is_some_and(|v| (v - w).abs() <= 1e-6 * (1.0 + w.abs()))).then(|| format!("{v:?}"))
        }
        '図' => {
            if let Err(e) = base.read(row) {
                return Some(e);
            }
            if !rest.contains(['⦃', '∅']) {
                let (a, b) = (extent(&base.clone().solid(), row), extent(&base.solid(), rest));
                return (!a.iter().zip(&b).all(|(a, b)| a == b || (a - b).abs() < 1e-3)).then(|| format!("{a:?} / {b:?}"));
            }
            base.shape(row).differs(&base.shape(rest)).map(|d| format!("{d}が違う"))
        }
        '無' => {
            let (r, v) = (exact(), number(&rows, &sliders, row));
            (r.status() == 1 || r.status() == 2 || v.is_some()).then(|| format!("{} {v:?}", r.latex()))
        }
        _ => panic!("答えの書き方: {want}"),
    }
}

#[track_caller]
pub fn check(table: &[(&str, &str, &str)]) {
    let bad: Vec<String> = table.iter().filter_map(|(d, r, w)| wrong(d, r, w).map(|e| format!("{d} ; {r}\n    答え {w}、出たもの {}", e.chars().take(300).collect::<String>()))).collect();
    assert!(bad.is_empty(), "{} 個が違う:\n{}", bad.len(), bad.join("\n"));
}
