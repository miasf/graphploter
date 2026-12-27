//! 確率微分方程式（文書 36 の RG1）のテスト。中身は `core/src/views/sde.rs`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Part, Role, Scene, Target};
use view::{points, Sheet};

/// 文 `頭` の後ろの数
fn number_after(text: &str, head: &str) -> f64 {
    let rest = text.split_once(head).unwrap_or_else(|| panic!("「{head}」が無い: {text}")).1;
    let digits: String = rest.replace('−', "-").chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    digits.parse().unwrap_or_else(|_| panic!("数でない: {text}"))
}

/// 図の行。画面と同じく、数の行 `X_0=1` はスライダー X0 にもする
fn sheet_of(rows: &[&str]) -> Sheet {
    rows.iter().fold(Sheet::new(rows), |s, r| match r.split_once('=').map(|(n, v)| (n.replace('_', ""), v.parse::<f64>())) {
        Some((n, Ok(v))) => s.param(&n, v),
        _ => s,
    })
}

fn line(s: &Scene, name: &str) -> Vec<[f64; 3]> {
    points(s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>())))
}

/// 折れ線の x での高さ
fn height(line: &[[f64; 3]], x: f64) -> f64 {
    let k = line.windows(2).position(|w| w[0][0] <= x && x <= w[1][0]).unwrap_or_else(|| panic!("{x} が線の外"));
    let (a, b) = (line[k], line[k + 1]);
    if b[0] == a[0] { a[1] } else { a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) }
}

/// 標本でない値の行
fn exactly(sheet: &Sheet, k: usize, want: f64, what: &str) {
    let s = sheet.scene(k);
    assert!(!s.kind.contains('±') && (number_after(&s.kind, "値 ") - want).abs() <= 1e-5 * want.abs().max(1.0), "{what}: {} と {want}", s.kind);
}

/// 値の行（標本から）と、書いた ± の 2.5 倍（標準誤差の 5 倍）で比べる
fn near(sheet: &Sheet, k: usize, want: f64, what: &str) {
    let s = sheet.scene(k);
    let (v, w) = (number_after(&s.kind, "値 "), number_after(&s.kind, "±"));
    assert!((v - want).abs() <= 2.5 * w && w < 0.1 * want.abs().max(1.0), "{what}: {} と {want}", s.kind);
}

/// $b=0$ なら、ふつうの微分方程式の解（どれも手で解いたもの）
#[test]
fn without_noise_it_is_the_ordinary_equation() {
    for (eq, start, at, want) in [
        ("dX_(t)=-X_(t) dt", "X_0=2", 3.0, 2.0 * (-3f64).exp()),
        ("dX_(t)=-X_(t) dt+0 dW_(t)", "X_0=2", 3.0, 2.0 * (-3f64).exp()),
        // ロジスティック方程式: 1/(1 + 9e^(−t))
        ("dX_(t)=X_(t)(1-X_(t))dt", "X_0=0.1", 4.0, 1.0 / (1.0 + 9.0 * (-4f64).exp())),
        ("d X_(t)=(2t)d t", "X_0=1", 3.0, 10.0),
        ("dX_(t)=((X_(t))/(1+t))dt", "X_0=1", 5.0, 6.0),
        // 時刻の間の値 X_{2.3} も
        ("dX_(t)=dt/(2X_(t))", "X_0=1", 2.3, 3.3f64.sqrt()),
    ] {
        let sheet = sheet_of(&[eq, start, &format!("y=X_({at})")]);
        let v = sheet.graph(2, &[0.0])[0];
        // 段の間は直線でつなぐ・表は単精度なので 10⁻⁵ まで
        assert!((v - want).abs() < 2e-5 * want.abs().max(1.0), "{eq}: {v} と {want}");
        let s = sheet.scene(0);
        assert!((height(&line(&s, "値"), at) - want).abs() < 1e-3, "{eq}");
        assert!(s.notes.iter().any(|n| n.contains("ふつうの微分方程式")) && s.actions.is_empty(), "{:?}", s.notes);
    }
    // 2 つの行の連立: X' = Y, Y' = −X は (sin, cos)
    let sheet = sheet_of(&["dX_(t)=Y_(t)dt", "dY_(t)=-X_(t)dt", "X_0=0", "Y_0=1", "y=X_2", "y=Y_2", "(X_(t),Y_(t))"]);
    assert!((sheet.graph(4, &[0.0])[0] - 2f64.sin()).abs() < 1e-5 && (sheet.graph(5, &[0.0])[0] - 2f64.cos()).abs() < 1e-5);
    let s = sheet.scene(6);
    line(&s, "値").iter().for_each(|p| assert!((p[0].hypot(p[1]) - 1.0).abs() < 1e-3));
}

