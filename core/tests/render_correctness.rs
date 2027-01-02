//! 文書 22（`docs/plan-render-correctness.md`）のテスト。ステップ RCn のテストは `rcn_` で始める。
//!
//! RC1: 無限積が 0 に発散するとき、値の注・点ごとの積の注に理由の一言（利用者が決めた文）が入る
//! RC6: 閉集合（≤ の共通部分）の 3D の領域に「境界の一部を含みません」が付かない（稜線・角の三角形の型）
//! RC5: 3D の連立の接する交わり・小さい円を、座標 = 式 を代入した平面の陰関数で描く（D6: 今の線が無いか短いときだけ）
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

// ---- RC2: 重根の書き換え（D1）。偶数乗の重根を帯で塗らず、重根の点・交わりを取りこぼさない ----

/// 頂点（添えの線・点も合わせ、NaN の区切りを除く）
fn rc2_points(m: &mut MeshResult) -> Vec<[f32; 3]> {
    let mut pos = m.positions();
    pos.extend(m.take_extra());
    pos.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect()
}

/// 3D の表示範囲 ±r（`flat` でない）
fn rc2_run_3d(src: &str, r: f64) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let rd = graph_core::equation::rot_dims(3);
    plot(
        src, &[-r, r, -r, r, -r, r], 64, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn rc2_even_powers_draw_the_same_curve_as_the_base() {
    let bits = |m: &MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    let base = run_2d("x^2+y^2-1=0", (-2.0, 2.0));
    assert!(base.positions().len() > 300 && !base.gpu2d_glsl().is_empty());
    for src in ["(x^2+y^2-1)^2=0", "(x^2+y^2-1)^8=0", "(x^2+y^2-1)^64=0", "(x^2+y^2-1)^128=0", "0=(x^2+y^2-1)^8", "2 abs(x^2+y^2-1)^3=0"] {
        let m = run_2d(src, (-2.0, 2.0));
        assert_eq!(bits(&m), bits(&base), "{src} の曲線が x²+y²−1 = 0 と違う");
        // GPU の画素ごとの描き方も同じ式（帯・全面で塗らない）。0 = … は向きが逆（0 − F）なので、べき乗の無いことだけ見る
        if src.starts_with("0=") {
            assert!(!m.gpu2d_glsl().is_empty() && !m.gpu2d_glsl().contains(", 8)"), "{src}");
        } else {
            assert_eq!(m.gpu2d_glsl(), base.gpu2d_glsl(), "{src}");
        }
        // 説明は変えない（同じ集合）
        assert_eq!(m.kind(), base.kind(), "{src}");
    }
}

#[test]
fn rc2_complex_double_root_has_three_points() {
    let roots = [[1.0, 0.0], [-0.5, 3f64.sqrt() / 2.0], [-0.5, -(3f64.sqrt()) / 2.0]];
    let mut m = run_2d("((x+iy)^3-1)^2=0", (-2.0, 2.0));
    assert!(m.kind().contains("3 個"), "{}", m.kind());
    let pts = rc2_points(&mut m);
    for r in roots {
        assert!(pts.iter().any(|p| (p[0] as f64 - r[0]).abs() < 1e-6 && (p[1] as f64 - r[1]).abs() < 1e-6), "{r:?}: {pts:?}");
    }
    // 計算エンジンの f64 の点（画面に送る頂点は f32 なので、10⁻⁹ はここで見る）
    let Ok(graph_core::equation::Plot::Implicit { prog, .. }) = graph_core::equation::compile("((x+iy)^3-1)^2=0") else { panic!() };
    let (re, im) = (prog.part(graph_core::functions::Func::Re), prog.part(graph_core::functions::Func::Im));
    let dom = graph_core::mesh::Domain { lo: [-2.0, -2.0, -2.0], hi: [2.0, 2.0, 2.0] };
    let pts = graph_core::system::flat_points(&re, &im, dom, 96);
    assert_eq!(pts.len(), 3, "{pts:?}");
    for r in roots {
        assert!(pts.iter().any(|p| (p[0] - r[0]).abs() < 1e-9 && (p[1] - r[1]).abs() < 1e-9), "{r:?}: {pts:?}");
    }
}

#[test]
fn rc2_sphere_meets_z_squared_on_the_equator() {
    let mut m = rc2_run_3d("x^2+y^2+z^2=1, z^2=0", 2.0);
    let pts = rc2_points(&mut m);
    assert!(pts.len() >= 200, "{} 頂点: {}", pts.len(), m.kind());
    for p in &pts {
        let r = ((p[0] as f64).powi(2) + (p[1] as f64).powi(2) + (p[2] as f64).powi(2)).sqrt();
        assert!((p[2] as f64).abs() < 1e-6 && (r - 1.0).abs() < 1e-3, "{p:?}");
    }
    // 赤道を一周する（角度の 36 等分のどれにも頂点がある）
    let mut seen = [false; 36];
    for p in &pts {
        let a = (p[1] as f64).atan2(p[0] as f64).rem_euclid(std::f64::consts::TAU);
        seen[((a / std::f64::consts::TAU * 36.0) as usize).min(35)] = true;
    }
    assert!(seen.iter().all(|s| *s), "{seen:?}");
}

#[test]
fn rc2_square_factor_and_line_are_two_lines() {
    let mut m = run_2d("(x-1)^2(y-x)=0", (-2.0, 2.0));
    let pts = rc2_points(&mut m);
    let on_x1: Vec<&[f32; 3]> = pts.iter().filter(|p| (p[0] - 1.0).abs() < 1e-4).collect();
    let on_diag: Vec<&[f32; 3]> = pts.iter().filter(|p| (p[1] - p[0]).abs() < 1e-4).collect();
    assert!(pts.iter().all(|p| (p[0] - 1.0).abs() < 1e-4 || (p[1] - p[0]).abs() < 1e-4), "{}", m.kind());
    // どちらの線も表示範囲の端から端まで
    let span = |ps: &[&[f32; 3]]| ps.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min) < -1.9 && ps.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max) > 1.9;
    assert!(span(&on_x1) && span(&on_diag), "x = 1: {} 頂点、y = x: {} 頂点", on_x1.len(), on_diag.len());
    assert_eq!(m.gpu2d_glsl(), run_2d("(x-1)(y-x)=0", (-2.0, 2.0)).gpu2d_glsl());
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

/// RC7: 跳びの無い積分は今までと同じ式（展開した式の節の数が RC7 の前に測った数と同じ。値は RC7 の前の Windows の値と相対 10⁻¹⁴。
/// ビットまでは比べない: CI の Linux では exp などの最後の桁が違い、2.5 の値が 2 単位ずれた。2026-12-17）
#[test]
fn rc7_smooth_integrals_are_unchanged() {
    let xs = [-2.0, -0.3, 0.0, 1.0, 2.5];
    let (vs, nodes) = rc7_values("@int(t,0,x)(e^(-t^2))", &xs);
    let before = [-0.8820813907624218, -0.29123788265696554, 0.0, 0.746824132812427, 0.8858662736175308];
    for (v, b) in vs.iter().zip(before) {
        assert!((v - b).abs() <= 1e-14 * b.abs(), "{vs:?}");
    }
    // 5861 → 5693（#376: 端を山の窓に寄せ、誤差の余裕の式を短くした。値は上のとおり同じ）
    assert_eq!(nodes, 5693);
    // floor のように整数ごとに跳ぶもの・1 次式でない跳び（sign(t² − x)）は分けない（展開した式の大きさが同じ中身の 1 区間ぶん）
    let (_, plain) = rc7_values("@int(t,0,2)(e^(-t^2) x)", &xs);
    for src in ["@int(t,0,2)(floor(x-t))", "@int(t,0,2)(sign(t^2-x))"] {
        let (_, n) = rc7_values(src, &xs);
        assert!(n < 2 * plain, "{src}: {n}（1 区間 {plain}）");
    }
}


