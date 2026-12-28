//! 数値計算の判定で、黙って間違った結果を出していたもの（第 3 段階 3b）。
//! 式は利用者が打つ LaTeX を `web/src/lib/latex.ts` で変換したもの

use graph_core::equation::eval_constant;

fn close(src: &str, want: f64, rel: f64) {
    match eval_constant(src) {
        Ok(v) => assert!((v - want).abs() <= rel * want.abs().max(f64::MIN_POSITIVE), "{src}: {v} （正しくは {want}）"),
        Err(e) => panic!("{src}: {e}（正しくは {want}）"),
    }
}

/// ゼータ関数の自明な零点（負の偶数）はちょうど 0。近くでは零点をまたいで符号が変わる（#149）
#[test]
fn zeta_trivial_zeros() {
    for s in ["zeta(-2)", "zeta(-40)", "zeta(-60)", "zeta(-200)", "dirichletEta(-40)", "dirichletEta(-60)"] {
        assert_eq!(eval_constant(s), Ok(0.0), "{s}");
    }
    // ζ'(−40) = (20)! … = 40! ζ(41) / (2 (2π)⁴⁰) ≈ 4.8241448354828e15。2 次の項（ζ''(−40)/2 · 10⁻¹² ≈ −9×10³）まで含めて相対 10⁻⁵
    let d = 4.824_144_835_482_831e15;
    close("zeta(-40.000001)", -d * 1e-6, 1e-5);
    close("zeta(-39.999999)", d * 1e-6, 1e-5);
    // 負の奇数 ζ(1 − 2n) = −B₂ₙ/(2n) は今までどおり
    close("zeta(-1)", -1.0 / 12.0, 1e-13);
    close("zeta(-3)", 1.0 / 120.0, 1e-13);
    close("zeta(-21)", -281.460_144_927_536_25, 1e-12);
    close("zeta(-41)", -2.004_031_065_651_625_2e16, 1e-12);
}

