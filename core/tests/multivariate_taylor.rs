//! 多変数のテイラー展開（次数と方向に分ける）・2 次で決まらない停留点・別の関数の冪での展開。
//! 短い書き方・定義の式のまま・名前や数を変えた例が同じ答えになることを、真の行と偽の行の対で確かめる
#[path = "common/view.rs"]
mod view;
use graph_core::equation::Plot;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

fn has(lines: &[&str], words: &[&str]) {
    let k = kind(lines);
    for w in words {
        assert!(k.contains(w), "{lines:?} に「{w}」が無い: {k}");
    }
}

/// 2 変数の行 z = … の、点での値
fn height(s: &Sheet, k: usize, p: [f64; 2]) -> f64 {
    match s.read(k).unwrap_or_else(|e| panic!("{e}")).plot {
        Plot::Explicit { axis: 2, prog, .. } => {
            let mut out = [f64::NAN];
            prog.eval_batch_real(&[&[p[0]], &[p[1]]], &mut out);
            out[0]
        }
        p => panic!("z = f(x, y) の形でない: {}", p.kind_label()),
    }
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} と {b}");
}

const POINT: [f64; 2] = [0.4, -0.7];
const WAVE: &str = "f(x,y)=e^(x) cos y";

// ---------------------------------------------------------------- 次数と方向

/// 方向を別々に入れた 3 階の微分: 順を替えても同じ（手計算: f = x³ − 3xy² は f_xxx = 6、f_xyy = −6、ほかは 0）
#[test]
fn directions_in_any_order() {
    let f = "f(x,y)=x^(3)-3xy^(2)";
    judged(true, &[f, "D^(3)f(1,2)[(1,0),(0,1),(1,1)]=-6"]);
    judged(false, &[f, "D^(3)f(1,2)[(1,0),(0,1),(1,1)]=6"]);
    judged(true, &[f, "D^(3)f(1,2)[(1,0),(0,1),(1,1)]=D^(3)f(1,2)[(1,1),(1,0),(0,1)]"]);
    judged(false, &[f, "D^(3)f(1,2)[(1,0),(0,1),(1,1)]=D^(3)f(1,2)[(1,1),(1,1),(0,1)]"]);
    // 6·1 + 3·(−6)·1·4 = −66
    judged(true, &[f, "h=(1,2)", "D^(3)f(1,2)[h,h,h]=-66"]);
    judged(true, &[f, "h=(1,2)", "D^(3)f(1,2)[h,…,h]=-66"]);
    judged(true, &[f, "h=(1,2)", "D^(3)f(1,2) @gauss(h) ^(3)=-66"]);
    judged(false, &[f, "h=(1,2)", "D^(3)f(1,2)[h,…,h]=-22"]);
    // 名前と式を変えて: g = p²q の 3 階は、2(p₁p₂q₃ + …)
    judged(true, &["g(p,q)=p^(2)q", "a=(3,5)", "D^(3)g(a)[(1,1),(1,1),(1,1)]=6"]);
    judged(false, &["g(p,q)=p^(2)q", "a=(3,5)", "D^(3)g(a)[(1,1),(1,1),(1,1)]=2"]);
}

/// k 次の項: 短い書き方・D^k の書き方・多重指数の書き方・混合項に分けた和が、同じ値
#[test]
fn the_same_term_in_every_notation() {
    let [x, y] = POINT;
    let third = x.powi(3) / 6.0 - x * y * y / 2.0;
    for row in [
        "z= @taylor (f,(x,y),(0,0),3,3)",
        "z=((1)/(3!))D^(3)f(0,0)[(x,y),(x,y),(x,y)]",
        "z=((1)/(3!))D^(3)f(0,0)[(x,y),…,(x,y)]",
        "z= @multisum({alpha},3,3) ((D^({alpha})f(0,0))/({alpha}!))(x,y)^({alpha})",
        "z= @multisum({alpha},3,3) ((∂^({alpha})f(0,0))/({alpha}!))x^({alpha}_1)y^({alpha}_2)",
        "z= @taylor (f,(x,y),(0,0),(3,0))+ @taylor (f,(x,y),(0,0),(2,1))+ @taylor (f,(x,y),(0,0),(1,2))+ @taylor (f,(x,y),(0,0),(0,3))",
        "z= @sum(i,0,3) ((∂^(i+(3-i))f)/(∂x^(i)∂y^(3-i)))(0,0)((x^(i)y^(3-i))/(i!(3-i)!))",
    ] {
        near(height(&Sheet::new(&[WAVE, row]), 1, POINT), third);
    }
    // 係数の個数を 2 回掛けた式は、違う値
    let twice = Sheet::new(&[WAVE, "z= @sum(i,0,3) ((3!)/(i!(3-i)!))((∂^(i+(3-i))f)/(∂x^(i)∂y^(3-i)))(0,0)((x^(i)y^(3-i))/(i!(3-i)!))"]);
    assert!((height(&twice, 1, POINT) - third).abs() > 0.05);
}

