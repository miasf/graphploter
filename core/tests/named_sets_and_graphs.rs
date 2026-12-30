//! 名前を付けても絵と値が変わらない集合: 点の像 $Q=\{A^kp\mid p\in[0,1]^2\}$・グラフ $G=(V,E)$・関数の像の個数 $\#(p(A\setminus B))$・
//! 点の数によらない $A\setminus B$ と、番号で成分を決めた 7 次からの行列。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::exact_eval;
use graph_core::scene::Scene;
use sets::Sets;

fn with(defs: &str) -> Sets {
    defs.split(" ; ").fold(Sets::new(), |s, d| s.def(d))
}

fn scene(defs: &str, row: &str) -> Scene {
    match with(defs).def(row).plot(row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(p) => panic!("{row}: 絵でない（{}）", p.kind_label()),
        Err(e) => panic!("{row}: {e}"),
    }
}

fn exact(defs: &str, row: &str, n: f64) -> Result<f64, String> {
    let r = exact_eval(row, &defs.replace(" ; ", "\n"), "n", &[n], "", 0.0);
    if r.status() == 1 { Ok(r.approx()[0]) } else { Err(r.reason()) }
}

/// 行列で動かした点の集合は、名前を付けても同じ絵
#[test]
fn a_named_image_of_points_is_drawn() {
    let s = with("A= ⟦2,1;0,1⟧");
    s.same("Q= ⦃Ap∣p∈[0,1]×[0,1]⦄", "⦃Ap∣p∈[0,1]×[0,1]⦄");
    s.same("Q= ⦃A^(2)p∣p∈[0,1]×[0,1]⦄", "⦃A^(2)p∣p∈[0,1]×[0,1]⦄");
    assert!(!s.shape("Q= ⦃Ap∣p∈[0,1]×[0,1]⦄").is_empty(), "空の絵");
    let s = with("A= ⟦2,0,0;0,1,1;0,0,1⟧").solid();
    s.same("Q= ⦃Ap∣p∈[0,1]×[0,1]×[0,1]⦄", "⦃Ap∣p∈[0,1]×[0,1]×[0,1]⦄");
    // 行列の集合は、今までどおり
    let kind = Sets::new().read("Q= ⦃⟦a,0;0,b⟧∣a,b∈[0,1]⦄").unwrap();
    assert!(kind.contains("行列の集合"), "{kind}");
}

/// 2 個ずつの組だけの族は、グラフの辺。ほかの族は、今までどおり位相の候補
#[test]
fn a_pair_of_vertices_and_edges_is_a_graph() {
    let s = scene("V=⦃1,2,3⦄ ; E=⦃⦃1,2⦄,⦃2,3⦄⦄", "G=(V,E)");
    assert!(s.kind.contains("グラフ。頂点 3 個・辺 2 本"), "{}", s.kind);
    assert!(s.notes.iter().any(|n| n.contains("1〜2 本")) && s.notes.iter().any(|n| n.contains("連結")), "{:?}", s.notes);
    let s = scene("V=⦃1,2,3,4⦄ ; E=⦃⦃1,2⦄,⦃3,4⦄⦄", "G=(V,E)");
    assert!(s.notes.iter().any(|n| n.contains("集まりは 2 個")) && s.notes.iter().any(|n| n.contains("正則")), "{:?}", s.notes);
    let s = scene("V=⦃1,2,3⦄ ; E=⦃⦃1⦄,⦃1,2⦄⦄", "G=(V,E)");
    assert!(!s.kind.contains("グラフ"), "{}", s.kind);
}

/// 頂点が集合のグラフ: {1,…,4} の 2 個の部分集合を、1 つ入れ替えて行き来する（6 頂点・12 辺。どの頂点からも 4 本）
#[test]
fn vertices_may_be_sets() {
    let family = "V= ⦃A⊆⦃1,2,3,4⦄∣{count} (A) =2⦄ ; E= ⦃⦃A,B⦄∣A,B∈V, {count} (A△B)=2⦄";
    let s = scene(family, "G=(V,E)");
    assert!(s.kind.contains("グラフ。頂点 6 個・辺 12 本"), "{}", s.kind);
    assert!(s.notes.iter().any(|n| n.contains("4 本出る（正則）")), "{:?}", s.notes);
}

/// 関数の像の個数。括弧の有無によらない
#[test]
fn the_size_of_an_image() {
    let p = "A=⦃(1,0),(2,0)⦄ ; B=⦃(1,1),(2,1)⦄ ; p(x,y)=x";
    for (row, want) in [("{count} (p(A∖B))", 2.0), ("{count} p(A∖B)", 2.0), ("{count} (p(A))", 2.0), ("{count} (p(A)∖p(B))", 0.0)] {
        assert_eq!(exact(p, row, 0.0), Ok(want), "{row}");
        with(p).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    }
    // 同じ値になる元は 1 つに数える
    assert_eq!(exact("A=⦃-1,1,3⦄ ; h(x)=x^(2)", "{count} (h(A))", 0.0), Ok(2.0));
    // 数の値 h(2) は、集合ではない
    assert!(exact("h(x)=x^(2)", "{count} (h(2))", 0.0).is_err());
}

/// 同じ点の無い 2 つの集合の差は、点の数によらず初めの集合
#[test]
fn a_difference_of_any_number_of_points() {
    let rows = "A= ⦃(i,0)∣(i∈ℤ)∧(1<=i<=n)⦄ ; B= ⦃(i,1)∣(i∈ℤ)∧(1<=i<=n)⦄ ; C= ⦃(i,0)∣(i∈ℤ)∧(1<=i<=3)⦄";
    for n in [30.0, 31.0, 32.0, 60.0, 64.0, 65.0] {
        let s = with(rows).slider("n", n);
        let kind = s.read("A∖B").unwrap_or_else(|e| panic!("n = {n}: {e}"));
        assert!(kind.contains(&format!("{n} 個")), "n = {n}: {kind}");
        let kind = s.read("A∖C").unwrap_or_else(|e| panic!("n = {n}: {e}"));
        assert!(kind.contains(&format!("{} 個", n - 3.0)), "n = {n}: {kind}");
    }
}

