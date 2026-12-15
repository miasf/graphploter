//! 関係の判定の核（`docs/plan-relations.md` の RL5）: 3 値の所属・ファイバー・反例の探し方。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`、`\sim` は `∼`、`\iff` は `⇔`）で書く。
//! 期待は指示書の RL5 の表（範囲 [−5, 5]）。反例の点は手計算で確かめられる値（Wolfram でも確かめた）

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::judge::{
    self, Grade, Indicator, Report, Tri, ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE,
    SYMMETRIC, TRANSITIVE,
};
use graph_core::relation::{self, Relation};

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];
const NAMES: [&str; 10] = ["各 x に y", "y は 1 つまで", "単射", "全射", "反射", "非反射", "対称", "反対称", "推移", "完全"];

/// 定義を入れて関係を判定し（時間の上限は十分に大きく）、全部の ✗ の証拠を余白 10 倍の所属でもう一度確かめる
fn judged(defs: &str, name: &str) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    let rep = judge::judge_within(&r, &params, VIEW, 1e6);
    assert!(!rep.partial(), "{defs}: 途中まで（{} / {}）", rep.samples, rep.planned);
    recheck(&r, &rep);
    rep
}

fn grade(rep: &Report, k: usize) -> Grade {
    rep.verdicts[k].grade
}

fn expect(rep: &Report, defs: &str, list: &[(usize, Grade)]) {
    for &(k, g) in list {
        assert_eq!(grade(rep, k), g, "{defs}: {}（証拠 {:?}）", NAMES[k], rep.verdicts[k].witness);
    }
}

/// ✗ の証拠を、余白を 10 倍にした所属で確かめる（前提は入る・結論は性質どおり）
fn recheck(r: &Relation, rep: &Report) {
    let params = Params::new();
    let ind = Indicator::of(r, &params).unwrap().with_scale(rep.range.1 - rep.range.0);
    let plane = r.left.vars.len() == 2;
    let n = if plane { 2 } else { 1 };
    let t = |p: &[f64], q: &[f64]| ind.test_with_margin(p, q, 10.0);
    for (k, v) in rep.verdicts.iter().enumerate() {
        if v.grade != Grade::Refuted {
            continue;
        }
        let w = &v.witness;
        let pt = |i: usize| &w[i * n..(i + 1) * n];
        let ok = match k {
            AT_MOST_ONE => t(pt(0), pt(1)) == Tri::In && t(pt(0), pt(2)) == Tri::In && pt(1) != pt(2),
            INJECTIVE => t(pt(1), pt(0)) == Tri::In && t(pt(2), pt(0)) == Tri::In && pt(1) != pt(2),
            REFLEXIVE => t(pt(0), pt(0)) == Tri::Out,
            IRREFLEXIVE => t(pt(0), pt(0)) == Tri::In,
            SYMMETRIC => t(pt(0), pt(1)) == Tri::In && t(pt(1), pt(0)) == Tri::Out,
            ANTISYMMETRIC => t(pt(0), pt(1)) == Tri::In && t(pt(1), pt(0)) == Tri::In && pt(0) != pt(1),
            TRANSITIVE => t(pt(0), pt(1)) == Tri::In && t(pt(1), pt(2)) == Tri::In && t(pt(0), pt(2)) == Tri::Out,
            COMPLETE => t(pt(0), pt(1)) == Tri::Out && t(pt(1), pt(0)) == Tri::Out,
            _ => false,
        };
        assert!(ok, "{}: {} の証拠 {w:?} が余白 10 倍で確かめられない", r.name, NAMES[k]);
    }
}

use Grade::{NoCounterexample as NoCx, NotFound, Refuted};

#[test]
fn orders_on_the_line() {
    let le = "R= ⦃(x,y)∣x<=y⦄";
    let rep = judged(le, "R");
    assert_eq!((rep.range, rep.carrier), ((-5.0, 5.0), 0));
    expect(&rep, le, &[(REFLEXIVE, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, NoCx), (COMPLETE, NoCx), (SYMMETRIC, Refuted), (IRREFLEXIVE, Refuted)]);
    // 対称律の反例 a ≤ b、b ≤ a でない
    let w = rep.verdicts[SYMMETRIC].witness;
    assert!(w[0] < w[1], "{w:?}");
    // 写像の性質: y は 1 つではない（区間）・単射でない・全射の反例なし
    expect(&rep, le, &[(EACH_HAS, NoCx), (AT_MOST_ONE, Refuted), (INJECTIVE, Refuted), (SURJECTIVE, NoCx)]);
    let lt = "R= ⦃(x,y)∣x<y⦄";
    let rep = judged(lt, "R");
    expect(&rep, lt, &[(REFLEXIVE, Refuted), (IRREFLEXIVE, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, NoCx)]);
    // 反射律の反例は整数の点（g がちょうど 0 で、書かれた < どおり）
    assert_eq!(rep.verdicts[REFLEXIVE].witness[0], 0.0);
}

