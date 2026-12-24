//! 値としての ∧・∨・⊕・¬（文書 32 の BA1）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`
#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, P3};

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

/// 新しい行・保存した行のどちらでも、この値（NaN は値なし）
#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let kind = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        let v = c.mesh(&row).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{kind}）"));
        assert!((got - want).abs() < 1e-9 || got.is_nan() && want.is_nan(), "{text} = {got}（答え {want}）");
    }
}

/// 点の行（種類の文に「0・1 の値」）
#[track_caller]
fn points(text: &str, want: &[P3]) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let s = c.shape(&row);
        assert!(s.kind.contains("0・1 の値"), "{text}: {}", s.kind);
        assert!(same_points(&s.points, want) && s.solid == 0.0 && s.area == 0.0, "{text}: {:?}", s.points);
    }
}

/// 値の行 z = …: 1 の点（●）と 0 の点（○）
#[track_caller]
fn heights(text: &str, ones: &[P3], zeros: &[P3]) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let s = c.shape(&row);
        assert!(same_points(&s.marks, ones) && same_points(&s.holes, zeros), "{text}: ● {:?} ○ {:?}（{}）", s.marks, s.holes, s.kind);
    }
}

#[track_caller]
fn kind(text: &str) -> String {
    let (c, row) = rows(text, true);
    c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

#[track_caller]
fn truth(text: &str, want: bool) {
    let k = kind(text);
    assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{text}: {k}");
}

const O: P3 = [0.0, 0.0, 0.0];
const X: P3 = [1.0, 0.0, 0.0];
const Y: P3 = [0.0, 1.0, 0.0];
const XY: P3 = [1.0, 1.0, 0.0];

/// 1 章の 36 番の再発を防ぐ: ∂f/∂x が黙って 0 の平面になっていた（答えは y）
#[test]
fn derivative_is_not_a_zero_plane() {
    for row in ["@diff(x) f", "z= @diff(x) f", "@diff(x) f(x,y)", "D_(x) f", "z=f(0,y)⊕f(1,y)", "z=f(x,y)⊕f(x⊕1,y)"] {
        heights(&format!("f(x,y)=x∧y ; {row}"), &[Y, XY], &[O, X]);
    }
    // 差分で読んだことを言う。数の関数の微分は今までどおり
    assert!(kind("f(x,y)=x∧y ; z= @diff(x) f").contains("ブール微分"));
    let k = kind("f(x,y)=x*y ; z= @diff(x) f(x,y)");
    assert!(!k.contains("ブール") && !k.contains("0・1"), "{k}");
    // 0・1 の値とほかの式を混ぜた式・読めない定義は、0 にせず誤り
    error("f(x,y)=x∧y ; z= @diff(x) (2f(x,y))", "混ぜては微分できません");
    error("f(x,y)=x∧>y ; z= @diff(x) f", "読めない");
}

#[test]
fn values_of_a_function() {
    let f = "f(x,y,z)=(x∧¬y)∨z";
    for (k, want) in [0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0].into_iter().enumerate() {
        value(&format!("{f} ; f({},{},{})", k >> 2 & 1, k >> 1 & 1, k & 1), want);
    }
    // ∂f/∂x = ¬y∧¬z、∂f/∂z = ¬x∨y、D_xD_y f = ¬z（y・z の 4 通り）
    for (y, z) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        value(&format!("{f} ; f_(x)(0,{y},{z})"), f64::from(u8::from(y == 0 && z == 0)));
        value(&format!("{f} ; f(0,0,{z})⊕f(0,1,{z})⊕f(1,0,{z})⊕f(1,1,{z})"), f64::from(u8::from(z == 0)));
        value(&format!("{f} ; f({y},{z},0)⊕f({y},{z},1)"), f64::from(u8::from(y == 0 || z == 1)));
    }
}

