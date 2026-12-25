//! 写像の値を 1 つずつ書いた行 $f(a)=1$・$f(b)=2$（文書 42 の ST1 の残り）。答えは手計算。真と偽を対で。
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

/// 種類の文に、`words` が全部入り、目印の数が出ていない
#[track_caller]
fn says(rows: &[(&str, &[&str])]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, words)| {
            let got = read(row);
            let ok = got.as_ref().is_ok_and(|k| words.iter().all(|w| k.contains(w)) && !k.contains(".00") && !k.contains("8192"));
            (!ok).then(|| format!("{row}\n    要る文 {words:?}、答え {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

const F: &str = "X=(⦃a,b⦄) ; f:X→ℝ ; f(a)=1 ; f(b)=2";
const G: &str = "S=(⦃p,q,r⦄) ; T=(⦃u,v⦄) ; g:S→T ; g(p)=u ; g(q)=v ; g(r)=u";

/// 値・像・逆像
#[test]
fn image_and_preimage() {
    let row = |base: &str, r: &str| format!("{base} ; {r}");
    for (base, r, words) in [
        (F, "f(X)", &["2 個", "1", "2"][..]),
        (F, "f^(-1)(⦃1⦄)", &["1 個: a"]),
        (F, "f^(-1)(⦃1,2⦄)", &["2 個: a, b"]),
        (G, "g(S)", &["点 2 個", "{u, v}"]),
        (G, "g(⦃p,r⦄)", &["{u}"]),
        (G, "g^(-1)(⦃u⦄)", &["2 個: p, r"]),
        (G, "g^(-1)(⦃v⦄)", &["1 個: q"]),
        (F, "⦃x∣(x∈X)∧(f(x)=2)⦄", &["1 個: b"]),
    ] {
        says(&[(&row(base, r), words)]);
    }
    let (c, r) = ctx(&row(F, "f^(-1)(⦃3⦄)"));
    assert!(c.read(&r).unwrap().contains("空集合"), "{:?}", c.read(&r));
}

/// 値についての文。真と偽を同じ数
#[test]
fn claims_about_values() {
    let f = |r: &str| format!("{F} ; {r}");
    let g = |r: &str| format!("{G} ; {r}");
    let rows: Vec<(String, bool)> = vec![
        (f("f(a)=f(b)"), false),
        (f("f(a)≠f(b)"), true),
        (f("f(a)<f(b)"), true),
        (f("f(b)<f(a)"), false),
        (f("f(X)=⦃1,2⦄"), true),
        (f("f(X)=⦃1⦄"), false),
        (f("f(a)+1=f(b)"), true),
        (f("f(a)+f(b)=4"), false),
        (f("@forall(x∈X) f(x)>0"), true),
        (f("@exists(x∈X) f(x)=3"), false),
        (g("g(p)=g(r)"), true),
        (g("g(p)=g(q)"), false),
        (g("@forall(x∈S) @forall(y∈S) (g(x)=g(y)⇒x=y)"), false),
        (g("@forall(y∈T) @exists(x∈S) g(x)=y"), true),
        (g("g(p)∈T"), true),
        (g("g(p)∈S"), false),
        // もう書いてある値
        (f("f(a)=1"), true),
        (g("g(q)=v"), true),
    ];
    let rows: Vec<(&str, bool)> = rows.iter().map(|(r, v)| (r.as_str(), *v)).collect();
    truths(&rows);
}

/// 宣言の行: 単射・全射、値の足りない元、2 つの値
#[test]
fn declarations() {
    says(&[
        (&format!("{F} ; f:X→ℝ"), &["写像 f: X → ℝ", "単射。全射でない"]),
        (&format!("{G} ; g:S→T"), &["写像 g: S → T", "全射。単射でない"]),
        ("X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=1 ; f(b)=2 ; f:X→Y", &["全単射"]),
        ("X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=2 ; f(b)=2 ; f:X→Y", &["単射でも全射でもない"]),
        ("X=(⦃a,b,c⦄) ; Y=(⦃1,2⦄) ; f(a)=1 ; f(b)=2 ; f:X→Y", &["写像になりません", "f(c): 値が決めてありません"]),
        ("X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=1 ; f(b)=3 ; f:X→Y", &["写像になりません", "f(b) = 3"]),
        ("X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=1 ; f(a)=2 ; f(b)=2 ; f:X→Y", &["写像になりません", "値が 2 つあります"]),
        ("X=(⦃a,b⦄) ; h(a)=b ; h(b)=a ; h:X→X", &["全単射"]),
        // 値についての文が、定義と一緒に渡されても、値の並びに数えない
        ("X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=1 ; f(b)=2 ; f(a)=f(b) ; f:X→Y", &["全単射"]),
        ("k=2 ; X=(⦃a,b⦄) ; Y=(⦃1,2⦄) ; f(a)=k ; f(b)=2 ; f(a)=f(b) ; f:X→Y ; f:X→Y", &["単射でも全射でもない"]),
        // 終域が ℝ の宣言は、画面では大きさの形で届く
        ("X=(⦃a,b⦄) ; f(a)=1 ; f(b)=2 ; @mapdecl(f;X;1)", &["写像 f: X → ℝ", "単射。全射でない"]),
        ("X=(⦃1,2⦄) ; f(x)=x^(2) ; @mapdecl(f;X;1)", &["写像 f: X → ℝ", "単射。全射でない"]),
    ]);
}

/// 値の行そのもの
#[test]
fn the_rows_themselves() {
    says(&[
        ("X=(⦃a,b⦄) ; f(b)=2 ; f(a)=1", &["f の定義（値の表", "2 個の元", "a ↦ 1", "b ↦ 2"]),
        ("S=(⦃p,q⦄) ; g(p)=q ; g(q)=p", &["g の定義（値の表", "p ↦ q", "q ↦ p"]),
        ("X=(⦃a,b⦄) ; f(a)=1,f(b)=2", &["f の定義（値の表", "2 個の元"]),
        ("X=(⦃a,b⦄) ; f(a)=1 ; f(b)=2 ; f(a)=3", &["写像ではありません", "f(a)", "1 と 3"]),
        ("X=(⦃a,b⦄) ; f(a)=(1)/(2) ; f(a)=0.5", &["f の定義（値の表"]),
    ]);
    // 矢印の図は 1 つだけ（いちばん前の元の行。宣言の行があれば、宣言の行）
    let arrows = |text: &str| {
        let (c, row) = ctx(text);
        let Ok(graph_core::equation::Plot::Scene(s)) = c.plot(&row) else { panic!("{text}: 図が無い") };
        s.labels.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(arrows("X=(⦃a,b⦄) ; f(b)=5 ; f(a)=4"), ["a", "b", "4", "5"]);
    assert!(arrows("X=(⦃a,b⦄) ; f(a)=4 ; f(b)=5").is_empty());
    assert!(arrows("X=(⦃a,b⦄) ; f:X→ℝ ; f(b)=5 ; f(a)=4").is_empty());
    // 画面は、読む行も定義の終わりに付けて渡す
    says(&[
        ("X=(⦃a,b⦄) ; f(b)=2 ; f(a)=1 ; f(a)=1", &["f の定義（値の表", "2 個の元"]),
        ("X=(⦃a,b⦄) ; f(a)=1 ; f(a)=3 ; f(a)=3", &["写像ではありません", "1 と 3"]),
    ]);
    truths(&[("X=(⦃a,b⦄) ; f(a)=1 ; f(b)=2 ; f(a)=1 ; f(a)=1", true)]);
    // 2 つの値があるまま使えば、値を選ばずに断る
    let e = read("X=(⦃a,b⦄) ; f(a)=1 ; f(a)=2 ; f(b)=0 ; f(X)").unwrap_err();
    assert!(e.contains("写像ではありません") && e.contains("f(a)"), "{e}");
}

/// 書き方を替えても、同じ答え
#[test]
fn four_ways_to_write_the_same_map() {
    let ways = [
        "f(a)=1 ; f(b)=2 ; f(c)=1",
        "f(c)=1 ; f(b)=2 ; f(a)=1",
        "f(a)=1,f(b)=2,f(c)=1",
        "f=(⦃(a,1),(b,2),(c,1)⦄)",
    ];
    for w in ways {
        let base = format!("X=(⦃a,b,c⦄) ; Y=(⦃1,2⦄) ; f:X→Y ; {w}");
        says(&[
            (&format!("{base} ; f^(-1)(⦃1⦄)"), &["2 個: a, c"]),
            (&format!("{base} ; f:X→Y"), &["全射。単射でない"]),
        ]);
        truths(&[(&format!("{base} ; f(a)=f(c)"), true), (&format!("{base} ; f(a)=f(b)"), false), (&format!("{base} ; f(X)=Y"), true), (&format!("{base} ; f(⦃a,c⦄)=Y"), false)]);
    }
    let arrows = "X=(⦃a,b,c⦄) ; Y=(⦃1,2⦄) ; f:X→Y,f(a)=1,f(b)=2,f(c)=1";
    says(&[(arrows, &["写像 f: X → Y", "全射。単射でない"]), (&format!("{arrows} ; f^(-1)(⦃1⦄)"), &["2 個: a, c"])]);
}

/// 数の元の表も、同じ道
#[test]
fn tables_on_numbers() {
    let base = "X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄) ; f:X→Y ; f(1)=0 ; f(2)=1 ; f(3)=0";
    says(&[(&format!("{base} ; f(X)"), &["点 2 個", "{0, 1}"]), (&format!("{base} ; f^(-1)(⦃0⦄)"), &["2 個: 1, 3"])]);
    truths(&[(&format!("{base} ; f(1)=f(3)"), true), (&format!("{base} ; f(1)=f(2)"), false)]);
}

/// 自分の中への写像を重ねる・名前が 2 文字以上の写像（$p\mapsto q\mapsto s\mapsto p$ の 3 回で元に戻る）
#[test]
fn maps_into_themselves() {
    for h in ["h", "{phi}"] {
        let base = format!("D=(⦃p,q,s⦄) ; {h}(p)=q ; {h}(q)=s ; {h}(s)=p");
        let r = |t: &str| format!("{base} ; {}", t.replace('$', h));
        truths(&[
            (&r("$($(p))=s"), true),
            (&r("$($(p))=p"), false),
            (&r("$($($(p)))=p"), true),
            (&r("$($($(p)))=q"), false),
            (&r("$(D)=D"), true),
            (&r("$(⦃p,q⦄)=D"), false),
            (&r("@forall(x∈D) $(x)≠x"), true),
            (&r("@exists(x∈D) $(x)=x"), false),
        ]);
    }
}

/// 今までの読みのまま: 仮引数・スライダー・関数の式のある名前・関係
#[test]
fn other_readings_stay() {
    // 右辺に仮引数
    assert_eq!(ctx("X=(⦃a,b⦄) ; f(a)=a^(2) ; f(3)").0.mesh("f(3)").values()[5], 9.0);
    // a にスライダーがあれば、a は数（定数の関数）。a を並べた集合が無いときも同じ
    for text in ["X=(⦃a,b⦄) ; a=1 ; f(a)=1 ; f(a)=1", "f(a)=1 ; f(a)=1"] {
        let k = read(text).unwrap();
        assert!(k.contains("f の定義（y = f(x)）"), "{text}: {k}");
    }
    // 式のある関数の値の文
    truths(&[("f(x)=x^(2) ; f(1)=1", true), ("f(x)=x^(2) ; f(2)=1", false)]);
    // 関係は、2 つの行き先があってもよい
    says(&[("X=(⦃a,b⦄) ; R=(⦃(a,a),(a,b)⦄) ; R", &["2 個"])]);
}
