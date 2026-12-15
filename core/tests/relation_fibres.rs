//! 「写像か」の色分け（`docs/plan-relations.md` の RL8）: 列（行）ごとのファイバーの点の数・情報の行の区間・平面の写像の単射の反例。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`、矢印の書き方は `@arrow`）で書く

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::multiplicity::count_fibres;
use graph_core::relation;
use graph_core::relation::judge::fibres::{count_relation, show, Spec, OFF_CARRIER};
use graph_core::relation::judge::{self, Grade, Indicator, INJECTIVE};

/// 定義を入れて、名前 `name` の個数の画像の値（列ごとの (数, 確かさ)）と情報の行の並び
fn counted(defs: &str, name: &str, view: [f64; 4], n: usize, by_y: bool) -> (Vec<(f32, f32)>, Vec<f64>) {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    let (raster, info) = count_relation(&r, &params, view, n, by_y).expect("数えられない");
    assert_eq!((raster.w, raster.h), if by_y { (1, n) } else { (n, 1) });
    (raster.data.chunks(2).map(|c| (c[0], c[1])).collect(), info)
}

/// 列 i の中心
fn center(lo: f64, hi: f64, n: usize, i: usize) -> f64 {
    lo + (i as f64 + 0.5) * (hi - lo) / n as f64
}

/// 情報の行の続き (始め, 終わり, 個数)
fn runs(info: &[f64]) -> Vec<(f64, f64, f64)> {
    info[6..].chunks(4).map(|c| (c[0], c[1], c[2])).collect()
}