#[test]
fn strength_and_constants() {
    value("1∨1∧0", 1.0);
    value("(1∨1)∧0", 0.0);
    // ∧ は ⊕ より強く、⊕ は ∨ より強い
    value("1⊕1∧0", 1.0);
    value("1∨1⊕1", 1.0);
    value("¬0∧0", 0.0);
    value("¬(1∧0)", 1.0);
    // ⇒ は右から: 0⇒(1⇒0) = 1。左からなら 0
    value("f(x,y)=x⇒y ; f(0,f(1,0))", 1.0);
    value("2(1∧1)+1", 3.0);
}

#[test]
fn only_zero_and_one() {
    value("0.3∧0.8", f64::NAN);
    value("a=0.5 ; a∧1", f64::NAN);
    value("f(x,y)=x∧y ; f(0.5,1)", f64::NAN);
    // 0 を掛けても消えない
    value("0∧2", f64::NAN);
    assert!(kind("0.3∧0.8").contains("0 と 1 の数どうし"));
    value("a=1 ; a∧1", 1.0);
}

#[test]
fn points_of_equations() {
    points("x⊕y=1", &[X, Y]);
    points("x∧y=1", &[XY]);
    points("x∨¬x=0", &[]);
    points("y=x∧1", &[O, XY]);
    points("⦃(x,y)∣x∨y=1⦄", &[X, Y, XY]);
    points("A=⦃(x,y)∣x∨y=1⦄ ; A", &[X, Y, XY]);
    points("f(x,y)=x∧y ; f(x-1,y)=1", &[[2.0, 1.0, 0.0]]);
    points("x∧y=1∧z=0", &[XY]);
    // 式に出てこない横の座標も 0・1 の両方で
    heights("f(x,y)=x∨¬y ; z=f(0,y)⊕f(1,y)", &[Y, XY], &[O, X]);
    // 引数と同じ名前のスライダー
    value("a=0.5 ; f(a,b)=a∧b ; f(1,1)", 1.0);
    heights("a=0.5 ; f(a,b)=a∧b ; z=f(x,y)", &[XY], &[O, X, Y]);
}

#[test]
fn repeated_xor() {
    // 1+0+1 = 2 個 → 0
    value("a_(n)=mod(n,2) ; @bigoplus(k,1,3) a_(k)", 0.0);
    value("a_(n)=mod(n,2) ; @bigoplus(k,1,5) a_(k)", 1.0);
    // 空の重ね
    value("@bigoplus(k,1,0) 1", 0.0);
    value("@bigoplus(S; S⊆⦃1,2⦄) 1", 0.0);
    value("@bigoplus(S; ∅≠S⊆⦃1,2⦄) 1", 1.0);
    // |S| は 2 にもなる
    value("@bigoplus(S; S⊆⦃1,2⦄) abs(S)", f64::NAN);
    value("f(x,y)=x∧y ; @bigoplus(b; b∈⦃0,1⦄^(2)) f(b)", 1.0);
    // 行列は今までどおり直和（図の代わりに大きさ。文書 37 の LN1）
    assert_eq!(Sets::new().read("⟦1,2;3,4⟧⊕⟦5,0;0,6⟧"), Ok("4×4 の行列".into()));
}

#[test]
fn quantifiers_and_vectors() {
    truth("@forall(x∈⦃0,1⦄) x∨¬x=1", true);
    truth("@exists(x∈⦃0,1⦄) x∧¬x=1", false);
    truth("@exists(x∈⦃0,1⦄) @forall(y∈⦃0,1⦄) x∨y=1", true);
    truth("@forall(x∈⦃0,1⦄) @exists(y∈⦃0,1⦄) x⊕y=1", true);
    truth("@unique(x∈⦃0,1⦄) x∧1=1", true);
    truth("@forall(x∈∅) x∧0=1", true);
    // スライダー b の値での答え
    truth("b=1 ; @forall(x∈⦃0,1⦄) x∧b=x", true);
    truth("b=0 ; @forall(x∈⦃0,1⦄) x∧b=x", false);
    truth("@forall(v∈⦃0,1⦄^(3)) v_(1)∧v_(2)∧v_(3)=min(v_(1),v_(2),v_(3))", true);
    value("{count}(⦃(x,y)∣x∨y=1⦄)", 3.0);
    // 値だけは文でない・範囲に 2 が入る
    error("@forall(x∈⦃0,1⦄) x∨¬x", "条件になりません");
    error("@forall(x∈⦃0,2⦄) x∨1=1", "0 と 1");
}

