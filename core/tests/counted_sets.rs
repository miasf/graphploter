//! 数え上げ・上限・集合の族の行が、黙って違う答えを出さないこと。答えは手計算。
//!
//! 「有限と言えない」と「大きさ 0」を分け、数えられなければ 0 でなく理由を言う。文は、新しく打った行（`latexToSetText`）の形と、
//! 同じ意味になる所は保存した行の形でも試す。LaTeX からの読みは `web/src/lib/latexCountedSets.test.ts`

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

#[track_caller]
fn values(defs: &[&str], rows: &[(&str, f64)]) {
    for (row, want) in rows {
        let v = sheet(defs).mesh(row).values();
        assert!(v.len() == 7 && v[6] == 0.0, "{defs:?} ; {row}: 数 1 つの行でない {v:?}");
        assert!((v[5] - want).abs() < 1e-9 || v[5] == *want, "{defs:?} ; {row}: {}（正しくは {want}）", v[5]);
    }
}

#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let k = sheet(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"));
        assert!(k.starts_with(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{defs:?} ; {row}: {k}（正しくは {want}）");
    }
}

/// 個数を言わずに断る
#[track_caller]
fn refused(defs: &[&str], rows: &[&str]) {
    for row in rows {
        let e = sheet(defs).read(row).err().unwrap_or_else(|| panic!("{defs:?} ; {row}: 断っていない（{:?}）", sheet(defs).mesh(row).values()));
        assert!(e.contains("決められません"), "{defs:?} ; {row}: {e}");
    }
}

// ---------------------------------------------------------------- 動く文字の名前が i・e

#[test]
fn bound_letters_are_not_constants() {
    values(
        &[],
        &[
            ("abs(⦃i∣(i∈⦃1,2,3,4,5,6⦄)∧(i≠4)⦄)", 5.0),
            ("abs(@bigcup(i; 1<=i<=4) ⦃i,i+2⦄)", 6.0),
            ("abs(@bigcup(e; 1<=e<=3) ⦃e,2e⦄)", 5.0),
            ("@sum(e,1,4) e^(2)", 30.0),
            ("@sumset(e; e∈⦃2,5⦄) (e+1)", 9.0),
            ("@prodset(e; e∈⦃2,5⦄) e", 10.0),
            ("@prod(e,1,3) (e+1)", 24.0),
            ("@max(e,0,2) (e^(2)-e)", 2.0),
            ("@choicemax(i∈⦃1,2,3⦄) (4-i)", 3.0),
            ("@choicemin(e∈⦃1,2,3⦄) e^(2)", 1.0),
            ("@choicemax(e∈⦃0,1,2⦄) (e^(2)-e)", 2.0),
        ],
    );
    let k = sheet(&[]).read("max ⦃e∣(e∈⦃2,5⦄)∧(e≠5)⦄").unwrap();
    assert!(k.contains("max S = 2"), "{k}");
    truths(&[], &[("⦃i∣(i∈ℕ)∧(i<=3)⦄=⦃1,2,3⦄", true), ("⦃i∣(i∈ℕ)∧(i<=3)⦄=⦃1,2⦄", false), ("@forall(e∈⦃1,2,3⦄) e<4", true), ("@forall(e∈⦃1,2,3⦄) e<3", false)]);
}

/// 動かさない i・e は、今までどおり虚数単位・ネイピア数
#[test]
fn free_letters_stay_constants() {
    let e = std::f64::consts::E;
    values(&[], &[("@sum(k,1,2) e^(k)", e + e * e), ("@sum(e,1,3) e+e", 6.0 + e), ("@sum(k,1,4) i^(k)", 0.0)]);
}

// ---------------------------------------------------------------- 引数の入った個数

#[test]
fn counts_with_an_argument() {
    let c = "c(n)=abs(⦃k∣(k∈ℕ)∧(1<=k<=n, k^(2)<=n)⦄)";
    values(&[c], &[("c(20)", 4.0), ("c(100)", 10.0), ("@sum(n,1,5) c(n)", 7.0)]);
    truths(&[c], &[("c(20)=4", true), ("c(20)=5", false)]);
    // 終わりの無い範囲を、途中で打ち切った和にしない
    let d = "d(n)={count} (⦃k∣(k∈ℕ)∧(k^(2)<=n)⦄)";
    values(&[d], &[("d(20)", 4.0), ("d(3)", 1.0), ("d(1000)", 31.0)]);
    truths(&[d], &[("d(20)=4", true), ("d(20)=3", false)]);
    // 定義の行は、比べる等式ではない
    for row in [c, d] {
        let k = sheet(&[row]).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.contains("定義"), "{row}: {k}");
    }
}