/// 足した所まで: 定義の Σ のままでも、中心が原点でなくても
#[test]
fn partial_sums() {
    let [x, y] = POINT;
    let to3 = 1.0 + x + (x * x - y * y) / 2.0 + x.powi(3) / 6.0 - x * y * y / 2.0;
    for row in [
        "z= @taylor (f,(x,y),(0,0),3)",
        "z= @sum(k,0,3) ((1)/(k!))D^(k)f(0,0)[(x,y),…,(x,y)]",
        "z= @multisum({alpha},0,3) ((∂^({alpha})f(0,0))/({alpha}!))(x,y)^({alpha})",
        "z= @sum(i,0,3) @sum(j,0,3-i) ((∂^(i+j)f)/(∂x^(i)∂y^(j)))(0,0)((x^(i)y^(j))/(i!j!))",
    ] {
        near(height(&Sheet::new(&[WAVE, row]), 1, POINT), to3);
    }
    // 1/(1−x−y) を (1/4, 1/4) のまわりで: 2 Σ (2(h+k))^m
    let s = 2.0 * ((x - 0.25) + (y - 0.25));
    let want = 2.0 * (1.0 + s + s * s);
    for row in [
        "z= @taylor (g,(x,y),a,2)",
        "z= @sum(m,0,2) ((1)/(m!))D^(m)g(a)[(x-((1)/(4)),y-((1)/(4))),…,(x-((1)/(4)),y-((1)/(4)))]",
        "z= @multisum({beta},0,2) ((D^({beta})g(a))/({beta}!))((x,y)-a)^({beta})",
    ] {
        near(height(&Sheet::new(&["g(p,q)=((1)/(1-p-q))", "a=(((1)/(4)),((1)/(4)))", row]), 2, POINT), want);
    }
    // 次数がスライダー
    let s = Sheet::new(&[WAVE, "z= @sum(k,0,N) ((1)/(k!))D^(k)f(0,0)[(x,y),…,(x,y)]"]).param("N", 1.0);
    near(height(&s, 1, POINT), 1.0 + x);
    // 混合項の個数を外に書いた k 階の値
    judged(true, &[WAVE, "h=(1,2)", "D^(3)f(0,0)[h,h,h]= @multisum({alpha},3,3) ((3!)/({alpha}!))D^({alpha})f(0,0)h^({alpha})"]);
    judged(false, &[WAVE, "h=(1,2)", "D^(3)f(0,0)[h,h,h]= @multisum({alpha},3,3) ((1)/({alpha}!))D^({alpha})f(0,0)h^({alpha})"]);
    // 3 変数: xyz の 3 次の項は、混合項 1 つ
    judged(true, &["f(x,y,z)=xyz", "D^(3)f(1,1,1)[(1,2,3),…,(1,2,3)]=36"]);
    judged(false, &["f(x,y,z)=xyz", "D^(3)f(1,1,1)[(1,2,3),…,(1,2,3)]=6"]);
}

/// 余り f − T_n は、n 次より速く 0 に近づく（テイラーの定理の文）
#[test]
fn the_rest_is_small() {
    judged(true, &[WAVE, "@mlim((x,y),(0,0)) ((f(x,y)- @taylor (f,(x,y),(0,0),2))/(x^(2)+y^(2)))=0"]);
    judged(false, &[WAVE, "@mlim((x,y),(0,0)) ((f(x,y)- @taylor (f,(x,y),(0,0),1))/(x^(2)+y^(2)))=0"]);
}

