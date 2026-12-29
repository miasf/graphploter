//! 乱数の標本（文書 25 の FV1）のテスト。中身は `core/src/views/random.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_random)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Part, Role, Scene, Target};
use view::{points, Sheet};

/// 組の行の標本（引いた順）の成分
fn pairs(s: &Scene) -> (Vec<f64>, Vec<f64>) {
    points(&s.points[0]).iter().map(|p| (p[0], p[1])).unzip()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let (p, q) = (mean(a), mean(b));
    let cov = |a: &[f64], p: f64, b: &[f64], q: f64| a.iter().zip(b).map(|(x, y)| (x - p) * (y - q)).sum::<f64>();
    cov(a, p, b, q) / (cov(a, p, a, p) * cov(b, q, b, q)).sqrt()
}

/// 値の行・注の文から、`頭` の後ろの数
fn number_after(text: &str, head: &str) -> f64 {
    let rest = text.split_once(head).unwrap_or_else(|| panic!("「{head}」が無い: {text}")).1;
    let digits: String = rest.replace('−', "-").chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    let v: f64 = digits.parse().unwrap_or_else(|_| panic!("数でない: {text}"));
    let power: String = rest.split_once("×10").filter(|(m, _)| m.chars().count() == digits.chars().count()).map_or(String::new(), |(_, e)| {
        e.chars().map_while(|c| if c == '⁻' { Some('-') } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).map(|k| (b'0' + k as u8) as char) }).collect()
    });
    v * 10f64.powi(power.parse().unwrap_or(0))
}

/// 名前の付いた線の点（切れ目は除く）
fn curve(s: &Scene, name: &str) -> Vec<[f64; 3]> {
    let l = s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い"));
    points(l).into_iter().filter(|p| p[0].is_finite()).collect()
}

/// 折れ線の x での高さ
fn height(line: &[[f64; 3]], x: f64) -> f64 {
    let k = line.windows(2).position(|w| w[0][0] <= x && x <= w[1][0]).unwrap_or_else(|| panic!("{x} が線の外"));
    let (a, b) = (line[k], line[k + 1]);
    if b[0] == a[0] { a[1] } else { a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) }
}

/// ヒストグラムの面積
fn area(t: &[f64]) -> f64 {
    t.chunks_exact(9).map(|p| 0.5 * ((p[3] - p[0]) * (p[7] - p[1]) - (p[6] - p[0]) * (p[4] - p[1])).abs()).sum()
}

// ---------------------------------------------------------------------------
// 指示書のテスト
// ---------------------------------------------------------------------------

/// 平均・分散が標準誤差の 4 倍以内（分布ごと・種 5 通り。式の道を通した標本で）
#[test]
fn moments_of_every_distribution() {
    // (行, 平均, 分散, 4 次の中心モーメント)。4 次の値は分散の標準誤差 √((μ₄ − σ⁴)/n) に使う（どれも教科書の式を手で計算）
    let cases: [(&str, f64, f64, f64); 9] = [
        ("X∼N(2,9)", 2.0, 9.0, 3.0 * 81.0),
        ("X∼U(-1,3)", 1.0, 16.0 / 12.0, 256.0 / 80.0),
        ("X∼ {Exp} (0.5)", 2.0, 4.0, 9.0 * 16.0),
        ("X∼ {Gamma} (3,2)", 6.0, 12.0, 3.0 * 144.0 + 6.0 * 3.0 * 16.0),
        // Beta(2, 3): 平均 2/5、分散 1/25、とがり 3 + 6(25·... )= 3 − 0.642857… = 2.357143
        ("X∼ {Beta} (2,3)", 0.4, 0.04, 2.357142857142857 * 0.0016),
        ("X∼ {Bin} (10,0.3)", 3.0, 2.1, 2.1 * (1.0 + 3.0 * 8.0 * 0.21)),
        ("X∼ {Poisson} (4)", 4.0, 4.0, 4.0 + 48.0),
        ("X∼(1,2,3,4,5,6)", 3.5, 35.0 / 12.0, 14.729166666666666),
        ("X∼f", 3.0, 3.0, 3.0 * 9.0 + 6.0 * 3.0),
    ];
    let n = 10_000.0f64;
    for (line, m, v, fourth) in cases {
        for seed in 1..=5 {
            let s = Sheet::new(&[line, "f(x)=x^(2)e^(-x) @indicator( @cases(1, 0<=x; 0) )", "(X,X)"]).set("n", n).set("@X seed", seed).scene(2);
            let (x, y) = pairs(&s);
            assert_eq!((x.len(), &x), (n as usize, &y), "{line}: X と X は同じ列");
            let a = mean(&x);
            assert!((a - m).abs() < 4.0 * (v / n).sqrt(), "{line} 種 {seed}: 平均 {a}");
            let b = mean(&x.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>());
            assert!((b - v).abs() < 4.0 * ((fourth - v * v) / n).sqrt(), "{line} 種 {seed}: 分散 {b}");
        }
    }
}

#[test]
fn the_same_name_is_the_same_column_and_other_indices_are_not() {
    // X − X は 0（1 点に重さ 1 の棒）
    let s = Sheet::new(&["X∼N(0,1)", "X-X", "(X,X)"]).scene(1);
    assert!(s.fills.is_empty());
    assert_eq!(points(&s.points[0]), [[0.0, 1.0, 0.0]]);
    // X_1 と X_2・X と Y・種違いは、相関 0.03 未満（1 万個）
    let sheet = Sheet::new(&["X_(k)∼N(0,1)", "A,B∼N(0,1)", "(X_1,X_2)", "(A,B)", "(X_1,A)", "(X_1,X_1+X_2)", "(X_(1),X_1)"]).set("n", 10_000);
    for k in [2, 3, 4] {
        let (x, y) = pairs(&sheet.scene(k));
        assert!(correlation(&x, &y).abs() < 0.03, "{k}: {}", correlation(&x, &y));
    }
    // X₁ と X₁ + X₂ の相関は 1/√2（列を取り違えると 0 か 1 になる）
    let (x, y) = pairs(&sheet.scene(5));
    assert!((correlation(&x, &y) - 0.5f64.sqrt()).abs() < 0.03);
    let (x, y) = pairs(&sheet.scene(6));
    assert_eq!(x, y);
}

#[test]
fn more_samples_keep_the_first_ones() {
    let at = |n: u32| pairs(&Sheet::new(&["X∼N(0,1)", "Y∼ {Gamma} (0.5,1)", "(X,Y)"]).set("n", n).scene(2));
    let (small, large) = (at(1000), at(2000));
    assert_eq!((small.0.len(), large.0.len()), (1000, 2000));
    assert_eq!((&small.0[..], &small.1[..]), (&large.0[..1000], &large.1[..1000]));
    // 種を替えると、別の標本
    assert_ne!(pairs(&Sheet::new(&["X∼N(0,1)", "Y∼N(0,1)", "(X,Y)"]).set("@X seed", 2).scene(2)).0, pairs(&Sheet::new(&["X∼N(0,1)", "Y∼N(0,1)", "(X,Y)"]).scene(2)).0);
}

/// 数列の行 `rows[k]` の、番号 0 から `end` までの値（n → aₙ。画面の `askView` と同じ口）
fn terms(rows: &[&str], k: usize, end: u32) -> Vec<(f64, f64)> {
    graph_core::definitions(&rows.join("\n"));
    let r = graph_core::view_answer("samples", &format!("0,{end},1000"), rows[k], "R0", &[0.0, 0.0]).unwrap();
    let from = number_after(&r.head, "\"from\":");
    r.data.iter().enumerate().map(|(j, v)| (from + j as f64, *v as f64)).collect()
}

fn term(t: &[(f64, f64)], n: f64) -> f64 {
    t.iter().find(|t| t.0 == n).unwrap_or_else(|| panic!("{n} 番が無い（{} 項）", t.len())).1
}