#[test]
fn largest_elements() {
    value(" @maxof(⦃t∣(t∈[0,1])∧(t<=0.5)⦄)+1", 1.5);
    value(" @minof(⦃t∣(t∈[0,1])∧(t>=0.25)⦄)+1", 1.25);
    // 端が開いている・空: 上限と混ぜない
    error(" @maxof(⦃t∣(t∈[0,1])∧(t<1)⦄)+1", "max S は無い");
    error(" @minof(⦃t∣(t∈[0,1])∧(t>0)⦄)+1", "min S は無い");
    assert!(rows("x", true).0.read(" @maxof(⦃t∣(t∈[0,1])∧(t>2)⦄)+1").is_err());
    value("D=(⦃1,2,3,4,6,12⦄) ; @maxof(⦃z∣(z∈D)∧(z<5)⦄)+1", 5.0);
}

/// 今までの読み: 条件・集合・行列・命題論理の行
#[test]
fn old_readings_stay() {
    let (c, _) = rows("x>0", true);
    for (row, inside, outside) in [
        ("x>0∧y>0", (1.0, 1.0), (1.0, -1.0)),
        ("x>0∨y>0", (1.0, -1.0), (-1.0, -1.0)),
        ("¬(x>0)", (-1.0, 0.5), (1.0, 0.5)),
        ("x>0⇒y>0", (-1.0, -1.0), (1.0, -1.0)),
        ("x>0 ⊕ y>0", (1.0, -1.0), (1.0, 1.0)),
    ] {
        c.member(&format!("⦃(x,y)∣{row}⦄"), &[inside], &[outside]);
        assert!(!kind(row).contains("0・1"), "{row}: {}", kind(row));
    }
    let k = kind("p∨¬p");
    assert!(!k.contains("0・1 の値の"), "{k}");
    assert!(kind("@unif((x^(n)),(0),x,0,0.5) ⇔ @unif((x^(n)),(0),x,0,0.5)").contains("（真）"));
    // 値と不等式をつないだ行は、書き方を頼む
    error("x∧y>0", "= 1");
}

/// 値の式の入った領域でも、スライダーで GLSL を組み直さない
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let at = |a: f64| rows(&format!("a={a} ; b=1 ; c=0.4 ; x^(2)+y^(2)<1+(a∧b)"), true).0.mesh("x^(2)+y^(2)<1+(a∧b)");
    let first = at(0.0);
    assert!(!first.gpu2d_glsl().is_empty());
    assert!(at(1.0).gpu2d_glsl() == first.gpu2d_glsl());
    assert_ne!(at(1.0).gpu2d_values(), first.gpu2d_values());
}

/// 3 成分の写像は、点ごとの矢印
#[test]
fn map_of_three_components() {
    assert!(kind("{mapping}((a,b,c),(b,c,a))").contains("ベクトル場"));
    assert!(kind("G(a,b,c)=(b,c,a) ; G(1,0,0)").contains('点'));
}

// ---------------------------------------------------------------------------
// 組 1（立方体・スペクトル・状態の図）の前の下準備と、誤りの直し
// ---------------------------------------------------------------------------

const F: &str = "f(x,y,z)=(x∧¬y)∨z";

