//! 判定を画面に渡す形（`docs/plan-relations.md` の RL7）: 判定を出す行（D3）・前の判定の覚え・反例の印（D6）。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`、`\sim` は `∼`、`\iff` は `⇔`）で書く。範囲は [−5, 5]

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::judge::screen::{show, witness_marks, Shown, Spec};
use graph_core::relation::judge::{self, Grade, REFLEXIVE, SYMMETRIC, TRANSITIVE};
use graph_core::relation;

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];

/// 定義を入れて、名前 `name` の行として画面に渡す形を作る
fn shown(defs: &str, name: &str, mode: u32, witness: i32) -> Shown {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    show(Some(name), Some(Spec { mode, witness, view: VIEW }), defs, &params, true)
}

/// 並びの性質 k の格
fn grade(info: &[f64], k: usize) -> f64 {
    info[5 + 8 * k]
}

#[test]
fn judged_rows_follow_d3() {
    // 台の無い領域の名前（積分の領域）は、自動では判定しない（⚙ の「する」なら判定する）
    let disk = "D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    let s = shown(disk, "D", 1, -1);
    assert!(s.available, "関係の定義の行として ⚙ を出す");
    assert!(s.info.is_empty(), "台の無い領域の名前に判定が出た");
    let s = shown(disk, "D", 2, -1);
    assert_eq!(s.info.len(), 93);
    // 判定しない（動かしている間）: 関係の行かだけ
    let s = shown(disk, "D", 0, -1);
    assert!(s.available && s.info.is_empty());
    // ⇔ の定義・台つき・矢印の書き方は自動で判定する
    for (defs, name) in [
        ("x∼y⇔x-y∈ℤ", "∼"),
        ("x R y⇔x<=y", "R"),
        ("R= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(x<=y)⦄", "R"),
        ("@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f"),
    ] {
        let s = shown(defs, name, 1, -1);
        assert_eq!(s.info.len(), 93, "{defs}: 判定が出ない");
    }
    // 関係でない定義の行は何も返さない
    let s = shown("f(x)=x^(2)", "f", 2, -1);
    assert!(!s.available && s.info.is_empty());
}

#[test]
fn equivalence_row_is_proved() {
    let s = shown("x∼y⇔x-y∈ℤ", "∼", 1, -1);
    for k in [REFLEXIVE, SYMMETRIC, TRANSITIVE] {
        assert_eq!(grade(&s.info, k), 1.0, "性質 {k} が ✓ でない");
        assert_eq!(s.info[6 + 8 * k], 3.0, "理由が核の形でない");
    }
    // 左右の台が同じ（FN1 で要素の次元 2 つを足したので 90 番）
    assert_eq!(s.info[90], 1.0);
}

#[test]
fn transitive_witness_marks() {
    let defs = "R= ⦃(x,y)∣abs(x-y)<=1⦄";
    let first = shown(defs, "R", 2, -1);
    assert_eq!(grade(&first.info, TRANSITIVE), 2.0, "|x − y| ≤ 1 の推移律が ✗ でない");
    assert!(first.marks.is_empty() && first.holes.is_empty() && first.lines.is_empty(), "押していないのに印が出た");
    // 印の番号だけを変えた: 前の判定を使い（判定の結果は同じ）、印を返す
    let s = shown(defs, "R", 2, TRANSITIVE as i32);
    assert_eq!(s.info[92], 1.0, "前の判定を使っていない");
    assert_eq!(s.info[..90], first.info[..90]);
    let w = &s.info[7 + 8 * TRANSITIVE..13 + 8 * TRANSITIVE];
    let (a, b, c) = (w[0], w[1], w[2]);
    // 塗った丸 (a, b)・(b, c)、白丸 (a, c)、階段の線 (a, b) → (b, b) → (b, c)
    let pts = |v: &[f32]| v.chunks_exact(3).map(|p| (p[0] as f64, p[1] as f64)).collect::<Vec<_>>();
    let close = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-5 && (p.1 - q.1).abs() < 1e-5;
    let filled = pts(&s.marks);
    assert_eq!(filled.len(), 2);
    assert!(close(filled[0], (a, b)) && close(filled[1], (b, c)), "{filled:?}");
    let open = pts(&s.holes);
    assert_eq!(open.len(), 1);
    assert!(close(open[0], (a, c)), "{open:?}");
    let line = pts(&s.lines);
    assert_eq!(line.len(), 4, "折れ線 3 点と区切り");
    assert!(close(line[0], (a, b)) && close(line[1], (b, b)) && close(line[2], (b, c)) && line[3].0.is_nan());
    // ✗ でない性質の番号を押しても印は出ない
    let s = shown(defs, "R", 2, REFLEXIVE as i32);
    assert!(s.marks.is_empty() && s.holes.is_empty() && s.lines.is_empty());
}