#[test]
fn running_means_do_not_depend_on_the_upper_end() {
    let rows = ["X_(k)∼U(0,1)", "a_(n)=((1)/(n)) @sum(k,1,n) X_(k)", "⦃(k,X_(k))∣k∈⦃1,2,3,4,5,6,7,8,9,10⦄⦄", "y=((1)/(10)) @sum(k,1,10) X_(k)", "y=a_10", "y=X_3"];
    let ten = term(&terms(&rows, 1, 10), 10.0);
    assert_eq!(ten, term(&terms(&rows, 1, 100), 10.0));
    let sheet = Sheet::new(&rows);
    // (k, X_k) の 10 点の平均と一致
    let s = sheet.scene(2);
    let ks: Vec<(i64, f64)> = s.points.iter().flat_map(|l| l.points.chunks_exact(3)).map(|p| (p[0].round() as i64, p[1])).collect();
    assert_eq!(ks.iter().map(|p| p.0).collect::<Vec<_>>(), (1..=10).collect::<Vec<_>>(), "{}", s.kind);
    assert!((mean(&ks.iter().map(|p| p.1).collect::<Vec<_>>()) - ten).abs() < 1e-6);
    assert!((sheet.graph(3, &[0.0])[0] - ten).abs() < 1e-7 && (sheet.graph(4, &[0.0])[0] - ten).abs() < 1e-7);
    assert!((sheet.graph(5, &[0.0])[0] - ks[2].1).abs() < 1e-6);
}

#[test]
fn an_index_found_while_drawing() {
    // X_{round(x)} の x = 3 の値は X_3。3.4 も 3 番、整数でない番号は値なし
    let sheet = Sheet::new(&["X_(k)∼N(0,1)", "y=X_(round (x))", "y=X_3", "y=X_(x)", "y=sin(x)+0.1X_(round (10x))"]);
    let (a, b) = (sheet.graph(1, &[3.0, 3.4, 4.0, -2.0]), sheet.graph(2, &[0.0])[0]);
    assert_eq!((a[0], a[1]), (b, b));
    assert!(a[2] != b && a.iter().all(|v| v.is_finite()));
    let c = sheet.graph(3, &[3.0, 3.5]);
    assert!(c[0] == b && c[1].is_nan());
    // 画面と同じ入口でも描ける（GPU でなく CPU の道）
    assert!(!sheet.mesh(1).positions().is_empty() && !sheet.mesh(4).positions().is_empty());
}

#[test]
fn the_distribution_of_a_square() {
    // U ∼ U(0, 1), Y = U²: 累積 √y、大きい順 (1 − s)²（どちらも 10⁻³。等間隔の標本）
    let sheet = Sheet::new(&["U∼U(0,1)", "Y=U^(2)"]);
    let s = sheet.clone().set("show", "below").scene(1);
    assert!(s.kind.contains("等間隔"), "{}", s.kind);
    let line = curve(&s, "標本");
    for y in [0.001, 0.01, 0.09, 0.25, 0.5, 0.81, 0.99] {
        assert!((height(&line, y) - f64::sqrt(y)).abs() < 1e-3, "{y}: {}", height(&line, y));
    }
    let line = curve(&sheet.clone().set("show", "above").scene(1), "標本");
    assert!((height(&line, 0.25) - 0.5).abs() < 1e-3);
    let mut line = curve(&sheet.clone().set("show", "sorted").scene(1), "標本");
    line.reverse();
    for s in [0.01, 0.2, 0.5, 0.9, 0.99] {
        assert!((height(&line, s) - (1.0 - s) * (1.0 - s)).abs() < 1e-3, "{s}: {}", height(&line, s));
    }
    // ⚙ で乱数の標本にもできる（標本の誤差 1/√n の幅で合う）
    let s = sheet.set("show", "below").set("random", true).scene(1);
    assert!(!s.kind.contains("等間隔") && (height(&curve(&s, "標本"), 0.25) - 0.5).abs() < 0.05);
}

#[test]
fn exact_probabilities_of_known_distributions() {
    // 参照値: Φ(1) = 0.8413447460685429、Φ(1.96) = 0.9750021048517795（数表）。ほかは手計算
    let rows = [
        "X∼N(0,1)", "K∼ {Bin} (10,0.3)", "D∼(1,2,3,4,5,6)", "T∼ {Exp} (2)", "W∼U(0,4)", "L∼ {Poisson} (2)", "G∼ {Gamma} (3,2)", "B∼ {Beta} (2,3)",
    ];
    let cases = [
        ("@prob(@cases(1,X<=1;0))", 0.8413447460685429),
        ("@prob(@cases(1,X>1;0))", 1.0 - 0.8413447460685429),
        ("@prob(@cases(1,-1<=X<=1;0))", 2.0 * 0.8413447460685429 - 1.0),
        ("@prob(@cases(1, abs(X)>1.96;0))", 2.0 * (1.0 - 0.9750021048517795)),
        ("@prob(@cases(1, abs(X)<=1.96;0))", 2.0 * 0.9750021048517795 - 1.0),
        ("@prob(@cases(1,3-2X<1;0))", 1.0 - 0.8413447460685429),
        // Bin(10, 0.3): P(X ≤ 1) = 0.7¹⁰ + 10·0.3·0.7⁹、P(X < 1) = 0.7¹⁰、P(X = 0) も
        ("@prob(@cases(1,K<=1;0))", 0.0282475249 + 3.0 * 0.040353607),
        ("@prob(@cases(1,K<1;0))", 0.0282475249),
        ("@prob(@cases(1,K=0;0))", 0.0282475249),
        ("@prob(@cases(1,K>=10;0))", 0.3f64.powi(10)),
        ("@prob(@cases(1,K<=10;0))", 1.0),
        // 端の丸め: K/10 ≤ 0.1 は K ≤ 1
        ("@prob(@cases(1,K/10<=0.1;0))", 0.0282475249 + 3.0 * 0.040353607),
        ("@prob(@cases(1,D=3;0))", 1.0 / 6.0),
        ("@prob(@cases(1,2<D<=5;0))", 0.5),
        ("@prob(@cases(1,T>1;0))", (-2f64).exp()),
        ("@prob(@cases(1,W<1;0))", 0.25),
        ("@prob(@cases(1,L<=1;0))", 3.0 * (-2f64).exp()),
        ("@prob(@cases(1,G<=4;0))", 1.0 - 5.0 * (-2f64).exp()),
        // Beta(2, 3) の累積 6x² − 8x³ + 3x⁴ の 1/2
        ("@prob(@cases(1,B<0.5;0))", 1.5 - 1.0 + 3.0 / 16.0),
        // 独立な 2 つの「かつ」は積。条件つきは比
        ("@prob(@cases(1,(W<1)∧(D>=3);0))", 1.0 / 6.0),
        ("@prob(@cases(1,W<1;0),@cases(1,W<2;0))", 0.5),
        ("@prob(@cases(1,T>3;0),@cases(1,T>1;0))", (-4f64).exp()),
        ("@mean(2X+3D-1)", 9.5),
        ("@var(2X+3D-1)", 4.0 + 9.0 * 35.0 / 12.0),
        ("@mean(G)", 6.0),
        ("sqrt(@var(T))", 0.5),
    ];
    for (line, want) in cases {
        let mut all = rows.to_vec();
        all.push(line);
        let sheet = Sheet::new(&all);
        let s = sheet.scene(rows.len());
        assert!(s.kind.contains("正確"), "{line}: {}", s.kind);
        let v = number_after(&s.kind, "値 ");
        assert!((v - want).abs() < 6e-6 * want.abs().max(0.1), "{line}: {v} と {want}");
        // 標本からの値も、書いた幅の 2.5 倍（標準誤差の 5 倍）に入る
        let from = s.notes.iter().find(|n| n.contains("個からは")).unwrap();
        assert!((number_after(from, "個からは ") - want).abs() <= 2.5 * number_after(from, "±") + 1e-9, "{line}: {from}");
        // 曲線の行 y = … の中では、桁を落とさない値
        let line = format!("y={line}");
        *all.last_mut().unwrap() = &line;
        let v = Sheet::new(&all).graph(rows.len(), &[0.0])[0];
        assert!((v - want).abs() < 1e-7, "{line}: {v} と {want}");
    }
}

