//! 複素数の曲線の特異点のまわり（`core/src/views/singular/around.rs`）: 特異点の絡み目・消滅サイクル・ブローアップ・ミルナーファイバー。
//! 式は計算エンジンの文、答えは手計算。短い書き方（⚙）・定義の式のままの行・名前を変えた行が、同じ答えになることも確かめる

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use graph_core::views::Look;

/// 行の並びの最後の行を、`dims` 次元の図で読む。`settings` は ⚙ の値、`params` はスライダー
fn read(rows: &[&str], dims: usize, params: &[(&str, f64)], settings: &str) -> Result<Look, String> {
    graph_core::mesh::set_fixed_timing(true);
    let params: Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let space = Space::basic(dims, [0, 1, 2], vec![0.0; dims]);
    graph_core::views::look(&own[0], &params, &space, [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, settings)
}

fn scene(l: &Look) -> Scene {
    match (&l.plot, &l.over) {
        (Plot::Scene(s), _) => (**s).clone(),
        (_, Some(s)) => s.clone(),
        _ => panic!("図が無い: {}", l.kind),
    }
}

fn told(rows: &[&str], dims: usize, params: &[(&str, f64)], settings: &str) -> (Scene, String) {
    let l = read(rows, dims, params, settings).unwrap_or_else(|e| panic!("{rows:?} {settings}: {e}"));
    let s = scene(&l);
    let t = s.notes.join("\n");
    (s, t)
}

const PAIR: &str = "(z,w)∈ℂ^(2)";

fn germ(f: &str, settings: &str) -> (Scene, String) {
    told(&[PAIR, &format!("{f}=0")], 4, &[], &format!("germ=true\n{settings}"))
}

fn same(t: &str, words: &[&str], not: &[&str], what: &str) {
    for w in words {
        assert!(t.contains(w), "{what} に「{w}」が無い:\n{t}");
    }
    for w in not {
        assert!(!t.contains(w), "{what} に「{w}」がある:\n{t}");
    }
}

/// 曲線・μ・枝の数・開く回数（手計算）
const CURVES: [(&str, u64, usize, usize); 14] = [
    ("z^(2)-w^(3)", 2, 1, 1),
    ("z^(2)-w^(5)", 4, 1, 2),
    ("z*w", 1, 2, 1),
    ("z^(3)-w^(4)", 6, 1, 1),
    ("z^(2)-w^(4)", 3, 2, 2),
    ("z^(2)+w^(2)", 1, 2, 1),
    ("z^(3)+w^(3)", 4, 3, 1),
    ("z^(2)-w^(2)-w^(3)", 1, 2, 1),
    ("z^(2)*w+w^(3)", 4, 3, 1),
    ("z^(2)*w+w^(4)", 5, 2, 1),
    ("z^(3)+z*w^(3)", 7, 2, 2),
    ("z^(2)-2z*w^(2)+w^(4)-w^(5)", 4, 1, 2),
    ("(z-w)^(2)-w^(3)", 2, 1, 1),
    ("(z-w^(2))*(z-w^(2)-w^(3))", 5, 2, 3),
];

#[test]
fn four_views_give_the_same_milnor_number() {
    for (f, mu, r, times) in CURVES {
        let number = format!("μ（ミルナー数）= {mu}。");
        let wrong = [format!("μ（ミルナー数）= {}。", mu + 1), "合わない".into(), "合いません".into()];
        let wrong: Vec<&str> = wrong.iter().map(String::as_str).collect();
        let (s, t) = germ(f, "germv=link");
        same(&t, &[&number, &format!("成分の数: {r} 本")], &wrong, f);
        assert_eq!(s.lines.len(), r, "{f}");
        let (s, t) = germ(f, "germv=loops\ngermc=0.01");
        same(&t, &[&number, &format!("消滅サイクル: {mu} 本"), "3 通りの計算で同じ"], &wrong, f);
        assert_eq!(s.lines.len() as u64, mu, "{f}");
        let (_, t) = germ(f, "germv=blow");
        same(&t, &[&number, &format!("ブローアップの回数: {times} 回で"), &format!("枝は {r} 本")], &wrong, f);
        let (s, t) = germ(f, "germv=page\ngermt=0.7");
        same(&t, &[&number, &format!("境界 {r} 本"), &format!("f = 0 の曲線 {r} 本"), "3 通りの計算で同じ"], &wrong, f);
        assert!(!s.fills[0].is_empty() && s.lines.len() == r, "{f}");
    }
}

/// 球面で切る: ボタン・宣言した行・集合・名前と数を変えた行
#[test]
fn links_in_every_writing() {
    for (f, g, n, words, not) in [
        // 三つ葉（1 本）と、間違い（2 本）
        ("z^(2)=w^(3)", "p^(2)=q^(3)", 1, vec!["三つ葉", "gcd(2, 3) = 1 と同じ"], vec!["(2, 5)"]),
        ("z^(2)=w^(5)", "p^(2)=q^(5)", 1, vec!["(2, 5) 型のトーラス結び目"], vec!["三つ葉"]),
        ("z*w=0", "p*q=0", 2, vec!["絡み数: 1（"], vec!["絡み数: 2"]),
        ("z^(2)=w^(4)", "p^(2)=q^(4)", 2, vec!["絡み数: 2（"], vec!["絡み数: 1（"]),
        ("z^(3)=w^(4)", "p^(3)=q^(4)", 1, vec!["(3, 4) 型のトーラス結び目"], vec!["三つ葉"]),
        ("z^(3)=8w^(3)", "p^(3)=8q^(3)", 3, vec!["どの 2 本の間も 1"], vec!["どの 2 本の間も 2"]),
    ] {
        let count = format!("成分の数: {n} 本");
        let words: Vec<&str> = words.into_iter().chain([count.as_str()]).collect();
        let ball = "abs(z)^(2)+abs(w)^(2)=1/4";
        let own = "abs(p)^(2)+abs(q)^(2)=1/4";
        let set = |v: &str, f: &str, b: &str| format!("⦃{v}∣({v}∈ℂ^(2))∧({f}, {b})⦄");
        let (_, short) = told(&[PAIR, f], 4, &[], "germ=true\ngermr=0.5");
        same(&short, &words, &not, f);
        for rows in [vec![PAIR.to_string(), format!("{f}, {ball}")], vec![set("(z,w)", f, ball)], vec!["(p,q)∈ℂ^(2)".into(), format!("{own}, {g}")], vec![set("(p,q)", g, own)]] {
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            // 3D では行そのものの図、4D ではボタンで
            let (s, t) = told(&rows, 3, &[], "");
            same(&t, &words, &not, &format!("{rows:?} 3D"));
            assert_eq!(s.lines.len(), n);
            let (s, t) = told(&rows, 4, &[], "germ=true");
            same(&t, &words, &not, &format!("{rows:?} 4D"));
            assert_eq!(s.lines.len(), n);
            let line = |t: &str| t.lines().next().unwrap().to_string();
            assert!(rows[0].contains('p') || line(&t) == line(&short), "{t}\n{short}");
            assert!(rows[0].contains('p') || told(&rows, 3, &[], "").1.lines().next().unwrap() == line(&short));
        }
    }
    // 積分と、図の交わりが同じ
    let (_, t) = germ("z^(2)-w^(4)", "");
    same(&t, &["絡み数の積分: 2.000（図の交点から求めた絡み数と同じ）"], &[], "z²=w⁴");
}

/// 4 次元の図で、立体射影した輪は、行を 3 次元で描いた輪と同じ（極が隠れた軸のとき）
#[test]
fn the_same_curve_in_four_dimensions() {
    let row = "z^(2)=w^(3), abs(z)^(2)+abs(w)^(2)=1";
    let (a, _) = told(&[PAIR, row], 3, &[], "");
    let (b, _) = told(&[PAIR, row], 4, &[], "germ=true");
    assert_eq!(a.lines[0].points.len(), b.lines[0].points.len());
    assert!(a.lines[0].points.iter().zip(&b.lines[0].points).all(|(x, y)| (x - y).abs() < 1e-9));
}

/// 値をずらす: ⚙ の c と、式に c を書いた行（スライダー・数・移項した形）が同じ
#[test]
fn shifted_values_in_every_writing() {
    for (f, g, mu) in [("z^(2)+w^(2)", "p^(2)+q^(2)", 1), ("z^(2)-w^(3)", "p^(2)-q^(3)", 2), ("z^(3)-w^(4)", "p^(3)-q^(4)", 6)] {
        let count = format!("消滅サイクル: {mu} 本");
        let size = |t: &str| t.split("最大距離 ").nth(1).unwrap().split('）').next().unwrap().to_string();
        let (short, t) = germ(f, "germv=loops\ngermc=0.25");
        same(&t, &[&count, "今の c = 0.25 は⚙ の値"], &["消滅サイクル: 3 本"], f);
        for (rows, params) in [
            (vec![PAIR.to_string(), format!("{f}=c")], vec![("c", 0.25)]),
            (vec![PAIR.into(), format!("{f}=1/4")], vec![]),
            (vec![PAIR.into(), format!("{f}-0.25=0")], vec![]),
            (vec!["(p,q)∈ℂ^(2)".into(), format!("{g}=k")], vec![("k", 0.25)]),
            (vec![format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧({f}=c)⦄")], vec![("c", 0.25)]),
        ] {
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            let (s, u) = told(&rows, 4, &params, "germ=true\ngermv=loops");
            same(&u, &[&count, "今の c = 0.25 はこの行の値"], &[], &format!("{rows:?}"));
            assert_eq!(size(&u), size(&t), "{rows:?}");
            assert_eq!(s.lines.len(), short.lines.len());
            assert_eq!(s.lines[0].points, short.lines[0].points, "{rows:?}");
        }
    }
    // z² + w² = 1/4 の輪は、実の円 x² + z² = 1/4（z = x + iy、w は 3 つ目と 4 つ目の座標）
    let (s, _) = germ("z^(2)+w^(2)", "germv=loops\ngermc=0.25");
    for p in s.lines[0].points.chunks(3) {
        assert!((p[0].hypot(p[2]) - 0.5).abs() < 1e-6 && p[1].abs() < 1e-6, "{p:?}");
    }
    // c を 0 にすると、点だけ。文の数は同じ
    let (s, t) = germ("z^(2)-w^(3)", "germv=loops\ngermc=0");
    assert!(s.lines.is_empty() && !s.points.is_empty() && t.lines().count() == 3, "{t}");
    same(&t, &["2 本とも特異点の 1 点に縮んでいます"], &[], "c = 0");
}

/// 行に書いた c がちょうど 0 のとき: 定数の項が消えても、⚙ の既定の値 1 でなく、この行の値 0 で描く
#[test]
fn a_written_value_of_zero_is_zero() {
    for (rows, params) in [
        (vec![PAIR, "w^(2)-z^(3)=c"], vec![("c", 0.0)]),
        (vec![PAIR, "w^(2)=z^(3)+c"], vec![("c", 0.0)]),
        (vec![PAIR, "w^(2)-z^(3)-(k-1)=0"], vec![("k", 1.0)]),
        (vec!["(p,q)∈ℂ^(2)", "p^(2)-q^(3)=2a"], vec![("a", 0.0)]),
    ] {
        let (s, t) = told(&rows, 4, &params, "germ=true\ngermv=loops");
        assert!(s.lines.is_empty() && !s.points.is_empty(), "{rows:?}: {t}");
        same(&t, &["今は c = 0（この行の値）", "2 本とも特異点の 1 点に縮んでいます"], &["⚙ の値", "消滅サイクル: 2 本（"], &format!("{rows:?}"));
    }
    // c の無い行と、係数だけがスライダーの行は、⚙ の値のまま
    for (row, params) in [("w^(2)-z^(3)=0", vec![]), ("w^(2)-a*z^(3)=0", vec![("a", 1.0)])] {
        let t = told(&[PAIR, row], 4, &params, "germ=true\ngermv=loops").1;
        same(&t, &["消滅サイクル: 2 本", "今の c = 1 は⚙ の値"], &["1 点に縮んでいます"], row);
    }
}

/// 方向で開く: ⚙ と、w = uz を自分で入れた行
#[test]
fn openings_in_every_writing() {
    // (式, 開いた式, 自分で入れた行, 偽の行)
    for (f, own, by_hand, wrong) in [
        ("z^(2)-w^(2)-w^(3)", "−zu³ − u² + 1", "z^(2)=(u*z)^(2)+(u*z)^(3)", "z^(2)=(u*z)^(2)+z^(3)"),
        ("z^(2)-w^(3)", "−zu³ + 1", "z^(2)-(u*z)^(3)=0", "z^(2)-(u*z)^(4)=0"),
        ("w^(2)-z^(4)", "−z² + u²", "(u*z)^(2)=z^(4)", "(u*z)^(2)=z^(3)"),
        ("w^(2)-z^(3)", "u² − z", "(u*z)^(2)=z^(3)", "(u*z)^(2)=z^(4)"),
    ] {
        let line = format!("f = z² · ({own})");
        let (s, t) = germ(f, "germv=blow\ngermu=u\ngermk=1");
        same(&t, &["w = uz を入れると", &line, "例外因子 z = 0"], &[], f);
        assert!(s.fills.iter().any(|l| l.name.contains("例外因子")) && s.lines.iter().any(|l| l.name.contains("例外因子")), "{f}");
        let read = |row: &str| told(&["(z,u)∈ℂ^(2)", row], 4, &[], "").1;
        let part = format!("z² · ({own})");
        same(&read(by_hand), &[&part, "例外因子 z = 0"], &[], by_hand);
        same(&read(&format!("⦃(z,u)∣((z,u)∈ℂ^(2))∧({by_hand})⦄").replace("⦄", "⦄")), &[&part], &[], by_hand);
        same(&read(wrong), &[], &[&part], wrong);
    }
    // もう 1 枚の図 z = vw と、2 回目
    same(&germ("z^(2)-w^(3)", "germv=blow").1, &["z = vw を入れると f = w² · (v² − w)", "v = 0 で交わる", "1 回で"], &["2 回で"], "尖点");
    same(&germ("w^(2)-z^(4)", "germv=blow\ngermk=2").1, &["2 回目（1 回目の図の点 (0, 0) を原点に移して）", "u² − 1", "u = −1, 1", "2 回で"], &["1 回で"], "接する 2 本");
    // 実数の曲線
    let real = |f: &str| told(&[f], 3, &[], "germ=true");
    let (s, t) = real("y^(2)=x^(2)+x^(3)");
    same(&t, &["y = ux を入れると f = x² · (", "u = −1, 1 で交わる", "μ（ミルナー数）= 1。"], &["μ（ミルナー数）= 2。"], "実の節点");
    assert!(s.lines.iter().any(|l| l.name.contains("例外因子 x = 0（重複度 2）")));
    // 交わりの点 (0, ±1)
    assert_eq!(s.points.iter().find(|l| l.name == "交点").unwrap().points, [0.0, -1.0, 0.0, 0.0, 1.0, 0.0]);
    same(&real("y^(2)=x^(3)").1, &["u = 0 で交わる", "μ（ミルナー数）= 2。", "1 回で"], &["−1, 1"], "実の尖点");
    same(&real("y^(2)=x^(4)").1, &["2 回で", "μ（ミルナー数）= 3。"], &["1 回で"], "実の接する 2 本");
    same(&told(&["⦃(a,b)∣b^(2)=a^(3)⦄"], 3, &[], "germ=true").1, &["b = ua を入れると f = a² · ("], &[], "名前を変えた集合");
}

/// ミルナーファイバー: ⚙ と、arg・f/|f| で書いた行
#[test]
fn pages_in_every_writing() {
    let ball = "abs(z)^(2)+abs(w)^(2)=1";
    for (f, mu, rims, shape) in [("z*w", 1, 2, "標数 0、境界 2 本、種数 0"), ("z^(2)+w^(3)", 2, 1, "標数 −1、境界 1 本、種数 1"), ("z^(2)+w^(4)", 3, 2, "標数 −2、境界 2 本、種数 1")] {
        let number = format!("μ（ミルナー数）= {mu}。3 通り");
        let edge = format!("f = 0 の曲線 {rims} 本");
        let own = |rows: &[&str], params: &[(&str, f64)]| {
            for dims in [3, 4] {
                let (s, t) = told(rows, dims, params, "");
                same(&t, &[shape, &number, &edge], &["種数 2"], &format!("{rows:?} {params:?}"));
                assert!(!s.fills[0].is_empty());
            }
        };
        for q in [0.5, -2.0] {
            same(&germ(f, &format!("germv=page\ngermr=1\ngermt={q}")).1, &[shape, &number, &edge], &["種数 2"], f);
            own(&[PAIR, &format!("arg({f})=q, {ball}")], &[("q", q)]);
            own(&[PAIR, &format!("({f})/abs({f})=e^(i*q), {ball}")], &[("q", q)]);
            own(&[&format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(arg({f})=q, {ball})⦄")], &[("q", q)]);
            let g = f.replace('z', "p").replace('w', "s");
            own(&["(p,s)∈ℂ^(2)", &format!("abs(p)^(2)+abs(s)^(2)=1, arg({g})=q")], &[("q", q)]);
        }
        // どの θ でも、縁の曲線は同じ
        let rim = |q: f64| germ(f, &format!("germv=page\ngermr=1\ngermt={q}")).0.lines.iter().flat_map(|l| l.points.clone()).collect::<Vec<_>>();
        assert_eq!(rim(0.3), rim(4.0));
    }
    // arg の値の外・大きさが 1 でない相手: 空だと言い、面を出さない
    for (row, why) in [("arg(z*w)=4", "点がありません"), ("z*w/abs(z*w)=2", "点がありません"), ("arg(z*w+1)=0", "f(0, 0) = 1")] {
        let (s, t) = told(&[PAIR, &format!("{row}, {ball}")], 4, &[], "");
        same(&t, &[why], &["種数"], row);
        assert!(s.fills.is_empty());
    }
}

/// 見られないときは、わけを言う
#[test]
fn refusals() {
    for mode in ["link", "blow", "page"] {
        let say = |f: &str| germ(f, &format!("germv={mode}")).1;
        same(&say("z^(2)+w^(2)-1"), &["f(0, 0) = −1 で 0 でない", "特異点はありません"], &["μ（ミルナー数）="], "円");
        same(&say("(z-1)^(2)-(w+2)^(3)"), &["f(0, 0) = −7 で 0 でない", "特異点は (1, −2)"], &["μ（ミルナー数）="], "ずれた尖点");
        same(&say("z^(2)*w"), &["孤立していません", "z = 0"], &["μ（ミルナー数）="], "重なった直線");
        same(&say("(z-w^(2))^(2)"), &["孤立していません"], &["μ（ミルナー数）="], "重なった放物線");
    }
    same(&germ("z^(2)", "germv=loops").1, &["孤立していません"], &["μ（ミルナー数）="], "z²");
    // 原点から離れた所だけが重なった式は、原点では見られる
    same(&germ("(z-1)^(2)*(z^(2)-w^(3))", "germv=blow").1, &["μ（ミルナー数）= 2。"], &["孤立していません"], "離れた重なり");
    // z² − w² − w³ のほかの特異な値は、w = −2/3 での −4/27 = −0.148…
    let node = |c: f64| told(&[PAIR, "z^(2)-w^(2)-w^(3)=c"], 4, &[("c", c)], "germ=true\ngermv=loops").1;
    same(&node(-1.0), &["大きすぎて", "|c| ≈ 0.14"], &["消滅サイクル: 1 本"], "大きい c");
    same(&node(-0.13), &["消滅サイクル: 1 本"], &["大きすぎて"], "小さい c");
    same(&node(1.0), &["消滅サイクル: 1 本"], &["大きすぎて"], "特異な値に当たらない向き");
    // なめらかな点
    same(&germ("z-w^(2)", "germv=blow").1, &["すでに非特異"], &[], "放物線");
}

/// ボタン: 複素数の多項式の行と、原点が特異点の実数の曲線だけに出る。押す前の図と文は、今までのまま
#[test]
fn buttons() {
    let has = |rows: &[&str], dims: usize, params: &[(&str, f64)]| read(rows, dims, params, "").unwrap().over.is_some_and(|s| s.actions.iter().any(|a| a.label == "特異点のまわりを見る"));
    assert!(has(&[PAIR, "z^(2)=w^(3)"], 4, &[]) && has(&[PAIR, "z^(2)+w^(2)=c"], 4, &[("c", 1.0)]));
    assert!(has(&["y^(2)=x^(3)"], 3, &[]) && has(&["y^(2)=x^(3)+a*x^(2)"], 3, &[("a", 1.0)]));
    for rows in [&["y^(2)=x^(3)+1"][..], &["x^(2)+y^(2)=1"], &["y=x^(2)"], &["y^(2)=x^(3)+a"], &[PAIR, "z+w=0"], &["x^(2)+y^(2)=z^(2)"]] {
        assert!(!has(rows, 4, &[("a", 0.0)]), "{rows:?}");
    }
}

/// スライダー・⚙ を動かしても、文の数が変わらない
#[test]
fn the_number_of_lines_does_not_change() {
    let count = |rows: &[&str], params: &[(&str, f64)], set: &str| told(rows, 4, params, set).1.lines().count();
    for v in [-1.0, 0.0, 0.01, 0.5, 2.0, 50.0] {
        for f in ["z^(2)+w^(2)=c", "z^(2)=w^(2)+w^(3)+c"] {
            assert_eq!(count(&[PAIR, f], &[("c", v)], "germ=true\ngermv=loops"), 3, "{f} c = {v}");
            for mode in ["link", "blow", "page"] {
                assert_eq!(count(&[PAIR, f], &[("c", v)], &format!("germ=true\ngermv={mode}")), 4, "{f} {mode} c = {v}");
            }
        }
        assert_eq!(count(&[PAIR, "z^(2)=w^(2)+w^(3)"], &[], &format!("germ=true\ngermr={v}")), 4, "ε = {v}");
        assert_eq!(count(&[PAIR, "z^(2)=w^(2)+w^(3), abs(z)^(2)+abs(w)^(2)=q"], &[("q", v)], "germ=true"), 4, "ε² = {v}");
        assert_eq!(count(&[PAIR, "arg(z^(2)+w^(3))=q, abs(z)^(2)+abs(w)^(2)=1"], &[("q", v)], ""), 4, "θ = {v}");
        assert_eq!(count(&[PAIR, "arg(z*w)=1, abs(z)^(2)+abs(w)^(2)=q"], &[("q", v)], ""), 4, "半径² = {v}");
    }
}

/// 名前を付けた関数 f(z,w) で書いた教科書の形: f = 0・f = c・f(z, uz) = 0・arg f = θ・V ∩ S
#[test]
fn named_functions_and_sets() {
    let f = "f(z,w)=z^(2)-w^(3)";
    let on = |rows: &[&str], p: &[(&str, f64)], set: &str| told(rows, 4, p, set).1;
    same(&on(&[PAIR, f, "f(z,w)=0"], &[], "germ=true"), &["成分の数: 1 本", "三つ葉", "μ（ミルナー数）= 2。"], &["成分の数: 2 本"], "f = 0");
    same(&on(&[PAIR, f, "f(z,w)=c"], &[("c", 0.5)], "germ=true\ngermv=loops"), &["消滅サイクル: 2 本", "今の c = 0.5 はこの行の値"], &["消滅サイクル: 1 本"], "f = c");
    same(&on(&["(z,u)∈ℂ^(2)", f, "f(z,u*z)=0"], &[], ""), &["z² · (−zu³ + 1)"], &["z³ ·"], "f(z, uz)");
    same(&on(&["(v,w)∈ℂ^(2)", f, "f(v*w,w)=0"], &[], ""), &["w² · (v² − w)"], &["w³ ·"], "f(vw, w)");
    same(&on(&[PAIR, f, "arg(f(z,w))=q, abs(z)^(2)+abs(w)^(2)=1"], &[("q", 1.0)], ""), &["境界 1 本、種数 1", "μ（ミルナー数）= 2。"], &["境界 2 本"], "arg f");
    same(&on(&[PAIR, f, "f(z,w)/abs(f(z,w))=e^(i*q), abs(z)^(2)+abs(w)^(2)=1"], &[("q", 5.0)], ""), &["境界 1 本、種数 1"], &["点がありません"], "f/|f|");
    let sets = ["V=⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)=w^(3))⦄", "S=⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+abs(w)^(2)=1)⦄", "V∩S"];
    same(&on(&sets, &[], "germ=true"), &["成分の数: 1 本", "三つ葉", "μ（ミルナー数）= 2。"], &["成分の数: 2 本"], "V ∩ S");
}

/// ∈ ℂ² を書いていない集合: z, w と絶対値の 2 乗・一覧の宣言があれば複素数。実数と宣言していれば実数のまま
#[test]
fn sets_without_the_ambient_space() {
    let row = "⦃(z,w)∣z^(2)=w^(3), abs(z)^(2)+ abs(w)^(2)=1⦄";
    for dims in [3, 4] {
        let set = if dims == 4 { "germ=true" } else { "" };
        for rows in [&[row][..], &[PAIR, row], &["(p,q)∈ℂ^(2)", "⦃(p,q)∣p^(2)=q^(3), abs(p)^(2)+ abs(q)^(2)=1⦄"]] {
            same(&told(rows, dims, &[], set).1, &["成分の数: 1 本", "三つ葉"], &["成分の数: 2 本"], &format!("{rows:?} {dims}"));
        }
        let page = "⦃(z,w)∣arg (z*w)=1, abs(z)^(2)+ abs(w)^(2)=1⦄";
        same(&told(&[page], dims, &[], "").1, &["境界 2 本、種数 0"], &["境界 1 本"], page);
    }
    for rows in [&["(z,w)∈ℝ^(2)", row][..], &["⦃(z,w)∣z^(2)=w^(3), z^(2)+w^(2)=1⦄"], &["⦃(x,y)∣x^(2)=y^(3), abs(x)^(2)+abs(y)^(2)=1⦄"]] {
        let l = read(rows, 3, &[], "").unwrap();
        assert!(!l.kind.contains("絡み目"), "{rows:?}: {}", l.kind);
    }
}

/// 複素数の係数・小数の係数でも同じ
#[test]
fn other_coefficients() {
    // z² + iw³ は z² = w³ と同じ形、z² + 2izw − w² = (z + iw)² は重なった直線
    for (row, mu) in [("z^(2)+i*w^(3)", 2), ("(1+i)*z^(2)-0.3w^(4)", 3), ("i*z*w+w^(3)", 1)] {
        let number = format!("μ（ミルナー数）= {mu}。");
        for mode in ["link", "loops", "blow", "page\ngermt=1"] {
            same(&germ(row, &format!("germv={mode}\ngermc=0.1")).1, &[&number], &["合わない"], row);
        }
    }
    let t = germ("(z+i*w)^(2)", "germv=link").1;
    same(&t, &[], &["μ（ミルナー数）="], "重なった直線（複素数の係数）");
}

/// 複素数と読めなかった集合は、実数の集合のまま（実数の曲線として開くボタンだけ）
#[test]
fn real_sets_keep_their_reading() {
    let l = read(&["⦃(z,w)∣z^(2)=w^(3), abs(z)^(2)+abs(w)^(2)<1⦄"], 3, &[], "").unwrap();
    assert!(!l.kind.contains("複素数として扱います") && !l.kind.contains("絡み目"), "{}", l.kind);
    assert!(l.over.is_none_or(|s| s.actions.is_empty()));
}
