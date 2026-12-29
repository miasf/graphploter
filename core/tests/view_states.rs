//! 名前の自由な系と見張る量（文書 25 の FV7。`core/src/views/states.rs`）のテスト。
//! 正解は手計算（解の閉じた形・解き方の 1 歩の倍率）か、ここに書いた別の計算で出す
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::ode;
use graph_core::scene::{Act, Part, Role, Scene, Target, Write, P3};
use graph_core::timing;
use view::{points, Sheet};

const HAMILTON: &str = "H(q,p)=((p^(2))/(2))- cos q";
const PENDULUM: &str = "q'=p,p'=- sin q,q(0)=1,p(0)=0";

fn notes(s: &Scene) -> String {
    s.notes.join(" / ")
}

/// 本体の線（`k` 本目）の点
fn line(s: &Scene, k: usize) -> Vec<P3> {
    points(&s.lines[k])
}

/// グラフ `g` の、`k` 番目の系列（時刻, 値）
fn graph(s: &Scene, g: usize, k: usize) -> Vec<(f64, f64)> {
    s.graphs[g].xs.iter().copied().zip(s.graphs[g].series[k].ys.iter().copied()).collect()
}

/// グラフの全部の点が、式の値と合うか
#[track_caller]
fn follows(got: &[(f64, f64)], want: impl Fn(f64) -> f64, tol: f64) {
    assert!(got.len() > 50, "{} 点", got.len());
    for (t, v) in got {
        assert!((v - want(*t)).abs() <= tol, "t = {t}: {v} と {}", want(*t));
    }
}

/// 見張る量の、初めの値からのいちばん大きいずれ
fn drift(vs: &[(f64, f64)]) -> f64 {
    vs.iter().fold(0.0, |m, v| m.max((v.1 - vs[0].1).abs()))
}

// ---- 文書 25 の FV7 の節の数値 ----

#[test]
fn free_letters_agree_with_coordinates() {
    // q′ = p, p′ = −q は q = q₀ cos t + p₀ sin t。既定の初めの値は、今までの道と同じ (1, 1)
    let s = Sheet::new(&["q'=p,p'=-q"]).scene(0);
    follows(&graph(&s, 0, 0), |t| t.cos() + t.sin(), 1e-8);
    follows(&graph(&s, 0, 1), |t| t.cos() - t.sin(), 1e-8);
    assert_eq!((s.graphs[0].series[0].name.as_str(), s.graphs[0].series[1].name.as_str()), ("q", "p"));
    // 図の線は (q, p)
    for p in line(&s, 0) {
        assert!((p[0].hypot(p[1]) - 2f64.sqrt()).abs() < 1e-8 && p[2] == 0.0);
    }
    // 今までの道の x′ = y, y′ = −x を、その道の右辺と初めの値で解いたものと同じ
    let Plot::Ode(o) = Sheet::new(&["x'=y,y'=-x"]).read(0).unwrap().plot else { panic!("今までの道でない") };
    assert_eq!(o.inits, [[1.0, 1.0]]);
    let mut f = |t: f64, y: &[f64], dy: &mut [f64]| {
        for (d, p) in dy.iter_mut().zip(&o.rhs) {
            p.eval_batch_real(&[&y[..1], &y[1..2], &[t]], std::slice::from_mut(d));
        }
    };
    let old = ode::solve(&mut f, 0.0, &o.inits[0], 30.0, ode::Options { limit: 1e9, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 2, max_steps: ode::MAX_STEPS });
    let new = Sheet::new(&["q'=p,p'=-q"]).scene(0);
    let (end, last) = (old.points.last().unwrap(), line(&new, 0));
    let last = last.last().unwrap();
    assert_eq!(end.0, 30.0);
    assert!((end.1[0] - last[0]).abs() < 2e-5 && (end.1[1] - last[1]).abs() < 2e-5, "{:?} と {last:?}", end.1);
}

/// 打ち消し合う量の値は、丸めのごみ（−cos(π/2) = −6×10⁻¹⁷）でなく 0 と書く
#[test]
fn a_watched_zero_reads_as_zero() {
    let s = Sheet::new(&["q'=p,p'=- sin q,q(0)= pi /2,p(0)=0"]).set("watch", "((p^(2))/(2))- cos q").scene(0);
    assert!(notes(&s).contains("見張る量 p²/2−cos q = 0 は保存"), "{}", notes(&s));
    // 小さなグラフも、丸めの誤差を大きな波に見せない
    let g = s.graphs.iter().find(|g| g.title.starts_with("見張る量")).unwrap();
    assert!(g.series[0].ys.iter().all(|v| *v == 0.0), "{:?}", &g.series[0].ys[..5]);
}