// ---- RC5: 3D の連立の接する交わり・小さい円（D6）。片方が「座標 = 式」なら、代入した平面の陰関数で描く ----

/// 接する交わり $z = x^4, z = 0$・$z = x^2, z = 0$（一覧の 594）は y 軸（$x = z = 0$）の全体。2 つの面の符号が変わらず、
/// 前は 0 点だった。$z$ に代入した平面の陰関数 $x^4 = 0$（重根を外して $x = 0$）で描く
#[test]
fn rc5_touching_intersection_is_the_whole_line() {
    for src in ["z=x^4,z=0", "z=x^2,z=0", "z=0,z=x^4", "x^4=z,0=z"] {
        for (m, tol) in [(rc2_run_3d(src, 2.0), 1e-6), (run_3d(src, 2.0), 1e-6), (rc2_run_3d(src, 5.0), 1e-5)] {
            let mut m = m;
            let half = if tol > 1e-6 { 5.0 } else { 2.0 };
            let pts = rc2_points(&mut m);
            assert!(!pts.is_empty(), "{src}（±{half}）: {}", m.kind());
            for p in &pts {
                assert!((p[0] as f64).abs() < tol && (p[2] as f64).abs() < tol, "{src}（±{half}）: {p:?}");
            }
            // y の範囲の 95 % 以上を覆う（線分の y の長さの合計）
            let pos = m.positions();
            let mut covered = 0.0;
            let mut prev: Option<f64> = None;
            for q in pos.chunks_exact(3) {
                let y = q[1] as f64;
                if y.is_finite() {
                    if let Some(py) = prev {
                        covered += (y - py).abs();
                    }
                    prev = Some(y);
                } else {
                    prev = None;
                }
            }
            assert!(covered >= 0.95 * 2.0 * half, "{src}（±{half}）: y の {covered} だけ");
        }
    }
}

/// 球と $z = 0.999999$（一覧の 717。半径 0.0014 の円）は 3D の格子の 1 マスより小さく、前は 0 点だった。
/// 代入した平面の陰関数の小さい輪（か点）で、$(0, 0, 0.999999)$ から $2 \times 10^{-3}$ 以内
#[test]
fn rc5_tiny_circle_is_drawn_near_the_pole() {
    for src in ["x^2+y^2+z^2=1,z=0.999999", "z=0.999999,x^2+y^2+z^2=1", "x^2+y^2+z^2=1,z=0.9999"] {
        for mut m in [rc2_run_3d(src, 2.0), run_3d(src, 2.0)] {
            let pts = rc2_points(&mut m);
            assert!(!pts.is_empty(), "{src}: {}", m.kind());
            let c = if src.contains("0.9999,") || src.ends_with("0.9999") { 0.9999 } else { 0.999999 };
            let r = if c == 0.9999 { 0.02 } else { 2e-3 };
            for p in &pts {
                let d = ((p[0] as f64).powi(2) + (p[1] as f64).powi(2) + (p[2] as f64 - c).powi(2)).sqrt();
                assert!(d < r, "{src}: {p:?}");
            }
        }
    }
}

/// D6: 今描けている交わり（球と平面・円柱と平面・放物面と平面・x の座標の平面）は、代入した道を使わず今とビットまで同じ。
/// 「z − 0.5 = 0」と書くと代入の道に当たらない（片方が座標だけの辺でない）ので、その絵と比べる
#[test]
fn rc5_curves_that_already_draw_are_unchanged() {
    let bits = |m: &graph_core::MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    for (src, same) in [
        ("x^2+y^2+z^2=1,z=0.5", "x^2+y^2+z^2=1,z-0.5=0"),
        ("x^2+y^2=1,z=0.3", "x^2+y^2=1,z-0.3=0"),
        ("z=x^2+y^2,z=1", "z=x^2+y^2,z-1=0"),
        ("x^2+y^2+z^2=4,x=1", "x^2+y^2+z^2=4,x-1=0"),
        ("x^2+y^2+z^2=1,y=x", "x^2+y^2+z^2=1,y-x=0"),
        ("x^2+y^2+z^2=4,z=2", "x^2+y^2+z^2=4,z-2=0"),
    ] {
        for half in [2.0, 3.0] {
            let (a, b) = (rc2_run_3d(src, half), rc2_run_3d(same, half));
            assert!(!a.positions().is_empty(), "{src}");
            assert_eq!(bits(&a), bits(&b), "{src}（±{half}）の線が変わった");
            assert_eq!(a.kind(), b.kind(), "{src}");
        }
    }
}

/// 代入した座標の式が表示範囲の外へ出る所は切る（$z = x^2 + 1, y = 0$ は ±2 の箱では $\lvert x\rvert \le 1$ だけ）。
/// 縦でない座標の代入（$x = y^2, x = 0$ は z 軸）も
#[test]
fn rc5_substitution_stays_inside_the_box() {
    use graph_core::equation::{compile, Plot};
    definitions("");
    let Ok(Plot::System { subst: Some(s), .. }) = compile("z=x^2+1,y=0") else { panic!("代入の道にならない") };
    let dom = graph_core::mesh::Domain { lo: [-2.0; 3], hi: [2.0; 3] };
    let m = graph_core::system::substituted_curve(&s, dom, 256);
    let pts: Vec<&[f32]> = m.positions.chunks_exact(3).filter(|p| p[0].is_finite()).collect();
    assert!(pts.iter().all(|p| p[0].abs() <= 1.0 + 1e-4 && p[1].abs() < 1e-6 && p[2] <= 2.0 + 1e-5), "{pts:?}");
    let xs = pts.iter().map(|p| p[0]);
    assert!(xs.clone().fold(f32::INFINITY, f32::min) < -0.999 && xs.fold(f32::NEG_INFINITY, f32::max) > 0.999, "{pts:?}");
    let mut m = rc2_run_3d("x=y^2,x=0", 2.0);
    let pts = rc2_points(&mut m);
    assert!(pts.len() > 20 && pts.iter().all(|p| (p[0] as f64).abs() < 1e-6 && (p[1] as f64).abs() < 1e-6), "{pts:?}");
}

// ---------------------------------------------------------------- RC3

/// 曲線・面の頂点（NaN の区切りを除く）
fn rc3_vertices(m: &MeshResult) -> Vec<[f64; 3]> {
    m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}

