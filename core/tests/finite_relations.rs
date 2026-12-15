//! 有限集合の定義・数え上げ・厳密な判定（`docs/plan-relations.md` の FN0。文書 13）。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`A=\{1,2,3\}` は `A=⦃1,2,3⦄`、`\{1,\dots,12\}` は 12 個を並べたもの、
//! `a\mid b` は `a∣b`、`a\equiv b\pmod 3` は `mod((a)-(b),3)=0`）

use graph_core::equation::{compile_with, eval_constant, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{def_line, install, kind_label, Defs};
use graph_core::relation::judge::{
    self, Grade, Report, ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE,
};
use graph_core::parser::{Expr, SetE};
use graph_core::relation::{self, enumerate};
use graph_core::{definitions, plot, MeshResult};

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];

/// `A=⦃1,2,…,n⦄`（latex.ts が `A=\{1,\dots,n\}` を広げた形）
fn upto(name: &str, n: usize) -> String {
    format!("{name}=⦃{}⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

/// 画面と同じ入口で描く（3D か 2D）
fn run(src: &str, defs: &str, flat: bool) -> Result<MeshResult, String> {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        24,
        "t",
        &[0.0, 5.0],
        "",
        &[],
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        flat,
        1,
        false,
        0,
    )
    .map_err(|_| format!("{src} が描けない"))
}

/// 描いた結果（頂点のビット・三角形・種類）。描けなければ None
fn drawn(src: &str, defs: &str, flat: bool) -> Option<(Vec<u32>, Vec<u32>, String)> {
    // 誤りの行は描かない（plot は誤りを console に出すので、ネイティブでは呼べない）
    described(src, defs, flat).ok()?;
    run(src, defs, flat).ok().map(|m| (m.positions().iter().map(|v| v.to_bits()).collect(), m.indices(), m.kind()))
}

/// 定数の値（ビット）。誤りなら誤りの文
fn value(src: &str, defs: &str) -> Result<u64, String> {
    let _d = install(Defs::parse(defs, &Params::new()));
    eval_constant(src).map(f64::to_bits)
}

/// 描く前の形（説明・定義の行の名前）
fn described(src: &str, defs: &str, flat: bool) -> Result<(Option<String>, Option<String>, Plot), String> {
    let _d = install(Defs::parse(defs, &Params::new()));
    let mut space = Space::standard();
    space.flat_slice = flat;
    compile_with(src, &Params::new(), &space).map(|p| (kind_label(), def_line(), p))
}

/// 集合の定義の行が描く有限集合の点
fn members(src: &str, defs: &str) -> Vec<[f64; 3]> {
    match described(src, defs, true) {
        Ok((_, _, Plot::Points { points, .. })) => points,
        Ok((_, _, p)) => panic!("{src}: 点にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

fn judged(defs: &str, name: &str) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    judge::judge_within(&r, &params, VIEW, 1e6)
}

fn expect(rep: &Report, list: &[(usize, Grade)]) {
    const NAMES: [&str; 10] = ["各 x に y", "y は 1 つまで", "単射", "全射", "反射", "非反射", "対称", "反対称", "推移", "完全"];
    for &(k, g) in list {
        assert_eq!(rep.verdicts[k].grade, g, "{}（証拠 {:?}）", NAMES[k], rep.verdicts[k].witness);
        if g == Grade::Proved {
            assert_eq!(rep.verdicts[k].reason, 1, "{}: 理由は全数", NAMES[k]);
        }
    }
}

use Grade::{Proved, Refuted, Unknown};

/// D2（ベクトルを優先）: 波括弧の並びの定義の行と、その名前の式の中の使い方が、丸括弧の組で書いたときとビットまで同じ
#[test]
fn brace_lists_stay_vectors() {
    let cases: [(&str, &str, &[&str]); 4] = [
        ("{vec_b} =⦃1,2,3⦄", "{vec_b} =(1,2,3)", &["{vec_b} + t (0, 1, 1)", "abs({vec_b})", "2 {vec_b}", "{vec_b}_2 + {vec_b}_(3)", "{vec_b}", "z = abs({vec_b}) x"]),
        ("A=⦃1,2,3⦄", "A=(1,2,3)", &["A", "abs(A)", "2A", "A_1 + A_(3)", "z = abs(A) + x", "A + t (1, 0, 0)"]),
        ("A=⦃1,2⦄", "A=(1,2)", &["A", "abs(A)", "A_2", "(x-A_1)^(2)+(y-A_2)^(2)=1"]),
        ("v=⦃1,2,3⦄", "v=(1,2,3)", &["v", "z = x"]),
    ];
    for (brace, paren, uses) in cases {
        for flat in [false, true] {
            assert_eq!(drawn(brace, brace, flat), drawn(paren, paren, flat), "{brace}（2D: {flat}）");
            assert_eq!(described(brace, brace, flat).map(|d| (d.0, d.1)), described(paren, paren, flat).map(|d| (d.0, d.1)), "{brace}");
            for u in uses {
                assert_eq!(drawn(u, brace, flat), drawn(u, paren, flat), "{u}（{brace}。2D: {flat}）");
            }
        }
        for u in uses {
            assert_eq!(value(u, brace), value(u, paren), "{u}（{brace}）");
        }
    }
    // 名前だけの行も、ベクトル（点）のまま
    assert!(drawn("A", "A=⦃1,2,3⦄", false).is_some_and(|d| d.2 == drawn("A", "A=(1,2,3)", false).unwrap().2));
}

/// 集合の位置でだけ有限集合: ∈ の右・直積・関係の台
#[test]
fn read_as_sets_only_where_sets_are_used() {
    let defs = "A=⦃1,2,3⦄";
    // {(a, b) ∈ A × A | a ≤ b} は点 6 個
    let p = members("⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄", defs);
    assert_eq!(p.len(), 6, "{p:?}");
    assert!(p.iter().all(|q| q[0] <= q[1] && q[2] == 0.0));
    // 同時に、ほかの行の |A| はベクトルの長さ（A=(1,2,3) と同じ）
    assert_eq!(value("abs(A)", defs), value("abs(A)", "A=(1,2,3)"));
    assert_eq!(f64::from_bits(value("abs(A)", defs).unwrap()), 14f64.sqrt());
    // 座標を使わない所属
    assert_eq!(described("2∈A", defs, true).unwrap().0.as_deref(), Some("成り立つ（真）"));
    assert_eq!(described("5∈A", defs, true).unwrap().0.as_deref(), Some("成り立たない（偽）"));
    // x ∈ A は直線 3 本（∈ の右の有限集合は前から）
    assert!(described("x∈A", defs, true).is_ok());
    // 丸括弧の組は集合の位置でも区間のまま
    let interval = |defs: &str| described("x∈(1,2)", defs, true).map(|d| d.2.kind_label());
    assert_eq!(interval(defs), interval(""));
    assert_eq!(interval("").unwrap(), "不等式の領域（2 本）");
    // 丸括弧で定義した組は、集合の位置では使えない（今までどおりの誤り）
    assert!(described("⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄", "A=(1,2,3)", true).is_err());
}

/// 組の行が何も描かない長さ（4 個以上）の並びは、説明が「有限集合（n 個）」の定義の行（描くものは丸括弧と同じく無い）
#[test]
fn long_lists_are_finite_set_rows() {
    let a12 = upto("A", 12);
    let paren = a12.replace('⦃', "(").replace('⦄', ")");
    // 丸括弧の 4 成分以上の組の定義は、図形の無い定義の行（誤りではない。FN0 の最初に確かめた今の動き）
    let (kind, def, plot) = described(&paren, &paren, true).unwrap();
    assert_eq!((kind, def.as_deref(), plot.kind_label()), (None, Some("A"), "図形なし".to_string()));
    for flat in [false, true] {
        let (a, b) = (drawn(&a12, &a12, flat).unwrap(), drawn(&paren, &paren, flat).unwrap());
        assert_eq!((&a.0, &a.1), (&b.0, &b.1), "描くものは同じ（無い）");
    }
    let (kind, def, plot) = described(&a12, &a12, true).unwrap();
    assert_eq!(kind.as_deref(), Some("有限集合（12 個）"));
    assert_eq!(def.as_deref(), Some("A"));
    assert!(matches!(plot, Plot::Multi(ref v) if v.is_empty()));
    assert_eq!(described("A=⦃1,1,2,3⦄", "A=⦃1,1,2,3⦄", false).unwrap().0.as_deref(), Some("有限集合（3 個）"));
    // 式の位置では、長さ 12 のベクトルのまま
    assert_eq!(value("abs(A)", &a12), value("abs(A)", &paren));
    // 数でない要素は、組の行のまま
    let kinds = |src: &str| described(src, src, true).map(|d| (d.0, d.1, d.2.kind_label()));
    assert_eq!(kinds("A=⦃1,2,a,4⦄"), kinds("A=(1,2,a,4)"));
}

#[test]
fn enumerate_carriers() {
    let defs = format!("{}\nB=⦃0,2⦄", upto("A", 12));
    let _d = install(Defs::parse(&defs, &Params::new()));
    let p = Params::new();
    let s = |src: &str| match graph_core::parser::parse_formula(src, &[]) {
        Ok(graph_core::parser::Formula::Set(s)) => s,
        other => panic!("{src}: {other:?}"),
    };
    let n = |name: &str| SetE::Named(name.into());
    let b = |x: SetE| Box::new(x);
    assert_eq!(enumerate(&SetE::Product(vec![n("A"), n("A")]), &p).unwrap().len(), 144);
    assert_eq!(enumerate(&SetE::Product(vec![n("A"), n("B")]), &p).unwrap()[..2], [vec![1.0, 0.0], vec![1.0, 2.0]]);
    assert_eq!(enumerate(&SetE::Inter(b(n("A")), b(n("B"))), &p).unwrap(), vec![vec![2.0]]);
    assert_eq!(enumerate(&SetE::Union(b(n("B")), b(s("⦃2,5⦄"))), &p).unwrap(), vec![vec![0.0], vec![2.0], vec![5.0]]);
    assert_eq!(enumerate(&SetE::Diff(b(n("A")), b(s("⦃1,2,3,4,5,6,7,8,9,10⦄"))), &p).unwrap(), vec![vec![11.0], vec![12.0]]);
    assert_eq!(enumerate(&s("⦃(1,2),(3,4),(1,2)⦄"), &p).unwrap(), vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
    let unit = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(1.0), lo_open: false, hi_open: false };
    assert!(enumerate(&unit, &p).is_none());
    assert!(enumerate(&s("⦃1,x⦄"), &p).is_none());
}

/// 整除（1〜12）: 点 35 個、反射・反対称・推移 ✓（全数）、完全 ✗ (2, 3) → 半順序
#[test]
fn divisibility_is_a_partial_order() {
    let def = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    let defs = format!("{}\n{def}", upto("A", 12));
    let p = members(def, &defs);
    assert_eq!(p.len(), 35);
    assert!(p.iter().all(|q| q[1] % q[0] == 0.0));
    let rep = judged(&defs, "R");
    assert_eq!((rep.carrier, rep.pairs, rep.samples, rep.planned), (2, 144, 12, 12));
    assert_eq!((rep.range, rep.right_range), ((1.0, 12.0), (1.0, 12.0)));
    expect(&rep, &[(REFLEXIVE, Proved), (ANTISYMMETRIC, Proved), (TRANSITIVE, Proved), (COMPLETE, Refuted), (SYMMETRIC, Refuted), (IRREFLEXIVE, Refuted)]);
    assert_eq!(rep.verdicts[COMPLETE].witness[..2], [2.0, 3.0]);
    assert_eq!(rep.verdicts[SYMMETRIC].witness[..2], [1.0, 2.0]);
    // 写像としての性質: 各 a に b はある（a 自身）、b は 1 つまでではない（1 ∣ 1, 1 ∣ 2）
    expect(&rep, &[(EACH_HAS, Proved), (AT_MOST_ONE, Refuted), (SURJECTIVE, Proved), (INJECTIVE, Refuted)]);
    assert_eq!(rep.verdicts[AT_MOST_ONE].witness[..3], [1.0, 1.0, 2.0]);
}

/// 合同（mod 3）: 反射・対称・推移 ✓ → 同値関係。反対称 ✗ (1, 4)
#[test]
fn congruence_is_an_equivalence() {
    let defs = format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(mod((a)-(b),3)=0)⦄", upto("A", 12));
    let rep = judged(&defs, "R");
    expect(&rep, &[(REFLEXIVE, Proved), (SYMMETRIC, Proved), (TRANSITIVE, Proved), (ANTISYMMETRIC, Refuted), (COMPLETE, Refuted)]);
    assert_eq!(rep.verdicts[ANTISYMMETRIC].witness[..2], [1.0, 4.0]);
}

/// 台が違う A × B（写像 ⌊a/2⌋）: 各 a に b が 1 つ、全射、単射でない。反射律などは判定しない
#[test]
fn maps_between_finite_sets() {
    let defs = "A=⦃1,2,3,4⦄\nB=⦃0,1,2⦄\nf= ⦃(a,b)∣((a,b)∈A×B)∧(b=floor(a/2))⦄";
    let rep = judged(defs, "f");
    // 床の中の割り算 ⌊a/2⌋ も正確に比べる
    expect(&rep, &[(EACH_HAS, Proved), (AT_MOST_ONE, Proved), (INJECTIVE, Refuted), (SURJECTIVE, Proved), (REFLEXIVE, Unknown), (TRANSITIVE, Unknown)]);
    assert_eq!(rep.verdicts[INJECTIVE].witness[..3], [1.0, 2.0, 3.0]);
    assert_eq!(rep.pairs, 12);
    // 割り算の無い形は正確に比べる: b = a − 1 は 4 に相手が無い（✗。全部の相手を調べたので「見つからない」でない）
    let defs = "A=⦃1,2,3,4⦄\nB=⦃0,1,2⦄\ng= ⦃(a,b)∣((a,b)∈A×B)∧(b=a-1)⦄";
    let rep = judged(defs, "g");
    expect(&rep, &[(EACH_HAS, Refuted), (AT_MOST_ONE, Proved), (INJECTIVE, Proved), (SURJECTIVE, Proved)]);
    assert_eq!(rep.verdicts[EACH_HAS].witness[0], 4.0);
}

/// 正確に比べられない要素（小数）は 3 値の所属。境目の組がある性質は ✓ にしない
#[test]
fn boundary_pairs_are_not_proved() {
    let defs = "A=⦃0.5,1.5,2.5⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄";
    let rep = judged(defs, "R");
    // a ≤ a は g = 0 ちょうどで境目（小数の点は特別な点でない）
    expect(&rep, &[(REFLEXIVE, Unknown), (ANTISYMMETRIC, Proved), (SYMMETRIC, Refuted)]);
    // 整数の点なら、式が正確でなくても（sin を含む）g = 0 ちょうどは不等号どおり
    let defs = "A=⦃1,2,3⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a+sin(0)<=b)⦄";
    let rep = judged(defs, "R");
    expect(&rep, &[(REFLEXIVE, Proved), (ANTISYMMETRIC, Proved), (TRANSITIVE, Proved), (COMPLETE, Proved)]);
}

/// 129 個以上は RL5 の標本（全数でない）
#[test]
fn large_carriers_use_samples() {
    let defs = format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄", upto("A", 129));
    let rep = judged(&defs, "R");
    assert_ne!(rep.carrier, 2);
}

/// 時間（指示書: 128 個の推移律の全数が 50 ms 以内。`cargo test --release --features timing`）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間の物差し（--features timing で流す）")]
fn full_check_time() {
    let defs = format!("{}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄", upto("A", 128));
    let params = Params::new();
    let _d = install(Defs::parse(&defs, &params));
    let r = relation::of("R").unwrap();
    let _ = judge::judge(&r, &params, VIEW);
    let t0 = std::time::Instant::now();
    let rep = judge::judge(&r, &params, VIEW);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    println!("整除（1〜128）: {ms:.1} ms");
    assert_eq!(rep.carrier, 2);
    assert_eq!(rep.verdicts[TRANSITIVE].grade, Proved);
    assert!(ms < 50.0, "{ms:.1} ms");
}

