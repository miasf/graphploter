//! 漸化式の項に付いた ∀n・∃n・lim・有界の集合（文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」）。
//! 答えは手計算（逃げる番号は、z ↦ z² + c を 1 歩ずつ計算して数えた）。ℕ は 1 から

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// $z_{n+1}=z_n^2+c,\ z_0=0$
fn mandelbrot() -> Sets {
    Sets::new().half(2.5).slider("z0", 0.0).def("z_(n+1)=z_(n)^(2)+c")
}

const ALWAYS: &str = "⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))<=2)⦄";

/// 定義どおりのマンデルブロ集合: 境目の上の点・閉じ込められる点・少し後で逃げる点
#[test]
fn mandelbrot_by_definition() {
    let s = mandelbrot();
    s.member(ALWAYS, &["(-2,0)", "(0.25,0)", "(0,1)", "(0,0)", "(-1,0)", "(-0.1,0.6)"], &["(1,0)", "(0.26,0)", "(0.5,0.5)", "(-2.01,0)", "(0,1.1)", "(3,3)"]);
    let kind = s.read(ALWAYS).unwrap();
    assert!(kind.contains("n = 1〜100 まで調べた近似") && kind.contains("塗っていない点は、条件を破る番号が見つかった点"), "{kind}");
}

/// 調べる番号の数で、境目のすぐ外の点の答えが変わる: c = 0.26 は 30 番目、c = 0.251 は 97 番目で初めて破れる
#[test]
fn the_number_of_terms_matters() {
    let at = |n: u32, c: &str| mandelbrot().set(&format!("terms={n}")).inside(ALWAYS, &[c])[0];
    assert_eq!([at(20, "(0.26,0)"), at(60, "(0.26,0)"), at(60, "(0.251,0)"), at(100, "(0.251,0)"), at(500, "(0.251,0)")], [true, false, true, false, false]);
    assert_eq!([at(29, "(0.26,0)"), at(30, "(0.26,0)"), at(96, "(0.251,0)"), at(97, "(0.251,0)")], [true, false, true, false]);
}

/// ∃ は補集合
#[test]
fn escaping_points() {
    let s = mandelbrot();
    s.member("⦃c∣(c∈ℂ)∧(@exists(n∈ℕ) abs(z_(n))>2)⦄", &["(1,0)", "(0.26,0)", "(-2.01,0)", "(4,0)"], &["(-2,0)", "(0.25,0)", "(0,1)", "(0,0)"]);
    s.member("⦃c∣(c∈ℂ)∧¬(@forall(n∈ℕ) abs(z_(n))<=2)⦄", &["(1,0)", "(0.26,0)"], &["(-2,0)", "(0.25,0)"]);
}