/// 添字つきの命令 Inf_x(f)・Inf_1(f)・Stab_{1/2}(f)・Stab_ρ(f) が、関数の列や積でなく命令と読まれる（中身は BA3・BA4）
#[test]
fn subscripted_commands_are_read() {
    for row in ["{Inf}_(x)(f)", "{Inf}_(x)(f)=1/4", "{Inf}_1(f)", "2{Inf}_(y)(f)+1", "{Inf}_(k)(f)", "{Inf}(f)"] {
        let e = rows(&format!("{F} ; {row}"), true).0.read(row).map_or_else(|e| e, |k| k);
        assert!(!e.contains("関数の列") && !e.contains("使えません") && !e.contains("は関数です"), "{row}: {e}");
    }
    for row in ["{Stab}_(((1)/(2)))(f)", "{Stab_rho}(f)", "{Stab}_(0.3)(f)=1"] {
        let e = rows(&format!("{F} ; {row}"), true).0.read(row).map_or_else(|e| e, |k| k);
        assert!(!e.contains("定義されていません") && !e.contains("は関数です"), "{row}: {e}");
    }
    // 同じ名前のスライダー・利用者の関数があれば、そちら
    value("Inf1=3 ; {Inf}_1(2+1)", 9.0);
    value("{Inf}(x)=x^2 ; {Inf}(3)", 9.0);
    // 関数の列は、ほかの名前なら今までどおり
    assert!(kind("{Gab}_(n)(x)=x^n").contains("関数の列"));
}

/// 係数 $\hat f(S)$ を、命令の後ろに引数を書いて。0・1 でない値を取る関数・引数は、黙って計算しない
#[test]
fn walsh_coefficients() {
    for (s, want) in [("0,0,0", -0.25), ("1,0,0", 0.25), ("0,1,0", -0.25), ("0,0,1", 0.75), ("1,1,0", 0.25), ("1,0,1", 0.25), ("0,1,1", -0.25), ("1,1,1", 0.25)] {
        value(&format!("{F} ; {{walsh}}(f)({s})"), want);
        // 定義の和
        value(&format!("{F} ; w(a,b,c)=2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) (-1)^(f(v)+a*v_1+b*v_2+c*v_3) ; w({s})"), want);
    }
    value("m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x) ; {walsh}(m)(1,1,1)", -0.5);
    value("g(p,q)=p∨q ; c(a,b)={walsh}(g)(a,b) ; c(1,1)", 0.5);
    // 二乗和は 1
    value("g(p,q)=p∨q ; @sumset(s; s∈⦃0,1⦄^(2)) ({walsh}(g)(s))^2", 1.0);
    value("g(p,q)=p∨q ; {walsh}(g)(0.5,1)", f64::NAN);
    error("g(x,y)=x+y ; {walsh}(g)(0,1)", "0・1 の関数ではありません");
    error("g=3 ; {walsh}(g)(0,1)", "関数");
}