#[test]
fn relations_and_other_meanings_stay() {
    // 関係 ∼ の定義と、乱数の宣言を同じ図に
    let sheet = Sheet::new(&["x∼y⇔x-y∈ℤ", "X∼N(0,1)", "x∼y", "y=X"]);
    assert!(sheet.kind(1).contains("N(0, 1)"), "{}", sheet.kind(1));
    let alone = Sheet::new(&["x∼y⇔x-y∈ℤ", "x∼y"]);
    assert_eq!((sheet.kind(0), sheet.kind(2)), (alone.kind(0), alone.kind(1)));
    assert!(sheet.graph(3, &[0.0])[0].is_finite());
    // 漸近の行は、乱数があってもなくても前と同じ
    let asymp = "@asymp(x,∞,(f(x)),(x^(2)))";
    assert_eq!(Sheet::new(&["f(x)=x^2+x", asymp]).kind(1), Sheet::new(&["f(x)=x^2+x", asymp, "X∼N(0,1)"]).kind(1));
    // N・U という名前のスライダー・関数があっても、∼ の右は分布
    let s = Sheet::new(&["X∼N(0,1)", "N(x,y)=x+y", "y=N(1,2)"]);
    assert!(s.kind(0).contains("N(0, 1)") && s.graph(2, &[0.0]) == [3.0]);
    assert!(Sheet::new(&["X∼N(0,1)"]).param("N", 5.0).kind(0).contains("N(0, 1)"));
    // E[X] は平均。使ったスライダーに E を数えない。E が利用者の名前なら、今までどおりリストの積
    for line in ["y=E[X]", "y= @mean(X)"] {
        let s = Sheet::new(&["X∼U(0,4)", line]);
        assert_eq!(s.graph(1, &[0.0]), [2.0], "{line}");
        let l = s.read(1).unwrap();
        assert_eq!((l.used, l.used_params), (vec!["X".to_string()], vec![]), "{line}");
    }
    let s = Sheet::new(&["X∼U(0,4)", "E[X]"]).scene(1);
    assert!(s.kind.starts_with("値 2（正確"), "{}", s.kind);
    let with = Sheet::new(&["X∼U(0,4)", "y=E[X]"]).param("E", 3.0).kind(1);
    assert!(!with.contains("正確な値"), "{with}");
}

// ---------------------------------------------------------------------------
// 絵の中身
// ---------------------------------------------------------------------------

#[test]
fn a_histogram_grows_with_the_sample() {
    // 一様な数 30 個の平均: 0.5 を中心に、標準偏差 1/√360 = 0.0527
    let s = Sheet::new(&["X_(k)∼U(0,1)", "M=((1)/(30)) @sum(k,1,30) X_(k)"]).set("n", 4000).scene(1);
    assert!((area(&s.fills[0].points) - 1.0).abs() < 1e-9);
    let note = s.notes.iter().find(|n| n.contains("平均")).unwrap();
    assert!((number_after(note, "平均 ") - 0.5).abs() < 0.004 && (number_after(note, "分散 ") - 1.0 / 360.0).abs() < 3e-4, "{note}");
    // ▶: 標本の数が増える。どのコマも面積 1、最後のコマが初めの絵
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times[0], *f.times.last().unwrap(), f.at), (20.0, 4000.0, f.times.len() - 1));
    let t = f.tracks.iter().find(|t| matches!(t.target, Target::Fills(0)) && t.part == Part::All).unwrap();
    let per = s.fills[0].points.len();
    t.data.chunks_exact(per).for_each(|c| assert!((area(c) - 1.0).abs() < 1e-9));
    assert_eq!(&t.data[t.data.len() - per..], &s.fills[0].points[..]);
    // 小さなグラフ: 標本の平均の移り変わり
    assert_eq!(s.graphs[0].xs.last(), Some(&4000.0));
    // 束の幅は ⚙ で変えられる
    let s = Sheet::new(&["X∼U(0,1)"]).set("width", 0.25).set("n", 1000).scene(0);
    assert_eq!(s.fills[0].points.len(), 4 * 18);
}

#[test]
fn a_declaration_shows_the_exact_density() {
    let s = Sheet::new(&["X∼N(1,4)"]).scene(0);
    assert_eq!(s.feature, "random");
    assert!(s.kind.contains("N(1, 4)") && s.notes.iter().any(|n| n.contains("平均 1、分散 4（標準偏差 2）")), "{:?}", s.notes);
    // 密度の高さ 1/(2√(2π)) = 0.19947
    let line = curve(&s, "密度");
    assert!((height(&line, 1.0) - 0.199471).abs() < 1e-4);
    assert_eq!(s.actions[0].label, "引き直す");
    assert_eq!(s.actions[0].what, Act::Set("seed".into(), "2".into()));
    // 「引き直す」で形が変わり、同じ種なら同じ絵
    let at = |seed: u32| Sheet::new(&["X∼N(1,4)"]).set("seed", seed).scene(0).fills[0].points.clone();
    assert!(at(1) == s.fills[0].points && at(2) != at(1) && at(2) == at(2));
    // 行の種は、その名前を使う行と同じ標本になる
    let own = Sheet::new(&["X∼N(1,4)", "X"]).set("seed", 3).set("n", 50).scene(0).fills[0].points.clone();
    assert_eq!(own, Sheet::new(&["X∼N(1,4)", "X"]).set("@X seed", 3).set("n", 50).scene(1).fills[0].points);
}

#[test]
fn a_density_of_ones_own() {
    let rows = ["f(x)=x^(2)e^(-x) @indicator( @cases(1, 0<=x; 0) )", "X∼f", "Y= ln X", "@mean(X)", "@prob(@cases(1,X<=2;0))"];
    let sheet = Sheet::new(&rows);
    let s = sheet.scene(1);
    assert!(s.notes.iter().any(|n| n.contains("積分の値は 2（")), "{:?}", s.notes);
    // 山は x = 2、高さ 2e⁻² = 0.270671
    let top = curve(&s, "密度").into_iter().fold([0.0; 3], |a, b| if b[1] > a[1] { b } else { a });
    assert!((top[0] - 2.0).abs() < 0.1 && (top[1] - 2.0 * (-2f64).exp()).abs() < 1e-3, "{top:?}");
    // E[ln X] = ψ(3) = 3/2 − γ = 0.922784（標本から）
    let s = sheet.clone().set("n", 20_000).scene(2);
    assert!((number_after(s.notes.iter().find(|n| n.contains("平均")).unwrap(), "平均 ") - 0.922784).abs() < 0.02, "{:?}", s.notes);
    assert!((number_after(&sheet.scene(3).kind, "値 ") - 3.0).abs() < 1e-5);
    // P(X ≤ 2) = 1 − 5e⁻²
    assert!((number_after(&sheet.scene(4).kind, "値 ") - (1.0 - 5.0 * (-2f64).exp())).abs() < 1e-5);
    // 使った定義: X の行は f が変わると計算し直される
    assert!(sheet.read(1).unwrap().used.contains(&"f".to_string()));
    let l = Sheet::new(&["f(x)=e^(-a x^2)", "X∼f"]).param("a", 2.0).read(1).unwrap();
    assert_eq!(l.used_params, ["a"]);
}

#[test]
fn values_that_repeat_are_sticks_and_steps() {
    // サイコロ 2 つの和: 2〜12 の 11 本。7 は 1/6
    let sheet = Sheet::new(&["D_(k)∼(1,2,3,4,5,6)", "S=D_1+D_2"]).set("n", 20_000);
    let s = sheet.scene(1);
    assert!(s.fills.is_empty());
    let tops = points(&s.points[0]);
    assert_eq!(tops.iter().map(|p| p[0]).collect::<Vec<_>>(), (2..=12).map(f64::from).collect::<Vec<_>>());
    for p in &tops {
        let want = (6.0 - (p[0] - 7.0).abs()) / 36.0;
        assert!((p[1] - want).abs() < 4.0 * (want / 20_000.0f64).sqrt(), "{p:?}");
    }
    // 累積の跳びの端: 7 で、含まない ○ が 15/36、含む ● が 21/36
    let s = sheet.set("show", "below").scene(1);
    let at = |role: Role| points(s.points.iter().find(|l| l.role == role).unwrap()).into_iter().find(|p| p[0] == 7.0).unwrap()[1];
    assert!((at(Role::Open) - 15.0 / 36.0).abs() < 0.015 && (at(Role::Closed) - 21.0 / 36.0).abs() < 0.015);
    // 混ざった分布 max(X, 0): 0 に重さ 1/2 の棒、残りはヒストグラム（面積 1/2）
    let s = Sheet::new(&["X∼N(0,1)", "Y= max (X,0)"]).set("n", 10_000).scene(1);
    let stick = points(&s.points[0]);
    assert!(stick.len() == 1 && stick[0][0] == 0.0 && (stick[0][1] - 0.5).abs() < 0.02, "{stick:?}");
    assert!((area(&s.fills[0].points) + stick[0][1] - 1.0).abs() < 1e-9);
    // 続いた量は、同じ値が偶然に重ならない（等間隔の標本で、左右対称の式も）
    for rows in [["U∼U(0,1)", "Y=(U-0.5)^2"], ["U∼U(0,24)", "Y=3+2 sin ((pi U)/(12))+ cos ((pi U)/(3))"]] {
        let s = Sheet::new(&rows).scene(1);
        assert!(s.points.is_empty() && !s.fills.is_empty(), "{}: {:?}", rows[1], s.notes);
    }
    // 一様な数 2 つの和は三角形の分布（格子の標本だと、同じ値が並んで棒になる）
    let s = Sheet::new(&["U,V∼U(0,1)", "U+V"]).set("show", "below").scene(1);
    assert!(s.points.is_empty());
    assert!((height(&curve(&s, "標本"), 0.5) - 0.125).abs() < 5e-3);
}

