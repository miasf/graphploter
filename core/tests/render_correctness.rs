//! 文書 22（`docs/plan-render-correctness.md`）のテスト。ステップ RCn のテストは `rcn_` で始める。
//!
//! RC1: 無限積が 0 に発散するとき、値の注・点ごとの積の注に理由の一言（利用者が決めた文）が入る
//! RC6: 閉集合（≤ の共通部分）の 3D の領域に「境界の一部を含みません」が付かない（稜線・角の三角形の型）
use graph_core::eval::Params;
use graph_core::{definitions, expand, plot, MeshResult};

const WHY: &str = "積の収束は 0 でない値に近づくことなので、0 に近づく積は発散と言います";

/// 値と、そのとき出た説明の注
fn value_and_notes(src: &str) -> (Result<f64, String>, String) {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    let v = graph_core::equation::eval_constant(src);
    (v, expand::notes().join(" "))
}

fn run_2d(src: &str, (lo, hi): (f64, f64)) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    plot(
        src, &[lo, hi, lo, hi, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn rc1_value_notes_say_why_zero_is_divergence() {
    for src in [
        "@prod(k,1,∞) (k ln(1+1/k))",
        "@prod(k,1,∞) (1-1/(k+1))",
        "@prodset(p; isprime (p)=1) (1-1/p)",
    ] {
        let (v, notes) = value_and_notes(src);
        assert_eq!(v, Ok(0.0), "{src}");
        assert!(notes.contains("Π は 0 に発散します") && notes.contains(WHY), "{src}: {notes}");
    }
}

#[test]
fn rc1_pointwise_note_says_why_once() {
    // x = ±√(k) の近くでなく、x² が大きいと項 1 − x²/k が 0 に向かう点が出る。理由は 1 回だけ
    let m = run_2d("y=@prod(k,1,∞) (1-x^(2)/k)", (-3.0, 3.0));
    let kind = m.kind();
    assert!(kind.contains("0 に発散") && kind.contains(WHY), "{kind}");
    assert_eq!(kind.matches(WHY).count(), 1, "{kind}");
    // 0 に発散する点が無い積には入らない
    let m = run_2d("y=@prod(k,1,∞) (1+x/k)", (0.5, 3.0));
    assert!(!m.kind().contains(WHY), "{}", m.kind());
}

/// RC1 の 4 か所目（D12）: 厳密値の道の「存在しません」の理由にも同じ一言
#[test]
fn rc1_exact_reason_says_why_zero_is_divergence() {
    use graph_core::exact::{evaluate, Outcome};
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    match evaluate("@prod(k,1,∞) (1-1/(k+1))", &params).outcome {
        Outcome::NotExist(why) => assert!(why.contains("0 に発散します") && why.contains(WHY), "{why}"),
        other => panic!("{other:?}"),
    }
}

/// RC8（D8・#362）: 極限だけの行の説明（種類の文）に、振れ幅の縮み方と n = 2^47 に残る振れ幅が出る
#[test]
fn rc8_limit_row_explains_residual_amplitude() {
    for (src, var) in [("@lim(n,∞) sin(n)/sqrt(n)", "n"), ("@lim(x,∞) sin(x)/sqrt(x)", "x")] {
        let m = run_2d(src, (-3.0, 3.0));
        let kind = m.kind();
        assert!(kind.contains(&format!("振れ幅は {var}^(−0.5) ほどで縮みます。{var} = 2^47 で ±")) && kind.contains("値はその桁まで"), "{src}: {kind}");
    }
    // 振れ幅を見ない（遠くの項の値がそろう）列には出ない
    let m = run_2d("@lim(n,∞) sin(n)/n", (-3.0, 3.0));
    assert!(!m.kind().contains("振れ幅"), "{}", m.kind());
}

// ---------------------------------------------------------------- RC6

/// 3D の領域（画面と同じ細かさ 150・80。表示範囲は ±`half`。一覧の 816・817・872 は箱 ±2、211 は ±5）
fn run_3d(src: &str, half: f64) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let d = [-half, half, -half, half, -half, half];
    plot(
        src, &d, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

const PART: &str = "境界の一部を含みません";

/// 円柱 2 本・3 本・球 4 つの ≤ の共通部分（一覧の 816・817・872）は閉集合なので「境界の一部を含みません」が付かない。
/// 稜線（2 つの面が交わる線）・角（3 つの球が交わる点）の三角形の型が「含まない縁」になっていた。
/// 平面 5 枚の多面体（一覧の 211。箱 ±5）も同じ誤りだった（`--guard RC6` で見つけた）
#[test]
fn rc6_closed_intersections_have_no_open_note() {
    for src in [
        "⦃(x,y,z)∣x^(2)+y^(2)<=1,x^(2)+z^(2)<=1⦄",
        "⦃(x,y,z)∣x^(2)+y^(2)<=1,y^(2)+z^(2)<=1,z^(2)+x^(2)<=1⦄",
        "⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1,(x-1)^(2)+y^(2)+z^(2)<=1,(x-1/2)^(2)+(y- sqrt(3)/2)^(2)+z^(2)<=1,(x-1/2)^(2)+(y- sqrt(3)/6)^(2)+(z- sqrt(6)/3)^(2)<=1⦄",
        "x^2+y^2<=1,x^2+z^2<=1",
        "x+y+z<=4,2x+y<=5,x>=0,y>=0,z>=0",
    ] {
        for half in [2.0, 3.0, 5.0] {
            let m = run_3d(src, half);
            assert!(!m.indices().is_empty(), "{src}（±{half}）: 面が無い");
            assert!(!m.kind().contains(PART), "{src}（±{half}）: {}", m.kind());
        }
    }
}

/// 片方が開いた不等式・開いた球は今どおり（開いた面と閉じた面が混ざれば文が付き、開いた球だけなら付かない）
#[test]
fn rc6_open_parts_keep_their_note() {
    for src in ["⦃(x,y,z)∣x^(2)+y^(2)<=1,x^(2)+z^(2)<1⦄", "x^2+y^2<=1,x^2+z^2<1", "x^2+y^2+z^2<=4,z<1"] {
        for half in [2.0, 3.0] {
            let m = run_3d(src, half);
            assert!(m.kind().contains(PART), "{src}（±{half}）: {}", m.kind());
        }
    }
    for src in ["x^2+y^2+z^2<1", "⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<1⦄", "x^2+y^2<1,x^2+z^2<1"] {
        let m = run_3d(src, 2.0);
        assert!(!m.kind().contains("含"), "{src}: {}", m.kind());
    }
}

/// RC7: 座標の関数としての式（`x` を変数にして展開・命令列にしたもの）の、x の各点の値と、展開した式の節の数
fn rc7_values(src: &str, xs: &[f64]) -> (Vec<f64>, usize) {
    use graph_core::eval::Program;
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let e = graph_core::parser::parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let e = expand::expand(&e, &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let p = Program::compile_with(&e, &["x"], &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    (out.iter().map(|c| if c.im == 0.0 { c.re } else { f64::NAN }).collect(), e.node_count())
}

fn rc7_close(src: &str, xs: &[f64], want: impl Fn(f64) -> f64) {
    let (vs, _) = rc7_values(src, xs);
    for (&x, v) in xs.iter().zip(vs) {
        assert!((v - want(x)).abs() <= 1e-9, "{src}（x = {x}）: {v}（正しくは {}）", want(x));
    }
}

/// RC7（D7）: 中身が積分の変数の 1 次式の所で跳ぶ・折れる積分を、その根で分けて計算する（398）。値は Wolfram で確かめた
#[test]
fn rc7_moving_jumps_are_split() {
    // ∫_{−∞}^{∞} e^{−t²} sign(x − t) dt = √π erf x（Wolfram の 20 桁）
    let erf = [(-2.0, -1.764_162_781_524_843_4), (-0.3, -0.582_475_765_313_931_1), (0.0, 0.0), (1.0, 1.493_648_265_624_854), (2.5, 1.771_732_547_235_062)];
    let xs: Vec<f64> = erf.iter().map(|p| p.0).collect();
    rc7_close("@int(t,-∞,∞)(e^(-t^2) sign(x-t))", &xs, |x| erf.iter().find(|p| p.0 == x).unwrap().1);
    // ∫_0^2 |x − t| dt = x² − 2x + 2（0 ≤ x ≤ 2）、外では 1 次式
    let xs = [-2.0, -0.3, 0.0, 0.37, 1.0, 1.61, 2.0, 2.5];
    rc7_close("@int(t,0,2)(abs(x-t))", &xs, |x| if x < 0.0 { 2.0 - 2.0 * x } else if x > 2.0 { 2.0 * x - 2.0 } else { x * x - 2.0 * x + 2.0 });
    // ∫_{−1}^{1} H(t − x) dt = 1 − x（−1 ≤ x ≤ 1）
    let xs = [-2.0, -0.97, -0.3, 0.0, 0.41, 0.93, 2.5];
    rc7_close("@int(t,-1,1)(heaviside(t-x))", &xs, |x| 1.0 - x.clamp(-1.0, 1.0));
    // 場合分けの条件 t < x
    rc7_close("@int(t,-1,1)(@cases(1,t<x;0))", &xs, |x| 1.0 + x.clamp(-1.0, 1.0));
    // 式の端（向きが x で変わる）: ∫_0^x sign(t − 1) dt と ∫_x^0
    let xs = [-2.0, -0.3, 0.0, 0.6, 1.0, 1.7, 2.5];
    let f = |x: f64| if x <= 1.0 { -x } else { x - 2.0 };
    rc7_close("@int(t,0,x)(sign(t-1))", &xs, f);
    rc7_close("@int(t,x,0)(sign(t-1))", &xs, |x| -f(x));
    // 根が 2 つ（入れ子の min・max で並べる）: ∫_0^x (|t − 1| + sign(t + 1)) dt（Wolfram の区分の式）
    rc7_close("@int(t,0,x)(abs(t-1)+sign(t+1))", &xs, |x| {
        if x < -1.0 { (-4.0 - x * x) / 2.0 } else if x <= 1.0 { (4.0 * x - x * x) / 2.0 } else { (2.0 + x * x) / 2.0 }
    });
    // 端と同じ根（t = x）は分けない: ∫_0^x sign(x − t) dt = |x|
    rc7_close("@int(t,0,x)(sign(x-t))", &xs, f64::abs);
}

/// RC7: 跳びの無い積分は今までと同じ式（値はビットまで、展開した式の節の数も RC7 の前に測った数と同じ）
#[test]
fn rc7_smooth_integrals_are_unchanged() {
    let xs = [-2.0, -0.3, 0.0, 1.0, 2.5];
    let (vs, nodes) = rc7_values("@int(t,0,x)(e^(-t^2))", &xs);
    let before = [-0.8820813907624218, -0.29123788265696554, 0.0, 0.746824132812427, 0.8858662736175308];
    assert_eq!(vs.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), before.iter().map(|v: &f64| v.to_bits()).collect::<Vec<_>>(), "{vs:?}");
    assert_eq!(nodes, 5861);
    // floor のように整数ごとに跳ぶもの・1 次式でない跳び（sign(t² − x)）は分けない（展開した式の大きさが同じ中身の 1 区間ぶん）
    let (_, plain) = rc7_values("@int(t,0,2)(e^(-t^2) x)", &xs);
    for src in ["@int(t,0,2)(floor(x-t))", "@int(t,0,2)(sign(t^2-x))"] {
        let (_, n) = rc7_values(src, &xs);
        assert!(n < 2 * plain, "{src}: {n}（1 区間 {plain}）");
    }
}
