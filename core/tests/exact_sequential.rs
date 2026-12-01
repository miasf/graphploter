//! 順序回路（計画 `docs/plan-logic-circuits.md` の SQ0・SQ1）

use graph_core::exact::sequential::{minimize, parse_fsm, reachable, Fsm};
use graph_core::exact::{evaluate, Outcome};

/// 「11」を見つけるミーリ機械に、同値な状態と到達できない状態を足したもの（教科書の型）
const DETECTOR: &str = "0,0,1;S0,S0/0,S1/0;S1,S0/0,S2/1;S2,S3/0,S2/1;S3,S0/0,S4/0;S4,S3/0,S5/1;S5,S0/0,S5/1;S6,S6/0,S4/0";

/// 長さ len までの全部の入力の列
fn sequences(k: usize, len: usize) -> Vec<Vec<usize>> {
    let mut all = Vec::new();
    let mut frontier = vec![Vec::new()];
    for _ in 0..len {
        frontier = frontier.iter().flat_map(|s: &Vec<usize>| (0..k).map(move |x| [s.as_slice(), &[x]].concat())).collect();
        all.extend(frontier.iter().cloned());
    }
    all
}

/// 2 つの状態を、長さ 8 までの列で区別できるか
fn distinguishable(m: &Fsm, a: usize, b: usize) -> bool {
    sequences(m.inputs.len(), 8).iter().any(|xs| m.run(a, xs) != m.run(b, xs))
}

#[test]
fn mealy_minimization() {
    let m = parse_fsm(DETECTOR).unwrap();
    assert!(!m.moore);
    assert_eq!(m.inputs, vec!["0", "1"]);
    assert_eq!(reachable(&m), vec![0, 1, 2, 3, 4, 5]);
    let (min, classes) = minimize(&m);
    // S1 と S2 も同値（出力が同じで、次の状態 S0・S3 が同値）なので、最小の機械は 2 状態
    assert_eq!(classes, vec![vec![0, 3], vec![1, 2, 4, 5]]);
    assert_eq!(min.states, vec!["S0", "S1"]);
    // 最小の機械は、元の到達できる状態と全部の列で同じ出力
    for (c, g) in classes.iter().enumerate() {
        for &s in g {
            assert!(sequences(2, 8).iter().all(|xs| m.run(s, xs) == min.run(c, xs)));
        }
    }
    // 組どうしは区別できる（これ以上小さくならない）
    for a in 0..min.states.len() {
        for b in a + 1..min.states.len() {
            assert!(distinguishable(&min, a, b));
        }
    }
}

#[test]
fn moore_and_report() {
    // ムーア: 偶数個の 1 で出力 1（A, C が同値）
    let m = parse_fsm("x,0,1,z;A,A,B,1;B,B,C,0;C,C,B,1").unwrap();
    assert!(m.moore);
    let (min, classes) = minimize(&m);
    assert_eq!(classes, vec![vec![0, 2], vec![1]]);
    assert_eq!(min.next, vec![vec![0, 1], vec![1, 0]]);
    // 厳密値の道の答え
    let params = graph_core::eval::Params::new();
    let r = evaluate(&format!("@fsm ⟦{DETECTOR}⟧"), &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, "\\text{2 状態（7 → 2）}\\ \\text{同値: }\\{S_{0},S_{3}\\},\\ \\{S_{1},S_{2},S_{4},S_{5}\\}\\ \\text{到達できない: }S_{6}");
    assert!(r.logic.unwrap().starts_with("{\"fsm\":true,"));
    // 誤り
    for (src, part) in [("0,0,1;A,B/0,A/1", "次の状態 B"), ("0,0,1;A,A/0;B,B/1,A/0", "同じ数の列"), ("0,0,1;A,A/2,A/0", "0・1")] {
        match parse_fsm(src) {
            Err(m) => assert!(m.contains(part), "{src}: {m}"),
            Ok(_) => panic!("{src}"),
        }
    }
    // 描く道は図形なしで誤りにしない
    assert!(graph_core::equation::compile(&format!("@fsm ⟦{DETECTOR}⟧")).is_ok());
}