/// 幾何ブラウン運動: 平均 $X_0e^{at}$、分散 $X_0^2e^{2at}(e^{b^2t}-1)$、$\ln X_t$ は正規分布
#[test]
fn a_growing_price() {
    // 平均・分散は方程式から、ほかは ln X_t が正規分布なので積分から（標本からの近似だったのを、2026-12-27 に式に）
    let rows = ["dX_(t)=0.1X_(t) dt+0.3X_(t) dW_(t)", "X_0=2", "E[X_2]", "V[X_2]", "E[ ln(X_2)]", "@prob(@cases(1,X_2>2;0))", "E[X_1X_2]"];
    let sheet = sheet_of(&rows).set("n", 20_000);
    let grow = 0.2f64.exp();
    exactly(&sheet, 2, 2.0 * grow, "平均");
    exactly(&sheet, 3, 4.0 * grow * grow * (0.18f64.exp() - 1.0), "分散");
    // ln X_t = ln 2 + (a − b²/2)t + bW_t
    exactly(&sheet, 4, 2f64.ln() + 0.2 - 0.09, "ln の平均");
    // P(X_2 > 2) = Φ((a − b²/2)·2/(b√2)) = Φ(0.259272486) = 0.602288
    exactly(&sheet, 5, 0.602288, "2 を超える確率");
    // E[X_1X_2] = X_0² e^{3a + b²}
    exactly(&sheet, 6, 4.0 * (0.3f64 + 0.09).exp(), "2 つの時刻の積の平均");
    // 正確な解 2e^{(a − b²/2)t + bW_t} に、道ごとに合う（同じブラウン運動 W）
    let sheet = sheet_of(&["dX_(t)=0.1X_(t) dt+0.3X_(t) dW_(t)", "X_0=2", "(X_3,2e^(0.055*3+0.3W_3))"]);
    points(&sheet.scene(2).points[0]).iter().for_each(|p| assert!((p[0] / p[1] - 1.0).abs() < 0.01, "{p:?}"));
}

/// 引き戻される動き（OU）: 平均 $X_0e^{-\theta t}$、分散 $\frac{\sigma^2}{2\theta}(1-e^{-2\theta t})$
#[test]
fn a_pull_towards_the_middle() {
    let rows = ["dX_(t)=- theta X_(t) dt+ sigma dW_(t)", "X_0=3", "E[X_1]", "V[X_1]", "V[X_6]", "{Cov} (X_6,X_7)"];
    let sheet = sheet_of(&rows).param("theta", 1.5).param("sigma", 0.8).set("n", 20_000);
    let var = |t: f64| 0.64 / 3.0 * (1.0 - (-3.0 * t).exp());
    exactly(&sheet, 2, 3.0 * (-1.5f64).exp(), "平均");
    exactly(&sheet, 3, var(1.0), "分散");
    exactly(&sheet, 4, 0.64 / 3.0, "落ち着いた分散 σ²/(2θ)");
    exactly(&sheet, 5, 0.64 / 3.0 * (-1.5f64).exp(), "1 だけ離れた共分散");
    let l = sheet.read(0).unwrap();
    assert!(l.used_params.contains(&"theta".to_string()) && l.used_params.contains(&"sigma".to_string()), "{:?}", l.used_params);
    // 初めの値も乱数にできる
    let s = sheet_of(&["dX_(t)=-X_(t) dt+dW_(t)", "X_0∼N(0,4)", "V[X_1]"]).set("n", 20_000);
    exactly(&s, 2, 4.0 * (-2f64).exp() + 0.5 * (1.0 - (-2f64).exp()), "初めが乱数");
}

