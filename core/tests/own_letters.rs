//! 組み込みの記号と同じ字の関数 π(x,y)=x・Γ(t)=(cos t, sin t)（`src/own_letters.rs`）と、1 行に並べた定義（`src/many_definitions.rs`）。
//! 文字列は latex.ts が LaTeX から作る形（LaTeX → 文は `web/src/lib/ownLetters.test.ts`）

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;

struct Read {
    kind: Result<String, String>,
    /// 厳密値（見つからなければ None）
    exact: Option<String>,
    used: Vec<String>,
    def: Option<String>,
}

/// 行 `row` を、ほかの行 `defs`（画面と同じく、自分の行が定義なら自分も）と一緒に読む
fn read(defs: &[&str], row: &str) -> Read {
    graph_core::mesh::set_fixed_timing(true);
    let params = Params::new();
    let mut rows = [row.to_string()];
    let _defs = match graph_core::generic::install(&defs.join("\n"), &mut rows, &params) {
        Ok(d) => d,
        Err(e) => return Read { kind: Err(e), exact: None, used: Vec::new(), def: None },
    };
    let r = graph_core::exact::evaluate(&rows[0], &params);
    let exact = matches!(r.outcome, Outcome::Found(_)).then_some(r.latex);
    // 値の道を通ると説明が増えるので、描く道は読み直す
    drop(_defs);
    let mut rows = [row.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
    let look = graph_core::views::look(&rows[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true");
    match look {
        Ok(l) => Read { kind: Ok(l.kind), exact, used: l.used, def: l.def },
        Err(e) => Read { kind: Err(e), exact, used: Vec::new(), def: None },
    }
}

fn kind(defs: &[&str], row: &str) -> String {
    read(defs, row).kind.unwrap_or_else(|e| panic!("{row}: {e}"))
}

fn exact(defs: &[&str], row: &str) -> String {
    let r = read(defs, row);
    r.exact.unwrap_or_else(|| panic!("{row} の値が無い（{:?}）", r.kind))
}

const PROJECTION: &str = "pi (x,y)=x";

/// 点の集合・点・引数 2 個なら、自分の写像
#[test]
fn projection_of_sets_and_points() {
    let defs = [PROJECTION, "A=⦃(1,0),(2,0)⦄", "P=(5,6)"];
    for (row, want) in [
        ("pi (A)", "有限集合（2 個: 1, 2）"),
        ("pi (A∖⦃(1,0)⦄)", "有限集合（1 個: 2）"),
        ("pi (A∪⦃(7,3)⦄)", "有限集合（3 個: 1, 2, 7）"),
        ("⦃ pi (p)∣p∈A⦄", "有限集合（2 個: 1, 2）"),
    ] {
        let k = kind(&defs, row);
        assert!(k.starts_with(want), "{row}: {k}");
        assert!(k.contains("自分で決めた写像 π(x, y) です（円周率ではありません）"), "{row}: {k}");
    }
    for (row, want) in [("pi (P)", "5"), ("pi (1,2)", "1"), ("pi (2P)", "10"), ("3 pi (4,9)", "12")] {
        assert_eq!(exact(&defs, row), want, "{row}");
    }
    assert!(read(&defs, "pi (A)").used.iter().any(|n| n == "pi"));
    // 名前と式を変えて
    let defs = ["pi (p,q)=p+2q", "S=⦃(1,1),(3,0)⦄"];
    assert!(kind(&defs, "pi (S)").contains("点 1 個"));
    assert_eq!(exact(&defs, "pi (1,2)"), "5");
}

/// 差の像と、像の差
#[test]
fn image_of_a_difference() {
    let defs = [PROJECTION, "A= ⦃(i,0)∣i∈⦃1,2,3⦄⦄", "B= ⦃(i,1)∣i∈⦃1,2,3⦄⦄"];
    let k = kind(&defs, "pi (A∖B)");
    assert!(k.starts_with("有限集合（3 個: 1, 2, 3）"), "{k}");
    assert!(k.contains("π(A∖B) = {1, 2, 3}"), "{k}");
    let k = kind(&defs, "pi (A)∖ pi (B)");
    assert!(k.starts_with("空集合"), "{k}");
    let k = kind(&defs, "pi (A∖B)= pi (A)∖ pi (B)");
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
    let k = kind(&defs, "pi (A)∖ pi (B)⊆ pi (A∖B)");
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

/// 番号の付いた射影
#[test]
fn numbered_projections() {
    let defs = ["{pi}_1(x,y)=x", "{pi}_2(x,y)=y"];
    let k = kind(&defs, "{pi}_1(⦃(1,2),(3,2)⦄∖⦃(1,2)⦄)");
    assert!(k.starts_with("有限集合（1 個: 3）"), "{k}");
    let k = kind(&defs, "{pi}_2(⦃(1,2),(3,2)⦄)");
    assert!(k.starts_with("有限集合（1 個: 2）"), "{k}");
    let k = kind(&defs, "{pi}_1(x,y)=x");
    assert!(k.starts_with("π_1 の定義（z = π_1(x, y)）"), "{k}");
}

/// 同じシートの円周率は、円周率のまま
#[test]
fn the_constant_stays() {
    let defs = [PROJECTION, "A=⦃(1,0),(2,0)⦄", "P=(3,4)"];
    for (row, want) in [("2 pi", r"2\pi"), ("sin pi", "0"), ("cos ( pi )", "-1"), (" pi (2+1)", r"3\pi"), (" pi ^(2)", r"\pi^{2}"), (" pi (abs(P))", r"5\pi")] {
        assert_eq!(exact(&defs, row), want, "{row}");
        let k = kind(&defs, row);
        assert!(k.contains("π は円周率と読みました（自分で決めた写像 π(x, y) ではありません）"), "{row}: {k}");
    }
    // 1 行に両方
    assert_eq!(exact(&defs, "pi (1,2)+ pi "), r"1+\pi");
    assert!(kind(&defs, "pi (1,2)+ pi ").contains("括弧の付かない π は円周率です"));
    // 定義の行が無ければ、今までどおりで、説明も付かない
    let k = kind(&["A=⦃1,2⦄"], "2 pi");
    assert!(!k.contains("円周率"), "{k}");
    assert_eq!(exact(&[], "pi (1,2)"), r"\left(\pi,2\pi\right)");
}

/// 定義の行の説明
#[test]
fn rows_that_define() {
    for (row, head, what) in [
        (PROJECTION, "π の定義（z = π(x, y)）", "円周率の π と同じ字です。π(…) は、中が引数 2 個か、集合・点のときにこの写像"),
        ("gamma (t)=( cos t, sin t)", "Γ の定義（曲線 Γ(t)）", "組み込みのガンマ関数 Γ と同じ字です"),
        ("zeta (x)=x+1", "ζ の定義（y = ζ(x)）", "組み込みのゼータ関数 ζ と同じ字です"),
        ("e(t)=( cos t, sin t)", "e の定義（曲線 e(t)）", "自然対数の底の e と同じ字です。e(…) は、中が引数 1 個か"),
        ("i(x)=x^(2)", "i の定義（y = i(x)）", "虚数単位の i と同じ字です"),
        ("dirac (x,y)=x-y", "δ の定義（z = δ(x, y)）", "組み込みのディラックのデルタ関数 δ と同じ字です"),
    ] {
        let k = kind(&[row], row);
        assert!(k.starts_with(head) && k.contains(what), "{row}: {k}");
    }
    let named: Vec<Option<String>> = [PROJECTION, "gamma (t)=t^(2)", "e(t)=t^(2)"].iter().map(|r| read(&[r], r).def).collect();
    assert_eq!(named, [Some("pi".into()), Some("Gamma".into()), Some("e".into())]);
}

/// Γ・ζ・δ・e・i・β の値
#[test]
fn other_letters() {
    for (def, row, want) in [
        ("gamma (t)=( cos t, sin t)", "gamma (0)", r"\left(1,0\right)"),
        ("gamma (x)=x+1", "gamma (5)", "6"),
        ("gamma (a,b)=a-b", "gamma (5,2)", "3"),
        ("zeta (x)=x+1", "zeta (2)", "3"),
        ("{beta} (x,y)=x-y", "{beta} (5,2)", "3"),
        ("e(t)=( cos t, sin t)", "e(0)", r"\left(1,0\right)"),
        ("e(t)=t^(2)", "e(3)+e", "9+e"),
        ("e(t)=e^(t)", "e(2)", "e^{2}"),
        ("i(x)=x", "i(3)", "3"),
        ("i(x)=x^(2)", "i(3)", "9"),
        ("dirac (x,y)=x-y", "dirac (3,1)", "2"),
        ("pi (t)=t^(2)", "pi (3)", "9"),
        ("pi (t)=t^(2)", "pi '(3)", "6"),
    ] {
        assert_eq!(exact(&[def], row), want, "{def} の {row}");
    }
    // 呼び出しでない所は、今までどおり
    for (def, row, want) in [("e(t)=t^(2)", "e^(2)", "e^{2}"), ("i(x)=x^(2)", "i^(2)", "-1"), ("e(t)=t^(2)", "ln e", "1"), ("pi (t)=t^(2)", "2 pi", r"2\pi")] {
        assert_eq!(exact(&[def], row), want, "{def} の {row}");
    }
}

/// 右辺が引数を使わない行・自分自身を使う行は、今までどおり方程式で、ほかの行の Γ も組み込みのまま
#[test]
fn equations_are_not_definitions() {
    for def in ["gamma (x)=6", "gamma (x)=x gamma (x-1)", "gamma (x+1)=x"] {
        assert_eq!(exact(&[def], "gamma (5)"), "24", "{def}");
    }
    assert_eq!(exact(&["pi (x)=3"], "pi (5)"), r"5\pi");
    assert_eq!(exact(&["zeta (s)=0"], "zeta (2)"), r"\frac{\pi^{2}}{6}");
    for row in ["pi (x)=3", "gamma (x)=6"] {
        assert!(!kind(&[], row).contains("定義"), "{row}");
    }
}

/// 逆像・合成・微分
#[test]
fn notation_around_the_letter() {
    let defs = [PROJECTION, "s(t)=(t,t^(2))"];
    assert!(kind(&defs, "y=( pi ∘s)(x)").contains("自分で決めた写像"));
    let k = kind(&defs, "(3,5)∈ pi ^(-1)(⦃3⦄)");
    assert!(k.starts_with("成り立つ（真）"), "{k}");
    let k = kind(&defs, "(4,5)∈ pi ^(-1)(⦃3⦄)");
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
    assert_eq!(exact(&defs, " pi ^(-1)(2)"), r"\frac{2}{\pi}");
}

/// 1 行に並べた定義
#[test]
fn definitions_side_by_side() {
    let row = "p=0.99, q=0.01";
    let r = read(&[row], row);
    assert_eq!(r.kind.as_deref(), Ok("p・q の定義"));
    assert_eq!(r.def.as_deref(), Some("p"));
    for (use_, want) in [("p+q", "1"), ("p q", "0.0099"), ("p^(2)-q", "0.9701")] {
        assert_eq!(exact(&[row], use_), want, "{use_}");
    }
    assert!(read(&[row], "y=p x+q").used.iter().any(|n| n == "q"));
    let row = "a=(1,2), b=(3,4)";
    assert_eq!(kind(&[row], row), "a・b の定義");
    assert_eq!(exact(&[row], "a+b"), r"\left(4,6\right)");
    assert_eq!(exact(&[row], "2b-a"), r"\left(5,6\right)");
    let row = "f(x)=x^(2), g(x)=x^(3)";
    assert_eq!(kind(&[row], row), "f・g の定義");
    assert_eq!(exact(&[row], "f(3)+g(2)"), "17");
    let row = "a=1, f(x)=a x, b=2a";
    assert_eq!(exact(&[row], "f(5)+b"), "7");
    let row = "{pi}_1(x,y)=x, {pi}_2(x,y)=y";
    assert_eq!(exact(&[row], "{pi}_1(5,6)-{pi}_2(5,6)"), "-1");
    let row = "pi (x,y)=x, gamma (t)=t^(2)";
    assert_eq!(exact(&[row], "pi (5,6)+ gamma (2)"), "9");
}

/// 並べた定義でない行は、今までどおり
#[test]
fn rows_side_by_side_that_are_not_definitions() {
    assert_eq!(exact(&[], "x=1, y=2"), r"\left(x,y\right)=\left(1,2\right)");
    for row in ["x=1, y=2", "x^(2)+y^(2)=4, y=x", "y=x^(2), 0<=x<=1"] {
        assert!(!kind(&[], row).contains("定義"), "{row}");
    }
    for row in ["a=1, a=2", "a=1, b<2"] {
        assert!(read(&[row], row).kind.is_err(), "{row}");
    }
    // どちらかの片が読めなければ、どの定義かを言う
    let row = "a=1, b=foo(2,,3)";
    assert!(read(&[row], row).kind.is_err());
}

/// 奇数・偶数（latex.ts が余りの等式にする）
#[test]
fn odd_and_even() {
    let def = "f(i)= @cases(i%%7,mod(i,2)=1;0,mod(i,2)=0)";
    for (n, want) in [(9, "2"), (3, "3"), (8, "0"), (0, "0")] {
        assert_eq!(exact(&[def], &format!("f({n})")), want, "f({n})");
    }
    assert_eq!(exact(&[def], "f(-3)"), "4");
    // 整数でない数は、奇数でも偶数でもない
    assert!(read(&[def], "f(2.5)").exact.is_none());
}