#[test]
fn the_pendulum_keeps_its_energy() {
    let sheet = Sheet::new(&[PENDULUM]).set("watch", "((p^(2))/(2))- cos q");
    let s = sheet.scene(0);
    let e = graph(&s, 1, 0);
    assert!((e[0].1 + 1f64.cos()).abs() < 1e-15);
    assert!(drift(&e) < 1e-8, "{}", drift(&e));
    assert!(notes(&s).contains("見張る量 p²/2−cos q = −0.5403 は保存（ずれ "), "{}", notes(&s));
    // 決まった刻み h = 0.1
    let s = sheet.set("euler", true).set("symplectic", true).set("h", 0.1).scene(0);
    let names: Vec<&str> = s.graphs[1].series.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["ふだんの解き方", "オイラー", "半陰的オイラー"]);
    // オイラー: 1 歩の増えは h²/2·(sin²q + p² cos q) + O(h³) で、|q| < π/2 の間はいつも正
    let euler: Vec<(f64, f64)> = graph(&s, 1, 1).into_iter().filter(|p| p.0 <= 10.0).collect();
    assert!(euler.windows(2).all(|w| w[1].1 >= w[0].1 - 1e-12) && euler.last().unwrap().1 > euler[0].1 + 0.2, "{:?}", euler.last());
    // 半陰的オイラー: 何度も初めの値へ戻り、離れていかない
    let half = graph(&s, 1, 2);
    let (far, start) = (drift(&half), half[0].1);
    assert!(far > 1e-3 && far < 0.05, "{far}");
    let returns = half.windows(2).filter(|w| (w[0].1 - start - far / 4.0) * (w[1].1 - start - far / 4.0) < 0.0 || (w[0].1 - start + far / 4.0) * (w[1].1 - start + far / 4.0) < 0.0).count();
    assert!(returns >= 6, "{returns}");
    let text = notes(&s);
    assert!(text.contains("オイラー（h = 0.1）では、p²/2−cos q が初めから離れていきます"), "{text}");
    assert!(text.contains("半陰的オイラー（h = 0.1）では、p²/2−cos q が行き来します"), "{text}");
    assert!(text.contains("わざと粗い計算です"), "{text}");
}

#[test]
fn the_infection_model() {
    // S + I + R は変わらない。I の山は S = γ/β = 0.2 のとき 1 つだけで、高さは 1 − 0.2 + 0.2 ln(0.2/0.99)
    let s = Sheet::new(&["S'=- {beta} SI,I'= {beta} SI- {gamma} I,R'= {gamma} I,S(0)=0.99,I(0)=0.01,R(0)=0"])
        .param("beta", 0.5)
        .param("gamma", 0.1)
        .set("watch", "S+I+R")
        .scene(0);
    assert!(drift(&graph(&s, 1, 0)) < 1e-12);
    assert!(notes(&s).contains("見張る量 S+I+R = 1 は保存"), "{}", notes(&s));
    let i = graph(&s, 0, 1);
    let peaks = i.windows(3).filter(|w| w[1].1 > w[0].1 && w[1].1 >= w[2].1).count();
    let top = i.iter().fold(0.0f64, |m, v| m.max(v.1));
    let want = 0.8 + 0.2 * (0.2f64 / 0.99).ln();
    assert!(peaks == 1 && (top - want).abs() < 1e-4 && top <= want + 1e-10, "{peaks} {top} {want}");
    assert_eq!(s.kind, "微分方程式の系: 状態 S, I, R（0 ≤ t ≤ 30）");
    // 2 本だけの形（節の「手元の確かめ」の式）
    let s = Sheet::new(&["S'=-0.5SI,I'=0.5SI-0.1I,S(0)=0.99,I(0)=0.01"]).scene(0);
    assert_eq!(s.graphs[0].series.len(), 2);
    assert_eq!(s.handles[0].at, [0.99, 0.01, 0.0]);
    // 行の数は 0.5, 0.5, 0.1, 0, 0.99, 0, 0.01 の順
    assert_eq!(s.handles[0].write, [Write::Number(4), Write::Number(6), Write::None]);
}

#[test]
fn twelve_states() {
    // 角の速さ 1〜6 の回転 6 つ: a_k = cos kt, b_k = −sin kt
    let mut row: Vec<String> = (1..=6).flat_map(|k| [format!("a_{k}'={k}b_{k}"), format!("b_{k}'=-{k}a_{k}")]).collect();
    row.extend((1..=6).flat_map(|k| [format!("a_{k}(0)=1"), format!("b_{k}(0)=0")]));
    let s = Sheet::new(&[&row.join(",")]).set("to", 10).scene(0);
    assert_eq!(s.graphs[0].series.len(), 12);
    for k in 0..6 {
        let w = (k + 1) as f64;
        follows(&graph(&s, 0, 2 * k), |t| (w * t).cos(), 1e-8);
        follows(&graph(&s, 0, 2 * k + 1), |t| -(w * t).sin(), 1e-8);
    }
    assert_eq!(s.graphs[0].series[11].name, "b₆");
}

#[test]
fn leibniz_notation_is_a_system() {
    // 前は「成り立たない（偽）」になっていた
    let l = Sheet::new(&[" @diff(t) q =p, @diff(t) p =-q,q(0)=2,p(0)=0"]).read(0).unwrap();
    assert!(l.kind.contains("微分方程式の系: 状態 q, p") && !l.kind.contains('偽'), "{}", l.kind);
    let Plot::Scene(s) = l.plot else { panic!() };
    follows(&graph(&s, 0, 0), |t| 2.0 * t.cos(), 1e-8);
    // 2 階: @diff(t,2) q = −q
    let s = Sheet::new(&[" @diff(t,2) q =-q,q(0)=0,q'(0)=1"]).scene(0);
    follows(&graph(&s, 0, 0), f64::sin, 1e-8);
    assert_eq!(s.graphs[0].series[1].name, "q′");
}