#[test]
fn the_ratio_that_goes_to_pi() {
    // U, V は別々の行。4P(U² + V² ≤ 1) は、2 重積分から π（文書 36 の RG9）。標本からの値は注に出て、π ± の幅の中
    let sheet = Sheet::new(&["U∼U(0,1)", "V∼U(0,1)", "4 @prob(@cases(1,U^(2)+V^(2)<=1;0))"]);
    let mut hits = 0;
    for seed in 1..=20 {
        let s = sheet.clone().set("@U seed", seed).scene(2);
        assert!(s.kind.contains("値 3.14159（密度の積分から）"), "{}", s.kind);
        let note = s.notes.iter().find(|n| n.contains("標本")).unwrap();
        let (v, w) = (number_after(note, "個からは "), number_after(note, "±"));
        // 幅は 2·4·√(p(1 − p)/n) = 0.0328
        assert!((w - 0.033).abs() < 0.002, "{note}");
        assert!((v - std::f64::consts::PI).abs() < 2.5 * w, "{note}");
        hits += ((v - std::f64::consts::PI).abs() < w) as u32;
    }
    // およそ 95 % が幅の中（幅の書き間違いを見つける）
    assert!((15..=20).contains(&hits), "{hits}");
    // 小さなグラフの終わりは、標本からの値
    let s = sheet.scene(2);
    assert!((s.graphs[0].series[0].ys.last().unwrap() - number_after(&s.notes[0], "個からは ")).abs() < 1e-2);
    // 同じ標本を使う見積もりどうし: P(A) + P(A でない) の幅は 0
    let s = Sheet::new(&["X,Y∼N(0,1)", "@prob(@cases(1,X Y>0;0))+ @prob(@cases(1,X Y<=0;0))"]).scene(1);
    assert!(number_after(&s.kind, "値 ") == 1.0 && s.notes[0].contains("（±0）"), "{} {:?}", s.kind, s.notes);
}

#[test]
fn probabilities_with_a_coordinate_are_curves() {
    let sheet = Sheet::new(&[
        "X,Z∼N(0,1)", "Y=X^(2)", "y= @prob(@cases(1,X<=x;0))", "y= @prob(@cases(1,Y>x;0))", "y= @mean( cos (x X))", "y=E[(X-x)^2]", "y= @prob(@cases(1,x X+Z>1;0))",
        "F(x)= @prob(@cases(1,X<=x;0))", "y=F(1)-F(-1)",
    ]);
    // もとの分布そのものは正確な曲線
    assert!((sheet.graph(2, &[1.0, 0.0])[0] - 0.8413447460685429).abs() < 1e-9 && sheet.kind(2).contains("正確な値"));
    // P(X² > 1) = 2(1 − Φ(1))。値が 1 より大きくなる X の範囲から（前は標本 10,000 個の見積もりだった）
    let v = sheet.graph(3, &[1.0, -1.0]);
    assert!((v[0] - 0.31731050786291415).abs() < 1e-9 && v[1] == 1.0 && sheet.kind(3).contains("正確な値"), "{v:?} {}", sheet.kind(3));
    // 特性関数 E[cos(xX)] = e^(−x²/2)
    let v = sheet.clone().set("n", 20_000).graph(4, &[0.0, 1.0, 2.0]);
    assert!(v[0] == 1.0 && (v[1] - (-0.5f64).exp()).abs() < 0.02 && (v[2] - (-2f64).exp()).abs() < 0.03, "{v:?}");
    // E[(X − x)²] = 1 + x²
    let v = sheet.clone().set("n", 20_000).graph(5, &[0.0, 3.0]);
    assert!((v[0] - 1.0).abs() < 0.05 && (v[1] - 10.0).abs() < 0.2, "{v:?}");
    // 傾き x の直線の確率: x = 0 なら 1 − Φ(1)、大きい x では 1/2 へ
    let v = sheet.clone().set("n", 20_000).graph(6, &[0.0, 100.0]);
    assert!((v[0] - 0.158655).abs() < 0.013 && (v[1] - 0.5).abs() < 0.02, "{v:?}");
    assert!((sheet.graph(8, &[0.0])[0] - 0.6826894921370859).abs() < 1e-9);
    assert!(!sheet.mesh(4).positions().is_empty());
}

#[test]
fn curves_and_sequences_use_one_sample() {
    let rows = ["X_(k)∼N(0,1)", "y= @sum(k,1,n) ((X_(k))/(k)) sin (k x)", "S_(n)= @sum(k,1,n) X_(k)", "R_(n+1)=0.9 R_(n)+X_(n)"];
    // 漸化式の初めの項 R_0 = 0 は、画面ではスライダーになる
    let sheet = Sheet::new(&rows).param("n", 20.0).param("R0", 0.0);
    let l = sheet.read(1).unwrap();
    let over = l.over.unwrap();
    assert!(over.feature == "random" && over.notes[0].contains("1 本目"), "{:?}", over.notes);
    // 項を増やすと、増えた分だけが足される（前の番号の値は変わらない）
    let (a, b) = (sheet.graph(1, &[0.7])[0], sheet.clone().param("n", 21.0).graph(1, &[0.7])[0]);
    let x21 = Sheet::new(&["X_(k)∼N(0,1)", "y=X_21"]).graph(1, &[0.0])[0];
    assert!((b - a - x21 / 21.0 * (21.0f64 * 0.7).sin()).abs() < 1e-12);
    // 何本目か・重ねる本数
    let second = sheet.clone().set("sample", 2).graph(1, &[0.7])[0];
    assert_ne!(second, a);
    let over = sheet.clone().set("copies", 3).over(1);
    let lines: Vec<Vec<[f64; 3]>> = points(&over.lines[0]).split(|p| p[0].is_nan()).filter(|c| !c.is_empty()).map(<[_]>::to_vec).collect();
    assert_eq!(lines.len(), 2);
    assert!((height(&lines[0], 0.7) - second).abs() < 1e-3);
    // 数列・漸化式も、番号で引いた同じ値
    let x = |k: u32| Sheet::new(&["X_(k)∼N(0,1)", &format!("y=X_{k}")]).graph(1, &[0.0])[0];
    let rows = [rows[0], rows[2], rows[3]];
    assert!((term(&terms(&rows, 1, 10), 3.0) - x(1) - x(2) - x(3)).abs() < 1e-6);
    let r = terms(&rows, 2, 10);
    assert!((term(&r, 2.0) - 0.9 * x(0) - x(1)).abs() < 1e-6, "{r:?}");
    let over = sheet.clone().set("copies", 4).over(2);
    assert!(points(&over.points[0]).len() >= 3 * 10, "{}", points(&over.points[0]).len());
    // 段のある曲線の重ねは、跳びの所で切れる
    let over = Sheet::new(&["X_(k)∼N(0,1)", "y=X_(round (x))"]).set("copies", 2).over(1);
    assert!(points(&over.lines[0]).windows(2).all(|w| w[0][0].is_nan() || w[1][0].is_nan() || (w[0][1] - w[1][1]).abs() < 0.41));
}

#[test]
fn definitions_that_use_random_names() {
    // 関数・数列・組・作った量を通しても、同じ標本
    let rows = ["X_(k)∼U(0,1)", "a_(n)=X_(n)^(2)", "g(x)=x+X_1", "Y=a_1+1", "P=(X_1,X_2)", "(Y,a_1)", "(g(0),X_1)", "Q=P+(1,0)", "(Y-g(0)^2,X_2)"];
    let sheet = Sheet::new(&rows);
    let (y, a) = pairs(&sheet.scene(5));
    assert!(y.iter().zip(&a).all(|(y, a)| (y - a - 1.0).abs() < 1e-14) && correlation(&y, &a) > 0.999);
    let (g, x) = pairs(&sheet.scene(6));
    assert_eq!(g, x);
    let ((p, q), (r, s)) = (pairs(&sheet.scene(4)), pairs(&sheet.scene(7)));
    assert!(p.iter().zip(&r).all(|(p, r)| (r - p - 1.0).abs() < 1e-14) && q == s);
    assert!(pairs(&sheet.scene(8)).0.iter().all(|v| (v - 1.0).abs() < 1e-14));
    assert_eq!(sheet.read(3).unwrap().def.as_deref(), Some("Y"));
    // 使った行を数える（引き直すと計算し直される）
    assert!(sheet.read(5).unwrap().used.contains(&"X".to_string()));
}

