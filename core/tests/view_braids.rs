//! 係数を道に沿って動かした方程式の根の入れ替わり（`core/src/views/braids.rs`）。
//!
//! 置換は手計算（$z^n=e^{it}$・因数分解した式・判別式の零点を囲む道）と比べる。同じ形の、言ってはいけない場合（重なる・無限遠・閉じていない）と対にする

#[path = "common/view.rs"]
mod view;
use view::{points, Sheet};

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).solid().kind(0)
}

fn notes(rows: &[&str]) -> Vec<String> {
    Sheet::new(rows).solid().scene(0).notes
}

#[track_caller]
fn has(rows: &[&str], words: &[&str]) {
    let s = Sheet::new(rows).solid();
    let all = format!("{} / {}", s.kind(0), s.scene(0).notes.join(" / "));
    for w in words {
        assert!(all.contains(w), "{rows:?}: 「{w}」が無い: {all}");
    }
}

#[track_caller]
fn lacks(rows: &[&str], words: &[&str]) {
    let s = Sheet::new(rows).solid();
    let all = format!("{} / {}", s.kind(0), s.scene(0).notes.join(" / "));
    for w in words {
        assert!(!all.contains(w), "{rows:?}: 「{w}」がある: {all}");
    }
}

// ---- z^n = e^{it}: k 番の根は向きが 1/n 周進む -------------------------------

#[test]
fn powers_turn_by_one_place_right() {
    has(&["z^(2)=e^(it),0<=t<=2 pi"], &["一周の置換 (1 2)、2 周で元に戻る", "zₖ(t) = exp(i(t + 2π(k−1))/2)"]);
    has(&["z^(3)=e^(it),0<=t<=2 pi"], &["一周の置換 (1 2 3)、3 周で元に戻る", "exp(i(t + 2π(k−1))/3)"]);
    has(&["z^(5)=e^(it),0<=t<=2 pi"], &["(1 2 3 4 5)、5 周"]);
    // 近すぎて確かめられない所は、重なるとも戻るとも言わない
    has(&["z^(2)=1.0000000001+e^(it),0<=t<=2 pi"], &["数値では確かめられない", "置換は言えません"]);
    lacks(&["z^(2)=1.0000000001+e^(it),0<=t<=2 pi"], &["で根が重なる", "恒等置換"]);
    // 2 周で 1 組: 4 本が 2 つおきに
    has(&["z^(4)=e^(2it),0<=t<=2 pi"], &["一周の置換 (1 2 3 4)、4 周で元に戻る。この範囲は 2 周で、合わせて (1 3)(2 4)"]);
}

#[test]
fn turning_backwards_gives_the_inverse() {
    has(&["z^(3)=e^(-it),0<=t<=2 pi"], &["一周の置換 (1 3 2)", "exp(i(−t + 2π(k−1))/3)"]);
    has(&["z^(3)-3z+3e^(it)=0,0<=t<=2 pi"], &["一周の置換 (1 2 3)", "逆向きに回ると (1 3 2)"]);
    has(&["z^(3)-3z+3e^(-it)=0,0<=t<=2 pi"], &["一周の置換 (1 3 2)", "逆向きに回ると (1 2 3)"]);
}

#[test]
fn a_range_of_two_turns_is_told_apart() {
    has(&["z^(2)=e^(it),0<=t<=4 pi"], &["一周の置換 (1 2)、2 周で元に戻る。この範囲は 2 周で、合わせて 恒等置換"]);
    has(&["z^(2)=e^(2 pi it),0<=t<=3"], &["この範囲は 3 周で、合わせて (1 2)"]);
}

#[test]
fn other_letters_and_centres() {
    has(&["w^(3)=e^(i theta),0<= theta <=2 pi"], &["w の 3 次方程式", "(1 2 3)", "wₖ(θ) = exp(i(θ + 2π(k−1))/3)"]);
    has(&["z^(2)-2z+1=4e^(it),0<=t<=2 pi"], &["(1 2)", "zₖ(t) = 1 + 2exp(i(t + 2π(k−1))/2)"]);
    has(&["{zeta}^(2)=e^(is),0<=s<=2 pi"], &["ζ の 2 次方程式", "(1 2)"]);
}

// ---- 速く回る道でも、番号は並べ直しで入れ替わらない -------------------------

