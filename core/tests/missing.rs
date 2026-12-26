//! 欠測 $\mathrm{NA}$（`missing.rs`）: 0 や除外にせず「決まらない」と言う。使わない成分・要素・場合が欠測なら、そのまま計算する。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let c = parts.into_iter().fold(Sets::new(), |c, p| match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
        Some((n, v)) => c.slider(n, v),
        None => c.def(p),
    });
    (c, row)
}

fn value(text: &str) -> Result<f64, String> {
    let (c, row) = ctx(text);
    let kind = c.read(&row)?;
    c.mesh(&row).values().get(5).copied().ok_or(kind)
}

#[track_caller]
fn undecided(rows: &[&str]) {
    let wrong: Vec<String> = rows.iter().map(|r| (r, value(r))).filter(|(_, g)| !g.as_ref().is_err_and(|e| e.contains("欠測"))).map(|(r, g)| format!("{r}: {g:?}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

#[track_caller]
fn values(rows: &[(&str, f64)]) {
    let wrong: Vec<String> = rows.iter().map(|(r, w)| (r, w, value(r))).filter(|(_, w, g)| !g.as_ref().is_ok_and(|g| (g - *w).abs() <= 1e-9 * w.abs().max(1.0))).map(|(r, w, g)| format!("{r}\n    答え {w}、値 {g:?}")).collect();
    assert!(wrong.is_empty(), "{} 件:\n{}", wrong.len(), wrong.join("\n"));
}

/// 3 の倍数の番号だけ欠測の列
const B: &str = "b_(i)=@cases(i^2, mod(i,3)>0; {NA}, mod(i,3)=0),1<=i<=8";

#[test]
fn a_calculation_that_uses_a_missing_value_is_undecided() {
    let b = |row: &str| format!("{B} ; {row}");
    let own: Vec<String> = ["b_(3)", "b_(6)+1", "0*b_(3)", "b_(3)-b_(3)", "@sum(i,1,4) b_(i)", "@prod(i,1,3) b_(i)", "@max(i∈ℤ∩[1,3]) b_(i)", "abs(b_(3))"].map(b).to_vec();
    undecided(&own.iter().map(String::as_str).collect::<Vec<_>>());
    let l = |row: &str| format!("L=[5,{{NA}},7,9] ; {row}");
    let own: Vec<String> = ["{mean}(L)", "{median}(L)", "{var}(L)", "L_(2)"].map(l).to_vec();
    undecided(&own.iter().map(String::as_str).collect::<Vec<_>>());
    undecided(&["{NA}", "min(3,{NA})", "{NA}^0", "p=(2,{NA}) ; abs(p)", "A=⟦1,{NA};2,3⟧ ; @det(A)+0"]);
}

#[test]
fn the_other_parts_are_still_computed() {
    let b = |row: &str| format!("{B} ; {row}");
    values(&[
        (&b("b_(4)"), 16.0),
        (&b("b_(1)+b_(2)"), 5.0),
        (&b("@sum(k,1,2) b_(3k-1)"), 29.0),
        (&b("@max(i∈ℤ∩[4,5]) b_(i)"), 25.0),
        ("L=[5,{NA},7,9] ; L_(1)+L_(4)", 14.0),
        ("L=[5,{NA},7,9] ; {length}(L)", 4.0),
        ("p=(2,{NA}) ; 3p_(1)", 6.0),
        ("A=⟦1,{NA};2,3⟧ ; A_(2,1)", 2.0),
        ("f(s)=@cases(s,s>0;{NA},s<=0) ; f(2)", 2.0),
        ("f(s)=@cases(s,s>0;{NA},s<=0) ; g(t)=f(t)+f(t+1) ; g(2)", 5.0),
        // NA と続けて打った文字は、今までどおり積
        ("N=3 ; A=4 ; N A", 12.0),
    ]);
    undecided(&["f(s)=@cases(s,s>0;{NA},s<=0) ; f(-2)", "f(s)=@cases(s,s>0;{NA},s<=0) ; g(t)=f(t)+f(t+1) ; g(-1/2)"]);
}

/// 記号そのものを決める・比べる行は、値にも真偽にもしない
#[test]
fn the_symbol_is_not_a_name_to_define() {
    for row in ["{NA}=3", "{NA}={NA}", "{NA}∈⦃1,2⦄", "¬({NA}=3)", "{NA}>2"] {
        let got = Sets::new().read(row);
        assert!(got.as_ref().is_err_and(|e| e.contains("欠測")), "{row}: {got:?}");
    }
    let got = Sets::new().def(B).read("b_(3)<=5");
    assert!(got.as_ref().is_err_and(|e| e.contains("欠測")), "{got:?}");
    // 決めていない文字の誤りは、その文字のまま
    let got = Sets::new().def(B).read("b_(3)+q");
    assert!(got.is_err());
    let got = Sets::new().read("q+1");
    assert!(got.as_ref().is_err_and(|e| e.contains("'q'")), "{got:?}");
}

fn scene(text: &str) -> Scene {
    let (c, row) = ctx(text);
    match c.plot(&row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(_) => panic!("{row} が図でない"),
        Err(e) => panic!("{row}: {e}"),
    }
}

#[test]
fn pictures_tell_missing_values_from_empty_cells() {
    // i = j は欠測、i > j は範囲の外（空欄）
    let s = scene("T_(ij)=@cases({NA}, i=j; i+j, i≠j),1<=i<=j<=3");
    let cells = s.cells.as_ref().unwrap();
    // 下の行から: 3 行目・2 行目・1 行目
    assert_eq!(cells.texts, ["", "", "NA", "", "NA", "5", "NA", "3", "4"]);
    assert!(s.notes.iter().any(|n| n.contains("NA は欠測") && n.contains("空欄")), "{:?}", s.notes);
    // 番号 1 つの列: 欠測の番号を言い、点は描かない
    let s = scene(B);
    assert!(s.notes.iter().any(|n| n.contains("3, 6") && n.contains("欠測")), "{:?}", s.notes);
    assert!(s.notes.iter().any(|n| n.contains("b_3 = NA")), "{:?}", s.notes);
    assert_eq!(s.points.iter().map(|l| l.points.len() / 3).sum::<usize>(), 6);
    // 図の座標に使う成分が欠測の点だけ、描かない
    let s = scene(&format!("{B} ; p_(i)=(i,b_(i)),1<=i<=8"));
    assert_eq!(s.points.iter().map(|l| l.points.len() / 3).sum::<usize>(), 6);
    assert!(s.notes.iter().any(|n| n.contains("欠測（NA）の 2 個")), "{:?}", s.notes);
    // 欠測の無い表は、今までどおり
    let s = scene("T_(ij)=i+j,1<=i<=j<=3");
    assert!(!s.notes.iter().any(|n| n.contains("欠測")), "{:?}", s.notes);
}