// ---------------------------------------------------------------- 番号で成分を引く条件

#[test]
fn conditions_on_components() {
    let u = "u=(1,2,3,1)";
    values(&[u], &[("abs(⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=1)⦄)", 2.0), ("@choicemax(k∈⦃1,2,3,4⦄) u_(k)", 3.0)]);
    truths(
        &[u],
        &[
            ("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=1)⦄=⦃1,4⦄", true),
            ("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=1)⦄=⦃1,2⦄", false),
            ("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)>1)⦄⊆⦃2,3,4⦄", true),
            ("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)>1)⦄⊆⦃3,4⦄", false),
            ("⦃u_(k)∣k∈⦃1,2,3,4⦄⦄=⦃1,2,3⦄", true),
            ("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=7)⦄=∅", true),
        ],
    );
    truths(&["a_(n)=n^(2)"], &[("⦃k∣(k∈⦃1,2,3,4⦄)∧(a_(k)>5)⦄=⦃3,4⦄", true), ("⦃k∣(k∈⦃1,2,3,4⦄)∧(a_(k)>5)⦄=⦃4⦄", false)]);
    // その集合だけの行も描く
    let g = sheet(&[u]).shape("⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=1)⦄");
    assert_eq!(g.xs(), [1.0, 4.0], "{g:?}");
}

// ---------------------------------------------------------------- 複素数の有限集合

#[test]
fn finite_complex_sets() {
    let g = "G=(⦃1,-1,i,-i⦄)";
    values(
        &[g],
        &[
            ("abs(⦃z∣(z∈ℂ)∧(z^(5)=1)⦄)", 5.0),
            ("abs(G)", 4.0),
            ("abs(⦃z∣(z∈G)∧(z^(2)=1)⦄)", 2.0),
            ("abs(⦃(z,w)∣((z,w)∈G×G)∧(z w=1)⦄)", 4.0),
            ("abs(⦃z∣(z∈ℂ)∧(z^(4)=1)⦄∩ℝ)", 2.0),
            ("abs(⦃z∣(z∈ℂ)∧(z^(3)=1)⦄∩ℝ)", 1.0),
        ],
    );
    truths(&[g], &[("@forall(z∈G) @forall(w∈G) z w∈G", true), ("@forall(z∈G) z^(4)=1", true)]);
    let k = sheet(&["H=(⦃1,i⦄)"]).read("@forall(z∈H) @forall(w∈H) z w∈H").unwrap();
    assert_eq!(k, "成り立たない（偽）。反例: z = i、w = i");
    let k = sheet(&["H=(⦃1,i⦄)"]).read("@exists(z∈H) z^(2)=-1").unwrap();
    assert_eq!(k, "成り立つ（真）。例: z = i");
}

// ---------------------------------------------------------------- 大きさ 0 と、有限と言えないこと

#[test]
fn flat_sets_are_not_empty() {
    values(
        &[],
        &[
            ("abs(⦃(x,y)∣x^(2)+y^(2)<=1⦄)", std::f64::consts::PI),
            ("abs(⦃(x,y)∣x^(2)+y^(2)=0⦄)", 1.0),
            ("abs(⦃(x,y)∣x^(2)+y^(2)<=0⦄)", 1.0),
            ("abs(⦃(x,y)∣(x-1)^(2)+(2y+1)^(2)=0⦄)", 1.0),
            ("abs(⦃(x,y)∣(x-1)^(2)+y^(2)<=0, x>2⦄)", 0.0),
            ("abs(⦃(x,y)∣x^(2)+y^(2)<0⦄)", 0.0),
            ("abs(⦃(x,y)∣x^(2)+y^(2)=-1⦄)", 0.0),
            ("abs(⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=0⦄)", 1.0),
        ],
    );
    refused(&[], &["abs(⦃(x,y)∣x^(2)+y^(2)=1⦄)", "abs(⦃(x,y)∣x=0⦄)", "abs(⦃(x,y)∣x=1, 0<=y<=2⦄)", "abs(⦃(t,t^(2))∣t∈[0,1]⦄)", "abs(⦃z∣(z∈ℂ)∧(abs(z)=1)⦄)"]);
    // 面積の 0 は、面積として
    values(&[], &[("{area}(⦃(x,y)∣x^(2)+y^(2)=1⦄)", 0.0), ("{lambda}(⦃(x,y)∣x^(2)+y^(2)=1⦄)", 0.0)]);
}