#[test]
fn congruence_modulo_integers() {
    let sim = "x∼y⇔x-y∈ℤ";
    let rep = judged(sim, "∼");
    expect(&rep, sim, &[(REFLEXIVE, NoCx), (SYMMETRIC, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, Refuted), (AT_MOST_ONE, Refuted)]);
    // 反対称律の反例は、差が 0 でない整数の 2 点
    let w = rep.verdicts[ANTISYMMETRIC].witness;
    let d = w[1] - w[0];
    assert!(d.abs() > 0.5 && (d - d.round()).abs() < 1e-9, "{w:?}");
    let w = rep.verdicts[AT_MOST_ONE].witness;
    assert!(((w[1] - w[0]) - (w[1] - w[0]).round()).abs() < 1e-9 && ((w[2] - w[0]) - (w[2] - w[0]).round()).abs() < 1e-9, "{w:?}");
}

#[test]
fn transitivity_counterexamples() {
    // |x − y| ≤ 1: a R b、b R c で |a − c| > 1
    let band = "R= ⦃(x,y)∣abs(x-y)<=1⦄";
    let rep = judged(band, "R");
    expect(&rep, band, &[(TRANSITIVE, Refuted), (REFLEXIVE, NoCx), (SYMMETRIC, NoCx)]);
    let [a, b, c, ..] = rep.verdicts[TRANSITIVE].witness;
    assert!((a - b).abs() <= 1.0 && (b - c).abs() <= 1.0 && (a - c).abs() > 1.0, "{a} {b} {c}");
    // xy ≥ 0: 反例は b = 0 を通る（(1, 0) と (0, −1) は境目の上。特別な点の規則が無いと見つからない）
    let sign = "R= ⦃(x,y)∣x*y>=0⦄";
    let rep = judged(sign, "R");
    expect(&rep, sign, &[(TRANSITIVE, Refuted), (REFLEXIVE, NoCx), (SYMMETRIC, NoCx)]);
    let [a, b, c, ..] = rep.verdicts[TRANSITIVE].witness;
    assert_eq!(b, 0.0);
    assert!(a * b >= 0.0 && b * c >= 0.0 && a * c < 0.0, "{a} {b} {c}");
    assert_eq!((a, b), (1.0, 0.0));
}

#[test]
fn maps_on_the_line() {
    // y = x²: 写像（0・1 は反例なし）。単射でない（b で a = ±√b）。全射の相手は b < 0 で見つからない
    let sq = "R= ⦃(x,y)∣y=x^(2)⦄";
    let rep = judged(sq, "R");
    expect(&rep, sq, &[(EACH_HAS, NoCx), (AT_MOST_ONE, NoCx), (INJECTIVE, Refuted), (SURJECTIVE, NotFound)]);
    let [b, a1, a2, ..] = rep.verdicts[INJECTIVE].witness;
    assert!((a1 + a2).abs() < 1e-9 && (a1 * a1 - b).abs() < 1e-9 && b > 0.0, "{b} {a1} {a2}");
    assert!(rep.verdicts[SURJECTIVE].witness[0] < 0.0);
    // 範囲の外の y = x²（|x| > √5）も、終域が全体なので範囲の外を探して見つかる（0 は反例なし）
    // y = 10x: 全射の反例なし。各 x の y は範囲の外（x = 3 で y = 30）でも見つかる
    let ten = "R= ⦃(x,y)∣y=10x⦄";
    let rep = judged(ten, "R");
    expect(&rep, ten, &[(SURJECTIVE, NoCx), (EACH_HAS, NoCx), (AT_MOST_ONE, NoCx), (INJECTIVE, NoCx)]);
    // 単位円: y は 1 つまでの反例（a で b = ±√(1 − a²)）。|a| > 1 では y が見つからない
    let circle = "R= ⦃(x,y)∣x^(2)+y^(2)=1⦄";
    let rep = judged(circle, "R");
    expect(&rep, circle, &[(AT_MOST_ONE, Refuted), (EACH_HAS, NotFound)]);
    let [a, b1, b2, ..] = rep.verdicts[AT_MOST_ONE].witness;
    assert!((a * a + b1 * b1 - 1.0).abs() < 1e-9 && (a * a + b2 * b2 - 1.0).abs() < 1e-9 && (b1 - b2).abs() > 1e-6, "{a} {b1} {b2}");
    assert!(rep.verdicts[EACH_HAS].witness[0].abs() > 1.0);
}