#[test]
fn fast_loops_are_not_aliased() {
    // 501 周: 奇数なので入れ替わり、500 周なら戻る
    has(&["z^(2)=e^(1002 pi it),0<=t<=1"], &["この範囲は 501 周で、合わせて (1 2)"]);
    has(&["z^(2)=e^(1000 pi it),0<=t<=1"], &["この範囲は 500 周で、合わせて 恒等置換"]);
}

#[test]
fn close_roots_do_not_swap() {
    // 判別式 1/10000 + e^{it}·0 でなく、4(1 + 1/1000 − cos t …) の形: a = 1.001 なら 0 を囲まず、a = 0.999 なら囲む
    has(&["z^(2)=1.001+e^(it),0<=t<=2 pi"], &["一周の置換は恒等置換（入れ替わらない）"]);
    has(&["z^(2)=0.999+e^(it),0<=t<=2 pi"], &["一周の置換 (1 2)"]);
}

// ---- 因数分解した式・判別式 ---------------------------------------------------

#[test]
fn factored_equations_right() {
    has(&["(z-e^(it))(z-2)(z+2)=0,0<=t<=2 pi"], &["恒等置換", "距離は = 1（"]);
    has(&["(z^(2)-e^(it))(z-3)=0,0<=t<=2 pi"], &["(1 2)"]);
    // z² + e^{it}z + 1 の判別式 e^{2it} − 4 は 0 を囲まない
    has(&["z^(2)+e^(it)z+1=0,0<=t<=2 pi"], &["恒等置換"]);
    // z² + 4e^{it}z + 1 の判別式 16e^{2it} − 4 は 0 を 2 周する
    has(&["z^(2)+4e^(it)z+1=0,0<=t<=2 pi"], &["恒等置換"]);
    // z² + 4e^{it}z + e^{it}: 判別式 4e^{it}(4e^{it} − 1) は 0 を 2 周、z² + z e^{it} + 4e^{it}: e^{it}(e^{it} − 16) は 1 周
    has(&["z^(2)+4e^(it)z+e^(it)=0,0<=t<=2 pi"], &["恒等置換"]);
    has(&["z^(2)+e^(it)z+4e^(it)=0,0<=t<=2 pi"], &["(1 2)"]);
}

#[test]
fn coefficient_on_another_line() {
    // |c| = 3 は判別式の零点 |c| = (256/27)^{1/4} の外: 3 本が 1/3 周、小さい 1 本は戻る
    for c in ["c=3e^(it)", "c(t)=3e^(it)"] {
        has(&["z^(4)+cz+1=0", c, "0<=t<=2 pi"], &["一周の置換 (1 3 4)、3 周で元に戻る"]);
        has(&["z^(4)+cz+1=0", c], &["一周の置換 (1 3 4)", "範囲の行が無いので"]);
    }
    has(&["z^(4)+cz+1=0", "c=e^(it)", "0<=t<=2 pi"], &["恒等置換"]);
    has(&["z^(4)+cz+1=0,c=3e^(it),0<=t<=2 pi"], &["(1 3 4)"]);
    has(&["z^(4)+bz+1=0", "b=3c", "c=e^(it)", "t∈[0,2 pi]"], &["(1 3 4)"]);
    // 別の行で決めた関数の値が 0（一覧の上の行が定義）
    let k = Sheet::new(&["P(z,t)=z^(4)+3e^(it)z+1", "P(z,t)=0", "0<=t<=2 pi"]).solid().kind(1);
    assert!(k.contains("(1 3 4)"), "{k}");
}

#[test]
fn the_declaration_changes_nothing() {
    let plain = kind(&["z^(3)-3z+3e^(it)=0", "0<=t<=2 pi"]);
    for d in ["z∈ℂ", "(z,t)∈ℂ×ℝ", "(z,t)∈ℂ×[-∞,∞]", "@declared(まとまり)z∈ℂ"] {
        assert_eq!(kind(&["z^(3)-3z+3e^(it)=0", "0<=t<=2 pi", d]), plain, "{d}");
    }
    assert_eq!(kind(&["z^(3)-3z+3e^(it)=0", "(z,t)∈ℂ×ℝ", "@within(t)0<=t<=2 pi"]), plain);
}

// ---- 言ってはいけない場合 ------------------------------------------------------