/// 向きつきの差分 D_v f = f(x) ⊕ f(x ⊕ v)。前は偏の差分に単位ベクトルを掛けて足し、1.414… を出していた
#[test]
fn difference_along_a_vector() {
    // f(100)⊕f(010) = 1⊕0、f(000)⊕f(110) = 0⊕0、f(001)⊕f(111) = 1⊕1
    for (p, want) in [("1,0,0", 1.0), ("0,1,0", 1.0), ("0,0,0", 0.0), ("1,1,0", 0.0), ("0,0,1", 0.0)] {
        value(&format!("{F} ; g(x,y,z)= @ddir((1,1,0)) f ; g({p})"), want);
        value(&format!("{F} ; g(x,y,z)=f(x,y,z)⊕f(x⊕1,y⊕1,z) ; g({p})"), want);
    }
    value("f(x,y)=x∧y ; @at( @ddir((1,1)) f,x,0,y,0)", 1.0);
    value("f(x,y)=x∧y ; @at( @ddir((1,1)) f,x,0,y,1)", 0.0);
    // 引数の名前が x, y でない・書いた引数・1 成分だけの向き（偏の差分と同じ）
    value("f(p,q)=p∧q ; g(a,b)= @ddir((1,1)) f(a,b) ; g(0,0)", 1.0);
    value("f(p,q)=p∧q ; g(a,b)= @ddir((1,0)) f ; g(0,1)", 1.0);
    value("f(p,q)=p∧q ; g(a,b)= @ddir((1,0)) f ; g(0,0)", 0.0);
    // 引数を入れ替えて渡す: 反転するのは f の 1 番目の引数 b で、(a⇒b) の差は a
    value("f(p,q)=q⇒p ; g(a,b)= @ddir((1,0)) f(b,a) ; g(1,0)", 1.0);
    // 4 変数: f(0001) = 0、f(1111) = 0。f(0001)⊕f(0111) = 0⊕1
    value("f(x,y,z,w)=(x∧y)⊕(z∧w) ; g(x,y,z,w)= @ddir((1,1,1,0)) f ; g(0,0,0,1)", 0.0);
    value("f(x,y,z,w)=(x∧y)⊕(z∧w) ; g(x,y,z,w)= @ddir((0,1,1,0)) f ; g(0,0,0,1)", 1.0);
    // 向き 0 は 0
    value("f(x,y)=x∧y ; g(x,y)= @ddir((0,0)) f ; g(1,1)", 0.0);
    heights("f(x,y)=x∧y ; z= @ddir((1,1)) f", &[O, XY], &[X, Y]);
    // スライダーの向き・名前を付けた向き
    value("a=1 ; f(x,y)=x∧y ; g(x,y)= @ddir((a,1)) f ; g(0,0)", 1.0);
    value("a=0 ; f(x,y)=x∧y ; g(x,y)= @ddir((a,1)) f ; g(1,0)", 1.0);
    heights("f(x,y)=x∧y ; v=(1,1) ; z=D_(v)f", &[O, XY], &[X, Y]);
    heights("f(x,y)=x∧y ; v=(1,1) ; D_(v)f(x,y)", &[O, XY], &[X, Y]);
    // D_x D_v f: D_v f = ¬(x⊕y) なので、D_x はいつも 1
    value("f(x,y)=x∧y ; v=(1,1) ; g(x,y)=D_(v)f ; h(x,y)=D_(x)g ; h(0,1)", 1.0);
    error("f(x,y)=x∧y ; g(x,y)= @ddir((0.5,1)) f ; g(0,0)", "0 と 1 の組");
    error("f(x,y)=x∧y ; g(x,y)= @ddir((1,1,0)) f ; g(0,0)", "2 変数ですが、向きは 3 次元");
    error("f(x,y)=x∧y ; D_(v)f(x,y)", "向きを決めた名前でもありません");
    // 数の関数は今までどおり単位ベクトルの向きの微分: (y+x)/√2
    value("f(x,y)=x*y ; g(x,y)= @ddir((1,1)) f ; g(1,1)", 2f64.sqrt());
}

/// v とその成分・f(v ⊕ e_i) を混ぜた条件。前は「変数 'e1' は使えません」か、点が 0 個
#[test]
fn flipped_vectors_in_conditions() {
    // f が 1 の点は 001,011,100,101,111。x を反転して変わるのは y = z = 0 の 2 点、z なら ¬x∨y の 6 点
    let count = |cond: &str| format!("{F} ; {{count}}(⦃v∣(v∈⦃0,1⦄^(3))∧({cond})⦄)");
    for (cond, want) in [
        ("f(v)≠f(v⊕e_1)", 2.0),
        ("f(v)≠f(v⊕e_2)", 2.0),
        ("f(v)≠f(v⊕e_3)", 6.0),
        ("f(v)=f(v⊕e_1)", 6.0),
        ("f(v)⊕f(v⊕e_1)=1", 2.0),
        // f(¬x,y,z) = x: 000→1 101→1 111→1 と z = 0 の 010→0 100→0 110→(0,1,0)=0
        ("v_1=f(v⊕e_1)", 3.0),
        ("(f(v)=1)∧(f(v⊕e_1)=0)", 1.0),
        ("v_1=1", 4.0),
        // 組で書いた基本ベクトル・ふつうの向き
        ("f(v)≠f(v⊕(1,0,0))", 2.0),
        ("f(v)≠f((0,0,1)⊕v)", 6.0),
        ("f(v)≠f(v⊕(1,1,0))", 2.0),
        ("v⊕e_1=(1,0,0)", 1.0),
    ] {
        value(&count(cond), want);
    }
    value("m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x) ; 2^(-3) {count}(⦃v∣(v∈⦃0,1⦄^(3))∧(m(v)≠m(v⊕e_2))⦄)", 0.5);
    value("f(x,y)=xy⊕x ; 2^(-2) {count}(⦃p∣(p∈⦃0,1⦄^(2))∧(f(p)≠f(p⊕e_1))⦄)", 0.5);
    value("f(x,y,z,w)=(x∧y)⊕(z∧w) ; {count}(⦃v∣(v∈⦃0,1⦄^(4))∧(f(v)≠f(v⊕e_1))⦄)", 8.0);
    // 集合だけの行: y = z = 0 の 2 点
    for line in [true, false] {
        let row = "⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕e_1))⦄";
        let s = rows(&format!("{F} ; {row}"), line).0.shape(row);
        assert!(same_points(&s.points, &[O, X]), "{:?}（{}）", s.points, s.kind);
    }
    value(&format!("{F} ; @sumset(v; v∈⦃0,1⦄^(3)) (f(v)⊕f(v⊕(1,0,0)))"), 2.0);
    truth(&format!("{F} ; @forall(v∈⦃0,1⦄^(3)) f(v⊕e_1⊕e_1)=f(v)"), true);
}