/// 向きに x・y の入った 2 階の微分（前は黙って 0 になっていた）と、向きごとに別の式
#[test]
fn directions_with_coordinates() {
    let [x, y] = POINT;
    let second = |row: &str| height(&Sheet::new(&["g(p,q)=p^(2)q+3pq", row]), 1, POINT);
    // (1,2) で g_pp = 4, g_pq = 2p+3 = 5, g_qq = 0
    near(second("z=D^(2)g(1,2)[(x,y),(x,y)]"), 4.0 * x * x + 10.0 * x * y);
    near(second("z=D^(2)g(1,2)[(x,y),(1,0)]"), 4.0 * x + 5.0 * y);
    near(second("z=Dg(1,2)[(x-1,y-2)]"), 10.0 * (x - 1.0) + 4.0 * (y - 2.0));
}

/// 向きが決まらないときは、わけを言う
#[test]
fn unclear_directions() {
    assert!(kind(&[WAVE, "z= @sum(k,0,3) ((1)/(k!))D^(k)f(0,0)[(x,y),…,(y,x)]"]).contains("決まりません"));
    assert!(kind(&[WAVE, "z= @multisum({alpha},0,3) D^({alpha})f(0,0)(x,y)^({alpha})"]).contains("1/α!"));
}

// ---------------------------------------------------------------- 停留点

fn crit(f: &str) -> String {
    kind(&[f, "@crit f"])
}

/// 2 次で決まらない停留点を、もっと高い次数で
#[test]
fn degenerate_points() {
    let is = |f: &str, class: &str, words: &[&str]| {
        let k = crit(f);
        assert!(k.contains(class) && !k.contains("判定できない"), "{f}: {k}");
        words.iter().for_each(|w| assert!(k.contains(w), "{f} に「{w}」が無い: {k}"));
    };
    is("f(x,y)=x^(3)-3xy^(2)", "極値でない", &["3 次", "cos 3θ"]);
    is("f(x,y)=x^(4)+y^(4)", "極小", &["4 次"]);
    is("f(x,y)=-(x^(4)+y^(4))", "極大", &[]);
    is("f(x,y)=x^(4)-y^(4)", "極値でない", &[]);
    is("f(x,y)=x^(2)+y^(4)", "極小", &[]);
    is("f(x,y)=x^(2)-y^(4)", "極値でない", &["x = 0"]);
    is("f(x,y)=x^(2)+y^(3)", "極値でない", &[]);
    is("f(x,y)=(y-x^(2))(y-3x^(2))", "極値でない", &["y = 2x²", "−x⁴", "どの直線の上だけを見ても極小"]);
    is("f(x,y)=(x-1)^(2)+(y+2)^(6)", "極小 f = 0", &["(1, −2)"]);
    // 本物でない停留点が、そばに残らない
    assert!(crit("f(x,y)=(y-x^(2))(y-3x^(2))").contains("1 個"), "{}", crit("f(x,y)=(y-x^(2))(y-3x^(2))"));
    // 2 次で決まる点は、今までのまま
    assert!(crit("f(x,y)=x^(2)-y^(2)").contains("鞍点 f = 0（det H = −4 < 0）"));
}

#[test]
fn degenerate_points_in_three_letters() {
    let of = |f: &str| kind(&[f, "@crit f"]);
    assert!(of("f(x,y,z)=x^(2)+y^(2)+z^(4)").contains(": 極小"));
    assert!(of("f(x,y,z)=x^(2)+y^(2)-z^(4)").contains(": 極値でない"));
    assert!(of("f(x,y,z)=x^(2)+(y-z^(2))(y-3z^(2))").contains("y = 2z²"));
}