#[test]
fn collisions_are_told_instead_of_a_permutation() {
    let rows = ["z^(3)-3z+2e^(2 pi it)=0,0<=t<=1"];
    has(&rows, &["t = 0 で根が重なる（z = 1）", "t = 1/2 で根が重なる（z = −1）", "t = 1 で根が重なる（z = 1）", "置換は言えません"]);
    lacks(&rows, &["一周の置換", "(1 2)、"]);
    has(&["z^(2)=1+e^(it),0<=t<=2 pi"], &["t = π で根が重なる（z = 0）"]);
    // 3 本が一度に
    has(&["z^(3)=t,-1<=t<=1"], &["t = 0 で根が重なる（z = 0）"]);
    has(&["z^(2)-(1+i)z+ti=0,0<=t<=1"], &["t = 1/2 で根が重なる（z = 1/2 + (1/2)i）"]);
    has(&["z^(2)=t-1/3,0<=t<=1"], &["t = 1/3 で根が重なる"]);
}

#[test]
fn roots_at_infinity_are_told_apart() {
    let rows = ["tz^(2)+z+1=0,-1<=t<=1"];
    has(&rows, &["t = 0 で先頭の係数が 0 になり、根が無限遠へ行く", "t = 1/4 で根が重なる（z = −2）"]);
    has(&["(1+e^(it))z^(2)+3z+1=0,0<=t<=2 pi"], &["t = π で先頭の係数が 0"]);
    lacks(&["(2+e^(it))z^(2)+9z+1=0,0<=t<=2 pi"], &["無限遠", "重なる"]);
}

#[test]
fn broken_coefficients_are_told() {
    has(&["z^(2)=1/(t-1/2),0<=t<=1"], &["t = 1/2 で係数が無限大になる"]);
    has(&["z^(2)=floor(t)+1,0<=t<=3/2"], &["t = 1 で係数が飛ぶ"]);
}

#[test]
fn open_paths_have_no_permutation() {
    has(&["z^(2)=e^(it),0<=t<= pi"], &["係数が元に戻らない道なので、置換はありません"]);
    lacks(&["z^(2)=e^(it),0<=t<= pi"], &["一周の置換"]);
    // 6.28 は 2π でない
    has(&["z^(2)=e^(it),0<=t<=6.28"], &["係数が元に戻らない"]);
}

#[test]
fn repeated_factors_are_refused() {
    assert!(Sheet::new(&["(z^(2)-e^(it))^(2)=0,0<=t<=2 pi"]).error(0).contains("どの t でも重なっている根"));
}

// ---- いちばん近い 2 本 ----------------------------------------------------------

#[test]
fn nearest_pair_right() {
    // z² = 2 + e^{it}: 差は 2√|2 + e^{it}| で、t = π で 2
    has(&["z^(2)=2+e^(it),0<=t<=2 pi"], &["距離は = 2（t = π の 1 番と 2 番）"]);
    has(&["z^(2)=e^(it),0<=t<=2 pi"], &["距離は = 2（いつも同じ）"]);
    has(&["z^(3)=8e^(it),0<=t<=2 pi"], &["距離は ≈ 3.4641（いつも同じ）"]);
}

// ---- 2 つの道 -------------------------------------------------------------------

/// c = 0 から出て、c = 2（z = 1 で重なる）・c = −2（z = −1 で重なる）を 1 つずつ囲む道
const LOOPS: [&str; 3] = ["{gamma}_1(t)=2-2e^(it)", "{gamma}_2(t)=-2+2e^(it)", "0<=t<=2 pi"];

fn looped(c: &str) -> Vec<&str> {
    [&["z^(3)-3z+c=0", c][..], &LOOPS[..]].concat()
}

#[test]
fn two_loops_in_order_right() {
    // c = 0 の根: 1 番 0、2 番 √3、3 番 −√3。γ₁ は 0 と √3、γ₂ は 0 と −√3 を入れ替える
    let all = ["γ₁ だけなら (1 2)", "γ₂ だけなら (1 3)", "順番で違う"];
    has(&looped("c={gamma}_1* {gamma}_2"), &[&["置換 (1 2 3)、3 回", "逆の順 γ₂ → γ₁ だと (1 3 2)"][..], &all[..]].concat());
    has(&looped("c={gamma}_2* {gamma}_1"), &[&["置換 (1 3 2)、3 回", "逆の順 γ₁ → γ₂ だと (1 2 3)"][..], &all[..]].concat());
    has(&looped("c={gamma}_1 {gamma}_2"), &["置換 (1 2 3)"]);
}

