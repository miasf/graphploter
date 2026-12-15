//! 式の形で確かめる（`docs/plan-relations.md` の RL6）: 標本の判定（RL5）に重ねる ✓ と、その理由の番号（2.7）。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`、`\sim` は `∼`、`\iff` は `⇔`、矢印の書き方は `@arrow`）で書く。範囲は [−5, 5]

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::judge::prove::{self, Proofs, BY_KERNEL, BY_ORDER, BY_RANK, BY_SUBSTITUTION, BY_VALUE};
use graph_core::relation::judge::{
    self, Grade, Report, Verdict, ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC,
    TRANSITIVE,
};
use graph_core::relation::{self, Relation};

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];
const NAMES: [&str; 10] = ["各 x に y", "y は 1 つまで", "単射", "全射", "反射", "非反射", "対称", "反対称", "推移", "完全"];

/// 定義を入れて、式の形の ✓ を重ねた判定をする（時間の上限は十分に大きく）
fn judged(defs: &str, name: &str) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    let rep = judge::judge_proved_within(&r, &params, VIEW, 1e6);
    assert!(!rep.partial(), "{defs}: 途中まで（{} / {}）", rep.samples, rep.planned);
    assert!(rep.rejected.is_empty(), "{defs}: 照らし合わせで取り消した ✓ がある: {:?}", rep.rejected);
    rep
}

/// 式の形の結果だけ
fn proofs(defs: &str, name: &str) -> Proofs {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    prove::prove(&r, &params)
}

/// (性質, 格, 理由)。理由 0 は「問わない」（RL5 の格のまま）
fn expect(rep: &Report, defs: &str, list: &[(usize, Grade, u8)]) {
    for &(k, g, reason) in list {
        let v = rep.verdicts[k];
        assert_eq!(v.grade, g, "{defs}: {}（理由 {}・証拠 {:?}）", NAMES[k], v.reason, v.witness);
        if g == Grade::Proved || reason != 0 {
            assert_eq!(v.reason, reason, "{defs}: {} の理由", NAMES[k]);
        }
    }
}

use Grade::{NoCounterexample as NoCx, NotFound, Proved, Refuted, Unknown};

#[test]
fn pulled_back_orders() {
    // x ≤ y: 反射・推移 ✓（理由 4）。反対称・完全は標本のまま（反例なし）、対称・非反射は ✗
    let le = "R= ⦃(x,y)∣x<=y⦄";
    let rep = judged(le, "R");
    expect(&rep, le, &[(REFLEXIVE, Proved, BY_ORDER), (TRANSITIVE, Proved, BY_ORDER), (ANTISYMMETRIC, NoCx, 0), (COMPLETE, NoCx, 0), (SYMMETRIC, Refuted, 0), (IRREFLEXIVE, Refuted, 0)]);
    // x < y: 非反射・推移 ✓（理由 4）
    let lt = "R= ⦃(x,y)∣x<y⦄";
    let rep = judged(lt, "R");
    expect(&rep, lt, &[(IRREFLEXIVE, Proved, BY_ORDER), (TRANSITIVE, Proved, BY_ORDER), (REFLEXIVE, Refuted, 0)]);
    // 向きが逆（y ≥ x と同じ x ≥ y）・式で引き戻した順序 eˣ ≤ eʸ・⌊x⌋ ≤ ⌊y⌋
    for src in ["R= ⦃(x,y)∣x>=y⦄", "R= ⦃(x,y)∣exp(x)<=exp(y)⦄", "R= ⦃(x,y)∣floor(x)<=floor(y)⦄", "R= ⦃(x,y)∣2x+1<=2y+1⦄"] {
        let rep = judged(src, "R");
        expect(&rep, src, &[(REFLEXIVE, Proved, BY_ORDER), (TRANSITIVE, Proved, BY_ORDER)]);
    }
    // 平面の順序 x ≤ u ∧ y ≤ v: 反射・推移 ✓（理由 4）、完全は ✗ のまま
    let order = "(x,y)≼(u,v)⇔x<=u∧y<=v";
    let rep = judged(order, "≼");
    expect(&rep, order, &[(REFLEXIVE, Proved, BY_ORDER), (TRANSITIVE, Proved, BY_ORDER), (ANTISYMMETRIC, NoCx, 0), (COMPLETE, Refuted, 0)]);
}