/// 「f は a で極小」の行と、定義の式のままの行が、同じ真偽
#[test]
fn minimum_by_words_and_by_definition() {
    let both = |truth: bool, f: &str| {
        judged(truth, &[f, "f は (0,0) で極小"]);
        judged(truth, &[f, "(0,0) は f の極小点"]);
        judged(!truth, &[f, "f は (0,0) で極小でない"]);
        judged(truth, &[f, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) x^(2)+y^(2)<{delta}^(2)⇒f(x,y)>=f(0,0)"]);
        judged(truth, &[f, "@exists({varepsilon}∈(0,∞)) @forall(u) @forall(v) sqrt(u^(2)+v^(2))<{varepsilon}⇒f(0,0)<=f(u,v)"]);
        judged(truth, &[f, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) (abs(x)<{delta}∧abs(y)<{delta})⇒f(x,y)>=f(0,0)"]);
        judged(!truth, &[f, "@forall({delta}∈(0,∞)) @exists(x) @exists(y) x^(2)+y^(2)<{delta}^(2)∧f(x,y)<f(0,0)"]);
    };
    both(true, "f(x,y)=x^(2)+y^(4)");
    both(true, "f(x,y)=x^(4)+y^(4)");
    both(true, "f(x,y)=(y-x^(2))^(2)");
    both(true, "f(x,y)=x^(2)-2xy+y^(2)+x^(6)");
    both(true, "f(x,y)=1- cos (x)+y^(4)");
    both(false, "f(x,y)=(y-x^(2))(y-3x^(2))");
    both(false, "f(x,y)=x^(3)-3xy^(2)");
    both(false, "f(x,y)=x^(2)+y^(3)");
    both(false, "f(x,y)=x^(2)-y^(4)");
    both(false, "f(x,y)=x+y^(2)");
    both(false, "f(x,y)=x^(2)+y^(2)-3xy");
}

/// 点で 0 でない差は、連続なので近くでも同じ符号（極小でない、ほかの近くの文）
#[test]
fn nearby_by_continuity() {
    let near = |f: &str, rel: &str, truth| judged(truth, &[f, &format!("@exists({{delta}}∈(0,∞)) @forall(x) @forall(y) x^(2)+y^(2)<{{delta}}^(2)⇒{rel}")]);
    near("f(x,y)=x^(2)+y^(4)", "f(x,y)<=1", true);
    near("f(x,y)=x^(2)+y^(4)", "abs(f(x,y))<1", true);
    near("f(x,y)=1+x^(2)+y^(4)", "abs(f(x,y))<1", false);
    near("f(x,y)=2+x", "abs(f(x,y))<1", false);
}

/// 球 B_δ(a) で書いた定義
#[test]
fn minimum_on_a_ball() {
    let ball = |f: &str, truth| {
        judged(truth, &[f, "@exists({delta}∈(0,∞)) @forall((x,y)∈B_({delta})(0,0)) f(x,y)>=f(0,0)"]);
        judged(truth, &[f, "o=(0,0)", "@exists({varepsilon}∈(0,∞)) @forall((x,y)∈B_({varepsilon})(o)) f(x,y)>=f(o)"]);
    };
    ball("f(x,y)=x^(2)+y^(4)", true);
    ball("f(x,y)=x^(2)-y^(4)", false);
    judged(true, &["f(x)=x^(4)", "@exists({varepsilon}∈(0,∞)) @forall(x∈B_({varepsilon})(0)) f(x)>=f(0)"]);
    judged(false, &["f(x)=x^(5)", "@exists({varepsilon}∈(0,∞)) @forall(x∈B_({varepsilon})(0)) f(x)>=f(0)"]);
}

/// 極大・狭義・極値・鞍点・停留点と、中心が原点でない点
#[test]
fn other_words() {
    let hill = "f(x,y)=3-(x-1)^(2)-(y-2)^(4)";
    judged(true, &[hill, "f は (1,2) で極大"]);
    judged(true, &[hill, "f(x,y) は (x,y)=(1,2) で狭義の極大"]);
    judged(false, &[hill, "f は (1,2) で極小"]);
    judged(true, &[hill, "f は (1,2) で極値をとる"]);
    judged(false, &[hill, "f は (0,0) で極値をとる"]);
    judged(true, &[hill, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) (x-1)^(2)+(y-2)^(2)<{delta}^(2)⇒f(x,y)<=f(1,2)"]);
    judged(true, &[hill, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) 0<(x-1)^(2)+(y-2)^(2)<{delta}^(2)⇒f(x,y)<f(1,2)"]);
    judged(false, &[hill, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) (x-1)^(2)+(y-2)^(2)<{delta}^(2)⇒f(x,y)<f(1,2)"]);
    judged(false, &[hill, "@exists({delta}∈(0,∞)) @forall(x) @forall(y) (x-1)^(2)+(y-1)^(2)<{delta}^(2)⇒f(x,y)<=f(1,1)"]);
    let gutter = "g(p,q)=(p-q)^(2)";
    judged(true, &[gutter, "g は (3,3) で極小"]);
    judged(false, &[gutter, "g は (3,3) で狭義の極小"]);
    judged(true, &["f(x,y)=x^(4)-y^(4)", "(0,0) は f の鞍点"]);
    judged(false, &["f(x,y)=x^(4)+y^(4)", "(0,0) は f の鞍点"]);
    judged(true, &["f(x,y)=x^(4)-y^(4)", "(0,0) は f の停留点"]);
    judged(false, &["f(x,y)=x^(4)-y^(4)", "(1,0) は f の停留点"]);
    judged(true, &["x^(2)+y^(4) は (0,0) で極小"]);
    // 係数に e の残る点
    judged(true, &["f(x,y)=e^(x)y^(2)", "f は (1,0) で極小"]);
    judged(false, &["f(x,y)=e^(x)y^(3)", "f は (1,0) で極小"]);
    // 折れ目のある関数
    judged(true, &["f(x,y)= abs (x)+ abs (y)", "f は (0,0) で極小"]);
    judged(true, &["f(x,y)=1- sqrt (x^(2)+y^(2))", "f は (0,0) で極大"]);
    judged(true, &["f(x)= abs (x-1)", "f は x=1 で極小"]);
    judged(false, &["f(x)=x abs (x)", "f は 0 で極小"]);
    judged(true, &["f(x,y)= sin (x)+ sin (y)", "f は (((pi)/(2)),((pi)/(2))) で極大"]);
    // 係数がスライダー
    for (c, word) in [(2.0, "成り立つ（真）"), (0.5, "成り立つ（真）"), (-2.0, "成り立たない（偽）")] {
        let k = Sheet::new(&["f(x,y)=x^(2)+c y^(4)", "f は (0,0) で極小"]).param("c", c).kind(1);
        assert!(k.starts_with(word), "c = {c}: {k}");
    }
}

/// どの直線の上でも正なのに極小でない: 直線の文は真、曲線の上では負
#[test]
fn every_line_is_not_enough() {
    let f = "f(x,y)=(y-x^(2))(y-3x^(2))";
    judged(true, &[f, "@forall(m) @exists({delta}∈(0,∞)) @forall(t) 0< abs(t)< {delta} ⇒f(t,mt)>0"]);
    judged(true, &[f, "@forall(x) f(x,2x^(2))<=0"]);
    has(&[f, "f は (0,0) で極小"], &["曲線 y = 2x²", "−x⁴", "直線を何本調べても"]);
    // 曲線の指数が 3 のもの: (y − x³)(y − 2x³)
    has(&["f(x,y)=(y-x^(3))(y-2x^(3))", "f は (0,0) で極小"], &["成り立たない（偽）", "x³"]);
}

/// 別の方法での確かめ: でたらめな 2 変数の多項式で「極小」と答えたとき、原点のすぐ近くの、いろいろな曲線 y = c x^θ の上に負の点が無い。
/// 「極小でない」と答えたときは、負の点がある（曲線の上を、原点へ近づきながら探す）
#[test]
fn random_polynomials_against_sampling() {
    // 決まった並びの乱数（xorshift）
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    let (mut yes, mut no, mut open) = (0, 0, 0);
    for _ in 0..300 {
        // 2〜6 次の項を 2〜5 個。半分は 2 乗の和に、高い次数の項を足したもの
        let mut terms: Vec<(i64, i32, i32)> = Vec::new();
        if next(2) == 0 {
            let (a, k) = (next(5) as i64 - 2, 1 + next(3) as i32);
            // (y − a x^k)²
            terms.extend([(1, 0, 2), (-2 * a, k, 1), (a * a, 2 * k, 0)]);
        }
        for _ in 0..1 + next(3) {
            let d = 2 + next(5) as i32;
            let i = next(d as u64 + 1) as i32;
            terms.push((next(7) as i64 - 3, i, d - i));
        }
        terms.retain(|t| t.0 != 0);
        if terms.is_empty() {
            continue;
        }
        let f = format!("f(x,y)={}", terms.iter().map(|(c, i, j)| format!("({c})x^({i})y^({j})")).collect::<Vec<_>>().join("+"));
        let said = kind(&[&f, "f は (0,0) で極小"]);
        let value = |x: f64, y: f64| {
            let parts: Vec<f64> = terms.iter().map(|(c, i, j)| *c as f64 * x.powi(*i) * y.powi(*j)).collect();
            (parts.iter().sum::<f64>(), parts.iter().map(|p| p.abs()).sum::<f64>())
        };
        let below = |s: f64| {
            [0.4, 0.5, 2.0 / 3.0, 1.0, 1.5, 2.0, 3.0, 4.0].iter().any(|t| {
                (-80..=80).any(|k| {
                    let y = f64::from(k) / 16.0 * s.powf(*t);
                    [(s, y), (-s, y), (y, s), (y, -s)].iter().any(|p| {
                        let (v, size) = value(p.0, p.1);
                        v < -1e-9 * size
                    })
                })
            })
        };
        if said.starts_with("成り立つ（真）") {
            yes += 1;
            assert!(!below(1.0 / 4096.0), "{f}: 負の点があるのに {said}");
        } else if said.starts_with("成り立たない（偽）") {
            no += 1;
            assert!([0.25, 0.0625, 1.0 / 256.0, 1.0 / 4096.0].iter().any(|s| below(*s)), "{f}: 負の点が見つからないのに {said}");
        } else {
            open += 1;
            assert!(said.starts_with("真か偽か決められません"), "{f}: {said}");
        }
    }
    assert!(yes > 60 && no > 60 && open < 15, "真 {yes}・偽 {no}・決められない {open}");
}

/// 決められないものを、真とも偽とも言わない
#[test]
fn undecided() {
    // 折れ目のある関数・係数が分数にならず 2 次で決まらない点
    for (f, row) in [("f(x,y)=x abs (y)", "f は (0,0) で極小"), ("f(x,y)= pi (y-1)^(4)+(x-1)^(4)", "f は (1,1) で極小")] {
        let k = kind(&[f, row]);
        assert!(k.starts_with("真か偽か決められません"), "{f}: {k}");
    }
}

// ---------------------------------------------------------------- 別の関数の冪

/// x = ln(1+u)、u = e^x − 1: 短い書き方と、g(u) = f(φ⁻¹(u)) のテイラー係数の Σ
#[test]
fn powers_of_another_function() {
    let u = 0.3f64.exp() - 1.0;
    let want = u - u * u / 2.0 + u.powi(3) / 3.0;
    for rows in [
        vec!["y= @taylor (x,e^(x),0,3)"],
        vec!["{phi}(x)=e^(x)", "y= @taylor (x,{phi}(x),0,3)"],
        vec!["g(u)= ln u", "y= @sum(k,0,3) ((g^((k))(1))/(k!))(e^(x)-1)^(k)"],
        vec!["y= @sum(n,1,3) (((-1)^(n-1))/(n))(e^(x)-1)^(n)"],
    ] {
        near(Sheet::new(&rows).graph(rows.len() - 1, &[0.3])[0], want);
    }
    has(&["y= @taylor (x,e^(x),0,3)"], &["u − u²/2 + u³/3", "u = φ(x) − φ(0)"]);
    // cos x は x² の冪で書ける。x は書けない
    near(Sheet::new(&["y= @taylor ( cos x,x^(2),0,2)"]).graph(0, &[0.5])[0], 1.0 - 0.125 + 0.0625 / 24.0);
    let refused = kind(&["y= @taylor (x,x^(2),0,3)"]);
    assert!(refused.contains("φ′(0) = 0") && refused.contains("左と右"), "{refused}");
    // 中心を右に置けば、√ の枝
    near(Sheet::new(&["y= @taylor (x,x^(2),1,2)"]).graph(0, &[1.1])[0], 1.0 + 0.21 / 2.0 - 0.21 * 0.21 / 8.0);
}

// ---------------------------------------------------------------- 見せ方

/// 4 つの見せ方は、同じ行の書き直し
#[test]
fn four_views_of_one_row() {
    let [x, y] = POINT;
    let whole = x.exp() * y.cos();
    let sum = 1.0 + x + (x * x - y * y) / 2.0;
    for row in ["z= @taylor (f,(x,y),(0,0),2)", "z= @sum(k,0,2) ((1)/(k!))D^(k)f(0,0)[(x,y),…,(x,y)]", "z= @multisum({alpha},0,2) ((∂^({alpha})f(0,0))/({alpha}!))(x,y)^({alpha})"] {
        let s = Sheet::new(&[WAVE, row]);
        near(height(&s, 1, POINT), sum);
        near(height(&s.clone().set("tyshow", "whole"), 1, POINT), whole);
        near(height(&s.clone().set("tyshow", "gap"), 1, POINT), whole - sum);
        near(height(&s.clone().set("tyshow", "term"), 1, POINT), (x * x - y * y) / 2.0);
        near(height(&s.clone().set("tyshow", "term").set("tyk", 1), 1, POINT), x);
        near(height(&s.clone().set("tyshow", "term").set("tyk", 2).set("tymono", "0,2"), 1, POINT), -y * y / 2.0);
    }
    let s = Sheet::new(&["f(x)= sin x", "y= @sum(k,0,3) ((f^((k))(0))/(k!))x^(k)"]);
    near(s.clone().set("tyshow", "whole").graph(1, &[0.5])[0], 0.5f64.sin());
    near(s.clone().set("tyshow", "gap").graph(1, &[0.5])[0], 0.5f64.sin() - (0.5 - 0.125 / 6.0));
    let note = Sheet::new(&[WAVE, "z= @taylor (f,(x,y),(0,0),2)"]).set("tyshow", "gap").over(1).notes.join(" ");
    assert!(note.contains("格子") && note.contains("上限ではない"), "{note}");
}

/// 収束する範囲: 有限個の項の多項式とは別に言う
#[test]
fn where_the_endless_sum_converges() {
    let notes = |rows: &[&str]| Sheet::new(rows).set("tyrange", true).over(rows.len() - 1).notes.join(" ");
    let n = notes(&["f(x,y)=((1)/(1-x-y))", "z= @taylor (f,(x,y),(0,0),3)"]);
    assert!(n.contains("|x + y| < 1") && n.contains("|x| + |y| < 1") && n.contains("有限個の多項式"), "{n}");
    assert!(notes(&[WAVE, "z= @taylor (f,(x,y),(0,0),3)"]).contains("どこでも"));
    assert!(notes(&["y= @taylor (((1)/(1+x^(2))),x,1,4)"]).contains("|x − 1| < √2"));
    let u = notes(&["y= @taylor (x,e^(x),0,5)"]);
    assert!(u.contains("|u| < 1") && u.contains("x < 0.693147"), "{u}");
    let flat = notes(&["f(x)= @cases(e^(-((1)/(x^(2)))),x≠0;0,x=0)", "y= @taylor (f,x,0,4)"]);
    assert!(flat.contains("すべて 0") && flat.contains("元の式は 0 ではない"), "{flat}");
    let open = notes(&["y= @taylor ( abs (x),x,1,3)"]);
    assert!(open.contains("決められません"), "{open}");
}

/// 中心のつまみは、数・スライダーに書き戻す
#[test]
fn a_center_to_hold() {
    use graph_core::scene::Write;
    let s = Sheet::new(&[WAVE, "z= @taylor (f,(x,y),(0.5,b),2)"]).param("b", 0.25).set("tycenter", true);
    let h = s.over(1).handles;
    assert_eq!(h.len(), 1);
    assert!(matches!(&h[0].write, [Write::Number(_), Write::Param(b), Write::None] if b == "b"), "{:?}", h[0].write);
    near(h[0].at[0], 0.5);
    near(h[0].at[1], 0.25);
}

/// 横の軸を u にした図
#[test]
fn u_axis() {
    let s = Sheet::new(&["y= @taylor (x,e^(x),0,5)"]).set("tyaxis", "u").scene(0);
    let u = &s.lines[0].points;
    let p = u.chunks(3).filter(|p| p[0].is_finite()).find(|p| (p[0] - 1.0).abs() < 0.02).expect("u = 1 のそば");
    assert!((p[1] - (1.0 + p[0]).ln()).abs() < 1e-9);
    // φ が速く増える所でも、線が粗い折れ線にならない（隣との u の開きが、表示範囲の幅の 1/200 より小さい）
    let us: Vec<f64> = u.chunks(3).map(|p| p[0] as f64).collect();
    let gap = us.windows(2).map(|w| (w[1] - w[0]).abs()).filter(|d| d.is_finite()).fold(0.0, f64::max);
    assert!(gap < 0.1, "{gap}");
}

// ---------------------------------------------------------------- 汎関数と行列

#[test]
fn functionals() {
    let cube = "J(u)= @int(x,0,1)(u(x)^(3))";
    // D²J(u)[h,k] = ∫ 6u h k。前は黙って 0 と答えていた
    judged(true, &[cube, "D^(2)J(u)[h,k]= @int(x,0,1)(6u(x)h(x)k(x))"]);
    judged(true, &[cube, "D^(2)J(u)[h,k]=D^(2)J(u)[k,h]"]);
    judged(false, &[cube, "D^(2)J(u)[h,k]=0"]);
    judged(true, &[cube, "D^(3)J(u)[h,h,h]= @int(x,0,1)(6h(x)^(3))"]);
    judged(false, &[cube, "J(u+h)=J(u)+DJ(u) @gauss(h) "]);
    judged(false, &[cube, "J(u+h)=J(u)+DJ(u) @gauss(h) +((1)/(2))D^(2)J(u)[h,h]"]);
    judged(true, &[cube, "J(u+h)=J(u)+DJ(u) @gauss(h) +((1)/(2!))D^(2)J(u)[h,h]+((1)/(3!))D^(3)J(u)[h,h,h]"]);
    let square = "J[u]= @int(x,0,1)(u'(x)^(2))";
    judged(true, &[square, "J[u+h]=J[u]+DJ[u]h+((1)/(2))D^(2)J[u][h,h]"]);
    judged(false, &[square, "J[u+h]=J[u]+DJ[u]h+D^(2)J[u][h,h]"]);
    judged(false, &[square, "J[u+h]=J[u]+DJ[u]h"]);
}

#[test]
fn matrix_maps() {
    let f = "f(X)=X^(3)";
    judged(true, &[f, "Df(X) @gauss(H) =HX^(2)+XHX+X^(2)H"]);
    judged(false, &[f, "Df(X) @gauss(H) =3X^(2)H"]);
    judged(true, &[f, "D^(2)f(X)[H,K]=HKX+KHX+HXK+KXH+XHK+XKH"]);
    judged(true, &[f, "D^(2)f(X)[H,K]=D^(2)f(X)[K,H]"]);
    judged(false, &[f, "D^(2)f(X)[H,H]=6XH^(2)"]);
    judged(true, &[f, "D^(3)f(X)[H,H,H]=6H^(3)"]);
    judged(true, &["D^(2)(X^(2))[H,K]=HK+KH"]);
    judged(true, &[f, "f(X+H)=f(X)+Df(X) @gauss(H) +((1)/(2!))D^(2)f(X)[H,H]+((1)/(3!))D^(3)f(X)[H,H,H]"]);
    judged(false, &[f, "f(X+H)=f(X)+Df(X) @gauss(H) +D^(2)f(X)[H,H]+D^(3)f(X)[H,H,H]"]);
    // 行列式: det(A + εB) = −2 − 5ε − ε²
    let det = ["f(X)= @det (X)", "A= ⟦1,2;3,4⟧", "B= ⟦0,1;1,0⟧"];
    judged(true, &[det[0], det[1], det[2], "D^(2)f(A)[B,B]=-2"]);
    judged(true, &[det[0], det[1], det[2], "f(A+B)=f(A)+Df(A) @gauss(B) +((1)/(2!))D^(2)f(A)[B,B]"]);
    judged(false, &[det[0], det[1], det[2], "f(A+B)=f(A)+Df(A) @gauss(B) +D^(2)f(A)[B,B]"]);
    // 数の行列: 2(XH² + HXH + H²X)、X = (1 2; 3 4)、H = (0 1; 1 0) なら H² = I で 4X + 2HXH
    judged(true, &[f, "A= ⟦1,2;3,4⟧", "B= ⟦0,1;1,0⟧", "D^(2)f(A)[B,B]= ⟦12,14;16,18⟧"]);
    judged(false, &[f, "A= ⟦1,2;3,4⟧", "B= ⟦0,1;1,0⟧", "D^(2)f(A)[B,B]= ⟦6,12;18,24⟧"]);
}
