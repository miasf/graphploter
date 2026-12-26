//! 主張の行（文書 21 の RD8。`docs/plan-catalog-reading.md` の D7〜D9）: 定数の関係の真偽・恒等式の並びの塗り・≈ の許す差。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`\lim_{x\to+0}` は `@lim(x,0,1)`、`\approx`・`\fallingdotseq` は ≈・≒）。
//! 式・概念集の番号（898 など）は、`docs/plan-catalog-reading.md` の完了の条件の行

use graph_core::equation::{compile_with, set_flat_view, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::plot;
use num_complex::Complex64 as C;

fn params_of(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect()
}

/// 計算エンジンだけで読んだ結果（種類の文。誤りなら Err）
fn compiled(src: &str, defs: &str, ps: &[(&str, f64)]) -> Result<(Plot, String), String> {
    let params = params_of(ps);
    let _d = install(Defs::parse(defs, &params));
    compile_with(src, &params, &Space::standard()).map(|p| {
        let mut k = kind_label().unwrap_or_else(|| p.kind_label());
        for n in notes() {
            k.push_str(&format!("（{n}）"));
        }
        (p, k)
    })
}

fn kind(src: &str, defs: &str, ps: &[(&str, f64)]) -> String {
    compiled(src, defs, ps).unwrap_or_else(|e| panic!("{src}: {e}")).1
}

fn is_true(src: &str, defs: &str, ps: &[(&str, f64)]) {
    let k = kind(src, defs, ps);
    assert!(k.starts_with("成り立つ（真）"), "{src}: {k}");
}

fn is_false(src: &str, defs: &str, ps: &[(&str, f64)]) -> String {
    let k = kind(src, defs, ps);
    assert!(k.starts_with("成り立たない（偽）"), "{src}: {k}");
    k
}

struct Out {
    kind: String,
    verts: Vec<[f32; 2]>,
    tris: usize,
    curve: bool,
}

/// 2D 表示で描いた結果（表示範囲 ±d）。`names`・`values` はスライダー（値は実部・虚部の組）
fn draw(src: &str, defs: &str, d: f64, names: &str, values: &[f64]) -> Out {
    graph_core::definitions(defs);
    let m = plot(src, &[-d, d, -d, d, -d, d], 64, 48, "", &[], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    graph_core::definitions("");
    let verts = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect();
    Out { kind: m.kind(), verts, tris: m.indices().len() / 3, curve: m.curve() }
}

/// 差が小さいだけでは真と言わない。厳密に決まれば真か偽、決まらなければ「決められません」。
/// 正解は手計算（$2^{53}=9007199254740992$、$2048=2^{11}$ なので $h(1)=2^{-64}$ など）
#[test]
fn a_small_difference_is_not_equality() {
    let unsure = |src: &str, defs: &str, ps: &[(&str, f64)]| {
        let k = kind(src, defs, ps);
        assert!(k.starts_with("真か偽か、数値では決められません"), "{src}: {k}");
    };
    // 定義の中の 2⁵³ からの整数
    let h = "h(x)=x/9007199254740992/2048";
    is_false("h(1)=0", h, &[]);
    is_true("h(1)=1/2^(64)", h, &[]);
    is_true("h(1)>0", h, &[]);
    is_false("h(1)=1/2^(63)", h, &[]);
    is_true("h(0)=0", h, &[]);
    is_false("@int(x,0,1)(h(x))=0", h, &[]);
    is_true("@int(x,0,1)(h(x))=1/2^(65)", h, &[]);
    // すぐ隣の整数（f64 では 2⁵³ と同じ）
    let near = "p(x)=x/9007199254740993";
    is_false("p(9007199254740992)=1", near, &[]);
    is_true("p(9007199254740993)=1", near, &[]);
    is_false("f'(1)=0", "f(x)=x^2/9007199254740992", &[]);
    is_true("f'(1)=1/2^(52)", "f(x)=x^2/9007199254740992", &[]);
    is_false("v(1)=1", "v(x)=x+1/9007199254740992/2048", &[]);
    is_true("v(0)=1/2^(64)", "v(x)=x+1/9007199254740992/2048", &[]);
    // f64 では同じ値になる、違う 2 つの数がほかの行にあれば、どちらか分からない
    unsure("p(1)=0", "p(x)=x/9007199254740993\nr(x)=x/9007199254740992", &[]);
    // 桁の長い小数の定義
    let long = "w(x)=x+0.12345678901234567890";
    is_true("w(0)=0.12345678901234567890", long, &[]);
    is_false("w(0)=0.12345678901234567891", long, &[]);
    // 行に書いた小さい数
    for src in ["1/2^(60)=0", "2^(-80)=0", "10^(-30)=0", "(1/3)^(40)=0", "1+2^(-70)=1", "1<=1-2^(-70)", "e^(-50)=0", "tanh(30)=1", "@sum(k,1,60)(1/2^(k))=1", "@prod(k,1,40)(1/k)=0"] {
        is_false(src, "", &[]);
    }
    for src in ["1+2^(-70)>1", "1/2^(60)-1/2^(60)=0", "(1/3)^(40)*3^(40)=1", "@sum(k,1,60)(1/2^(k))=1-1/2^(60)", "@sum(k,1,60)(1/2^(k))<1"] {
        is_true(src, "", &[]);
    }
    // 小数のスライダーは、短い小数なら書いた桁のとおり
    is_false("a/2^(60)=0", "", &[("a", 0.5)]);
    is_false("a+2^(-70)=a", "", &[("a", 0.5)]);
    is_true("a+2^(-70)>a", "", &[("a", 0.5)]);
    is_true("3a=0.3", "", &[("a", 0.1)]);
    is_true("f(3)=0.3", "f(x)=0.1x", &[]);
    is_false("f(3)=0.30000000001", "f(x)=0.1x", &[]);
    is_true("sin(a)^2+cos(a)^2=1", "", &[("a", 0.3)]);
    // 丸めた値のスライダーは、近いことしか分からない
    unsure("a^2=2", "", &[("a", std::f64::consts::SQRT_2)]);
    unsure("3a=1", "", &[("a", 1.0 / 3.0)]);
    is_false("3a=2", "", &[("a", 1.0 / 3.0)]);
    is_true("a^2≈2", "", &[("a", std::f64::consts::SQRT_2)]);
    // 厳密に計算できない関数: 1 − erf(10) は 2·10⁻⁴⁵ ほど。前は「= 1」が真、「< 1」が偽だった
    for src in ["erf(10)=1", "erf(10)<1", "erf(10)>=1", "erf(10)≠1"] {
        unsure(src, "", &[]);
    }
    is_true("erf(10)=erf(10)", "", &[]);
    is_true("erf(10)≈1", "", &[]);
    is_false("erf(1)=1", "", &[]);
}

/// 集合の所属・組の等式でも、差が小さいだけでは真と言わない（h(1) = 2⁻⁶⁴、1 − erf(10) は 2·10⁻⁴⁵ ほど）
#[test]
fn a_small_difference_in_sets_and_vectors() {
    let unsure = |src: &str, defs: &str, ps: &[(&str, f64)]| {
        let k = kind(src, defs, ps);
        assert!(k.contains("決められません"), "{src}: {k}");
    };
    let h = "h(x)=x/9007199254740992/2048";
    for src in ["h(1)∈⦃0⦄", "h(1)∈ℤ", "h(1)+1∈ℕ", "1+h(1)∈[0,1]", "(1+h(1),0)∈⦃(x,y)∣x^2+y^2<=1⦄", "⦃h(1)⦄=⦃0⦄", "(h(1),1)=(0,1)"] {
        is_false(src, h, &[]);
    }
    for src in ["h(1)∈⦃1/2^(64)⦄", "2^(64)h(1)∈ℤ", "h(0)∈⦃0⦄", "1-h(1)∈[0,1]", "(1-h(1),0)∈⦃(x,y)∣x^2+y^2<=1⦄", "⦃h(1)⦄=⦃1/2^(64)⦄", "(h(1),1)=(1/2^(64),1)"] {
        is_true(src, h, &[]);
    }
    for src in ["erf(10)∈⦃1⦄", "erf(10)∈[1,2]", "erf(10)∈[0,1]", "erf(10)∈ℤ", "⦃erf(10)⦄=⦃1⦄", "[0,erf(10)]=[0,1]", "(erf(10),1)=(1,1)", "(1,erf(10))∈⦃(x,y)∣x=y⦄"] {
        unsure(src, "", &[]);
    }
    for src in ["erf(10)∈[0,2]", "erf(10)∈(1/2,3/2)", "0.1+0.2∈⦃0.3⦄", "sqrt(2)*sqrt(2)∈ℤ", "(sin(1)^2+cos(1)^2,1)=(1,1)"] {
        is_true(src, "", &[]);
    }
    for src in ["erf(1)∈⦃1⦄", "erf(1)∈ℤ", "erf(10)∈[2,3]", "(erf(1),1)=(1,1)", "(sin(1)/10^(15),1)=(0,1)"] {
        is_false(src, "", &[]);
    }
    // 丸めた値のスライダー
    unsure("a^2∈⦃2⦄", "", &[("a", std::f64::consts::SQRT_2)]);
    is_true("a^2∈⦃0.09⦄", "", &[("a", 0.3)]);
}

/// 多項式の最大・最小は、端と導関数の根での値を式のまま比べる（f64 では 1 + 2⁻⁷⁰ が 1 になる）
#[test]
fn a_small_difference_in_extrema() {
    // t³ − 2t の [0, 1] での最小は t = √(2/3) で −(4/3)√(2/3) = −4√6/9
    for src in ["@max(t∈[0,1]) (t+t/2^(70))=1+1/2^(70)", "@max(t∈[0,1]) (t-t^2)=1/4", "@min(t∈[0,1]) (t^3-2t)=-4sqrt(6)/9", "@inf(t∈(0,1)) (1+t)=1", "@min(t,0,1) (1+t)=1", "@sup(t∈(0,1)) (t+t/2^(70))>1"] {
        is_true(src, "", &[]);
    }
    for src in ["@max(t∈[0,1]) (t+t/2^(70))=1", "@max(t∈[0,1]) (t-t^2+1/2^(70))=1/4", "@min(t∈[0,1]) (t^3-2t)=-4sqrt(6)/9+1/2^(70)", "@min(t∈[1,2]) (t^2/2^(60))=0", "@inf(t∈(0,1)) (1+t)<1"] {
        is_false(src, "", &[]);
    }
    // 多項式を、単調な関数・sin・cos・絶対値・整数乗に入れたもの。山の角が範囲に入るかは、π の倍数どうしの比べで決まる
    for src in [
        "@max(t∈[0,2pi]) sin(t)=1", "@min(t∈[0,2pi]) sin(t)=-1", "@max(t∈[0,1]) (2-3cos(pi t))=5", "@max(t∈[0,pi/2]) sin(t)=1", "@max(t∈[0,pi/3]) sin(t)=sqrt(3)/2",
        "@sup(t∈ℝ) atan(t)=pi/2", "@sup(t∈ℝ) tanh(t)=1", "@max(t∈ℝ) e^(-t^2)=1", "@max(t∈[-2,1]) abs(t)=2", "@max(t∈ℝ) sin(t)^2=1", "@sup(t∈[0,30]) tanh(t)<1",
    ] {
        is_true(src, "", &[]);
    }
    // 1 − tanh 30 ≈ 1.8×10⁻²⁶。[0, π/2 − 2⁻⁴⁰] での最大は cos(2⁻⁴⁰) ≈ 1 − 4×10⁻²⁵
    for src in ["@sup(t∈[0,30]) tanh(t)=1", "@max(t∈[0,pi/2-1/2^(40)]) sin(t)=1", "@max(t∈ℝ) (e^(-t^2)+1/2^(70))=1"] {
        is_false(src, "", &[]);
    }
    // 式の形から決められない最大（cos t = t の根での値）は、近いだけでは等しいと言わない
    // erf(10) = 1 − 2×10⁻⁴⁵ も、erf の高い精度の値が無いので、違うとまでは言えない
    for src in ["@max(t∈[0,2]) (sin(t)-t^2/2)=0.400488612113", "@max(t∈[0,1]) erf(10t)=1"] {
        let k = kind(src, "", &[]);
        assert!(k.contains("決められません"), "{src}: {k}");
    }
}

/// 場合分けに展開される値（集合までの距離・経験分布・極集合の支持関数）も、選ばれた場合の式で厳密に比べる
#[test]
fn a_small_difference_in_chosen_cases() {
    // (1, 1) から直線 x + y = 1 までは 1/√2。{1, 2, 4, 7} のうち 2 以下は 2 個。上半分の円板の (1, −5) への支持は x = 1 の角で 1
    let defs = "T=⦃(x,y)∣x>=0,y>=0,x+y<=1⦄\nL=[1,2,4,7]\nM=⦃(x,y)∣x^(2)+y^(2)<=1,y>=0⦄";
    for src in ["d((1,1),T)=1/2^(1/2)", "2∈⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=((1)/(2)))⦄", "(1,-5)∈{polar}(M)"] {
        is_true(src, defs, &[]);
    }
    for src in ["d((1,1),T)=1/2^(1/2)+1/2^(60)", "2∈⦃t∣(t∈ℝ)∧({ecdf}(L,t)>=((1)/(2)+1/2^(60)))⦄", "(1+1/2^(60),-5)∈{polar}(M)"] {
        is_false(src, defs, &[]);
    }
}

/// 厳密の道の ρ(A)² は、2 乗（前は 2 乗を落としていた）。ρ(A) = (5 + √5)/2 は t² − 5t + 5 = 0 の根
#[test]
fn a_power_of_the_spectral_radius() {
    let a = "A=⟦2,1;1,3⟧";
    for src in ["ρ(A)=(5+sqrt(5))/2", "ρ(A)^2-5ρ(A)+5=0", "ρ(A)^2=(15+5sqrt(5))/2", "@det(ρ(A)I-A)=0"] {
        is_true(src, a, &[]);
    }
    for src in ["ρ(A)^2=ρ(A)", "ρ(A)^2-5ρ(A)+5=1/2^(70)", "@det(ρ(A)^2 I-A)=0"] {
        is_false(src, a, &[]);
    }
}

/// 定数の関係: 成り立つ・成り立たない（D7）。左右の値を出す
#[test]
fn constant_relations() {
    let k = is_false("1=2", "", &[]);
    assert!(k.contains("左 1、右 2"), "{k}");
    is_true("1=1", "", &[]);
    is_true("1<2", "", &[]);
    is_true("2>=2", "", &[]);
    is_false("2<2", "", &[]);
    is_true("1≠2", "", &[]);
    is_false("1≠1", "", &[]);
    is_true("pi=4 atan(1)", "", &[]);
    // 丸めの誤差は許す（10⁻⁹ の相対）
    is_true("0.1+0.2=0.3", "", &[]);
    is_false("0.1+0.2=0.3001", "", &[]);
    // 差が丸めの許しの中でも、厳密に違えば偽（f64 では同じ値になる分数・10⁻¹² しか違わない値）
    let k = is_false("6004799503160661/2^54=1/3", "", &[]);
    assert!(k.contains("差 −1.85×10⁻¹⁷"), "{k}");
    is_true("6004799503160661/2^54<1/3", "", &[]);
    is_true("6004799503160661/2^54≠1/3", "", &[]);
    is_false("6004799503160661/2^54>=1/3", "", &[]);
    is_false("1+1/10^(12)=1", "", &[]);
    is_false("e^(pi sqrt(163))=640320^3+744", "", &[]);
    is_false("sqrt(10^(12)+1)=10^6", "", &[]);
    // 厳密に等しいもの
    is_true("sqrt(3+2 sqrt(2))=1+ sqrt(2)", "", &[]);
    is_true("1/3+1/6=1/2", "", &[]);
    is_true("cos(pi/5)=(1+ sqrt(5))/4", "", &[]);
    // 小数は、書いてある桁で終わる数（丸めた値なら ≈）
    let k = is_false("0.3333333333333=1/3", "", &[]);
    assert!(k.contains("丸めた値なら ≈"), "{k}");
    is_false("pi=3.141592654", "", &[]);
    is_false("pi=3.14159265358979", "", &[]);
    is_true("pi≠3.141592654", "", &[]);
    is_true("pi≈3.141592654", "", &[]);
    is_false("sqrt(2)=1.41421356237", "", &[]);
    is_false("1=1.0000000001", "", &[]);
    is_true("1/8=0.125", "", &[]);
    is_true("0.1*3=0.3", "", &[]);
    is_true("2.5^2=6.25", "", &[]);
    is_true("sqrt(0.25)=0.5", "", &[]);
    is_false("sqrt(0.25)=0.50000000001", "", &[]);
    // 数値で求めた積分の値は、小数を書いた行でも、桁のとおりの数とは読まない
    let k = kind("@int(x,0,1) exp(-x^2)*0.5=@int(x,0,1) exp(-x^2)/2", "", &[]);
    assert!(!k.contains("（偽）"), "{k}");
    // 複素数の値どうし（オイラーの等式）
    is_true("e^(i pi)=-1", "", &[]);
    // 鎖・カンマの並び: 何番目の関係かと左右の値（有効数字 4 桁で切って「…」。2026-12-17 に利用者が決めた）
    let k = is_false("@lim(x,0,1) x^(x)=1, e^(-1)=1", "", &[]);
    assert!(k.contains("2 つ目の = が成り立ちません（左 0.3678…、右 1）"), "{k}");
    let k = is_false("1=1=2", "", &[]);
    assert!(k.contains("2 つ目の = が成り立ちません（左 1、右 2）"), "{k}");
    // 左右が 4 桁で同じなら、桁を増やして違いを見せる
    let k = is_false("pi=3.14159", "", &[]);
    assert!(k.contains("左 3.14159…、右 3.14159）"), "{k}");
    // 負の数・∞
    let k = is_false("-0.5=-1/3", "", &[]);
    assert!(k.contains("左 −0.5、右 −0.3333…"), "{k}");
    let k = is_false("@lim(x,0,-1) ((1)/(x))=∞", "", &[]);
    assert!(k.contains("左 −∞、右 ∞"), "{k}");
}

/// 極限の ±∞ は ±∞ と等しい（898・899・900）
#[test]
fn limits_as_claims() {
    // \lim_{x\to-0}\frac1x=-\infty
    is_true("@lim(x,0,-1) ((1)/(x))=-∞", "", &[]);
    is_true("@lim(x,0,1) ((1)/(x))=∞", "", &[]);
    // 898・899: \lim_{x\to+0}x\ln x=0,\quad\lim_{x\to-0}\frac1x=-\infty
    is_true("@lim(x,0,1) x ln x=0, @lim(x,0,-1) ((1)/(x))=-∞", "", &[]);
    // 900: 2 つの主張を連立方程式として解いて「解がありません」と言っていた
    is_true("@lim(x,0,1) x^(x)=1, @lim(x,1,-1) (1-x)^(2)=0", "", &[]);
    // 901 の形（↘↗ の読みは RD7）
    is_true("@lim(x,0,1) ((sin(x))/(x))=1, @lim(x,0,-1) e^(1/x)=0", "", &[]);
}

/// 決めていない名前は「スライダーを追加」「定義を追加」の誤り。足した後は、その値での真偽と「（a = 1 のとき）」（902・903・923・455）
#[test]
fn names_and_parameters() {
    // 923: \frac{a}{b} = a / b = a \div b = a b^{-1}
    // 文字の恒等式なので、a・b の値を決めなくても、どの値でもと言える
    let k = kind("((a)/(b))=a/b=a/b=ab^(-1)", "", &[]);
    assert!(k.starts_with("成り立つ（真）") && k.contains("どの"), "{k}");
    // 恒等式でない等式の文字は、今までどおり値を聞く
    let e = compiled("((a)/(b))=3", "", &[]).map(|_| ()).unwrap_err();
    assert!(e.starts_with("変数 'a' はここでは使えません"), "{e}");
    let k = kind("((a)/(b))=a/b=a/b=ab^(-1)", "", &[("a", 1.0), ("b", 1.0)]);
    assert!(k.starts_with("成り立つ（真）") && k.contains("a = 1、b = 1 のとき"), "{k}");
    // 902: 未定義の f と a。道具が f(x) = x と a = 1 を足した後
    let src = "@lim(x,a,1) f(x)= @lim(x,a,1) f(x)= @lim(x,a,1) f(x)";
    assert!(compiled(src, "", &[]).is_err());
    let k = kind(src, "f(x)=x", &[("a", 1.0)]);
    assert!(k.starts_with("成り立つ（真）") && k.contains("（a = 1 のとき）"), "{k}");
    // 903
    is_true("@lim(x,a,1) f(x)= @lim(x,a,-1) f(x)", "f(x)=x", &[("a", 1.0)]);
    let k = is_false("@lim(x,a,1) f(x)= @lim(x,a,-1) f(x)", "f(x)=floor(x)", &[("a", 1.0)]);
    assert!(k.contains("左 1、右 0") && k.contains("（a = 1 のとき）"), "{k}");
    // 455: \sum_{k=1}^{n} k \cdot k! = (n + 1)! - 1
    for n in [1.0, 3.0, 7.0] {
        let k = kind("@sum(k,1,n) k*k!=(n+1)!-1", "", &[("n", n)]);
        assert!(k.starts_with("成り立つ（真）") && k.contains(&format!("（n = {n} のとき）")), "{k}");
    }
    // 定義した関数の値
    is_true("f(2)=4", "f(x)=x^2", &[]);
    is_false("f(2)=5", "f(x)=x^2", &[]);
}

/// ≈・≒ の許す差は、書いた小数の最後の桁の半分（D9）。小数が無ければ相対 10⁻³
#[test]
fn approximately_equal() {
    is_true("pi≒3.14", "", &[]);
    is_true("pi≈3.14", "", &[]);
    let k = is_false("pi≒3.15", "", &[]);
    assert!(k.contains("許す差 0.005"), "{k}");
    // 935 の後半: \pi \fallingdotseq 3.14 \approx 3.14159（3.14 と 3.14159 は、粗いほうの桁の半分で比べる）
    is_true("pi≒3.14≈3.14159", "", &[]);
    is_true("sqrt(2)≈1.41421356", "", &[]);
    is_true("sqrt(2)≈1.41", "", &[]);
    is_false("sqrt(2)≈1.42", "", &[]);
    // 小数が無ければ相対 10⁻³
    is_true("pi≈355/113", "", &[]);
    is_true("pi≈22/7", "", &[]);
    is_false("pi≈3", "", &[]);
    is_true("e≈2.718", "", &[]);
    // 座標を使う ≈ は誤り
    let e = compiled("y≈x^2, x≈1", "", &[]).map(|_| ()).unwrap_err();
    assert!(e.contains("≈ は"), "{e}");
}

/// 座標を使う恒等式の並び（D8）: 両辺が実数で定義される所の共通部分を塗る（916・924・929・931）
#[test]
fn identity_rows_fill_their_domain() {
    // 931: e^x = \exp(x) = \mathrm{e}^x。連立方程式の点（1 個）と言っていた
    for (src, names, values) in [
        ("e^(x)= exp (x)=e^(x)", "", vec![]),
        // 924: \sqrt[n]{x} = x^{\frac{1}{n}} = x^{1/n}（n = 1）
        ("surd(x,n)=x^(((1)/(n)))=x^(1/n)", "n", vec![1.0, 0.0]),
        // 916: 不定積分の書き方の揺れ
        ("@int(x)(((1)/(1+x^(2)))) = @int(x)(((1)/(1+x^(2)))) = @int(x)(((1)/(1+x^(2))))", "", vec![]),
        // 4 本以上の等式（「等式が多すぎます」と言っていた）と、式だけの項目
        ("sin(x)=sin(x), cos(x)=cos(x), tan(x)=tan(x), x^2=x*x, abs(x)", "", vec![]),
    ] {
        let o = draw(src, "", 5.0, names, &values);
        assert!(o.kind.contains("恒等式") && !o.curve && o.tris > 1000, "{src}: {} {}", o.kind, o.tris);
    }
    // 929: \cos^{-1}(x) = \arccos(x),\ \tan^{-1}(x) = \arctan(x) は |x| ≤ 1 の帯
    let o = draw("arccos (x)= arccos (x), arctan (x)= arctan (x)", "", 3.0, "", &[]);
    assert!(o.kind.contains("恒等式") && o.tris > 500, "{} {}", o.kind, o.tris);
    assert!(o.verts.iter().all(|p| p[0].abs() <= 1.0 + 1e-4), "帯の外");
    assert!(o.verts.iter().any(|p| p[0] < -0.999) && o.verts.iter().any(|p| p[0] > 0.999) && o.verts.iter().any(|p| p[1].abs() > 2.9), "帯の全体");
    // √x = √x = |√x| は x ≥ 0
    let o = draw("sqrt(x)=sqrt(x)=abs(sqrt(x))", "", 3.0, "", &[]);
    assert!(o.kind.contains("恒等式") && o.verts.iter().all(|p| p[0] >= -1e-4) && o.verts.iter().any(|p| p[0] > 2.9), "{}", o.kind);
    // 式だけの項目は説明に
    let o = draw("x^2=x*x=x x, x^3", "", 3.0, "", &[]);
    assert!(o.kind.contains("恒等式") && o.kind.contains("2 つ目は式だけ"), "{}", o.kind);
    // 恒等式と成り立たない定数の関係: 偽
    let o = draw("x^2=x*x, 1=2", "", 3.0, "", &[]);
    assert!(o.kind.starts_with("成り立たない（偽）") && o.tris == 0, "{}", o.kind);
    // 3D 表示では塗らない（立体で箱を埋めない）
    set_flat_view(false);
    let k = kind("e^(x)= exp (x)=e^(x)", "", &[]);
    assert!(k.contains("恒等式") && k.contains("2D"), "{k}");
}

/// 恒等式でない等式が混じれば、恒等式の関係だけを除いて今の道（D8）
#[test]
fn identities_are_dropped_from_systems() {
    // x² = x·x = 1 は x = ±1 の 2 本の線と、説明「恒等式: x^2 = x*x」
    let o = draw("x^2=x*x=1", "", 3.0, "", &[]);
    assert!(o.curve && o.kind.contains("恒等式: x^2 = x*x"), "{}", o.kind);
    assert!(o.verts.len() > 4 && o.verts.iter().all(|p| (p[0].abs() - 1.0).abs() < 1e-4), "{:?}", &o.verts[..o.verts.len().min(6)]);
    assert!(o.verts.iter().any(|p| p[0] > 0.0) && o.verts.iter().any(|p| p[0] < 0.0));
    // 恒等式の関係が鎖の真ん中なら、両側の関係はそのまま（y = x と x = 1/2 の交点）
    let o = draw("y=x, x+0=x, 2x=1", "", 3.0, "", &[]);
    assert!(o.kind.contains("恒等式: x+0 = x"), "{}", o.kind);
}

/// 今までの行は変わらない: 連立方程式・パラメータの定義・座標を使う関係 1 つ・常微分方程式の初期条件・点の所属・定義の行
#[test]
fn other_rows_are_unchanged() {
    set_flat_view(false);
    // 連立方程式の点（交点 2 個）
    let (p, k) = compiled("x^2+y^2=1, y=x", "", &[]).unwrap();
    assert!(matches!(p, Plot::System { .. }) && !k.contains("恒等式"), "{k}");
    // 座標を使う関係が 1 つだけの行（#925 の恒等式も今までの道で描く）
    for src in ["x^2+y^2=1", "e^(x)= exp (x)", "x<=x", "x≠1", "y(0)=1"] {
        let k = compiled(src, "", &[]).unwrap().1;
        assert!(!k.contains("成り立") && !k.contains("恒等式（"), "{src}: {k}");
    }
    // パラメータの定義・1 行に並べた 2 つの定義（core/src/many_definitions.rs）
    assert!(matches!(compiled("a=2", "", &[]).unwrap().0, Plot::Param { .. }));
    let k = compiled("a=2, b=3", "", &[]).unwrap().1;
    assert!(k.contains("a・b の定義"), "{k}");
    // 常微分方程式と初期条件
    let k = compiled("y' = y, y(0) = 1", "", &[]).unwrap().1;
    assert!(k.contains("常微分方程式"), "{k}");
    // 関数の定義の行
    let k = compiled("f(x)=x^2", "f(x)=x^2", &[]).unwrap().1;
    assert!(!k.contains("成り立"), "{k}");
    // 座標の不等式の並び・3D の連立
    for src in ["0<=x<=1, 0<=y<=x", "x=y=z", "x=1, y=2, z=3", "x^2+y^2+z^2=1, x+y+z=0"] {
        let k = compiled(src, "", &[]).unwrap().1;
        assert!(!k.contains("成り立") && !k.contains("恒等式"), "{src}: {k}");
    }
    // 点の所属（AB2c）は今までの道
    let k = compiled("A ∈C", "C= ⦃(x,y)∣x^(2)+y^(2)=1⦄\nA=(1,0)", &[]).unwrap().1;
    assert_eq!(k, "成り立つ（真）");
}

/// 2D 表示（主張の行の恒等式の塗りは 2D 表示だけ）。`plot` が平らかを決めるので、`compile_with` だけで見るテストは 3D に戻す
#[test]
fn flat_view_is_reset_by_plot() {
    let o = draw("1=1", "", 3.0, "", &[]);
    assert!(o.kind.starts_with("成り立つ（真）") && o.tris == 0 && o.verts.is_empty(), "{}", o.kind);
}