#[test]
fn the_old_rows_are_untouched() {
    for (rows, kind) in [
        (&["x'=y,y'=-x"][..], "常微分方程式の解曲線"),
        (&["x'=10(y-x), y'=x(28-z)-y, z'=xy-((8z)/(3))"], "常微分方程式の解曲線"),
        (&["y'=x-y"], "常微分方程式の解曲線"),
        (&["y'=y(1-y), y(0)=(0.2,0.5,0.8)"], "常微分方程式の解曲線"),
        (&["x''- mu (1-x^(2))x'+x=0"], "常微分方程式の解曲線"),
        (&["f(x)=x^(2)", "y=f'(x)"], "y = f(x"),
    ] {
        let l = Sheet::new(rows).param("mu", 1.0).read(rows.len() - 1).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
        assert!(!matches!(l.plot, Plot::Scene(_)) && l.kind.contains(kind) && l.def.is_none(), "{rows:?}: {} {:?}", l.kind, l.def);
    }
    // 関数の等式 f′ = g は、f が関数なら系と読まない（f′(x) = 2 の、x の方程式）
    let l = Sheet::new(&["f(x)= sin x", "f'=2"]).read(1).unwrap();
    assert!(!matches!(l.plot, Plot::Scene(_)) && l.kind.starts_with("陰関数"), "{}", l.kind);
}

// ---- 引数を省いた ∂H/∂p ----

#[test]
fn hamiltonian_without_arguments() {
    let sheet = Sheet::new(&[HAMILTON, "q'= @diff(p) H ,p'=- @diff(q) H ,q(0)=1,p(0)=0"]);
    let (s, plain) = (sheet.scene(1), Sheet::new(&[PENDULUM]).scene(0));
    assert_eq!(line(&s, 0), line(&plain, 0));
    // H は自動で見張る。空にすれば見張らない
    assert_eq!(s.graphs[1].title, "見張る量 H");
    assert!(drift(&graph(&s, 1, 0)) < 1e-8 && notes(&s).contains("見張る量 H = −0.5403 は保存"), "{}", notes(&s));
    assert_eq!(sheet.clone().set("watch", "").scene(1).graphs.len(), 1);
    // 閉じた軌道: 線は、行きすぎた所で初めの点の近くを何度も通る
    let near = line(&s, 0).iter().filter(|p| (p[0] - 1.0).hypot(p[1]) < 0.02).count();
    assert!(near > 4, "{near}");
    // H の行は今までどおり描ける
    assert_eq!(sheet.kind(0), "H の定義（z = H(x, y)）");
    // 使った定義に数える（H を変えると計算し直される）
    assert!(sheet.read(1).unwrap().used.contains(&"H".to_string()));
}

#[test]
fn coordinates_with_an_omitted_argument_go_to_the_old_path() {
    let old = |rows: &[&str]| -> Vec<f64> {
        let Plot::Ode(o) = Sheet::new(rows).read(rows.len() - 1).unwrap().plot else { panic!("{rows:?}: 今までの道でない") };
        o.rhs.iter().map(|p| { let mut v = [0.0]; p.eval_batch_real(&[&[0.7], &[0.3], &[0.0]], &mut v); v[0] }).collect()
    };
    let h = "H(x,y)=((y^(2))/(2))- cos x";
    // (∂H/∂y, −∂H/∂x) = (y, −sin x) を (0.7, 0.3) で
    let got = old(&[h, "x'= @diff(y) H ,y'=- @diff(x) H"]);
    assert!((got[0] - 0.3).abs() < 1e-15 && (got[1] + 0.7f64.sin()).abs() < 1e-15, "{got:?}");
    assert_eq!(got, old(&[h, "x'= @diff(y) H(x,y),y'=- @diff(x) H(x,y)"]));
    // 番号つきの名前・後ろに続く項
    let got = old(&["H_1(x,y)=x y^(2)", "x'= @diff(y) H_1 +1,y'=- @diff(x) H_1"]);
    assert!((got[0] - (2.0 * 0.7 * 0.3 + 1.0)).abs() < 1e-15 && (got[1] + 0.09).abs() < 1e-15, "{got:?}");
}

#[test]
fn arguments_that_do_not_match_are_explained() {
    let v = "V(u)=u^(2)";
    let e = Sheet::new(&[v, "q'=p,p'=- @diff(q) V"]).error(1);
    assert!(e.contains("V の引数 u は、この行の状態 q, p にありません"), "{e}");
    // 引数を書けば動く: p′ = −2q
    for rhs in ["- @diff(q) V(q)", "-V'(q)"] {
        let s = Sheet::new(&[v, &format!("q'=p,p'={rhs},q(0)=1,p(0)=0")]).scene(1);
        follows(&graph(&s, 0, 0), |t| (2f64.sqrt() * t).cos(), 1e-8);
    }
    // 定義の中に隠れた状態は、微分すると黙って 0 になるので誤り
    let e = Sheet::new(&["V(u)=u^(2)q", "q'=p,p'=-V(q)"]).error(1);
    assert!(e.contains("状態 q が引数でなく入っています"), "{e}");
}

// ---- 解き方を比べる ----

