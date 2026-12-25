//! 文書 42 の ST3: 写像の像と逆像、写像の宣言、写像の集まり。答えは手計算。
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

/// 真偽の表。違うものを全部並べて落とす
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

// ---------------------------------------------------------------------------
// 像と逆像
// ---------------------------------------------------------------------------

/// 角括弧の 2 つの数は、集合の位置なら区間。端の値だけの並びではない
#[test]
fn image_of_an_interval_is_a_set() {
    let f = "f(x)=x^(2)";
    let g = "g(t)=2-t";
    for (row, same) in [
        ("f([-1,2])", "[0,4]"),
        ("f([1,3])", "[1,9]"),
        ("f((-1,2])", "[0,4]"),
        ("f((0,1])", "(0,1]"),
        ("f((0,1))", "⦃x∣0<x<1⦄"),
        ("f((-1,1))", "[0,1)"),
        ("f([-2,-1])", "[1,4]"),
        ("f([-1,1]∪⦃3⦄)", "[0,1]∪⦃9⦄"),
        ("f([-1,2])∪⦃7⦄", "[0,4]∪⦃7⦄"),
        ("g([0,1))", "(1,2]"),
        ("g(f([0,2]))", "[-2,2]"),
        ("f(g([0,3]))", "[0,4]"),
    ] {
        Sets::new().set("line=true").half(12.0).def(f).def(g).same(row, &format!("⦃x∣x∈({same})⦄"));
    }
    truths(&[
        ("f(x)=x^(2) ; f([-1,2])=[0,4]", true),
        ("f(x)=x^(2) ; f([-1,2])=[1,4]", false),
        ("f(x)=x^(2) ; [0,4]=f([-1,2])", true),
        ("h(u)=u^(3) ; h([-1,2])=[-1,8]", true),
        ("h(u)=u^(3) ; h([-1,2])=[0,8]", false),
        ("f(x)=x^(2) ; 3∈f([-1,2])", true),
        ("f(x)=x^(2) ; 0∈f([-1,2])", true),
        ("f(x)=x^(2) ; 5∈f([-1,2])", false),
        ("f(x)=x^(2) ; 0∉f([1,2])", true),
        ("f(x)=x^(2) ; 1∈f((0,1))", false),
        ("f(x)=x^(2) ; f((0,1))⊆f([0,1])", true),
        ("f(x)=x^(2) ; f([0,1])⊆f((0,1))", false),
        ("f(x)=x^(2) ; B=f([-1,2]) ; 2∈B", true),
        ("f(x)=x^(2) ; B=f([-1,2]) ; 4.5∈B", false),
        ("a=3 ; f(x)=x^(2) ; 8∈f([0,a])", true),
        ("a=3 ; f(x)=x^(2) ; 10∈f([0,a])", false),
    ]);
}

/// 式の中・2 変数の関数・並びを受ける関数・3 つ以上の並びは、今までの読みのまま
#[test]
fn lists_and_points_keep_their_reading() {
    for (row, want) in [
        ("f(x)=x^(2) ; y=f([1,2])", "× 2"),
        ("f(x)=x^(2) ; f([1,2])+1", "× 2"),
        ("f(x)=x^(2) ; f([-1,2,3])", "× 3"),
        ("f(x,y)=x+y ; f((0,1))", "z = f(x, y)"),
        // 値が曲線の関数は、リストの数だけ曲線
        ("c(a)=(a cos(t),a sin(t)) ; c([2,5])", "媒介変数表示"),
    ] {
        let k = read(row).unwrap();
        assert!(k.contains(want), "{row}: {k}");
    }
}

