//! 読めない行・書き終えていない行の誤りの文（`src/unfinished.rs`・`src/missing_rows.rs`）。
//! どの組も、正しく書いた行は今までどおり答え、壊した行は真偽や図を出さずに、直し方を言う。

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::unfinished::nearest;
use num_complex::Complex64;

/// 前の行（` ; ` 区切り。`$a=2` はスライダー）のもとで、最後の行の種類の文か誤り
fn read(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.pop().unwrap().to_string()];
    graph_core::equation::set_flat_view(true);
    // 画面と同じく、定義の一覧には自分の行も入る
    let all = rows.iter().map(|r| r.to_string()).chain([own[0].clone()]).collect::<Vec<_>>().join("\n");
    let _defs = graph_core::generic::install(&all, &mut own, &params)?;
    graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true").map(|l| l.kind)
}

fn refused(line: &str, says: &[&str]) {
    match read(line) {
        Ok(kind) => panic!("「{line}」が答えている: {kind}"),
        Err(e) => says.iter().for_each(|s| assert!(e.contains(s), "「{line}」の文「{e}」に「{s}」が無い")),
    }
}

fn answered(line: &str, says: &str) {
    match read(line) {
        Ok(kind) => assert!(kind.contains(says), "「{line}」: {kind}"),
        Err(e) => panic!("「{line}」が誤り: {e}"),
    }
}

/// 打ち間違えた関数の名前を、数の文字と読んで真偽を言わない
#[test]
fn a_misspelt_function_is_not_a_number() {
    let a = "A= ⟦1,2;3,4⟧";
    for (right, truth, wrong, near) in [
        ("@det(A)=-2", "成り立つ", "{dett}(A)=-2", "det"),
        ("sin(2x)=2 sin(x)cos(x)", "等しい（真）", "{sinn}(2x)=2 sin(x)cos(x)", "sin"),
        ("cos(0)=1", "成り立つ", "{cso}(0)=1", "cos"),
        ("max(2,3)=3", "成り立つ", "{maxx}(2,3)=3", "max"),
        ("gcd(12,18)=6", "成り立つ", "{gdc}(12,18)=6", "gcd"),
        ("tan(0)=1", "成り立たない", "{tann}(0)=1", "tan"),
    ] {
        answered(&format!("{a} ; {right}"), truth);
        refused(&format!("{a} ; {wrong}"), &["はここでは使えません", &format!("{near} の書き間違い")]);
    }
}

/// 図の行でも、反例の例でも同じ。自分で決めた名前・スライダーの名前は、近くても読む
#[test]
fn own_names_are_read_even_when_close() {
    refused("y={cs}(2x)", &["変数 'cs'", "cos の書き間違い"]);
    refused("z={expp}(x)", &["exp の書き間違い"]);
    refused("{dett} ⟦1,2;3,4⟧=-2", &["det の書き間違い"]);
    refused("{sinn}(2x)=O(x) (x→0)", &["sin の書き間違い"]);
    // 母数を書き忘れた sn(x) のグラフを、どの y でもの等式と読まない
    refused("y= jacobiSN (x)", &["引数は 2 個"]);
    answered("{sinn}(x)=x^2+1 ; {sinn}(2)=5", "成り立つ");
    answered("{sinn}(x)=x^2+1 ; {sinn}(2)=4", "成り立たない");
    answered("{sinn}(x)=x^2+1", "定義");
    answered("$maxx=3 ; {maxx}(2+1)=9", "成り立つ");
}

/// スライダーの行を忘れたグラフに、特殊関数の値の反例を言わない
#[test]
fn a_graph_without_its_slider_is_not_false() {
    let e = read("y=Gamma(({nu}+x^2+1)/2)");
    assert!(e.as_ref().ok().is_none_or(|k| !k.contains("偽")), "{e:?}");
    // 上にも y=… の行があるとき
    refused("f(x)=x^2+1 ; y=f(x) ; y=ln( abs(f(x-b)))", &["変数 'b'"]);
    answered("$b=1 ; f(x)=x^2+1 ; y=f(x) ; y=ln( abs(f(x-b)))", "y = f(x");
    answered("gamma(a+1)=a gamma(a)", "成り立つ");
    answered("gamma(a+1)=2a gamma(a)", "成り立たない");
}

/// 組み込みの名前の 1 字違いを探す順: 終わりの字の重なり・入れ替え・ほかの 1 字
#[test]
fn nearest_names() {
    for (name, near) in [("coss", "cos"), ("cso", "cos"), ("sni", "sin"), ("rankk", "rank"), ("dimm", "dim"), ("tablee", "table"), ("besselJJ", "besselJ"), ("gramschmidtt", "gramschmidt"), ("mn", "min")] {
        assert_eq!(nearest(name), Some(near), "{name}");
    }
    for name in ["sin", "rank", "abc", "ab", "area", "foo", "Inv", "dom", "ran"] {
        assert_eq!(nearest(name), None, "{name}");
    }
}