#[test]
fn circle_columns() {
    // x² + y² = 1（[−2, 2]、400 列）: |x| < 1 の列は 2 個、|x| > 1 は 0 個（x = ±1 のとなりの列を除いて全部）
    let (n, view) = (400, [-2.0, 2.0, -2.0, 2.0]);
    let (cells, info) = counted("R= ⦃(x,y)∣x^(2)+y^(2)=1⦄", "R", view, n, false);
    let mut bad = Vec::new();
    for (i, &(k, sure)) in cells.iter().enumerate() {
        let x = center(-2.0, 2.0, n, i);
        if (x.abs() - 1.0).abs() < 1.5 * 4.0 / n as f64 {
            continue;
        }
        let want = if x.abs() < 1.0 { 2.0 } else { 0.0 };
        if k != want || sure != 1.0 {
            bad.push((x, k, sure));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
    // 情報の行: [−2, −1) で 0、(−1, 1) で 2、(1, 2] で 0。端は二分法で 10⁻³ まで
    let rs: Vec<(f64, f64, f64)> = runs(&info).into_iter().filter(|r| r.1 - r.0 > 0.05).collect();
    assert_eq!(rs.len(), 3, "{rs:?}");
    assert_eq!((rs[0].2, rs[1].2, rs[2].2), (0.0, 2.0, 0.0));
    assert!((rs[0].1 + 1.0).abs() < 1e-3 && (rs[1].1 - 1.0).abs() < 1e-3, "{rs:?}");
    assert_eq!((info[0], info[1], info[2], info[3]), (0.0, -2.0, 2.0, n as f64));
}

#[test]
fn parabola_rows() {
    // y = x² の y ごと: y > 0 で 2 個、y < 0 で 0 個
    let (n, view) = (200, [-2.0, 2.0, -2.0, 2.0]);
    let (cells, _) = counted("R= ⦃(x,y)∣y=x^(2)⦄", "R", view, n, true);
    for (i, &(k, _)) in cells.iter().enumerate() {
        let y = center(-2.0, 2.0, n, i);
        let want = if y > 0.0 { 2.0 } else { 0.0 };
        assert_eq!(k as f64, want, "y = {y}");
    }
    // 素の入口（count_fibres）も同じ数
    let params = Params::new();
    let _d = install(Defs::parse("R= ⦃(x,y)∣y=x^(2)⦄", &params));
    let r = relation::of("R").unwrap();
    let ind = Indicator::of(&r, &params).unwrap().with_scale(4.0);
    let raster = count_fibres(&ind, view, n, true);
    let plain: Vec<f32> = raster.data.chunks(2).map(|c| c[0]).collect();
    assert_eq!(plain, cells.iter().map(|c| c.0).collect::<Vec<_>>());
}

#[test]
fn intervals_and_carriers() {
    // x ≤ y: どの列も区間（無限 −1）
    let (cells, _) = counted("R= ⦃(x,y)∣x<=y⦄", "R", [-5.0, 5.0, -5.0, 5.0], 50, false);
    assert!(cells.iter().all(|c| c.0 == -1.0), "{cells:?}");
    // 定義域 [−2, 2]・終域 [0, 1] の x²: 定義域の外は塗らない（NaN）、|x| > 1 は 0 個、|x| < 1 は 1 個
    let (cells, info) = counted("@arrow k= ⦃(x,y)∣((x,y)∈[-2,2]×[0,1])∧(y=x^(2))⦄", "k", [-5.0, 5.0, -5.0, 5.0], 100, false);
    for (i, &(k, _)) in cells.iter().enumerate() {
        let x = center(-5.0, 5.0, 100, i);
        if x.abs() > 2.0 {
            assert!(k.is_nan() || k == OFF_CARRIER as f32, "x = {x}: {k}");
        } else if (x.abs() - 1.0).abs() > 0.1 && x.abs() < 1.95 {
            assert_eq!(k, if x.abs() < 1.0 { 1.0 } else { 0.0 }, "x = {x}");
        }
    }
    assert!(runs(&info).iter().any(|r| r.2 == OFF_CARRIER));
}

/// 頼み `spec` で、行 `name` の帯を作る
fn shown(defs: &str, name: &str, mode: u32, view: [f64; 4]) -> graph_core::relation::judge::fibres::Counted {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    show(Some(name), Some(Spec { mode, px: (800, 600) }), &params, view)
}

#[test]
fn auto_shows_only_broken_maps() {
    let view = [-5.0, 5.0, -5.0, 5.0];
    // 正しい写像 ℝ → ℝ の x²: グラフが画面の上へ出る列（|x| > √5）は「画面の外にだけある」で塗らない。帯は出さない
    let s = shown("@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f", 1, view);
    assert!(s.available && s.info[4] == 0.0 && s.raster.is_none(), "{:?}", s.info);
    // 「x ごと」なら出す（全部 1 個か画面の外）
    let s = shown("@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f", 2, view);
    assert!(runs(&s.info).iter().all(|r| r.2 == 1.0 || r.2 == -2.0), "{:?}", runs(&s.info));
    // 終域 [0, 1] では |x| > 1 に y が無い: 自動で出す
    let s = shown("@arrow k= ⦃(x,y)∣((x,y)∈ℝ×[0,1])∧(y=x^(2))⦄", "k", 1, view);
    assert!(s.raster.is_some() && runs(&s.info).iter().any(|r| r.2 == 0.0));
    // 終域の外（y = 16 など）にある y = x² の点は「画面の外にある」と数えない: |x| > 1 は画面の端まで 0 個
    let zero: Vec<_> = runs(&s.info).into_iter().filter(|r| r.2 == 0.0).collect();
    assert_eq!(zero.len(), 2, "{zero:?}");
    assert!(zero[0].0 == -5.0 && (zero[0].1 + 1.0).abs() < 1e-3 && (zero[1].0 - 1.0).abs() < 1e-3 && zero[1].1 == 5.0, "{zero:?}");
    // 台の無い円（積分の領域の名前のような集合）: 自動では出さない、「x ごと」なら出す
    let circle = "D= ⦃(x,y)∣x^(2)+y^(2)=1⦄";
    assert!(shown(circle, "D", 1, view).info.is_empty(), "台の無い集合を自動で数えた");
    assert!(!shown(circle, "D", 2, view).info.is_empty());
    assert!(shown(circle, "D", 0, view).available);
    // 平面の点どうしの関係は数えない（⚙ も出さない）
    let plane = "P= ⦃(x,y,u,v)∣x<=u∧y<=v⦄";
    assert!(!shown(plane, "P", 2, view).available);
}

#[test]
fn plane_map_injectivity_witness() {
    // F(x, y) = (x² − y², 2xy)（z²）: 単射 ✗、証拠 p, q で q ≈ −p、‖F(p) − F(q)‖ < 10⁻⁹
    let defs = "@arrow F= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x^(2)-y^(2)∧v=2x*y)⦄";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of("F").unwrap();
    let rep = judge::judge_proved_within(&r, &params, [-5.0, 5.0, -5.0, 5.0], 1e6);
    let v = rep.verdicts[INJECTIVE];
    assert_eq!(v.grade, Grade::Refuted, "{v:?}");
    let w = v.witness;
    let f = |x: f64, y: f64| (x * x - y * y, 2.0 * x * y);
    let (p, q) = ((w[2], w[3]), (w[4], w[5]));
    assert!((q.0 + p.0).abs() < 1e-6 && (q.1 + p.1).abs() < 1e-6, "{w:?}");
    assert!(p.0.hypot(p.1) > 0.1, "{w:?}");
    let (fp, fq) = (f(p.0, p.1), f(q.0, q.1));
    assert!((fp.0 - fq.0).hypot(fp.1 - fq.1) < 1e-9, "{w:?}");
    assert!((fp.0 - w[0]).abs() < 1e-12 && (fp.1 - w[1]).abs() < 1e-12);
    // 単射な (x + y, x − y) は ✓ のまま（階数。重なりの画素が無い）
    let full = "@arrow G= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+y∧v=x-y)⦄";
    let _d = install(Defs::parse(full, &params));
    let r = relation::of("G").unwrap();
    let rep = judge::judge_proved_within(&r, &params, [-5.0, 5.0, -5.0, 5.0], 1e6);
    assert_eq!(rep.verdicts[INJECTIVE].grade, Grade::Proved);
    // 1 次でない単射 (x³ + x, y): 重なりが無いので ✗ にしない
    let cubic = "@arrow H= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x^(3)+x∧v=y)⦄";
    let _d = install(Defs::parse(cubic, &params));
    let r = relation::of("H").unwrap();
    assert!(judge::fibres::plane_injective(&r, &params, [-5.0, 5.0, -5.0, 5.0]).is_none());
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（--features timing で流す）")]
fn columns_are_fast() {
    // 800 列で 20 ms 以内（3 回の速いほう）
    let params = Params::new();
    let _d = install(Defs::parse("R= ⦃(x,y)∣x^(2)+y^(2)=1⦄", &params));
    let r = relation::of("R").unwrap();
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let t0 = std::time::Instant::now();
        count_relation(&r, &params, [-2.0, 2.0, -2.0, 2.0], 800, false).unwrap();
        best = best.min(t0.elapsed().as_secs_f64() * 1e3);
    }
    println!("800 列: {best:.1} ms");
    assert!(best < 20.0, "{best:.1} ms");
}


#[test]
fn plot_returns_band() {
    // 計算エンジンの入口（plot）: 判定と一緒に頼むと、情報の行の並びと帯の画像（種類 3・n × 1）を返す
    use graph_core::{definitions, plot, relation_counts, relation_style};
    let draw = |src: &str, counts: u32| {
        definitions(src);
        relation_style(1, -1, &[-5.0, 5.0, -5.0, 5.0]);
        relation_counts(counts, 400, 300);
        let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
        plot(src, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    let src = "@arrow k= ⦃(x,y)∣((x,y)∈ℝ×[0,1])∧(y=x^(2))⦄";
    let m = draw(src, 1);
    assert!(m.relation_counts_available());
    let info = m.relation_counts();
    assert!(!info.is_empty() && info[4] == 1.0, "帯が出ない");
    let ri = m.raster_info();
    assert_eq!((ri[0], ri[1], ri[2]), (3.0, 200.0, 1.0), "{ri:?}");
    // 出さない: 数えられる行かだけ
    let m = draw(src, 0);
    assert!(m.relation_counts_available() && m.relation_counts().is_empty() && m.raster_info().is_empty());
    // y ごと: 1 × n
    let m = draw(src, 3);
    let ri = m.raster_info();
    assert_eq!((ri[1], ri[2]), (1.0, 150.0), "{ri:?}");
}