/// 番号が文字の基本ベクトル e_i: 影響度の合計を定義で
#[test]
fn numbered_basis_vectors() {
    // 2 + 2 + 6
    value(&format!("{F} ; @sum(i,1,3) @sumset(v; v∈⦃0,1⦄^(3)) (f(v)⊕f(v⊕e_(i)))"), 10.0);
    value(&format!("{F} ; @sum(i,1,3) {{count}}(⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕e_(i)))⦄)"), 10.0);
    value(&format!("{F} ; @sum(i,1,2) @sumset(v; v∈⦃0,1⦄^(3)) (f(v)⊕f(v⊕e_(i+1)))"), 8.0);
    value(&format!("{F} ; I(i)=2^(-3) @sumset(v; v∈⦃0,1⦄^(3)) (f(v)⊕f(v⊕e_(i))) ; I(3)"), 0.75);
    value("f(x,y)=x⊕y ; @sum(k,1,2) @sumset(u; u∈⦃0,1⦄^(2)) (f(u)⊕f(u⊕e_(k)))", 8.0);
}

/// 組どうしの等式: 固定点の集合と、反復の文
#[test]
fn equalities_of_tuples() {
    // (x,y)↦(x∧y,x∨y) の固定点は 00, 01, 11
    for g in ["G(x,y)=(x∧y,x∨y)", "G(x,y)=(min(x,y),max(x,y))"] {
        for line in [true, false] {
            let row = "⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(G(x,y)=(x,y))⦄";
            let s = rows(&format!("{g} ; {row}"), line).0.shape(row);
            assert!(same_points(&s.points, &[O, Y, XY]), "{g}: {:?}（{}）", s.points, s.kind);
        }
        value(&format!("{g} ; {{count}}(⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(G(x,y)=(x,y))⦄)"), 3.0);
    }
    value("G(x,y,z)=(y,z,x) ; {count}(⦃(x,y,z)∣((x,y,z)∈⦃0,1⦄^(3))∧(G(x,y,z)=(x,y,z))⦄)", 2.0);
    // 0・1 でない有限集合でも
    value("D=⦃1,2,3⦄ ; G(a,b)=(b,a) ; {count}(⦃(a,b)∣((a,b)∈D×D)∧(G(a,b)=(a,b))⦄)", 3.0);
    let all = "@forall(x∈⦃0,1⦄) @forall(y∈⦃0,1⦄)";
    truth(&format!("G(x,y)=(x⊕y,x) ; {all} G(G(G(x,y)))=(x,y)"), true);
    truth(&format!("G(x,y)=(x⊕y,x) ; {all} G(G(x,y))=(x,y)"), false);
    truth(&format!("G(x,y)=(y,¬x) ; {all} G(G(G(G(x,y))))=(x,y)"), true);
    truth("G(x,y)=(x⊕y,x) ; @forall(v∈⦃0,1⦄^(2)) G(G(G(v)))=v", true);
    truth("G(x,y)=(x⊕y,x) ; @exists(x∈⦃0,1⦄) @exists(y∈⦃0,1⦄) (G(x,y)=(x,y)∧x=1)", false);
}

