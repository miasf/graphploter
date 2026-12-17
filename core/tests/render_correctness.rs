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

// ---------------------------------------------------------------- RC3

/// 曲線・面の頂点（NaN の区切りを除く）
fn rc3_vertices(m: &MeshResult) -> Vec<[f64; 3]> {
    m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}

/// f32 で桁が足りない 2D の陰関数（一覧の 652・654。箱 ±2）は、GPU の画素ごとの描き方を使わずメッシュの曲線で描き、理由を出す。
/// 曲線は y = x²: 10¹⁰ は打ち消しの無い陰関数 y + 1 = 1 + x² と同じ近さ（頂点の |y − x²| の最大 9.8·10⁻⁵・平均 4.6·10⁻⁶。
/// 最大は曲線の格子の刻みから来る）。10¹⁵ は f64 の刻みが 0.125 なので、メッシュの曲線もその幅で揺れる（f64 の限り。文書 22 の 0 章）
#[test]
fn rc3_cancellation_in_f32_draws_the_2d_mesh() {
    for (src, tol) in [("10^(10)+y=10^(10)+x^(2)", 1e-4), ("10^(15)+y=10^(15)+x^(2)", 0.13)] {
        let m = run_2d(src, (-2.0, 2.0));
        assert!(m.gpu2d_glsl().is_empty(), "{src}: GPU の画素ごとの描き方が残った");
        assert_eq!(m.gpu_reason(), graph_core::F32_REASON, "{src}");
        let vs = rc3_vertices(&m);
        assert!(vs.len() > 100, "{src}: 頂点 {}", vs.len());
        let worst = vs.iter().map(|p| (p[1] - p[0] * p[0]).abs()).fold(0.0, f64::max);
        assert!(worst < tol, "{src}: y − x² の最大 {worst:e}");
    }
}

/// 3D の 10¹⁰ + z = 10¹⁰ + x² も、光線（GPU）を使わずメッシュの面で描く（面は z = x²）
#[test]
fn rc3_cancellation_in_f32_draws_the_3d_mesh() {
    let m = run_3d("10^(10)+z=10^(10)+x^(2)", 2.0);
    assert!(m.gpu3d_glsl().is_empty(), "光線の GLSL が残った");
    assert_eq!(m.gpu_reason(), graph_core::F32_REASON);
    let vs = rc3_vertices(&m);
    assert!(vs.len() > 1000, "頂点 {}", vs.len());
    let worst = vs.iter().map(|p| (p[2] - p[0] * p[0]).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-3, "z − x² の最大 {worst:e}");
}

/// f32 で足りる式は、今どおり GPU で描く（10⁵ の刻み 0.008 は少し粗いだけで、崩れる点は 2 % に入らない）
#[test]
fn rc3_f32_enough_keeps_the_gpu() {
    for src in ["x^(2)+y^(2)=1", "sin(x)=sin(y)", "10^(5)+y=10^(5)+x^(2)", "x^(2)+y^(2)<=1", "x y>1/2,x^(2)+y^(2)<4"] {
        let m = run_2d(src, (-2.0, 2.0));
        assert!(!m.gpu2d_glsl().is_empty(), "{src}: {}", m.gpu_reason());
        assert_ne!(m.gpu_reason(), graph_core::F32_REASON, "{src}");
    }
    // 陽関数 sin x = y は、もともと GPU の描き方の対象でない（理由も空のまま）
    let m = run_2d("sin(x)=y", (-2.0, 2.0));
    assert!(m.gpu2d_glsl().is_empty() && m.gpu_reason().is_empty(), "{}", m.gpu_reason());
    for src in ["x^(2)+y^(2)+z^(2)=1", "10^(5)+z=10^(5)+x^(2)", "cos(x)sin(y)+cos(y)sin(z)+cos(z)sin(x)=0"] {
        let m = run_3d(src, 2.0);
        assert!(!m.gpu3d_glsl().is_empty(), "{src}: {}", m.gpu_reason());
    }
}

/// 判定そのもの（[`graph_core::f32_unreliable`]）: 10⁸ の刻み 8 は崩れる、窓が広いと sin の大きな引数が崩れる
#[test]
fn rc3_judge_counts_broken_points() {
    use graph_core::eval::Program;
    use graph_core::mesh::Domain;
    use graph_core::parser::parse;
    let prog = |s: &str| Program::compile(&parse(s).unwrap(), &["x", "y", "z"]).unwrap();
    let dom = |h: f64| Domain { lo: [-h, -h, -h], hi: [h, h, h] };
    let flat = Some(0.0);
    assert!(graph_core::f32_unreliable(&prog("10^8 + y - (10^8 + x^2)"), dom(2.0), flat));
    assert!(!graph_core::f32_unreliable(&prog("10^5 + y - (10^5 + x^2)"), dom(2.0), flat));
    assert!(!graph_core::f32_unreliable(&prog("sin(x^2 + y^2)"), dom(5.0), flat));
    assert!(graph_core::f32_unreliable(&prog("sin(x^2 + y^2)"), dom(3000.0), flat));
    // f32 の ±∞・0 は、符号が合っていても崩れる（GPU はその画素を「0 を含むかもしれない」として塗る）。
    // x⁴⁰ は |x| > 9.1 で ∞（画面で帯を塗った）。e¹⁰⁰ˣ・e¹⁰⁰ʸ は x, y < −0.87 で両方 0 に流れる（f64 の差は 10⁻³⁸ より小さいが 0 でない）
    assert!(graph_core::f32_unreliable(&prog("x^40 + y^40 - 1"), dom(10.0), flat));
    assert!(!graph_core::f32_unreliable(&prog("x^20 + y^20 - 1"), dom(10.0), flat));
    let low_left = Domain { lo: [-3.0, -3.0, -3.0], hi: [0.5, 0.5, 0.5] };
    assert!(graph_core::f32_unreliable(&prog("exp(100x) - exp(100y)"), low_left, flat));
    assert!(!graph_core::f32_unreliable(&prog("exp(10x) - exp(10y)"), low_left, flat));
    // 3D の格子
    assert!(graph_core::f32_unreliable(&prog("10^10 + z - (10^10 + x^2)"), dom(2.0), None));
    assert!(!graph_core::f32_unreliable(&prog("x^2 + y^2 + z^2 - 1"), dom(2.0), None));
    // GPU に移せない式は確かめない（偽）
    assert!(!graph_core::f32_unreliable(&prog("gamma(x) + 10^10 + y - 10^10"), dom(2.0), flat));
}

/// 判定の時間（文書 22 の RC3 の完了の条件: 1 行 2 ms 以下。release）。2D は 41 × 41 点、3D は 17³ 点の f64 と f32 の評価
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn rc3_judge_is_fast() {
    use graph_core::eval::Program;
    use graph_core::mesh::Domain;
    use graph_core::parser::parse;
    let dom = Domain { lo: [-5.0; 3], hi: [5.0; 3] };
    for (src, flat) in [
        ("x^2 + y^2 - 1", Some(0.0)),
        ("sin(x) - y", Some(0.0)),
        ("x^2 + y^2 + z^2 - 1", None),
        ("cos(x)sin(y) + cos(y)sin(z) + cos(z)sin(x)", None),
        ("(x^2 + 9/4 y^2 + z^2 - 1)^3 - x^2 z^3 - 9/80 y^2 z^3", None),
    ] {
        let p = Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap();
        let best = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                std::hint::black_box(graph_core::f32_unreliable(&p, dom, flat));
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        assert!(best < 2.0, "{src}: {best:.3} ms");
    }
}
