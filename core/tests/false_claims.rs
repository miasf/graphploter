//! 上の行を条件にした主張の、正しい行と 1 か所だけ違う行の対と、主張でない行（方程式・曲線・次の条件）（`data/false_claims.tsv`）。
//! 正しい行には「真」、違う行には「偽」と答え、方程式として描く行は真とも偽とも言わない。読む段は `core/src/counterexamples.rs` ほか。
//!
//! 行の文は、同じ名前の `.txt`（web の `unseenTables.test.ts` が、画面の変換で作る）

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

fn rows() -> Vec<(Vec<&'static str>, &'static str)> {
    let table = include_str!("data/false_claims.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>());
    let texts: Vec<&str> = include_str!("data/false_claims.txt").lines().collect();
    let out: Vec<_> = table.zip(texts.iter().copied()).collect();
    assert_eq!(out.len(), texts.len(), "web の unseenTables.test.ts --write で .txt を作り直す");
    out
}

/// 1 組ごとに新しいスレッドで（前の行の覚え書きが残らないように）
fn answer(text: &'static str) -> [String; 4] {
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer("line all view=10", text)).unwrap().join().unwrap_or_else(|_| ["止まった".into(), String::new(), String::new(), String::new()])
}

fn verdict([end, kind, ..]: &[String; 4]) -> &'static str {
    if end != "答えた" {
        return if end == "誤り" { "誤り" } else { "止まった" };
    }
    let first = |w: &[&str]| w.iter().filter_map(|w| kind.find(w)).min().unwrap_or(usize::MAX);
    let (yes, no) = (first(&["（真）", "この方程式の解です"]), first(&["（偽）", "としては偽", "この方程式の解ではありません"]));
    match yes.cmp(&no) {
        std::cmp::Ordering::Less => "真",
        std::cmp::Ordering::Greater => "偽",
        _ => "中",
    }
}

fn check(part: usize) {
    let bad: Vec<String> = rows()
        .iter()
        .enumerate()
        .filter(|(k, _)| k % 3 == part)
        .filter_map(|(_, (c, text))| {
            let got = answer(text);
            (verdict(&got) != c[3]).then(|| format!("{} 番 {}\n    答え {}（{}）\n    今 {got:?}", c[0], c[2], c[3], c[4]))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn pairs_first() {
    check(0);
}

#[test]
fn pairs_second() {
    check(1);
}

#[test]
fn pairs_third() {
    check(2);
}

/// 反例は、条件を全部満たす点と、そこでの両辺の値
#[test]
fn counterexamples_are_written_out() {
    for (text, want) in [
        ("x+y=5 ; xy=6 ; x^(2)+y^(2)=12", "左辺 13・右辺 12"),
        ("a=b ; a^(2)+b<=2ab", "反例: a = 0.5、b = 0.5（左辺 0.75・右辺 0.5）"),
        ("$k=3 ; {alpha} + {beta} =k ; {alpha} {beta} =1 ; {alpha} > {beta} ; {alpha} - {beta} = sqrt(6)", "成り立たない（偽）（k = 3 のとき）。上の行の条件を満たす値での反例: "),
        ("@lim(n,∞) ((2)/(n)) @sum(k,0,n-1) f(((k)/(n)))= @int(x,0,1)(f(x))", "満たさない例: f(x) = x+1"),
        ("y=x^(3) ; @diff(x) y =2x^(2)", "x = 1 で 左 − 右 = 1"),
        ("x^(2)+y^(2)=1 ; @diff(x) y =((x)/(y))", "上の行 x^2+y^2=1 で決まる y は、この方程式の解ではありません"),
    ] {
        let got = answer(text);
        assert!(got[1].contains(want), "{text}: {got:?}");
    }
}

/// 図になる行は、注を足しても図のまま
#[test]
fn the_picture_stays() {
    for (text, head) in [("x+y=5 ; xy=6 ; x^(2)+y^(2)=12", "陰関数"), ("x>0 ; e^(x)>2+x+((x^(2))/(2))", "不等式の領域"), ("xy=1 ; @diff(x) y =((y)/(x))", "常微分方程式の解曲線")] {
        let got = answer(text);
        assert!(got[1].starts_with(head) && got[1].contains('偽') || got[1].contains("解ではありません"), "{text}: {got:?}");
    }
}