#[test]
fn fixed_steps_follow_the_textbook() {
    // q′ = p, p′ = −q の 1 歩の倍率: オイラーは |1 + ih|² = 1 + h²、ルンゲ・クッタは |1 + ih − h²/2 − ih³/6 + h⁴/24|² = 1 − h⁶/72 + h⁸/576、
    // 半陰的オイラー（p を先に）は q² + p² − hqp が変わらない
    let h = 0.1f64;
    let sheet = Sheet::new(&["q'=p,p'=-q,q(0)=1,p(0)=0"]).set("euler", true).set("symplectic", true).set("rk4", true);
    let s = sheet.scene(0);
    assert_eq!(s.lines.iter().map(|l| (l.tone, l.name.as_str())).collect::<Vec<_>>(), [(0, "ふだんの解き方"), (1, "オイラー"), (2, "半陰的オイラー"), (3, "4 次のルンゲ・クッタ")]);
    let (euler, half, rk) = (line(&s, 1), line(&s, 2), line(&s, 3));
    assert_eq!((euler.len(), half.len(), rk.len()), (301, 301, 301));
    let size = |p: &P3| p[0] * p[0] + p[1] * p[1];
    for k in 0..=300 {
        let grow = (1.0 + h * h).powi(k as i32);
        assert!((size(&euler[k]) / grow - 1.0).abs() < 1e-12, "{k}");
        let shrink = (1.0 - h.powi(6) / 72.0 + h.powi(8) / 576.0).powi(k as i32);
        assert!((size(&rk[k]) / shrink - 1.0).abs() < 1e-12, "{k}");
        assert!((size(&half[k]) - h * half[k][0] * half[k][1] - 1.0).abs() < 1e-12, "{k}");
    }
    // 1 歩目: p = −0.1, q = 1 + 0.1·(−0.1)
    assert!((half[1][0] - 0.99).abs() < 1e-15 && (half[1][1] + 0.1).abs() < 1e-15);
    // 刻みは変えられる（スライダーの式でもよい）
    let s = sheet.param("a", 0.5).set("h", "a/2").scene(0);
    assert_eq!(line(&s, 1).len(), 121);
    // 見張る量が無ければ、ふだんの解き方からのずれを言う
    assert!(notes(&s).contains("オイラーは、t = 30 でふだんの解き方から"), "{}", notes(&s));
    // おもりとばね 2 つ（2 階の式）: 速さを全部進めてから、位置を進める
    let s = Sheet::new(&["x_1''=-2x_1+x_2,x_2''=x_1-2x_2"]).set("symplectic", true).scene(0);
    assert!(notes(&s).contains("x₁′ → x₂′ → x₁ → x₂ の順"), "{}", notes(&s));
}

#[test]
fn a_bad_step_is_an_error() {
    let s = Sheet::new(&["q'=p,p'=-q"]).set("euler", true);
    assert!(s.clone().set("h", 0).error(0).contains("正の数"));
    // 粗すぎる刻みの発散も、解き方のせいだと言う（1 歩の倍率 1 − 10·0.5 = −4）
    let t = notes(&Sheet::new(&["u'=-10u,u(0)=1"]).set("rk4", true).set("euler", true).set("h", 0.5).set("watch", "u").scene(0));
    assert!(t.contains("わざと粗い計算です") && t.contains("見張る量 u は変わります"), "{t}");
}

// ---- ほかの分野・自分の例 ----

#[test]
fn growth_reactions_and_circuits() {
    // ロジスティック方程式（1 本だけ。横は t）: N = K/(1 + (K/N₀ − 1)e^{−rt})。リストの初めの値は 1 本ずつ
    let s = Sheet::new(&["N'=rN(1-((N)/(K))),N(0)=[0.1,1,3]"]).param("r", 1.5).param("K", 2.0).scene(0);
    assert_eq!(s.lines.len(), 3);
    for (k, n0) in [0.1, 1.0, 3.0].iter().enumerate() {
        for p in line(&s, k) {
            let want = 2.0 / (1.0 + (2.0 / n0 - 1.0) * (-1.5 * p[0]).exp());
            assert!((p[1] - want).abs() < 1e-8, "{p:?} {want}");
        }
    }
    // 順に進む反応 A → B → C: B = k/(m − k)(e^{−kt} − e^{−mt})
    let s = Sheet::new(&["A'=-kA,B'=kA-mB,C'=mB,A(0)=1,B(0)=0,C(0)=0"]).param("k", 1.0).param("m", 0.3).set("watch", "A+B+C").scene(0);
    follows(&graph(&s, 0, 1), |t| ((-t).exp() - (-0.3 * t).exp()) / (0.3 - 1.0), 1e-9);
    assert!(notes(&s).contains("A+B+C = 1 は保存"), "{}", notes(&s));
    // コイルとコンデンサ: 角の速さ 1/√(LC)
    let s = Sheet::new(&["V'=-((I)/(C)),I'=((V)/(L)),V(0)=2,I(0)=0"]).param("L", 0.5).param("C", 0.2).set("watch", "((CV^(2))/(2))+((LI^(2))/(2))").scene(0);
    let w = 1.0 / (0.5f64 * 0.2).sqrt();
    follows(&graph(&s, 0, 0), |t| 2.0 * (w * t).cos(), 1e-7);
    assert!(notes(&s).contains("見張る量 CV²/2+LI²/2 = 0.4 は保存"), "{}", notes(&s));
    // 抵抗を足すと、保存しない
    let s = Sheet::new(&["V'=-((I)/(C)),I'=((V-RI)/(L)),V(0)=2,I(0)=0"]).param("L", 0.5).param("C", 0.2).param("R", 0.001).set("watch", "((CV^(2))/(2))+((LI^(2))/(2))").scene(0);
    assert!(notes(&s).contains("は変わります"), "{}", notes(&s));
}

