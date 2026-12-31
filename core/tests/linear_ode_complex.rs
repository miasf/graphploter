//! 担当 ka4: 線型代数・微分方程式・複素数と四元数の文を、教科書の書き方のまま打った行の答え。
//!
//! 文の答えは手計算で決めた表 `data/linear_ode_complex.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/linear_ode_complex.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexLinearOdeComplex.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use sets::Sets;

/// 図のまま注で答える行の、答えの欄と注の文
const NOTES: [(&str, &str); 3] = [("解", "この方程式の解です"), ("解でない", "この方程式の解ではありません"), ("恒等式でない", "恒等式としては偽")];

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 6;
    let lines = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS);
    let noted = |l: &str| NOTES.iter().find(|(a, _)| l.split('\t').nth(3) == Some(a)).map(|n| n.1);
    let (mut table, mut text) = (Vec::new(), Vec::new());
    for (line, row) in lines(include_str!("data/linear_ode_complex.tsv")).zip(lines(include_str!("data/linear_ode_complex.txt"))) {
        let Some(note) = noted(line) else {
            table.push(line);
            text.push(row);
            continue;
        };
        let mut defs: Vec<&str> = row.split(" ; ").collect();
        let row = defs.pop().unwrap();
        let k = read(&defs, row);
        assert!(k.contains(note), "{line}\n    判定 {k}");
    }
    sets::check_table(&table.join("\n"), &text.join("\n"));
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

parts!(every_form_1 0, every_form_2 1, every_form_3 2, every_form_4 3, every_form_5 4, every_form_6 5);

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

/// 同じ公式を、行列の宣言がある・無い・一覧に行列の行がある、の 3 通りで
#[test]
fn capitals_are_matrices_or_numbers() {
    let square = "(A+B)^(2)=A^(2)+2AB+B^(2)";
    // 何も宣言していなければ、数か行列かが決まらない（前は「真」）
    let k = read(&[], square);
    assert!(k.contains("数なら成り立ちますが、行列なら成り立つとは限りません") && truth(&[], square).is_none(), "{k}");
    assert_eq!(truth(&["A,B∈M_(n)(ℝ)"], square), Some(false));
    assert_eq!(truth(&["A,B∈M_2(ℝ)"], square), Some(false));
    // 一覧に行列の行があれば、行列
    assert_eq!(truth(&["C= ⟦1,2;3,4⟧"], square), Some(false));
    assert_eq!(truth(&["A= ⟦1,2;3,4⟧"], square), Some(false));
    assert_eq!(truth(&["A= ⟦1,2;3,4⟧", "B= ⟦0,1;1,0⟧"], square), Some(false));
    // 数と宣言すれば、数
    assert_eq!(truth(&["A,B∈ℝ"], square), Some(true));
    assert_eq!(truth(&["A∈ℝ,B∈ℝ"], square), Some(true));
    assert_eq!(truth(&["A,B∈ℝ", "C= ⟦1,2;3,4⟧"], square), Some(true));
    // 行列の群の宣言
    assert_eq!(truth(&["A,B∈SO(2)"], "AB=BA"), Some(true));
    assert_eq!(truth(&["A,B∈SO(3)"], "AB=BA"), Some(false));
    assert_eq!(truth(&["A∈GL_(n)(ℝ)"], "@det A≠0"), Some(true));
    assert_eq!(truth(&["A∈O(n)"], "@det A=1"), Some(false));
    // tr・det・転置・I は、行列にしか書かない
    for (row, want) in [
        ("@tr (AB)= @tr A @tr B", false),
        ("@tr AB= @tr BA", true),
        ("@det (A+B)= @det A+ @det B", false),
        ("(AB)^(T)=A^(T)B^(T)", false),
        ("(AB)^(T)=B^(T)A^(T)", true),
        ("(A+I)^(2)=A^(2)+2A+I", true),
    ] {
        assert_eq!(truth(&[], row), Some(want), "{row}: {}", read(&[], row));
    }
    // どちらの読みでも成り立つ公式・小文字・行列の式でない大文字は、今までどおり
    assert_eq!(truth(&[], "(AB)^(-1)=B^(-1)A^(-1)"), Some(true));
    assert_eq!(truth(&[], "(a+b)^(2)=a^(2)+2ab+b^(2)"), Some(true));
    assert_eq!(truth(&[], "sin (A+B)= sin A cos B+ cos A sin B"), Some(true));
}

/// 大きさを決めない行列の文は、どの大きさでも成り立つか、反例の大きさを言う
#[test]
fn any_size_of_matrix() {
    let d = ["A,B∈M_(n)(ℝ)"];
    assert!(read(&d, "@tr (AB)= @tr (BA)").contains("どの大きさの正方行列"));
    assert!(read(&d, "AB=BA").contains("反例（n = 2）"));
    // 2 次だけで成り立つ文（A³ = O なら A² = O）は、3 次の反例
    let k = read(&["A∈M_(n)(ℝ)"], "A^(3)=O⇒A^(2)=O");
    assert!(k.contains("（偽）") && k.contains("n = 3"), "{k}");
    assert_eq!(truth(&["A∈M_2(ℝ)"], "A^(3)=O⇒A^(2)=O"), Some(true));
    let k = read(&["A∈M_(n)(ℝ)"], "A^(5)=O⇒A^(4)=O");
    assert!(k.contains("（偽）") && k.contains("n = 5"), "{k}");
    // 丸めの差を反例と言わない（t = 3・A = [[1, 2], [3, 4]] の e^{tA} は 10⁷ ほど）
    let d = ["A,B∈M_(n)(ℝ)"];
    assert_eq!(truth(&d, "AB=BA⇒e^(tA)e^(tB)=e^(t(A+B))"), Some(true));
    assert_eq!(truth(&d, "e^(tA)e^(tB)=e^(t(A+B))"), Some(false));
    // 大きさの文字がスライダーなら、その大きさ
    let s = Sets::new().set("line=true").def("A∈M_(n)(ℝ)").slider("n", 3.0);
    assert!(s.read("@det (2A)=8 @det A").unwrap().contains("（真）"));
    // 値を決める式 det A = k には、偽と言わない
    assert_ne!(truth(&["A∈M_(n)(ℝ)"], "@det A=k"), Some(false));
}