fn crit(src: &str, r: f64) -> String {
    graph_core::definitions("");
    let m = graph_core::plot(
        src, &[-r, r, -r, r, -r, r], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    m.kind().to_string()
}

/// 平坦な停留点（f′ の重根）で、0 でない最初の導関数の階数の偶奇を取り違えない（#117）。
/// ニュートン法が 1 回に 0.8 倍（x⁶）しか近づかず、−1.5×10⁻⁸ に残った点で f⁽⁵⁾ = 720x ≠ 0 と見ていた
#[test]
fn flat_critical_points() {
    for r in [3.0, 6.0] {
        let k = crit("@crit(x^(6))", r);
        assert!(k.contains("1 個") && k.contains("x = 0: 極小 f = 0（f″ = f‴ = f⁽⁴⁾ = f⁽⁵⁾ = 0, f⁽⁶⁾ = 720 > 0）"), "{k}");
        let k = crit("@crit(-x^(6))", r);
        assert!(k.contains("x = 0: 極大 f = 0（f″ = f‴ = f⁽⁴⁾ = f⁽⁵⁾ = 0, f⁽⁶⁾ = −720 < 0）"), "{k}");
        let k = crit("@crit(x^(8))", r);
        assert!(k.contains("x = 0: 極小 f = 0（f″ = f‴ = f⁽⁴⁾ = f⁽⁵⁾ = f⁽⁶⁾ = f⁽⁷⁾ = 0, f⁽⁸⁾ = 40320 > 0）"), "{k}");
        // x⁷ は極大と出ていた（f⁽⁶⁾ = 5040x < 0）
        let k = crit("@crit(x^(7))", r);
        assert!(k.contains("x = 0: 極値でない f = 0（f″ = f‴ = f⁽⁴⁾ = f⁽⁵⁾ = f⁽⁶⁾ = 0, f⁽⁷⁾ = 5040 ≠ 0"), "{k}");
        let k = crit("@crit((x-0.3)^(6))", r);
        assert!(k.contains("x = 0.3: 極小"), "{k}");
        // 展開した (x − 0.3)⁶: f′ の丸め誤差で、0.2〜0.4 に 50 個の停留点が散らばっていた
        let k = crit("@crit(x^(6)-1.8x^(5)+1.35x^(4)-0.54x^(3)+0.1215x^(2)-0.01458x+0.000729)", r);
        assert!(k.contains("1 個") && k.contains("x = 0.3: 極小"), "{k}");
        // 今までどおり
        assert!(crit("@crit(x^(4))", r).contains("x = 0: 極小 f = 0（f″ = f‴ = 0, f⁽⁴⁾ = 24 > 0）"));
        assert!(crit("@crit(x^(3))", r).contains("x = 0: 極値でない"));
        assert!(crit("@crit(x^(5))", r).contains("x = 0: 極値でない"));
        let k = crit("@crit(x^(6)+x^(7))", r);
        assert!(k.contains("x = −0.857143: 極大") && k.contains("x = 0: 極小"), "{k}");
        // 近い 2 つの単根の停留点（±10⁻⁴）は、間の f″ = 0 の点へ動かさない
        let k = crit("@crit(x^(3)-3*10^(-8) x)", r);
        assert!(k.contains("x = −0.0001: 極大"), "{k}");
    }
    // 2 変数: 探すときの減衰で (±0.016, 0) に止まり、「極小」が 2 つ出ていた。原点の 1 点（ヘッセ行列は退化しているが、後の次数まで見ると極小）
    for src in ["@crit(x^(6)+y^(2))", "@crit(x^(4)+y^(2))"] {
        let k = crit(src, 3.0);
        assert!(k.contains("1 個") && k.contains("(0, 0): 極小 f = 0（det H = 0"), "{k}");
    }
    // 座標軸に沿って続く停留点は、今までどおり続いていると知らせる
    assert!(crit("@crit(sin(x) sin(y) sin(z))", 3.0).contains("線・面に沿って続いている可能性"));
}

/// 描けたら説明（式の行に出す文）、描けなければエラーの文
fn row(src: &str, defs: &str) -> Result<String, String> {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    graph_core::equation::compile(src)?;
    drop(_d);
    graph_core::definitions(defs);
    let m = graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .map_err(|_| format!("{src} が描けない"))?;
    Ok(m.kind().to_string())
}

/// 展開点で関数が定義されていない・要求した次数まで微分できないテイラー多項式を作らない（#116）
#[test]
fn taylor_needs_derivatives() {
    let fails = |src: &str, defs: &str, why: &str| match row(src, defs) {
        Ok(k) => panic!("{src}: {k} を描いた（「{why}」と出すはず）"),
        Err(e) => assert!(e.contains(why), "{src}: 「{e}」（「{why}」と出すはず）"),
    };
    let poly = |src: &str, defs: &str, want: &str| match row(src, defs) {
        Ok(k) => assert!(k.contains(want), "{src}: {k}（{want} のはず）"),
        Err(e) => panic!("{src}: {e}（{want} のはず）"),
    };
    // |x| の原点: f′ は左右で −1 と 1（T₃ = 0 と出ていた）。0 次は作れる
    fails("y = @taylor(abs(x), x, 0, 3)", "", "x = 0 で f′ の左の極限 −1 と右の極限 1 が違うので、f′ は存在しません。1 次以上のテイラー多項式は作れません（0 次までなら作れます）");
    poly("y = @taylor(abs(x), x, 0, 0)", "", "T₀(x) = 0");
    poly("y = @taylor(abs(x), x, 1, 3)", "", "T₃(x) = 1 + (x − 1)");
    // √x・ln x の原点（説明のない空の図だった）
    fails("y = @taylor(sqrt(x), x, 0, 3)", "", "x = 0 に近づくと f′ が発散するので、f′ は存在しません");
    fails("y = @taylor(ln(x), x, 0, 3)", "", "x = 0 で f の値がありません");
    fails("y = @taylor(1/x, x, 0, 2)", "", "x = 0 で f の値がありません");
    fails("y = @taylor(sin(x)/x, x, 0, 4)", "", "極限は 1 なので、場合分けで値を決めれば展開できます");
    // 何階まで微分できるか
    fails("y = @taylor(x abs(x), x, 0, 3)", "", "f″ は存在しません。2 次以上");
    poly("y = @taylor(x abs(x), x, 0, 1)", "", "T₁(x) = 0");
    fails("y = @taylor(abs(x)^(3), x, 0, 3)", "", "f‴ は存在しません。3 次以上");
    fails("y = @taylor(max(x,0), x, 0, 2)", "", "f′ は存在しません");
    fails("y = @taylor(f, x, 0, 3)", "f(x) = @cases(x^(2), x < 0; x^(3))", "f″ の左の極限 2 と右の極限 0 が違う");
    // 値が飛ぶ所
    fails("y = @taylor(floor(x), x, 0, 2)", "", "f は連続でなく、1 次以上");
    fails("y = @taylor(sign(x), x, 0, 1)", "", "f は連続でなく");
    poly("y = @taylor(floor(x), x, 0.5, 2)", "", "T₂(x) = 0");
    // 極に丸めの分だけ近い中心
    fails("y = @taylor(tan(x), x, pi/2, 2)", "", "発散する");
    // 1 点だけ値を決めた場合分け: 決めた枝の導関数（0）でなく、まわりからの極限を使う（T₄ = 1 と出ていた）
    poly("y = @taylor(f, x, 0, 4)", "f(x) = @cases(1, x = 0; sin(x)/x)", "T₄(x) = 1 − 0.166667x² + 0.008333x⁴");
    // 多変数
    fails("z = @taylor(abs(x)+y^(2), (x,y), (0,0), 2)", "", "∂f/∂x の極限が、近づく向きによって違う（−1 と 1）");
    poly("z = @taylor(abs(x)+y^(2), (x,y), (1,0), 2)", "", "T₂(x, y) = 1 + (x − 1) + y²");
    // なめらかな関数は今までどおり
    poly("y = @taylor(sin(x), x, 0, 5)", "", "T₅(x) = x − x³/6 + x⁵/120");
    poly("y = @taylor(besselJ(0,x), x, 0, 4)", "", "T₄(x) = 1 − x²/4 + x⁴/64");
    poly("y = @taylor(gamma(x), x, 1, 3)", "", "T₃(x) = 1 − 0.577216(x − 1) + 0.989056(x − 1)² − 0.907479(x − 1)³");
}

/// 2D の曲線の頂点（区切りの NaN を除く）と白丸
fn curve(src: &str, defs: &str) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    graph_core::definitions(defs);
    let mut m = graph_core::plot(
        src, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let holes = m.take_holes().chunks_exact(3).map(|p| [p[0], p[1]]).collect();
    let verts = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect();
    (verts, holes)
}

fn at(points: &[[f32; 2]], q: [f32; 2]) -> bool {
    points.iter().any(|p| (p[0] - q[0]).abs() < 1e-5 && (p[1] - q[1]).abs() < 1e-5)
}

/// 導関数が存在しない点（折れ目・段差）は、曲線から除いて白丸にする（#161）
#[test]
fn derivative_gaps() {
    // |x| の原点: 左右の極限 −1 と 1 に白丸。(0, 0) の点は描かない
    for (src, defs) in [("y = @diff(x) abs(x)", ""), ("y = f'(x)", "f(x) = abs(x)"), ("y = f'(x)", "f(x) = @cases(-x, x < 0; x)")] {
        let (verts, holes) = curve(src, defs);
        assert!(at(&holes, [0.0, -1.0]) && at(&holes, [0.0, 1.0]) && holes.len() == 2, "{src} {defs}: {holes:?}");
        assert!(!at(&verts, [0.0, 0.0]), "{src} {defs}: (0, 0) を描いた");
    }
    let (verts, holes) = curve("y = @diff(x) min(x, -x)", "");
    assert!(at(&holes, [0.0, 1.0]) && at(&holes, [0.0, -1.0]) && !at(&verts, [0.0, 0.0]), "min: {holes:?}");
    // floor の段差: 整数ごとに白丸
    let (_, holes) = curve("y = @diff(x) floor(x)", "");
    for k in -2..=2 {
        assert!(at(&holes, [k as f32, 0.0]), "floor の {k}: {holes:?}");
    }
    // |x| の 2 階の導関数も原点に無い
    let (_, holes) = curve("y = @diff(x, 2) abs(x)", "");
    assert!(at(&holes, [0.0, 0.0]), "|x|″: {holes:?}");
    // 導関数が存在する所は、今までどおり描く（|x|³ の導関数 3x|x|、x|x| の導関数 2|x|）
    for src in ["y = @diff(x) abs(x)^(3)", "y = @diff(x) (x abs(x))"] {
        let (verts, holes) = curve(src, "");
        assert!(holes.is_empty() && at(&verts, [0.0, 0.0]), "{src}: {holes:?}");
    }
    // 段差に掛けた式が 0 になる所では、導関数が存在する（#205）: |x|³″ = 6|x|、(x² sign x)″ = 6|x|、|x|²″ = 2
    for (src, y) in [("y = @diff(x, 2) abs(x)^(3)", 0.0), ("y = @diff(x, 2) (sign(x) x^(3))", 0.0), ("y = @diff(x, 2) abs(x)^(2)", 2.0)] {
        let (verts, holes) = curve(src, "");
        assert!(holes.is_empty() && at(&verts, [0.0, y]), "{src}: {holes:?}");
    }
    // 0 にならなければ、今までどおり存在しない（(x + 1) sign(x) は原点で跳ぶ）
    let (verts, holes) = curve("y = @diff(x) ((x+1) sign(x))", "");
    assert!(at(&holes, [0.0, -1.0]) && at(&holes, [0.0, 1.0]) && !at(&verts, [0.0, 0.0]), "(x+1) sign x: {holes:?}");
    // 関数そのもの: |x| には白丸を付けない。sign(x) は跳びの両端だけに白丸（文書 25 の FV20。⚙ で外せば付けない）
    assert!(curve("y = abs(x)", "").1.is_empty());
    let (verts, holes) = curve("y = sign(x)", "");
    assert!(at(&holes, [0.0, -1.0]) && at(&holes, [0.0, 1.0]) && holes.len() == 2 && at(&verts, [0.0, 0.0]), "sign x: {holes:?}");
    graph_core::view_settings("jumps=false");
    assert!(curve("y = sign(x)", "").1.is_empty());
    // 除いた点（分母が 0）の導関数の穴も今までどおり
    let (_, holes) = curve("y = @diff(x) ((x^(2)-1)/(x-1))", "");
    assert!(at(&holes, [1.0, 1.0]) && holes.len() == 1, "{holes:?}");
}

/// 小さい振幅の振動を、収束と取り違えない（#115）。振動・判定不能のときは値を出さない
#[test]
fn small_oscillations_have_no_limit() {
    for src in [
        "@lim(x,0) (10^(-9) sin(1/x))",
        "@lim(x,0) (1+10^(-9) sin(1/x))",
        "@lim(x,0) (10^(-12) sin(1/x))",
        "@lim(n,∞) (1+10^(-9) (-1)^n)",
        "@lim(n,∞) (10^(-9) (-1)^n)",
        "@lim(x,∞) (10^(-9) sin(x))",
        // 今までどおり
        "@lim(x,0) sin(1/x)",
        "@lim(n,∞) (-1)^n",
    ] {
        match eval_constant(src) {
            Ok(v) => panic!("{src}: {v} に収束と出した"),
            Err(e) => assert!(e.contains("振動"), "{src}: {e}"),
        }
    }
    // 減衰する振動・桁落ちのある式は、今までどおり極限がある
    close("@lim(n,∞) (-1)^n/n", 0.0, 1e-9);
    close("@lim(x,0) (1+10^(-9) x sin(1/x))", 1.0, 1e-12);
    close("@lim(x,∞) (1 + sin(x)/x)", 1.0, 1e-12);
    close("@lim(x,0) (1+x)^(1/x)", std::f64::consts::E, 1e-10);
    close("@lim(x,∞) (sqrt(x^2+x)-x)", 0.5, 1e-10);
    close("@lim(n,∞) n (sqrt(n^2+1)-n)", 0.5, 1e-9);
    close("@lim(x,0) (tan(x)-sin(x))/x^3", 0.5, 1e-10);
    assert!(eval_constant("@lim(x,0) (10^(-9) x sin(1/x))").is_ok_and(|v| v.abs() < 1e-20));
}

fn kind_with(src: &str, params: &[(&str, f64)]) -> String {
    graph_core::definitions("");
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
    .kind()
    .to_string()
}

/// 成分が整数・有限桁の小数の行列式は正確に。そうでなければ、丸め誤差より小さい値を 0 と言い切らない（#123）
#[test]
fn determinants_without_cancellation() {
    let det = |src: &str| eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    // (N + 1)(N − 1) − N² = −1（0 と出ていた）。列を入れ替えると 1、同じ列が 2 本なら 0
    assert_eq!(det("@det(⟦100000001,100000000;100000000,99999999⟧)"), -1.0);
    assert_eq!(det("@det(⟦100000000,100000001;99999999,100000000⟧)"), 1.0);
    assert_eq!(det("@det(⟦100000001,100000001;100000000,100000000⟧)"), 0.0);
    assert_eq!(det("@det(⟦1,2;3,4⟧)"), -2.0);
    assert_eq!(det("@det(⟦2,-1,0;-1,2,-1;0,-1,2⟧)"), 4.0);
    assert_eq!(det("@det(⟦0.1,0.2;0.3,0.4⟧)"), -0.02);
    assert_eq!(det("@det(⟦1.1,2.2;0.5,1⟧)"), 0.0);
    // 逆行列も正確な行列式で割る: ⟦N+1, N; N, N−1⟧⁻¹ = ⟦−(N−1), N; N, −(N+1)⟧
    assert_eq!(det("⟦1,0⟧ @inv(⟦100000001,100000000;100000000,99999999⟧) (1,0)"), -99999999.0);
    let k = kind_with("@det(⟦100000001,100000000;100000000,99999999⟧)", &[]);
    assert!(k.starts_with("det = −1（"), "{k}");
    // スライダーの値でも
    let k = kind_with("@det(⟦a+1,a;a,a-1⟧)", &[("a", 100000000.0)]);
    assert!(k.starts_with("det = −1（"), "{k}");
    // √2 を含む特異な行列: 計算した値は 4×10⁻¹⁶ で、0 と言い切らない
    let k = kind_with("@det(⟦sqrt(2),1;2,sqrt(2)⟧)", &[]);
    assert!(k.starts_with("det ≈ 0（丸め誤差の見積もり") && k.contains("0 かどうかは確かめられない"), "{k}");
    // 誤差より十分大きい値は、今までどおり
    let k = kind_with("@det(⟦sqrt(2),1;1,sqrt(2)⟧)", &[]);
    assert!(k.starts_with("det = 1（"), "{k}");
}

/// 小数点以下 12 桁の成分も正確に。0 でない小さい値を「0」と書かない（#123）
#[test]
fn small_determinants_are_not_shown_as_zero() {
    assert_eq!(eval_constant("@det(⟦1,1;1,1.000000000001⟧)"), Ok(1e-12));
    let k = kind_with("@det(⟦1,1;1,1.000000000001⟧)", &[]);
    assert!(k.starts_with("det = 1×10⁻¹²（"), "{k}");
    let k = kind_with("@det(⟦1,1;1,0.999999999999⟧)", &[]);
    assert!(k.starts_with("det = −1×10⁻¹²（"), "{k}");
}

/// (塗りの三角形, 実線の点, 点線の点)
fn region(src: &str, flat: bool) -> (usize, usize, usize) {
    graph_core::definitions("");
    let mut m = graph_core::plot(
        src, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let count = |v: Vec<f32>| v.chunks_exact(3).filter(|p| p[0].is_finite()).count();
    (m.indices().len() / 3, count(m.take_outline()), count(m.take_outline_dashed()))
}

/// 厳密な不等式で空集合になる領域に、偽の境界・面積 0 の三角形を出さない（#139）
#[test]
fn empty_strict_regions() {
    for src in ["x>0,x<=0", "x>0,x<0", "x>0.3,x<=0.3", "x^(2)+y^(2)<0", "y>x^(2), y<x^(2)"] {
        assert_eq!(region(src, true), (0, 0, 0), "{src}");
    }
    // 3D の投影
    assert_eq!(region("0<z<=0", true), (0, 0, 0));
    assert_eq!(region("0<z<=0", false).0, 0);
    // 対照: ≤ どうしは直線 x = 0.3、x² + y² ≤ 0 は原点の点、x² + y² > 0 は原点を除いた平面（原点に点線の印）
    let (_, solid, _) = region("x>=0.3,x<=0.3", true);
    assert!(solid > 0, "x ≥ 0.3, x ≤ 0.3 の直線");
    // 原点だけの集合は、黒丸の印（文書 11 の BD2 から。前は長さ 0 の実線）
    let mut m = graph_core::plot("x^(2)+y^(2)<=0", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0).ok().unwrap();
    let marks = m.take_marks();
    assert!(marks.len() == 3 && marks.iter().all(|v| v.abs() < 1e-6), "原点: {marks:?}");
    // 原点を除いた平面は、原点に白丸（文書 11 の BD2 から。前は長さ 0 の点線）
    let (fill, _, _) = region("x^(2)+y^(2)>0", true);
    let mut m = graph_core::plot("x^(2)+y^(2)>0", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0).ok().unwrap();
    let holes = m.take_holes();
    assert!(fill > 0 && holes.len() == 3 && holes.iter().all(|v| v.abs() < 1e-6), "原点を除いた平面: {fill} {holes:?}");
    let (fill, _, dashed) = region("x>0", true);
    assert!(fill > 0 && dashed > 0, "x > 0 の半平面と点線の境目");
    assert!(region("0<z<=0.3", true).0 > 0, "0 < z ≤ 0.3 の投影");
}

/// 連立方程式の点（重なりを除いた座標）
fn solutions(src: &str, flat: bool, res: u32) -> Vec<[f32; 3]> {
    graph_core::definitions("");
    let m = graph_core::plot(
        src, &[-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], res, res, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let mut v: Vec<[f32; 3]> = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect();
    v.dedup();
    v
}

/// 接する手前の近い 2 つの交点、近い 2 つの解を 1 つにしない（#141）
#[test]
fn close_intersections_stay_apart() {
    // x = ±√(1 − 0.9999999²) ≈ ±0.0004472136（細かさ 48・80・120 で 0 個、160 で 1 個だった）
    let r = (1.0f64 - 0.9999999f64 * 0.9999999).sqrt() as f32;
    for res in [48, 80, 120, 160] {
        let p = solutions("x^(2)+y^(2)=1,y=0.9999999", true, res);
        assert_eq!(p.len(), 2, "細かさ {res}: {p:?}");
        assert!(p.iter().all(|q| (q[0].abs() - r).abs() < 1e-7 && (q[1] - 0.9999999).abs() < 1e-6), "細かさ {res}: {p:?}");
    }
    // 接しない・接する・ふつうに交わる
    assert!(solutions("x^(2)+y^(2)=1,y=1.000001", true, 80).is_empty());
    assert_eq!(solutions("x^(2)+y^(2)=1,y=1", true, 80).len(), 1);
    assert_eq!(solutions("x^(2)+y^(2)=1,y=0.99", true, 80).len(), 2);
    // 3D: 原点と (0.01, 0, 0)。多項式でない式（数値で探す道）でも、マスの幅より近い 2 つの解を分ける
    for (src, want) in [("x(x-0.01)=0,y=0,z=0", 2), ("x(x-0.001)=0,y=0,z=0", 2), ("sin(x)(x-0.01)=0,y=0,z=0", 4)] {
        for res in [24, 48, 80] {
            let p = solutions(src, false, res);
            assert_eq!(p.len(), want, "{src} 細かさ {res}: {p:?}");
            assert!(p.iter().any(|q| q[0].abs() < 1e-6) && p.iter().any(|q| q[0] > 0.0 && q[0] < 0.011), "{src}: {p:?}");
        }
    }
}

/// ほぼ特異な行列の階数・零空間（#124。計画 `docs/plan-stage3b-kernel.md` の 3 章）。
/// 成分が有限桁の小数なら正確に、そうでなければ特異値の比 10⁻⁹ で、丸め誤差より大きい特異値を 0 とみなしたら「≈」と判定基準
#[test]
fn nearly_singular_kernels() {
    let point = "ker A = {0}（0 次元。原点）";
    let line = "ker A = span{(1, −1)}、(x, y) = t(1, −1)、x + y = 0（1 次元。直線）";
    // 1 + 10⁻¹² は直線と出ていた。行列全体を 10⁶ 倍・10⁻⁶ 倍しても、スライダーの値でも同じ
    for src in [
        "@ker(⟦1,1;1,1.00000001⟧)",
        "@ker(⟦1,1;1,1.000000000001⟧)",
        "@ker(⟦1000000,1000000;1000000,1000000.000001⟧)",
        "@ker(⟦0.000001,0.000001;0.000001,0.000001000000000001⟧)",
        "@ker(⟦1,2,3;4,5,6;7,8,9.000000001⟧)",
    ] {
        assert_eq!(kind_with(src, &[]), point, "{src}");
    }
    assert_eq!(kind_with("@ker(⟦1,1;1,1+k⟧)", &[("k", 1e-12)]), point);
    assert_eq!(kind_with("@ker(⟦1,1;1,1+k⟧)", &[("k", 0.0)]), line);
    assert_eq!(kind_with("@ker(⟦1,1;1,1⟧)", &[]), line);
    assert_eq!(kind_with("@rank(⟦1,1;1,1.000000000001⟧)", &[]), "rank = 2（高さがこの値の平面）");
    assert!(kind_with("@ker(⟦1,2,3;4,5,6;7,8,9⟧)", &[]).starts_with("ker A = span{(1, −2, 1)}"));
    // √2 のちょうど特異な行列: 0 とみなした特異値は丸め誤差の程度なので「≈」を付けない
    let k = kind_with("@ker(⟦sqrt(2),1;2,sqrt(2)⟧)", &[]);
    assert!(k.starts_with("ker A = span{(0.707107, −1)}") && !k.contains("数値の階数"), "{k}");
    // 丸め誤差より大きい特異値（4.7×10⁻¹³）を 0 とみなしたら「≈」と判定基準
    let note = "数値の階数。特異値 4.7×10⁻¹³ が最大（3）の 10⁻⁹ 倍以下なので 0 とみなした";
    let k = kind_with("@ker(⟦sqrt(2),1;2,sqrt(2)+10^(-12)⟧)", &[]);
    assert!(k.starts_with("ker A ≈ span{(0.707107, −1)}") && k.contains(&format!("（1 次元。直線。{note}）")), "{k}");
    let k = kind_with("Im(⟦sqrt(2),1;2,sqrt(2)+10^(-12)⟧)", &[]);
    assert!(k.starts_with("Im A ≈ span{") && k.contains(note), "{k}");
    assert_eq!(kind_with("@rank(⟦sqrt(2),1;2,sqrt(2)+10^(-12)⟧)", &[]), format!("rank ≈ 1（{note}。高さがこの値の平面）"));
    assert_eq!(kind_with("@dim(@ker(⟦sqrt(2),1;2,sqrt(2)+10^(-12)⟧))", &[]), format!("dim ≈ 1（{note}。高さがこの値の平面）"));
    // 値（dim ker・rank）も同じ判定
    assert_eq!(eval_constant("@dim(@ker(⟦1,1;1,1.000000000001⟧))"), Ok(0.0));
    assert_eq!(eval_constant("@rank(⟦1,1;1,1.000000000001⟧)"), Ok(2.0));
    assert_eq!(eval_constant("@rank(⟦sqrt(2),1;2,sqrt(2)⟧)"), Ok(1.0));
}