#[test]
fn parameters_can_be_expressions() {
    // 番号で変わる母数・乱数の母数（段のある模型）・スライダー
    let rows = ["X_(k)∼N(k,0.01)", "M∼N(5,1)", "Z∼N(M,1)", "(M,Z)", "W∼U(0,a)", "@mean(W)", "Y_(i)∼N(i,0.0001)", "T= @sum(i,1,4) Y_(i)", "(X_3,X_7)"];
    let sheet = Sheet::new(&rows).param("a", 3.0).set("n", 10_000);
    let (x, y) = pairs(&sheet.scene(8));
    assert!((mean(&x) - 3.0).abs() < 0.005 && (mean(&y) - 7.0).abs() < 0.005);
    // Z = M + 雑音: 相関 1/√2、平均 5
    let (m, z) = pairs(&sheet.scene(3));
    assert!((correlation(&m, &z) - 0.5f64.sqrt()).abs() < 0.03 && (mean(&z) - 5.0).abs() < 0.06);
    assert!(sheet.scene(5).kind.contains("値 1.5（正確"));
    assert_eq!(sheet.read(4).unwrap().used_params, ["a"]);
    // 番号の文字が i でも（式の中では虚数単位の文字）
    let s = sheet.scene(7);
    assert!((number_after(s.notes.iter().find(|n| n.contains("平均")).unwrap(), "平均 ") - 10.0).abs() < 0.01, "{:?}", s.notes);
    // 番号 2 つ（行列の成分のような乱数）: (1, 2) と (2, 1) は別
    let (a, b) = pairs(&Sheet::new(&["A_(j,k)∼N(0,1)", "(A_(1,2),A_(2,1))"]).set("n", 10_000).scene(1));
    assert!(correlation(&a, &b).abs() < 0.03);
    // 点の集まりから 1 つ: 成分は同じ番目
    let (a, b) = pairs(&Sheet::new(&["V∼((0,0),(1,2),(3,5))", "V"]).scene(1));
    assert!(a.iter().zip(&b).all(|p| [(0.0, 0.0), (1.0, 2.0), (3.0, 5.0)].contains(&(*p.0, *p.1))) && a.contains(&3.0));
}

#[test]
fn points_in_space() {
    let mut sheet = Sheet::new(&["X_(k)∼N(0,1)", "(X_1,X_2,X_3)"]).solid();
    sheet.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let s = sheet.scene(1);
    let p = points(&s.points[0]);
    assert!(p.len() == 1000 && p.iter().any(|p| p[2].abs() > 1.0) && s.fills.is_empty());
    let f = s.frames.unwrap();
    assert_eq!((f.tracks[0].part, f.tracks[0].data[0], f.tracks[0].data[1], f.tracks[0].data.last()), (Part::Shown, 0.0, 1.0, Some(&1000.0)));
    // 2D の組には縁のヒストグラム
    assert_eq!(Sheet::new(&["X_(k)∼N(0,1)", "(X_1,X_2)"]).scene(1).fills.len(), 2);
    assert_eq!(Sheet::new(&["X_(k)∼N(0,1)", "(X_1,X_2)"]).set("margins", false).scene(1).fills.len(), 0);
}

#[test]
fn long_tails_do_not_fill_the_memory() {
    // 正規の比（コーシー分布）: 値は何万にもなるが、束は標本の数まで
    let s = Sheet::new(&["X,Y∼N(0,1)", "X/Y"]).set("n", 20_000).scene(1);
    assert!(s.fills[0].points.len() <= 18 * 20_000 && (area(&s.fills[0].points) - 1.0).abs() < 1e-9);
    // 平均の無い密度 1/(1 + x²)
    let rows = ["f(x)=1/(1+x^2)", "X∼f", "@mean(X)", "@prob(@cases(1,X<=1;0))"];
    assert!(Sheet::new(&rows).error(2).contains("有限になりません"));
    assert!(Sheet::new(&rows).scene(1).notes.iter().any(|n| n.contains("平均 有限になりません")));
    assert!((number_after(&Sheet::new(&rows).scene(3).kind, "値 ") - 0.75).abs() < 1e-5);
}

// ---------------------------------------------------------------------------
// 誤り
// ---------------------------------------------------------------------------

#[test]
fn mistakes_say_what_to_do() {
    let cases: &[(&[&str], usize, &str)] = &[
        (&["X∼N(0)"], 0, "引数は 2 個"),
        (&["X∼N(0,-1)"], 0, "分散は 0 以上"),
        (&["X∼U(3,1)"], 0, "a < b"),
        (&["X∼ {Bin} (2.5,0.5)"], 0, "整数"),
        (&["X∼ {Foo} (1)"], 0, "∼ の右に書けるのは"),
        (&["X∼N(0,1)+1"], 0, "別の行"),
        (&["X∼x^(2)"], 0, "∼ の右に書けるのは"),
        (&["x∼N(0,1)"], 0, "座標"),
        (&["X∼g"], 0, "1 変数の関数"),
        (&["g(x,y)=x y", "X∼g"], 1, "1 変数の関数"),
        (&["g(x)= sin (x)", "X∼g"], 1, "値が負"),
        (&["g(x)=x^2", "X∼g"], 1, "有限になりません"),
        (&["g(x)=0x", "X∼g"], 1, "どこでも 0"),
        (&["X∼N(0,1)", "X_2+1"], 1, "番号がありません"),
        (&["X_(k)∼N(0,1)", "X+1"], 1, "番号を付けて"),
        (&["X∼N(0,1)", "@prob(@cases(1,x<=1;0))"], 1, "乱数がありません"),
        (&["X∼N(0,1)", "Y= ln (X)", "@mean(Y)"], 2, "値の無い標本"),
        (&["X∼N(0,1)", "Y= ln (-1-X^(2))"], 1, "1 つもありません"),
        (&["X,Y,Z∼N(0,1)", "@prob(@cases(1,X^(2)>0;0),@cases(1,X^(2)+Y^(2)+Z^(2)>1000;0))"], 1, "条件に合う標本がありません"),
        (&["X∼N(0,1)", "Y=Y+X"], 1, "自身を使って"),
        (&["X_(k)∼N(0,1)", "(X_1,X_2,X_3,X_4)"], 1, "3 つまで"),
        (&["X∼(1,(2,3))"], 0, "成分の数"),
        (&["X∼N(mu,1)"], 0, "変数 'mu'"),
        (&["X∼N(0,1)", "Y=q X"], 1, "変数 'q'"),
        (&["X∼N(0,1)", "q @mean(X^(2))"], 1, "変数 'q'"),
        (&["X∼(1,q)"], 0, "変数 'q'"),
        (&["X∼N(0,1),Y∼U(0,1)"], 0, "1 行に 1 つずつ"),
        (&["X∼N(0,1"], 0, "閉じていません"),
        (&["X∼N(0,1)", "@prob(X)"], 1, "条件にしてください"),
        (&["X∼N(0,1)", "X<=1"], 1, "P(X ≤ 1)"),
        (&["X,Y∼N(0,1)", "X^2+Y^2=1"], 1, "P(X ≤ 1)"),
        (&["K∼ {Poisson} (3)", "X_(k)∼N(0,1)", "S= @sum(k,1,K) X_(k)"], 2, "乱数は書けません"),
        // 標本から数えた確率を微分しても 0 にしない
        (&["X∼N(0,1)", "y= @diff(x) @prob(@cases(1,X^2<=x;0))"], 1, "微分できません"),
        (&["X,Y∼N(0,1)", "F(x)= @prob(@cases(1,x X+Y<=1;0))", "y=F'(x)"], 2, "微分できません"),
        (&["X_(k)∼N(0,1)", "y= @diff(x) X_(round (x))"], 1, "微分できません"),
    ];
    for (rows, k, word) in cases {
        let e = Sheet::new(rows).error(*k);
        assert!(e.contains(word), "{:?}: {e}", rows[*k]);
        assert!(!e.contains('#') && !e.contains("内部"), "{:?}: {e}", rows[*k]);
    }
    // 同じ名前のスライダーがあれば、知らせる
    assert!(Sheet::new(&["X∼N(0,1)"]).param("X", 1.0).error(0).contains("スライダー"));
}