#[test]
fn kernels_are_equivalences() {
    for (defs, name) in [
        ("x∼y⇔x-y∈ℤ", "∼"),
        ("R= ⦃(x,y)∣floor(x)=floor(y)⦄", "R"),
        ("R= ⦃(x,y)∣x^(2)=y^(2)⦄", "R"),
        ("R= ⦃(x,y)∣sin(x)=sin(y)⦄", "R"),
        // 等式を片側にまとめた形（g(a, b) + g(b, c) = g(a, c) で見つける）
        ("R= ⦃(x,y)∣x-y=0⦄", "R"),
        ("R= ⦃(x,y)∣(x-y)/2∈ℤ⦄", "R"),
        // 平面: 原点からの距離が同じ
        ("(x,y)∼(u,v)⇔x^(2)+y^(2)=u^(2)+v^(2)", "∼"),
    ] {
        let rep = judged(defs, name);
        expect(&rep, defs, &[(REFLEXIVE, Proved, BY_KERNEL), (SYMMETRIC, Proved, BY_KERNEL), (TRANSITIVE, Proved, BY_KERNEL)]);
        // 反対称律は証明しない（標本のまま。x − y = 0 は等しい関係なので反例は無い）
        assert_ne!(rep.verdicts[ANTISYMMETRIC].grade, Proved, "{defs}");
        if !defs.contains("x-y=0") {
            assert_eq!(rep.verdicts[ANTISYMMETRIC].grade, Refuted, "{defs}");
        }
        assert!(proofs(defs, name).kernel.is_some(), "{defs}: 核の u が無い");
    }
    // 核の u（QT0 に渡す）: x − y ∈ ℤ は (x, ∈ℤ)
    let k = proofs("x∼y⇔x-y∈ℤ", "∼").kernel.unwrap();
    assert_eq!(k.len(), 1);
    assert!(k[0].1);
    assert_eq!(k[0].0, graph_core::parser::Expr::Var("x".into()));
}

#[test]
fn substitution_and_swap() {
    // |x − y| ≤ 1: 反射 ✓・対称 ✓（理由 2）。推移は RL5 の ✗ のまま
    let band = "R= ⦃(x,y)∣abs(x-y)<=1⦄";
    let rep = judged(band, "R");
    expect(&rep, band, &[(REFLEXIVE, Proved, BY_SUBSTITUTION), (SYMMETRIC, Proved, BY_SUBSTITUTION), (TRANSITIVE, Refuted, 0)]);
    // xy ≥ 0: 対称 ✓（積の順は正規化でそろう）。反射は x² ≥ 0 が定数でないので標本のまま
    let sign = "R= ⦃(x,y)∣x*y>=0⦄";
    let rep = judged(sign, "R");
    expect(&rep, sign, &[(SYMMETRIC, Proved, BY_SUBSTITUTION), (REFLEXIVE, NoCx, 0), (TRANSITIVE, Refuted, 0)]);
    // x ≠ y: 非反射 ✓・対称 ✓。(x − y)² + 1 > 0 は対称 ✓（2 乗を開いてそろえる）
    let ne = "R= ⦃(x,y)∣x≠y⦄";
    let rep = judged(ne, "R");
    expect(&rep, ne, &[(IRREFLEXIVE, Proved, BY_SUBSTITUTION), (SYMMETRIC, Proved, BY_SUBSTITUTION)]);
    let sq = "R= ⦃(x,y)∣(x-y)^(2)<=4⦄";
    let rep = judged(sq, "R");
    expect(&rep, sq, &[(REFLEXIVE, Proved, BY_SUBSTITUTION), (SYMMETRIC, Proved, BY_SUBSTITUTION), (TRANSITIVE, Refuted, 0)]);
    // 「または」: x ≤ y − 1 ∨ y ≤ x − 1（|x − y| ≥ 1）は非反射 ✓（どのかたまりも (a, a) で成り立たない）
    let or = "R= ⦃(x,y)∣x<=y-1∨y<=x-1⦄";
    let rep = judged(or, "R");
    expect(&rep, or, &[(IRREFLEXIVE, Proved, BY_SUBSTITUTION), (REFLEXIVE, Refuted, 0)]);
}

