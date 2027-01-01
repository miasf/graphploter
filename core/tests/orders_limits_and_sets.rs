//! 担当 rx1: 数列と極限・零点の重複度・集合の演算と量化の、教科書の書き方のままの行が、正しい答えになること。
//!
//! 文の答えは `data/orders_limits_and_sets.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/orders_limits_and_sets.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexOrdersLimitsAndSets.test.ts` が、今の変換と同じかを見る）
use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;

const BOX: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

/// 行 `row` を画面と同じ入口で描いて、決めた名前と値（スライダーの行）・種類の文（注も入る）を読む
fn drawn(defs: &str, row: &str, params: &Params) -> Option<(String, Complex64, String)> {
    graph_core::definitions(defs);
    let names: Vec<String> = params.keys().cloned().collect();
    let values: Vec<f64> = names.iter().flat_map(|n| [params[n].re, params[n].im]).collect();
    let m = graph_core::plot(
        row, &BOX, 20, 20, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .ok()?;
    let v = m.param_value();
    let value = if let [re, im] = v[..] { Complex64::new(re, im) } else { Complex64::new(f64::NAN, 0.0) };
    Some((m.param_name(), value, m.kind()))
}

/// 行の答えの文。`m={ord}_0f`・`z_1=i` のように式で決めた数も、画面と同じく値にして渡す
fn answer(defs: &[&str], row: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let mut params = Params::new();
    let mut lines: Vec<&str> = Vec::new();
    for d in defs {
        match d.split_once('=').filter(|(n, _)| !n.contains(['⇔', '('])).and_then(|(n, v)| Some((n, v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => {
                params.insert(n.replace(['_', '{', '}', ' '], ""), Complex64::new(v, 0.0));
            }
            None => lines.push(d),
        }
    }
    let all = lines.join("\n");
    let look = |row: &str, params: &Params, view: [f64; 6]| -> Result<String, String> {
        let mut own = [row.to_string()];
        let _defs = graph_core::generic::install(&all, &mut own, params)?;
        graph_core::views::look(&own[0], params, &Space::standard(), view, true, "line=true").map(|l| l.kind)
    };
    for l in &lines {
        let Some((n, _)) = l.split_once('=') else { continue };
        if n.contains(['(', '⇔', '⦃']) || l.contains(['⦃', '⟦']) || !look(l, &params, BOX).is_ok_and(|k| k.contains("パラメータ")) {
            continue;
        }
        if let Some((name, v, ..)) = drawn(&all, l, &params).filter(|x| !x.0.is_empty()) {
            params.insert(name, v);
        }
    }
    look(row, &params, [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0])
}

/// 表を分けて流す（1 つのテストが長くならないように）。「決められない」も落とす
fn table(part: usize) {
    const PARTS: usize = 16;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/orders_limits_and_sets.tsv")), pick(include_str!("data/orders_limits_and_sets.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む（スタックも大きくする）
    let wrong: Vec<String> = want.iter().zip(rows).filter_map(|(w, line)| {
        let w: Vec<&str> = w.split('\t').collect();
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            let mut parts: Vec<&str> = line.split(" ; ").collect();
            let row = parts.pop().unwrap();
            format!("{:?}", answer(&parts, row))
        }).unwrap().join().unwrap_or("落ちた".into());
        let other = if w[3] == "真" { "（偽）" } else { "（真）" };
        (!got.contains(&format!("（{}）", w[3])) || got.contains(other)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_written_form_gets_the_right_answer_01() {
    table(0);
}

#[test]
fn every_written_form_gets_the_right_answer_02() {
    table(1);
}

#[test]
fn every_written_form_gets_the_right_answer_03() {
    table(2);
}

#[test]
fn every_written_form_gets_the_right_answer_04() {
    table(3);
}

#[test]
fn every_written_form_gets_the_right_answer_05() {
    table(4);
}

#[test]
fn every_written_form_gets_the_right_answer_06() {
    table(5);
}

#[test]
fn every_written_form_gets_the_right_answer_07() {
    table(6);
}

#[test]
fn every_written_form_gets_the_right_answer_08() {
    table(7);
}

#[test]
fn every_written_form_gets_the_right_answer_09() {
    table(8);
}

#[test]
fn every_written_form_gets_the_right_answer_10() {
    table(9);
}

#[test]
fn every_written_form_gets_the_right_answer_11() {
    table(10);
}

#[test]
fn every_written_form_gets_the_right_answer_12() {
    table(11);
}

#[test]
fn every_written_form_gets_the_right_answer_13() {
    table(12);
}

#[test]
fn every_written_form_gets_the_right_answer_14() {
    table(13);
}

#[test]
fn every_written_form_gets_the_right_answer_15() {
    table(14);
}

#[test]
fn every_written_form_gets_the_right_answer_16() {
    table(15);
}

fn read(defs: &[&str], row: &str) -> String {
    answer(defs, row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn says(defs: &[&str], row: &str, words: &[&str]) {
    let k = read(defs, row);
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{defs:?} {row}: {k}");
    for w in words {
        assert!(k.contains(w), "{defs:?} {row}: 「{w}」が無い: {k}");
    }
}

/// 誤りの文は、何を足せばよいかを言う
#[test]
fn errors_say_what_to_add() {
    // S_n は対称群、n は「どの自然数でも」と読んで答える（textbook/letter_orders.rs）
    let k = read(&[], "abs(S_(n))=n^(2)");
    assert!(k.contains("（偽）。反例: n = 2"), "{k}");
    says(&["S_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄"], "abs(S_(n))=n^(2)", &["値が決まらない", "n = 3 のような行", "∀n ∈ ℕ"]);
    says(&[], "@sum(k,1,10) k^(2)+k", &["Σ の中身は、すぐ後ろの項 1 つだけ", "括弧で囲んで"]);
    says(&[], "@prod(j,1,5) j+j", &["Π の中身は、すぐ後ろの項 1 つだけ"]);
}

/// 番号の外に k が残った等式は、反例に同じ注を付ける
#[test]
fn a_letter_left_outside_the_sum_is_noted() {
    let (.., k) = drawn("", "@sum(k,1,10) k^(2)+k=440", &Params::new()).unwrap();
    assert!(k.contains("（偽）") && k.contains("括弧で囲んで"), "{k}");
    let (.., k) = drawn("", "@sum(k,1,10) (k^(2)+k)=440", &Params::new()).unwrap();
    assert!(k.contains("（真）") && !k.contains("括弧で囲んで"), "{k}");
}

/// 条件で書いた和 Σ_{d∣n} の番号は、外に残っていない
#[test]
fn letters_of_conditional_sums_are_inside() {
    let (.., k) = drawn("", "@sumset(d; d∣6) d=12", &Params::new()).unwrap();
    assert!(k.contains("（真）") && !k.contains("外に残って"), "{k}");
}

/// 3 項で決まらない並びは、続きの候補を 2 つ挙げて断る。4 項あれば、読んだ規則で答える
#[test]
fn three_terms_do_not_decide_a_rule() {
    says(&[], "a_(n)=[1,2,4,…]", &["3 項だけでは", "次は 8", "次は 7", "4 項目からも書く", "a_n = …"]);
    says(&[], "1,2,4,…", &["3 項だけでは", "次は 8", "次は 7"]);
    says(&[], "⦃1,2,4,…⦄", &["3 項だけでは"]);
    // 決まらない数列の行があっても、それを使わない行の答えは同じ
    assert!(read(&["c_(n)=[1,2,4,…]", "a_(n)=[1,2,4,8,…]"], "a_6=32").contains("（真）"));
    says(&["c_(n)=[1,2,4,…]"], "c_6=32", &["3 項だけでは"]);
    // 数列の行そのものも、規則の式の行として読む
    let k = read(&["a_(n)=[1,2,4,8,…]"], "a_(n)=[1,2,4,8,…]");
    assert!(k.contains("a の定義") && k.contains("4 項に合う規則 1/2·2^n"), "{k}");
    assert!(read(&["a_(n)=[1,2,4,8,…]"], "a_6=32").contains("（真）"));
    assert!(read(&["a_(n)=[1,2,4,8,…]"], "a_6=31").contains("（偽）"));
}

/// 上の端が番号の 1 次式の集合の個数
#[test]
fn counts_of_ranges_with_a_moving_end() {
    let a = ["A_(n)=⦃j∣(j∈ℤ)∧(1<=j<=2n)⦄"];
    assert!(read(&a, "@forall(n∈ℕ) abs(A_(n))=2n").contains("（真）"));
    assert!(read(&a, "@forall(n∈ℕ) abs(A_(n))=n").contains("（偽）"));
    // {3, …, n} の個数は、n = 1 で −1 でなく 0
    let b = ["T_(n)=⦃j∣(j∈ℤ)∧(3<=j<=n)⦄"];
    assert!(read(&b, "@forall(n∈ℕ) abs(T_(n))=n-2").contains("（偽）"));
}

/// 折れ目が区間の端か外にある |x| の一様収束（前は、区間の中に折れ目があるときだけ決まった）
#[test]
fn uniform_limits_on_one_side_of_a_fold() {
    let f = ["f_(n)(x)=abs(x)^(1+1/n)"];
    assert!(read(&f, "f_(n) は 0<=x<1 で abs(x) に一様収束する").contains("（真）"));
    assert!(read(&f, "f_(n) は -1<=x<=0 で abs(x) に一様収束する").contains("（真）"));
    assert!(read(&f, "f_(n) は x<=0 で abs(x) に一様収束する").contains("（偽）"));
}

/// 漸化式の和の番号と、書いた式の和の番号が同じ文字でも混ざらない
#[test]
fn sums_with_the_same_letter_stay_apart() {
    let b = ["B_0=1", "B_(n+1)=@sum(k,0,n) nCr(n,k) B_(k)"];
    assert!(read(&b, "@forall(n∈ℕ) B_(n)=1/e @sum(k,0,∞) k^(n)/k!").contains("（真）"));
    assert!(!read(&b, "@forall(n∈ℕ) B_(n)=1/e @sum(k,0,∞) k^(n+1)/k!").contains("（真）"));
    // a_n = 2^n。1 + n(n+1)/2 とは n = 3 で違う
    let a = ["a_0=1", "a_(n+1)=1+@sum(k,0,n) a_(k)"];
    assert!(read(&a, "@forall(n∈ℕ) a_(n)=2^(n)").contains("（真）"));
    assert!(!read(&a, "@forall(n∈ℕ) a_(n)=1+@sum(k,0,n-1) 2^(k)").contains("（偽）"));
    assert!(!read(&a, "@forall(n∈ℕ) a_(n)=1+@sum(k,1,n) k").contains("（真）"));
}

/// 点を書いていない集合の測度（グラフの行 y = μ({f > x}) の x は `view_layers.rs`）
#[test]
fn measures_of_sets_without_a_point() {
    assert!(read(&["f(x)=x^(2)", "mu = @restrict({lambda},[0,1])"], "mu (⦃f>1/4⦄)=1/2").contains("（真）"));
    assert!(read(&["f(x)=x^(2)", "mu = @restrict({lambda},[0,1])"], "mu (⦃f>1/4⦄)=0").contains("（偽）"));
}

/// f(z) = z^k g(z) の g を決める行が無いとき、g(0) を数の文字と読んで反例を答えない
#[test]
fn a_factor_without_a_row_is_not_a_number() {
    let d = ["f(z)=z^(4) cos z", "f(z)=z^(4)g(z)"];
    says(&d, "g(0)=1", &["g を決める行がありません", "g(z) = …"]);
    says(&d, "g(0)=0", &["g を決める行がありません"]);
}

/// 区間の共通部分を、ベクトルの外積と読まない（前は ⋂ B_k = (1,2) を偽と答えた）
#[test]
fn intersections_of_named_intervals_are_not_wedges() {
    let d = ["B_1=(0,2)", "B_2=(1,3)"];
    assert!(read(&d, "@bigcap(k; 1<=k<=2) B_(k)=(1,2)").contains("（真）"));
    assert!(read(&d, "@bigcap(k; 1<=k<=2) B_(k)=(0,2)").contains("（偽）"));
}

/// 分数乗は主値なので、負の側を描いていないわけを言う。負の側も描いている行・範囲を書いた行・真偽の行には言わない
#[test]
fn a_fractional_power_says_why_the_negative_side_is_missing() {
    let said = |defs: &str, row: &str| drawn(defs, row, &Params::new()).unwrap().2;
    for (defs, row, root) in [
        ("", "x^(2/3)+y^(2/3)=1", r"\sqrt[3]{x^2}"),
        ("", "y=x^(((2)/(3)))", r"\sqrt[3]{x^2}"),
        ("", "y=x^(-1/5)", r"1/\sqrt[5]{x}"),
        ("", "y=(x-1)^(1/3)", "中身が負の所"),
        ("", "z=x^(1/3)+y", r"\sqrt[3]{x}"),
        ("f(x)=x^(1/3)", "y=f(x)", r"\sqrt[3]{x}"),
    ] {
        let k = said(defs, row);
        assert!(k.contains("主値で読む") && k.contains(root), "{defs} {row}: {k}");
    }
    for (defs, row) in [
        ("", "y= surd(x^(2),3)"),
        ("", "y=abs(x)^(1/3)"),
        ("", "y=(x^(2)+1)^(1/3)"),
        ("", "y=x^(1/2)"),
        ("", "y=x^(6/3)"),
        ("", "y=2^(1/3)x"),
        ("", "@forall(x∈(0,1)) x^(1/3)>x"),
    ] {
        let k = said(defs, row);
        assert!(!k.contains("主値で読む"), "{defs} {row}: {k}");
    }
}