#[test]
fn inverse_and_repeated_loops() {
    has(&looped("c={gamma}_1* {gamma}_1^(-1)"), &["恒等置換"]);
    has(&looped("c={gamma}_1^(2)"), &["恒等置換", "γ₁ を 2 回"]);
    has(&looped("c=({gamma}_1 {gamma}_2)^(3)"), &["恒等置換"]);
    // 1 つずつは閉じていない道（行って戻る）
    let rows = ["z^(2)-2+ic=0", "c={gamma}_1* {gamma}_2", "{gamma}_1(t)=4t", "{gamma}_2(t)=4-4t", "0<=t<=1"];
    has(&rows, &["置換は恒等置換", "γ₁ だけでは閉じた道でない"]);
    // 交換子: 1 → 3 → 2 → 1
    has(&looped("c={gamma}_1 {gamma}_2 {gamma}_1^(-1) {gamma}_2^(-1)"), &["置換 (1 3 2)"]);
}

#[test]
fn loops_that_do_not_meet_are_refused() {
    let rows = ["z^(3)-3z+c=0", "c={gamma}_1* {gamma}_2", "{gamma}_1(t)=2-2e^(it)", "{gamma}_2(t)=-2+e^(it)", "0<=t<=2 pi"];
    assert!(Sheet::new(&rows).error(0).contains("続けて回れません"));
}

// ---- 使う行・ほかの行 -----------------------------------------------------------

#[test]
fn helper_rows_are_explained() {
    let s = Sheet::new(&["z^(4)+cz+1=0", "c=3e^(it)", "0<=t<=2 pi"]);
    assert!(s.kind(1).contains("係数 c の動く道") && s.kind(1).contains("閉じた道"), "{}", s.kind(1));
    assert!(s.kind(2).contains("t の範囲"), "{}", s.kind(2));
    let two = looped("c={gamma}_1* {gamma}_2");
    let s = Sheet::new(&two);
    assert!(s.kind(1).contains("γ₁ → γ₂ の順"), "{}", s.kind(1));
    // 使った名前: 係数の行が変わったら計算し直す
    let used = Sheet::new(&["z^(4)+cz+1=0", "c=ae^(it)", "0<=t<=2 pi"]).param("a", 3.0).read(0).unwrap();
    assert!(used.used.contains(&"c".to_string()) && used.used_params.contains(&"a".to_string()), "{:?} {:?}", used.used, used.used_params);
}

#[test]
fn other_rows_keep_their_reading() {
    let braid = |rows: &[&str], k: usize| Sheet::new(rows).solid().read(k).is_ok_and(|l| l.kind.contains("次方程式の根"));
    for row in ["z=x^(2)-y^(2)", "x^(2)+y^(2)=1", "z^(2)=x^(2)+y^(2)", "x^(2)=2", "z^(2)=1", "z=e^(it)", "x^(2)=t,0<=t<=1"] {
        assert!(!braid(&[row], 0), "{row}");
    }
    // 範囲の無い (z,t) ∈ ℂ × ℝ は、見えている所の全部の曲線
    assert!(!braid(&["z^(2)=e^(it)", "(z,t)∈ℂ×ℝ"], 0));
    // 2 つとも複素数なら曲線の全体
    assert!(!braid(&["z^(2)=t", "(z,t)∈ℂ^(2)", "0<=t<=1"], 0));
    // t がスライダーなら、その値の方程式
    assert!(!Sheet::new(&["z^(2)=e^(it)", "z∈ℂ"]).param("t", 1.0).solid().read(0).is_ok_and(|l| l.kind.contains("次方程式の根")));
}

// ---- スライダー・絵 --------------------------------------------------------------