#[test]
fn images_and_preimages_nest() {
    let f = "f(x)=x^(2)";
    let s = Sets::new().set("line=true").half(12.0).def(f).def("A=⦃x∣x∈([1,2])⦄").def("B=⦃x∣x∈([-1,4])⦄").def("X=(⦃1,2,3⦄)");
    for (row, same) in [
        ("f(f^(-1)([-1,4]))", "⦃x∣0<=x<=4⦄"),
        ("f^(-1)(f([1,2]))", "⦃x∣x∈([-2,-1]∪[1,2])⦄"),
        ("f^(-1)(f(A))", "⦃x∣x∈([-2,-1]∪[1,2])⦄"),
        ("f(f^(-1)(B))", "⦃x∣0<=x<=4⦄"),
        ("f^(-1)(f(X))", "⦃x∣x∈⦃-3,-2,-1,1,2,3⦄⦄"),
        ("f^(-1)((1,4))", "⦃x∣x∈((-2,-1)∪(1,2))⦄"),
    ] {
        s.same(row, same);
    }
    truths(&[
        // A ⊆ f⁻¹(f(A)) はいつも真。等号は単射でないと壊れる
        ("f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; A⊆f^(-1)(f(A))", true),
        ("f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; f^(-1)(f(A))⊆A", false),
        ("f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; f^(-1)(f(A))=A", false),
        ("f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; A=f^(-1)(f(A))", false),
        ("f(x)=x^(2) ; A=⦃x∣x∈([-2,2])⦄ ; A=f^(-1)(f(A))", true),
        ("f(x)=x^(3) ; A=⦃x∣x∈([1,2])⦄ ; f^(-1)(f(A))=A", true),
        // f(f⁻¹(B)) ⊆ B はいつも真。等号は全射でないと壊れる
        ("f(x)=x^(2) ; B=⦃x∣x∈([-1,4])⦄ ; f(f^(-1)(B))⊆B", true),
        ("f(x)=x^(2) ; B=⦃x∣x∈([-1,4])⦄ ; B⊆f(f^(-1)(B))", false),
        ("f(x)=x^(2) ; B=⦃x∣x∈([-1,4])⦄ ; f(f^(-1)(B))=B", false),
        ("f(x)=x^(2) ; B=⦃x∣x∈([1,4])⦄ ; f(f^(-1)(B))=B", true),
        ("p(t)=2t+1 ; B=⦃x∣x∈([-1,4])⦄ ; p(p^(-1)(B))=B", true),
        // 有限集合
        ("f(x)=x^(2) ; X=(⦃1,2,3⦄) ; X⊆f^(-1)(f(X))", true),
        ("f(x)=x^(2) ; X=(⦃1,2,3⦄) ; f^(-1)(f(X))⊆X", false),
        ("f(x)=x^(2) ; X=(⦃1,2,3⦄) ; X=f^(-1)(f(X))", false),
        ("f(x)=x^(2) ; X=(⦃-1,4,9⦄) ; f(f^(-1)(X))⊆X", true),
        ("f(x)=x^(2) ; X=(⦃-1,4,9⦄) ; f(f^(-1)(X))=X", false),
        // 所属
        ("f(x)=x^(2) ; -1.5∈f^(-1)(f([1,2]))", true),
        ("f(x)=x^(2) ; 0.5∈f^(-1)(f([1,2]))", false),
        // 2 つの写像
        ("f(x)=x^(2) ; g(x)=x+1 ; g(f([0,2]))=[1,5]", true),
        ("f(x)=x^(2) ; g(x)=x+1 ; f(g([0,2]))=[1,5]", false),
        ("f(x)=x^(2) ; g(x)=x+1 ; f^(-1)(g^(-1)([1,5]))=[-2,2]", true),
        // 決まった名前の関数
        ("sin([0,pi])=[0,1]", true),
        ("sin([0,pi])=[-1,1]", false),
        ("0.5∈exp([0,1])", false),
        ("2∈exp([0,1])", true),
    ]);
}

/// 像の行には、求めた区間を書く
#[test]
fn image_rows_say_the_set() {
    for (row, want) in [
        ("f(x)=x^(2) ; f([-1,2])", "f([−1, 2]) = [0, 4]"),
        ("f(x)=x^(2) ; f((0,1])", "= (0, 1]"),
        ("f(x)=x^(2) ; f^(-1)(f([1,2]))", "= [−2, −1] ∪ [1, 2]"),
        ("g(x)=3-x ; g([0,1])", "g([0, 1]) = [2, 3]"),
    ] {
        let k = read(row).unwrap();
        assert!(k.contains(want), "{row}: 「{want}」が無い: {k}");
    }
}