/// f32 で桁が足りない 2D の陰関数（一覧の 652。箱 ±2）は、GPU の画素ごとの描き方を使わずメッシュの曲線で描き、理由を出す。
/// 曲線は y = x²: 10¹⁰ は打ち消しの無い陰関数 y + 1 = 1 + x² と同じ近さ（頂点の |y − x²| の最大 9.8·10⁻⁵・平均 4.6·10⁻⁶。
/// 最大は曲線の格子の刻みから来る）。10¹⁵（654）は f64 でも刻みが 0.125 の階段になるので、RC4 で両辺の差をまとめた式 y − x² で描く
/// （まとめた式は f32 で足りるので GPU を使う。`rc4_cancelled_curves_are_drawn_combined`）
#[test]
fn rc3_cancellation_in_f32_draws_the_2d_mesh() {
    for (src, tol) in [("10^(10)+y=10^(10)+x^(2)", 1e-4)] {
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
    // 軸の上の x³ が f32 の 0 に流れる（x < 0 にも線が出る）。10⁻⁶ までは流れない
    assert!(graph_core::f32_unreliable(&prog("y^2 - x^3"), dom(1e-13), flat));
    assert!(!graph_core::f32_unreliable(&prog("y^2 - x^3"), dom(1e-6), flat));
    assert!(!graph_core::f32_unreliable(&prog("y - x^2"), dom(1e-13), flat));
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

// ---- RC10: 細い山を区間演算で探す（D10）。格子の点と点の間に収まる山の頂・谷の底まで、陽関数の面に頂点を置く ----

/// 陽関数の面の頂点の高さ（z）の最小と最大（表示範囲 ±5・細かさ 150。画面の 3D と同じ）
fn rc10_heights(src: &str) -> (f32, f32) {
    let m = run_3d(src, 5.0);
    let pos = m.positions();
    assert!(!pos.is_empty(), "{src}: 面が無い");
    pos.chunks_exact(3).fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p[2]), b.max(p[2])))
}

/// $z = e^{-k((x-a)^2+(y-b)^2)}$（$k = 10^3$〜$10^6$）の頂点の高さの最大が 0.9 以上（谷 $-e^{\dots}$ は最小が −0.9 以下）。
/// 計画の (3, −2) は、細かさ 150 の格子（間隔 1/15）の点にちょうど乗るので RC10 の前から 1 だった。格子の点の間にある山
/// （一覧の 698〜701 の (0.137, −0.219) と、RC10 の前に 0.73〜0.86 だった位置）も見る
#[test]
fn rc10_thin_peaks_reach_the_top() {
    let at = [(3.0, -2.0), (0.137, -0.219), (-0.1984, -1.5054), (1.4478, -1.1288), (3.0717, -1.8787), (3.0333, -2.0333), (-4.2382, -3.6949)];
    for (a, b) in at {
        for k in ["1000", "10000", "100000", "1000000"] {
            let src = format!("z=e^(-{k}((x-({a}))^(2)+(y-({b}))^(2)))");
            let (_, top) = rc10_heights(&src);
            assert!((0.9..=1.0 + 1e-6).contains(&top), "{src}: 頂点の高さの最大 {top}");
        }
    }
    for k in ["1000", "1000000", "100000000"] {
        let src = format!("z=-e^(-{k}((x-1.4478)^(2)+(y+1.1288)^(2)))");
        let (bottom, _) = rc10_heights(&src);
        assert!((-1.0 - 1e-6..=-0.9).contains(&bottom), "{src}: 頂点の高さの最小 {bottom}");
    }
}

/// 格子で形の取れている面（区間の正確な式・見積もりすぎの多い式・極・見える高さを横切る急な斜面）は、
/// 2 段目（細い山の頂を追う所）の有無でメッシュがビットまで同じ（三角形の数も同じ）
#[test]
fn rc10_resolved_surfaces_are_unchanged() {
    for src in ["z=x^2+y^2", "z=sin(x y)", "z=x^3-3x y^2", "z=(x-y)/(x+y)", "z=sin(x^2+y^2)/(x^2+y^2)", "z=e^(-(x^2+y^2))"] {
        graph_core::mesh::set_peak_search(false);
        let before = run_3d(src, 5.0);
        graph_core::mesh::set_peak_search(true);
        let after = run_3d(src, 5.0);
        assert_eq!(before.indices().len(), after.indices().len(), "{src}: 三角形の数");
        assert!(before.positions() == after.positions() && before.indices() == after.indices(), "{src}: メッシュが変わった");
    }
}

/// $z = \sin(xy)$ の時間が、2 段目の無いときの 1.2 倍以下（9 回の最小どうし）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn rc10_sin_xy_time() {
    let best = |on: bool| {
        graph_core::mesh::set_peak_search(on);
        let mut ms = f64::INFINITY;
        for _ in 0..9 {
            let t = std::time::Instant::now();
            let _ = run_3d("z=sin(x y)", 5.0);
            ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
        }
        ms
    };
    let (off, on) = (best(false), best(true));
    graph_core::mesh::set_peak_search(true);
    eprintln!("z = sin(xy): 2 段目なし {off:.2} ms、あり {on:.2} ms");
    assert!(on <= 1.2 * off, "2 段目なし {off:.2} ms、あり {on:.2} ms");
}

// ---------------------------------------------------------------- RC4

/// 2D の曲線の頂点（f32）の差の最大。頂点の数が違えば ∞
fn rc4_gap(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).map(|(p, q)| (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f64::max)).fold(0.0, f64::max)
}

/// f64 でも桁落ちする 2D の陰関数（一覧の 486・656・658 と、RC3 から引き継いだ 654 の 10¹⁵ の階段。箱 ±2）は、両辺の差を厳密の道で
/// まとめた式で描く（文書 22 の D4）。曲線は、まとめた式を書いた陰関数 x² + y² − 1 = 0・y − x² = 0 と同じ（頂点の差 10⁻⁶ 以内。
/// 式からの離れは格子の誤差で、どちらも 10⁻⁴ ほど）。読み方の行に、打ち消し合う項とまとめた式。まとめた式は f32 で足りるので GPU で描ける
#[test]
fn rc4_cancelled_curves_are_drawn_combined() {
    let circle = |p: &[f64; 3]| p[0] * p[0] + p[1] * p[1] - 1.0;
    let parabola = |p: &[f64; 3]| p[1] - p[0] * p[0];
    let cases: [(&str, &str, &str, &dyn Fn(&[f64; 3]) -> f64); 4] = [
        ("10^(20)+(x^(2)+y^(2)-1)=10^(20)", "x^(2)+y^(2)-1=0", "10^{20}", &circle),
        ("10^(20)+y=10^(20)+x^(2)", "y-x^(2)=0", "10^{20}", &parabola),
        ("10^(30)+y=10^(30)+x^(2)", "y-x^(2)=0", "10^{30}", &parabola),
        ("10^(15)+y=10^(15)+x^(2)", "y-x^(2)=0", "10^{15}", &parabola),
    ];
    for (src, plain, big, f) in cases {
        let m = run_2d(src, (-2.0, 2.0));
        assert_eq!(m.kind(), "陰関数の曲線", "{src}");
        let vs = rc3_vertices(&m);
        assert!(vs.len() > 100, "{src}: 頂点 {}", vs.len());
        let worst = vs.iter().map(|p| f(p).abs()).fold(0.0, f64::max);
        assert!(worst < 1e-4, "{src}: 式からの離れ {worst:e}");
        let reference = rc3_vertices(&run_2d(plain, (-2.0, 2.0)));
        let gap = rc4_gap(&vs, &reference);
        assert!(gap <= 1e-6, "{src}: {plain} の曲線との差 {gap:e}（頂点 {} と {}）", vs.len(), reference.len());
        let reading = m.ellipsis_reading();
        assert!(reading.contains("まとめて") && reading.contains(big) && reading.contains("=0"), "{src}: {reading}");
        assert!(!m.gpu2d_glsl().is_empty(), "{src}: {}", m.gpu_reason());
    }
}

