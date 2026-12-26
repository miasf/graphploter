//! 文書 37 の LN7: 数列・多項式・関数の作用素。
//!
//! 文の答えは手計算で決めた表 `data/operators.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/operators.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexOperators.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::scene::Scene;
use view::Sheet;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/operators.tsv"), include_str!("data/operators.txt"));
}

/// 最後の行の種類の文と注
fn read(rows: &[&str]) -> String {
    match Sheet::new(rows).read(rows.len() - 1) {
        Err(e) => format!("誤り: {e}"),
        Ok(l) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", l.kind)
        }
    }
}

fn last(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

/// 最後の行の厳密値の LaTeX
fn exact(rows: &[&str]) -> String {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let r = evaluate(&own[0], &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        o => format!("{o:?}"),
    }
}

/// 行ごとに、文の中にあるはずの語（`!` で始まるものは、あってはいけない語）
fn check(cases: &[(&[&str], &[&str])]) {
    let mut wrong = Vec::new();
    for (rows, want) in cases {
        let got = read(rows);
        for w in *want {
            let ok = w.strip_prefix('!').map_or_else(|| got.contains(w), |w| !got.contains(w));
            if !ok {
                wrong.push(format!("{rows:?}\n    「{w}」: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const S: &str = "S(a)=(0,a_1,a_2,…)";
const T: &str = "T(a)=(a_2,a_3,…)";
const D: &str = "D(p)=p'";
const M: &str = "M(p)=xp";

/// 有限次元と違う所を、作用素の行の下に言う。言えないものは言わない
#[test]
fn definitions_say_how_infinite_dimensions_differ() {
    check(&[
        (&[S], &["数列の作用素 S の定義", "S(a) = (0, a₁, a₂", "単射（", "全射でない（(1, 0, 0, …) になる a は無い）", "固有値が無い", "長さを変えない", "!有界でない"]),
        (&[T], &["単射でない（(1, 0, 0, …) が 0 に写る）", "全射", "!全射でない", "|λ| < 1", "!固有値が無い"]),
        (&["D @falling(a,n) =na_(n)"], &["対角の成分 1, 2, 3, 4", "ℓ² で有界でない", "単射（", "!全射でない"]),
        (&["D @falling(a,n) =((a_(n))/(n))"], &["対角の成分 1, 1/2, 1/3, 1/4", "0 は固有値でない", "!有界でない（"]),
        // 差分は、全部の数列の上では単射でない（全部 1 の数列）。1 つの項だけで終わる数列では言えない
        (&["F @falling(a,n) =a_(n+1)-a_(n)"], &["単射でない（0 に写る数列が 1 次元", "全射", "!固有値"]),
        // 番号 3 だけ 0 を掛ける
        (&["K @falling(a,n) =(n-3)a_(n)"], &["(0, 0, 1, 0, …) が 0 に写る", "(0, 0, 1, 0, …) になる a は無い", "!いつも一緒"]),
        (&["N @falling(a,n) =a_(n)^(2)"], &["a₁²", "線型でない（a = (1, 0, 0, …) のとき"]),
        (&["G @falling(a,n) =a_(n)+1"], &["線型でない（0 が 0 に写らない）", "!単射"]),
        (&[D], &["多項式の作用素 D の定義", "p′(x)", "核は span{1}", "全射", "!全射でない", "固有値は 0 だけ", "有界でない"]),
        (&[D, M], &["x p(x)", "多項式の上で単射", "全射でない（1 になる p は無い）", "固有値が無い", "!有界でない"]),
        (&["E(p)=p(x+1)"], &["p(x+1)", "単射", "全射", "固有値は 1 だけ", "有界でない"]),
        (&["J(p)= @int(t,0,x)(p(t))"], &["単射", "全射でない（1 になる p は無い）", "固有値が無い", "!有界でない"]),
        (&["L(p)=(1-x^(2))p''-2xp'"], &["固有値は 0, −2, −6, −12, −20, …"]),
        (&["Q(p)=p(2x)-4p"], &["核は span{x²}", "固有値は −3, −2, 0, 4, 12, …"]),
        (&["N(p)=p p'"], &["線型でない（p = x のとき"]),
        (&["G(p)=p'+1"], &["線型でない"]),
    ]);
}

#[test]
fn values_go_on_to_the_ordinary_calculation() {
    let a = "a_(n)=((1)/(n))";
    for (rows, want) in [
        (vec![T, a, "T @falling(a,3)"], "\\frac{1}{4}"),
        (vec!["T @falling(a,n) =a_(n+1)", "a_(n)=((1)/(2^(n)))", "T @falling(a,3)"], "\\frac{1}{16}"),
        (vec![a, "@lpnorm(a,2)"], "\\sqrt{\\frac{\\pi^{2}}{6}}"),
        (vec![a, "@lpnorm(a,∞)"], "1"),
        (vec!["a_(n)=((n)/(2^(n)))", "@lpnorm(a,∞)"], "\\frac{1}{2}"),
        (vec!["a_(n)=((n)/(n+1))", "@lpnorm(a,∞)"], "1"),
        (vec!["a_(n)=(((-1)^(n))/(2^(n)))", "@lpnorm(a,1)"], "1"),
        (vec![a, "b_(n)=((1)/(n+1))", "@dot(a,b)"], "1"),
        (vec!["@lpnorm(a,2) , a_(n)=((1)/(n))"], "\\sqrt{\\frac{\\pi^{2}}{6}}"),
        (vec!["a=(1,((1)/(2)),((1)/(4)),…)", "@lpnorm(a,1)"], "2"),
        (vec![D, "g(x)=D^(2)(x^(3))", "g(2)"], "12"),
        (vec![D, "g(x)=D(x^(3))", "g(2)"], "12"),
        (vec!["(Tf)(x)= @int(t,0,x)(f(t))", "f(x)=x^(2)", "(Tf)(2)"], "\\frac{8}{3}"),
        (vec!["@dot(f,g) = @int(x,0,1)(f(x)g(x))", "@norm(x)"], "\\frac{\\sqrt{3}}{3}"),
        (vec!["@dot(f,g) = @int(x,0,1)(f(x)g(x))", D, "@dot(D(x^(2)),x)"], "\\frac{2}{3}"),
    ] {
        assert_eq!(exact(&rows), want, "{rows:?}");
    }
    check(&[
        (&[a, "@lpnorm(a,1)"], &["ノルムは ∞", "ℓ¹ に入りません"]),
        (&[S, a, "b_(n)=S @falling(a,n)", "3b_4=1"], &["（真）"]),
        (&[S, a, "b_(n)=S @falling(a,n)", "4b_4=1"], &["（偽）"]),
        (&[S, a, "b_(n)=S @falling(a,n)", "3b_4=1+1/2^(60)"], &["（偽）"]),
        (&["a_(n)=n", "@lpnorm(a,∞)"], &["ノルムは ∞"]),
        (&[a, "@lpnorm(a,1) <∞"], &["（偽）"]),
        (&[a, "@lpnorm(a,2) <∞"], &["（真）"]),
    ]);
}

#[test]
fn commutators_kernels_and_corners() {
    check(&[
        (&[D, M, "[D,M]"], &["= p(x)"]),
        (&[D, M, "MD"], &["x p′(x)", "固有値は 0, 1, 2, 3, 4, …"]),
        (&[D, "@ker D^(2)"], &["span{1, x}（2 次元）"]),
        (&[D, M, "Im M"], &["1 次元（例: 1）"]),
        (&[S, "Im S"], &["(1, 0, 0, …)"]),
        (&[S, "S^(2)"], &["(0, 0, a₁, a₂, a₃, …)"]),
        (&[S, "S(b)"], &["(0, b₁, b₂"]),
        (&[D, "{repr}(D,3)"], &["左上 3×3", "元の作用素と違う"]),
        (&["a=(1,((1)/(2)),((1)/(4)),…)"], &["aₙ = 2(1/2)ⁿ", "n は 1 から"]),
        // 決まっていないもの・足りないものは、何が足りないかを言う
        (&["S @falling(a,n) =a_(n-1)"], &["誤り", "1 番目の項の行"]),
        (&[D, S, "D(S(a))=a"], &["誤り", "混ざっています"]),
        // 0 で割る項のある作用素
        (&["A @falling(a,n) =((a_(n))/(n-1))"], &["誤り", "1 番目の項が決まりません"]),
        (&["A @falling(a,n) =((a_(n))/(n-40))"], &["誤り", "40 番目の項が決まりません"]),
        (&[D, M, "D(M(p))(x)=xp'(x)+p(x)"], &["（真）"]),
        (&[D, M, "D(M(p))(x)=xp'(x)"], &["（偽）"]),
        (&["T @falling(a,n) =a_(n+1)", "a_(n)= sqrt(2)^(n)", "T(a)= sqrt(2)a"], &["（真）"]),
        (&["a=(1,5,2,…)"], &["誤り", "規則が読み取れません"]),
        (&["@dot(a,b) = @sum(n,1,∞) ((a_(n)b_(n))/(n))", S, T, "@dot(S(a),b) = @dot(a,T(b))"], &["誤り", "重み"]),
        (&["a_(n)=((sin (n))/(n))", "a∈ {ell} ^(1)"], &["決められません", "!（真）", "!（偽）"]),
        // 決まっていない関数の積の積分は、式のまま書けない
        (&["J(p)= @int(t,0,x)(p(t))", "J(pq)=J(q p)"], &["決められません", "!（真）", "!（偽）"]),
        (&["A(p)=p(0)", "@ker A"], &["無限次元"]),
        // 漸化式で決めた数列は、項だけ取り出せる。好きな数列に替えた反例では、偽と言わない
        (&[T, "a_1=1", "a_(n+1)=((1)/(2))a_(n)", "T(a)=a"], &["決められません", "!（偽）"]),
    ]);
}

/// 直交の列への射影: $\\langle f,s_k\\rangle$ を正確に積分して、項の和の式に
#[test]
fn projections_onto_orthogonal_functions() {
    let whole = "@dot(f,g) = @int(x,- pi,pi)(f(x)g(x))";
    let s = "s_(k)(x)= sin (kx)";
    let sum = |n: &str| format!("y= @sum(k,1,{n}) ((@dot(f,s_(k)))/(@dot(s_(k),s_(k))))s_(k)(x)");
    let p = "P(f)(x)= @sum(k,1,3) ((@dot(f,s_(k)))/(@dot(s_(k),s_(k))))s_(k)(x)";
    let legendre = ["@dot(f,g) = @int(x,-1,1)(f(x)g(x))", "p_0(x)=1", "p_1(x)=x", "p_2(x)=((3x^(2)-1)/(2))"];
    let part = |f: &str| (0..3).map(|k| format!("((@dot({f},p_{k}))/(@dot(p_{k},p_{k})))p_{k}(x)")).collect::<Vec<_>>().join("+");
    let mut cases: Vec<(Vec<String>, &str)> = Vec::new();
    let own = |rows: &[&str], last: &str| rows.iter().map(|r| r.to_string()).chain([last.to_string()]).collect::<Vec<_>>();
    // x = 2 sin x − sin 2x + (2/3) sin 3x − …
    let at = [whole, s, "f(x)=x"];
    cases.push((own(&at, "@sum(k,1,3) ((@dot(f,s_(k)))/(@dot(s_(k),s_(k))))s_(k)(x)=2 sin x- sin (2x)+((2)/(3)) sin (3x)"), "（真）"));
    cases.push((own(&at, "@sum(k,1,3) ((@dot(f,s_(k)))/(@dot(s_(k),s_(k))))s_(k)(x)=2 sin x+ sin (2x)+((2)/(3)) sin (3x)"), "（偽）"));
    // 2 回射影しても同じ・x² は偶関数なので sin だけの列へは 0
    cases.push((own(&[whole, s, p, "f(x)=x"], "P(P(f))=P(f)"), "（真）"));
    cases.push((own(&[whole, s, p, "f(x)=x"], "P(f)=f"), "（偽）"));
    cases.push((own(&[whole, s, p, "g(x)=x^(2)"], "P(g)=0"), "（真）"));
    cases.push((own(&[whole, s, p, "g(x)=x^(2)"], "P(g)=g"), "（偽）"));
    // ルジャンドルの多項式の 2 次までへ: x³ → (3/5)x
    cases.push((own(&[&legendre[..], &["h(x)=x^(3)"]].concat(), &format!("{}=((3)/(5))x", part("h"))), "（真）"));
    cases.push((own(&[&legendre[..], &["h(x)=x^(3)"]].concat(), &format!("{}=((1)/(3))x", part("h"))), "（偽）"));
    for (rows, want) in cases {
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let got = read(&rows);
        assert!(got.contains(want), "{rows:?}: {got}");
    }
    let row = sum("3");
    assert!(read(&[whole, s, "f(x)=x", &row]).starts_with("y = f(x"), "{}", read(&[whole, s, "f(x)=x", &row]));
    // 上の端がスライダー
    let row = sum("m");
    let l = Sheet::new(&[whole, s, "f(x)=x", &row]).param("m", 5.0).read(3).unwrap();
    assert!(l.used_params.contains(&"m".to_string()), "{:?}", l.used_params);
}

/// 書き直した定義 g(x)=D(…) を使う行は、消えた名前とスライダーも使ったと数える（値が変わったら計算し直す）
#[test]
fn rewritten_definitions_keep_their_names() {
    let l = Sheet::new(&[D, "q(x)=x^(3)-kx", "g(x)=D(q)", "y=g(x)"]).param("k", 2.0).read(3).unwrap();
    for n in ["D", "g", "q"] {
        assert!(l.used.contains(&n.to_string()), "{n}: {:?}", l.used);
    }
    assert!(l.used_params.contains(&"k".to_string()), "{:?}", l.used_params);
    let l = Sheet::new(&[D, "q(x)=x^(3)-kx", "y=D(q)"]).param("k", 2.0).read(2).unwrap();
    assert!(l.used.contains(&"q".to_string()) && l.used_params.contains(&"k".to_string()), "{:?} {:?}", l.used, l.used_params);
    let l = Sheet::new(&[T, "a_(n)=((1)/(n))", "T @falling(a,3)"]).read(2).unwrap();
    assert!(l.used.contains(&"T".to_string()) && l.used.contains(&"a".to_string()), "{:?}", l.used);
}

/// 漸化式で決めた数列の項は、今までの道が値を出す
#[test]
fn terms_of_recurrences_have_values() {
    let s = |row: &str| Sheet::new(&[T, "a_(n+1)=((1)/(2))a_(n)", row]).param("a1", 1.0).read(2).map(|l| l.kind);
    assert!(s("8T @falling(a,3)=1").unwrap().contains("（真）"), "{:?}", s("8T @falling(a,3)=1"));
    assert!(s("7T @falling(a,3)=1").unwrap().contains("（偽）"), "{:?}", s("7T @falling(a,3)=1"));
}

/// 作用素の行が無い一覧・ふつうの関数は、今までのまま
#[test]
fn ordinary_rows_are_not_taken() {
    for (rows, want) in [
        (vec!["f(a)=a(x+1)", "f(2)"], "2x+2"),
        (vec!["f(a)=a^(2)+1", S, "f(3)"], "10"),
        (vec!["h(p)=2p", D, "h(3)"], "6"),
        (vec!["g(x)=x^(2)", D, "g(3)"], "9"),
    ] {
        assert_eq!(exact(&rows), want, "{rows:?}");
    }
    check(&[
        (&["M(p)=xp"], &["M の定義", "!作用素"]),
        (&["T(a)=2a"], &["T の定義", "!作用素"]),
        // 関数を受け取る一般の定義（文書 29）
        (&["E(f)= @int(x,0,1)(f(x))"], &["E(f) の定義", "!作用素"]),
        (&["E(f)= @int(x,0,1)(f(x)^(2))"], &["E(f) の定義", "!作用素"]),
        // 汎関数の微分（文書 41 の CG2）
        (&["J(u)= @int(x,0,1)((u^(2)+u'^(2)))", D, "(({delta} J)/({delta} u))"], &["!誤り"]),
        (&["E(f)= @int(x,0,1)(sqrt(1+f(x)^(4)))", "g(x)=x", "E(g)"], &["!誤り"]),
        (&["f(x)=x", "@lpnormon(f,2,[0,1])"], &["L^p ノルムの値"]),
        (&["@lap (p)=p^(2)"], &["!作用素"]),
    ]);
}

/// ▶ で、項が元の場所から動く。左へずらすと a₁ が消え、右へずらすと 1 番目が 0
#[test]
fn terms_move_from_their_old_places() {
    let s = last(&[T]);
    assert!(s.labels.iter().any(|l| l.text == "消える"));
    let f = s.frames.as_ref().unwrap();
    assert!(f.texts.last().unwrap().contains("a₁"), "{:?}", f.texts.last());
    assert_eq!(s.handles.len(), 8);
    let s = last(&[S]);
    assert!(!s.labels.iter().any(|l| l.text == "消える"));
    assert!(s.labels.iter().any(|l| l.text == "0"));
    // つかんだ高さが、下の段にも出る
    let top = |v: f64| {
        let s = Sheet::new(&[S]).set("seq0", v).scene(0);
        s.fills.iter().filter(|l| l.role == graph_core::scene::Role::Main).map(|l| l.points.chunks(3).map(|p| p[1]).fold(f64::MIN, f64::max) - l.points.chunks(3).map(|p| p[1]).fold(f64::MAX, f64::min)).next().unwrap()
    };
    assert!((top(0.5) * 2.0 - top(1.0)).abs() < 1e-9);
    // 行列のマス目: x の列に 1、x² の列に 2
    let s = last(&[D]);
    let c = s.cells.unwrap();
    assert_eq!((c.raster.w, c.texts[5 * 6 + 1].as_str(), c.texts[4 * 6 + 2].as_str()), (6, "1", "2"));
}