/// 有限個の番号: 全部調べたので注は無い。c = 1/2 は 0.5, 0.75, 1.0625, 1.629, 3.153
#[test]
fn finitely_many_terms() {
    let s = mandelbrot();
    let to = |n: u32| format!("⦃c∣(c∈ℂ)∧(@forall(n∈⦃{}⦄) abs(z_(n))<=2)⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    assert_eq!([4, 5, 6].map(|n| s.inside(&to(n), &["(0.5,0)"])[0]), [true, false, false]);
    assert!(!s.read(&to(6)).unwrap().contains("近似"));
    // 飛び飛びの番号: c = −1.1 は −1.1, 0.11, −1.0879, … で、2 番目だけ 1 より小さい
    s.member("⦃c∣(c∈ℂ)∧(@forall(n∈⦃2⦄) abs(z_(n))<=1)⦄", &["(-1.1,0)"], &["(1,0)"]);
    s.member("⦃c∣(c∈ℂ)∧(@forall(n∈⦃1,3⦄) abs(z_(n))>1)⦄", &["(-1.1,0)", "(2,0)"], &["(-0.5,0)", "(-1,0)"]);
}

/// 半径・次数・共役を変えた規則
#[test]
fn other_rules() {
    mandelbrot().member("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))<=1)⦄", &["(-1,0)", "(0,0)", "(0.25,0)"], &["(0.3,0)", "(-1.1,0)", "(0,1)"]);
    // z³ + c: c = 0.3 は 0.339 に近づき、c = i は i, 0 をくり返す。1 は 1, 2, 9
    let cube = Sets::new().half(2.5).slider("z0", 0.0).def("z_(n+1)=z_(n)^(3)+c");
    cube.member(ALWAYS, &["(0.3,0)", "(0,1)"], &["(1,0)", "(0.5,0)"]);
    // 共役（トリコーン）: c = −2 は −2, 2, 2。c = i は i, −1 + i, 3i で外れる
    let bar = Sets::new().half(2.5).slider("z0", 0.0).def("z_(n+1)=conj(z_(n))^(2)+c");
    bar.member(ALWAYS, &["(-2,0)", "(0,0)", "(0.25,0)"], &["(0,1)", "(1,0)"]);
    // 名前を変えて、係数をスライダーに: w ↦ a w² + p、a = 2 は u = 2w で u² + 2p なので、p ∈ [−1, 1/8]
    let named = Sets::new().half(2.5).slider("w0", 0.0).slider("a", 2.0).def("w_(k+1)=a*w_(k)^(2)+p");
    named.member("⦃p∣(p∈ℂ)∧(@forall(k∈ℕ) abs(w_(k))<=1)⦄", &["(-1,0)", "(0.125,0)"], &["(0.2,0)", "(-1.1,0)"]);
    named.slider("a", 1.0).member("⦃p∣(p∈ℂ)∧(@forall(k∈ℕ) abs(w_(k))<=2)⦄", &["(-2,0)", "(0.25,0)"], &["(1,0)"]);
}

/// 実数の平面: a₀ = x、a ↦ a² − y。(2, 2) はずっと 2、(2.1, 2) は 2.41, 3.81
#[test]
fn real_plane() {
    let s = Sets::new().def("a_0=x").def("a_(n+1)=a_(n)^(2)-y");
    s.member("⦃(x,y)∣@forall(n∈ℕ) abs(a_(n))<=3⦄", &["(2,2)", "(0,0)", "(1,0)", "(-1,0)", "(-2,2)"], &["(2.1,2)", "(1.1,0)", "(-1.1,0)", "(0,-1)"]);
    s.member("⦃(x,y)∣@forall(n∈⦃1,2,3,4,5,6,7,8⦄) abs(a_(n))<=3⦄", &["(2,2)", "(1,0)"], &["(2.1,2)", "(0,-1)"]);
}

/// 数直線: a₀ = 1/2、a ↦ x a (1 − a)。0 ≤ a ≤ 1 のままなのは、ちょうど 0 ≤ x ≤ 4
#[test]
fn logistic_on_the_line() {
    let s = Sets::new().set("line=true").slider("a0", 0.5).def("a_(n+1)=x*a_(n)*(1-a_(n))");
    s.member("⦃x∣@forall(n∈ℕ) 0<=a_(n)<=1⦄", &[0.0, 1.0, 3.7, 4.0], &[-0.01, 4.01, 5.0]);
}

/// 連立（エノン写像）と、前の 2 項を使う規則
#[test]
fn coupled_and_two_step_rules() {
    let s = Sets::new().def("u_0=x").def("v_0=y").def("u_(n+1)=1-1.4*u_(n)^(2)+v_(n)").def("v_(n+1)=0.3*u_(n)");
    s.member("⦃(x,y)∣@forall(n∈ℕ) abs(u_(n))<=3⦄", &["(0,0)", "(0.5,0.1)"], &["(3,0)", "(-3,-3)"]);
    let s = Sets::new().def("a_0=x").def("a_1=y").def("a_(n+1)=a_(n)+a_(n-1)");
    s.member("⦃(x,y)∣@forall(n∈⦃1,2,3,4,5⦄) abs(a_(n))<=1⦄", &["(1,-0.6)", "(0,0)"], &["(1,0)", "(0.5,0.5)"]);
    // 2 乗の入った 2 段: b_{n+1} = b_n² − b_{n−1}。(0, 0) は 0 のまま、(0, 2) は 2, 4, 14
    let s = Sets::new().def("b_0=x").def("b_1=y").def("b_(n+1)=b_(n)^(2)-b_(n-1)");
    s.member("⦃(x,y)∣@forall(n∈ℕ) abs(b_(n))<=3⦄", &["(0,0)", "(2,2)"], &["(0,2)", "(3,3)"]);
}

/// 飛んでいく点も、|z_n| ≥ 1/2 は成り立ったまま（桁あふれを「成り立たない」としない）
#[test]
fn overflow_keeps_the_answer() {
    mandelbrot().half(5.0).member("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))>=1/2)⦄", &["(3,0)", "(1,0)", "(0,3)"], &["(0,0)", "(-1,0)", "(0.4,0)"]);
}

/// 番号そのものを使う規則・隣の項の差・「または」の入った条件
#[test]
fn indices_and_neighbours() {
    // a₀ = x、a_{n+1} = a_n²/(n + 1): a₃ = x⁸/12・a₄ = (x⁸)²/576 が 4 になるのは x⁸ = 48、x = 1.6224
    let s = Sets::new().set("line=true").def("a_0=x").def("a_(n+1)=a_(n)^(2)/(n+1)");
    s.member("⦃x∣@forall(n∈ℕ) a_(n)<=4⦄", &[0.0, 1.0, 1.62, -1.62], &[1.63, 2.0, -3.0]);
    // z ↦ z² + c の隣の差: c = 0 は 0、c = −1 は 1 ずつ
    mandelbrot().member("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n+1)-z_(n))<=1/2)⦄", &["(0,0)", "(0.25,0)"], &["(-1,0)", "(1,0)"]);
    mandelbrot().member("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) (abs(z_(n))<=1/2∨abs(z_(n))>=1))⦄", &["(0,0)", "(-1,0)", "(2,0)"], &["(-0.7,0)"]);
}

/// 初めて成り立つ番号は、値の表と同じ。c = 1 は 1, 2, 5
#[test]
fn first_escaping_index() {
    let s = Sets::new().slider("z0", 0.0).def("z_(n+1)=z_(n)^(2)+x+i*y").def("N(x,y)=min ⦃n∣(n∈ℕ)∧(abs(z_(n))>2)⦄");
    for (row, want) in [("N(1,0)", 3.0), ("N(0,3)", 1.0), ("N(0.26,0)", 30.0), ("N(0.251,0)", 97.0), ("N(0.5,0)", 5.0)] {
        assert_eq!(s.mesh(row).values()[5..], [want, 0.0], "{row}");
    }
}

/// スライダーは「使ったスライダー」に入り、動かすと集合が変わる
#[test]
fn sliders_move_the_set() {
    let s = |r: f64| Sets::new().half(2.5).slider("z0", 0.0).slider("R", r).slider("s", 1.0).def("z_(n+1)=s*z_(n)^(2)+c");
    let row = "⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))<=R)⦄";
    assert_eq!([1.0, 2.0].map(|r| s(r).inside(row, &["(-2,0)"])[0]), [false, true]);
    // 負の半径は空
    s(-1.0).member(row, &[], &["(0,0)", "(1,0)"]);
}

/// 有界: 逃げる半径は点ごとに 2 + |c|
#[test]
fn bounded_orbits() {
    let s = mandelbrot();
    for row in [
        "⦃c∣(c∈ℂ)∧(@exists(M∈ℝ) @forall(n∈ℕ) abs(z_(n))<=M)⦄",
        "⦃c∣(c∈ℂ)∧(@exists(K∈(0,∞)) @forall(k∈ℕ) abs(z_(k))<K)⦄",
        "⦃c∣(c∈ℂ)∧(@supof(⦃abs(z_(n))∣n∈ℕ⦄)<∞)⦄",
    ] {
        s.member(row, &["(-2,0)", "(0.25,0)", "(0,1)", "(0,0)"], &["(1,0)", "(0.27,0)", "(-2.05,0)", "(4,0)"]);
        let kind = s.read(row).unwrap();
        assert!(kind.contains("必ず ∞ へ行く") && !kind.contains("証明が無い"), "{kind}");
    }
    // 2 つ組には証明が無い: (3, 0) は −11.6 から飛んでいく
    let s = Sets::new().def("u_0=x").def("v_0=y").def("u_(n+1)=1-1.4*u_(n)^(2)+v_(n)").def("v_(n+1)=0.3*u_(n)");
    let row = "⦃(x,y)∣@exists(M∈ℝ) @forall(n∈ℕ) abs(u_(n))<=M⦄";
    s.member(row, &["(0,0)"], &["(3,0)"]);
    assert!(s.read(row).unwrap().contains("証明が無い"));
    // 等比数列 a_{n+1} = y a_n: |y| ≤ 1 か x = 0（|y| = 1.5 は 100 番目で 10¹⁷）
    let s = Sets::new().def("a_0=x").def("a_(n+1)=y*a_(n)");
    s.member("⦃(x,y)∣@exists(M∈ℝ) @forall(n∈ℕ) abs(a_(n))<=M⦄", &["(2,1)", "(2,-1)", "(1,0.5)", "(0,3)"], &["(1,1.5)", "(-1,-2)"]);
}

/// ∞ へ行く点は、有界な点の補集合
#[test]
fn going_to_infinity() {
    let row = "⦃c∣(c∈ℂ)∧(@lim(n,∞) abs(z_(n))=∞)⦄";
    mandelbrot().member(row, &["(1,0)", "(0.27,0)", "(-2.05,0)", "(3,3)"], &["(0.25,0)", "(-2,0)", "(0,0)", "(0,1)"]);
    // 3 次の係数つき: z ↦ 2z³、z₀ = x + iy。|z| > 1/√2 で飛ぶ
    let s = Sets::new().half(2.0).def("z_0=x+i*y").def("z_(n+1)=2*z_(n)^(3)");
    s.member("⦃(x,y)∣@lim(n,∞) abs(z_(n))=∞⦄", &["(0.75,0)", "(0,-0.8)", "(1,1)"], &["(0.7,0)", "(0.4,0.4)", "(0,0)"]);
}

/// 極限の値: z ↦ z² は開いた円板 |z| < 1。境目の 1 と i は入らない
#[test]
fn converging_orbits() {
    let s = Sets::new().half(2.0).def("z_0=x+i*y").def("z_(n+1)=z_(n)^(2)");
    s.member("⦃(x,y)∣@lim(n,∞) z_(n)=0⦄", &["(0,0)", "(0.99,0)", "(0.6,-0.7)"], &["(1,0)", "(0,1)", "(1.01,0)", "(1,1)"]);
    // a ↦ 2a(1 − a) の動かない点 1/2（傾き 0）に近づくのは 0 < x < 1
    let s = Sets::new().set("line=true").def("a_0=x").def("a_(n+1)=2*a_(n)*(1-a_(n))");
    s.member("⦃x∣@lim(n,∞) a_(n)=1/2⦄", &[0.5, 0.1, 0.9], &[0.0, 1.0, -0.1, 1.2]);
    // 動かない点でない値には近づかない
    assert!(s.shape("⦃x∣@lim(n,∞) a_(n)=1/3⦄").is_empty());
    // マンデルブロの形で lim z_n = 0 は、c = 0 の 1 点だけ
    mandelbrot().member("⦃c∣(c∈ℂ)∧(@lim(n,∞) z_(n)=0)⦄", &["(0,0)"], &["(0.1,0)", "(-0.1,0.1)", "(-1,0)"]);
}

/// 画素ごとに描く式（番号のくり返し）ができ、スライダーを動かしても式の形は変わらない（変わる数は uniform で渡す）
#[test]
fn drawn_per_pixel() {
    let at = |r: f64, b: f64| {
        let m = Sets::new().half(2.5).slider("z0", 0.0).slider("R", r).slider("b", b).def("z_(n+1)=z_(n)^(2)+b*conj(z_(n))+c").mesh("⦃c∣(c∈ℂ)∧(@forall(n∈ℕ) abs(z_(n))<=R)⦄");
        (m.gpu2d_glsl(), m.gpu2d_values())
    };
    let first = at(2.0, 0.3);
    assert!(first.0.contains("for (int n = "), "{}", first.0);
    for (r, b) in [(0.0, 0.0), (1.0, 1.0), (0.5, -0.5), (3.0, 0.25), (2.0, -1.0)] {
        let now = at(r, b);
        assert!(now.0 == first.0, "R = {r}・b = {b} で GLSL が変わる");
        assert_ne!(now.1, first.1);
    }
}

/// 開閉は条件の形から（縁の細かい枝を、折れ線の型で「開でも閉でもない」と言わない）。言えないときは 4
#[test]
fn open_or_closed() {
    let s = mandelbrot();
    for (cond, want) in [
        ("@forall(n∈ℕ) abs(z_(n))<=2", 2.0),
        ("@exists(n∈ℕ) abs(z_(n))>2", 1.0),
        ("¬(@forall(n∈ℕ) abs(z_(n))<=2)", 1.0),
        ("@forall(n∈⦃1,2,3⦄) abs(z_(n))<2", 1.0),
        ("@exists(n∈⦃1,2,3⦄) abs(z_(n))>=2", 2.0),
        ("@forall(n∈ℕ) abs(z_(n))<2", 4.0),
        ("@exists(n∈ℕ) abs(z_(n))>=2", 4.0),
    ] {
        assert_eq!(s.mesh(&format!("⦃c∣(c∈ℂ)∧({cond})⦄")).set_info()[0], want, "{cond}");
    }
}

/// 点の所属は、言い切れる側だけを「真」「偽」と言う: 条件を破る番号が見つかれば決まり、見つからなければ、調べた所までの答え
#[test]
fn verdicts_say_how_far() {
    let s = Sets::new().def("a_0=x").def("a_(n+1)=a_(n)^(2)-y").def("S=⦃(x,y)∣@forall(n∈ℕ) abs(a_(n))<=3⦄").def("T=⦃(x,y)∣@exists(n∈ℕ) abs(a_(n))>3⦄");
    for (row, want) in [
        ("(2,2)∈S", "調べた 100 個の値では成り立つ（"),
        ("(2.1,2)∈S", "成り立たない（偽）"),
        ("(2,2)∉S", "調べた 100 個の値では成り立たない（"),
        ("(2.1,2)∉S", "成り立つ（真）"),
        ("(2,2)∈T", "調べた 100 個の値では成り立たない（"),
        ("(2.1,2)∈T", "成り立つ（真）"),
        // 全部の番号を調べたもの・最初の番号で決まるもの
        ("(2,2)∈⦃(x,y)∣@forall(n∈⦃1,2,3⦄) abs(a_(n))<=3⦄", "成り立つ（真）"),
        // S は調べた集合に含まれるので、S ⊆ D は言える。逆向きは言えない
        ("S⊆⦃(x,y)∣x^2<=16⦄", "成り立つ（真）"),
        ("⦃(2,2)⦄⊆S", "調べた 100 個の値では成り立つ（"),
    ] {
        let k = s.read(row).unwrap();
        assert!(k.starts_with(want), "{row}: {k}");
    }
}

/// 番号の範囲の書き方: n ≥ 3 から先・1〜2・0 から。b₀ = x、b ↦ b²/4
#[test]
fn ranges_of_the_index() {
    let s = Sets::new().set("line=true").def("b_0=x").def("b_(n+1)=b_(n)^(2)/4");
    // b₁ = x²/4・b₂ = x⁴/64・b₃ = x⁸/16384: b₃ ≤ 1 は |x| ≤ 2^{14/8} = 3.36
    s.member("⦃x∣@forall(n∈ℤ∩[3,∞)) b_(n)<=1⦄", &[0.0, 3.3, -3.3], &[3.4, 4.0]);
    s.member("⦃x∣@forall(n∈⦃k∣(k∈ℕ)∧(k>=3)⦄) b_(n)<=1⦄", &[0.0, 3.3], &[3.4, 4.0]);
    s.member("⦃x∣@forall(n∈ℤ∩[1,2]) b_(n)<=1⦄", &[2.0, -2.0], &[2.1, 3.0]);
    // 0 番目（b₀ = x）から
    s.member("⦃x∣@forall(n∈ℤ∩[0,∞)) b_(n)<=1⦄", &[1.0, -2.0], &[1.1, -2.1]);
}

/// 集合の文字と同じ名前のスライダーがあっても、集合の文字のほうが動く
#[test]
fn a_slider_with_the_same_name() {
    let s = mandelbrot().slider("c", 0.3);
    s.member(ALWAYS, &["(-2,0)", "(0.25,0)", "(0,1)"], &["(1,0)", "(0.5,0.5)"]);
    s.member("⦃c∣(c∈ℂ)∧(@lim(n,∞) abs(z_(n))=∞)⦄", &["(1,0)"], &["(-1,0)"]);
}