/// 揺れの大きさが √X_t の方程式（1 次式でない）は標本から: 平均 1 + 2e^{−t}、分散 X_0·σ²(e^{−t} − e^{−2t}) + σ²(1 − e^{−t})²/2
#[test]
fn a_square_root_noise_is_sampled() {
    let sheet = sheet_of(&["dX_(t)=(1-X_(t)) dt+0.5 sqrt(X_(t)) dW_(t)", "X_0=3", "E[X_1]", "V[X_1]"]).set("n", 20_000);
    let r = (-1f64).exp();
    near(&sheet, 2, 1.0 + 2.0 * r, "平均");
    near(&sheet, 3, 0.75 * (r - r * r) + 0.125 * (1.0 - r).powi(2), "分散");
}

/// 絵: 道の束・太い 1 本・平均・帯と、時刻の ▶
#[test]
fn the_picture_of_the_paths() {
    let sheet = sheet_of(&["dX_(t)=-X_(t) dt+0.5 dW_(t)", "X_0=1"]);
    let s = sheet.scene(0);
    assert_eq!(s.feature, "sde");
    assert!(s.kind.contains("X_t の道（t = 0〜10）"), "{}", s.kind);
    let main = line(&s, "道");
    assert!(main[0][0] == 0.0 && main[0][1] == 1.0 && main.last().unwrap()[0] == 10.0);
    // 平均の線は e^(−t) の近く、帯は落ち着いた標準偏差 0.3536 の ±1.645 倍
    let mean = line(&s, "平均");
    for t in [0.5, 1.0, 3.0] {
        assert!((height(&mean, t) - (-t as f64).exp()).abs() < 0.06, "{t}: {}", height(&mean, t));
    }
    let band = &s.fills[0];
    assert!(band.role == Role::Aux && band.name == "5〜95 % の帯", "{}", band.name);
    let far: Vec<f64> = points(band).iter().filter(|p| p[0] > 9.0).map(|p| p[1]).collect();
    let (lo, hi) = (far.iter().copied().fold(f64::INFINITY, f64::min), far.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    assert!((-0.8..-0.5).contains(&lo) && (0.5..0.8).contains(&hi), "{lo} {hi}");
    // ▶: 太い道は、時刻とともに伸びる。最後のコマが初めの絵
    let f = s.frames.as_ref().unwrap();
    assert!(f.name == "t" && f.at == f.times.len() - 1 && f.times[0] == 0.0 && *f.times.last().unwrap() == 10.0);
    let k = s.lines.iter().position(|l| l.name == "道").unwrap();
    let grow = f.tracks.iter().find(|t| t.target == Target::Lines(k) && t.part == Part::Shown).unwrap();
    let ends: Vec<f64> = grow.data.chunks(2).map(|c| c[1]).collect();
    assert!(ends.windows(2).all(|w| w[1] > w[0]) && *ends.last().unwrap() as usize == main.len() && ends[0] == 1.0);
    // コマの文の時刻と、道の先の点
    assert!(f.texts[0].starts_with("t = 0：道 1、平均 1、標準偏差 0"), "{}", f.texts[0]);
    // 引き直すと道が変わり、同じ種なら同じ
    assert_eq!((s.actions[0].label.as_str(), &s.actions[0].what), ("引き直す", &Act::Set("seed".into(), "2".into())));
    let at = |seed: u32| line(&sheet.clone().set("seed", seed).scene(0), "道");
    assert!(at(1) == main && at(2) != main && at(2) == at(2));
    // ほかの行も同じ道: 行の種は @X seed で届く
    let other = sheet_of(&["dX_(t)=-X_(t) dt+0.5 dW_(t)", "X_0=1", "y=X_(x)"]).set("@X seed", 2);
    let v = other.graph(2, &[2.0])[0];
    assert!((v - height(&at(2), 2.0)).abs() < 1e-6, "{v}");
    // 本数・終わりの時刻・帯の割合
    let s = sheet.clone().set("copies", 3).set("until", 4).set("bandFrom", 25).set("bandTo", 75).scene(0);
    assert!(s.kind.contains("0〜4") && s.fills[0].name == "25〜75 % の帯" && s.notes.iter().any(|n| n.contains("道 3 本")), "{} {:?}", s.kind, s.notes);
}

/// 刻みを変えても、同じブラウン運動の道
#[test]
fn finer_steps_follow_the_same_path() {
    let rows = ["dX_(t)=sin(X_(t))dt+0.5cos(X_(t))dW_(t)", "X_0=1", "y=X_3", "y=W_3"];
    let at = |fine: u32, k: usize| sheet_of(&rows).set("@X fine", fine).graph(k, &[0.0])[0];
    assert!((at(4, 3) - at(10, 3)).abs() < 1e-6);
    let (coarse, middle, fine) = (at(5, 2), at(8, 2), at(12, 2));
    assert!((middle - fine).abs() < 0.02 && (middle - fine).abs() < (coarse - fine).abs() + 0.005, "{coarse} {middle} {fine}");
}

/// 2 つの行と、平面の道・同じブラウン運動・別のブラウン運動
#[test]
fn two_equations_in_the_plane() {
    let rows = [
        "dX_(t)=-X_(t) dt+dW_(t)", "dY_(t)=(X_(t)-Y_(t))dt+dB_(t)", "X_0=0", "Y_0=0", "(X_(t),Y_(t))", "{Corr} (W_2,B_2)", "V[W_2]", "X_(t)^(2)", "{Cov} (W_1,W_2)", "(X_(t),Y_(t),W_(t))",
    ];
    let sheet = sheet_of(&rows);
    let s = sheet.scene(4);
    assert!(s.feature == "sde" && s.kind.contains("平面の道"), "{}", s.kind);
    assert_eq!(line(&s, "道")[0][..2], [0.0, 0.0]);
    assert!(s.frames.as_ref().unwrap().tracks.iter().any(|t| matches!(t.target, Target::Points(_))) && s.fills.is_empty());
    // 別の名前のブラウン運動は無関係（標本 1 万個。4 倍の標準誤差まで）、分散は時刻、共分散は早いほうの時刻
    assert!(number_after(&sheet.scene(5).kind, "値 ").abs() < 0.04, "{}", sheet.scene(5).kind);
    // ブラウン運動の値だけの平均は、標本でなく、正確な値で出る（文書 41 の CG5）
    for (k, want) in [(5, 0.0), (6, 2.0), (8, 1.0)] {
        let kind = sheet.scene(k).kind;
        assert!((number_after(&kind, "値 ") - want).abs() < 1e-9 && kind.contains("正確") || k == 5, "{kind}");
    }
    let v = sheet.scene(7);
    assert!(line(&v, "道").iter().all(|p| p[1] >= 0.0) && line(&v, "平均").len() > 100, "{}", v.kind);
    assert!(sheet.clone().solid().scene(9).kind.contains("空間の道"));
    // 同じ W を使う 2 行: 差は揺れない（dX = dW, dY = dt + dW なら Y − X = t）
    let s = sheet_of(&["dX_(t)=dW_(t)", "dY_(t)=dt+dW_(t)", "X_0=0", "Y_0=0", "y=Y_3-X_3"]);
    assert!((s.graph(4, &[0.0])[0] - 3.0).abs() < 1e-5);
    // 引き直すのは、ブラウン運動を初めて書いた行だけ
    assert!(!s.scene(0).actions.is_empty() && s.scene(1).actions.is_empty() && s.scene(1).notes.iter().any(|n| n.contains("dX_t の行と同じ")));
}

/// 引き戻しの無い √ の揺れ（0 以上の過程）: 平均 $a+(X_0-a)e^{-t}$
#[test]
fn a_square_root_stays_real() {
    let sheet = sheet_of(&["dX_(t)=(a-X_(t))dt+ sqrt(X_(t)) dW_(t)", "X_0=0.5", "E[X_1]"]).param("a", 0.2).set("n", 20_000);
    let s = sheet.scene(0);
    assert!(s.notes.iter().any(|n| n.contains("√ の中")) && !s.notes.iter().any(|n| n.contains("決まらなくなった")), "{:?}", s.notes);
    // 負の側へはみ出した分のずれが少し残る（刻み 1/128）
    let v = number_after(&sheet.scene(2).kind, "値 ");
    assert!((v - (0.2 + 0.3 * (-1f64).exp())).abs() < 0.03, "{v}");
}

/// 読めないもの・足りないもの
#[test]
fn what_is_missing_is_said() {
    for (rows, part) in [
        (vec!["dX_(t)=-X_(t) dt+dW_(t)"], "変数 'X0'"),
        (vec!["dX_(t)=X_(t)+dW_(t)", "X_0=1"], "a dt + b dW_t"),
        (vec!["dX_(t)=dt*dW_(t)", "X_0=1"], "a dt + b dW_t"),
        (vec!["dX_(t)=k X_(t)dt+dW_(t)", "X_0=1"], "変数 'k'"),
        (vec!["dX_(t)=dt+dY_(t)", "dY_(t)=dW_(t)", "X_0=1", "Y_0=1"], "代入"),
    ] {
        let e = sheet_of(&rows).error(0);
        assert!(e.contains(part), "{}: {e}", rows[0]);
    }
    // 初めの値の行は、ふつうのスライダーのまま（過程の行があっても）
    let l = Sheet::new(&["dX_(t)=-a X_(t)dt+dW_(t)", "X_0=1"]).param("a", 1.0).read(1).unwrap();
    assert!(l.kind.contains("パラメータ"), "{}", l.kind);
    let e = sheet_of(&["dX_(t)=dW_(t)", "X_0=1", "y=X"]).error(2);
    assert!(e.contains("時刻"), "{e}");
    let e = sheet_of(&["dX_(t)=dW_(t)", "X_0=1", "y=X_(-1)"]).error(2);
    assert!(e.contains("以上"), "{e}");
    // 初めの値は同じ行でもよい
    assert!(sheet_of(&["dX_(t)=dW_(t),X_0=1"]).scene(0).kind.contains("道"));
    // ほかの行は前のまま: 微分の記号の無い漸化式・測度
    assert!(sheet_of(&["X_(n)=n^2"]).kind(0).contains("数列"));
}

/// スライダーを動かしても、ほかの標本に替わらない（道がなめらかに変わる）
#[test]
fn sliders_move_the_same_paths() {
    let at = |a: f64| line(&sheet_of(&["dX_(t)=-a X_(t) dt+0.5 dW_(t)", "X_0=1"]).param("a", a).scene(0), "道");
    let (p, q) = (at(1.0), at(1.001));
    assert!(p.iter().zip(&q).all(|(a, b)| (a[1] - b[1]).abs() < 0.005) && p != q);
}

/// 時刻を省いた $dX=-2X\,dt+0.3\,dW$・関数の形 $dX(t)=\dots$ も、$dX_t=\dots$ と同じ方程式
#[test]
fn time_may_be_left_out_or_written_as_an_argument() {
    let (mean, var) = ((-2f64).exp(), 0.0225 * (1.0 - (-4f64).exp()));
    for rows in [
        ["dX=-2X dt+0.3 dW", "X_0=1", "E[X_1]", "@var(X_1)"],
        ["dX=-2X dt+0.3 dW_(t)", "X_0=1", "E[X_1]", "@var(X_1)"],
        ["dX_(t)=-2X dt+0.3 dW", "X_0=1", "E[X_1]", "@var(X_1)"],
        ["dX(t)=-2X(t)dt+0.3dW(t)", "X(0)=1", "E[X(1)]", "@var(X(1))"],
    ] {
        let s = sheet_of(&[rows[0], &rows[1].replace("(0)", "_0"), rows[2], rows[3]]);
        exactly(&s, 2, mean, rows[0]);
        exactly(&s, 3, var, rows[0]);
    }
    // 連立: 揺れの無い行も一緒に。E[Y_2] = 1 + 2
    let s = sheet_of(&["dY=X dt", "dX=0.5 dW", "X_0=1", "Y_0=1", "E[Y_2]"]);
    near(&s, 4, 3.0, "連立");
    // 式は時刻を省き、初期値だけ関数の形で
    let read = |src: &str, row: &str| {
        let mut rows = [row.to_string()];
        let _defs = graph_core::generic::install(src, &mut rows, &Default::default()).unwrap();
        rows[0].clone()
    };
    assert_eq!(read("dX=-2X dt+0.3 dW", "X(0)=1"), "X_0=1");
    assert_eq!(read("dX=-2X dt+0.3 dW", "E[X(1)]"), "E[X_1]");
    // 過程でない関数の値の行は、そのまま
    assert_eq!(read("dY=-2Y dt+0.3 dW", "X(0)=1"), "X(0)=1");
    // W を決めていれば、確率微分方程式と読まない
    let s = Sheet::new(&["W(x)=x^(2)", "dX=-2X dt+0.3 dW"]);
    assert!(!s.read(1).is_ok_and(|l| l.kind.contains("の道")), "W の決まった行");
}