/// f64 で足りる式は今のまま: 10¹⁰ は RC3 のメッシュ（読み方の行なし）、ふつうの陰関数・本当の恒等式も読み方の行を出さず、種類も今どおり
#[test]
fn rc4_f64_enough_is_unchanged() {
    let m = run_2d("10^(10)+y=10^(10)+x^(2)", (-2.0, 2.0));
    assert_eq!(m.gpu_reason(), graph_core::F32_REASON);
    assert!(m.ellipsis_reading().is_empty(), "{}", m.ellipsis_reading());
    for (src, kind) in [
        ("x^(2)+y^(2)=1", "陰関数の曲線"),
        ("sin(x)=sin(y)", "陰関数の曲線"),
        ("x^(3)+y^(3)=3x y", "陰関数の曲線"),
        ("e^(5x)=e^(5y)+1", "陰関数の曲線"),
        ("sin(x)^(2)+cos(x)^(2)=1", "陰関数（恒等式: 定義される所の全体）"),
        ("10^(20)+x=x+10^(20)", "陰関数（恒等式: 定義される所の全体）"),
        // 両辺の丸めの誤差が違う恒等式
        ("x^(2)-1=(x-1)(x+1)", "陰関数（恒等式: 定義される所の全体）"),
        ("(x^(2)-1)/(x-1)=x+1", "陰関数（恒等式: 定義される所の全体）"),
        ("x^(2)-1=(x-1)(x+1)+y/10^(6)", "陰関数の曲線"),
        ("x^(2)+y^(2)=x^(2)+y^(2)", "陰関数（恒等式: 定義される所の全体）"),
    ] {
        let m = run_2d(src, (-2.0, 2.0));
        // 恒等式には、後ろに「どの x でも等しい（真）」の注が付くことがある
        let said = m.kind();
        assert!(said == kind || kind.contains("恒等式") && said.starts_with(&format!("{kind}（両辺が決まる")), "{src}: {said}");
        assert!(m.ellipsis_reading().is_empty(), "{src}: {}", m.ellipsis_reading());
    }
    // 広い範囲（丸めの誤差が 10⁻¹³ を超える）でも同じ
    for src in ["x^(2)-1=(x-1)(x+1)", "(x^(2)-1)/(x-1)=x+1", "(x+y)^(3)=x^(3)+3x^(2)y+3x y^(2)+y^(3)", "x^(2)-1=(x-1)*(x+1)"] {
        for r in [12.0, 137.0, 12.3457, 7.77123] {
            let kind = run_2d(src, (-r, r)).kind();
            assert!(kind.starts_with("陰関数（恒等式: 定義される所の全体）"), "{src} ±{r}: {kind}");
        }
    }
    // 大きな値でも打ち消しの無い式（x⁴⁰ は箱 ±12 で 10⁴³。差も同じ大きさ）
    let m = run_2d("x^(40)+y^(40)=1", (-12.0, 12.0));
    assert!(m.ellipsis_reading().is_empty(), "{}", m.ellipsis_reading());
}

/// まとめた式は元の式の定義される所を広げない・落とさない: 10²⁰ + y + ln x = 10²⁰ + x² + ln x をまとめた y − x² の曲線の x の範囲は、
/// 10²⁰ を除いた y + ln x = x² + ln x の曲線と同じ（ln x は打ち消すので形からは消えるが、元の式の定義される所で切る。
/// 実数の式の途中の実数でない値（文書 22 の RC11）の前後で、どちらの曲線も同じ扱いになる）
#[test]
fn rc4_combined_keeps_the_domain() {
    let range = |src: &str| {
        let m = run_2d(src, (-2.0, 2.0));
        let vs = rc3_vertices(&m);
        assert!(!vs.is_empty(), "{src}: {}", m.kind());
        let lo = vs.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let hi = vs.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        (lo, hi, m.ellipsis_reading())
    };
    let (lo, hi, reading) = range("10^(20)+y+ln(x)=10^(20)+x^(2)+ln(x)");
    let (want_lo, want_hi, _) = range("y+ln(x)=x^(2)+ln(x)");
    assert!(reading.contains("まとめて"), "{reading}");
    // RC11 から、ln x の無い x < 0 はどちらも描かない（前は虚部が打ち消して x < 0 にも描いた）。x = 0 の側の端は、まとめた式のほうが
    // 0 に近くまで描く（10²⁰ の無い式は、値の無い所との境で格子の 1 マス手前 0.042 で止まっていた。2027-01-02 から、縁のマスも縁の 10⁻⁵ 手前まで描く）ので、
    // 端は「0 以上で格子の 1 マス以内」で見る
    assert!(lo >= 0.0 && lo <= want_lo + 1e-5 && want_lo < 0.05 && (hi - want_hi).abs() <= 1e-6, "x ∈ [{lo}, {hi}]、10²⁰ の無い式は [{want_lo}, {want_hi}]");
}