/// 乱数の機械 200 個: 最小化した機械が元と同じ出力で、組どうしは区別できる
#[test]
fn random_machines() {
    let mut x: u64 = 0x9e37_79b9;
    let mut rnd = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n) as usize
    };
    for _ in 0..200 {
        let n = 2 + rnd(6);
        let m = Fsm {
            states: (0..n).map(|s| format!("S{s}")).collect(),
            inputs: vec!["0".into(), "1".into()],
            next: (0..n).map(|_| vec![rnd(n as u64), rnd(n as u64)]).collect(),
            out: (0..n).map(|_| vec![rnd(2).to_string(), rnd(2).to_string()]).collect(),
            moore: false,
        };
        let (min, classes) = minimize(&m);
        for (c, g) in classes.iter().enumerate() {
            for &s in g {
                assert!(sequences(2, 7).iter().all(|xs| m.run(s, xs) == min.run(c, xs)));
            }
        }
        for a in 0..min.states.len() {
            for b in a + 1..min.states.len() {
                assert!(distinguishable(&min, a, b));
            }
        }
    }
}

// ---- 状態割り当てとフリップフロップの入力方程式（SQ1） ----

fn eq_text(d: &graph_core::exact::sequential::Design, name: &str) -> String {
    let (_, dnf) = d.eqs.iter().chain(&d.outs).find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name} が無い"));
    graph_core::exact::bool_notation::sop_texts(dnf, &d.vars).0
}

#[test]
fn counter_flip_flops() {
    use graph_core::exact::sequential::{assignment, design, FlipFlop};
    // 2 ビットの上り計数器（入力なし）
    let m = parse_fsm("S0,S1;S1,S2;S2,S3;S3,S0").unwrap();
    assert_eq!(m.inputs, vec![""]);
    let (codes, bits) = assignment(4, false);
    assert_eq!((codes.clone(), bits), (vec![0, 1, 2, 3], 2));
    let d = design(&m, &codes, bits, FlipFlop::D).unwrap();
    assert_eq!(eq_text(&d, "D1"), "Q_{1}\\overline{Q_{0}}+\\overline{Q_{1}}Q_{0}");
    assert_eq!(eq_text(&d, "D0"), "\\overline{Q_{0}}");
    let t = design(&m, &codes, bits, FlipFlop::T).unwrap();
    assert_eq!((eq_text(&t, "T1"), eq_text(&t, "T0")), ("Q_{0}".to_string(), "1".to_string()));
    let jk = design(&m, &codes, bits, FlipFlop::Jk).unwrap();
    assert_eq!((eq_text(&jk, "J1"), eq_text(&jk, "K1"), eq_text(&jk, "J0"), eq_text(&jk, "K0")), ("Q_{0}".into(), "Q_{0}".into(), "1".into(), "1".into()));
    // 16 クロック動かした状態の列が表と同じ（SR も）
    for ff in FlipFlop::ALL {
        let d = design(&m, &codes, bits, ff).unwrap();
        let mut code = 0u16;
        for step in 0..16 {
            let mut next = 0u16;
            for b in (0..bits).rev() {
                let names = ff.inputs().len();
                let base = (bits - 1 - b) * names;
                let v: Vec<bool> = (0..names).map(|j| d.eqs[base + j].1.value(code)).collect();
                if ff.next(code >> b & 1 == 1, &v) {
                    next |= 1 << b;
                }
            }
            assert_eq!(next, (code + 1) % 4, "{} {step}", ff.name());
            code = next;
        }
    }
}

#[test]
fn designs_for_random_machines() {
    use graph_core::exact::sequential::{assignment, design, FlipFlop};
    // 乱数のミーリ機械（入力 1 ビット）: どの割り当て・フリップフロップでも、作った回路が表と同じ（design の中で確かめる）
    let mut x: u64 = 0x1357_9bdf;
    let mut rnd = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n) as usize
    };
    for _ in 0..100 {
        let n = 2 + rnd(6);
        let m = Fsm {
            states: (0..n).map(|s| format!("S{s}")).collect(),
            inputs: vec!["0".into(), "1".into()],
            next: (0..n).map(|_| vec![rnd(n as u64), rnd(n as u64)]).collect(),
            out: (0..n).map(|_| vec![rnd(2).to_string(), rnd(2).to_string()]).collect(),
            moore: false,
        };
        for gray in [false, true] {
            let (codes, bits) = assignment(n, gray);
            for ff in FlipFlop::ALL {
                design(&m, &codes, bits, ff).unwrap();
            }
        }
    }
}

#[test]
fn counters_are_not_merged() {
    // 出力の無い機械は状態をまとめない（計数器の状態は、そのまま結果）
    let m = parse_fsm("S0,S1;S1,S2;S2,S3;S3,S0").unwrap();
    let (min, classes) = minimize(&m);
    assert_eq!(min.states.len(), 4);
    assert_eq!(classes, vec![vec![0], vec![1], vec![2], vec![3]]);
}