/// ∃! の行列: 解が 0 個・1 個・無数
#[test]
fn solutions_are_counted() {
    for (a, b, want) in [("⟦2,1;1,1⟧", "I", true), ("⟦2,1;4,2⟧", "I", false), ("⟦2,1;4,2⟧", "O", false), ("⟦2,1;1,1⟧", "O", true)] {
        let d = [&*format!("A={a}")];
        for row in [format!("@unique(B) AB={b}"), format!("@unique(B∈M_2(ℝ)) AB={b}"), format!("@unique(X∈M_2(ℝ)) XA={b}")] {
            assert_eq!(truth(&d, &row), Some(want), "{a} {row}: {}", read(&d, &row));
        }
    }
}

/// 方程式の解の確かめは、決めた行の書き方・文字の名前によらない
#[test]
fn letters_stay_letters() {
    for (y, eq, want) in [
        ("y=A cos kx+B sin kx", "@diff(x,2) y =-k^(2)y", true),
        ("y=A cos kx+B sin kx", "@diff(x,2) y =k^(2)y", false),
        ("x(t)=ce^(-kt)", "x'=-kx∧x(0)=c", true),
        ("x(t)=ce^(-kt)", "x'=-kx∧x(0)=k", false),
        ("x(t)=c cos t", "x''=-x∧x(0)=2", false),
    ] {
        assert_eq!(truth(&[y], eq), Some(want), "{y}; {eq}: {}", read(&[y], eq));
    }
    // 答えの文は、画面の字で
    let k = read(&["T(t)=T_(a)+Ce^(- {lambda} t)"], "T'(t)=- {lambda} (T(t)-T_(a))");
    assert!(k.contains("（真）") && k.contains("λ") && k.contains("T_a") && !k.contains(['{', '}']), "{k}");
    // 数の決まる方程式は、今までどおり解の図と注
    let k = read(&["y=e^(2x)"], "y'=2y");
    assert!(k.contains("解曲線") && k.contains("この方程式の解です"), "{k}");
}

/// 2 つ目の行 W(x)=1 は、先に決めた W についての主張
#[test]
fn a_second_row_is_a_claim() {
    let k = |row: &str| view::Sheet::new(&["f(x)= cos x", "g(x)= sin x", "W(x)=f(x)g'(x)-f'(x)g(x)", row]).set("line", true).kind(3);
    assert!(k("W(x)=1").contains("（真）"), "{}", k("W(x)=1"));
    assert!(!k("W(x)=0").contains("（真）"), "{}", k("W(x)=0"));
}

/// h は複素数: 向きによって比の値が違えば、極限は無い（前は実数の向きだけを見て「真。例: c = 1」）
#[test]
fn a_complex_derivative_needs_every_direction() {
    let row = "@exists(c∈ℂ) @lim(h,0) ((f(i+h)-f(i))/(h))=c";
    assert_eq!(truth(&["f(z)= conj(z)"], row), Some(false));
    assert_eq!(truth(&["f(z)= abs(z)^(2)"], row), Some(false));
    assert_eq!(truth(&["f(z)=z^(2)"], row), Some(true));
    assert_eq!(truth(&["f(z)=e^(z)"], row), Some(true));
}

/// 四元数の集合: 名前と書き方を変えても
#[test]
fn sets_of_quaternions() {
    let s = |c: &str| format!("⦃q∣(q∈{{vec_H}})∧({c})⦄");
    assert_eq!(truth(&[], &format!("{}={}", s("q^(2)=-1"), s("Re q=0∧ abs(q)=1"))), Some(true));
    assert_eq!(truth(&[], &format!("{}={}", s("q^(2)=-1"), s("Re q=0"))), Some(false));
    assert_eq!(truth(&[], &format!("{}=⦃1,-1⦄", s("q^(2)=1"))), Some(true));
    assert_eq!(truth(&[], &format!("{}=⦃i,-i⦄", s("q^(2)=-1"))), Some(false));
    // 上半平面の ℍ は、今までどおり
    assert!(!read(&[], "⦃z∣(z∈{vec_H})∧(abs(z)=1)⦄").contains("四元数"));
}

/// スライダーで真偽が入れ替わっても、注の数は変わらない（下の行が揺れない）
#[test]
fn a_slider_does_not_move_the_rows_below() {
    let look = |c: f64| {
        let s = Sets::new().set("line=true").def("A,B∈M_(n)(ℝ)").slider("c", c);
        let k = s.read("(A+B)^(2)=A^(2)+cAB+B^(2)").unwrap();
        k.matches('\n').count()
    };
    assert_eq!(look(1.0), look(2.0));
    let look = |c: f64| {
        let s = Sets::new().set("line=true").def("A∈M_(n)(ℝ)").slider("c", c);
        let k = s.read("(A+I)^(2)=A^(2)+cA+I").unwrap();
        (k.contains("（真）"), k.matches('\n').count())
    };
    assert_eq!((look(2.0).0, look(3.0).0), (true, false));
    assert_eq!(look(2.0).1, look(3.0).1);
}