#[test]
fn derivatives_of_smooth_curves_and_of_exact_ones() {
    // Φ′(1) = 0.241971。E[cos(xX)] の微分は −x e^(−x²/2)（同じ標本のまま滑らか）
    let s = Sheet::new(&["X∼N(0,1)", "y= @diff(x) @prob(@cases(1,X<=x;0))", "y= @diff(x) @mean( cos (x X))", "y= @diff(x) (X x^2)", "y=X"]);
    assert!((s.graph(1, &[1.0])[0] - 0.2419707245).abs() < 1e-6);
    assert!((s.graph(2, &[1.0])[0] + (-0.5f64).exp()).abs() < 0.05);
    assert!((s.graph(3, &[1.0])[0] - 2.0 * s.graph(4, &[0.0])[0]).abs() < 1e-12);
}

#[test]
fn quantities_without_a_mean_are_warned_about() {
    let rows = ["X∼N(0,1)", "1/X", "@mean(1/X)", "X^2", "@mean(X^2)"];
    let warns = |k: usize| Sheet::new(&rows).scene(k).notes.iter().any(|n| n.contains("極端に離れた"));
    assert_eq!([warns(1), warns(2), warns(3), warns(4)], [true, true, false, false]);
}

#[test]
fn one_million_samples_are_cut_by_time() {
    // N に上限は無い。画面と同じ入口では時間で区切り、同じ頼みをくり返すと終わりまで進む
    let sheet = Sheet::new(&["X_(k)∼U(0,1)", "M=((1)/(30)) @sum(k,1,30) X_(k)"]).set("n", 1_000_000);
    let mut parts = Vec::new();
    for _ in 0..400 {
        let r = {
            graph_core::definitions("X_(k)∼U(0,1)\nM=((1)/(30)) @sum(k,1,30) X_(k)");
            graph_core::view_settings("n=1000000");
            graph_core::plot(
                "M=((1)/(30)) @sum(k,1,30) X_(k)", &sheet.view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
                false, true, 1, true, 0,
            )
            .unwrap_or_else(|_| panic!("描けない"))
        };
        parts.push((r.unfinished(), r.kind()));
        if parts.last().unwrap().0.is_empty() {
            break;
        }
    }
    let (left, kind) = parts.last().unwrap();
    assert!(left.is_empty() && kind.contains(&graph_core::timing::count_text(1e6)), "{left} {kind}（{} 回）", parts.len());
    // 途中があれば、どこまで計算したかを言う
    assert!(parts[..parts.len() - 1].iter().all(|p| p.0.contains("標本") && p.0.contains("個まで")), "{:?}", parts.first());
}

// ---------------------------------------------------------------------------
// 漸化式の標本経路（FV11）
// ---------------------------------------------------------------------------

const NOISE: &str = "{varepsilon}_(n)∼N(0,1)";
const WALK: &str = "S_(n+1)=S_(n)+ {varepsilon}_(n)";

/// 道すじの行の小さなグラフから、時刻 n の（平均, 標準偏差）
fn spread_at(s: &Scene, n: f64) -> (f64, f64) {
    let g = &s.graphs[0];
    let k = g.xs.iter().position(|x| *x == n).unwrap_or_else(|| panic!("時刻 {n} が無い"));
    (g.series[0].ys[k], g.series[1].ys[k])
}

/// 道すじの行の、道すじ 1 本ずつの点（初めが「何本目か」の道すじ）
fn paths(s: &Scene) -> Vec<Vec<[f64; 3]>> {
    let own = s.lines.iter().find(|l| l.role == Role::Main).expect("本体の道すじ");
    let others = s.lines.iter().filter(|l| l.role == Role::Aux && l.name == "ほかの標本経路");
    let split = |l| points(l).split(|p: &[f64; 3]| p[0].is_nan()).filter(|c| !c.is_empty()).map(<[_]>::to_vec).collect::<Vec<_>>();
    std::iter::once(own).chain(others).flat_map(split).collect()
}

fn walk_sheet(rows: &[&str], end: f64) -> Sheet {
    let mut s = Sheet::new(rows).param("S0", 0.0);
    s.view = [0.0, end, -20.0, 20.0, -20.0, 20.0];
    s
}

#[test]
fn the_variance_of_a_walk_is_the_number_of_steps() {
    // Sₙ = ε₀ + … + εₙ₋₁: 平均 0、分散 n。正規なので、標本の分散の標準誤差は n√(2/N)
    let count = 4000.0f64;
    for seed in 1..=4 {
        let s = walk_sheet(&[NOISE, WALK], 50.0).set("n", count).set("@varepsilon seed", seed).over(1);
        for n in [1.0, 10.0, 25.0, 50.0] {
            let (m, sd) = spread_at(&s, n);
            assert!(m.abs() < 4.0 * (n / count).sqrt(), "種 {seed}・{n}: 平均 {m}");
            assert!((sd * sd - n).abs() < 4.0 * n * (2.0 / count).sqrt(), "種 {seed}・{n}: 分散 {}", sd * sd);
        }
        assert_eq!(spread_at(&s, 0.0), (0.0, 0.0));
    }
}

#[test]
fn a_damped_walk_settles() {
    // Sₙ₊₁ = 0.9Sₙ + εₙ、S₀ = 5: 平均 5·0.9ⁿ、分散 (1 − 0.81ⁿ)/(1 − 0.81) → 5.263158
    let count = 4000.0f64;
    let mut sheet = Sheet::new(&[NOISE, "S_(n+1)=0.9S_(n)+ {varepsilon}_(n)"]).param("S0", 5.0).set("n", count);
    sheet.view = [0.0, 60.0, -10.0, 10.0, -10.0, 10.0];
    let s = sheet.over(1);
    for n in [3.0, 60.0] {
        let (m, sd) = spread_at(&s, n);
        let var = (1.0 - 0.81f64.powf(n)) / 0.19;
        assert!((m - 5.0 * 0.9f64.powf(n)).abs() < 4.0 * (var / count).sqrt(), "{n}: {m}");
        assert!((sd * sd - var).abs() < 4.0 * var * (2.0 / count).sqrt(), "{n}: {}", sd * sd);
    }
    // S₀ のスライダーを使ったと数える（動かすと計算し直される）
    assert!(sheet.read(1).unwrap().used_params.contains(&"S0".to_string()));
}

#[test]
fn more_paths_keep_the_first_ones() {
    let at = |copies: u32| paths(&walk_sheet(&[NOISE, WALK], 30.0).set("copies", copies).over(1));
    let (few, many) = (at(5), at(40));
    assert_eq!((few.len(), many.len()), (5, 40));
    assert_eq!(few[..], many[..5]);
    assert_eq!(paths(&walk_sheet(&[NOISE, WALK], 30.0).over(1)).len(), 20, "既定は 20 本");
    // 標本の数・見る範囲を替えても、同じ道すじ
    assert_eq!(paths(&walk_sheet(&[NOISE, WALK], 30.0).set("n", 3000).over(1)), at(20));
    let long = paths(&walk_sheet(&[NOISE, WALK], 60.0).over(1));
    assert_eq!(long[3][..31], at(20)[3][..]);
    // 「何本目か」は、その番号の道すじから。S_7 の値の行・ε の足し算とも同じ値
    let sheet = walk_sheet(&[NOISE, WALK, "y=S_7", "y= @sum(k,0,6) {varepsilon}_(k)"], 30.0);
    let (a, b) = (sheet.graph(2, &[0.0])[0], sheet.graph(3, &[0.0])[0]);
    assert!((a - b).abs() < 1e-12 && (at(20)[0][7][1] - a).abs() < 1e-12);
    let third = sheet.clone().set("sample", 3);
    assert_eq!(paths(&third.over(1))[0], at(20)[2]);
    assert!((third.graph(2, &[0.0])[0] - at(20)[2][7][1]).abs() < 1e-12);
    // 種を替えると、別の道すじ
    assert_ne!(paths(&sheet.set("@varepsilon seed", 9).over(1))[0], at(20)[0]);
}