#[test]
fn domains_are_respected() {
    // ln x = ln y: 対称・推移 ✓（左右が同じ式の形）。x ≤ 0 で定義されないので、反射は ✓ にせず標本の ✗
    let ln = "R= ⦃(x,y)∣ln(x)=ln(y)⦄";
    let rep = judged(ln, "R");
    expect(&rep, ln, &[(SYMMETRIC, Proved, BY_KERNEL), (TRANSITIVE, Proved, BY_KERNEL), (REFLEXIVE, Refuted, 0)]);
    // √y を足して引いた式: 式としては x² − y² だが、y < 0 で定義されないので、対称・推移・反射のどれも ✓ にしない
    // （(−1, 1) は入るが (1, −1) は入らない）
    let trap = "R= ⦃(x,y)∣x^(2)+sqrt(y)=y^(2)+sqrt(y)⦄";
    let rep = judged(trap, "R");
    for k in [REFLEXIVE, SYMMETRIC, TRANSITIVE] {
        assert_ne!(rep.verdicts[k].grade, Proved, "{trap}: {}", NAMES[k]);
    }
    // x/x ≤ y/y: 正規化すると 1 ≤ 1 だが、0 で定義されないので反射を ✓ にしない
    let div = "R= ⦃(x,y)∣x/x<=y/y⦄";
    let rep = judged(div, "R");
    assert_ne!(rep.verdicts[REFLEXIVE].grade, Proved, "{div}");
    // 左右の台が違えば、関係の性質は調べない
    let f = "f= ⦃(x,y)∣((x,y)∈[0,2]×[-∞,∞])∧(y=x)⦄";
    let rep = judged(f, "f");
    for k in REFLEXIVE..=COMPLETE {
        assert_eq!(rep.verdicts[k].grade, Unknown, "{f}: {}", NAMES[k]);
    }
}

#[test]
fn values_given_by_expressions() {
    // 矢印の書き方の y = x²（ℝ → ℝ）: 0・1 が ✓（理由 5）。単射は ✗、全射は見つからない（標本のまま）
    let sq = "@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄";
    let rep = judged(sq, "f");
    expect(&rep, sq, &[(EACH_HAS, Proved, BY_VALUE), (AT_MOST_ONE, Proved, BY_VALUE), (INJECTIVE, Refuted, 0), (SURJECTIVE, NotFound, 0)]);
    // y = 1/x（ℝ → ℝ）: 0 は ✓ にならず、標本の「見つからない」（x = 0）。1 は ✓
    let inv = "@arrow g= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=1/x)⦄";
    let rep = judged(inv, "g");
    expect(&rep, inv, &[(EACH_HAS, NotFound, 0), (AT_MOST_ONE, Proved, BY_VALUE)]);
    assert_eq!(rep.verdicts[EACH_HAS].witness[0], 0.0);
    // 有界な定義域では区間の計算で終域に入ることを確かめる: [−2, 2] → [0, ∞) の x² は 0 ✓、[−2, 2] → [0, 1] は ✓ にしない
    let ok = "@arrow h= ⦃(x,y)∣((x,y)∈[-2,2]×[0,∞))∧(y=x^(2))⦄";
    let rep = judged(ok, "h");
    expect(&rep, ok, &[(EACH_HAS, Proved, BY_VALUE), (AT_MOST_ONE, Proved, BY_VALUE)]);
    let small = "@arrow k= ⦃(x,y)∣((x,y)∈[-2,2]×[0,1])∧(y=x^(2))⦄";
    let rep = judged(small, "k");
    assert_ne!(rep.verdicts[EACH_HAS].grade, Proved, "{small}");
    assert_eq!(rep.verdicts[AT_MOST_ONE].grade, Proved, "{small}");
    // 集合で書いた y = 式 も同じ。等式を解く形（x = y³ など）は ✓ にしない
    let set = "R= ⦃(x,y)∣y=sin(x)⦄";
    let rep = judged(set, "R");
    expect(&rep, set, &[(EACH_HAS, Proved, BY_VALUE), (AT_MOST_ONE, Proved, BY_VALUE)]);
    let solve = "R= ⦃(x,y)∣x=y^(3)⦄";
    let p = proofs(solve, "R");
    assert!(p.verdicts[EACH_HAS].is_none() && p.verdicts[AT_MOST_ONE].is_none(), "{solve}");
}