/// 3D の桁落ち 10²⁰ + (x² + y² + z² − 1) = 10²⁰ は、まとめた式で半径 1 の球（前は「点だけの解」の原点 1 つ）
#[test]
fn rc4_cancelled_sphere_in_3d() {
    let m = run_3d("10^(20)+(x^(2)+y^(2)+z^(2)-1)=10^(20)", 2.0);
    assert!(!m.kind().contains("桁落ち") && !m.kind().contains("点"), "{}", m.kind());
    let vs = rc3_vertices(&m);
    assert!(vs.len() > 1000, "頂点 {}", vs.len());
    let worst = vs.iter().map(|p| ((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - 1.0).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-2, "|r − 1| の最大 {worst:e}");
    assert!(m.ellipsis_reading().contains("まとめて"), "{}", m.ellipsis_reading());
    assert!(!m.gpu3d_glsl().is_empty(), "{}", m.gpu_reason());
}

/// 3D の恒等式は描かずに説明だけ（文書 22 の D5）。光線（GPU）も使わない（前は種類「陰関数」で、光線の GLSL があった）
#[test]
fn rc4_identity_in_3d_is_only_explained() {
    for src in ["x^(2)+y^(2)+z^(2)=x^(2)+y^(2)+z^(2)", "sin(x)^(2)+cos(x)^(2)=1", "10^(20)+z=z+10^(20)"] {
        let m = run_3d(src, 2.0);
        assert_eq!(m.kind(), graph_core::IDENTITY_3D_KIND, "{src}");
        assert!(rc3_vertices(&m).is_empty(), "{src}");
        assert!(m.gpu3d_glsl().is_empty() && m.gpu_reason().is_empty(), "{src}: {}", m.gpu_reason());
    }
    // 3D のふつうの陰関数は今どおり
    let m = run_3d("x^(2)+y^(2)+z^(2)=1", 2.0);
    assert_eq!(m.kind(), "陰関数");
    assert!(m.ellipsis_reading().is_empty());
}

// ---------------------------------------------------------------- RC9

/// 3 変数の関数を 3D で（設定の箱 = 表示範囲 ±`half`。画面と同じく home_box を渡す）
fn rc9_run(src: &str, half: f64) -> MeshResult {
    graph_core::home_box(&[-half, half, -half, half, -half, half]);
    run_3d(src, half)
}

/// 3 変数の関数の伝達関数の値の符号（D9）: 色の範囲を決めた格子の定義される値の 99 % 以上が同じ符号なら ±1、混じれば 0。
/// 画面は 0 でなければ不透明度の形の既定を「|値| が大きいほど濃い」にする（web の volumeDefaults.test.ts）。
/// 一覧の 198（$\nabla^2 \frac{1}{\sqrt{r^2+0.1}} = -0.3(r^2+0.1)^{-5/2}$）はどこでも負で、原点の塊が色の範囲の外
#[test]
fn rc9_scalar_field_reports_one_sign() {
    for (src, want) in [
        ("1-(x^2+y^2+z^2)/4", 0),
        ("-0.3/(x^2+y^2+z^2+0.1)^(5/2)", -1),
        ("0.3/(x^2+y^2+z^2+0.1)^(5/2)", 1),
        ("exp(-(x^2+y^2+z^2))", 1),
        ("x*y*z", 0),
        ("x+y*z", 0),
    ] {
        let m = rc9_run(src, 2.0);
        assert!(m.kind().starts_with("3 変数の関数の伝達関数"), "{src}: {}", m.kind());
        assert!(m.value_paint(), "{src}");
        assert_eq!(m.value_sign(), want, "{src}");
        // 色の範囲は 1 %〜99 %。ほとんどの所が同じ値で、狭い所に滑らかな頂上・底があるときだけ、そこまで広げる（塊の中が 1 色にならない）
        let r = m.value_range();
        assert!(r.len() == 2 && r[0] < r[1], "{src}: {r:?}");
        if want == -1 {
            assert!((-94.9..-94.8).contains(&r[0]), "{src}: 原点の値 −94.87 まで入るはず {r:?}");
        }
    }
    // 伝達関数でない行（陽関数）は 0
    assert_eq!(rc9_run("z=x^2+y^2", 2.0).value_sign(), 0);
}

// ---- RC11: 実数の式の途中の実数でない値（D11。issue #135 の決め）。i を書かない式では、途中で実数でない値になる点を描かない ----

/// 2D の曲線の頂点（表示範囲 ±3）。`strict` が偽なら実数の式の約束を切って（RC11 の前と同じ道で）描く
fn rc11_curve(src: &str, strict: bool) -> Vec<[f64; 3]> {
    let m = graph_core::eval::with_real_strict(strict, || run_2d(src, (-3.0, 3.0)));
    rc3_vertices(&m)
}

/// $y = (\sqrt x)^2$・$y = \ln x - \ln x$・$y = (x^{1/3})^3$ は $x \ge 0$ でだけ描く（曲線はそれぞれ $y = x$・$0$・$x$）。
/// RC11 の前は途中の $\sqrt{-1} = i$・$\ln(-1) = \pi i$・主値の立方根を使って $x < 0$ にも線を描いていた（約束を切ると今もそう描く）
#[test]
fn rc11_intermediate_non_real_points_are_not_drawn() {
    let id = |x: f64| x;
    let zero = |_: f64| 0.0;
    let cases: [(&str, &dyn Fn(f64) -> f64); 3] = [("y=(sqrt(x))^(2)", &id), ("y=ln(x)-ln(x)", &zero), ("y=(x^(1/3))^(3)", &id)];
    for (src, want) in cases {
        let before = rc11_curve(src, false);
        assert!(before.iter().any(|p| p[0] < -1.0), "{src}: 約束を切ると x < 0 にも線があるはず");
        let vs = rc11_curve(src, true);
        assert!(vs.len() > 50, "{src}: 頂点 {}", vs.len());
        assert!(vs.iter().all(|p| p[0] >= 0.0), "{src}: x < 0 の頂点 {:?}", vs.iter().find(|p| p[0] < 0.0));
        assert!(vs.iter().any(|p| p[0] > 2.5), "{src}: x > 0 の線が足りない");
        let worst = vs.iter().map(|p| (p[1] - want(p[0])).abs()).fold(0.0, f64::max);
        assert!(worst < 1e-4, "{src}: 曲線からのずれ {worst:e}");
    }
}

/// 一覧の 537 $z = \sqrt x\sqrt y$（箱 ±2）: 面の頂点は全部 $x \ge 0, y \ge 0$。前は $x, y < 0$ にも $-\sqrt{xy}$ の面を描いていた
#[test]
fn rc11_sqrt_product_surface_is_one_quadrant() {
    let src = "z=sqrt(x)sqrt(y)";
    let before = rc3_vertices(&graph_core::eval::with_real_strict(false, || run_3d(src, 2.0)));
    assert!(before.iter().any(|p| p[0] < -0.5 && p[1] < -0.5), "約束を切ると x, y < 0 にも面があるはず");
    let vs = rc3_vertices(&run_3d(src, 2.0));
    assert!(vs.len() > 1000, "頂点 {}", vs.len());
    assert!(vs.iter().all(|p| p[0] >= 0.0 && p[1] >= 0.0), "x < 0 か y < 0 の頂点 {:?}", vs.iter().find(|p| p[0] < 0.0 || p[1] < 0.0));
    assert!(vs.iter().any(|p| p[0] > 1.9 && p[1] > 1.9), "x, y > 0 の面が足りない");
}

/// 定数: `sqrt(-1)sqrt(-1)` は「実数の値になりません」（欄の値・値の行の (NaN, NaN)・厳密値の道）。
/// ⚙「複素数として評価」の +0i の式（`sqrt(-1+0i)sqrt(-1+0i)`・`(…)+0i`）は −1。もともと定義されない 0/0 は (NaN, 0) のまま。
/// Re・Im を使う式は値を複素数として考えている式なので、今のまま（Im √−4 = 2）
#[test]
fn rc11_constant_rows() {
    use graph_core::exact::{evaluate, Outcome};
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    assert_eq!(graph_core::equation::eval_constant("sqrt(-1)sqrt(-1)"), Err("実数の値になりません".to_string()));
    let v = graph_core::equation::eval_constant("sqrt(-1+0i)sqrt(-1+0i)").unwrap();
    assert!((v + 1.0).abs() < 1e-12, "sqrt(-1+0i)sqrt(-1+0i) = {v}");
    let v = graph_core::equation::eval_constant("Im(sqrt(-4))").unwrap();
    assert!((v - 2.0).abs() < 1e-12, "Im(sqrt(-4)) = {v}");
    // 値の行（[形, 個数, 長さ, numeric, 全部の個数, re, im]）
    let value = |src: &str| run_2d(src, (-3.0, 3.0)).values();
    for src in ["sqrt(-1)sqrt(-1)", "sqrt(-4)", "ln(-1)-ln(-1)", "(-8)^(1/3)"] {
        let v = value(src);
        assert!(v.len() == 7 && v[5].is_nan() && v[6].is_nan(), "{src}: {v:?}");
    }
    let v = value("0/0");
    assert!(v.len() == 7 && v[5].is_nan() && v[6] == 0.0, "0/0: {v:?}");
    for src in ["sqrt(-1+0i)sqrt(-1+0i)", "(sqrt(-1)sqrt(-1))+0i"] {
        let v = value(src);
        assert!(v.len() == 7 && (v[5] + 1.0).abs() < 1e-12 && v[6].abs() < 1e-12, "{src}: {v:?}");
    }
    let v = value("sqrt(-4)+0i");
    assert!(v.len() == 7 && v[5].abs() < 1e-12 && (v[6] - 2.0).abs() < 1e-12, "sqrt(-4)+0i: {v:?}");
    let v = value("surd(-8,3)");
    assert!(v.len() == 7 && (v[5] + 2.0).abs() < 1e-12 && v[6] == 0.0, "実数の立方根: {v:?}");
    // 厳密値の道も答えを出さない（+0i の式は −1）
    match evaluate("sqrt(-1)sqrt(-1)", &params).outcome {
        Outcome::NotFound(why) => assert!(why.contains("実数の値になりません"), "{why}"),
        other => panic!("sqrt(-1)sqrt(-1): {other:?}"),
    }
    assert!(matches!(evaluate("(sqrt(-1)sqrt(-1))+0i", &params).outcome, Outcome::Found(_)));
}

/// $y = \sqrt{x^2}$・$y = \sqrt[3]{x}$（#165 の実数の根）・$y = \lvert x\rvert^{1/3}$ は今どおり全部の $x$ で描く
/// （約束の有無で曲線がビットまで同じ）
#[test]
fn rc11_real_valued_forms_cover_every_x() {
    for src in ["y=sqrt(x^(2))", "y=surd(x,3)", "y=cbrt(x)", "y=abs(x)^(1/3)"] {
        let strict = rc11_curve(src, true);
        assert_eq!(strict, rc11_curve(src, false), "{src}: 約束で曲線が変わった");
        let lo = strict.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let hi = strict.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        assert!(lo < -2.9 && hi > 2.9, "{src}: x の範囲 {lo}〜{hi}");
    }
}

/// 特殊関数（besselK・超幾何関数。中で複素数を使って計算する）と、もともと複素数の値の関数の絶対値（|Y_2^1|・|H_0^{(1)}|）・
/// 実数でない値になる所のある W の値は、約束の有無でビットまで同じ（同じ実行の中で、約束を切った値と比べる）
#[test]
fn rc11_special_functions_are_unchanged() {
    use num_complex::Complex64 as C;
    let xs: Vec<f64> = (0..241).map(|k| -6.0 + 0.05 * k as f64).collect();
    for src in [
        "besselK(0, x)",
        "besselK(1/3, x)",
        "x besselK(2.5, x^(2)+0.1)",
        "hyp2F1(1/2, 1/3, 3/2, x)",
        "hyp1F1(1/2, 3/2, x)",
        "hyp0F1(2, x)",
        "hypU(1, 2, x)",
        "abs(sphericalHarmonicY(2, 1, x, 0.4))",
        "abs(hankelH1(0, x))",
        "lambertW(x)",
    ] {
        let run = |strict: bool| {
            graph_core::eval::with_real_strict(strict, || {
                let p = graph_core::equation::compile_vars(src, &["x"], &Params::new()).unwrap();
                let mut out = vec![C::new(0.0, 0.0); xs.len()];
                p.eval_batch(&[&xs], &mut out);
                out
            })
        };
        let (a, b) = (run(true), run(false));
        let same = |p: f64, q: f64| p.to_bits() == q.to_bits() || (p.is_nan() && q.is_nan());
        for (k, (u, v)) in a.iter().zip(&b).enumerate() {
            assert!(same(u.re, v.re) && same(u.im, v.im), "{src} の x = {}: {u} と {v}", xs[k]);
        }
    }
}

/// 領域・集合の条件をまとめる min・max（「かつ」「または」）で、値の無い条件（$x < 0$ の $y \le \sqrt x$・$y \le \ln x$）を外として扱う。
/// min・max は NaN を引数の順で拾ったり捨てたりするので、RC11 で途中の値が無くなった条件が、順によって「または」のほかの条件
/// （$y \ge 2$）を消したり、「かつ」のほかの条件だけで中にしたりしないこと（`diff::nan_outside`）
#[test]
fn rc11_regions_treat_undefined_conditions_as_outside() {
    // 「または」: x < 0 でも y ≥ 2 は塗る（どちらの順でも）。y ≤ ln x・y ≤ √x の側は x < 0 で塗らない
    for src in ["y<=ln(x)∨y>=2", "y>=2∨y<=ln(x)", "y<=sqrt(x)∨y>=2", "y>=2∨y<=sqrt(x)"] {
        let vs = rc3_vertices(&run_2d(src, (-3.0, 3.0)));
        assert!(vs.iter().any(|p| p[0] < -1.0 && p[1] > 2.5), "{src}: x < 0 の y ≥ 2 が無い");
        assert!(!vs.iter().any(|p| p[0] < -0.05 && p[1] < 1.95), "{src}: x < 0 の y < 2 を塗った {:?}", vs.iter().find(|p| p[0] < -0.05 && p[1] < 1.95));
    }
    // 集合の上の積分（条件を max_k min_j でまとめる道）: x < 0 は y ≤ √x が成り立たないので領域の外
    for (src, want) in [
        ("@intset((x,y), (x,y)∈⦃(x,y)∣0<=y,y<=sqrt(x),x<=1⦄)(1)", 2.0 / 3.0),
        ("@intset((x,y), (x,y)∈⦃(x,y)∣y<=sqrt(x),0<=y,x<=1⦄)(1)", 2.0 / 3.0),
        // RC11 の前は x < 0 の −1 ≤ y ≤ 0 も数えて 4.9 だった
        ("@intset((x,y), (x,y)∈⦃(x,y)∣-1<=y,y<=sqrt(x),x<=1⦄)(1)", 5.0 / 3.0),
    ] {
        let v = value_and_notes(src).0.unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-8, "{src} = {v}（正解 {want}）");
    }
    // 境界の上の積分の自己検査（面積を塗る所の式で求積する相手）も、x < 0 を数えない（√x の縁 x = 0 の線分が境界の候補に無い集合だけ注意）
    let (v, notes) = value_and_notes("@intset((x,y), (x,y)∈∂⦃(x,y)∣0<=y,y<=sqrt(x),x<=1⦄; {vec})((-y,x))");
    assert!((v.unwrap() - 4.0 / 3.0).abs() < 1e-8);
    assert!(!notes.contains("精度に注意"), "{notes}");
}