// ---------------------------------------------------------------- 上限

#[test]
fn suprema_with_parameters() {
    let k = "K=⦃(x,y)∣abs(x)+2abs(y)<=2⦄";
    let h = "h(a,b)=@sup(x,y; (x,y)∈K) (a x+b y)";
    values(&[k, h], &[("h(1,3)", 3.0), ("h(-2,1)", 4.0)]);
    truths(&[k, h], &[("@forall(a) @forall(b) h(a,b)=max(2abs(a),abs(b))", true), ("@forall(a) @forall(b) h(a,b)=max(abs(a),abs(b))", false)]);
    let m = "m(a)=@choicemax(k∈⦃1,2,3⦄) (a k-k^(2))";
    values(&[m], &[("m(4)", 4.0), ("m(0)", -1.0), ("m(10)", 21.0)]);
}

#[test]
fn oscillation_by_its_definition() {
    let f = "f(x)=floor(x)";
    values(
        &[f, "g(x)=x^(2)-2x"],
        &[
            ("@supof(⦃abs(f(s)-f(t))∣s,t∈[0,2)⦄)", 1.0),
            ("@supof(⦃abs(f(s)-f(t))∣s,t∈[0,2]⦄)", 2.0),
            ("@supof(⦃abs(g(s)-g(t))∣s,t∈[0,2]⦄)", 1.0),
            ("{osc}_([0,2])g", 1.0),
            ("{osc}_([0,2))f", 1.0),
        ],
    );
}

// ---------------------------------------------------------------- 直径・台・交わらない和・直積

#[test]
fn diameters_in_statements() {
    let a = "A=([0,1]∪[3,4])";
    truths(&[a], &[("{diam}(A)=4", true), ("{diam}(A)=3", false), ("{diam}(⦃1,4,9⦄)=8", true), ("{diam}(⦃1,4,9⦄)=9", false), ("{diam}([0,1]×[0,1])=sqrt(2)", true), ("{diam}(A)=@supof(⦃abs(p-q)∣p,q∈A⦄)", true)]);
    values(&[a, "B=⦃((1)/(n))∣n∈ℕ⦄"], &[("{diam}(A)", 4.0), ("{diam}(B)", 1.0)]);
    // 利用者が決めた名前は、そのまま
    values(&["{diam}(x)=x+1"], &[("{diam}(2)", 3.0)]);
}

#[test]
fn supports_in_statements() {
    let f = "f(x)=max(0,1-abs(x))";
    truths(
        &[f, "g(x)=max(0,x)"],
        &[
            ("{supp} f=[-1,1]", true),
            ("{supp} (f)=[-1,1]", true),
            ("{supp} (f)=(-1,1)", false),
            ("{supp} f=[-1,2]", false),
            ("{supp} g=[0,∞)", true),
            ("{supp} f⊆[-2,2]", true),
            ("@cl(⦃x∣f(x)≠0⦄)=[-1,1]", true),
        ],
    );
    values(&[f], &[("abs({supp} f)", 2.0)]);
}

#[test]
fn disjoint_sums() {
    let two = ["A=(⦃1,2⦄)", "B=(⦃3⦄)", "C=(⦃2,3⦄)"];
    truths(
        &two,
        &[
            ("A⊔B=⦃1,2,3⦄", true),
            ("A⊔B=⦃1,2,4⦄", false),
            ("⦃1,2⦄⊔@fracpart(3)=⦃1,2,3⦄", true),
            // 重なる 2 つは、交わらない和ではない
            ("A⊔C=⦃1,2,3⦄", false),
            ("[0,1)⊔[1,2]=[0,2]", true),
            ("[0,1)⊔[1,2]=[0,3]", false),
            ("@coprod(n; 1<=n<=3) [n,n+1)=[1,4)", true),
            // 組の集合と比べれば、番号の札の付いた元
            ("⦃1⦄⊔⦃2⦄=⦃(1,1),(2,2)⦄", true),
        ],
    );
    values(&two, &[("abs(A⊔B)", 3.0), ("abs(A⊔C)", 4.0)]);
}