#[test]
fn symmetric_and_reflexive_marks() {
    let params = Params::new();
    let _d = install(Defs::parse("R= ⦃(x,y)∣x<y⦄", &params));
    let r = relation::of("R").unwrap();
    let rep = judge::judge_within(&r, &params, VIEW, 1e6);
    assert_eq!(rep.verdicts[REFLEXIVE].grade, Grade::Refuted);
    let a = rep.verdicts[REFLEXIVE].witness[0];
    // 反射律は (a, a) の白丸だけ
    let (f, o, l) = witness_marks(&rep, REFLEXIVE);
    assert!(f.is_empty() && l.is_empty());
    assert_eq!(o, vec![[a, a]]);
    // 対称律は (a, b) の塗った丸・(b, a) の白丸と、2 点を結ぶ y = x への垂線
    assert_eq!(rep.verdicts[SYMMETRIC].grade, Grade::Refuted);
    let w = rep.verdicts[SYMMETRIC].witness;
    let (f, o, l) = witness_marks(&rep, SYMMETRIC);
    assert_eq!(f, vec![[w[0], w[1]]]);
    assert_eq!(o, vec![[w[1], w[0]]]);
    assert_eq!(l, vec![vec![[w[0], w[1]], [w[1], w[0]]]]);
}

/// ∃ のある関係（合成 S ∘ R。RL4）: ∃ を消してから判定する。正確に消せれば判定し、等分点の近似なら近似の原子は決めない（誤りにしない）
#[test]
fn composed_relations_are_judged() {
    let params = Params::new();
    // |x − y| ≤ 1 の R ∘ R は |x − y| ≤ 2（1 次の不等式だけなので正確）: 反射・対称は ✓ か反例なし、推移は ✗
    let _d = install(Defs::parse("R= ⦃(x,y)∣abs(x-y)<=1⦄\nT=R∘R", &params));
    let t = relation::of("T").expect("T が関係にならない");
    let rep = judge::judge_within(&t, &params, VIEW, 1e6);
    assert_eq!(rep.verdicts[TRANSITIVE].grade, Grade::Refuted, "{:?}", rep.verdicts[TRANSITIVE]);
    let w = rep.verdicts[TRANSITIVE].witness;
    assert!((w[0] - w[2]).abs() > 2.0, "|a − c| ≤ 2 の点を反例にした: {w:?}");
    assert!(matches!(rep.verdicts[SYMMETRIC].grade, Grade::Proved | Grade::NoCounterexample));
    // 円板の R ∘ R（中間の点について 2 次。等分点の近似になりうる）: 誤りにならず、✗ を出すなら確かな点だけ
    let _d = install(Defs::parse("R= ⦃(x,y)∣x^(2)+y^(2)<=1⦄\nT=R∘R", &params));
    let t = relation::of("T").expect("T が関係にならない");
    let rep = judge::judge_within(&t, &params, VIEW, 1e6);
    for v in rep.verdicts {
        assert_ne!(v.grade, Grade::Proved, "近似の ∃ から ✓ を出した");
    }
    let s = show(Some("T"), Some(Spec { mode: 2, witness: -1, view: VIEW }), "R= ⦃(x,y)∣x^(2)+y^(2)<=1⦄\nT=R∘R", &params, true);
    assert_eq!(s.info.len(), 93);
}