// ---------------------------------------------------------------- RC16

/// #367: 陽関数の右辺の桁落ち（y = 10²⁰ + x² − 10²⁰ は f64 で右辺がどこでも 0 になり、前は黙って y = 0 の線を描いた）は、
/// 右辺を厳密の道でまとめた式で描く（文書 22 の RC16。RC4 の陰関数と同じ判定・同じ読み方の行）。
/// 曲線は、まとめた式を書いた陽関数（y = x²・x = y² − 1）と同じ（頂点の差 10⁻⁶ 以内）。10¹⁵ は f64 で刻み 0.125 の階段だった
#[test]
fn rc16_explicit_cancellation_is_drawn_combined() {
    let cases: [(&str, &str, &str, &str); 5] = [
        ("y=10^(20)+x^(2)-10^(20)", "y=x^(2)", "10^{20}", "y=x^{2}"),
        ("y=(10^(20)+x^(2))-10^(20)", "y=x^(2)", "10^{20}", "y=x^{2}"),
        ("y=10^(15)+x^(2)-10^(15)", "y=x^(2)", "10^{15}", "y=x^{2}"),
        ("x^(2)-10^(30)+10^(30)=y", "y=x^(2)", "10^{30}", "y=x^{2}"),
        ("x=10^(20)+y^(2)-1-10^(20)", "x=y^(2)-1", "10^{20}", "x="),
    ];
    for (src, plain, big, drawn) in cases {
        let m = run_2d(src, (-2.0, 2.0));
        let reference = run_2d(plain, (-2.0, 2.0));
        assert_eq!(m.kind(), reference.kind(), "{src}");
        let vs = rc3_vertices(&m);
        assert!(vs.len() > 20, "{src}: 頂点 {}", vs.len());
        let gap = rc4_gap(&vs, &rc3_vertices(&reference));
        assert!(gap <= 1e-6, "{src}: {plain} の曲線との差 {gap:e}");
        let reading = m.ellipsis_reading();
        assert!(reading.contains("まとめて") && reading.contains(big) && reading.contains(drawn), "{src}: {reading}");
    }
    // 前の ignore のテスト（#367）の確かめ: 頂点が y = x² に乗る
    for src in ["y=10^(20)+x^(2)-10^(20)", "y=(10^(20)+x^(2))-10^(20)"] {
        let m = run_2d(src, (-2.0, 2.0));
        let vs = rc3_vertices(&m);
        let worst = vs.iter().map(|p| (p[1] - p[0] * p[0]).abs()).fold(0.0, f64::max);
        assert!(!vs.is_empty() && worst < 1e-3, "{src}: {}・y − x² の最大 {worst:e}（頂点 {}）", m.kind(), vs.len());
    }
}