#[test]
fn stars_with_two_moving_points() {
    // 重さ 1 どうしの 2 つの星（万有引力の定数 1）: 間が 2 の円の軌道。引力 1/4 = v²/1 で v = 1/2、角の速さ 1/2
    let pull = |a: &str, b: &str, c: &str| format!("{c}_{a}''=(({c}_{b}-{c}_{a})/(((x_1-x_2)^(2)+(y_1-y_2)^(2))^(3/2)))");
    let row = [pull("1", "2", "x"), pull("1", "2", "y"), pull("2", "1", "x"), pull("2", "1", "y")].join(",");
    let row = format!("{row},x_1(0)=1,y_1(0)=0,x_2(0)=-1,y_2(0)=0,x_1'(0)=0,y_1'(0)=0.5,x_2'(0)=0,y_2'(0)=-0.5");
    let s = Sheet::new(&[&row]).set("axes", "x_1,y_1;x_2,y_2").set("watch", "x_1'+x_2',x_1y_1'-y_1x_1'+x_2y_2'-y_2x_2'").scene(0);
    assert_eq!(s.lines.iter().map(|l| (l.tone, l.name.as_str())).collect::<Vec<_>>(), [(0, "x₁, y₁"), (1, "x₂, y₂")]);
    for (k, sign) in [(0, 1.0), (1, -1.0)] {
        assert!(line(&s, k).iter().all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-7));
        // 動く点の、終わりの時刻 30 の所
        let dot = points(s.points.iter().filter(|l| l.role == Role::Main).nth(k).unwrap())[0];
        assert!((dot[0] - sign * 15f64.cos()).abs() < 1e-7 && (dot[1] - sign * 15f64.sin()).abs() < 1e-7, "{dot:?}");
    }
    // 運動量（0）と角運動量（1）
    assert_eq!(s.graphs.len(), 3);
    assert!(notes(&s).contains("x₁'+x₂' = 0 は保存") && notes(&s).contains(" = 1 は保存"), "{}", notes(&s));
}

#[test]
fn numbered_states_in_a_sum() {
    // Σ_{k=1}^{2} a_k の a_k は状態と読めない（足りない口）。黙って違う式にせず、誤りにする
    for name in ["a", "x"] {
        let e = Sheet::new(&[&format!("{name}_1'=- @sum(k,1,2) {name}_(k),{name}_2'=1")]).read(0).err();
        assert!(e.as_deref().is_some_and(|e| e.contains("添字")), "{name}: {e:?}");
    }
    // 書き並べれば解ける: s = a₁ + a₂ + a₃ は s′ = −3s
    let r = "=-(a_1+a_2+a_3)";
    let s = Sheet::new(&[&format!("a_1'{r},a_2'{r},a_3'{r},a_1(0)=1,a_2(0)=2,a_3(0)=3")]).set("watch", "a_1+a_2+a_3").scene(0);
    follows(&graph(&s, 1, 0), |t| 6.0 * (-3.0 * t).exp(), 1e-8);
}

#[test]
fn a_blow_up_is_reported() {
    // u′ = u²: u = 1/(1 − t)
    let s = Sheet::new(&["u'=u^(2),u(0)=1"]).scene(0);
    assert!(notes(&s).contains("t = 1 で止まりました"), "{}", notes(&s));
    assert!(s.points.iter().any(|l| l.role == Role::Warn));
    let end = *line(&s, 0).last().unwrap();
    assert!((end[0] - 1.0).abs() < 1e-6 && end[1] > 1e6, "{end:?}");
    // 式の値がなくなる所: u′ = −1/u は u = √(1 − 2t)
    assert!(notes(&Sheet::new(&["u'=-((1)/(u)),u(0)=1"]).scene(0)).contains("t = 0.5 で止まりました"));
    // 初めの点で値がない
    let s = Sheet::new(&["q'=p,p'= sqrt (q-2),q(0)=1,p(0)=0"]).scene(0);
    assert!(notes(&s).contains("初めの点で p′ の式の値がありません"), "{}", notes(&s));
}

#[test]
fn chaos_and_rest_are_told() {
    // ローレンツの式（ほかの文字で）: 誤差が育つ。1 と 28 の近くの回転（周期の決まる解）では言わない
    let s = Sheet::new(&["a'=10(b-a),b'=a(28-c)-b,c'=ab-((8c)/(3)),a(0)=1,b(0)=1,c(0)=1"]).scene(0);
    assert!(notes(&s).contains("値は当てになりません"), "{}", notes(&s));
    assert!(!notes(&Sheet::new(&[PENDULUM]).scene(0)).contains("当てになりません"));
    let s = Sheet::new(&["q'=p,p'=- sin q,q(0)=0,p(0)=0"]).set("watch", "p^(2)").scene(0);
    assert!(notes(&s).contains("動かない点です") && !notes(&s).contains("は保存"), "{}", notes(&s));
}

