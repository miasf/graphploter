//! 読み方が 2 つ以上ある記号（担当 kc37。`core/src/meanings.rs`）: 同じ書き方 $|A|$・$A'$・$(a,b)$・$[a,b]$・$\overline A$・$A^*$・$e$・$\binom12$ などの、
//! それぞれの意味の行の答えと、読み方の注。
//!
//! 表は `data/two_meanings.tsv`（番号・記号・行（LaTeX）・答え・理由）。`data/two_meanings.txt` は、その行を画面が計算エンジンの文に直したもの
//! （同じ順。web の `twoMeaningsRows.test.ts` が、今の変換と同じかを見る。`$a=2` はスライダー）。答えの `真?`・`偽?` は、反対の答えを言わないことだけを見る

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

fn told(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let sheet = sliders.iter().filter_map(|s| s[1..].split_once('=')).fold(Sheet::new(&rows).set("line", true), |s, (n, v)| s.param(n, v.parse().expect("スライダーの値")));
    // 画面と同じく、上の行から順に読む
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

/// 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む
fn alone(line: &str) -> String {
    let line = line.to_string();
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || told(&line)).unwrap().join().unwrap_or("落ちた".into())
}

/// 先に言った真偽
fn truth(kind: &str) -> Option<bool> {
    let first = |words: [&str; 3]| words.iter().filter_map(|w| kind.find(w)).min();
    match (first(["（真）", "この方程式の解です", "恒等式です"]), first(["（偽）", "としては偽", "この方程式の解ではありません"])) {
        (None, None) => None,
        (Some(a), Some(b)) => Some(a < b),
        (a, _) => Some(a.is_some()),
    }
}