#[test]
fn sliders_move_the_answer_but_not_the_layout() {
    let at = |a: f64| Sheet::new(&["z^(2)=a+e^(it)", "0<=t<=2 pi"]).param("a", a).solid();
    assert!(at(0.5).kind(0).contains("(1 2)"));
    assert!(at(1.0).kind(0).contains("t = π で根が重なる"));
    assert!(at(2.0).kind(0).contains("恒等置換"));
    let rows: Vec<usize> = [0.0, 0.5, 0.999, 1.0, 1.5, 3.0].iter().map(|a| at(*a).scene(0).notes.len()).collect();
    assert!(rows.iter().all(|n| *n == rows[0]), "{rows:?}");
    // 先頭の係数がスライダーで 0 になれば、次数が下がる
    has(&["0z^(3)+z^(2)=e^(it)", "0<=t<=2 pi"], &["z の 2 次方程式", "(1 2)"]);
}

#[test]
fn the_picture_is_the_roots() {
    let s = Sheet::new(&["z^(3)=e^(it),0<=t<=2 pi"]).solid();
    let scene = s.scene(0);
    assert_eq!(scene.lines.len(), 3);
    for (k, l) in scene.lines.iter().enumerate() {
        let p = points(l);
        assert!(p.len() > 200);
        for [x, y, t] in &p {
            let a = (t + std::f64::consts::TAU * k as f64) / 3.0;
            assert!((x - a.cos()).hypot(y - a.sin()) < 1e-9, "{k} 番 t={t}: ({x}, {y})");
        }
        assert_eq!(p[0][2], 0.0);
        assert!((p[p.len() - 1][2] - std::f64::consts::TAU).abs() < 1e-12);
    }
    assert!(scene.frames.is_some());
    // 2D では z の平面
    let flat = Sheet::new(&["z^(3)=e^(it),0<=t<=2 pi"]).scene(0);
    assert!(flat.lines.iter().flat_map(points).all(|p| p[2] == 0.0));
}

#[test]
fn colours_follow_the_factors() {
    // 因数分解した式: 1 本ごとの軌跡が、その因数の根
    let scene = Sheet::new(&["(z-e^(it))(z-3)(z+2-t)=0,0<=t<=1"]).solid().scene(0);
    let mut hit = [false; 3];
    for l in &scene.lines {
        let p = points(l);
        let near = |f: &dyn Fn(f64) -> (f64, f64)| p.iter().all(|q| (q[0] - f(q[2]).0).hypot(q[1] - f(q[2]).1) < 1e-9);
        for (k, f) in [&(|t: f64| (t.cos(), t.sin())) as &dyn Fn(f64) -> (f64, f64), &|_| (3.0, 0.0), &|t| (t - 2.0, 0.0)].iter().enumerate() {
            hit[k] |= near(f);
        }
    }
    assert_eq!(hit, [true; 3]);
}

#[test]
fn high_degrees_are_not_capped() {
    has(&["z^(70)=e^(it),0<=t<=2 pi"], &["z の 70 次方程式", "70 周で元に戻る"]);
    assert_eq!(notes(&["z^(70)=e^(it),0<=t<=2 pi"]).len(), 4);
}

/// 判別式の零点（分岐点）を 1 つだけ囲むか、全部囲むか
#[test]
fn quintic_loops_right() {
    // z⁵ − z = c の分岐点は |c| = 4/5·5^{−1/4} ≈ 0.535 の 4 点。c = 1 + e^{it} は 1 つだけ、c = 1 + 3e^{it} は全部を囲む
    has(&["z^(5)-z-1=e^(it),0<=t<=2 pi"], &["一周の置換 (3 4)、2 周で元に戻る"]);
    has(&["z^(5)-z-1=3e^(it),0<=t<=2 pi"], &["一周の置換 (1 2 3 4 5)", "逆向きに回ると (1 5 4 3 2)"]);
    has(&["z^(5)-z=e^(it)/2,0<=t<=2 pi"], &["恒等置換"]);
}

/// 道の並びの縦は、道 1 つごとに 1。印は重なった所の高さ
#[test]
fn heights_and_marks() {
    let all = looped("c={gamma}_1* {gamma}_2");
    let scene = Sheet::new(&all).solid().scene(0);
    let p = points(&scene.lines[0]);
    assert_eq!((p[0][2], p[p.len() - 1][2]), (0.0, 2.0));
    assert!(p.windows(2).all(|w| w[1][2] >= w[0][2]));
    // z² = t − 1/3: 重なるのは高さ 1/3 の z = 0
    let s = Sheet::new(&["z^(2)=t-1/3,0<=t<=1"]).solid().scene(0);
    let marks: Vec<_> = s.points.iter().filter(|l| l.name == "重なる所").flat_map(points).collect();
    assert!(marks.len() == 1 && marks[0][0].hypot(marks[0][1]) < 1e-9 && (marks[0][2] - 1.0 / 3.0).abs() < 1e-9, "{marks:?}");
}

