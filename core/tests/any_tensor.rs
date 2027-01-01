//! 成分を決めていないテンソル・ベクトル場・微分形式・計量の公式（core/src/any_tensor.rs）と、曲面・計量の教科書の書き方。
//!
//! `data/any_tensor.tsv`: 組 <TAB> 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$a=2` はスライダー）。
//! 答え: 真・偽／条件（どの成分でもの式ではない、条件か名前を決める式）／次元（次元か次数で変わる）。答えは手計算か、教科書の定義から

#[path = "common/view.rs"]
mod view;

use view::Sheet;

const TABLE: &str = include_str!("data/any_tensor.tsv");

fn kind(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut sheet = Sheet::new(&rows).set("line", true);
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        sheet = sheet.param(n, v.parse().unwrap());
    }
    sheet.read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

#[track_caller]
fn check(group: &str) {
    let rows: Vec<(&str, &str)> = TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).filter_map(|l| {
        let mut c = l.splitn(3, '\t');
        (c.next() == Some(group)).then(|| (c.next().unwrap(), c.next().unwrap()))
    }).collect();
    assert!(rows.len() > 5, "{group} の行が少ない: {}", rows.len());
    // 図も描く方程式の行は、種類の文の中で真偽を言う
    let word = |want: &str| -> &[&str] {
        match want {
            "真" => &["成り立つ（真）", "真。恒等式"],
            "偽" => &["成り立たない（偽）", "恒等式としては偽"],
            "条件" => &["条件の式か、名前を決める式"],
            "次元" => &["によります。"],
            other => panic!("表の答え {other}"),
        }
    };
    let bad: Vec<String> = rows.iter().map(|(w, r)| (w, r, kind(r))).filter(|(w, _, k)| !word(w).iter().any(|x| k.contains(x))).map(|(w, r, k)| format!("{r}\n    答え {w}、出たもの {k}")).collect();
    assert!(bad.is_empty(), "{group}: {} 行のうち {} 行が違う:\n{}", rows.len(), bad.len(), bad.join("\n"));
}

#[test]
fn permutation_symbols() {
    check("イプシロン");
}

#[test]
fn cartesian_tensors() {
    check("直交座標");
}

#[test]
fn conditions_in_the_rows_above() {
    check("上の行の条件");
}

#[test]
fn metrics_and_curvature() {
    check("計量と曲率");
}

#[test]
fn vector_fields() {
    check("場の演算");
}

#[test]
fn differential_forms() {
    check("微分形式");
}

#[test]
fn metrics_with_coordinates() {
    check("座標の計量");
}

#[test]
fn surfaces() {
    check("曲面");
}

#[test]
fn rows_that_are_not_identities() {
    check("公式でない行");
}

/// スライダーの値では、成り立たない式を「偽」と言わない（値の決まった式は、ほかの道が読む）
#[test]
fn sliders_only_confirm() {
    assert!(kind("$lambda=2 ; $mu=3 ; {sigma}_(ij)= {lambda} {varepsilon}_(kk) @cdiff(ij) +2 mu {varepsilon}_(ij) ; {sigma}_(kk)=(3 {lambda} +2 mu ) {varepsilon}_(kk)").contains("（真）"));
    assert!(!kind("$lambda=0 ; $mu=3 ; {sigma}_(ij)= {lambda} {varepsilon}_(kk) @cdiff(ij) +2 mu {varepsilon}_(ij) ; {sigma}_(kk)=( {lambda} +2 mu ) {varepsilon}_(kk)").contains("（偽）"));
}

/// 名前に値を決めた行があれば、今までの道の答え
#[test]
fn rows_with_values_keep_their_answers() {
    assert!(kind("A= ⟦1,2;3,4⟧ ; B= ⟦0,1;1,0⟧ ; @tr (AB)=5").contains("（真）"));
    assert!(kind("T= ⟦1,2;2,5⟧ ; T_(ij)=T_(ji)").contains("（真）"));
    assert!(kind("T= ⟦1,2;3,5⟧ ; T_(ij)=T_(ji)").contains("（偽）"));
    assert!(kind("{omega} =x dy ; d {omega} =dx∧dy").contains("（真）"));
}