#[test]
fn thick_relation_written_as_an_equation() {
    // ⌊x⌋ = ⌊y⌋（等式で書いた太い関係。勾配が 0 の所）: 反射・対称・推移は反例なし。反対称・y は 1 つまでは ✗
    let fl = "R= ⦃(x,y)∣floor(x)=floor(y)⦄";
    let rep = judged(fl, "R");
    expect(&rep, fl, &[(REFLEXIVE, NoCx), (SYMMETRIC, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, Refuted), (AT_MOST_ONE, Refuted)]);
}

#[test]
fn order_on_the_plane() {
    let order = "(x,y)≼(u,v)⇔x<=u∧y<=v";
    let rep = judged(order, "≼");
    assert_eq!(rep.carrier, 1);
    expect(&rep, order, &[(REFLEXIVE, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, NoCx), (COMPLETE, Refuted), (SYMMETRIC, Refuted)]);
    // 比べられない 2 点（片方の座標が大きく、もう片方が小さい）
    let [x1, y1, x2, y2, ..] = rep.verdicts[COMPLETE].witness;
    assert!((x1 - x2) * (y1 - y2) < 0.0, "{:?}", rep.verdicts[COMPLETE].witness);
    // 写像の性質（不等式だけの関係なので、格子の上で調べる）
    expect(&rep, order, &[(EACH_HAS, NoCx), (AT_MOST_ONE, Refuted), (INJECTIVE, Refuted), (SURJECTIVE, NoCx)]);
    // 等式のある平面の関係は、写像の性質を判定しない（格 0）。同値関係の性質は格子の点で調べる
    let circles = "(x,y)∼(u,v)⇔x^(2)+y^(2)=u^(2)+v^(2)";
    let rep = judged(circles, "∼");
    expect(&rep, circles, &[(EACH_HAS, Grade::Unknown), (INJECTIVE, Grade::Unknown), (REFLEXIVE, NoCx), (SYMMETRIC, NoCx), (TRANSITIVE, NoCx), (ANTISYMMETRIC, Refuted)]);
}

#[test]
fn plane_partners_outside_the_range() {
    // 相手が範囲の外にだけある: 各 p の相手 u ≥ x + 20 も、各 q の相手 x ≤ u − 20 も、範囲の外まで探して見つかる
    let shift = "(x,y)≺(u,v)⇔u>=x+20∧v>=y";
    let rep = judged(shift, "≺");
    expect(&rep, shift, &[(EACH_HAS, NoCx), (SURJECTIVE, NoCx), (REFLEXIVE, Refuted), (IRREFLEXIVE, NoCx)]);
    // 相手がどこにも無い p（x ≤ 0 なら u² + v² < x の (u, v) は無い）: 範囲の外まで探しても見つからない
    let none = "(x,y)∼(u,v)⇔u^(2)+v^(2)<x";
    let rep = judged(none, "∼");
    expect(&rep, none, &[(EACH_HAS, NotFound)]);
    assert!(rep.verdicts[EACH_HAS].witness[0] <= 0.0, "{:?}", rep.verdicts[EACH_HAS].witness);
}

#[test]
fn no_false_counterexamples() {
    // y = x + 10⁻⁷: (a, a) は曲線のすぐ近くだが入らない。境目なので、反射・非反射のどちらにも ✗ を出さない
    let near = "R= ⦃(x,y)∣y=x+0.0000001⦄";
    let rep = judged(near, "R");
    assert_ne!(grade(&rep, IRREFLEXIVE), Refuted);
    assert_ne!(grade(&rep, REFLEXIVE), Refuted);
    // y = x: 反射は反例なし、非反射は ✗、対称・推移は反例なし
    let id = "R= ⦃(x,y)∣y=x⦄";
    let rep = judged(id, "R");
    expect(&rep, id, &[(REFLEXIVE, NoCx), (IRREFLEXIVE, Refuted), (SYMMETRIC, NoCx), (TRANSITIVE, NoCx), (AT_MOST_ONE, NoCx), (INJECTIVE, NoCx)]);
    // tan y = x: 極（tan の跳び）で符号が変わる所を根にしない。y は 1 つまでの反例は y の差が π の倍数
    let tan = "R= ⦃(x,y)∣tan(y)=x⦄";
    let rep = judged(tan, "R");
    let [a, b1, b2, ..] = rep.verdicts[AT_MOST_ONE].witness;
    assert_eq!(grade(&rep, AT_MOST_ONE), Refuted);
    assert!((b1.tan() - a).abs() < 1e-9 && (b2.tan() - a).abs() < 1e-9, "{a} {b1} {b2}");
}