#[test]
fn ranks_of_linear_maps() {
    // y = 3x: 単射・全射 ✓（理由 6）
    let three = "@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=3x)⦄";
    let rep = judged(three, "f");
    expect(&rep, three, &[(INJECTIVE, Proved, BY_RANK), (SURJECTIVE, Proved, BY_RANK), (EACH_HAS, Proved, BY_VALUE)]);
    // 平面の (x + y, x − y): 階数 2 で単射・全射 ✓。各点に値 ✓
    let full = "@arrow F= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+y∧v=x-y)⦄";
    let rep = judged(full, "F");
    expect(&rep, full, &[(INJECTIVE, Proved, BY_RANK), (SURJECTIVE, Proved, BY_RANK), (EACH_HAS, Proved, BY_VALUE), (AT_MOST_ONE, Proved, BY_VALUE)]);
    // (x + 2y, 2x + 4y): 階数 1。単射 ✗（核の向きの 2 点が同じ点に写る）・全射 ✗（像の直線の外の点）
    let low = "@arrow G= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+2y∧v=2x+4y)⦄";
    let rep = judged(low, "G");
    expect(&rep, low, &[(INJECTIVE, Refuted, BY_RANK), (SURJECTIVE, Refuted, BY_RANK)]);
    let w = rep.verdicts[INJECTIVE].witness;
    let map = |x: f64, y: f64| (x + 2.0 * y, 2.0 * x + 4.0 * y);
    assert_eq!(map(w[2], w[3]), (w[0], w[1]));
    assert_eq!(map(w[4], w[5]), (w[0], w[1]));
    assert!((w[2], w[3]) != (w[4], w[5]), "{w:?}");
    // 像の直線 v = 2w の外
    let b = rep.verdicts[SURJECTIVE].witness;
    assert!((b[1] - 2.0 * b[0]).abs() > 0.1, "{b:?}");
    // 定数の項がある・1 次でない成分は、階数を使わない
    for src in [
        "@arrow H= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+1∧v=y)⦄",
        "@arrow K= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x^(2)-y^(2)∧v=2x*y)⦄",
    ] {
        let name = &src[7..8];
        let p = proofs(src, name);
        assert!(p.verdicts[INJECTIVE].is_none() && p.verdicts[SURJECTIVE].is_none(), "{src}");
    }
}

#[test]
fn wrong_proofs_are_withdrawn() {
    // わざと間違った ✓（x ≤ y が対称・x < y が反射）を返す入口: 標本の反例と照らし合わせて格 0 に落とし、記録する
    let params = Params::new();
    let _d = install(Defs::parse("R= ⦃(x,y)∣x<=y⦄", &params));
    let r = relation::of("R").unwrap();
    let wrong = |_: &Relation, _: &Params| {
        let mut p = Proofs::default();
        p.verdicts[SYMMETRIC] = Some(Verdict { grade: Proved, reason: BY_SUBSTITUTION, witness: [0.0; 6] });
        p.verdicts[IRREFLEXIVE] = Some(Verdict { grade: Proved, reason: BY_ORDER, witness: [0.0; 6] });
        // 正しい ✓ はそのまま
        p.verdicts[TRANSITIVE] = Some(Verdict { grade: Proved, reason: BY_ORDER, witness: [0.0; 6] });
        p
    };
    let rep = judge::judge_with_proofs(&r, &params, VIEW, 1e6, &wrong);
    assert_eq!(rep.verdicts[SYMMETRIC].grade, Unknown);
    assert_eq!(rep.verdicts[IRREFLEXIVE].grade, Unknown);
    assert_eq!(rep.verdicts[TRANSITIVE].grade, Proved);
    assert_eq!(rep.rejected.len(), 2, "{:?}", rep.rejected);
    assert!(rep.rejected[0].contains("対称律") || rep.rejected[1].contains("対称律"), "{:?}", rep.rejected);
}

#[test]
fn sample_only_entry_is_unchanged() {
    // RL5 の入口（judge_within）は標本だけ: x ≤ y の反射は「反例なし」のまま
    let params = Params::new();
    let _d = install(Defs::parse("R= ⦃(x,y)∣x<=y⦄", &params));
    let r = relation::of("R").unwrap();
    let rep = judge::judge_within(&r, &params, VIEW, 1e6);
    assert_eq!(rep.verdicts[REFLEXIVE].grade, NoCx);
    assert_eq!(rep.verdicts[REFLEXIVE].reason, 0);
}

/// 時間: 式の形の確かめは判定の 50 ms の中の小さな部分（1 つの関係で 5 ms 以内。`--features timing` で流す）
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト（--features timing で流す）")]
#[test]
fn proving_time() {
    let cases = [
        ("R= ⦃(x,y)∣x<=y⦄", "R"),
        ("x∼y⇔x-y∈ℤ", "∼"),
        ("R= ⦃(x,y)∣abs(x-y)<=1⦄", "R"),
        ("R= ⦃(x,y)∣floor(x)=floor(y)⦄", "R"),
        ("R= ⦃(x,y)∣(x-y)^(2)<=4⦄", "R"),
        ("(x,y)∼(u,v)⇔x^(2)+y^(2)=u^(2)+v^(2)", "∼"),
        ("@arrow G= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+2y∧v=2x+4y)⦄", "G"),
    ];
    let mut slow = Vec::new();
    for (defs, name) in cases {
        let params = Params::new();
        let _d = install(Defs::parse(defs, &params));
        let r = relation::of(name).unwrap();
        let _ = prove::prove(&r, &params);
        let t0 = std::time::Instant::now();
        let _ = prove::prove(&r, &params);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("{defs}: {ms:.2} ms");
        if ms >= 5.0 {
            slow.push(format!("{defs}: {ms:.2} ms"));
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
