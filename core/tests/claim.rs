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
