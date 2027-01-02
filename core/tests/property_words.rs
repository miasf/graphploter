//! 数学の性質を言葉で書いた行（`core/src/property_words.rs`）: 言葉の行と、定義の式の行が、同じ正しい真偽になること
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn sheet(rows: &[&str]) -> (Sheet, usize) {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = rows.iter().partition(|r| r.starts_with('$'));
    let mut s = Sheet::new(&rows).set("line", true);
    for p in sliders {
        let (n, v) = p[1..].split_once('=').expect("スライダー");
        s = s.param(n, v.parse().expect("スライダーの値"));
    }
    (s, rows.len() - 1)
}

fn kind(rows: &[&str]) -> String {
    let (s, k) = sheet(rows);
    match s.read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 種類の文の真偽（どちらとも言っていなければ None）
fn truth(kind: &str) -> Option<bool> {
    let head: String = kind.chars().take(60).collect();
    match (head.contains("成り立つ（真）") || head.contains("独立です（真）"), head.contains("（偽）") || kind.contains("恒等式としては偽")) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    }
}

/// 表の行を 4 つに分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    let mut wrong = Vec::new();
    for l in include_str!("data/property_words.tsv").lines().filter(|l| !l.starts_with('#')).skip(part).step_by(4) {
        let [want, defs, worded, formula] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("表の行: {l}") };
        let want = match want {
            "真" => Some(true),
            "偽" => Some(false),
            _ => None,
        };
        let defs: Vec<&str> = defs.split('␞').filter(|d| !d.is_empty()).collect();
        for row in [worded, formula].into_iter().filter(|r| !r.is_empty()) {
            let k = kind(&[&defs[..], &[row]].concat());
            if truth(&k) != want {
                wrong.push(format!("{defs:?} {row}\n    正しい答え {want:?}: {k}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn words_and_definitions_agree_1() {
    table(0);
}

#[test]
fn words_and_definitions_agree_2() {
    table(1);
}

#[test]
fn words_and_definitions_agree_3() {
    table(2);
}

#[test]
fn words_and_definitions_agree_4() {
    table(3);
}

#[track_caller]
fn says(rows: &[&str], want: &[&str]) {
    let k = kind(rows);
    want.iter().for_each(|w| assert!(k.contains(w), "{rows:?}: 「{w}」が無い: {k}"));
}

/// 使った定義を、行の説明に書く
#[test]
fn the_definition_is_shown() {
    says(&["A=⟦1,2;2,3⟧", "A は対称行列"], &["A^T = A"]);
    says(&["v_1=(1,0)", "v_2=(1,1)", "v_1,v_2 は一次独立"], &["⇒"]);
    says(&["f(x)=x^(2)-2x", "f は x=1 で最小値 -1 をとる"], &["どの点でも"]);
    // どの律が崩れるか
    says(&["R=(⦃(1,1),(2,2),(1,2)⦄)", "X=(⦃1,2⦄)", "R は X 上の同値関係"], &["成り立たない条件: 対称律"]);
}

/// スライダーの入った行列では、その値での答えと、値を書く。値を変えても説明の数は変わらない
#[test]
fn sliders() {
    let at = |k: f64| {
        let s = Sheet::new(&["A=⟦1,k;k,1⟧", "A は正定値"]).set("line", true).param("k", k);
        s.kind(1)
    };
    assert!(at(0.5).starts_with("成り立つ（真）（k = 0.5 のとき）"), "{}", at(0.5));
    assert!(at(2.0).starts_with("成り立たない（偽）（k = 2 のとき）"), "{}", at(2.0));
    // 計算した答えの言葉でも
    says(&["A=⟦1,k;0,1⟧", "$k=2", "A は対角化可能"], &["成り立たない（偽）（k = 2 のとき）"]);
    says(&["A=⟦1,k;0,1⟧", "$k=0", "A は対角化可能"], &["成り立つ（真）（k = 0 のとき）"]);
}

/// 決められない・足りないときは、真とも偽とも言わず、足りないものを書く
#[test]
fn refusals() {
    // 中身の行が無い名前は、種類を決める行（宣言。declaration_rows.rs）
    says(&["K は対称行列"], &["種類を決める行"]);
    says(&["A=⟦1,2,3;2,3,4⟧", "A は対称行列"], &["2×3"]);
    says(&["R=(⦃(1,1),(2,2)⦄)", "R は同値関係"], &["集合を書いてください"]);
    says(&["A=⟦0,1;-1,0⟧", "A は対角化可能"], &["実数の範囲", "複素数の範囲"]);
    says(&["A=(⦃1,2⦄)", "B=(⦃2,3⦄)", "A と B は独立"], &["Ω"]);
    says(&["p=(1,i)", "q=(i,1)", "p と q は直交する"], &["内積"]);
    for rows in [&["K は対称行列"][..], &["A=⟦0,1;-1,0⟧", "A は対角化可能"], &["p=(1,i)", "q=(i,1)", "p と q は直交する"]] {
        assert_eq!(truth(&kind(rows)), None, "{rows:?}");
    }
}

/// ただの文章・今までの言葉を、取り違えない
#[test]
fn other_sentences_are_left_alone() {
    for rows in [&["これは説明の文です"][..], &["速さ v=3"], &["A=⟦1,2;2,3⟧", "A は大きい"], &["f(x)=x^(2)", "f は良い関数"]] {
        assert_eq!(truth(&kind(rows)), None, "{rows:?}: {}", kind(rows));
    }
    says(&["1+1"], &["z = f(x, y)"]);
    // 関数・数列・複素関数の言葉は、今までの段が答える
    says(&["f(x)=x^(3)", "f は奇関数"], &["成り立つ（真）"]);
    says(&["a_(n)=((1)/(n))", "a_(n) は収束する"], &["成り立つ（真）"]);
    says(&["f(z)=z^(2)", "f は正則関数"], &["成り立つ（真）"]);
    says(&["f(x)=x^(2)", "f は x=0 で極小"], &["成り立つ（真）", "狭義"]);
}

/// 途中で見つけた誤り: 座標の無い文が 3 つ以上つながって成り立たないときは、空集合でなく偽
#[test]
fn joined_numbers_are_false_and_not_an_empty_set() {
    assert_eq!(truth(&kind(&["2+2=4∧1+1=3∧1+2=4"])), Some(false));
    assert_eq!(truth(&kind(&["2+2=4∧1+1=2∧1+2=3"])), Some(true));
    // 座標のある連立は、今までどおり空集合
    says(&["x=1∧x=2∧y=0"], &["空集合"]);
}

/// v ≠ 0 ∧ Av = λv の ∧ を、外積と読まない
#[test]
fn eigenvector_formula() {
    assert_eq!(truth(&kind(&["A=⟦2,1;1,2⟧", "(1,-1)≠0∧A(1,-1)=(1)*(1,-1)"])), Some(true));
    assert_eq!(truth(&kind(&["A=⟦2,1;1,2⟧", "(1,-1)≠0∧A(1,-1)=(3)*(1,-1)"])), Some(false));
}

/// 点の名前からできたベクトル AB。3 つ以上を並べた「u は a, b と直交する」は、a と b のことを言わない
#[test]
fn vectors_between_points() {
    let points = ["A=(0,0)", "B=(1,2)", "C=(3,0)", "D=(5,4)"];
    assert_eq!(truth(&kind(&[&points[..], &["{vec_AB} と {vec_CD} は平行"]].concat())), Some(true));
    assert_eq!(truth(&kind(&[&points[..], &["{vec_AB} と {vec_CD} は垂直"]].concat())), Some(false));
    assert_eq!(truth(&kind(&["u=(1,1,1)", "u は (1,-1,0),(1,0,-1) と直交する"])), Some(true));
    // ほかの段の英語の言葉を、数の主張と読まない
    says(&["[0,1]×[0,1] iscompact"], &["成り立つ（真）"]);
}

/// 定義の中だけにあるスライダーも、行が使ったスライダーに数える（数えないと、動かしても前の値の答えが画面に残る）
#[test]
fn sliders_inside_definitions_are_counted() {
    for rows in [
        &["A=⟦1,1;0,a⟧", "A は対角化可能"][..],
        &["A=⟦1,1;0,a⟧", "A は対称行列"],
        &["f(x)= sin (ax)", "f は y''=-4y の解"],
        &["u(x,y)=x^(2)-ay^(2)", "u は調和関数"],
        &["B=⟦1,1;0,a⟧", "A=B+B", "A は対角化可能"],
        &["v_1=(1,a)", "v_2=(1,2)", "v_1,v_2 は一次独立"],
    ] {
        let s = Sheet::new(rows).set("line", true).param("a", 2.0).param("b", 3.0);
        let used = s.mesh(rows.len() - 1).used_params();
        assert_eq!(used, "a", "{rows:?}");
    }
}
