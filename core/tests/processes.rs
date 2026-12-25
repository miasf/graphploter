//! 相関のあるブラウン運動・ポアソン過程と、定義で書いた共分散・全分散の公式（文書 36 の RG9）。答えは手計算（コメントに式）。

#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::scene::Scene;
use sets::Sets;
use view::{points, Sheet};

fn read(defs: &[&str], row: &str) -> Result<String, String> {
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row)
}

/// 値の行の値。標本からでないこと
#[track_caller]
fn values(defs: &[&str], rows: &[(&str, f64)]) {
    for (row, want) in rows {
        let kind = read(defs, row).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
        let v: f64 = kind.split("値 ").nth(1).and_then(|t| t.split(['（', ' ']).next()).and_then(|t| t.replace('−', "-").parse().ok()).unwrap_or_else(|| panic!("{row}: {kind}"));
        assert!((v - want).abs() <= 6e-6 * want.abs().max(1e-3), "{row}: {kind} ≠ {want}");
        assert!(kind.contains("密度の積分から") || kind.contains("正確"), "{row}: {kind}");
    }
}

/// 関数 `f(a)=…` の行の、a での値
#[track_caller]
fn at(defs: &[&str], call: &str) -> f64 {
    let mut own = [call.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut own, &Params::new()).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &Params::new()).unwrap_or_else(|e| panic!("{defs:?} {call}: {e}")).0
}

#[track_caller]
fn refused(defs: &[&str], row: &str, why: &str) {
    let got = read(defs, row).unwrap_or_else(|e| e);
    assert!(got.contains(why), "{defs:?} {row}: {got}");
}

#[test]
fn poisson_process_values() {
    let e = |v: f64| (-v).exp();
    // 率 2: N_3 ∼ Poisson(6)。教科書の書き方 3 通りで同じ
    for def in ["N∼ {PP} (2)", "N_(t)∼ {Poisson} (2t)", "N_(t)∼ {PoissonProcess} (2)"] {
        values(&[def], &[
            ("E[N_3]", 6.0),
            ("{Var} (N_3)", 6.0),
            ("E[N_3^(2)]", 42.0),
            ("@prob(@cases(1,N_1=0;0))", e(2.0)),
            ("@prob(@cases(1,N_1>=2;0))", 1.0 - 3.0 * e(2.0)),
            // 重ならない時間の増え
            ("{Cov} (N_1,N_3)", 2.0),
            ("{Var} (N_3-N_1)", 4.0),
            ("{Corr} (N_1,N_4)", 0.5),
            ("@prob(@cases(1,N_3-N_1=0;0))", e(4.0)),
            ("@prob(@cases(1,N_1=0;0),@cases(1,N_3=0;0))", 1.0),
            // N_3 = 4 のとき N_1 ∼ Bin(4, 1/3)
            ("E[N_1∣N_3=4]", 4.0 / 3.0),
        ]);
    }
    values(&["N∼ {PP} (0.5)", "M_(t)=N_(t)-0.5t"], &[("E[N_4-2]", 0.0), ("{Var} (N_4-2)", 2.0)]);
    // 2 つの過程は独立、ブラウン運動とも独立
    values(&["N,M∼ {PP} (1)"], &[("{Cov} (N_2,M_2)", 0.0), ("{Var} (N_2+M_3)", 5.0)]);
    values(&["N∼ {PP} (1)", "W∼{Brown}"], &[("{Var} (N_2+W_3)", 5.0), ("E[N_2W_3^(2)]", 6.0)]);
}

#[test]
fn moments_as_functions_of_time() {
    let n = "N∼ {PP} (2)";
    for (defs, call, want) in [
        (vec![n, "f(a)=E[N_(a)]"], "f(3)", 6.0),
        (vec![n, "f(a)= {Var} (3N_(a))"], "f(1)", 18.0),
        (vec![n, "f(a)= {Cov} (N_(a),N_1)"], "f(3)", 2.0),
        (vec![n, "f(a)= {Cov} (N_(a),N_1)"], "f(0.5)", 1.0),
        (vec!["W∼{Brown}", "f(a)= {Cov} (W_(a),W_2)"], "f(1)", 1.0),
        (vec!["W∼{Brown}", "f(a)= {Cov} (W_(a),W_2)"], "f(5)", 2.0),
        (vec!["dW_(t) dB_(t)=0.5 dt", "f(a)= {Cov} (W_(a),B_(a))"], "f(4)", 2.0),
        (vec!["dW_(t) dB_(t)=-0.5 dt", "f(a)= {Corr} (W_(a),B_(a))"], "f(4)", -0.5),
    ] {
        let v = at(&defs, call);
        assert!((v - want).abs() < 1e-9, "{defs:?} {call}: {v} ≠ {want}");
    }
}

