//! 添字つきの大きい記号の、書き方の組み合わせの一巡（bg1）: 記号 × 端の種類 × 書き方 × 使う場所を台本で作り、1 つずつ整数を並べた値
//! （ここで直接計算する）と比べる。同じ意味の書き方は、どれも同じ値になる

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

const XS: [f64; 6] = [-1.5, 0.4, 1.0, 2.5, 3.0, 4.75];
/// スライダー a・n の値
const A: f64 = 2.0;
const N: f64 = 4.0;

fn params() -> Params {
    [("a", A), ("n", N)].into_iter().map(|(n, v)| (n.to_string(), Complex64::new(v, 0.0))).collect()
}

/// 行（最後）の値を x の並びで。描けなければ誤りの文
fn values(rows: &[String], xs: &[f64]) -> Result<Vec<f64>, String> {
    let ps = params();
    let mut own = [rows.last().unwrap().clone()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &ps)?;
    let look = graph_core::views::look(&own[0], &ps, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "")?;
    match look.plot {
        Plot::Explicit { axis: 1, prog, .. } => {
            let mut out = vec![0.0; xs.len()];
            prog.eval_batch_real(&[xs, &vec![0.0; xs.len()]], &mut out);
            Ok(out)
        }
        p => Err(format!("種類 {}", p.kind_label())),
    }
}

/// 端の文と値（x の関数）
type End = (&'static str, fn(f64) -> f64);
/// 項の文と値
type Term = (&'static str, fn(f64, f64) -> f64);

const RANGES: [(End, End); 13] = [
    (("1", |_| 1.0), ("4", |_| 4.0)),
    (("3", |_| 3.0), ("2", |_| 2.0)),
    (("1.5", |_| 1.5), ("4.5", |_| 4.5)),
    (("a", |_| A), ("n", |_| N)),
    (("1", |_| 1.0), ("a*n-1", |_| A * N - 1.0)),
    (("1", |_| 1.0), ("x", |x| x)),
    (("x", |x| x), ("4", |_| 4.0)),
    (("x", |x| x), ("2x", |x| 2.0 * x)),
    (("a", |_| A), ("x+a", |x| x + A)),
    (("1", |_| 1.0), ("x^(2)", |x| x * x)),
    (("1", |_| 1.0), ("g(x)", |x| x + 1.0)),
    (("g(x)", |x| x + 1.0), ("n", |_| N)),
    (("1", |_| 1.0), ("floor(x)", |x| x.floor())),
];

const TERMS: [Term; 4] = [("k", |k, _| k), ("((1)/(k+7))", |k, _| 1.0 / (k + 7.0)), ("(x+k)", |k, x| x + k), ("2", |_, _| 2.0)];

/// 使う場所（# に式）と値
const PLACES: [(&str, fn(f64) -> f64); 5] =
    [("#", |v| v), ("((1)/(1+(#)^(2)))", |v| 1.0 / (1.0 + v * v)), ("2^((#)/50)", |v| (v / 50.0).exp2()), ("sqrt((#)^(2)+1)", |v| (v * v + 1.0).sqrt()), ("3-(#)", |v| 3.0 - v)];

/// 定義どおりに整数を並べた値
fn direct(op: &str, lo: f64, hi: f64, skip: Option<f64>, term: impl Fn(f64) -> f64) -> f64 {
    let ks = (-100..=100).map(f64::from).filter(|k| lo <= *k && *k <= hi && Some(*k) != skip).map(term);
    match op {
        "sum" => ks.sum(),
        "prod" => ks.product(),
        "max" => ks.fold(f64::NAN, f64::max),
        _ => ks.fold(f64::NAN, f64::min),
    }
}

fn agrees(got: &[f64], want: &[f64]) -> bool {
    got.iter().zip(want).all(|(a, b)| a.is_nan() && b.is_nan() || a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0))
}

/// Σ・Π・max・min: 端 13 通り × 項 4 つ × 書き方 × 場所。x を使わない行は、値が y = 値 の平らな線
#[test]
fn every_way_of_writing_agrees() {
    let g = "g(x)=x+1".to_string();
    let (mut bad, mut count) = (Vec::new(), 0);
    for op in ["sum", "prod", "max", "min"] {
        for ((lo, lo_at), (hi, hi_at)) in RANGES {
            for (term, at) in TERMS {
                let mut forms: Vec<(String, Option<f64>)> = if op == "sum" || op == "prod" {
                    vec![
                        (format!("@{op}(k,{lo},{hi}) {term}"), None),
                        (format!("@{op}set(k; {lo}<=k<={hi}) {term}"), None),
                        (format!("@{op}set(k; {hi}>=k>={lo}) {term}"), None),
                        (format!("@{op}set(k; k>={lo},k<={hi}) {term}"), None),
                        (format!("@{op}set(k; {lo}<=k<={hi},k≠2) {term}"), Some(2.0)),
                    ]
                } else {
                    vec![(format!("@{op}(k∈ℤ∩[{lo},{hi}]) {term}"), None)]
                };
                if (lo, hi) == ("1", "4") && (op == "sum" || op == "prod") {
                    forms.push((format!("@{op}set(k; k∈⦃1,2,3,4⦄) {term}"), None));
                    forms.push((format!("@{op}set(k; k∈B) {term}"), None));
                }
                for (form, skip) in forms {
                    for (place, outer) in PLACES {
                        let want: Vec<f64> = XS.iter().map(|&x| outer(direct(op, lo_at(x), hi_at(x), skip, |k| at(k, x)))).collect();
                        let e = place.replace('#', &form);
                        let mut rows = vec![vec!["B=⦃1,2,3,4⦄".into(), g.clone(), format!("y={e}")]];
                        if place == "#" {
                            rows.push(vec!["B=⦃1,2,3,4⦄".into(), g.clone(), format!("f(x)={e}"), "y=f(x)".into()]);
                        }
                        for r in rows {
                            count += 1;
                            match values(&r, &XS) {
                                Ok(v) if agrees(&v, &want) => {}
                                Ok(v) => bad.push(format!("{r:?}\n    得た {v:?}\n    正解 {want:?}")),
                                // 値が無いとはっきり言うのは、範囲が空の max・min だけ
                                Err(e) if want.iter().all(|w| w.is_nan()) => drop(e),
                                Err(e) => bad.push(format!("{r:?}\n    誤り {e}")),
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(count > 3000, "{count}");
    assert!(bad.is_empty(), "{} / {count} 行が違う\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