/// 成分を番号の式で決めた、7 次からの行列
#[test]
fn matrices_given_by_index_beyond_six() {
    let h = "s_(j)=2^(j)+3^(j) ; H= @matrixof(i,0,n-1;j,0,n-1)(s_(i+j))";
    for n in [3.0, 7.0, 20.0, 60.0] {
        assert_eq!(exact(h, " @rank H", n), Ok(2.0), "n = {n}");
        assert_eq!(exact(h, " @det H", n), Ok(0.0), "n = {n}");
    }
    assert_eq!(exact(h, " @det H", 2.0), Ok(1.0));
    // 正則な例: min(i,j) の行列の行列式は 1
    assert_eq!(exact("M= @matrixof(i,1,n;j,1,n)(min(i,j))", " @det M", 12.0), Ok(1.0));
    // 20×20 の階数 2 の行列の固有値 0 は、丸めの誤差（成分は 10¹⁷）が値に見えない
    let twenty = h.split(" ; ").fold(Sets::new(), |s, d| s.def(d)).slider("n", 20.0);
    assert!(twenty.read("@eig(H)").unwrap().contains("λ = 0（18 重）"), "{:?}", twenty.read("@eig(H)"));
    // 60×60 の成分（10⁵⁷ まで）は、小数では桁が足りない。値の欄も正確な道で決め、決まらない固有値は出さない
    let sixty = twenty.slider("n", 60.0);
    assert!(sixty.read(" @rank H").unwrap().contains("rank = 2"), "{:?}", sixty.read(" @rank H"));
    assert!(sixty.read(" @det H").unwrap().contains("det = 0"), "{:?}", sixty.read(" @det H"));
    assert!(sixty.error("@eig(H)").contains("桁が多く"));
    // 大きい行列は、初めと終わりの成分だけを見せる
    assert!(exact_eval("H", &h.replace(" ; ", "\n"), "n", &[60.0], "", 0.0).latex().contains("\\ddots"));
    // 1 つの値に時間のかかる成分（積分）でも、大きさは同じ
    let g = "G= @matrixof(i,1,n;j,1,n)(@int(t,0,1)(t^(i+j)))";
    let gram = |n: f64| with(g).slider("n", n).read("G");
    assert!(gram(3.0).is_ok_and(|k| k.contains("列ベクトル")) && gram(12.0).is_ok_and(|k| k.contains("12×12")), "{:?} {:?}", gram(3.0), gram(12.0));
    // 65×65 も断らない（64×64 までだった）
    let said = with(g).slider("n", 65.0).read("G");
    assert!(said.as_ref().is_ok_and(|k| k.contains("65×65")), "{said:?}");
}

/// 頂点の集合が分かる辺の集合の行は、それだけで辺の図（辺の無い頂点 4 も描く）
#[test]
fn a_set_of_edges_is_drawn_with_its_vertices() {
    let edges = |defs: &str, row: &str| scene(defs, row).notes.iter().find(|n| n.contains("結ぶ辺にした図")).cloned();
    let said = edges("V=⦃1,2,3,4⦄", "E=⦃⦃1,2⦄,⦃2,3⦄,⦃3,1⦄⦄").unwrap();
    assert!(said.contains("頂点 4 個・辺 3 本") && said.starts_with("V の元を点"), "{said}");
    assert!(edges("V=⦃1,2,3,4,5⦄", "E=⦃⦃a,b⦄∣a,b∈V, abs(a-b)=2⦄").is_some_and(|s| s.contains("頂点 5 個・辺 3 本")));
    assert!(edges("V_1=⦃1,2⦄", "E_1=⦃⦃1,2⦄⦄").is_some_and(|s| s.contains("頂点 2 個・辺 1 本")));
    // 名前が違っても、G=(P,L) の行があれば分かる
    assert!(edges("P=⦃1,2,3⦄ ; G=(P,L)", "L=⦃⦃1,2⦄,⦃2,3⦄⦄").is_some_and(|s| s.contains("頂点 3 個・辺 2 本")));
}

/// 当てはまらない組の集合は、今までの図のまま
#[test]
fn other_sets_of_pairs_keep_their_pictures() {
    let same = |defs: &str, row: &str| {
        let s = scene(defs, row);
        assert!(!s.notes.iter().any(|n| n.contains("結ぶ辺にした図")), "{defs} {row}: {:?}", s.notes);
    };
    same("V=⦃1,2,3⦄", "E=⦃⦃1,2,3⦄⦄");
    same("V=⦃1,2,3⦄", "E=⦃⦃1⦄,⦃1,2⦄⦄");
    same("V=⦃1,2,3⦄", "E=⦃⦃1,2⦄,⦃2,4⦄⦄");
    same("V=⦃1,2,3⦄", "B=⦃⦃1,2⦄,⦃2,3⦄⦄");
    same("X=⦃1,2,3⦄", "E=⦃⦃1,2⦄,⦃2,3⦄⦄");
    // ⚙ で ⊆ の図に戻した行
    let row = "E=⦃⦃1,2⦄,⦃2,3⦄⦄";
    let Ok(Plot::Scene(s)) = with("V=⦃1,2,3⦄").set("draw=order").def(row).plot(row) else { panic!("絵でない") };
    assert!(!s.notes.iter().any(|n| n.contains("結ぶ辺にした図")), "{:?}", s.notes);
}