#[test]
fn processes_that_are_not_poisson() {
    refused(&["N∼ {PP} (-1)"], "E[N_1]", "0 以上");
    refused(&["N_(t)∼ {Poisson} (t^(2))"], "E[N_1]", "比例");
    refused(&["N_(t)∼ {Poisson} (2t+1)"], "E[N_1]", "比例");
    refused(&["N∼ {PP} (2)"], "E[N_(-1)]", "0 以上");
    refused(&["N∼ {PP} (2)"], "E[N]", "時刻");
    // 番号の文字なら、今までどおり番号ごとに独立な乱数
    values(&["N_(k)∼ {Poisson} (2)"], &[("{Cov} (N_1,N_3)", 0.0)]);
}

fn line(s: &Scene, name: &str) -> Vec<[f64; 3]> {
    points(s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い")))
}

/// 道は 0 から始まる階段。率を変えても、同じ道の跳びが詰まるだけ
#[test]
fn the_path_is_a_staircase() {
    let path = |rate: f64, seed: u32| line(&Sheet::new(&["N∼ {PP} (a)"]).param("a", rate).set("seed", seed).set("until", 10).scene(0), "道");
    let p = path(2.0, 1);
    assert_eq!(p[0], [0.0, 0.0, 0.0]);
    assert!(p.windows(2).all(|w| w[1][1] >= w[0][1]) && p.iter().all(|q| q[1].fract() == 0.0));
    assert!((4.0..=40.0).contains(&p.last().unwrap()[1]));
    // 率 1 の時刻 10 と、率 2 の時刻 5 は同じ値
    let slow = path(1.0, 1);
    let mid = p.iter().find(|q| (q[0] - 5.0).abs() < 1e-9).unwrap()[1];
    assert_eq!(slow.last().unwrap()[1], mid);
    assert_ne!(path(2.0, 2), p);
    // 跳びをならした N_t − 2t と、組の道も描ける
    for row in ["N_(t)-2t", "(N_(t),W_(t))", "M_(t)", "M_(t)=N_(t)-2t", "W_(t)+M_(t)"] {
        let s = Sheet::new(&["N∼ {PP} (2)", "W∼{Brown}", "M_(t)=N_(t)-2t", row]).scene(3);
        assert!(s.kind.contains("道"), "{row}: {}", s.kind);
    }
    let same = |row: &str| line(&Sheet::new(&["N∼ {PP} (2)", "M_(t)=N_(t)-2t", row]).scene(2), "道");
    assert_eq!(same("M_(t)"), same("N_(t)-2t"));
}

#[test]
fn correlated_brownian_motions() {
    // 相関 0.5 の 2 つ。書き方 3 通りで同じ
    for defs in [vec!["dW_(t) dB_(t)=0.5 dt"], vec!["(W,B)∼ {Brown} (0.5)"], vec!["W∼{Brown}", "B∼{Brown}", "dW_(t) dB_(t)=0.5 dt"]] {
        values(&defs, &[
            ("{Cov} (W_1,B_1)", 0.5),
            ("{Cov} (W_1,B_3)", 0.5),
            ("{Corr} (W_2,B_2)", 0.5),
            ("{Var} (B_3)", 3.0),
            ("{Var} (W_1+B_1)", 3.0),
            ("E[W_1B_2]", 0.5),
            // E[W²B²] = 1 + 2ρ²
            ("E[W_1^(2)B_1^(2)]", 1.5),
            // 1/4 + arcsin(ρ)/(2π) = 1/3
            ("@prob(@cases(1,W_1>0,B_1>0;0))", 1.0 / 3.0),
        ]);
    }
    values(&["(W,B)∼ {Brown} (-0.6)"], &[("{Cov} (W_2,B_2)", -1.2), ("{Var} (W_1+B_1)", 0.8)]);
    values(&["(W,B)∼ {Brown} (1)"], &[("{Var} (W_1-B_1)", 0.0)]);
    // 独立と決めた 2 つは、今までどおり
    values(&["W,B∼{Brown}"], &[("{Cov} (W_1,B_1)", 0.0), ("E[W_1^(2)B_1^(2)]", 1.0)]);
    // 3 つ
    values(&["dW_(t) dB_(t)=0.5 dt", "dW_(t) dZ_(t)=0.5 dt", "dB_(t) dZ_(t)=0.2 dt"], &[("{Cov} (B_1,Z_1)", 0.2), ("{Cov} (W_1,Z_1)", 0.5), ("{Var} (Z_2)", 2.0)]);
}

/// 相関を決めた後の、伊藤の公式と 2 次変分
#[test]
fn rules_with_a_correlation() {
    let truth = |defs: &[&str], row: &str| read(defs, row).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
    let half = ["(W,B)∼ {Brown} (0.5)"];
    for (row, yes) in [
        ("d(W_(t)B_(t))=W_(t) dB_(t)+B_(t) dW_(t)+0.5 dt", true),
        ("d(W_(t)B_(t))=W_(t) dB_(t)+B_(t) dW_(t)", false),
        ("dB_(t) dB_(t)=dt", true),
        ("dB_(t) dB_(t)=0.5 dt", false),
        ("dB_(t) dW_(t)=0.5 dt", true),
        ("dB_(t) dW_(t)=0.4 dt", false),
    ] {
        let k = truth(&half, row);
        assert!(k.contains(if yes { "真" } else { "偽" }), "{row}: {k}");
    }
    // 1 行で並べて決めた 2 つは独立なので、等式は偽
    assert!(truth(&["W,B∼{Brown}"], "dW_(t) dB_(t)=0.5 dt").contains("偽"));
    assert!(truth(&["W,B∼{Brown}"], "dW_(t) dB_(t)=0").contains("真"));
    refused(&["(W,B)∼ {Brown} (1.5)"], "(W,B)∼ {Brown} (1.5)", "−1 以上 1 以下");
}

/// 相関のある 2 つの方程式（株価と、その揺れの大きさ）
#[test]
fn equations_with_a_correlation() {
    // dX = dW、dY = dB: Cov(X_1, Y_1) = −0.8（標本から）
    let s = Sheet::new(&["dX_(t)=dW_(t)", "dY_(t)=dB_(t)", "X_0=0", "Y_0=0", "dW_(t) dB_(t)=-0.8 dt", "{Corr} (X_1,Y_1)"]).param("X0", 0.0).param("Y0", 0.0).scene(5);
    let v: f64 = s.kind.split("値 ").nth(1).unwrap().replace('−', "-").split(['（', ' ']).next().unwrap().parse().unwrap();
    assert!((v + 0.8).abs() < 0.03, "{}", s.kind);
}

/// 時刻が文字のままの等式
#[test]
fn statements_for_every_time() {
    for (defs, row, yes) in [
        (vec!["N∼ {PP} (2)"], "E[N_(t)]=2t", true),
        (vec!["N∼ {PP} (2)"], "E[N_(t)]=3t", false),
        (vec!["N∼ {PP} (2)"], "{Var} (N_(t)-2t)=2t", true),
        (vec!["N∼ {PP} (2)"], "{Var} (N_(t)-2t)=0", false),
        (vec!["dW_(t) dB_(t)=0.5 dt"], "{Corr} (W_(t),B_(t))=0.5", true),
        (vec!["dW_(t) dB_(t)=0.5 dt"], "{Corr} (W_(t),B_(t))=0.4", false),
        (vec!["dW_(t) dB_(t)=0.5 dt"], "{Cov} (W_(t),B_(t))=0.5t", true),
        (vec!["dW_(t) dB_(t)=0.5 dt"], "{Cov} (W_(t),B_(t))=t", false),
        // 教科書の作り方
        (vec!["W,Z∼{Brown}", "B_(t)=0.6W_(t)+0.8Z_(t)"], "{Corr} (W_(t),B_(t))=0.6", true),
        (vec!["W,Z∼{Brown}", "B_(t)=0.6W_(t)+0.8Z_(t)"], "{Corr} (W_(t),B_(t))=0.8", false),
    ] {
        let k = read(&defs, row).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
        assert!(k.contains(if yes { "真" } else { "偽" }), "{defs:?} {row}: {k}");
    }
}

/// 定義の行・全分散の公式。右辺を 1 つ変えたものは違う値
#[test]
fn the_law_of_total_variance() {
    let dice = ["X∼⦃1,2,3,4,5,6⦄", "D∼⦃1,2⦄", "S=XD"];
    let line = ["X∼N(0,1)", "Z∼N(1,4)", "S=X+Z"];
    let bent = ["X∼N(0,1)", "Z∼N(0,1)", "S=X^(2)+Z"];
    let flat = ["X,Z∼U(0,1)", "S=X+Z", "D=X"];
    for (defs, by) in [(&dice[..], "D"), (&line[..], "X"), (&bent[..], "X"), (&flat[..], "X")] {
        for (row, same) in [
            (format!("{{Var}} (S)=E[ {{Var}} (S∣{by})]+ {{Var}} (E[S∣{by}])"), true),
            (format!("{{Var}} (S)=E[ {{Var}} (S∣{by})]- {{Var}} (E[S∣{by}])"), false),
            (format!("E[E[S∣{by}]]=E[S]"), true),
            (format!("E[E[S∣{by}]]=2E[S]+1"), false),
            (format!("{{Cov}} (S,{by})=E[S {by}]-E[S]E[{by}]"), true),
            (format!("{{Cov}} (S,{by})=E[S {by}]+E[S]E[{by}]+1"), false),
        ] {
            let mut rows = defs.to_vec();
            rows.push(&row);
            let notes = Sheet::new(&rows).scene(defs.len()).notes.join(" ");
            assert!(notes.contains(if same { "同じ値" } else { "違う値" }), "{defs:?} {row}: {notes}");
        }
    }
}
