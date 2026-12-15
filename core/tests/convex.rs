//! 凸性（弦の判定。`docs/plan-relations.md` の PO1。文書 13）: 1 変数の関数の定義の行と 2D の集合の定義の行の ⚙「凸か調べる」。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\operatorname{epi}f` は `⦃(x,y)∣y>=f(x)⦄`）で書く

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::parser::parse;
use graph_core::relation::judge::{Grade, Indicator, Tri};
use graph_core::relation::order::convex::{chords, set_chords, Cause, Convexity, Kind, LENGTH};
use graph_core::relation::{Declared, Relation, Side};
use graph_core::{convex_style, definitions, plot, MeshResult};

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];

/// 1 変数の関数 `src`（変数 x）の弦の判定
fn function(src: &str, lo: f64, hi: f64) -> Convexity {
    chords(&parse(src).unwrap(), "x", &Params::new(), (lo, hi)).unwrap()
}

/// 名前 S の集合（`defs` の定義）の弦の判定
fn set(defs: &str) -> Convexity {
    let _d = install(Defs::parse(defs, &Params::new()));
    set_chords("S", &Params::new(), VIEW).unwrap()
}

/// 2D 表示で描く（表示範囲 [−5, 5]²）。`on` は ⚙「凸か調べる」、`witness` は ✗ の語を押したか
fn draw(defs: &str, src: &str, on: bool, witness: bool) -> MeshResult {
    definitions(defs);
    convex_style(on, witness, &VIEW);
    let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
    plot(src, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 弦の点をもう一度計算しても破れるか（f(はみ出た点の横) > 弦の値）
fn still_broken(src: &str, c: &Convexity) -> bool {
    let ch = c.chord.unwrap();
    let e = parse(src).unwrap();
    let p = graph_core::eval::Program::compile_with(&e, &["x"], &Params::new()).unwrap();
    let f = |x: f64| {
        let mut out = [0.0];
        p.eval_batch_real(&[&[x]], &mut out);
        out[0]
    };
    // 端は f の上、はみ出た点は弦の上
    let on_chord = |x: f64| ch.a[1] + (ch.b[1] - ch.a[1]) * (x - ch.a[0]) / (ch.b[0] - ch.a[0]);
    (f(ch.a[0]) - ch.a[1]).abs() < 1e-12
        && (f(ch.b[0]) - ch.b[1]).abs() < 1e-12
        && (on_chord(ch.at[0]) - ch.at[1]).abs() < 1e-9
        && ch.a[0] < ch.at[0]
        && ch.at[0] < ch.b[0]
        && f(ch.at[0]) > ch.at[1] + 1e-6
}

/// x²・eˣ・|x| は反例なし。x³（[−2, 2]）・sin x は ✗ で、弦の点をもう一度計算しても破れる
#[test]
fn functions() {
    for src in ["x^2", "exp(x)", "abs(x)", "2x+1", "x^4-x"] {
        let c = function(src, -5.0, 5.0);
        assert_eq!((c.kind, c.grade, c.chord), (Kind::Function, Grade::NoCounterexample, None), "{src}");
        assert!(c.samples >= 97 && c.pairs > 4000, "{src}: {} 点 {} 組", c.samples, c.pairs);
    }
    for (src, lo, hi) in [("x^3", -2.0, 2.0), ("sin(x)", -5.0, 5.0), ("-x^2", -5.0, 5.0), ("sqrt(abs(x))", -5.0, 5.0)] {
        let c = function(src, lo, hi);
        assert_eq!((c.grade, c.cause), (Grade::Refuted, Cause::Outside), "{src}");
        assert!(still_broken(src, &c), "{src}: {:?}", c.chord);
    }
    // x³: 弦の端は読みやすい数（整数を先に調べる）
    let c = function("x^3", -2.0, 2.0).chord.unwrap();
    assert!(c.a.iter().chain(&c.b).all(|v| v.fract() == 0.0), "{c:?}");
    // x ≥ 0 だけで定義された √x は凹なので ✗（弦の端は定義された点だけ）
    let c = function("sqrt(x)", -5.0, 5.0);
    assert_eq!((c.grade, c.cause), (Grade::Refuted, Cause::Outside));
    assert!(c.chord.unwrap().a[0] >= 0.0);
}

/// 定義域に穴のある関数: 弦の中の点で定義されない（ほかにはみ出た弦が無ければ、理由は「定義されない」）
#[test]
fn hole_in_domain() {
    let c = function("x^2+0*ln(x^2)", -5.0, 5.0);
    assert_eq!((c.grade, c.cause), (Grade::Refuted, Cause::Undefined), "{c:?}");
    let ch = c.chord.unwrap();
    assert_eq!(ch.at[0], 0.0);
    assert!(!ch.value.is_finite());
}

/// 単位円板・正方形・半平面は反例なし、円環 1 ≤ x² + y² ≤ 4・L 字は ✗（はみ出た点は確かに入らない）
#[test]
fn sets() {
    for defs in ["S=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "S=⦃(x,y)∣0<=x<=1∧0<=y<=1⦄", "S=⦃(x,y)∣y>=x^(2)⦄", "S=⦃(x,y)∣x+y<=1⦄"] {
        let c = set(defs);
        assert_eq!((c.kind, c.grade, c.chord), (Kind::Set, Grade::NoCounterexample, None), "{defs}");
        assert_eq!(c.samples, 256, "{defs}");
    }
    for defs in ["S=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", "S=⦃(x,y)∣(0<=x<=2∧0<=y<=0.5)∨(0<=x<=0.5∧0<=y<=2)⦄", "S=⦃(x,y)∣y<=x^(3)⦄"] {
        let c = set(defs);
        assert_eq!((c.grade, c.cause), (Grade::Refuted, Cause::Outside), "{defs}");
        let ch = c.chord.unwrap();
        // 端は確かに入り、はみ出た点は確かに入らない（余白 10 倍でも）。はみ出た点は弦の上
        let _d = install(Defs::parse(defs, &Params::new()));
        let var = |v: &str| graph_core::parser::Expr::Var(v.into());
        let r = Relation {
            name: "S".into(),
            left: Side { vars: vec!["x".into()], set: None },
            right: Side { vars: vec!["y".into()], set: None },
            cond: graph_core::parser::Formula::In(graph_core::parser::Expr::Tuple(vec![var("x"), var("y")]), graph_core::parser::SetE::Named("S".into())),
            declared: Declared::Set,
        };
        let ind = Indicator::of(&r, &Params::new()).unwrap().with_scale(10.0);
        assert_eq!(ind.test(&[ch.a[0]], &[ch.a[1]]), Tri::In, "{defs}: {ch:?}");
        assert_eq!(ind.test(&[ch.b[0]], &[ch.b[1]]), Tri::In, "{defs}: {ch:?}");
        assert_eq!(ind.test_with_margin(&[ch.at[0]], &[ch.at[1]], 10.0), Tri::Out, "{defs}: {ch:?}");
        let cross = (ch.b[0] - ch.a[0]) * (ch.at[1] - ch.a[1]) - (ch.b[1] - ch.a[1]) * (ch.at[0] - ch.a[0]);
        assert!(cross.abs() < 1e-9, "{defs}: {ch:?}");
    }
    // 曲線だけの集合は中の点が無いことが多い（判定できない）。画面の外の集合も
    let c = set("S=⦃(x,y)∣(x-20)^(2)+y^(2)<=1⦄");
    assert_eq!((c.grade, c.cause), (Grade::Unknown, Cause::NoInterior));
}

/// エピグラフ（`\operatorname{epi}f` は latex.ts が `⦃(x,y)∣y>=f(x)⦄` にする）: x² のエピグラフは反例なし、sin x のエピグラフ・x² のハイポグラフは ✗
#[test]
fn epigraphs() {
    assert_eq!(set("f(x)=x^(2)\nS=⦃(x,y)∣y>=f(x)⦄").grade, Grade::NoCounterexample);
    assert_eq!(set("f(x)=sin(x)\nS=⦃(x,y)∣y>=f(x)⦄").grade, Grade::Refuted);
    assert_eq!(set("f(x)=x^(2)\nS=⦃(x,y)∣y<=f(x)⦄").grade, Grade::Refuted);
    assert_eq!(set("f(x)=-x^(2)\nS=⦃(x,y)∣y<=f(x)⦄").grade, Grade::NoCounterexample);
}

/// 画面と同じ入口: 調べられる行か（⚙ を出すか）・調べた並び・✗ の語を押したときの弦の印
#[test]
fn rows_and_marks() {
    // 1 変数の関数の定義の行と 2D の集合の定義の行だけ。⚙ が切ってあれば並びは空
    let m = draw("f(x)=x^(3)", "f(x)=x^(3)", false, false);
    assert!(m.convex_available() && m.convex().is_empty());
    assert!(!draw("", "y=x^(3)", false, false).convex_available());
    assert!(!draw("g(x,y)=x+y", "g(x,y)=x+y", false, false).convex_available());
    assert!(!draw("T=⦃x∣0<=x<=1⦄", "T=⦃x∣0<=x<=1⦄", false, false).convex_available());
    assert!(draw("S=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "S=⦃(x,y)∣x^(2)+y^(2)<=1⦄", false, false).convex_available());
    // x³: ✗。押す前は印が無く、押すと端 2 つの塗った丸・はみ出た点の白丸・弦の線
    let mut m = draw("f(x)=x^(3)", "f(x)=x^(3)", true, false);
    let v = m.convex();
    assert_eq!(v.len(), LENGTH);
    assert_eq!((v[0], v[1], v[2], v[3]), (0.0, Grade::Refuted as u8 as f64, -5.0, 5.0));
    let holes_before = m.take_holes().len();
    let mut m2 = draw("f(x)=x^(3)", "f(x)=x^(3)", true, true);
    let bits = |v: &[f64]| v[..LENGTH - 1].iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&m2.convex()), bits(&v), "印だけを変えても結果は同じ");
    assert_eq!(m2.take_holes().len(), holes_before + 3);
    let marks = m2.take_marks();
    let (ax, ay, bx, by) = (v[8] as f32, v[9] as f32, v[10] as f32, v[11] as f32);
    let has = |pts: &[f32], x: f32, y: f32| pts.chunks_exact(3).any(|p| (p[0] - x).abs() < 1e-4 && (p[1] - y).abs() < 1e-4);
    assert!(has(&marks, ax, ay) && has(&marks, bx, by), "{marks:?}");
    let extra = m2.take_extra();
    assert!(has(&extra, ax, ay) && has(&extra, bx, by));
    // 押した印は、⚙ を切れば消える
    let mut off = draw("f(x)=x^(3)", "f(x)=x^(3)", false, true);
    assert!(off.convex().is_empty() && !has(&off.take_marks(), ax, ay));
    let _ = m.take_marks();
    // 円環の集合の行も同じ
    let a = draw("S=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", "S=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", true, false).convex();
    assert_eq!((a[0], a[1]), (1.0, Grade::Refuted as u8 as f64));
}

/// 時間: 関数（x³・sin x）・集合（単位円板・円環）とも 30 ms 以内（release で測る）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけのテスト（cargo test --release --features timing）")]
fn convex_is_fast() {
    let ms = |f: &dyn Fn()| {
        let t = std::time::Instant::now();
        f();
        t.elapsed().as_secs_f64() * 1e3
    };
    for src in ["x^3", "sin(x)", "x^2", "exp(x)"] {
        let t = ms(&|| {
            function(src, -5.0, 5.0);
        });
        assert!(t < 30.0, "{src}: {t} ms");
    }
    for defs in ["S=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "S=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", "S=⦃(x,y)∣y>=x^(2)⦄"] {
        let _d = install(Defs::parse(defs, &Params::new()));
        let t = ms(&|| {
            set_chords("S", &Params::new(), VIEW).unwrap();
        });
        assert!(t < 30.0, "{defs}: {t} ms");
    }
}