/// まとめた値が 0 の右辺（(10²⁰ + x) − 10²⁰ − x は f64 で −x）は y = 0 の線。まとめた式は右辺の定義される所で切る
/// （10²⁰ + ln x + x² − 10²⁰ は、10²⁰ の無い y = ln x + x² と同じ x の範囲）
#[test]
fn rc16_zero_and_domain() {
    let m = run_2d("y=(10^(20)+x)-10^(20)-x", (-2.0, 2.0));
    let vs = rc3_vertices(&m);
    let worst = vs.iter().map(|p| p[1].abs()).fold(0.0, f64::max);
    assert!(vs.len() > 20 && worst < 1e-9, "y の最大 {worst:e}（頂点 {}）", vs.len());
    assert!(m.ellipsis_reading().contains("y=0"), "{}", m.ellipsis_reading());
    let range = |src: &str| {
        let m = run_2d(src, (-2.0, 2.0));
        let vs = rc3_vertices(&m);
        assert!(!vs.is_empty(), "{src}: {}", m.kind());
        let lo = vs.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let hi = vs.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        (lo, hi, m.ellipsis_reading())
    };
    let (lo, hi, reading) = range("y=10^(20)+ln(x)+x^(2)-10^(20)");
    let (want_lo, want_hi, _) = range("y=ln(x)+x^(2)");
    assert!(reading.contains("まとめて"), "{reading}");
    assert!((lo - want_lo).abs() <= 1e-6 && (hi - want_hi).abs() <= 1e-6, "x ∈ [{lo}, {hi}]、10²⁰ の無い式は [{want_lo}, {want_hi}]");
}

/// 3D の z = 10²⁰ + x² − 10²⁰ も、まとめた式 z = x² の面（前は z = 0 の平面）。z = x² と書いた面と同じ頂点
#[test]
fn rc16_explicit_cancellation_in_3d() {
    let m = run_3d("z=10^(20)+x^(2)-10^(20)", 2.0);
    let reference = run_3d("z=x^(2)", 2.0);
    assert_eq!(m.kind(), reference.kind());
    let vs = rc3_vertices(&m);
    assert!(vs.len() > 1000, "頂点 {}", vs.len());
    let worst = vs.iter().map(|p| (p[2] - p[0] * p[0]).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-3, "z − x² の最大 {worst:e}");
    assert!(rc4_gap(&vs, &rc3_vertices(&reference)) <= 1e-6);
    assert!(m.ellipsis_reading().contains("まとめて") && m.ellipsis_reading().contains("z=x^{2}"), "{}", m.ellipsis_reading());
}

/// 桁落ちの無い陽関数は今のまま（読み方の行なし）: 大きな値でも打ち消さない式（y = 10²⁰ + x²）、本当に 0 になる打ち消し
/// （sin²x + cos²x − 1・x − x。丸めは描く尺度より十分小さい）、ふつうの式
#[test]
fn rc16_explicit_without_cancellation_is_unchanged() {
    for src in ["y=sin(x)", "y=x^(2)+1", "y=sin(x)+cos(2x)/2", "y=10^(20)+x^(2)", "y=sin(x)^(2)+cos(x)^(2)-1", "y=x-x", "x=y^(3)-y", "y=10^(10)+x^(2)-10^(10)"] {
        let m = run_2d(src, (-2.0, 2.0));
        assert!(m.ellipsis_reading().is_empty(), "{src}: {}", m.ellipsis_reading());
    }
    for src in ["z=sin(x)cos(y)", "z=x^(2)-y^(2)"] {
        let m = run_3d(src, 2.0);
        assert!(m.ellipsis_reading().is_empty(), "{src}: {}", m.ellipsis_reading());
    }
}

/// まとめられない桁落ち（厳密の道で積分 ∫₀ˣ sin t³ dt を求められない）は、黙って y = 0 の線を描かずに「形を描けません」。
/// 同じ積分でも打ち消しが無ければ今どおり描く
#[test]
fn rc16_uncombinable_cancellation_says_so() {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    expand::set_view_box([-3.0, 3.0, -3.0, 3.0, -3.0, 3.0]);
    match graph_core::equation::compile("y=10^(20)+@int(t,0,x) sin(t^(3))-10^(20)") {
        Err(e) => assert_eq!(e, graph_core::equation::EXPLICIT_CANCELLED),
        Ok(p) => panic!("描いた: {}", p.kind_label()),
    }
    assert!(graph_core::equation::compile("y=@int(t,0,x) sin(t^(3))").is_ok());
    let _ = graph_core::ellipsis::take_readings();
}

// ---- RC12: 2 変数の erf の式（一覧の 354。x > 0, y > 0 でだけ定義）の面 ----