/// 種類の文と注（図の注も）
fn whole(text: &str) -> String {
    let (c, row) = ctx(text);
    let c = c.def(&row);
    match c.plot(&row) {
        Err(e) => format!("誤り: {e}"),
        Ok(p) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &p { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", c.read(&row).unwrap_or_default())
        }
    }
}

/// 行ごとに、出るはずの文（全部）と、出てはいけない文
#[track_caller]
fn says(rows: &[(&str, &[&str], &[&str])]) {
    let mut wrong = Vec::new();
    for (row, want, never) in rows {
        let got = whole(row);
        wrong.extend(want.iter().filter(|w| !got.contains(**w)).map(|w| format!("{row}\n    「{w}」が無い: {got}")));
        wrong.extend(never.iter().filter(|w| got.contains(**w)).map(|w| format!("{row}\n    「{w}」がある: {got}")));
    }
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

// ---------------------------------------------------------------------------
// 写像の宣言
// ---------------------------------------------------------------------------

#[test]
fn declared_maps_on_finite_sets() {
    let no: &[&str] = &[];
    says(&[
        // f(3) = 2 は {0, 1} に入らない
        ("X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄) ; f(x)=x-1 ; f:X→Y", &["f: X → Y は写像になりません", "f(3) = 2 は {0, 1} に入りません"], &["○ 単射", "全単射"]),
        ("X=(⦃1,2,3⦄) ; Y=(⦃0,1,2⦄) ; f(x)=x-1 ; f:X→Y", &["写像 f: X → Y（全単射）", "○ 単射", "○ 全射"], &["×"]),
        ("X=(⦃1,2,3⦄) ; Y=(⦃0,1,2,3⦄) ; f(x)=x-1 ; f:X→Y", &["単射。全射でない", "3 に届く元がありません"], no),
        ("X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄) ; f(x)=mod(x,2) ; f:X→Y", &["全射。単射でない", "f(1) = f(3) = 1"], no),
        ("A=(⦃-2,-1,0,1,2⦄) ; B=(⦃0,1,4,9⦄) ; h(t)=t^(2) ; h:A→B", &["単射でも全射でもない", "h(−1) = h(1) = 1", "9 に届く元がありません"], &["○ 単射", "○ 全射"]),
        // 直に書いた集合・無限の行き先
        ("f(x)=2x ; f:⦃1,2⦄→ℝ", &["単射。全射でない", "無限個"], no),
        ("f(x)=x/2 ; f:⦃1,2⦄→ℤ", &["写像になりません", "f(1) = 0.5"], no),
        // 値の無い元
        ("f(x)=1/x ; f:⦃0,1⦄→ℝ", &["写像になりません", "f(0)"], no),
        // 決まりが無い
        ("X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄) ; f:X→Y", &["決まりの行がありません"], &["単射"]),
        // 保存した行の並び
        ("X=⦃1,2,3⦄ ; Y=⦃0,1⦄ ; f(x)=mod(x,2) ; f:X→Y", &["全射。単射でない"], no),
        // 空集合から
        ("f(x)=x ; f:∅→⦃1,2⦄", &["単射。全射でない"], no),
        ("f(x)=x ; f:∅→∅", &["全単射"], no),
        ("f(x)=x ; f:⦃1⦄→∅", &["写像になりません"], no),
    ]);
}

/// 決まりは表でもよい: 2 つ組の集合・値を並べた行・場合分け
#[test]
fn declared_maps_by_a_table() {
    let no: &[&str] = &[];
    let sets = "X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄)";
    says(&[
        (&format!("{sets} ; f=(⦃(1,0),(2,1),(3,0)⦄) ; f:X→Y"), &["全射。単射でない", "f(1) = f(3) = 0"], no),
        (&format!("{sets} ; f=(⦃(1,0),(2,1)⦄) ; f:X→Y"), &["写像になりません", "f(3): 値が決めてありません"], no),
        (&format!("{sets} ; f=(⦃(1,0),(1,1),(2,1),(3,0)⦄) ; f:X→Y"), &["写像になりません", "値が 2 つあります"], no),
        (&format!("{sets} ; f(1)=0,f(2)=0,f(3)=0 ; f:X→Y"), &["単射でも全射でもない", "1 に届く元がありません"], no),
        (&format!("{sets} ; f(1)=0 ; f(2)=1 ; f(3)=1 ; f:X→Y"), &["全射。単射でない", "f(2) = f(3) = 1"], no),
    ]);
}

#[test]
fn declared_maps_on_intervals() {
    let no: &[&str] = &[];
    says(&[
        ("f(x)=x^(2) ; @mapdecl(f;1;1)", &["写像 f: ℝ → ℝ", "単射でも全射でもない", "f(1) = f(−1) = 1"], no),
        ("f(x)=x^(2) ; f:ℝ→[0,∞)", &["全射。単射でない"], &["× 全射"]),
        ("f(x)=x^(2) ; f:[0,∞)→[0,∞)", &["全単射"], &["×"]),
        ("f(x)=x^(2) ; f:[0,2]→[0,3]", &["写像になりません", "f(2) = 4 は [0, 3] に入りません"], no),
        ("f(x)=x^(2) ; f:[0,2]→[0,5]", &["単射。全射でない"], no),
        ("f(x)=x^(3) ; @mapdecl(f;1;1)", &["全単射"], &["×"]),
        ("g(t)=t^(3)-t ; @mapdecl(g;1;1)", &["全射。単射でない"], &["○ 単射"]),
        ("f(x)=e^(x) ; @mapdecl(f;1;1)", &["単射。全射でない"], &["○ 全射"]),
        ("f(x)=e^(x) ; f:ℝ→(0,∞)", &["全単射"], &["×"]),
        ("f(x)=sin(x) ; f:ℝ→[-1,1]", &["全射。単射でない", "= 0"], no),
        ("f(x)=1/x ; @mapdecl(f;1;1)", &["写像になりません", "f(0) の値がありません"], no),
        ("f(x)=1/x ; f:(0,∞)→(0,∞)", &["全単射"], &["×"]),
        ("f(x)=2x+1 ; f:[0,1]→[1,3]", &["全単射"], &["×"]),
        ("f(x)=2x+1 ; f:[0,1]→[1,4]", &["単射。全射でない"], no),
        ("a=2 ; f(x)=a x ; f:[0,1]→[0,2]", &["全単射"], no),
        ("a=3 ; f(x)=a x ; f:[0,1]→[0,2]", &["写像になりません"], no),
    ]);
}

#[test]
fn declared_maps_on_integers() {
    let no: &[&str] = &[];
    says(&[
        ("f(n)=2n ; f:ℤ→ℤ", &["単射。全射でない", "1 に届く元がありません"], no),
        ("f(n)=n+3 ; f:ℤ→ℤ", &["全単射"], &["×"]),
        ("f(n)=5-n ; f:ℤ→ℤ", &["全単射"], &["×"]),
        ("f(n)=n+3 ; f:ℕ→ℕ", &["単射。全射でない", "1 に届く元がありません"], no),
        ("f(n)=n-3 ; f:ℕ→ℕ", &["写像になりません", "f(1) = −2"], no),
        ("f(n)=n^(2) ; f:ℤ→ℤ", &["単射でも全射でもない"], no),
        ("f(n)=n^(2) ; f:ℕ→ℕ", &["単射。全射でない", "2 に届く元がありません"], no),
        ("f(n)=n(n+1)/2 ; f:ℤ→ℤ", &["単射でも全射でもない"], &["写像になりません"]),
        ("f(n)=n/2 ; f:ℤ→ℤ", &["写像になりません", "f(1) = 1/2"], no),
        ("f(n)=n^(3) ; f:ℤ→ℤ", &["単射。全射でない"], no),
        ("f(n)=n^(3)-4n ; f:ℤ→ℤ", &["単射でも全射でもない"], no),
        // 途中まで調べた数から、真とは言わない
        ("f(n)=floor(n/2) ; f:ℤ→ℤ", &["× 単射でない", "決められません"], &["○ 全射"]),
        ("f(n)=2^(n) ; f:ℕ→ℕ", &["決められません"], &["○ 単射", "○ 全射"]),
    ]);
}

/// 宣言した定義域の中だけで、逆像を探す
#[test]
fn preimages_stay_in_the_domain() {
    truths(&[
        ("X=(⦃1,2,3⦄) ; f:X→ℝ ; f(x)=x^(2) ; -2∈f^(-1)(⦃4⦄)", false),
        ("X=(⦃1,2,3⦄) ; f:X→ℝ ; f(x)=x^(2) ; 2∈f^(-1)(⦃4⦄)", true),
        ("X=(⦃1,2,3⦄) ; f:X→ℝ ; f(x)=x^(2) ; f^(-1)(⦃1,4⦄)=⦃1,2⦄", true),
        ("X=(⦃1,2,3⦄) ; f(x)=x^(2) ; f^(-1)(⦃1,4⦄)=⦃1,2⦄", false),
        ("f:[0,∞)→ℝ ; f(x)=x^(2) ; f^(-1)([1,4])=[1,2]", true),
        ("f(x)=x^(2) ; f^(-1)([1,4])=[1,2]", false),
        ("f:[0,∞)→ℝ ; f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; f^(-1)(f(A))=A", true),
        ("f:ℝ→[0,∞) ; f(x)=x^(2) ; A=⦃x∣x∈([1,2])⦄ ; f^(-1)(f(A))=A", false),
    ]);
}

#[test]
fn compositions_check_the_middle_set() {
    let no: &[&str] = &[];
    let f = "X=(⦃1,2,3⦄) ; Y=(⦃0,1,2⦄) ; Z=(⦃0,1⦄) ; f:X→Y ; f(x)=x-1 ; g(y)=mod(y,2)";
    says(&[
        (&format!("{f} ; g:Y→Z ; g∘f"), &["写像 g ∘ f: X → Z（全射。単射でない）", "(g ∘ f)(1) = (g ∘ f)(3) = 0"], no),
        (&format!("{f} ; g:Y→Z ; h=g∘f"), &["h = g ∘ f: X → Z"], no),
        // f の値 2 が、g の定義域 {0, 1} に無い
        (&format!("{f} ; g:Z→Z ; g∘f"), &["誤り", "2 は g の定義域"], no),
        // 終域は違っても、値が入ればよい
        ("X=(⦃1,2⦄) ; Y=(⦃1,2,3,4⦄) ; W=(⦃2,4,6⦄) ; f:X→Y ; f(x)=2x ; g:W→ℝ ; g(x)=x+1 ; g∘f", &["写像 g ∘ f: X → ℝ", "{2, 4}"], no),
    ]);
}

#[test]
fn restrictions_are_maps() {
    truths(&[
        ("f(x)=x^(2) ; g=@restrict(f,[1,2]) ; g(1.5)=2.25", true),
        ("f(x)=x^(2) ; g=@restrict(f,[1,2]) ; g(1.5)=2", false),
        ("f(x)=x^(2) ; g=@restrict(f,[0,2]) ; g^(-1)[[1,4]]=[1,2]", true),
    ]);
    says(&[("f(x)=x^(2) ; g=@restrict(f,[0,2]) ; g:[0,2]→[0,4]", &["全単射"], &["×"])]);
}

// ---------------------------------------------------------------------------
// 写像の集まり
// ---------------------------------------------------------------------------

/// 個数は手で数えたもの: n^m・全射の数（3 個から 2 個へ 2³ − 2 = 6、4 個から 2 個へ 14、4 個から 3 個へ 36）・単射の数（2 個から 3 個へ 6）
#[test]
fn collections_of_maps_are_counted() {
    let no: &[&str] = &[];
    let xy = "X=(⦃1,2,3⦄) ; Y=(⦃0,1⦄)";
    says(&[
        (&format!("{xy} ; Y^(X)"), &["2³ = 8 個"], no),
        (&format!("{xy} ; X^(Y)"), &["3² = 9 個"], no),
        (&format!("{xy} ; ⦃f∣(f:X→Y)⦄"), &["2³ = 8 個"], no),
        ("⦃0,1⦄^(⦃1,2,3,4⦄)", &["2⁴ = 16 個"], no),
        (&format!("{xy} ; Y^(∅)"), &["2⁰ = 1 個", "空写像"], no),
        (&format!("{xy} ; ∅^(X)"), &["0³ = 0 個"], no),
        ("∅^(∅)", &["0⁰ = 1 個"], no),
        (&format!("{xy} ; ⦃f∣(f:X→Y)∧(@forall(y∈Y) @exists(x∈X) f(x)=y)⦄"), &["6 個", "2³ = 8 個"], no),
        (&format!("{xy} ; ⦃f∣(f:X→Y)∧(f(1)=0)⦄"), &["（4 個"], no),
        (&format!("{xy} ; F=⦃f∣(f:X→Y)⦄"), &["2³ = 8 個"], no),
        (&format!("{xy} ; ℝ^(X)"), &["無限個"], no),
    ]);
    truths(&[
        (&format!("{xy} ; abs(Y^(X))=8"), true),
        (&format!("{xy} ; abs(Y^(X))=9"), false),
        (&format!("{xy} ; abs(Y^(X))=abs(Y)^(abs(X))"), true),
        (&format!("{xy} ; abs(Y^(X))=abs(X)^(abs(Y))"), false),
        (&format!("{xy} ; {{count}} (⦃f∣(f:X→Y)⦄)=8"), true),
        (&format!("{xy} ; {{count}}(⦃g∣(g:Y→X)∧(g(0)≠g(1))⦄)=6"), true),
        (&format!("{xy} ; {{count}}(⦃g∣(g:Y→X)∧(@forall(a∈Y) @forall(b∈Y) g(a)=g(b)⇒a=b)⦄)=6"), true),
        (&format!("{xy} ; {{count}}(⦃f∣(f:X→Y)∧(@forall(a∈X) @forall(b∈X) f(a)=f(b)⇒a=b)⦄)=0"), true),
        (&format!("{xy} ; {{count}}(⦃f∣(f:X→Y)∧(f(1)=0)⦄)=5"), false),
        ("A=(⦃1,2,3,4⦄) ; B=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→B)∧(@forall(y∈B) @exists(x∈A) f(x)=y)⦄)=36", true),
        ("A=(⦃1,2,3,4⦄) ; B=(⦃5,7⦄) ; {count}(⦃h∣(h:A→B)∧(@forall(y∈B) @exists(x∈A) h(x)=y)⦄)=14", true),
        // 広い意味で増える写像: 3 個から 3 個へ C(5,3) = 10
        ("A=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→A)∧(f(1)≤f(2)∧f(2)≤f(3))⦄)=10", true),
        ("A=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→A)∧(f(1)<f(2)∧f(2)<f(3))⦄)=1", true),
        // 2 回で元に戻る写像（対合）: 3 個の上で 4 個
        ("A=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→A)∧(@forall(x∈A) f(f(x))=x)⦄)=4", true),
        ("A=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→A)∧(@forall(x∈A) f(f(x))=x)⦄)=3", false),
        ("A=(⦃1,2,3⦄) ; {count}(⦃f∣(f:A→A)∧(f(1)+f(2)+f(3)=6)⦄)=7", true),
        ("abs(∅^(∅))=1", true),
        ("X=(⦃1,2,3⦄) ; abs(∅^(X))=0", true),
        ("X=(⦃1,2,3⦄) ; abs(X^(∅))=1", true),
        (&format!("{xy} ; F=⦃f∣(f:X→Y)⦄ ; abs(F)=8"), true),
        // 所属
        (&format!("{xy} ; f:X→ℝ ; f(x)=mod(x,2) ; f∈Y^(X)"), true),
        (&format!("{xy} ; f:X→ℝ ; f(x)=x-1 ; f∈Y^(X)"), false),
        (&format!("{xy} ; f:X→ℝ ; f(x)=x-1 ; f∉Y^(X)"), true),
        (&format!("{xy} ; f:Y→Y ; f(x)=x ; f∈Y^(X)"), false),
        // 集まりどうし
        (&format!("{xy} ; Y^(X)=⦃f∣(f:X→Y)⦄"), true),
        (&format!("{xy} ; X^(Y)=⦃f∣(f:X→Y)⦄"), false),
        (&format!("{xy} ; Y^(X)=⦃f∣(f:X→Y)∧(f(1)=0)⦄"), false),
        (&format!("{xy} ; Y^(X)=⦃f∣(f:X→Y)∧(@forall(x∈X) f(x)∈Y)⦄"), true),
    ]);
}

/// 数の冪・直積・ベクトルの冪は、今までの読みのまま
#[test]
fn powers_of_numbers_and_products_stay() {
    truths(&[
        ("a=2 ; b=3 ; a^(b)=8", true),
        ("X=(⦃1,2,3⦄) ; (1,2)∈X^(2)", true),
        ("X=(⦃1,2,3⦄) ; (1,4)∈X^(2)", false),
        ("X=(⦃1,2,3⦄) ; abs(X^(2))=9", true),
        ("X=(⦃1,2,3⦄) ; 2^(abs(X))=8", true),
    ]);
}

/// 大きすぎる数え上げは、止めて言う
#[test]
fn too_many_maps_are_refused() {
    let e = whole("A=(⦃1,2,3,4,5,6,7,8,9,10⦄) ; ⦃f∣(f:A→A)∧(f(1)=1)⦄");
    assert!(e.starts_with("誤り") && e.contains("計算が大きすぎます"), "{e}");
    let k = whole("A=(⦃1,2,3,4,5,6,7,8,9,10⦄) ; ⦃f∣(f:A→A)⦄");
    assert!(k.contains("10¹⁰ = 10000000000 個"), "{k}");
}

/// 点を押す・高さを動かす前と後で、注の行数は同じ（下の行が動かない）。高さをつかむ点は、見えている範囲の中
#[test]
fn picking_keeps_the_number_of_notes() {
    let scene = |defs: &[&str], row: &str, setting: &str| {
        let mut c = Sets::new().set("line=true").set(setting).def(row);
        for d in defs {
            c = c.def(d);
        }
        match c.plot(row) {
            Ok(graph_core::equation::Plot::Scene(s)) => s,
            _ => panic!("{row}"),
        }
    };
    let f = ["f(x)=x^(2)"];
    for (row, picked, want) in [
        ("f:⦃-1,0,1⦄→⦃0,1,4⦄", "mapat=4", "押した点: f⁻¹({1}) = {−1, 1}"),
        ("f:⦃-1,0,1⦄→⦃0,1,4⦄", "mapat=0", "押した点: −1 → 1"),
        ("f:[-2,2]→[0,4]", "mapc=1", "f⁻¹({c}) = {−1, 1}"),
        ("f:[-2,2]→[0,4]", "mapc=-1", "f⁻¹({c}) = ∅"),
        ("⦃0,1⦄^(⦃1,2⦄)", "mapat=1", "押した写像: 1 → 0、2 → 1"),
    ] {
        let (before, after) = (scene(&f, row, "x=1"), scene(&f, row, picked));
        assert!(after.notes.iter().any(|n| n.contains(want)), "{row} {picked}: {:?}", after.notes);
        assert_eq!(before.notes.len(), after.notes.len(), "{row}: {:?} → {:?}", before.notes, after.notes);
    }
    // 見えている幅は、計算する幅の 2/3
    let s = scene(&f, "f:[-2,2]→[0,4]", "x=1");
    assert_eq!(s.handles.len(), 1);
    assert!(s.handles[0].at[0].abs() < 5.0 * 2.0 / 3.0, "{:?}", s.handles[0].at);
}