#[test]
fn carriers_and_approximations() {
    // 台つき: 定義域 [0, 2]・終域 ℝ。左右の台が違うので関係の性質（4〜9）は判定しない
    let f = "f= ⦃(x,y)∣((x,y)∈[0,2]×[-∞,∞])∧(y=x^(2))⦄";
    let rep = judged(f, "f");
    assert_eq!(rep.range, (0.0, 2.0));
    expect(&rep, f, &[(EACH_HAS, NoCx), (AT_MOST_ONE, NoCx), (INJECTIVE, NoCx), (SURJECTIVE, NotFound)]);
    for k in REFLEXIVE..=COMPLETE {
        assert_eq!(grade(&rep, k), Grade::Unknown, "{}", NAMES[k]);
    }
    // 整数の台 ℤ × ℤ の y = x + 1: 標本は整数だけ。反射 ✗・対称 ✗
    let z = "S= ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(y=x+1)⦄";
    let rep = judged(z, "S");
    expect(&rep, z, &[(REFLEXIVE, Refuted), (SYMMETRIC, Refuted), (AT_MOST_ONE, NoCx)]);
    assert!(rep.verdicts[SYMMETRIC].witness[..2].iter().all(|v| v.fract() == 0.0));
    // 近似（max の等分点）を使った条件は、どちらの向きにも決めないので、全部「判定できない」
    let approx = "A= ⦃(x,y)∣y<=@max(t,0,1) sin(x t)⦄";
    let rep = judged(approx, "A");
    for k in 0..10 {
        assert_eq!(grade(&rep, k), Grade::Unknown, "{}", NAMES[k]);
    }
}

#[test]
fn report_layout() {
    let rep = judged("R= ⦃(x,y)∣x<y⦄", "R");
    let flat = rep.flatten();
    assert_eq!(flat.len(), 90);
    assert_eq!(flat[..3], [0.0, -5.0, 5.0]);
    // 反射律（4）の格は 2（反例あり）
    assert_eq!(flat[5 + 4 * 8], 2.0);
    assert_eq!(flat[87], rep.planned as f64);
    // 要素の次元（左, 右）。実数の台は 1（FN1）
    assert_eq!(flat[88..], [1.0, 1.0]);
}

/// 時間（指示書: 表の 1 つの関係で 50 ms 以内。`cargo test --release --features timing` で流す）
#[cfg(feature = "timing")]
#[test]
fn judging_time() {
    let cases = [
        ("R= ⦃(x,y)∣x<=y⦄", "R"),
        ("R= ⦃(x,y)∣x<y⦄", "R"),
        ("x∼y⇔x-y∈ℤ", "∼"),
        ("R= ⦃(x,y)∣abs(x-y)<=1⦄", "R"),
        ("R= ⦃(x,y)∣x*y>=0⦄", "R"),
        ("R= ⦃(x,y)∣y=x^(2)⦄", "R"),
        ("R= ⦃(x,y)∣y=10x⦄", "R"),
        ("R= ⦃(x,y)∣x^(2)+y^(2)=1⦄", "R"),
        ("R= ⦃(x,y)∣floor(x)=floor(y)⦄", "R"),
        ("(x,y)≼(u,v)⇔x<=u∧y<=v", "≼"),
    ];
    let mut slow = Vec::new();
    for (defs, name) in cases {
        let params = Params::new();
        let _d = install(Defs::parse(defs, &params));
        let r = relation::of(name).unwrap();
        // 1 回目は準備（式の組み立て）を含むので、2 回目を測る
        let _ = judge::judge_within(&r, &params, VIEW, 1e6);
        let t0 = std::time::Instant::now();
        let rep = judge::judge(&r, &params, VIEW);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("{defs}: {ms:.1} ms（{} / {}）", rep.samples, rep.planned);
        if rep.partial() || ms >= 50.0 {
            slow.push(format!("{defs}: {ms:.1} ms（{} / {}）", rep.samples, rep.planned));
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
