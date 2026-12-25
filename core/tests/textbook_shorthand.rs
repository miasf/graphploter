//! 教科書の短い書き方（文書 42 の ST10）: 作用素 $T\sin$、主値の $\operatorname{Log}$、$H_f$・$J_f$、名前どうしの等式、$A\perp B$、$\{v\mid Bv=0\}$。
//! 答えは手計算。短い書き方は、定義のままの行と対で同じ答えになることを見る。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = match p.split_once('=').filter(|(n, _)| n.trim().chars().all(char::is_alphanumeric)).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c, row)
}

fn read(text: &str) -> Result<String, String> {
    let (c, row) = ctx(text);
    c.read(&row)
}

#[track_caller]
fn truths(rows: &[(&str, bool)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| {
            let got = read(row);
            let ok = got.as_ref().is_ok_and(|k| k.contains(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }));
            (!ok).then(|| format!("{row}\n    答え {want}、判定 {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[track_caller]
fn says(rows: &[(&str, &[&str])]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, words)| {
            let got = read(row);
            (!got.as_ref().is_ok_and(|k| words.iter().all(|w| k.contains(w)))).then(|| format!("{row}\n    要る文 {words:?}、答え {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 行の値（z の高さの面の、z）
#[track_caller]
fn value(text: &str) -> f64 {
    let (c, row) = ctx(text);
    f64::from(c.mesh(&row).values()[5])
}

// ---------------------------------------------------------------------------
// 作用素
// ---------------------------------------------------------------------------

const V: &str = "Tf(x)= @int(t,0,x)(f(t))";

/// ∫₀ˣ sin = 1 − cos x、もう一度積分すると x − sin x
#[test]
fn operators_take_function_names() {
    let r = |t: &str| format!("{V} ; {t}");
    let rows = [
        (r("T sin (x)=1-cos(x)"), true),
        (r("T sin (x)=cos(x)"), false),
        (r("T( sin )(x)=1-cos(x)"), true),
        (r("TT sin (x)=x-sin(x)"), true),
        (r("TT sin (x)=x+sin(x)"), false),
        (r("T^(2) sin (x)=x-sin(x)"), true),
        (r("(T sin )(x)=1-cos(x)"), true),
        (r("(T cos )(x)=1-cos(x)"), false),
        // 掛ける作用素 (Mf)(x) = x f(x)
        ("Mf(x)=xf(x) ; M cos (x)=xcos(x)".into(), true),
        ("Mf(x)=xf(x) ; M cos (x)=cos(x)".into(), false),
        ("Df(x)=f'(x) ; D sin (x)=cos(x)".into(), true),
        ("Df(x)=f'(x) ; D sin (x)=sin(x)".into(), false),
        ("Df(x)=f'(x) ; D^(2) sin (x)=-sin(x)".into(), true),
        ("Sf(x)=f(x+1) ; g(x)=x^(2) ; SSg(x)=(x+2)^(2)".into(), true),
        ("Sf(x)=f(x+1) ; g(x)=x^(2) ; SSg(x)=(x+1)^(2)".into(), false),
        ("Mg(s)=sg(s) ; f(x)=x^(2) ; Mf(3)=27".into(), true),
        ("Mg(s)=sg(s) ; f(x)=x^(2) ; MMf(3)=27".into(), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
    assert!((value(&r("T sin (pi)")) - 2.0).abs() < 1e-5);
    // 関数だけの行は、そのグラフ
    assert!(read(&r("T sin")).unwrap().contains("y = f(x"), "{:?}", read(&r("T sin")));
    // 定義のままの書き方と同じ
    assert_eq!(read(&r("T sin")).unwrap(), read("T(f)(x)= @int(t,0,x)(f(t)) ; y=T(sin)(x)").unwrap());
}

/// 積 T·f のまま: スライダーの T、右辺に f の無い行
#[test]
fn products_stay_products() {
    assert!((value("T=2 ; f(x)=x+1 ; Tf(3)") - 8.0).abs() < 1e-6);
}

// ---------------------------------------------------------------------------
// 主値の対数
// ---------------------------------------------------------------------------

#[test]
fn principal_logarithm() {
    truths(&[
        ("{Log} (-1)=i pi", true),
        ("{Log} (-1)=-i pi", false),
        ("{Log} (-1)=0", false),
        ("{Log} (i)=i pi/2", true),
        ("{Log} (-i)=i 3pi/2", false),
        ("{Log} (-i)=-i pi/2", true),
        ("{Log} (-2)=ln(2)+i pi", true),
        ("{Log} (1)=2i pi", false),
        // 切れ目をまたぐと、和にならない
        ("{Log} (zw)= {Log} z+ {Log} w", false),
        ("{Log} (z^(2))=2 {Log} z", false),
        ("{Log} (2z)=ln(2)+ {Log} z+1", false),
    ]);
    // 真とは言い切らない
    let k = read("e^( {Log} z)=z").unwrap();
    assert!(!k.contains("（偽）"), "{k}");
    // 反例の 1 組を、値で確かめる: z = w = −1 なら左 0、右 2πi
    truths(&[("{Log} ((-1)(-1))=0", true), ("{Log} (-1)+ {Log} (-1)=2i pi", true)]);
}

/// 自分で決めた Log は、その定義
#[test]
fn own_log_wins() {
    truths(&[("{Log} (x)=x+1 ; {Log} (2)=3", true), ("{Log} (x)=x+1 ; {Log} (2)=ln(2)", false)]);
}

// ---------------------------------------------------------------------------
// ヘッセ行列・ヤコビ行列
// ---------------------------------------------------------------------------

/// f = x²y + y³: ∂xx = 2y、∂xy = 2x、∂yy = 6y
#[test]
fn hessian_of_a_function() {
    let f = "f(x,y)=x^(2)y+y^(3)";
    let r = |t: &str| format!("{f} ; {t}");
    let rows = [
        (r("H_(f)(1,2)= ⟦4,2;2,12⟧"), true),
        (r("H_(f)(1,2)= ⟦4,2;2,13⟧"), false),
        (r("H_(f)(0,0)= ⟦0,0;0,0⟧"), true),
        (r("H_(f)(0,1)= ⟦0,0;0,0⟧"), false),
        (r("@det H_(f)(1,2)=44"), true),
        (r("@det H_(f)(1,2)=48"), false),
        (r("J_(f)(1,2)= ⟦4,13⟧"), true),
        (r("J_(f)(1,2)= ⟦4,12⟧"), false),
        // 文字の名前を替える・3 変数
        ("g(u,v)=u^(2)v ; H_(g)(1,2)= ⟦4,2;2,0⟧".into(), true),
        ("g(u,v)=u^(2)v ; H_(g)(1,2)= ⟦4,2;2,1⟧".into(), false),
        ("g(x,y,z)=xyz ; H_(g)(1,2,3)= ⟦0,3,2;3,0,1;2,1,0⟧".into(), true),
        ("g(x,y,z)=xyz ; H_(g)(1,2,3)= ⟦0,3,2;3,0,1;2,1,1⟧".into(), false),
        // H の行があれば、その定義
        ("f(x,y)=xy ; H=⟦1,2;3,4⟧ ; @det H=-2".into(), true),
        ("f(x,y)=xy ; H=⟦1,2;3,4⟧ ; @det H=1".into(), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
    // ベクトル値の関数には無い
    assert!(read("F(x,y)=(xy,x) ; H_(F)(1,2)").unwrap_err().contains("ヘッセ行列はありません"));
    // 点の成分の数
    assert!(read(&r("H_(f)(1,2,3)")).unwrap_err().contains("2 個"));
}

// ---------------------------------------------------------------------------
// 名前どうしの等式
// ---------------------------------------------------------------------------

#[test]
fn laws_of_named_functions() {
    let w = "w(u,v)=u_1v_2-u_2v_1";
    let rows = [
        (format!("{w} ; w(u,v)=-w(v,u)"), true),
        (format!("{w} ; w(u,v)=w(v,u)"), false),
        (format!("{w} ; w(u,u)=0"), true),
        (format!("{w} ; w(u,v)=0"), false),
        (format!("{w} ; w(p,q)=-w(q,p)"), true),
        (format!("{w} ; w(p,q)=w(-p,q)"), false),
        ("b(p,q)=p_1q_1+2p_2q_2+3p_3q_3 ; b(p,q)=b(q,p)".into(), true),
        ("b(p,q)=p_1q_1+2p_2q_3 ; b(p,q)=b(q,p)".into(), false),
        // 数の引数は、その関数の行の文字で
        ("d(s,t)=s-t ; d(s,t)=-d(t,s)".into(), true),
        ("d(s,t)=s-t ; d(s,t)=d(t,s)".into(), false),
        ("d(s,t)=(s-t)^(2) ; d(s,t)=d(t,s)".into(), true),
        // 定義のままの行（対）
        (format!("{w} ; @forall(u∈ℝ^(2)) @forall(v∈ℝ^(2)) w(u,v)=-w(v,u)"), true),
        (format!("{w} ; @forall(u∈ℝ^(2)) @forall(v∈ℝ^(2)) w(u,v)=w(v,u)"), false),
        // 値の決まったベクトル
        (format!("{w} ; p=(1,2) ; q=(3,5) ; w(p,q)=-1"), true),
        (format!("{w} ; p=(1,2) ; q=(3,5) ; w(p,q)=1"), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
    assert!(read(&format!("{w} ; w(u,v)=-w(v,u)")).unwrap().contains("ℝ²"), "読んだ範囲を書く");
    // 次元の決まらない内積だけの式は、断って理由を言う
    let e = read("b(p,q)=@dot(p,q) ; b(p,q)=b(q,p)").unwrap_err();
    assert!(e.contains("何次元"), "{e}");
}

#[test]
fn compositions_of_functions() {
    truths(&[
        ("f(x)=2x ; g(x)=3x ; f∘g=g∘f", true),
        ("f(x)=x^(2) ; g(x)=x+1 ; f∘g=g∘f", false),
        ("f(s)=s+4 ; g(t)=t-1 ; f∘g=g∘f", true),
        ("f(s)=2s+4 ; g(t)=t-1 ; f∘g=g∘f", false),
        ("f(x)=x+x ; g(x)=2x ; f=g", true),
        ("f(x)=x+x ; g(x)=2x+1 ; f=g", false),
        // 平面の写像: 入れかえと、2 倍・折り返し
        ("f(x,y)=(y,x) ; g(x,y)=(2x,2y) ; f∘g=g∘f", true),
        ("f(x,y)=(y,x) ; g(x,y)=(x,-y) ; f∘g=g∘f", false),
        // 宣言した集合の上だけで比べる: {1, 2} の上では 3−x は入れかえ、2 回で元に戻る
        ("X=(⦃1,2⦄) ; f:X→X ; f(x)=3-x ; g(x)=x ; f∘f=g", true),
        ("X=(⦃1,2⦄) ; f:X→X ; f(x)=3-x ; g(x)=x ; f=g", false),
        ("f(x)=x^(2) ; g(x)=x+1 ; f∘g≠g∘f", true),
        ("f(x)=x^(2) ; g(x)=x+1 ; @forall(x∈ℝ) f(g(x))=g(f(x))", false),
    ]);
}

/// 今までの読みのまま: 座標の文字の等式は曲線、新しい名前は定義
#[test]
fn curves_and_definitions_stay() {
    for text in ["b(x,y)=xy ; b(x,y)=b(y,x)", "f(x)=x^(2) ; g(x)=x+1 ; f(g(x))=g(f(x))"] {
        let k = read(text).unwrap();
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{text}: {k}");
    }
    // 数の文字 1 つの等式は、解く方程式（真偽にしない）
    for text in ["f(t)=t^(2) ; g(t)=t+2 ; f(t)=g(t)", "f(t)=t^(2)-2 ; f(t)=0", "f(k)=k+1 ; f(k)=3"] {
        assert!(!format!("{:?}", read(text)).contains("（偽）"), "{text}");
    }
    assert!((value("f(x)=2x ; g(x)=x+3 ; h=f∘g ; h(2)") - 10.0).abs() < 1e-6);
}

// ---------------------------------------------------------------------------
// 直交する部分空間
// ---------------------------------------------------------------------------

#[test]
fn perpendicular_subspaces() {
    let floor = "A= ⦃x∣(x∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(x_3=0)⦄";
    let up = "B= ⦃(0,0,t)∣t∈ℝ⦄";
    let lean = "B= ⦃(t,0,t)∣t∈ℝ⦄";
    let rows = [
        (format!("{floor} ; {up} ; A⟂B"), true),
        (format!("{floor} ; {lean} ; A⟂B"), false),
        (format!("{floor} ; {up} ; B⟂A"), true),
        (format!("{floor} ; {lean} ; B⟂A"), false),
        (format!("{floor} ; {up} ; B=A^(⟂)"), true),
        (format!("{floor} ; {lean} ; B=A^(⟂)"), false),
        // 定義のままの行（対）
        (format!("{floor} ; {up} ; @forall(a∈A) @forall(b∈B) @dot(a,b)=0"), true),
        (format!("{floor} ; {lean} ; @forall(a∈A) @forall(b∈B) @dot(a,b)=0"), false),
        // 同じ文字を何度も・2 つの文字で動かす
        ("P= ⦃(x,y,z)∣x+y+z=0⦄ ; L= ⦃(t,t,t)∣t∈ℝ⦄ ; P⟂L".into(), true),
        ("P= ⦃(x,y,z)∣x+y+z=0⦄ ; L= ⦃(t,t,2t)∣t∈ℝ⦄ ; P⟂L".into(), false),
        ("P= ⦃(s,t,s-t)∣s,t∈ℝ⦄ ; L= ⦃(t,-t,-t)∣t∈ℝ⦄ ; P⟂L".into(), true),
        ("P= ⦃(s,t,s-t)∣s,t∈ℝ⦄ ; L= ⦃(t,t,t)∣t∈ℝ⦄ ; P⟂L".into(), false),
        // 平面の中の 2 本の直線
        ("L=@span((1,2)) ; M=@span((-2,1)) ; L⟂M".into(), true),
        ("L=@span((1,2)) ; M=@span((2,1)) ; L⟂M".into(), false),
        ("L= ⦃(x,y)∣y=2x⦄ ; M= ⦃(x,y)∣x+2y=0⦄ ; L⟂M".into(), true),
        ("L= ⦃(x,y)∣y=2x⦄ ; M= ⦃(x,y)∣x-2y=0⦄ ; L⟂M".into(), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
    let k = read(&format!("{floor} ; {lean} ; A⟂B")).unwrap();
    assert!(k.contains("反例") && k.contains("(1, 0, 1)"), "{k}");
    // 直線 1 本ずつの直交は、直交補空間とは限らない
    let k = read("L=@span((1,0,0)) ; M=@span((0,1,0)) ; L⟂M").unwrap();
    assert!(k.contains("（真）"), "{k}");
    // 原点を通らない
    let e = read("P= ⦃(x,y)∣x+y=1⦄ ; Q=@span((1,1)) ; P⟂Q");
    assert!(e.is_err(), "{e:?}");
}

// ---------------------------------------------------------------------------
// Bv = 0 の集合
// ---------------------------------------------------------------------------

#[test]
fn null_sets_are_kernels() {
    let set = "⦃v∣(v∈[-∞,∞]×[-∞,∞])∧(Bv=0)⦄";
    let space = "⦃v∣(v∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(Bv=0)⦄";
    for (b, row, words) in [
        ("B= ⟦0,0;0,0⟧", set, &["ℝ²", "2 次元"][..]),
        ("B= ⟦1,0;0,0⟧", set, &["(0, 1)", "1 次元。直線"]),
        ("B= ⟦1,2;3,4⟧", set, &["{0}"]),
        ("B= ⟦1,2;2,4⟧", set, &["(2, −1)"]),
        ("B= ⟦0.1,0.3;0.3,0.9⟧", set, &["(3, −1)", "小数"]),
        ("B= ⟦1,2,3⟧", space, &["2 次元"]),
        ("k=2 ; B= ⟦1,k;2,4⟧", set, &["(2, −1)", "k = 2"]),
        ("k=3 ; B= ⟦1,k;2,4⟧", set, &["{0}", "k = 3"]),
    ] {
        says(&[(&format!("{b} ; {row}"), words)]);
        // ker B と同じ答え
        let (a, b) = (read(&format!("{b} ; {row}")).unwrap(), read(&format!("{b} ; @ker B")).unwrap());
        assert!(a.starts_with(&b), "{a}\n{b}");
    }
    // 大きさの合わない行列・別の条件は、この読みにしない
    assert!(!read(&format!("B= ⟦1,2,3⟧ ; {set}")).unwrap_or_default().contains("ker"));
    assert!(!read("B= ⟦1,0;0,1⟧ ; ⦃v∣(v∈[-∞,∞]×[-∞,∞])∧(Bv=v)⦄").unwrap_or_default().contains("ker"));
}

/// 範囲を書かない ∃b は、同じ ℤ/12ℤ の中（単元は 12 と互いに素な 1, 5, 7, 11）
#[test]
fn units_without_a_range() {
    let u = "U= ⦃a∣(a∈ℤ/12ℤ)∧(@exists(b) ab=1)⦄";
    let z = "U= ⦃a∣(a∈ℤ/6ℤ)∧(@exists(b) ab=1)⦄";
    let rows = [
        (format!("{u} ; ⦃1,5,7,11⦄=U"), true),
        (format!("{u} ; ⦃1,5,7⦄=U"), false),
        (format!("{u} ; 5∈U"), true),
        (format!("{u} ; 3∈U"), false),
        (format!("{z} ; ⦃1,5⦄=U"), true),
        (format!("{z} ; ⦃1,2,5⦄=U"), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
}

// ---------------------------------------------------------------------------
// 上半平面の像
// ---------------------------------------------------------------------------

/// (z − i)/(z + i) は、上半平面を単位円板の内側に写す（|z − i| < |z + i| ⇔ Im z > 0）。i ↦ 0、2i ↦ 1/3、0 ↦ −1（境目）、−2i ↦ 3
#[test]
fn half_plane_goes_to_the_disc() {
    let s = Sets::new().set("line=true").def("f(z)=((z-i)/(z+i))").def("H= ⦃z∣Im z>0⦄");
    let shape = s.shape("f(H)");
    let all: Vec<f32> = s.mesh("f(H)").positions();
    let far = all.chunks_exact(3).map(|p| (f64::from(p[0]).powi(2) + f64::from(p[1]).powi(2)).sqrt()).filter(|r| r.is_finite()).fold(0.0, f64::max);
    assert!(far < 1.02, "円板の外の点: {far}");
    assert!(shape.triangles == 0 || (shape.area - std::f64::consts::PI).abs() < 0.2, "{shape:?}");
    s.member("f(H)", &["0", "1/3", "(1/2)i"], &["3", "-1", "2i"]);
    s.member("H", &["i", "3+2i"], &["-i", "2"]);
    // 台を書いた行（対）
    let t = Sets::new().set("line=true").def("f(z)=((z-i)/(z+i))").def("H= ⦃z∣(z∈ℂ)∧(Im z>0)⦄");
    t.member("f(H)", &["0", "1/3", "(1/2)i"], &["3", "-1", "2i"]);
    assert_eq!(s.read("f(H)"), t.read("f(H)"));
}

/// 微分で決めた関数 g(x) = (d/dx) f(x) の、値と、もう 1 回の微分（f = x³ なら g(2) = 12・g'(2) = 12、f = x²y + y³ の勾配の J_g は H_f）
#[test]
fn functions_defined_by_a_derivative() {
    let g = "f(x)=x^(3) ; g(x)=@diff(x)(f(x))";
    let v = "f(x,y)=x^(2)y+y^(3) ; g(x,y)=(@diff(x)(f(x,y)),@diff(y)(f(x,y)))";
    let rows = [
        (format!("{g} ; g(1)=3"), true),
        (format!("{g} ; g(1)=4"), false),
        (format!("{g} ; g'(2)=12"), true),
        (format!("{g} ; g'(2)=0"), false),
        (format!("{v} ; J_(g)(1,2)= ⟦4,2;2,12⟧"), true),
        (format!("{v} ; J_(g)(1,2)= ⟦4,2;2,13⟧"), false),
    ];
    truths(&rows.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
}

/// 対角行列 `A = {diag}(1, −1)` は、行列の括弧が無くても行列の定義（前は A を使う行がどれも「A はここでは使えません」だった）
#[test]
fn diagonal_matrices_are_definitions() {
    for (def, row, want) in [
        ("A={diag}(1,-1)", "A^(2)=I", true),
        ("A={diag}(1,-1)", "A=I", false),
        ("A={diag}(1,-1)", "A^(T)=A", true),
        ("A=2{diag}(1,-1)", "A^(2)=4I", true),
        ("A={diag}(1,-1)", "A⟦1;2⟧=⟦1;-2⟧", true),
        ("A={diag}(1,-1)", "A⟦1;2⟧=⟦1;2⟧", false),
    ] {
        let kind = sets::Sets::new().set("line=true").def(def).read(row).unwrap_or_else(|e| panic!("{def} の下の {row}: {e}"));
        assert!(kind.contains(if want { "（真）" } else { "（偽）" }), "{def} の下の {row}: {kind}");
    }
}
