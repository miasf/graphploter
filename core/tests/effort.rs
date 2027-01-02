//! どんな行でも止まらないための、共通の仕事の量の守り（`core/src/effort.rs`）。
//!
//! 時計は見ない: 終わらなかった行は、数えた仕事の量が上限の近くで止まったことで確かめる。
//! 守りのほかに、断った行が後の行の答えを変えないこと・前の行の注が残らないこと・直した段の答え（手計算の真偽の対）を見る。

use graph_core::effort;
use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

const VIEW: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

/// 画面と同じ順に読む。種類の文（と図の注）か、誤りの文
fn row(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.pop().unwrap().to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let look = graph_core::views::look(&own[0], &params, &Space::standard(), VIEW, true, "line=true")?;
    let notes = if let Plot::Scene(s) = &look.plot { s.notes.join(" / ") } else { String::new() };
    Ok(format!("{} {notes}", look.kind))
}

/// 新しい糸で（覚えた答えが無い状態から。スタックは画面の WASM と同じ 4 MB）
fn fresh<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(4 << 20).spawn(f).unwrap().join().unwrap()
}

fn alone(line: &str) -> Result<String, String> {
    let line = line.to_string();
    fresh(move || row(&line))
}

fn wrapped(n: usize, open: &str, inside: &str, close: &str) -> String {
    format!("{}{inside}{}", open.repeat(n), close.repeat(n))
}

fn truth(kind: &Result<String, String>) -> Option<bool> {
    let k = kind.as_ref().ok()?;
    match (k.find("（真）"), k.find("（偽）")) {
        (Some(a), Some(b)) => Some(a < b),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        _ => None,
    }
}

/// 前は終わらなかった（か、何十秒もかかった）行。答えか理由の文を返し、数えた量は上限の少し上まで
#[test]
fn rows_that_never_finished_stop_by_the_amount_of_work() {
    // 数に重ねた否定（1 段ごとに、中身を何度も書いた式に直していた）
    let nots = wrapped(24, "¬(", "@intset((z),abs(z)=1; {d_z})(1/z^2)", ")");
    let roots = format!("v(s,t)=e^(as+bt) ; v_(st)={}", wrapped(60, "sqrt(", "abv", ")"));
    let long_sum = format!("1={}", wrapped(30, "@sum(k,1,3) (", "k", ")"));
    for line in [
        // とても大きい境目のそばの点探し（番号が i64 に入らず、同じ所を回り続けた）
        "a>10^(30) ; @lim(n,∞) a^(n)=10^(30)",
        "@forall(s∈(10^(30),∞)) @forall(m) @int(t,-∞,∞)(((1)/(s))e^(-((t-m)^(2))/(s^(2))))=10^(30)",
        // 決めている途中の写像そのものを使う定義
        "d( {alpha} ∧ {beta} )=d {alpha} ∧d {beta}",
        // 100 万回の掛け算
        "@forall(z∈ℂ) abs(z^(10^(6)))= abs(z)^(10^(6))",
        // 100 万個の部分分数
        "@sum(k,1,10^(6)) (((1)/(k))-((1)/(k+10^(6))))=1-10^(-6)",
        // 分数の成分の行列のべき
        "Q= ⟦10^(6),10^(6);10^(6),10^(6)⟧ ; ( ⟦Q,I;O,Q⟧ )^(10^(6))= ⟦Q^(10^(6)),I;O,Q^(10^(6))⟧",
        // 添えた番号の漸化式（写像の定義として開き続けた）
        "G_1(t)=t ; G_(k)(s)=G_(k-1)(s)+k ; y=G_4(x)",
        // 根号を重ねた微分方程式の行（中の式の名前が、1 段ごとに倍に延びた）
        &roots,
        // 段ごとに 3 倍になる Σ
        &long_sum,
        &nots,
    ] {
        let line = line.to_string();
        let (got, used) = fresh({
            let line = line.clone();
            move || {
                let before = effort::total();
                let got = row(&line);
                (got, effort::total() - before)
            }
        });
        // 定義と行の 2 回の読み。1 つの土台の計算は、超えた後に少しはみ出す
        assert!(used < 3 * effort::MOST, "{line}: 仕事の量 {used}");
        assert_ne!(truth(&got), Some(true), "{line}: {got:?}");
    }
}