#[test]
fn products_of_indexed_sets() {
    truths(&["A_(i)=[0,i]"], &[("@prod(i,1,2) A_(i)=[0,1]×[0,2]", true), ("@prod(i,1,2) A_(i)=[0,2]×[0,1]", false)]);
    values(&["A_(i)=[0,i]"], &[("abs(@prod(i,1,3) A_(i))", 6.0)]);
    // 数の番号つきの積は、今までの積
    values(&["a_(i)=2i"], &[("@prod(i,1,3) a_(i)", 48.0)]);
}

// ---------------------------------------------------------------- 等しさと族

#[test]
fn equalities_of_sets() {
    truths(
        &["f(x)=x^(2)", "A=(⦃1,2,3⦄)", "B=(⦃3,4⦄)", "{cal_O}=⦃∅,⦃1⦄,⦃1,3⦄⦄", "{cal_F}=⦃∅,⦃1⦄,⦃3⦄⦄"],
        &[
            ("@bigcap(n; 1<=n<=∞) [0,((2)/(n)))=⦃0⦄", true),
            ("@bigcap(n; 1<=n<=∞) (0,((2)/(n)))=⦃0⦄", false),
            ("f([-1,3])=[0,9]", true),
            ("f([-1,3])=[1,9]", false),
            ("f^(-1)([1,4])=[-2,-1]∪[1,2]", true),
            ("f^(-1)([1,4])=[1,2]", false),
            ("abs(A∪B)=abs(A)+abs(B)-abs(A∩B)", true),
            ("abs(A∪B)=abs(A)+abs(B)", false),
            ("@forall(U∈{cal_O}) @forall(V∈{cal_O}) U∪V∈{cal_O}", true),
            ("@forall(U∈{cal_F}) @forall(V∈{cal_F}) U∪V∈{cal_F}", false),
        ],
    );
    // 保存した行の波括弧の名前も、同じ行で ∪・∩ に使えば集合（前は点の長さ √14 を足していた）
    let old = Sets::new().def("A=⦃1,2,3⦄").def("B=⦃3,4⦄");
    let k = old.read("abs(A∪B)=abs(A)+abs(B)-abs(A∩B)").unwrap();
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

/// 積分の入った条件: 数秒止まらずに、近似の図を返す
#[test]
fn conditions_with_integrals() {
    let ends = |defs: &[&str], row: &str| -> Vec<f64> {
        let g = sheet(defs).shape(row);
        assert!(g.kind.contains("近似"), "{}", g.kind);
        g.ends.iter().map(|p| p[0]).collect()
    };
    let near = |got: &[f64], want: &[f64]| got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
    // 端は、数値積分（シンプソン）と二分法で別に求めた値
    let f = "@int(t,-2,2)(e^(-t^(2)) cos (x t))";
    let v = ends(&[], &format!("⦃x∣{f}>1⦄"));
    assert!(near(&v, &[-1.52335336, 1.52335336]), "{v:?}");
    // 広い表示範囲では、|x| の大きい所で積分の誤差が大きい。そこは描かないと言い、決まる所は描く
    let wide = sheet(&[]).half(40.0).shape(&format!("⦃x∣{f}>1⦄"));
    assert!(wide.ends.iter().any(|p| (p[0] - 1.52335336).abs() < 1e-4) && wide.kind.contains("決まらない所"), "{wide:?}");
    let v = ends(&[&format!("F(x)={f}")], "⦃x∣F(x)>1⦄");
    assert!(near(&v, &[-1.52335336, 1.52335336]), "{v:?}");
    // ほとんどの所で値が決まらない積分: 標本の点を「点 2 個」の集合と言わず、調べきれないと言う
    let k = sheet(&[]).half(10.0).read("⦃x∣@int(t,-3,3)(e^(-t^(4)) cos (x t)) >=1⦄").unwrap();
    assert!(!k.contains("点 2 個") && k.contains("近似"), "{k}");
    // ∫₀ˣ t dt = x²/2 < 1 は |x| < √2。箱は ±5
    let v = ends(&[], "⦃x∣@int(t,0,x)(t)<1⦄");
    assert!(near(&v, &[-(2f64.sqrt()), 2f64.sqrt()]), "{v:?}");
}
