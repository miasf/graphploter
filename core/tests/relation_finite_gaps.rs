//! 有限集合の関係（文書 13 の FN0）でまだ判定できなかった形（直したら ignore を外して、そのまま残す）

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::{self, finite, judge::{self, Grade, Report, ANTISYMMETRIC, COMPLETE, EACH_HAS, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE}};

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];

fn upto(n: usize) -> String {
    let list = (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
    format!("A=⦃{list}⦄")
}

fn judged(defs: &str, budget_ms: f64) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of("R").expect("R が関係にならない");
    judge::judge_within(&r, &params, VIEW, budget_ms)
}

/// #287: 要素が 128 個を超える台の関係は、前は RL5 の標本に回り、台の所属を選言標準形にすると
/// かたまりが 16 個を超えて、全部の性質が「判定できない」になった。今は台の要素の標本で調べる
#[test]
fn large_finite_carrier_is_sampled() {
    let rep = judged(&format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄", upto(129)), 1e6);
    assert_eq!(rep.carrier, finite::SAMPLED);
    assert_eq!((rep.samples, rep.planned), (97, 97));
    assert_eq!(rep.range, (1.0, 129.0));
    // 標本でも、反射・反対称・推移は「判定できない」以外（反例なし か 証明つき）
    for k in [REFLEXIVE, ANTISYMMETRIC, TRANSITIVE] {
        assert!(matches!(rep.verdicts[k].grade, Grade::Proved | Grade::NoCounterexample), "性質 {k}: {:?}", rep.verdicts[k]);
    }
    // 反射律は対角の全部を調べるので ✓（全数）
    assert_eq!((rep.verdicts[REFLEXIVE].grade, rep.verdicts[REFLEXIVE].reason), (Grade::Proved, 1));
    assert_eq!(rep.verdicts[COMPLETE].grade, Grade::NoCounterexample);
    assert_eq!(rep.verdicts[EACH_HAS].grade, Grade::NoCounterexample);
    // ✗ は確かな証拠つき: 非反射（(a, a) が入る）・対称（(a, b) は入るが (b, a) は入らない）
    let le = |a: f64, b: f64| a <= b;
    let w = rep.verdicts[IRREFLEXIVE];
    assert_eq!(w.grade, Grade::Refuted);
    assert!(le(w.witness[0], w.witness[0]) && (1.0..=129.0).contains(&w.witness[0]));
    let w = rep.verdicts[SYMMETRIC];
    assert_eq!(w.grade, Grade::Refuted);
    let (a, b) = (w.witness[0], w.witness[1]);
    assert!(le(a, b) && !le(b, a), "対称律の証拠 {:?}", w.witness);
}

/// 整除（疎な関係）でも推移律の中間の要素が台の上でたどれる。全射の ✗ は全部の相手を調べた確かなもの
#[test]
fn large_finite_divisibility() {
    let rep = judged(&format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄", upto(200)), 1e6);
    assert_eq!(rep.carrier, finite::SAMPLED);
    assert_eq!((rep.verdicts[REFLEXIVE].grade, rep.verdicts[REFLEXIVE].reason), (Grade::Proved, 1));
    for k in [ANTISYMMETRIC, TRANSITIVE, SURJECTIVE] {
        assert_eq!(rep.verdicts[k].grade, Grade::NoCounterexample, "性質 {k}: {:?}", rep.verdicts[k]);
    }
    assert!(rep.pairs > 97 * 200, "推移律の中間の行も調べる（{}）", rep.pairs);
    // 完全の ✗: a ∤ b かつ b ∤ a
    let w = rep.verdicts[COMPLETE];
    assert_eq!(w.grade, Grade::Refuted);
    let (a, b) = (w.witness[0], w.witness[1]);
    assert!(b % a != 0.0 && a % b != 0.0, "完全の証拠 {:?}", w.witness);
    // 対称の ✗
    let w = rep.verdicts[SYMMETRIC];
    assert_eq!(w.grade, Grade::Refuted);
    let (a, b) = (w.witness[0], w.witness[1]);
    assert!(b % a == 0.0 && a % b != 0.0, "対称律の証拠 {:?}", w.witness);
}

/// 推移しない関係（|a − b| ≤ 1）の ✗ は確かな 3 つ組
#[test]
fn large_finite_transitive_counterexample() {
    let rep = judged(&format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(abs(a-b)<=1)⦄", upto(300)), 1e6);
    assert_eq!(rep.carrier, finite::SAMPLED);
    let w = rep.verdicts[TRANSITIVE];
    assert_eq!(w.grade, Grade::Refuted);
    let near = |x: f64, y: f64| (x - y).abs() <= 1.0;
    let (a, b, c) = (w.witness[0], w.witness[1], w.witness[2]);
    assert!(near(a, b) && near(b, c) && !near(a, c), "推移律の証拠 {:?}", w.witness);
    assert_eq!(rep.verdicts[SYMMETRIC].grade, Grade::NoCounterexample);
    assert_eq!((rep.verdicts[REFLEXIVE].grade, rep.verdicts[REFLEXIVE].reason), (Grade::Proved, 1));
}

/// 時間（画面の判定の上限は 50 ms。`cargo test --release --features timing`）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間の物差し（--features timing で流す）")]
fn large_finite_time() {
    for (n, cond) in [(129, "a<=b"), (1000, "a<=b"), (129, "a∣b"), (1000, "a∣b"), (4096, "a<=b")] {
        let defs = format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧({cond})⦄", upto(n));
        let params = Params::new();
        let _d = install(Defs::parse(&defs, &params));
        let r = relation::of("R").unwrap();
        let _ = judge::judge(&r, &params, VIEW);
        let t0 = std::time::Instant::now();
        let rep = judge::judge(&r, &params, VIEW);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("{cond}（1〜{n}）: {ms:.1} ms（標本 {} / {}）", rep.samples, rep.planned);
        assert_eq!(rep.carrier, finite::SAMPLED);
        assert!(ms < 60.0, "{cond}（1〜{n}）: {ms:.1} ms");
        if n <= 1000 {
            assert_eq!(rep.samples, rep.planned, "{cond}（1〜{n}）: 時間の上限の中で全部の標本を調べる");
        }
    }
}
