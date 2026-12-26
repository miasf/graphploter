//! 判定の時間を使い切ったとき（混んだ機械・遅い機械）。答えは、正しい値か、「時間の中で決められない」の誤りのどちらか。
//! 別の値や、内部の文字の名前（k′ など）を出さない。
//!
//! 機械の速さに頼らないように、見るたびに決めた時間だけ進む時計（`timing::with_test_clock`）で動かす
#[path = "common/sets.rs"]
mod sets;

use graph_core::timing::with_test_clock;
use sets::Sets;

/// 1 回見るごとに進む時間（ミリ秒）: どの守りも 1 回目で切れる・途中で切れる・終わりのほうで切れる・ほとんど切れない
const STEPS: [f64; 5] = [1e6, 150.0, 30.0, 3.0, 0.01];

fn value(text: &str) -> Result<f64, String> {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap();
    let mut c = Sets::new();
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n, v.parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    c.read(row)?;
    c.mesh(row).values().get(5).copied().ok_or_else(|| "値がありません".to_string())
}

/// どの段でも値がそのまま出る（時間に頼らずに計算できるもの）
#[track_caller]
fn always(rows: &[(&str, f64)]) {
    let mut wrong = Vec::new();
    for (row, want) in rows {
        for step in STEPS {
            let got = with_test_clock(step, || value(row));
            if !got.as_ref().is_ok_and(|v| (v - want).abs() <= 1e-9 * want.abs().max(1.0)) {
                wrong.push(format!("{row}（{step} ms ごと）\n    答え {want}、値 {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 値が出たら正しい値。出なければ、内部の名前の無い、わけの文。時間の守りが切れなければ値が出る
#[track_caller]
fn value_or_reason(rows: &[(&str, f64)]) {
    let mut wrong = Vec::new();
    for (row, want) in rows {
        for step in STEPS {
            let got = with_test_clock(step, || value(row));
            let good = match &got {
                Ok(v) => (v - want).abs() <= 1e-6 * want.abs().max(1.0),
                Err(e) => step > 0.01 && !e.contains('′') && !e.contains('″') && !e.contains("使えません"),
            };
            if !good {
                wrong.push(format!("{row}（{step} ms ごと）\n    答え {want}、値 {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 分点 x_0, …, x_3 = 0, 0.4, 0.7, 1
const X: &str = "{Delta}=[0,0.4,0.7,1]";

#[test]
fn an_extremum_over_finitely_many_indices_is_computed_term_by_term() {
    let x = |row: &str| format!("{X} ; {row}");
    let rows = [
        (x("@max(k∈ℤ∩[1,3]) (x_(k)-x_(k-1))"), 0.4),
        (x("@min(k∈ℤ∩[1,3]) (x_(k)-x_(k-1))"), 0.3),
        // 同じ名前のスライダーがあっても、番号は番号
        (format!("k=2 ; {}", x("@max(k∈ℤ∩[1,3]) (x_(k)-x_(k-1))")), 0.4),
        // 名前・式・範囲を変えて。範囲の端がスライダー
        ("@max(j∈ℤ∩[0,6]) (j*(5-j))".into(), 6.0),
        ("n=4 ; @max(i∈ℤ∩[1,n]) (i^2-3i)".into(), 4.0),
        ("@min(i∈⦃2,5,9⦄) (i-4)^2".into(), 1.0),
        ("a=3 ; @max(i∈ℤ∩[1,4]) abs(i-a)".into(), 2.0),
    ];
    always(&rows.iter().map(|(r, v)| (r.as_str(), *v)).collect::<Vec<_>>());
}

#[test]
fn a_term_outside_the_index_range_is_named() {
    for step in STEPS {
        let got = with_test_clock(step, || value(&format!("{X} ; @max(k∈ℤ∩[1,5]) x_(k)")));
        assert!(got.as_ref().is_err_and(|e| !e.contains('′') && !e.contains("時間")), "{step}: {got:?}");
    }
}

#[test]
fn many_indices_say_how_far_they_were_computed() {
    let row = "x_(k)=k*(900-k) ; @max(k∈ℤ∩[1,600]) x_(k)";
    // 時間が切れたら、そう言う（途中までの最大は出さない）
    let late = with_test_clock(1e6, || value(row));
    assert!(late.as_ref().is_err_and(|e| e.contains("時間の中で計算し切れませんでした（63 個まで")), "{late:?}");
    // 時間が切れたことは覚えない。切れなければ、番号がいくつでも値
    assert_eq!(value(row), Ok(202500.0));
}

#[test]
fn other_bounds_give_the_value_or_say_that_time_ran_out() {
    value_or_reason(&[
        ("@supof(⦃1/k∣k∈ℤ,k>=1⦄)+0", 1.0),
        ("@maxof(⦃x∣x^2<=2⦄)+0", 2f64.sqrt()),
        ("@minof(⦃x∣x^3>=5⦄)+0", 5f64.cbrt()),
        ("@supof(⦃x∣x^2<3⦄)+0", 3f64.sqrt()),
        ("@infof(⦃x^2+1∣x∈[1,2]⦄)+0", 2.0),
        ("@supof(⦃k/(k+1)∣k∈ℕ⦄)+0", 1.0),
        ("@max(t∈[0,2]) (t*(2-t))", 1.0),
    ]);
}

#[test]
fn sums_products_and_compositions_do_not_depend_on_the_clock() {
    let x = |row: &str| format!("{X} ; {row}");
    let rows = [
        (x("@sum(k,1,3) (x_(k)-x_(k-1))"), 1.0),
        (x("@prod(k,1,3) (1+x_(k))"), 1.4 * 1.7 * 2.0),
        ("@sum(k,1,500) k".into(), 125250.0),
        ("f(t)=t^2+1 ; g(s)=2s-1 ; f(g(f(1)))".into(), 10.0),
        ("f(t)=t^2+1 ; @sum(k,1,4) f(f(k))".into(), 5.0 + 26.0 + 101.0 + 290.0),
    ];
    always(&rows.iter().map(|(r, v)| (r.as_str(), *v)).collect::<Vec<_>>());
}

/// 点を探して見つけた値が、判定の見当と違うときは、どちらも答えにしない
#[test]
fn a_searched_value_is_not_an_answer_when_time_ran_out() {
    for (row, right) in [
        ("L=[1,2,4,7] ; min ⦃t∣(t∈ℝ)∧({ecdf} (L,t)>=((1)/(2)))⦄", "min S = 2 "),
        ("L=[3,5,8] ; min ⦃t∣(t∈ℝ)∧({ecdf} (L,t)>=((1)/(2)))⦄", "min S = 5 "),
    ] {
        for step in STEPS {
            let (def, row) = row.split_once(" ; ").unwrap();
            let got = with_test_clock(step, || Sets::new().def(def).read(row));
            let good = match &got {
                Ok(k) => k.contains(right) || step > 0.01 && k.contains("時間の中で"),
                Err(e) => step > 0.01 && e.contains("時間"),
            };
            assert!(good, "{row}（{step}）: {got:?}");
        }
    }
}

/// 文の中の「少なくとも v 以上」「少なくとも v 以下」の v と、以上か
fn stated(text: &str) -> Option<(f64, bool)> {
    let rest = text.split("少なくとも ").nth(1)?;
    let end = rest.find(" 以")?;
    let v = rest[..end].replace('−', "-").parse().ok()?;
    Some((v, rest[end..].starts_with(" 以上")))
}

/// 時間が切れても、集合の点だと確かめた値からの「少なくとも v 以上（以下）」は、いつも正しい。端の値より先を言わない
#[test]
fn what_is_known_when_time_ran_out_is_true() {
    // 平面の集合。成分ごとの上（下）の端
    let r = (8f64 / 3.0).sqrt();
    for (set, up, edge) in [
        ("⦃(x,y)∣x^2+y^2<=1⦄", true, [1.0, 1.0]),
        ("⦃(x,y)∣x^2+x*y+y^2<2⦄", true, [r, r]),
        ("⦃(x,y)∣(x-3)^2+4y^2<=1⦄", false, [2.0, -0.5]),
    ] {
        for step in STEPS {
            let kind = with_test_clock(step, || Sets::new().def(&format!("S={set}")).read(if up { "@supof(S)" } else { "@infof(S)" })).unwrap();
            let Some(rest) = kind.split("少なくとも (").nth(1) else {
                // 最後まで行けば、端の値
                assert!(step < 30.0 && !kind.contains("時間の中で"), "{set}（{step}）: {kind}");
                continue;
            };
            assert!(kind.contains(if up { ") 以上" } else { ") 以下" }) && kind.contains("時間の中で決められませんでした"), "{kind}");
            let v: Vec<f64> = rest.split(')').next().unwrap().split(", ").map(|v| v.replace('−', "-").parse().unwrap()).collect();
            let sign = if up { 1.0 } else { -1.0 };
            assert!(v.len() == 2 && v.iter().zip(edge).all(|(v, e)| sign * (e - v) >= 0.0 && (e - v).abs() < 0.05), "{set}（{step}）: {kind}");
        }
    }
    // 途中まで計算した番号の中の最大。端の番号の値 90000 でも、初めの値でもない
    let late = with_test_clock(1e6, || value("x_(k)=k*(900-k) ; @max(k∈ℤ∩[1,600]) x_(k)")).unwrap_err();
    assert_eq!(stated(&late), Some((63.0 * 837.0, true)), "{late}");
    let late = with_test_clock(1e6, || value("x_(k)=1/k ; @min(k∈ℤ∩[1,600]) x_(k)")).unwrap_err();
    assert!(stated(&late).is_some_and(|(v, above)| !above && v >= 1.0 / 63.0 && v < 0.0159), "{late}");
}

/// 確かめた値は文だけ。描く値にも、真偽の判定にも使わない
#[test]
fn a_partial_answer_is_not_used_as_a_value() {
    let s = "S=⦃(x,y)∣x^2+y^2<=1⦄";
    for row in ["@supof(S)", "@supof(S)+(1,0)", "2@supof(S)"] {
        let got = with_test_clock(1e6, || Sets::new().def(s).read(row).map(|_| Sets::new().def(s).mesh(row).positions().iter().filter(|v| v.is_finite()).count()));
        assert!(got.as_ref().is_ok_and(|n| *n == 0) || got.as_ref().is_err_and(|e| e.contains("時間の中で")), "{row}: {got:?}");
    }
    for row in ["@supof(S)=(1,1)", "@supof(S)=(0,0)"] {
        let got = with_test_clock(1e6, || Sets::new().def(s).read(row));
        assert!(!got.as_ref().is_ok_and(|k| k.contains("真") || k.contains("偽") || k.contains("成り立")), "{row}: {got:?}");
    }
}

/// 束縛された文字の名前を、決めていないパラメータの誤りにしない。本当に決めていない名前は、時間が切れてもその名前を言う
#[test]
fn a_bound_letter_is_not_reported_as_a_missing_parameter() {
    value_or_reason(&[
        ("n=30 ; k=2 ; {count} (⦃m∣(m∈⦃j∣(j∈ℤ)∧(1<=j<=n)⦄)∧(gcd (m,n)=1)⦄) +k", 10.0),
        ("n=12 ; {count} (⦃p∣(p∈⦃q∣(q∈ℤ)∧(1<=q<=n)⦄)∧(gcd (p,n)=1)⦄)", 4.0),
        ("B=⦃m∣(m∈⦃j∣(j∈ℤ)∧(1<=j<=20)⦄)∧(gcd (m,20)=1)⦄ ; {count} (B)+1", 9.0),
    ]);
    for step in STEPS {
        let got = with_test_clock(step, || value("{count} (⦃m∣(m∈⦃j∣(j∈ℤ)∧(1<=j<=b)⦄)∧(gcd (m,b)=1)⦄)"));
        assert!(got.as_ref().is_err_and(|e| e.contains("'b'")), "{step}: {got:?}");
    }
}
