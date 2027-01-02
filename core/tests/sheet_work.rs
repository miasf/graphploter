//! 1 行を読む仕事の量（`docs/perf/answer-times.md`）。時計でなく、段の呼び出しの数と、字句を求めた回数で見る（どちらも機械の速さによらない）。
//!
//! - 関係の無い行がいくつあっても、段の呼び出しの数は増えない。増えたら、どこかの段が、関係の無い行のために一覧を入れ直している
//!   （1 行読むごとに一覧を全部読み直し、50 行のシートで 1 行に 40 ms かかっていた）
//! - 字句を求める回数は、行の数の 2 乗より速く増えない
//! - 1 字ずつ打った途中の式でも、段を何度も聞き直さない

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::step_answers::{lexed, timed};

/// 描く行と関係の無い、番号の無い名前の行（番号の付いた名前の行は `needed_rows.rs` が外す）
const OTHERS: [&str; 10] = [
    "P(x,y)=x^(2)+3x y",
    "M=⟦1,2;3,4⟧",
    "S=⦃x∣(x∈ℝ)∧(x^(2)<2)⦄",
    "u=(1,2,3)",
    "G(s)=@int(t,0,s) t^(2)",
    "c_(n+1)=2c_(n)+1,c_0=1",
    "L=⦃1,2,3,4⦄",
    "Q(t)=(cos t,sin t)",
    "W(k)=@sum(j,1,k) j^(2)",
    "R(x)=(x^(2)+1)/(x-3)",
];

/// 描く行と、それが使う行
const ROWS: [(&str, &str); 7] = [
    ("", "y=x^(2)+1"),
    ("f(x)=x^(3)-x", "y=f(x)"),
    ("", "@forall(a∈ℝ) @forall(b∈ℝ) a^(2)+b^(2)>=2a b"),
    ("", "@int(x,0,1) x^(2)=1/3"),
    ("A=⟦1,2;2,1⟧", "@det A=-3"),
    ("", "x^(2)+y^(2)<=1"),
    ("", "sin(a+b)=sin(a)cos(b)+cos(a)sin(b)"),
];

/// 1 行を、画面と同じ入口で読む。段の呼び出しの数と、字句を求めた回数
fn work(defs: &str, row: &str) -> (usize, usize) {
    let (defs, row) = (defs.to_string(), row.to_string());
    let run = move || {
        graph_core::mesh::set_fixed_timing(true);
        graph_core::equation::set_flat_view(true);
        let (params, mut own) = (Params::new(), [row]);
        let before = lexed();
        let ((), steps) = timed(|| {
            if let Ok(_defs) = graph_core::generic::install(&defs, &mut own, &params) {
                let _ = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true");
            }
        });
        (steps.len(), lexed() - before)
    };
    std::thread::Builder::new().stack_size(64 << 20).spawn(run).unwrap().join().unwrap()
}

/// 関係の無い行を n 行。11 行目からは、同じ右辺を別の名前 `{wa}`・`{wb}`・… に
fn others(n: usize) -> Vec<String> {
    (0..n)
        .map(|k| {
            let line = OTHERS[k % OTHERS.len()];
            if k < OTHERS.len() { line.to_string() } else { format!("{{w{}}}={}", (b'a' + (k - 10) as u8) as char, line.split_once('=').unwrap().1) }
        })
        .collect()
}

#[test]
fn unrelated_rows_do_not_repeat_the_steps() {
    let mut bad = Vec::new();
    for (needs, row) in ROWS {
        let with = |n: usize| work(&needs.lines().map(String::from).chain(others(n)).collect::<Vec<_>>().join("\n"), row);
        let (alone, ten, thirty) = (with(0), with(10), with(30));
        println!("{row}: {alone:?} {ten:?} {thirty:?}");
        if ten.0 != alone.0 || thirty.0 != alone.0 {
            bad.push(format!("{row}: 段の呼び出し {} → {}（10 行）・{}（30 行）", alone.0, ten.0, thirty.0));
        }
        // 行が 3 倍なら、2 乗でも 9 倍
        if thirty.1 > 9 * ten.1 {
            bad.push(format!("{row}: 字句 {}（10 行）→ {}（30 行）", ten.1, thirty.1));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_row_typed_letter_by_letter_is_read_once_each() {
    // 1 回読むと、段を 114 回ほど聞く。読めない途中の式は、書き直しの候補を試すので何回か読む
    const MOST: usize = 1_200;
    let mut bad = Vec::new();
    for (needs, row) in ROWS {
        let whole: Vec<char> = row.chars().collect();
        let mut all = Vec::new();
        for n in 1..=whole.len() {
            let text: String = whole[..n].iter().collect();
            let (steps, _) = work(needs, &text);
            all.push(steps);
            if steps > MOST {
                bad.push(format!("{text}: 段の呼び出し {steps}"));
            }
        }
        println!("{row}: 多いもの {:?}・合計 {}", all.iter().max(), all.iter().sum::<usize>());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