/// 断る文は、何をすればよいかを言う。2 回目も同じ文
#[test]
fn a_refused_row_says_why_and_is_refused_again() {
    fresh(|| {
        let line = "@lim(n,∞) @max(x,0,1) ((1-n abs(x-1/3))e^(-(n(x))))";
        let first = effort::with_limit(50_000, || row(line)).unwrap_err();
        assert_eq!(first, effort::TOO_BIG);
        assert!(first.contains("計算が大きすぎます") && first.contains("決められません"));
        let used = effort::total();
        assert_eq!(effort::with_limit(50_000, || row(line)).unwrap_err(), first);
        // 2 回目は計算し直さない
        assert!(effort::total() - used < 50_000);
    });
}

/// 途中で断った行が、同じ式・同じ文字を使う後の行の答えを変えない（途中までの「決まらなかった」を覚えない）
#[test]
fn a_refused_row_leaves_nothing_behind() {
    let lines = [
        "@forall(x∈(0,1)) x^(2)<x",
        "@forall(a∈(0,∞)) @forall(b∈(0,∞)) a+b>=2 sqrt(ab)",
        "@forall(z∈ℂ) abs(z^(3))= abs(z)^(3)",
        "@sum(k,1,n) k=((n(n+1))/(2))",
        "@int(x,0,1)(x^(2))=1/3",
        "A= ⟦1,2;3,5⟧ ; @det (A^(2))=1",
        "f(x)=x^(3)-3x ; f'(1)=0",
        "@lim(n,∞) (1+((1)/(n)))^(n)=e",
        "⦃x∣x^(2)<4⦄=(-2,2)",
        "@exists(x∈ℤ) x^(2)=49",
        "@forall(x∈(0,pi)) sin x>0",
        "@sum(n,1,∞) ((1)/(n^(2)))=((pi ^(2))/(6))",
    ];
    for line in lines {
        let want = alone(line);
        assert_eq!(truth(&want), Some(true), "{line}: {want:?}");
        for most in [300, 3_000, 30_000] {
            let got = fresh(move || {
                let _ = effort::with_limit(most, || row(line));
                row(line)
            });
            assert_eq!(got, want, "{line}（上限 {most} で断った後）");
        }
    }
}

/// 同じ答えの文になる別の行の注（読んだ決まり・文字の範囲）が、後の行に付かない
#[test]
fn notes_of_an_earlier_row_do_not_stay() {
    let lines = [
        "@tr ([A,B]^(T))=0",
        "(AB)'=B'A'",
        "{chi} (Σ_(g))=2-2g",
        "{chi} (ℂP^(n))=n+1",
        "{pi}_(1)(T^(n))=ℤ^(n)",
        "{pi}_(k)(T^(n))=0,k>=2",
        "{zeta}_(5)^(5)=1",
        "{alpha} = surd(2,3) ; ((1)/(1+ {alpha}))=((1- {alpha} + {alpha} ^(2))/(3))",
        "J[y]=@int(x,a,b)(F(x,y,y')) ; @at(@diff({varepsilon}) J[y+ {varepsilon} {eta} ],{varepsilon},0) = @int(x,a,b)((F_(y) {eta} +F_(y') {eta} '))",
    ];
    let want: Vec<_> = lines.iter().map(|l| alone(l)).collect();
    let there = fresh(move || lines.map(row).to_vec());
    let back = fresh(move || {
        let mut v: Vec<_> = lines.iter().rev().map(|l| row(l)).collect();
        v.reverse();
        v
    });
    assert_eq!(there, want);
    assert_eq!(back, want);
}

