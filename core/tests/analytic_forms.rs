//! 担当 dg4: 教科書の定義の式をそのまま書いた行が、短い書き方と同じ正しい答えになること
//! （条件つきの不等式と最大・最小・三角形と図形・複素解析・変換と畳み込み・集合と位相）。
//!
//! 文の答えは手計算で決めた表 `data/analytic_forms.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/analytic_forms.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexAnalyticForms.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 8;
    let pick = |t: &str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<_>>().join("\n");
    sets::check_table(&pick(include_str!("data/analytic_forms.tsv")), &pick(include_str!("data/analytic_forms.txt")));
}

macro_rules! parts {
    ($($name:ident $k:expr),*) => {
        $(
            #[test]
            fn $name() {
                table($k);
            }
        )*
    };
}

parts!(every_form_1 0, every_form_2 1, every_form_3 2, every_form_4 3, every_form_5 4, every_form_6 5, every_form_7 6, every_form_8 7);

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn truth(defs: &[&str], row: &str) -> Option<bool> {
    let k = read(defs, row);
    match (k.contains("（真）"), k.contains("（偽）")) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// ∞ までの和を途中で切った値と比べて「偽」と言わない（前は、等しい級数の展開の文を偽と答えた）
#[test]
fn a_partial_sum_is_not_the_value() {
    for row in [
        "@forall(z∈ℂ) e^(z)= @sum(n,0,∞) ((z^(n))/(n!))",
        "@forall(z∈ℂ) abs(z)<1⇒((1)/((1-z)^(2)))= @sum(n,0,∞) (n+1)z^(n)",
        // まだ示せない展開も、偽とは言わない
        "@forall(z∈ℂ) abs(z)<1⇒ @atan(z)= @sum(n,0,∞) (((-1)^(n)z^(2n+1))/(2n+1))",
    ] {
        assert_ne!(truth(&[], row), Some(false), "{row}");
    }
    assert_eq!(truth(&[], "@forall(z∈ℂ) e^(z)= @sum(n,0,∞) ((z^(n))/(n!))"), Some(true));
    assert_eq!(truth(&[], "@forall(z∈ℂ) e^(z)= @sum(n,1,∞) ((z^(n))/(n!))"), Some(false));
}

/// 積分の文字 z と、∀ の文字は別（前は z に ∀ を補って、共役の積分を実数の積分と読んだ）
#[test]
fn the_letter_of_a_contour_is_bound() {
    let f = ["f(z)= conj(z)"];
    assert_eq!(truth(&f, "@forall(r∈(0,∞)) @intset((z),abs(z)=r; {d_z})(f(z)) =0"), Some(false));
    assert_eq!(truth(&f, "@forall(r∈(0,∞)) @intset((z),abs(z)=r; {d_z})(f(z)) =2 pi i r^(2)"), Some(true));
    assert!(!read(&f, "@forall(r∈(0,∞)) @intset((z),abs(z)=r; {d_z})(f(z)) =2 pi i r^(2)").contains("省かれている"));
}

/// 条件から極が円の中か外か分からないときは、答えない
#[test]
fn a_pole_of_unknown_place_is_not_counted() {
    assert_ne!(truth(&[], "@forall(a∈ℂ) @intset((z),abs(z)=1; {d_z})(((1)/(z-a))) =2 pi i"), Some(true));
    assert_ne!(truth(&[], "@forall(a∈ℂ) abs(a)<2⇒ @intset((z),abs(z)=1; {d_z})(((1)/(z-a))) =2 pi i"), Some(true));
    assert_ne!(truth(&[], "@forall(z∈ℂ) ((1)/(1-z))= @sum(n,0,∞) z^(n)"), Some(true));
}

/// 最大を取る点の一部だけの集合を、真と言わない（前は、探して見つけた 1 点だけで真と答えた）
#[test]
fn every_place_of_the_maximum_counts() {
    let d = ["f(x,y)=xy", "D= ⦃(x,y)∣x^(2)+y^(2)=2⦄"];
    assert_eq!(truth(&d, "{argmax}_((x,y)∈D)f(x,y)=⦃(1,1)⦄"), Some(false));
    assert_eq!(truth(&d, "{argmax}_((x,y)∈D)f(x,y)=⦃(1,1),(-1,-1)⦄"), Some(true));
    assert_eq!(truth(&d, "{argmin}_((x,y)∈D)f(x,y)=⦃(1,-1),(-1,1)⦄"), Some(true));
    assert_eq!(truth(&d, "{argmin}_((x,y)∈D)f(x,y)=⦃(1,1),(-1,-1)⦄"), Some(false));
}

/// 不等式の向き・指数・重みを崩すと、真と言わない
#[test]
fn broken_inequalities_are_not_proved() {
    let pq = "@forall(p∈(1,∞)) @forall(q∈(1,∞)) @forall(a∈(0,∞)) @forall(b∈(0,∞)) ";
    for row in [
        // 指数の条件が無い
        "ab<=((a^(p))/(p))+((b^(q))/(q))",
        "((1)/(p))+((1)/(q))=1⇒ab<=((a^(p))/(q))+((b^(q))/(p))",
        "((1)/(p))+((1)/(q))=1⇒2ab<=((a^(p))/(p))+((b^(q))/(q))",
        "((1)/(p))+((1)/(q))=((1)/(2))⇒ab<=((a^(p))/(p))+((b^(q))/(q))",
    ] {
        assert_ne!(truth(&[], &format!("{pq}{row}")), Some(true), "{row}");
    }
    let abcd = "@forall(a∈[0,∞)) @forall(b∈[0,∞)) @forall(c∈[0,∞)) @forall(d∈[0,∞)) ";
    for row in [
        "ac+bd<=(a^(3)+b^(3))^(((1)/(3)))(c^(3)+d^(3))^(((1)/(3)))",
        "((a+c)^(3)+(b+d)^(3))^(((1)/(3)))<=(a^(3)+b^(3))^(((1)/(3)))",
        "(a+b)^(((1)/(2)))<=((a^(((1)/(2)))+b^(((1)/(2))))/(2))",
    ] {
        assert_ne!(truth(&[], &format!("{abcd}{row}")), Some(true), "{row}");
    }
}

/// スライダーで真偽が入れ替わっても、注の数は変わらない（下の行が揺れない）
#[test]
fn a_slider_does_not_move_the_rows_below() {
    let look = |c: f64| {
        let s = Sets::new().set("line=true").slider("c", c);
        let k = s.read("@forall(x∈(0,∞)) @forall(y∈(0,∞)) xy=c^(2)⇒x+y>=2c").unwrap();
        (k.contains("（真）"), k.matches('\n').count())
    };
    assert_eq!(look(1.0), (true, look(2.0).1));
}

/// 外の文字の入った集合 {x+n ∣ n∈ℤ} の x は、外の文字（前は集合の中で動く文字と読んで、y = 1/2 を反例にした）
#[test]
fn the_outer_letter_of_a_coset_is_fixed() {
    let two = "@forall(x) @forall(y) ";
    assert_eq!(truth(&[], &format!("{two}x-y∈ℤ⇔y∈⦃x+n∣n∈ℤ⦄")), Some(true));
    assert_eq!(truth(&[], &format!("{two}x-y∈ℤ⇔y∈⦃x+2n∣n∈ℤ⦄")), Some(false));
    assert_eq!(truth(&[], &format!("{two}⦃x+n∣n∈ℤ⦄=⦃y+n∣n∈ℤ⦄⇔x-y∈ℤ")), Some(true));
    assert_eq!(truth(&[], &format!("{two}⦃x+n∣n∈ℤ⦄=⦃y+n∣n∈ℤ⦄⇔x=y")), Some(false));
    // 集合の中の文字が、外の文字と同じ名前でも
    assert_eq!(truth(&[], "@forall(n∈ℤ) @forall(y) y∈⦃2n∣n∈ℤ⦄⇒((y)/(2))∈ℤ"), Some(true));
}

/// 円の中の真性特異点は、べきが 0 以上でも留数がある・点ごとの近似の入れ子の積分から偽と言わない
#[test]
fn an_essential_singularity_keeps_its_residue() {
    let f = ["f(z)=e^(((1)/(z)))"];
    assert_eq!(truth(&f, "@forall(r∈(0,∞)) @intset((z),abs(z)=r; {d_z})(f(z)) =2 pi i"), Some(true));
    assert_eq!(truth(&f, "@forall(r∈(0,∞)) @intset((z),abs(z)=r; {d_z})(f(z)) =0"), Some(false));
}

/// 分母に cos t・sin t のある 1 周の積分: 極が単位円の中か外かで値が変わる。a = 0 を含む範囲でも
#[test]
fn a_full_turn_with_a_wave_below() {
    let int = |b: &str| format!("@int(t,0,2 pi)(((1)/({b})))");
    for (row, want) in [
        (format!("@forall(r∈(0,1)) {} =((2 pi)/(1-r^(2)))", int("1-2r cos t+r^(2)")), true),
        (format!("@forall(r∈(1,∞)) {} =((2 pi)/(r^(2)-1))", int("1-2r cos t+r^(2)")), true),
        (format!("@forall(r∈(1,∞)) {} =((2 pi)/(1-r^(2)))", int("1-2r cos t+r^(2)")), false),
        (format!("@forall(a) abs(a)<1⇒{} =((2 pi)/(sqrt(1-a^(2))))", int("1+a cos t")), true),
        (format!("@forall(a) abs(a)<1⇒{} =2 pi sqrt(1-a^(2))", int("1+a cos t")), false),
        (format!("@forall(a∈(1,∞)) {} =((2 pi)/(sqrt(a^(2)-1)))", int("a+ sin t")), true),
    ] {
        assert_eq!(truth(&[], &row), Some(want), "{row}");
    }
    // 極が円の上に来る範囲では、答えない
    assert_ne!(truth(&[], &format!("@forall(r∈(0,2)) {} =((2 pi)/(1-r^(2)))", int("1-2r cos t+r^(2)"))), Some(true));
}

/// べきの和の条件の下の 1 次式の上限（ヘルダー）: 等号の値より小さい数・負の数を許した奇数乗では、真と言わない
#[test]
fn a_linear_form_under_a_sum_of_powers() {
    for (row, want) in [
        ("@forall(x) @forall(y) x^(2)+y^(2)=25⇒3x+4y<=25", Some(true)),
        ("@forall(x) @forall(y) x^(2)+y^(2)=25⇒3x+4y<=24", Some(false)),
        ("@forall(x) @forall(y) 2x^(2)+3y^(2)<=5⇒2x+3y<=5", Some(true)),
        ("@forall(x) @forall(y) 2x^(2)+3y^(2)<=5⇒2x+4y<=5", Some(false)),
        ("@forall(x∈(0,∞)) @forall(y∈(0,∞)) x^(3)+y^(3)=2⇒x+y<=2", Some(true)),
        ("@forall(x) @forall(y) x^(3)+y^(3)=2⇒x^(2)+y^(2)<=2", Some(false)),
    ] {
        assert_eq!(truth(&[], row), want, "{row}");
    }
}

/// 値の集合 {xy ∣ x²+y² ≤ 1} の x は、値を置く数直線の x と別（前は x = xy と読んで、上限を 0 と答えた）
#[test]
fn the_values_of_a_formula_in_x_and_y() {
    for (row, want) in [
        ("@sup(x,y; x^(2)+y^(2)<=1) xy=((1)/(2))", true),
        ("@sup(x,y; x^(2)+y^(2)<1) xy=((1)/(2))", true),
        ("@inf(x,y; x^(2)+y^(2)<1) xy=-((1)/(2))", true),
        ("@sup(x,y; x^(2)+y^(2)<=1) xy=0", false),
        ("@sup(a,b; a^(2)+b^(2)<=1) ab=((1)/(2))", true),
        ("@max(x,y; x^(2)+y^(2)<=1) xy=((1)/(2))", true),
        ("@max(x,y; x^(2)+y^(2)<1) xy=((1)/(2))", false),
    ] {
        let k = truth(&[], row);
        // 端の入らない集合の最大は、無いと断ってもよい
        assert!(k == Some(want) || !want && k.is_none(), "{row}: {}", read(&[], row));
    }
}

/// 範囲に文字のある最小は、64 等分の点の近似の値から偽と言わない（前は a = 3 を反例にした）
#[test]
fn a_least_value_on_a_moving_interval() {
    assert_eq!(truth(&[], "@forall(a∈(1,∞)) @min(x,0,a) (x^(2)-2x)=-1"), Some(true));
    assert_eq!(truth(&[], "@forall(a∈(0,∞)) @min(x,0,a) (x^(2)-2x)=-1"), Some(false));
    assert_eq!(truth(&[], "@forall(a) @max(x,-1,1) (ax)=abs(a)"), Some(true));
}

/// 同値類の代表元（小数部分）は 1 つ
#[test]
fn one_representative_in_each_class() {
    assert_eq!(truth(&[], "@forall(x) @unique(y∈[0,1)) x∈⦃y+n∣n∈ℤ⦄"), Some(true));
    assert_eq!(truth(&[], "@forall(x) @unique(y∈[0,1]) x∈⦃y+n∣n∈ℤ⦄"), Some(false));
    assert_eq!(truth(&[], "@forall(x) @exists(y∈[0,1)) @exists(n∈ℤ) x=y+n"), Some(true));
}

/// 2 つの極が重なる場合・円の上に来る場合
#[test]
fn two_poles_may_meet() {
    let two = |given: &str, right: &str| format!("@forall(a∈ℂ) @forall(b∈ℂ) {given}⇒ @intset((z),abs(z)=1; {{d_z}})(((1)/((z-a)(z-b)))) ={right}");
    assert_eq!(truth(&[], &two("abs(a)<1∧ abs(b)<1", "0")), Some(true));
    assert_eq!(truth(&[], &two("abs(a)<1∧ abs(b)>1", "((2 pi i)/(a-b))")), Some(true));
    let on_circle = "@forall(a∈ℂ) abs(a)<=1⇒ @intset((z),abs(z)=1; {d_z})(((1)/(z-a))) =2 pi i";
    assert_ne!(truth(&[], on_circle), Some(true));
    assert!(!read(&[], on_circle).starts_with("誤り"));
}

/// 向き e^{iθ} を書いた極限の t は実数、h は複素数（正則でない関数で、読みの違いが答えに出る）
#[test]
fn the_direction_of_a_limit() {
    let g = ["g(z)=z+2*conj(z)"];
    let along = |right: &str| format!("@forall(theta,0,2 pi) @lim(t,0) ((g(1+te^(i theta))-g(1))/(t))={right}");
    assert_eq!(truth(&g, &along("e^(i theta)+2e^(-i theta)")), Some(true));
    assert_eq!(truth(&g, &along("e^(i theta)-2e^(-i theta)")), Some(false));
    assert_ne!(truth(&g, "@forall(z∈ℂ) @lim(h,0) ((g(z+h)-g(z))/(h))=3"), Some(true));
}
