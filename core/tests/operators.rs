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
        (vec!["@lpnorm(a,2) , a_(n)=((1)/(n))"], "\\sqrt{\\frac{\\pi^{2}}{6}}"),
        (vec!["a=(1,((1)/(2)),((1)/(4)),…)", "@lpnorm(a,1)"], "2"),
        (vec![D, "g(x)=D^(2)(x^(3))", "g(2)"], "12"),
        (vec![D, "g(x)=D(x^(3))", "g(2)"], "12"),
        (vec![S, a, "b_(n)=S @falling(a,n)", "b_4"], "\\frac{1}{3}"),
        (vec!["(Tf)(x)= @int(t,0,x)(f(t))", "f(x)=x^(2)", "(Tf)(2)"], "\\frac{8}{3}"),
        (vec!["@dot(f,g) = @int(x,0,1)(f(x)g(x))", "@norm(x)"], "\\frac{\\sqrt{3}}{3}"),
        (vec!["@dot(f,g) = @int(x,0,1)(f(x)g(x))", D, "@dot(D(x^(2)),x)"], "\\frac{2}{3}"),
    ] {
        assert_eq!(exact(&rows), want, "{rows:?}");
    }
    check(&[
        (&[a, "@lpnorm(a,1)"], &["ノルムは ∞", "ℓ^1 に入りません"]),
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
        (&[D, "{repr}(D,3)"], &["左上 3×3", "もとの作用素のものとは限りません"]),
        // 決まっていないもの・足りないものは、何が足りないかを言う
        (&["S @falling(a,n) =a_(n-1)"], &["誤り", "1 番目の項の行"]),
        (&[D, S, "D(S(a))=a"], &["誤り", "混ざっています"]),
        (&["a=(1,5,2,…)"], &["誤り", "規則が読み取れません"]),
        (&["@dot(a,b) = @sum(n,1,∞) ((a_(n)b_(n))/(n))", S, T, "@dot(S(a),b) = @dot(a,T(b))"], &["誤り", "重み"]),
        (&["a_(n)=((sin (n))/(n))", "a∈ {ell} ^(1)"], &["決められません", "!（真）", "!（偽）"]),
        (&["N(p)=p p'", "N(2p)=4N(p)"], &["決められません", "!（真）", "!（偽）"]),
    ]);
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