/// 値のある組に「ほかの数が入っています」と付けない。値の無い組には付ける
#[test]
fn notes_on_tuples() {
    for row in ["G(x,y)=(x⊕y,x) ; G(1,0)", "G(x,y,z)=(x⊕y,y,z) ; G(1,1,0)", "a=1 ; G(x,y)=(¬x,y) ; G(a,0)"] {
        assert!(!kind(row).contains("0 と 1 の数"), "{row}: {}", kind(row));
    }
    assert!(kind("G(x,y)=(x⊕y,x) ; G(0.5,0)").contains("0 と 1 の数"));
}

/// 写像の合成の定義 H(x,y) = G(G(x,y))。前は「区間の族」と読んで誤り
#[test]
fn compositions_of_maps() {
    let point = |text: &str, want: P3| {
        for line in [true, false] {
            let (c, row) = rows(text, line);
            let s = c.shape(&row);
            assert!(same_points(&s.points, &[want]), "{text}: {:?}（{}）", s.points, s.kind);
        }
    };
    // 11 → 01 → 10
    point("G(x,y)=(x⊕y,x) ; H(x,y)=G(G(x,y)) ; H(1,1)", X);
    point("G(x,y)=(x⊕y,x) ; H(x,y)=G(G(G(x,y))) ; H(1,0)", X);
    // (1,1) → (1,0) → (0,0)
    point("G(x,y)=(y,1-x) ; H(x,y)=G(G(x,y)) ; H(1,1)", O);
    point("G(a,b)=(b,2a) ; H(a,b)=G(b,a) ; H(1,2)", [1.0, 4.0, 0.0]);
    point("G(a,b)=(b,2a) ; K(a,b)=(a+b,b) ; H(a,b)=K(G(a,b)) ; H(1,2)", [4.0, 2.0, 0.0]);
}

/// Σ の中で束縛した文字のある文も、全部の組で調べる
#[test]
fn sums_inside_statements() {
    let all = "@forall(x∈⦃0,1⦄) @forall(y∈⦃0,1⦄)";
    let w = "f(x,y)=x∧¬y ; w(a,b)=2^(-2) @sumset((p,q); (p,q)∈⦃0,1⦄^(2)) (-1)^(f(p,q)+a*p+b*q)";
    // 逆変換 Σ_s w(s)(−1)^(s·x) = (−1)^f(x)
    truth(&format!("{w} ; {all} @sumset((a,b); (a,b)∈⦃0,1⦄^(2)) w(a,b)(-1)^(a*x+b*y)=(-1)^(f(x,y))"), true);
    truth(&format!("{w} ; {all} @sumset(s; s∈⦃0,1⦄^(2)) w(s)(-1)^(s_1x+s_2y)=(-1)^(f(x,y))"), true);
    truth(&format!("{w} ; {all} @sumset((a,b); (a,b)∈⦃0,1⦄^(2)) w(a,b)(-1)^(a*x+b*y)=f(x,y)"), false);
    truth("f(x,y)=x∧¬y ; @forall(v∈⦃0,1⦄^(2)) @sumset(s; s∈⦃0,1⦄^(2)) {walsh}(f)(s)(-1)^(s*v)=(-1)^(f(v))", true);
    // 多重線形の拡張 g の差は、差分の XOR と同じ（1 変数では打ち消しが無い）
    let g = "g(x,y)= @sumset(b; b∈⦃0,1⦄^(2)) f(b)x^(b_1)(1-x)^(1-b_1)y^(b_2)(1-y)^(1-b_2)";
    truth(&format!("f(x,y)=x∧y ; {g} ; @forall(y∈⦃0,1⦄) abs(g(1,y)-g(0,y))=f(0,y)⊕f(1,y)"), true);
    truth(&format!("f(x,y)=x∧y ; {g} ; @forall(y∈⦃0,1⦄) g(1,y)=1-y"), false);
}