/// 直した段を通る行の真偽（手計算）。真と偽の対
#[test]
fn the_repaired_steps_still_tell_right_from_wrong() {
    let nots = |n: usize| wrapped(n, "¬(", "2+2=4", ")");
    let sums = |n: usize| wrapped(n, "@sum(k,1,3) (", "1", ")");
    let chain = |last: &str| format!("{}⇒({last})", vec!["(@forall(t∈ℝ) e^(it)= cos t+i sin t)"; 60].join("⇒"));
    let all = |last: usize| (0..40).map(|k| format!("({k}<{})", if k == 39 { last } else { k + 1 })).collect::<Vec<_>>().join("∧");
    let pairs: Vec<(String, String)> = vec![
        // 番号の無い x を使う、関係の無い行
        ("g(x)=x^(2) ; @diff(i) (x_(i)x_(j))=4x_(j)".into(), "g(x)=x^(2) ; @diff(i) (x_(i)x_(j))=3x_(j)".into()),
        ("y=x+1 ; @diff(i) (x_(i)x_(j))=4x_(j)".into(), "y=x+1 ; @diff(i) (x_(i)x_(j))=2x_(j)".into()),
        ("h(x)=sin x ; @diff(j) (x_(i)x_(i))=2x_(j)".into(), "h(x)=sin x ; @diff(j) (x_(i)x_(i))=x_(j)".into()),
        // 番号の入っていない Σ の入れ子: 3^10 = 59049
        (format!("59049={}", sums(10)), format!("59048={}", sums(10))),
        ("@sum(i,1,4) (@sum(j,1,5) 2)=40".into(), "@sum(i,1,4) (@sum(j,1,5) 2)=45".into()),
        ("@sum(i,1,5) (@sum(j,1,i) 1)=15".into(), "@sum(i,1,5) (@sum(j,1,i) 1)=25".into()),
        // 繰り返し 2 乗の複素数のべき
        ("@forall(z∈ℂ) abs(z^(20))= abs(z)^(20)".into(), "@forall(z∈ℂ) abs(z^(20))= abs(z)^(21)".into()),
        ("@forall(z∈ℂ) conj(z^(5))= conj(z)^(5)".into(), "@forall(z∈ℂ) conj(z^(5))=z^(5)".into()),
        ("@forall(z∈ℂ) abs(z)=1⇒ abs(z^(9))=1".into(), "@forall(z∈ℂ) abs(z)=1⇒z^(9)=1".into()),
        // 深く重ねた否定・含意・長い「かつ」
        (nots(20), nots(21)),
        (chain("1<2"), chain("2<1")),
        (all(40), all(39)),
        // 0・1 の値に重ねた否定
        (format!("@forall(p∈⦃0,1⦄) {}=p", wrapped(12, "¬(", "p", ")")), format!("@forall(p∈⦃0,1⦄) {}=p", wrapped(13, "¬(", "p", ")"))),
        // 何度も聞かれる有限集合
        ("abs( ⦃v∣(v∈⦃0,1⦄^(8))∧(@sum(j,1,8) v_(j)=3)⦄ )=56".into(), "abs( ⦃v∣(v∈⦃0,1⦄^(8))∧(@sum(j,1,8) v_(j)=3)⦄ )=57".into()),
        ("abs( ⦃x∣(x∈⦃1,2,3,4,5,6⦄)∧(2∣x)⦄ )=3".into(), "abs( ⦃x∣(x∈⦃1,2,3,4,5,6⦄)∧(2∣x)⦄ )=4".into()),
        // 大きいべきの行列（数だけの成分は、何乗でも）
        ("A= ⟦1,1;0,1⟧ ; A^(1000)= ⟦1,1000;0,1⟧".into(), "A= ⟦1,1;0,1⟧ ; A^(1000)= ⟦1,1001;0,1⟧".into()),
        // 大きい境目の上の極限
        ("a>10^(30) ; @lim(n,∞) a^(-n)=0".into(), "a>10^(30) ; @lim(n,∞) a^(-n)=1".into()),
    ];
    let mut bad = Vec::new();
    for (yes, no) in &pairs {
        for (line, want) in [(yes, true), (no, false)] {
            let got = alone(line);
            if truth(&got) != Some(want) {
                bad.push(format!("{want}: {} → {got:?}", line.chars().take(160).collect::<String>()));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// つないだ数がスタックの守り（`depth.rs`）の近くまである行でも、あふれない
#[test]
fn a_very_long_chain_of_implications_does_not_overflow() {
    for n in [300, 900] {
        let line = vec!["(@forall(t∈ℝ) e^(it)= cos t+i sin t)"; n].join("⇒");
        assert_ne!(truth(&alone(&line)), Some(false), "{n}");
    }
}

/// ∀ の文を 900 個つないだ行（∀ の入れ子に直して読むので、つないだ数だけ深くなる）も、あふれない
#[test]
fn a_very_long_list_of_quantified_statements_does_not_overflow() {
    let line = format!("u_(n+1)=3u_(n)-v_(n) ; v_(n+1)=2u_(n) ; $u0=1 ; $v0=0 ; {}", vec!["(@forall(n∈ℕ) u_(n+2)=3u_(n+1)-3u_(n))"; 500].join("∧"));
    // u = 1, 3, 7, … なので u_2 = 7 ≠ 3·3 − 3
    assert_ne!(truth(&alone(&line)), Some(true));
}