#[test]
fn the_time_range_can_be_written() {
    let s = Sheet::new(&["q'=p,p'=-q,q(0)=1,p(0)=0,-2<=t<=5"]).scene(0);
    let q = graph(&s, 0, 0);
    assert_eq!((q[0].0, q.last().unwrap().0), (-2.0, 5.0));
    follows(&q, f64::cos, 1e-9);
    assert!(q.windows(2).all(|w| w[0].0 < w[1].0));
    let s = Sheet::new(&["q'=p,p'=-q,q(3)=1,p(3)=0,t∈[0,2T]"]).param("T", 5.0).scene(0);
    follows(&graph(&s, 0, 0), |t| (t - 3.0).cos(), 1e-9);
    assert_eq!(s.kind, "微分方程式の系: 状態 q, p（0 ≤ t ≤ 10）");
    // 時間を使う右辺: p′ = cos t
    follows(&graph(&Sheet::new(&["q'=p,p'= cos t,q(0)=-1,p(0)=0"]).scene(0), 0, 0), |t| -t.cos(), 1e-8);
    // ⚙
    assert_eq!(Sheet::new(&["q'=p,p'=-q"]).set("from", -1).set("to", 4).kind(0), "q の定義（微分方程式の系: 状態 q, p（−1 ≤ t ≤ 4））（横 q・縦 p）（初めの条件が書いていないので、仮に q(0) = 1, p(0) = 1 としました）".split("（横").next().unwrap());
    assert!(Sheet::new(&["q'=p,p'=-q,5<=t<=1"]).error(0).contains("始まりを終わりより小さく"));
}

// ---- 初めの条件・つかめる点・▶ ----

#[test]
fn missing_conditions_are_told() {
    let s = Sheet::new(&["S'=-0.5SI,I'=0.5SI-0.1I,S(0)=0.99"]).scene(0);
    assert!(notes(&s).contains("仮に I(0) = 1 としました"), "{}", notes(&s));
    assert_eq!(s.actions[0].what, Act::Append(",I\\left(0\\right)=1".into()));
    assert_eq!(s.handles[0].write, [Write::Number(4), Write::Setting("init.I".into()), Write::None]);
    // つかんだ値は設定に入る
    let s = Sheet::new(&["S'=-0.5SI,I'=0.5SI-0.1I,S(0)=0.99"]).set("init.I", 0.25).scene(0);
    assert_eq!(s.handles[0].at, [0.99, 0.25, 0.0]);
    // スライダーの値はスライダーに書き戻す。式の値は動かさない
    let s = Sheet::new(&["q'=p,p'=-q,q(0)=a,p(0)=2a"]).param("a", 3.0).scene(0);
    assert_eq!((s.handles[0].at, &s.handles[0].write[..2]), ([3.0, 6.0, 0.0], &[Write::Param("a".into()), Write::None][..]));
    // 2 階の式の LaTeX（ギリシャ文字・番号・導関数）
    let s = Sheet::new(&["theta ''=- sin theta ,x_1'=1"]).scene(0);
    assert_eq!(s.actions[0].what, Act::Append(",\\theta\\left(0\\right)=1,\\theta'\\left(0\\right)=0,x_{1}\\left(0\\right)=1".into()));
}

#[test]
fn the_point_moves_along_the_line() {
    let s = Sheet::new(&["q'=p,p'=-q,q(0)=1,p(0)=0,0<=t<=6"]).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.name.as_str(), f.times.len(), f.at, f.times[0], f.times[f.at]), ("t", 241, 240, 0.0, 6.0));
    let dot = f.tracks.iter().find(|t| matches!(t.target, Target::Points(_)) && t.part == Part::All).unwrap();
    let grow = f.tracks.iter().find(|t| matches!(t.target, Target::Lines(_)) && t.part == Part::Shown).unwrap();
    for (k, t) in f.times.iter().enumerate() {
        let p = &dot.data[3 * k..3 * k + 3];
        assert!((p[0] - t.cos()).abs() < 1e-3 && (p[1] + t.sin()).abs() < 1e-3, "{t}: {p:?}");
        assert!(grow.data[2 * k] == 0.0 && grow.data[2 * k + 1] >= 1.0);
    }
    assert!(grow.data.chunks(2).collect::<Vec<_>>().windows(2).all(|w| w[0][1] <= w[1][1]));
    assert_eq!(f.texts[240], "t = 6: q = 0.96017, p = 0.27942");
}