/// 一覧の 354（画面が式の欄から作る文のまま）
const RC12_SRC: &str = "z=x*((1)/(2))(1+ erf (((ln (x)+0.095y)/(0.3 sqrt(2y)))))-e^(-0.05y)*((1)/(2))(1+ erf (((ln (x)+0.005y)/(0.3 sqrt(2y)))))";

/// 値は Wolfram の 20 桁と合う（$(2, 1)$ など 10 点）。$x \le 0$・$y \le 0$ は値なし
#[test]
fn rc12_erf_values_match_wolfram() {
    use num_complex::Complex64 as C;
    let p = graph_core::equation::compile_vars(RC12_SRC.trim_start_matches("z="), &["x", "y"], &Params::new()).unwrap();
    // Wolfram: f[x_, y_] := x (1 + Erf[(Log[x] + 95/1000 y)/(3/10 Sqrt[2 y])])/2 - Exp[-5/100 y] (1 + Erf[(Log[x] + 5/1000 y)/(3/10 Sqrt[2 y])])/2
    let want = [
        ((2.0, 1.0), 1.0496522160757941),
        ((4.0, 4.0), 3.1825991899434143),
        ((5.0, 5.0), 4.2222542990774649),
        ((0.5, 0.5), 3.2874437202907929e-5),
        ((1.0, 0.001), 0.0038096419139524951),
        ((1.0, 1.0), 0.14231254785985830),
        ((3.0, 2.5), 2.1186804619228299),
        ((0.8, 4.0), 0.18163922520368843),
        ((1.5, 0.1), 0.50498770593257558),
        ((0.1, 5.0), 5.5067179659688754e-5),
    ];
    let pts: Vec<(f64, f64)> = want.iter().map(|w| w.0).chain([(-1.0, 1.0), (1.0, -1.0), (-2.0, -2.0), (3.0, 0.0)]).collect();
    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    p.eval_batch(&[&xs, &ys], &mut out);
    for (k, ((x, y), w)) in want.iter().enumerate() {
        assert!((out[k].re - w).abs() <= 1e-12 * w.abs().max(1.0) && out[k].im == 0.0, "f({x}, {y}) = {}（Wolfram {w}）", out[k]);
    }
    for (k, (x, y)) in pts.iter().enumerate().skip(want.len()) {
        assert!(out[k].re.is_nan(), "f({x}, {y}) = {} は値なしのはず", out[k]);
    }
}

/// 一覧の 354 の面（箱 ±5・細かさ 150）は $x > 0, y > 0$ の 1/4 の全体を覆い（xy への影の面積が 25、1 × 1 のマス 25 個のどれにも三角形がある）、
/// $x < 0$ か $y < 0$ の頂点は無い。頂点の高さは式の値と f32 の丸めの内で合う。
/// RC11 の前は途中の $\ln x$（$x < 0$）・$\sqrt{2y}$（$y < 0$）の複素数の値で、erf の引数が大きく erf ≈ ±1 になる所が実数に見え、
/// $x < 0$ にも面を描いていた（細かさ 150 で 39,489 個のうち 24,372 個が $x < 0$。
/// 計算も 3.1 秒 → RC11 の後 0.2 秒）。約束を切ると今もそう描く（細かさ 40 で確かめる）。
/// 画面で「細い帯だけ」に見えたのは、既定の視点（[1.1, −1.5, 0.9]）から面の大部分（$x > 1$ のほぼ平らな斜面）をほぼ真横に見るため
/// （面積の 71 % が 1° 未満。catalog-check の `view` で別の向きから撮る）
#[test]
fn rc12_erf_surface_fills_the_quadrant() {
    use num_complex::Complex64 as C;
    let m = run_3d(RC12_SRC, 5.0);
    let pos = m.positions();
    let idx = m.indices();
    let vs: Vec<[f64; 3]> = pos.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect();
    assert!(vs.len() > 5000, "頂点 {}", vs.len());
    assert!(vs.iter().all(|v| v[0] >= 0.0 && v[1] >= 0.0), "x < 0 か y < 0 の頂点 {:?}", vs.iter().find(|v| v[0] < 0.0 || v[1] < 0.0));
    let mut area = 0.0;
    let mut cells = [[0usize; 5]; 5];
    for t in idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| vs[t[k] as usize]);
        area += ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0;
        let (cx, cy) = ((a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0);
        cells[(cx as usize).min(4)][(cy as usize).min(4)] += 1;
    }
    assert!((24.99..=25.0 + 1e-4).contains(&area), "xy への影の面積 {area}（1/4 の全体は 25）");
    assert!(cells.iter().flatten().all(|&c| c >= 100), "1 × 1 のマスの三角形の数 {cells:?}");
    // 頂点の高さと、頂点の (x, y) での式の値
    let p = graph_core::equation::compile_vars(RC12_SRC.trim_start_matches("z="), &["x", "y"], &Params::new()).unwrap();
    let xs: Vec<f64> = vs.iter().map(|v| v[0]).collect();
    let ys: Vec<f64> = vs.iter().map(|v| v[1]).collect();
    let mut out = vec![C::new(0.0, 0.0); vs.len()];
    p.eval_batch(&[&xs, &ys], &mut out);
    let worst = vs.iter().zip(&out).map(|(v, f)| (v[2] - f.re).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-5, "頂点の高さと式の値の差の最大 {worst:e}");
    let top = vs.iter().map(|v| v[2]).fold(f64::NEG_INFINITY, f64::max);
    assert!((top - 4.2222543).abs() < 1e-4, "高さの最大 {top}（f(5, 5) = 4.2222543）");
    // 約束を切ると x < 0 にも面がある（RC11 の前の絵）
    let before = graph_core::eval::with_real_strict(false, || {
        graph_core::mesh::set_fixed_timing(true);
        definitions("");
        plot(
            RC12_SRC, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 40, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{RC12_SRC} が描けない"))
    });
    assert!(rc3_vertices(&before).iter().any(|v| v[0] < -1.0), "約束を切ると x < 0 にも面があるはず");
}

/// 2D の z = f(x, y) の塗りは、画素ごとの値の式でも渡す: 頂点の値だけで塗ると、縮小したとき本当は無い円や縞が並ぶ。
/// GLSL に移せない式と、塗らない式（定数）には付けない
#[test]
fn flat_heights_are_also_given_per_pixel() {
    for src in ["z = sin(x^2 + y^2)", "z = floor(x + y)", "z = x y", "z = sqrt(1 - x^2 - y^2)"] {
        let m = run_2d(src, (-10.0, 10.0));
        assert!(m.kind().contains("値で塗り分け"), "{src}: {}", m.kind());
        let info = m.gpu2d_info();
        assert!(m.gpu2d_glsl().starts_with("#define G_VALUE 1\n") && info.len() == 4 && info[0] == 1 && info[3] == 1, "{src}: {info:?}");
        // 計算した図形（値の範囲・カーソルの値に使う）も残る
        assert!(!m.positions().is_empty(), "{src}");
    }
    for src in ["z = 1", "z = gamma(x + y)"] {
        assert!(run_2d(src, (-10.0, 10.0)).gpu2d_glsl().is_empty(), "{src}");
    }
}