#[test]
fn a_walk_that_goes_left_or_right() {
    // εₙ > 0 なら右へ 1、でなければ左へ 1
    let rule = "S_(n+1)= @cases(S_(n)+1, {varepsilon}_(n)>0; S_(n)-1)";
    let sheet = walk_sheet(&[NOISE, rule, "@prob(@cases(1,S_10=0;0))", "S_10", "@var(S_40)"], 40.0).set("n", 20_000);
    for p in paths(&sheet.clone().set("n", 100).over(1)) {
        assert!(p.windows(2).all(|w| (w[1][1] - w[0][1]).abs() == 1.0 && w[1][0] - w[0][0] == 1.0), "{p:?}");
    }
    // P(S₁₀ = 0) = C(10, 5)/2¹⁰ = 252/1024
    let v = number_after(&sheet.scene(2).kind, "値 ");
    assert!((v - 252.0 / 1024.0).abs() < 4.0 * (0.246f64 * 0.754 / 20_000.0).sqrt(), "{v}");
    // S₁₀ の行は分布: 偶数だけの棒
    let tops = points(&sheet.scene(3).points[0]);
    assert!(tops.iter().all(|p| p[0] % 2.0 == 0.0) && tops.len() >= 9, "{tops:?}");
    let v = number_after(&sheet.scene(4).kind, "値 ");
    assert!((v - 40.0).abs() < 4.0 * 40.0 * (2.0f64 / 20_000.0).sqrt(), "{v}");
}

#[test]
fn growth_with_noise_does_not_double_the_work() {
    // 右辺に S が 2 回出る（式を開くと 2²⁰⁰ 倍になる形）。E[S₂₀₀] = 1.001²⁰⁰
    let sheet = Sheet::new(&[NOISE, "S_(n+1)=S_(n)+S_(n)(0.001+a {varepsilon}_(n))", "@mean(S_200)", "y=S_200"]).param("S0", 1.0).param("a", 0.01).set("n", 5000);
    let v = number_after(&sheet.scene(2).kind, "値 ");
    // V[S₂₀₀] = (1.001² + 0.0001)²⁰⁰ − 1.001⁴⁰⁰ = 0.0301
    assert!((v - 1.001f64.powi(200)).abs() < 4.0 * (0.0301f64 / 5000.0).sqrt(), "{v}");
    assert!(sheet.read(2).unwrap().used_params.contains(&"a".to_string()));
    let e = |k: u32| Sheet::new(&[NOISE, &format!("y= {{varepsilon}}_{k}")]).graph(1, &[0.0])[0];
    let want: f64 = (0..200).map(|k| 1.001 + 0.01 * e(k)).product();
    assert!((sheet.graph(3, &[0.0])[0] - want).abs() < 1e-10);
}

#[test]
fn walks_that_use_each_other() {
    let rows = [NOISE, "A_(n+1)=B_(n)+ {varepsilon}_(n)", "B_(n+1)=A_(n)", "y=A_4", "y=B_4", "y= {varepsilon}_3+ {varepsilon}_1", "y= {varepsilon}_2+ {varepsilon}_0", "(A_4,B_5)"];
    let sheet = Sheet::new(&rows).param("A0", 10.0).param("B0", 3.0);
    let y = |k: usize| sheet.graph(k, &[0.0])[0];
    // A₄ = B₃ + ε₃ = A₂ + ε₃ = B₁ + ε₁ + ε₃ = A₀ + ε₁ + ε₃、B₄ = A₃ = B₂ + ε₂ = A₁ + ε₂ = B₀ + ε₀ + ε₂
    assert!((y(3) - 10.0 - y(5)).abs() < 1e-12 && (y(4) - 3.0 - y(6)).abs() < 1e-12);
    let (a, b) = pairs(&sheet.scene(7));
    assert_eq!(a, b);
    assert!(paths(&sheet.over(2)).len() == 20);
    // 同じ段の値を使う式（Bₙ₊₁ = Aₙ₊₁ + 1）も、順に計算する
    let sheet = Sheet::new(&[NOISE, "B_(n+1)=A_(n+1)+1", "A_(n+1)=A_(n)+ {varepsilon}_(n)", "(A_6,B_6)"]).param("A0", 0.0).param("B0", 0.0);
    let (a, b) = pairs(&sheet.scene(3));
    assert!(a.iter().zip(&b).all(|(a, b)| (b - a - 1.0).abs() < 1e-14));
    // 輪になっていれば、計算できないと言う
    let e = Sheet::new(&[NOISE, "A_(n+1)=B_(n+1)+ {varepsilon}_(n)", "B_(n+1)=A_(n+1)+A_(n)", "A_3+1"]).param("A0", 0.0).param("B0", 0.0).error(3);
    assert!(e.contains("循環"), "{e}");
}

#[test]
fn two_steps_back_and_a_number_that_changes_the_noise() {
    // Sₙ₊₁ = Sₙ − Sₙ₋₁/2 + εₙ: S₂ = 1 − 1 + ε₁ = ε₁、S₃ = ε₁ − 0.5 + ε₂
    let sheet = Sheet::new(&[NOISE, "S_(n+1)=S_(n)-0.5S_(n-1)+ {varepsilon}_(n)", "y=S_3", "y= {varepsilon}_2+ {varepsilon}_1"]).param("S0", 2.0).param("S1", 1.0);
    assert!((sheet.graph(2, &[0.0])[0] - sheet.graph(3, &[0.0])[0] + 0.5).abs() < 1e-12);
    // 番号で変わる散らばり Dₙ ∼ N(0, n) の和の分散は 0 + 1 + … + 9 = 45
    let sheet = Sheet::new(&["D_(n)∼N(0,n)", "S_(n+1)=S_(n)+D_(n)", "@var(S_10)"]).param("S0", 0.0).set("n", 20_000);
    let v = number_after(&sheet.scene(2).kind, "値 ");
    assert!((v - 45.0).abs() < 4.0 * 45.0 * (2.0f64 / 20_000.0).sqrt(), "{v}");
    // 右辺が n を式の中で使う: Sₙ₊₁ = Sₙ + n·εₙ の分散は 0² + 1² + … + 4² = 30（n というスライダーがあっても、番号の n）
    let sheet = Sheet::new(&[NOISE, "S_(n+1)=S_(n)+n {varepsilon}_(n)", "@var(S_5)"]).param("S0", 0.0).param("n", 7.0).set("n", 20_000);
    let v = number_after(&sheet.scene(2).kind, "値 ");
    assert!((v - 30.0).abs() < 4.0 * 30.0 * (2.0f64 / 20_000.0).sqrt(), "{v}");
}

#[test]
fn a_walk_in_the_plane() {
    // 点の漸化式: 2 方向に独立な 1 歩。n 歩の後の距離の 2 乗の平均は 2n
    let rows = [NOISE, "D_(n)∼N(0,1)", "P_(n+1)=P_(n)+( {varepsilon}_(n),D_(n))", "P_0=(1,2)", "P_9"];
    let sheet = Sheet::new(&rows).set("n", 4000).set("steps", 50);
    let s = sheet.scene(2);
    let all = paths(&s);
    assert_eq!((all.len(), all[0].len(), all[0][0]), (20, 51, [1.0, 2.0, 0.0]));
    let (x, y) = pairs(&sheet.scene(4));
    assert!((mean(&x) - 1.0).abs() < 0.2 && (mean(&y) - 2.0).abs() < 0.2);
    assert!((x[0] - all[0][9][0]).abs() < 1e-12 && (y[4] - all[4][9][1]).abs() < 1e-12);
    // ▶ の終わりのコマの点の広がり
    let cloud = points(s.points.iter().find(|l| l.name == "この時刻の点").unwrap());
    let r = mean(&cloud.iter().map(|p| (p[0] - 1.0).powi(2) + (p[1] - 2.0).powi(2)).collect::<Vec<_>>());
    assert!((r - 100.0).abs() < 4.0 * 100.0 / (cloud.len() as f64).sqrt(), "{r}");
    // 1 次元の酔歩 2 つの組は、m のスライダーで広がる散布図
    let rows = [NOISE, "D_(n)∼N(0,1)", "X_(n+1)=X_(n)+ {varepsilon}_(n)", "Y_(n+1)=Y_(n)+D_(n)", "(X_(m),Y_(m))"];
    let sheet = Sheet::new(&rows).param("X0", 0.0).param("Y0", 0.0).param("m", 16.0).set("n", 4000);
    let (x, y) = pairs(&sheet.scene(4));
    assert!((mean(&x.iter().map(|x| x * x).collect::<Vec<_>>()) - 16.0).abs() < 1.5 && correlation(&x, &y).abs() < 0.07);
}

