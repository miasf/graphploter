//! 格子の辺のビットと情報の量（文書 32 の BA11）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Role, Scene};
use sets::Sets;
use view::Sheet;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー、`⚙鍵=値` は見る行の設定
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match (p.strip_prefix('⚙'), p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?)))) {
            (Some(s), _) => c.set(s),
            (_, Some((n, v))) => c.slider(n, v),
            _ => c.def(p),
        };
    }
    (c.def(&row), row)
}

#[track_caller]
fn scene(text: &str) -> Scene {
    let read = |line: bool| {
        let (c, row) = rows(text, line);
        match c.plot(&row).unwrap_or_else(|e| panic!("{text}: {e}")) {
            Plot::Scene(s) => *s,
            p => panic!("{text}: 機能の絵でない（{}）", p.kind_label()),
        }
    };
    let s = read(true);
    assert_eq!(read(false).notes, s.notes, "{text}");
    s
}

#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let v = c.mesh(&row).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{:?}）", c.read(&row)));
        assert!((got - want).abs() < 1e-9, "{text} = {got}（答え {want}）");
    }
}

#[track_caller]
fn truth(text: &str, want: bool) {
    let (c, row) = rows(text, true);
    let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{text}: {k}");
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

/// 値が 1 の辺（両端の座標）
fn lit(s: &Scene) -> Vec<[f64; 4]> {
    let l = s.lines.iter().find(|l| l.role == Role::Main);
    let mut out: Vec<[f64; 4]> = l.map_or(Vec::new(), |l| l.points.chunks_exact(9).map(|p| [p[0], p[1], p[3], p[4]]).collect());
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

/// 値が 1 の四角の左下
fn squares(s: &Scene) -> Vec<[f64; 2]> {
    s.fills.iter().flat_map(|l| l.points.chunks_exact(18).map(|p| [p[0], p[1]])).collect()
}

/// ● の頂点
fn ones(s: &Scene) -> Vec<[f64; 2]> {
    s.points.iter().filter(|p| p.role == Role::Closed).flat_map(|l| l.points.chunks_exact(3).map(|p| [p[0], p[1]])).collect()
}

const PHI: &str = "phi (i,j)= mod (ij+i,2)";

/// φ(i,j) = i(j+1) mod 2: 1 は i が奇数で j が偶数の頂点。3 × 2 の格子では (1,0)・(3,0)・(1,2)・(3,2)
#[test]
fn from_vertices() {
    let s = scene(&format!("{PHI} ; ⚙ebw=3 ; ⚙ebh=2 ; e(p,q)= phi (p)⊕ phi (q)"));
    assert_eq!(ones(&s), [[1.0, 0.0], [3.0, 0.0], [1.0, 2.0], [3.0, 2.0]]);
    // 1 の辺は、その頂点に集まるもの: (1,0) と (1,2) に 3 本ずつ、(3,0) と (3,2) に 2 本ずつ
    assert_eq!(lit(&s).len(), 10);
    assert!(lit(&s).contains(&[0.0, 0.0, 1.0, 0.0]) && lit(&s).contains(&[1.0, 0.0, 1.0, 1.0]) && !lit(&s).contains(&[0.0, 1.0, 1.0, 1.0]));
    assert!(squares(&s).is_empty() && s.kind.contains("3 × 2 の格子"), "{}", s.kind);
    assert!(s.notes[0].contains("6 個のうち 0 個") && s.notes[2].contains("周りの ⊕ は 0"), "{:?}", s.notes);
}

/// どの書き方でも同じ絵: 成分で・mod で・点を引数にした φ で・名前と文字を変えて
#[test]
fn written_forms() {
    let want = scene(&format!("{PHI} ; e(p,q)= phi (p)⊕ phi (q)"));
    for text in [
        format!("{PHI} ; e(p,q)= phi (p_1,p_2)⊕ phi (q_1,q_2)"),
        format!("{PHI} ; e(p,q)= mod ( phi (p)+ phi (q),2)"),
        format!("{PHI} ; k(p,q)= phi (p)⊕ phi (q)"),
        format!("{PHI} ; k(a,b)= mod ( phi (a_1,a_2)+ phi (b_1,b_2),2)"),
        "a=1 ; phi (i,j)= mod (ij+ai,2) ; e(p,q)= phi (p)⊕ phi (q)".into(),
        "a=1 ; phi (m,n)= mod (m n+a m,2) ; e(p,q)= phi (p)⊕ phi (q)".into(),
        "s(p)= mod (p_1p_2+p_1,2) ; e(p,q)=s(p)⊕s(q)".into(),
        "s(m,n)= mod (m n+m,2) ; e(b,c)=(s(b)∧¬s(c))∨(¬s(b)∧s(c))".into(),
        "e(p,q)= mod (p_1p_2+p_1,2)⊕ mod (q_1q_2+q_1,2)".into(),
    ] {
        let s = scene(&text);
        assert_eq!(lit(&s), lit(&want), "{text}");
        assert_eq!(ones(&s), ones(&want), "{text}");
    }
    // 左下が 1 の頂点の値も、書いた関数のとおり（全部反転したものと、辺は同じ）
    let a = scene("s(m,n)= mod (m+n+1,2) ; e(p,q)=s(p)⊕s(q)");
    let b = scene("s(m,n)= mod (m+n,2) ; e(p,q)=s(p)⊕s(q)");
    assert_eq!(lit(&a), lit(&b));
    assert!(ones(&a).contains(&[0.0, 0.0]) && !ones(&b).contains(&[0.0, 0.0]));
}

/// 辺を直接: p_1 q_2 mod 2。横の辺 (i,j)—(i+1,j) は ij、縦の辺 (i,j)—(i,j+1) は i(j+1)
#[test]
fn direct_edges() {
    let s = scene("⚙ebw=2 ; ⚙ebh=2 ; e(p,q)= mod (p_1q_2,2)");
    assert_eq!(lit(&s), [[1.0, 0.0, 1.0, 1.0], [1.0, 1.0, 2.0, 1.0]]);
    // 四角 (i,j): ij ⊕ (i+1)(j+1) ⊕ i(j+1) ⊕ i(j+1) = ij + (i+1)(j+1)… を数える: (0,0) は右の辺 1 本、(1,0) は左と上、(1,1) は下
    assert_eq!(squares(&s), [[0.0, 0.0], [1.0, 1.0]]);
    assert!(ones(&s).is_empty() && s.notes.iter().any(|n| n.contains("⊕ では書けない")), "{:?}", s.notes);
    // 向きで値が違う: e(q,p) は (i+1)j と ij
    assert!(s.notes.iter().any(|n| n.contains("e(p, q) と e(q, p) が違う辺が")), "{:?}", s.notes);
    // 対称な式には言わない
    assert!(!scene("e(p,q)= mod (p_1q_1,2)").notes.iter().any(|n| n.contains("違う辺")));
}

/// たたいて反転: 頂点は四角を変えない。内側の辺は 2 つ、端の辺は 1 つの四角を変える
#[test]
fn flips() {
    let base = "⚙ebw=3 ; ⚙ebh=3";
    let row = "e(p,q)= mod (p_1+p_2,2)⊕ mod (q_1+q_2,2)";
    let none = scene(&format!("{base} ; {row}"));
    assert_eq!((lit(&none).len(), squares(&none).len()), (24, 0));
    // 頂点 5 は (1, 1): 集まる 4 本が 0 に
    let v = scene(&format!("{base} ; ⚙ebflipv=5 ; {row}"));
    assert_eq!((lit(&v).len(), squares(&v).len()), (20, 0));
    // 辺 4 は横の (1,1)—(2,1): 上と下の四角
    let e = scene(&format!("{base} ; ⚙ebflipe=4 ; {row}"));
    assert_eq!((lit(&e).len(), squares(&e)), (23, vec![[1.0, 0.0], [1.0, 1.0]]));
    // 辺 0 は下の端の (0,0)—(1,0)
    assert_eq!(squares(&scene(&format!("{base} ; ⚙ebflipe=0 ; {row}"))), [[0.0, 0.0]]);
    // 同じ所を 2 回で元どおり
    assert_eq!(lit(&scene(&format!("{base} ; ⚙ebflipe=4 4 ; {row}"))), lit(&none));
    // 1 周: 周りの ⊕ は、囲んだ四角の 1 の数の偶奇
    assert!(scene(&format!("{base} ; ⚙ebflipe=0 ; {row}")).notes[2].contains("周りの ⊕ は 1。囲んだ四角のうち値が 1 のものは 1 個"));
    let small = scene(&format!("{base} ; ⚙ebflipe=4 ; ⚙ebx0=0.65 ; ⚙eby0=0.65 ; ⚙ebx1=2.35 ; ⚙eby1=2.35 ; {row}"));
    assert!(small.notes[2].contains("周りの ⊕ は 1") && small.frames.as_ref().unwrap().times.len() == 5, "{:?}", small.notes);
    // 注の行の数は、押しても同じ
    assert_eq!((none.notes.len(), v.notes.len(), e.notes.len()), (3, 3, 3));
    assert_eq!((none.actions.len(), v.actions.len(), e.actions.len()), (1, 1, 1));
}

/// 値・文の中の e(p, q)
#[test]
fn values_and_statements() {
    // φ = 1 は (1,0)
    value(&format!("{PHI} ; e(p,q)= phi (p)⊕ phi (q) ; e((1,0),(2,0))"), 1.0);
    value(&format!("{PHI} ; e(p,q)= phi (p)⊕ phi (q) ; e((0,1),(1,1))"), 0.0);
    value(&format!("{PHI} ; k(p,q)= mod ( phi (p)+ phi (q),2) ; k((1,0),(2,0))"), 1.0);
    let ring = "k((i,j),(i+1,j))⊕k((i+1,j),(i+1,j+1))⊕k((i,j+1),(i+1,j+1))⊕k((i,j),(i,j+1))";
    let all = "@forall(i∈⦃0,1,2⦄) @forall(j∈⦃0,1,2⦄)";
    truth(&format!("{PHI} ; k(p,q)= phi (p)⊕ phi (q) ; {all} {ring}=0"), true);
    truth(&format!("{PHI} ; e(p,q)= phi (p)⊕ phi (q) ; {all} {}=0", ring.replace('k', "e")), true);
    truth(&format!("k(p,q)= mod (p_1q_2,2) ; {all} {ring}=0"), false);
}

/// 自然対数の底・点の間の距離の定義は、今までどおり
#[test]
fn other_rows_stay() {
    let e = "e(p,q)= mod (p_1+q_1,2)";
    value(&format!("{e} ; e^2"), std::f64::consts::E.powi(2));
    value(&format!("{e} ; e(1+1)"), 2.0 * std::f64::consts::E);
    value("e(1+1)", 2.0 * std::f64::consts::E);
    let (c, row) = rows("d(p,q)=abs(p_1-q_1)+abs(p_2-q_2)", true);
    assert!(c.read(&row).unwrap().contains("を渡して使います"), "{:?}", c.read(&row));
    // 引数が数の p ⊕ q は、立方体
    let (c, row) = rows("k(p,q)=p⊕q", true);
    assert!(c.read(&row).unwrap().contains("2 変数の立方体"), "{:?}", c.read(&row));
    // 0・1 でない値
    error("s(m,n)=m+n ; e(p,q)=s(p)⊕s(q)", "0 か 1");
    error("e(p,q)=p_1+q_1", "e((1, 0), (2, 0)) は 3");
}

// ---------------------------------------------------------------------------
// 情報の量
// ---------------------------------------------------------------------------

/// 1/4・3/4 のとき 2 − (3/4) log₂ 3
fn quarter() -> f64 {
    2.0 - 0.75 * 3f64.log2()
}

#[test]
fn amounts() {
    for (f, want) in [("¬x", 1.0), ("x∨¬x", 0.0), ("x∧¬x", 0.0), ("x⊕y", 1.0), ("x∧y", quarter()), ("x∨y", quarter()), ("x⇒y", quarter()), ("x⊕y⊕z", 1.0)] {
        value(&format!("{{entropy}} ({f})"), want);
    }
    value("f(x,y)=x∧y ; {entropy} (f)", quarter());
    value("f(x,y)=x∧y ; 2 {entropy} (f)+1", 2.0 * quarter() + 1.0);
    // 使わない変数があっても割合は同じ
    value("g(b,a,c)=a∧b ; {entropy} (g)", quarter());
    // 0・1 の組の写像: (x∧y, x∨y) は (0,0)・(0,1)×2・(1,1) で 1.5。並べ替え (x⊕y, y) は 4 通りで 2
    value("G(x,y)=(x∧y,x∨y) ; {entropy} (G)", 1.5);
    value("G(x,y)=(x⊕y,y) ; {entropy} (G)", 2.0);
    value("{entropy} ((x∧y,x))", 1.5);
    // 5/8 と 3/8: 3 − (5 log₂ 5 + 3 log₂ 3)/8
    value("f(x,y,z)=(x∧¬y)∨z ; {entropy} (f)", 3.0 - (5.0 * 5f64.log2() + 3.0 * 3f64.log2()) / 8.0);
    value("a=1 ; f(x,y)=(x∧a)∨y ; {entropy} (f)", quarter());
    value("a=0 ; f(x,y)=(x∧a)∨y ; {entropy} (f)", 1.0);
    error("f(x,y)=x+y ; {entropy} (f)", "0・1 の関数ではありません");
    error("G(x,y)=(x∧y,x+y) ; {entropy} (G)", "0・1 の関数ではありません");
    error("{entropy} (k)", "定義されていません");
}

/// 教科書の定義 −Σ p log₂ p と同じ（割合は、和でも個数でも）
#[test]
fn definitions() {
    for (f, want) in [("x∧y", quarter()), ("x⊕y", 1.0), ("x∨y", quarter())] {
        value(&format!("f(x,y)={f} ; p(b)=2^(-2) @sumset(v; v∈⦃0,1⦄^(2)) (1-(f(v)⊕b)) ; - @sumset(b; b∈⦃0,1⦄) p(b) @logbase(2) p(b)"), want);
        value(&format!("f(x,y)={f} ; p(b)=2^(-2) {{count}} (⦃v∣(v∈⦃0,1⦄^(2))∧(f(v)=b)⦄) ; - @sumset(b; b∈⦃0,1⦄) p(b) @logbase(2) p(b)"), want);
    }
    // 割合の行だけでも、b = 0, 1 の 2 点（前は「有限集合と分からない」の誤り）
    let s = scene("f(x,y)=x∧y ; p(b)=2^(-2) {count} (⦃v∣(v∈⦃0,1⦄^(2))∧(f(v)=b)⦄)");
    assert_eq!(s.points[0].points, [0.0, 0.75, 0.0, 1.0, 0.25, 0.0]);
    truth("f(x,y)=x∧y ; {entropy} (f)=2-3/4 @logbase(2) 3", true);
    truth("f(x,y)=x∧y ; {entropy} (f)=1", false);
}

/// 厳密値
#[test]
fn exact() {
    let latex = |text: &str| {
        let params = graph_core::eval::Params::new();
        let parts: Vec<&str> = text.split(" ; ").collect();
        let _defs = graph_core::expand::install(graph_core::expand::Defs::parse(&parts.join("\n"), &params));
        graph_core::exact::evaluate(parts[parts.len() - 1], &params).latex
    };
    assert_eq!(latex("f(x,y)=x∧y ; {entropy} (f)"), r"2-\frac{3\ln 3}{4\ln 2}");
    assert_eq!(latex("f(x,y)=x⊕y ; {entropy} (f)"), "1");
}

/// だけの行の絵: 割合の棒と、入力を 1 組ずつ入れる ▶
#[test]
fn bars() {
    let s = Sheet::new(&["f(x,y)=x∧y", "{entropy} (f)"]).over(1);
    // 三角形 2 つずつの棒が 2 本。高さは 3/4 と 1/4
    let top = |k: usize| s.fills[0].points[18 * k..18 * (k + 1)].chunks_exact(3).map(|p| p[1]).fold(0.0, f64::max);
    assert_eq!((top(0), top(1), s.fills[0].pieces.len()), (0.75, 0.25, 2));
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.texts.len(), 5);
    assert_eq!(f.texts[4], "入力 (1, 1) → 出力 1。ここまで 0 が 3 回、1 が 1 回");
    assert!(s.value_only);
    assert_eq!(Sheet::new(&["G(x,y)=(x∧y,x∨y)", "{entropy} (G)"]).over(1).fills[0].pieces.len(), 3);
}