#[test]
fn axes_can_be_expressions() {
    let sheet = Sheet::new(&["x_1''=-2x_1+x_2,x_2''=x_1-2x_2,x_1(0)=1,x_2(0)=0,x_1'(0)=0,x_2'(0)=0"]);
    // x₁ − x₂ は角の速さ √3、x₁ + x₂ は 1
    let s = sheet.clone().set("axes", "x_1-x_2,x_1+x_2").scene(0);
    let (ts, l) = (&s.graphs[0].xs, line(&s, 0));
    assert_eq!(ts.len(), l.len());
    for (t, p) in ts.iter().zip(&l) {
        assert!((p[0] - (3f64.sqrt() * t).cos()).abs() < 1e-8 && (p[1] - t.cos()).abs() < 1e-8);
    }
    assert!(notes(&s).starts_with("横 x₁−x₂・縦 x₁+x₂"), "{}", notes(&s));
    // 1 つだけなら、横は時間
    let s = sheet.clone().set("axes", "x_1+x_2").scene(0);
    assert!(line(&s, 0).iter().all(|p| (p[1] - p[0].cos()).abs() < 1e-8));
    assert!(sheet.clone().set("axes", "x_1,x_2,x_1").error(0).contains("2 つまで"));
    assert!(sheet.clone().set("axes", "x_1,k").error(0).starts_with("軸に出す量: 変数 'k' はここでは使えません"));
    // 3D の表示では 3 つ目まで
    let s = Sheet::new(&["a'=-b,b'=a,c'=1,a(0)=1,b(0)=0,c(0)=0"]).solid().scene(0);
    assert!(line(&s, 0).iter().all(|p| (p[0] - p[2].cos()).abs() < 1e-8 && (p[1] - p[2].sin()).abs() < 1e-8));
}

// ---- 名前のぶつかり・書き間違い ----

#[test]
fn names_that_collide() {
    // 状態と同じ名前のスライダーがあっても、右の式の p は状態
    let s = Sheet::new(&["q'=p,p'=-kq,q(0)=1,p(0)=0"]).param("k", 4.0).param("p", 3.0).scene(0);
    follows(&graph(&s, 0, 0), |t| (2.0 * t).cos(), 1e-8);
    assert!(notes(&s).contains("p は、この行では状態です"), "{}", notes(&s));
    // 状態の名前がほかの行の関数
    let e = Sheet::new(&["p(x)=x^(2)", "q'=p,p'=-q"]).error(1);
    assert!(e.contains("p は、ほかの行で決めた名前です"), "{e}");
    // ほかの行で状態の文字を使うと、スライダーを足す誤りでなく、訳を言う
    let sheet = Sheet::new(&["q'=p,p'=-q", "y=p x", "y= @int(q,0,x)(q^(2))", "y= @sum(q,1,3) qx", "q'=2p,p'=-q", "f(q)=q^(2)", "q_(n+1)=q_(n)/2"]);
    let e = sheet.error(1);
    assert!(e.starts_with("p は、微分方程式の行の状態です") && !e.contains("変数 '"), "{e}");
    // 積分・和の文字、関数の引数、別の系の行、数列には関わらない
    let xs = [0.0, 1.0, 3.0];
    for (got, want) in sheet.graph(2, &xs).iter().zip([0.0, 1.0 / 3.0, 9.0]) {
        assert!((got - want).abs() < 1e-9, "{got} {want}");
    }
    assert_eq!(sheet.graph(3, &xs), [0.0, 6.0, 18.0]);
    follows(&graph(&sheet.scene(4), 0, 1), |t| (2f64.sqrt() * t).cos() - (2f64.sqrt() * t).sin() / 2f64.sqrt(), 1e-8);
    assert_eq!(sheet.graph(5, &xs), [0.0, 1.0, 9.0]);
    // 同じ名前のスライダーがあれば、ほかの行ではスライダー
    assert_eq!(sheet.param("p", 2.0).graph(1, &xs), [0.0, 2.0, 6.0]);
}