#[test]
fn a_random_start() {
    // S₀ ∼ N(0, 4) と S₀ = 2X: 分散 4 + n
    for start in [["S_0∼N(0,4)", "X∼N(0,1)"], ["S_0=2X", "X∼N(0,1)"]] {
        let sheet = Sheet::new(&[NOISE, WALK, start[0], start[1], "@var(S_5)", "(S_0,S_5)"]).set("n", 20_000);
        let v = number_after(&sheet.scene(4).kind, "値 ");
        assert!((v - 9.0).abs() < 4.0 * 9.0 * (2.0f64 / 20_000.0).sqrt(), "{}: {v}", start[0]);
        let (a, b) = pairs(&sheet.scene(5));
        assert!((correlation(&a, &b) - 2.0 / 3.0).abs() < 0.03);
    }
    // 数だけの初めの項の行は、画面と同じくスライダー S0 になる（乱数の条件の行と読まない）。点なら点の行
    let sheet = Sheet::new(&[NOISE, WALK, "S_0=15", "P_(n+1)=P_(n)+( {varepsilon}_(n),1)", "P_0=(0,2)"]);
    let m = sheet.mesh(2);
    assert_eq!((m.param_name().as_str(), m.param_value()), ("S0", vec![15.0, 0.0]));
    assert!(!sheet.kind(4).is_empty() && !sheet.mesh(4).positions().is_empty());
    // 同じ行に書いた初めの項
    let sheet = Sheet::new(&[NOISE, "S_(n+1)=S_(n)+ {varepsilon}_(n),S_0=7", "y=S_0", "y=S_1- {varepsilon}_0"]);
    assert_eq!(sheet.graph(2, &[0.0]), [7.0]);
    assert!((sheet.graph(3, &[0.0])[0] - 7.0).abs() < 1e-12);
    assert!(paths(&sheet.over(1)).iter().all(|p| p[0] == [0.0, 7.0, 0.0]));
}

#[test]
fn the_frames_show_the_distribution_at_each_time() {
    let s = walk_sheet(&[NOISE, WALK], 40.0).set("n", 2000).over(1);
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.name.as_str(), f.times[0], *f.times.last().unwrap(), f.times.len(), f.at), ("n", 0.0, 40.0, 41, 40));
    // 縦のヒストグラム: 時刻 n の線から横へ伸びる三角形。縦の広がりが √n で大きくなる
    let (at, layer) = s.fills.iter().enumerate().find(|(_, l)| l.name == "この時刻の分布").unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Fills(at) && t.part == Part::All).unwrap();
    let tall = |k: usize| {
        let p: Vec<f64> = t.data[k * layer.points.len()..(k + 1) * layer.points.len()].to_vec();
        // 右の端に近い時刻だけは、左へ伸びる（長さは画面の幅の 1/6 まで）
        let long = 40.0 / 6.0;
        let side = if f.times[k] + long <= 40.0 { 0.0..=long + 1e-9 } else { -long - 1e-9..=0.0 };
        assert!(p.chunks_exact(3).all(|p| side.contains(&(p[0] - f.times[k])) && p.iter().all(|v| v.is_finite())), "{k}");
        let ys: Vec<f64> = p.chunks_exact(3).map(|p| p[1]).collect();
        ys.iter().copied().fold(f64::MIN, f64::max) - ys.iter().copied().fold(f64::MAX, f64::min)
    };
    assert!(tall(36) > 1.6 * tall(9) && tall(9) > 1.6 * tall(1), "{} {} {}", tall(1), tall(9), tall(36));
    assert_eq!(&t.data[40 * layer.points.len()..], &layer.points[..]);
    assert!(f.texts[25].contains("n = 25") && f.texts[25].contains("標準偏差"), "{}", f.texts[25]);
    // ⚙ で分布を消しても、▶ はある（位置がずれない）
    let s = walk_sheet(&[NOISE, WALK], 40.0).set("spread", false).over(1);
    assert!(s.fills.is_empty() && s.frames.unwrap().times.len() == 41 && s.graphs.len() == 1);
    // 種類の文は数列の行のまま（音で聞く・値の一覧が今までどおり使える）
    assert!(walk_sheet(&[NOISE, WALK], 40.0).kind(1).contains("数列の点"));
}

#[test]
fn walks_that_cannot_start_say_so() {
    let e = Sheet::new(&[NOISE, WALK]).error(1);
    assert!(e.contains("初項 S_"), "{e}");
    let e = Sheet::new(&[NOISE, WALK, "S_5+1"]).error(2);
    assert!(e.contains("初項 S_"), "{e}");
    let e = walk_sheet(&[NOISE, WALK, "S_(1.5)+1"], 10.0).error(2);
    assert!(e.contains("整数"), "{e}");
    let e = walk_sheet(&[NOISE, WALK, "S_(-2)+1"], 10.0).error(2);
    assert!(e.contains("番") && !e.contains('#'), "{e}");
    let e = walk_sheet(&[NOISE, "S_(n+1)=S_(n)+q {varepsilon}_(n)"], 10.0).error(1);
    assert!(e.contains("変数 'q'"), "{e}");
}

#[test]
fn sequences_without_noise_are_untouched() {
    let rows = ["a_(n+1)=((a_(n))/(2))+1", "z_(n+1)=z_(n)^2+x+i y"];
    let with: Vec<&str> = rows.iter().copied().chain([NOISE, WALK]).collect();
    for k in 0..2 {
        let (a, b) = (Sheet::new(&rows).param("a0", 3.0).param("z0", 0.0), Sheet::new(&with).param("a0", 3.0).param("z0", 0.0));
        assert_eq!(a.kind(k), b.kind(k));
        assert!(b.read(k).unwrap().over.is_none());
        let bits = |s: &Sheet| s.mesh(k).positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&a), bits(&b));
    }
}

#[test]
fn a_long_walk_is_cut_by_time() {
    // 段の数に上限は無い: 30 万歩。時間で区切り、続きの頼みで終わりまで進む
    let mut parts = Vec::new();
    for _ in 0..400 {
        graph_core::definitions(&[NOISE, WALK].join("\n"));
        graph_core::view_settings("n=64\nsteps=300000");
        let r = graph_core::plot(
            WALK, &[0.0, 40.0, -10.0, 10.0, -10.0, 10.0], 60, 40, "", &[], "S0", &[0.0, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
            false, true, 1, true, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"));
        parts.push((r.unfinished(), r.scene_head()));
        if parts.last().unwrap().0.is_empty() {
            break;
        }
    }
    let (left, head) = parts.last().unwrap();
    assert!(left.is_empty() && head.contains("300,000"), "{left}（{} 回）", parts.len());
    assert!(parts[..parts.len() - 1].iter().all(|p| p.0.contains("n = ")), "{:?}", parts[0].0);
}

/// 平均の無い分布（コーシー分布の標本平均。いつも標準コーシー分布）の道すじ: 帯は標本の 16 % 〜 84 %（±tan(0.34π) = ±1.8190）で、
/// 縦のヒストグラムも極端に離れた値につぶされない。裾の軽い道すじは今までどおり 平均 ± 標準偏差
#[test]
fn heavy_tails_use_the_middle_of_the_sample() {
    let rows = ["{U}_(n)∼U(0,1)", "S_(n+1)=S_(n)+(tan(pi*({U}_(n)-1/2))-S_(n))/(n+1)"];
    let s = walk_sheet(&rows, 40.0).set("n", 4000.0).over(1);
    let band = s.lines.iter().find(|l| l.name == "標本の 16 % と 84 %").expect("帯");
    let q = (0.34 * std::f64::consts::PI).tan();
    let ends: Vec<f64> = points(band).iter().filter(|p| p[0] == 40.0).map(|p| p[1]).collect();
    assert_eq!(ends.len(), 2);
    for (y, want) in ends.iter().zip([q, -q]) {
        // 標準誤差は √(p(1−p)/N)/密度 = 0.00580/0.0739 = 0.0784
        assert!((y - want).abs() < 4.0 * 0.0784, "{y}（正しくは {want}）");
    }
    assert!(s.lines.iter().all(|l| l.name != "平均") && s.notes.iter().any(|n| n.contains("裾が重く")), "{:?}", s.notes);
    // 分布の束: 高さ（縦の範囲）は四分位の幅 2 の 6 倍まで、いちばん長い束の幅は 1 より細い
    let fill = s.fills.iter().find(|f| f.name == "この時刻の分布").unwrap();
    let ys: Vec<f64> = fill.points.iter().skip(1).step_by(3).map(|v| f64::from(*v)).collect();
    assert!(ys.iter().all(|y| y.abs() < 16.0));
    let plain = walk_sheet(&[NOISE, WALK], 40.0).set("n", 4000.0).over(1);
    assert!(plain.lines.iter().any(|l| l.name == "平均 ± 標準偏差"));
}