/// 計算エンジンが読む名前・表の行に書いてある名前を、打ち間違いと言わない
#[test]
fn names_in_use_are_known() {
    fn files(dir: std::path::PathBuf, out: &mut Vec<std::path::PathBuf>) {
        for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()) {
            if f.is_dir() { files(f, out) } else { out.push(f) }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(root.join("src"), &mut all);
    files(root.join("tests/data"), &mut all);
    let mut bad = std::collections::BTreeSet::new();
    for f in all.iter().filter(|f| !f.ends_with("unfinished.rs")) {
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        let source = f.extension().is_some_and(|e| e == "rs");
        // 画面の変換を通していない LaTeX の表（\begin{array} など）は、行の名前でない
        if !source && f.extension().is_some_and(|e| e == "tsv") && text.contains('\\') {
            continue;
        }
        for (k, _) in text.match_indices('{') {
            let Some(len) = text[k + 1..].find('}') else { continue };
            let name = &text[k + 1..k + 1 + len];
            // src の中は、行の名前として書いた "{名前}" だけ（書式の穴 {name} は見ない）
            let written = !source || text[..k].ends_with('"') && text[k + len + 2..].starts_with('"');
            if written && !name.is_empty() && name != "cs" && name.bytes().all(|b| b.is_ascii_alphabetic()) && nearest(name).is_some() {
                bad.insert(format!("{name}（{}）", f.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(bad.is_empty(), "src/unfinished.rs の KNOWN に足す名前: {bad:?}");
}

/// 右辺がまだ無い行・括弧の足りない行で、図や真偽を出さない
#[test]
fn rows_still_being_written_have_no_answer() {
    for line in ["u_t=", "y=", "z=", "f(x)=", "x^2+y^2=", "x∈", "x+y≤", "$a=1 ; x^2≥"] {
        refused(line, &["式が途中で終わっています"]);
    }
    refused("D(f)(x)=(()/(h))", &["値が必要です"]);
    refused("f(x)=((x+1)/())", &["値が必要です"]);
    answered("f(x)=((x+1)/(2))", "定義");
    answered("y=x", "y = f(x");
    answered("x^2+y^2=4", "陰関数");
    refused("f(x =x^2", &["閉じ括弧 ')' が必要です"]);
    refused("sin(x+cos(y)=0", &["閉じ括弧 ')' が必要です"]);
    refused("2x+1)=3", &["「(」が無いのに", "（5文字目）"]);
    refused("y = x, z = (", &["（13文字目）"]);
    answered("f(x)=x^2", "定義");
}

/// 専用の案内のある行は、今までの文のまま
#[test]
fn rows_with_their_own_message_keep_it() {
    refused("X∼N(0,1", &["分布の括弧が閉じていません"]);
    refused("q'=p,p'=", &["p′ の式"]);
    answered("{hermite} ( ⟦2,3;4,5⟧ )", "");
    answered("e(3)+e", "");
}

/// 片方だけ閉じた区間の括弧は、組として数える
#[test]
fn half_open_intervals_are_balanced() {
    answered("1∈[0,1]", "成り立つ");
    answered("1∈[0,1)", "成り立たない");
    answered("0∈(0,1]", "成り立たない");
    answered("1∈(0,1]", "成り立つ");
}

/// 決めた関数の引数を書き忘れた行は、関数に数を入れた反例を言わない
#[test]
fn a_function_without_its_argument() {
    answered("tau (a)=2a ; @forall(u) @forall(v) tau (u+v)=tau (u)+tau (v)", "成り立つ");
    refused("tau (a)=2a ; @forall(u) @forall(v) tau (u+v)=tau (u)+tau ", &["τ"]);
    // 引数が和の形の定義 τ(a+b√2)=… でも
    refused("tau (a+b sqrt(2))=a+2b sqrt(2) ; @forall(u) @forall(v) tau (u+v)= tau (u)+ tau", &["τ は関数です"]);
    let e = read("{gamma} (t)=e^(it) ; n( {gamma} ,0)=-n");
    assert!(e.as_ref().err().is_none_or(|e| !e.contains("関数です")), "{e:?}");
    answered("g(a)=3a ; @forall(u) @forall(v) g(u+v)=g(u)+g(v)+1", "成り立たない");
}

/// 行を忘れた名前を言う。全部決めてあれば言わない
#[test]
fn forgotten_rows_are_named() {
    answered("u(x,y)=x^2-y^2 ; z=u(x,y)", "z = f(x, y)");
    refused("z=u(x,y)+h(x,y)", &["h"]);
    refused("z=u(x,y)", &["u を決めた行がありません", "u(x) = … の行"]);
    refused("S=⟦1,0;0,-1⟧ ; $k=2 ; A(s)=k(1-s)J+2sS", &["J を決めた行がありません", "J = … の行"]);
    answered("J=⟦0,1;1,0⟧ ; S=⟦1,0;0,-1⟧ ; $k=2 ; A(s)=k(1-s)J+2sS", "定義");
    refused("z=F(0,y)", &["F(x) = … の行"]);
    // その行が決めている T は言わない
    let e = read("(T_(a)f)(x)=f(x-a)");
    assert!(e.as_ref().err().is_none_or(|e| !e.contains("T を決めた")), "{e:?}");
    // 決めてある集合 A は言わない
    let e = read("f(x)=x^(3)+x ; A=(0,5] ; f^(-1)(f(A))=A");
    assert!(e.as_ref().err().is_none_or(|e| !e.contains("A を決めた行")), "{e:?}");
}