#[test]
fn mistakes_are_explained() {
    for (row, want) in [
        ("q'=p,p=-q", "「p=-q」は、導関数の式"),
        ("q'=p,p'=-r'", "r′ の r は、この行の状態ではありません"),
        ("q''=-q'',q(0)=1", "q″ は、式の右には書けません"),
        ("q'=p,q'=-p", "q の式が 2 つあります"),
        ("q'=p,p'=-kq", "変数 'k' はここでは使えません"),
        ("q'=p,p'=-x", "変数 'x' はここでは使えません"),
        ("q'=p,p'=-q,r(0)=1", "条件 r(…) の r は、この行の状態ではありません"),
        ("q'=p,p'=-q,q'(0)=1", "条件に書けるのは q, p です"),
        ("q'=p,p'=-q,q(0)=1,q(0)=2", "2 回書かれています"),
        ("q'=p,p'=-q,q(0)=1,p(1)=2", "時刻をそろえてください"),
        ("q'=p,p'=-q,q(0)=p", "q の初めの値は、数とスライダーだけ"),
        ("q'=[1,2],p'=1", "リスト・行列・ベクトルは使えません"),
        ("i'=-i,q'=1", "i は決まった数なので"),
        ("t'=1,q'=t", "t は時間なので"),
        ("q'=p,p'=", "p′ の式"),
        ("S'=-SI,I'=SI,S+I=1", "「S+I=1」は、導関数の式"),
    ] {
        let e = Sheet::new(&[row]).error(0);
        assert!(e.contains(want), "{row}: 「{e}」に「{want}」が無い");
        assert!(!e.contains('#') && !e.contains("内部"), "{row}: {e}");
    }
    let s = Sheet::new(&["q'=p,p'=-q"]);
    assert!(s.clone().set("watch", "p^(2)+k").error(0).starts_with("見張る量: 変数 'k'"));
    // 「スライダーを足す」ボタンの名前は、全部の式の決めていない文字（状態の文字は入らない）
    let e = Sheet::new(&["S'=- {beta} SI,I'= {beta} SI- {gamma} I, {omega} '=S"]).error(0);
    assert!(e.starts_with("S′ の式: 変数 'beta' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("beta"), "beta,gamma");
    // 注に出す式の書き方
    for (text, want) in [("((p^(2)+q^(2))/(2))", "(p²+q²)/2"), ("((p^(2))/(2))- cos (q)", "p²/2−cos q"), ("cos (q) p", "cos (q) p"), ("p((q)/(2))", "p(q/2)"), ("(p+q)/(2)", "(p+q)/2")] {
        let n = notes(&s.clone().set("watch", text).scene(0));
        assert!(n.contains(&format!("見張る量 {want} ")), "{text}: {n}");
    }
    assert!(s.clone().set("watch", "(p,q").error(0).contains("括弧"));
}

#[test]
fn other_ways_to_write() {
    // q′(t) = p(t): (t) は積でなく「t の関数」の印
    let plain = line(&Sheet::new(&["q'=p,p'=-q"]).scene(0), 0);
    assert_eq!(line(&Sheet::new(&["q'(t)=p(t),p'(t)=-q(t)"]).scene(0), 0), plain);
    assert_eq!(line(&Sheet::new(&["q′=p, p′=-q"]).scene(0), 0), plain);
    // 1 本だけ・高い階・ψ・γ
    follows(&graph(&Sheet::new(&["q''''=q,q(0)=1,q'(0)=0,q''(0)=-1,q'''(0)=0,0<=t<=10"]).scene(0), 0, 0), f64::cos, 1e-6);
    follows(&graph(&Sheet::new(&["q^((4))=q,q(0)=1,q'(0)=0,q''(0)=-1,q'''(0)=0,0<=t<=10"]).scene(0), 0, 0), f64::cos, 1e-6);
    follows(&graph(&Sheet::new(&["psi '=k psi ,psi (0)=2"]).param("k", -0.5).scene(0), 0, 0), |t| 2.0 * (-0.5 * t).exp(), 1e-9);
    follows(&graph(&Sheet::new(&["{gamma} '= {omega} , {omega} '=- {gamma} , {gamma} (0)=1, {omega} (0)=0"]).scene(0), 0, 0), f64::cos, 1e-8);
    // 2D の表示の、座標が 4 つの系（前は誤り）
    let s = Sheet::new(&["x'=z,y'=w,z'=-x,w'=-y,x(0)=1,y(0)=0,z(0)=0,w(0)=1"]).scene(0);
    assert!(line(&s, 0).iter().all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-8));
}

// ---- 計算し直し・覚えた結果・長い計算 ----

#[test]
fn changes_are_noticed() {
    // 定義を変えると、覚えた結果でなく新しい答え
    for w in [1.0f64, 2.0] {
        let s = Sheet::new(&[&format!("F(q)=-{w}q"), "q'=p,p'=F(q),q(0)=1,p(0)=0"]).scene(1);
        follows(&graph(&s, 0, 0), |t| (w.sqrt() * t).cos(), 1e-8);
    }
    let sheet = Sheet::new(&["V(q)= @sum(k,1,n) q^(k)", "q'=-V(q),q(0)=a"]).param("a", 1.0);
    for n in [1.0, 2.0] {
        let l = sheet.clone().param("n", n).read(1).unwrap();
        // 定義の中で数になってしまう n も、使ったスライダーに入る
        assert!(l.used_params.contains(&"n".to_string()) && l.used_params.contains(&"a".to_string()), "{:?}", l.used_params);
        let Plot::Scene(s) = l.plot else { panic!() };
        // n = 1: e^{−t}。n = 2: q′ = −q − q² は q = 1/(2e^t − 1)
        follows(&graph(&s, 0, 0), |t| if n == 1.0 { (-t).exp() } else { 1.0 / (2.0 * t.exp() - 1.0) }, 1e-9);
    }
    // 見張る量・刻みだけで使うスライダーも数える
    let used = Sheet::new(&["q'=p,p'=-q"]).param("m", 2.0).param("d", 0.1).set("watch", "m q").set("euler", true).set("h", "d").read(0).unwrap().used_params;
    assert!(used.contains(&"m".to_string()) && used.contains(&"d".to_string()), "{used:?}");
}

#[test]
fn a_long_run_is_split_and_gives_the_same_answer() {
    let sheet = Sheet::new(&["q'=p,p'=- sin q,q(0)=1,p(0)=0,0<=t<=4000"]).set("euler", true).set("h", 0.01);
    let whole = sheet.scene(0);
    timing::forget_all();
    timing::set_work_slice(20.0);
    let mut asked = 0;
    let split = loop {
        asked += 1;
        let _slice = timing::begin_slice();
        let s = sheet.scene(0);
        let left = timing::take_unfinished();
        if left.is_empty() {
            break s;
        }
        assert!(left.contains("t = "), "{left}");
        assert!(asked < 5000);
    };
    timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
    assert!(asked > 2, "{asked} 回");
    assert_eq!(whole.lines[0].points, split.lines[0].points);
    assert_eq!(whole.lines[1].points, split.lines[1].points);
    // 時間のグラフは、山と谷を残して間引く
    assert!(whole.graphs[0].xs.len() <= 4100);
    let top = graph(&whole, 0, 0).iter().fold(0.0f64, |m, v| m.max(v.1));
    assert!((top - 1.0).abs() < 1e-4, "{top}");
}
