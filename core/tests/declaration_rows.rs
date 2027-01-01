//! 名前の種類だけを決める行（宣言の行）: その行に出る文と、宣言を条件にした主張（表は `data/declaration_rows.tsv`。行の文は `data/declaration_rows.txt` で、
//! web/src/lib/declarationRowsTable.test.ts が作る）。読むのは `core/src/declaration_rows`

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

/// 終わりの行の種類の文と注（前の行も、画面と同じく上から読む）
fn told(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let sheet = sliders.iter().filter_map(|s| s[1..].split_once('=')).fold(Sheet::new(&rows).set("line", true), |s, (n, v)| s.param(n, v.parse().expect("スライダーの値")));
    for k in 0..rows.len() - 1 {
        let _ = sheet.read(k);
    }
    match sheet.read(rows.len() - 1) {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            format!("{} ‖ {notes}", l.kind)
        }
        Err(e) => format!("誤り: {e}"),
    }
}

fn fits(want: &str, got: &str) -> bool {
    let (truth, falsehood) = (got.contains("（真）"), got.contains("（偽）"));
    match want {
        "真" => truth && !falsehood,
        "偽" => falsehood && !truth,
        _ => !truth && !falsehood && !got.starts_with("誤り"),
    }
}

#[test]
fn claims_use_declarations() {
    let lines = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect::<Vec<_>>();
    let (table, texts) = (lines(include_str!("data/declaration_rows.tsv")), lines(include_str!("data/declaration_rows.txt")));
    assert_eq!(table.len(), texts.len());
    let bad: Vec<String> = table.iter().zip(&texts).filter_map(|(row, text)| {
        let c: Vec<&str> = row.split('\t').collect();
        let got = told(text);
        (!fits(c[3], &got)).then(|| format!("{} 番 {text}\n    答え {}（{}）\n    今 {got}", c[0], c[3], c[4]))
    }).collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 宣言の行は誤りにならず、何を決めた行かを言う。関係の無い行・スライダーがあっても同じ
#[test]
fn declarations_say_what_they_fix() {
    for (row, want) in [
        ("f:X→Y", "f は X から Y への写像（種類を決める行）"),
        ("g:A→B", "g は A から B への写像（種類を決める行）"),
        ("T:V→W は線型", "T は V から W への線型写像（種類を決める行）"),
        ("f:X→Y は全単射", "f は X から Y への全単射（種類を決める行）"),
        ("{phi}:G→H は準同型", "φ は G から H への準同型（種類を決める行）"),
        ("(X,d) は距離空間", "(X, d) は距離空間（種類を決める行）"),
        ("(X, {cal_O} ) は位相空間", "(X, O) は位相空間（種類を決める行）"),
        ("( {Omega} , {cal_F} ,P)", "(Ω, F, P) は確率空間（種類を決める行）"),
        ("V は体 K 上のベクトル空間", "V は体K上のベクトル空間（種類を決める行）"),
        ("G は群", "G は群（種類を決める行）"),
        ("G はアーベル群", "G はアーベル群（種類を決める行）"),
        ("X,Y は独立", "X・Y は独立（種類を決める行）"),
        ("f∈C^(1)", "f は C¹ 級の関数（種類を決める行）"),
        ("f∈L^(2)(ℝ)", "f は L²(ℝ) の関数"),
        ("a_(n) は有界な数列", "a_n は有界な数列（種類を決める行）"),
        ("D は領域", "D は領域（種類を決める行）"),
        ("G=(V,E) はグラフ", "G = (V, E) はグラフ（種類を決める行）"),
        ("U⊂ℝ^(n) は開集合", "U ⊂ ℝⁿ は開集合（種類を決める行）"),
        ("A は対称行列", "A は対称行列（種類を決める行）"),
        ("f は連続関数", "f は連続関数（種類を決める行）"),
        ("X∼N( mu , sigma ^(2))", "X は分布 N(μ, σ²) に従う確率変数（種類を決める行）"),
        ("theta ∈(0, pi )", "θ の範囲の宣言（0 < θ < π）"),
        ("f,g はℝからℝへの写像", "f, g はℝからℝへの写像（種類を決める行）"),
        ("X∼ Po ( {lambda} )", "X は分布 Po(λ) に従う確率変数（種類を決める行）（λ は、"),
        ("X∼N(mu,1)", "X は分布 N(μ, 1) に従う確率変数（種類を決める行）（μ は、どの値でもと読みます。密度と標本を描くには、μ = … の行"),
        ("u,v∈V", "u・v は V の元（種類を決める行）"),
    ] {
        for line in [row.to_string(), format!("y=x^(2) ; {row}"), format!("$t=2 ; {row}")] {
            let got = told(&line);
            assert!(got.starts_with(want), "{line}\n    {got}");
        }
    }
}

/// 数に決めた名前の宣言は、そのことを添える。一部の文字に値のある範囲は、値が入っているかを言う
#[test]
fn declarations_with_values() {
    for (line, want) in [
        ("$G=3 ; G は群", "G = 3"),
        ("$a=2 ; a>0,b>0", "a = 2 は a > 0 を満たします"),
        ("$m=2 ; m,n∈ℤ", "m = 2 は m ∈ ℤ を満たします"),
        ("$m=0.5 ; m,n∈ℤ", "成り立たない（偽）。m = 0.5 は m ∈ ℤ を満たしません"),
        ("f(x)=x^(2) ; f∈C^(1)", "確かめていません"),
        // 中身を決めた名前の、わけのある誤りはそのまま
        ("A=⟦1,2,3;2,3,4⟧ ; A は対称行列", "2×3"),
    ] {
        let got = told(line);
        assert!(got.contains(want), "{line}\n    {got}");
    }
}

/// 本当に足りないものは、使う行が今までどおり言う
#[test]
fn what_is_missing_is_still_said() {
    assert!(told("f:X→Y").contains("集合 X・Y と f の式 を決める行を足してください"), "{}", told("f:X→Y"));
    assert!(told("X=⦃1,2,3⦄ ; f:X→Y").contains("集合 Y と f の式"));
    // 両側の集合が決まっていれば、足りない式を言う
    assert!(told("X=(⦃1,2⦄) ; Y=(⦃3,4⦄) ; f:X→Y").contains("決まりの行がありません"), "{}", told("X=(⦃1,2⦄) ; Y=(⦃3,4⦄) ; f:X→Y"));
    for line in ["f:X→Y ; f(A)", "A⊃B", "x⟂", "B は大きい"] {
        assert!(told(line).starts_with("誤り"), "{line}: {}", told(line));
    }
}