fn table(part: usize) {
    const PARTS: usize = 6;
    let lines = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect::<Vec<_>>();
    let (want, rows) = (lines(include_str!("data/two_meanings.tsv")), lines(include_str!("data/two_meanings.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    let wrong: Vec<String> = want
        .iter()
        .zip(&rows)
        .skip(part)
        .step_by(PARTS)
        .filter_map(|(w, line)| {
            let w: Vec<&str> = w.split('\t').collect();
            let got = alone(line);
            let yes = w[3].starts_with('真');
            let fine = match truth(&got) {
                Some(t) => t == yes,
                None => w[3].ends_with('?') && got != "落ちた",
            };
            (!fine).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn rows_get_the_right_answer_1() {
    table(0);
}

#[test]
fn rows_get_the_right_answer_2() {
    table(1);
}

#[test]
fn rows_get_the_right_answer_3() {
    table(2);
}

#[test]
fn rows_get_the_right_answer_4() {
    table(3);
}

#[test]
fn rows_get_the_right_answer_5() {
    table(4);
}

#[test]
fn rows_get_the_right_answer_6() {
    table(5);
}

/// どう読んだかと、別の意味で使うときの書き方が、答えに書いてある
#[test]
fn the_reading_is_told() {
    let mut missing = Vec::new();
    for (row, want) in [
        ("(12,18)=6", "最大公約数"),
        ("[12,18]=36", "最小公倍数"),
        ("a,b∈ℤ ; (a+b,b)=(a,b)", "点の等式と読むと"),
        ("u,v∈ℝ^(n) ; (u,v)=(v,u)", "内積"),
        ("$e=2 ; e+1=3", "自然対数の底は"),
        ("e=2 ; e+1=3", "自然対数の底は"),
        ("$i=3 ; $j=4 ; i+j=7", "虚数単位は"),
        ("$a=2 ; a'=3 ; a+a'=5", "別の名前"),
        ("A=(⦃1,2⦄) ; A'=⦃5,6⦄ ; A∩A'=∅", "上の行で決めた集合"),
        ("(A∪B)'=A'∩B'", "補集合"),
        ("P(A')=1-P(A)", "余事象"),
        ("f(x)=x+1 ; f^(2)(3)=16", "合成なら"),
        ("f(x)=x+1 ; f^(2)=f∘f ; f^(2)(3)=5", "値の 2 乗なら"),
        ("pi (10)=4", "素数の個数"),
        ("pi (10)=5", "primepi"),
        ("5!!=15", "二重階乗"),
        ("log 100=2", "底が e なら ln"),
        ("nCr(1,2) * nCr(3,4) =11", "列ベクトル"),
        ("{chi} (K_4)=4", "彩色数"),
        ("conj(p∧q) = conj(p) ∨ conj(q)", "否定"),
        ("A=(0,1) ; conj(A)=[0,1]", "閉包"),
        ("x=(1,2,6) ; conj(x)=3", "平均"),
        ("z,w∈ℂ ; (zw)^(∗)=z^(∗)w^(∗)", "共役"),
        ("$a=4 ; 1/2a=((1)/(8))", "全部が分母"),
        ("v= nCr(3,4)", "列ベクトル"),
        ("e=((1)/(2)) ; 1-e^(2)=((3)/(4))", "上の行で決めた数 e = 0.5"),
        ("e=2", "下の行では"),
    ] {
        let got = alone(row);
        if !got.contains(want) {
            missing.push(format!("{row}（期待: {want}）: {got}"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// 読み方が形だけで決まり、別の意味に取りようのない行には、注を足さない
#[test]
fn settled_rows_stay_quiet() {
    for row in ["(1,2)+(3,4)=(4,6)", "(1,2)⊂[1,2]", "2*3=6", "log 1=0", "A=(⦃1,2,3⦄) ; 1∈A", "nCr(5,2)=10", "$a=2 ; a+1=3"] {
        let got = alone(row);
        assert!(!got.contains("読みました"), "{row}: {got}");
    }
}

/// 画面は、関数の等式の行では、自分の行を先に・条件の行を後に渡す。並びが逆でも、宣言の行を使う
#[test]
fn declarations_count_in_any_order() {
    for (row, declared) in [("T(2u+v)=2T(u)+T(v)", "T:V→W は線型写像"), ("phi (ab)= phi (a) phi (b)", "{phi}:G→H は準同型"), ("d(x,z)<=d(x,y)+d(y,z)", "d は距離")] {
        // 終わりの形は、自分の行を 2 回渡す画面の渡し方
        for rows in [vec![row, declared], vec![declared, row], vec![declared, row, row]] {
            let k = rows.iter().rposition(|r| *r == row).unwrap();
            let rows: Vec<String> = rows.into_iter().map(String::from).collect();
            let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
                let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
                Sheet::new(&rows).set("line", true).read(k).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
            }).unwrap().join().unwrap();
            assert!(got.starts_with("成り立つ（真）"), "{row}: {got}");
        }
    }
}

/// 画面は、交点の相手の行も一緒に渡す。描く行（1 つ目）の読み方は変わらない
#[test]
fn partner_rows_do_not_stop_the_reading() {
    for (own, src) in [("T(2u+v)=2T(u)+T(v)", "T:V→W は線型写像"), ("e+1=3", "e=2"), ("(a+b,b)=(a,b)", "a,b∈ℤ")] {
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            let params = graph_core::eval::Params::new();
            let mut rows = [own.to_string(), "y=x^(2)".to_string()];
            let _defs = graph_core::generic::install(src, &mut rows, &params).unwrap();
            let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
            graph_core::views::look(&rows[0], &params, &graph_core::equation::Space::standard(), view, true, "line=true").map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
        }).unwrap().join().unwrap();
        assert!(got.starts_with("成り立つ（真）"), "{own}: {got}");
    }
}

/// 列ベクトルと決めた名前は、スライダー（値 0 の二項係数）にならない
#[test]
fn a_named_column_is_not_a_slider() {
    for (row, want) in [("v= nCr(3,4)", false), ("{vec_a} = nCr(1,2)", false), ("c= nCr(4,3)", true)] {
        let got = alone(row);
        assert_eq!(got.starts_with("パラメータ"), want, "{row}: {got}");
        assert!(!got.starts_with("誤り"), "{row}: {got}");
    }
}

/// 似た形でも、読み方の決まらない行・定義の行・方程式に、真とも偽とも言わない
#[test]
fn open_rows_stay_open() {
    for row in ["(a,b)=0", "x'=5 ; x'-1=4", "$a=2 ; $b=5 ; x=(a,b)", "φ=(a,b)", "d は距離", "X,Y は独立", "{phi}:G→H は準同型", "z∈ℂ ; conj(z)=z", "$e=2 ; y=e x"] {
        let got = alone(row);
        assert!(truth(&got).is_none(), "{row}: {got}");
    }
}

/// 上の行で決めた数 e は、図の行でも使う（離心率）
#[test]
fn an_own_constant_is_used_in_figures() {
    let sheet = Sheet::new(&["y=e x"]).param("e", 2.0);
    let own = sheet.read(0).unwrap_or_else(|e| panic!("{e}"));
    assert!(own.kind.contains("上の行で決めた数 e = 2"), "{}", own.kind);
    let plain = Sheet::new(&["y=e x"]).read(0).unwrap_or_else(|e| panic!("{e}"));
    assert!(!plain.kind.contains("上の行で"), "{}", plain.kind);
}