// ---- 係数の道が回ったもの --------------------------------------------------------

/// z³ − 3z + c は c = ±2 で根が重なる。半径 1 は 0 個、3 は 2 個を囲む。中心 2・半径 1 は c = 2 だけ
#[test]
fn encircled_values_right() {
    let with = |c: &str, words: &[&str]| has(&["z^(3)-3z+c=0", c, "0<=t<=2 pi"], words);
    with("c=3e^(it)", &["c がまとめて回ったのは 2 つ: 根が重なる値 2（1 周）、−2（1 周）", "(1 2 3)"]);
    with("c=e^(it)", &["根が重なる値 2、−2 のどのまわりも、合わせて 0 周", "恒等置換"]);
    with("c=2+e^(it)", &["回ったのは 1 つ: 根が重なる値 2（1 周）。回っていないのは、根が重なる値 −2"]);
    with("c=2+e^(-2it)", &["2（−2 周）", "恒等置換"]);
    with("c=1+2e^(it)", &["回ったのは 1 つ", "回っていないのは、根が重なる値 −2"]);
    // 途中で重なる道では言わない
    has(&["z^(3)-3z+c=0", "c=2e^(it)", "0<=t<=2 pi"], &["何周したかは決まりません"]);
    lacks(&["z^(3)-3z+c=0", "c=2e^(it)", "0<=t<=2 pi"], &["回ったのは"]);
}

/// 係数の文字の名前・方程式を変えた例。先頭の係数の零点は「無限遠」の側
#[test]
fn encircled_values_of_other_equations() {
    has(&["w^(2)=b", "b=4e^(is)", "0<=s<=2 pi"], &["b がまとめて回ったのは 1 つ: 根が重なる値 0（1 周）。ほかに特別な b はありません"]);
    // az² + z + 1: a = 1/4 で重なり、a = 0 で逃げる
    has(&["az^(2)+z+1=0", "a=e^(it)", "0<=t<=2 pi"], &["回ったのは 2 つ: 根が重なる値 1/4（1 周）、根が無限遠へ行く値 0（1 周）"]);
    has(&["az^(2)+z+1=0", "a=e^(it)/8", "0<=t<=2 pi"], &["回ったのは 1 つ: 根が無限遠へ行く値 0（1 周）", "回っていないのは、根が重なる値 1/4"]);
    // z⁴ + cz + 1: 27c⁴ = 256 の 4 つ
    has(&["z^(4)+cz+1=0", "c=3e^(it)", "0<=t<=2 pi"], &["回ったのは 4 つ", "≈1.7548（1 周）"]);
    // スライダーの入った方程式
    let s = Sheet::new(&["z^(2)-kz+c=0", "c=5e^(it)", "0<=t<=2 pi"]).param("k", 4.0).solid().scene(0);
    assert!(s.notes.iter().any(|n| n.contains("根が重なる値 4（1 周）")), "{:?}", s.notes);
}

/// 道の並び: 回った数を足す。交換子は、どちらも 0 周でも入れ替わる
#[test]
fn encircled_values_of_words() {
    has(&looped("c={gamma}_1* {gamma}_2"), &["2（1 周）、−2（1 周）"]);
    has(&looped("c={gamma}_1^(-1) {gamma}_2^(2)"), &["2（−1 周）、−2（2 周）"]);
    let rows = looped("c={gamma}_1 {gamma}_2 {gamma}_1^(-1) {gamma}_2^(-1)");
    has(&rows, &["置換 (1 3 2)", "合わせて 0 周"]);
}

/// c の行の図には、根が重なる値の点
#[test]
fn special_values_on_the_path() {
    let s = Sheet::new(&["z^(3)-3z+c=0", "c=3e^(it)", "0<=t<=2 pi"]).scene(1);
    let marks: Vec<_> = s.points.iter().filter(|l| l.name == "根が重なる値").flat_map(points).collect();
    assert!(marks.len() == 2 && (marks[0][0] - 2.0).abs() < 1e-12 && (marks[1][0] + 2.0).abs() < 1e-12, "{marks:?}");
}
