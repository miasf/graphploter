//! 行を答えに替える段（`core/src/derivatives/ahead.rs` の `FIRST`・`BEFORE`・`CLAIMS`・`STEPS`・`LATER`）を、`core/tests/data/` の表の全部の行で
//! 1 つずつ単独で呼び、2 つ以上の段が答える行と、答えの食い違う行を並べる（開発用）。
//!
//!     cargo run --profile fasttest --example step_conflicts -- 出力.tsv [並べる数] [--all] [--quick] [--after] [--own] [--only 行に入る字] [--rows 文のファイル]
//!
//! 出力の欄: 食い違い（真と偽・条件と偽・誤りと真偽・真と決められない・偽と決められない。無ければ「重なり」）・表の行の番号・手で決めた答え・段に渡した行・最後の答え・
//! 段ごとの「段の名前=答え（ms）」…。手で決めた答えと逆の段には ✗ を付ける。
//! `--all`: 1 つの段だけが答えた行も出す（どの段が答えたかを調べるとき）。`--quick`: 最後の答えを求めない。
//! `--own`: 自分の行も入れた一覧で読む（画面は、条件の形の行をこう渡す）。
//! `--after`: 段が答えた行を、段を 1 つも使わずに読んだ答え（「後の道」）とも比べる（3 秒で答えの出ない行は除く）。`--rows`: 表の代わりに、1 行に 1 つ「 ; 」でつないだ行を読む。
//! `--dump ファイル`: 段を呼ばずに、読んだ行だけを `row_answers` の形で書き出す（直す前と後の答えを比べるとき）。
//! 終わりに、食い違いの種類ごとの数と、逆の答えを言った段ごとの数を出す

#[path = "../tests/common/tables.rs"]
mod tables;

use std::collections::BTreeMap;
use std::io::Write;
use tables::{Entry, Verdict};

/// 行を `row_answers` の形の 1 行に
fn joined(e: &Entry) -> String {
    e.sliders.iter().map(|(n, v)| format!("${n}={v}")).chain(e.before.iter().cloned()).chain([e.row.clone()]).collect::<Vec<_>>().join(" ; ")
}

/// 段を使わずに読んだ答え。長くかかる行があるので、別のプロセスで 3 秒まで
fn later(e: &Entry) -> Option<String> {
    let mut child = std::process::Command::new(std::env::current_exe().ok()?).args(["--later", &joined(e)]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().ok()?;
    let t = std::time::Instant::now();
    while child.try_wait().ok()?.is_none() {
        if t.elapsed().as_secs() >= 3 {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.trim().to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, line] = args.as_slice() {
        if flag == "--later" {
            let e = tables::lines("行", line).pop().expect("行");
            println!("{}", tables::later(&e).replace('\n', " "));
            return;
        }
    }
    let after = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1));
    let out = args.first().expect("使い方: step_conflicts <出力.tsv> [並べる数] [--all] [--quick] [--only 字] [--rows ファイル]");
    let jobs = args.get(1).and_then(|j| j.parse().ok()).unwrap_or(4);
    let after_too = args.iter().any(|a| a == "--after");
    let (all, quick) = (args.iter().any(|a| a == "--all"), args.iter().any(|a| a == "--quick"));
    let mut rows: Vec<Entry> = match after("--rows") {
        Some(f) => tables::lines(f, &std::fs::read_to_string(f).expect("文のファイル")),
        None => tables::all(),
    };
    if let Some(w) = after("--only") {
        rows.retain(|e| e.place.contains(w.as_str()) || e.row.contains(w.as_str()));
    }
    if let Some(f) = after("--dump") {
        let text: Vec<String> = rows.iter().map(joined).collect();
        std::fs::write(f, text.join("\n")).expect("書く");
        return;
    }
    if args.iter().any(|a| a == "--own") {
        rows = tables::with_own(&rows);
    }
    let lists: BTreeMap<&str, Vec<String>> = ["FIRST", "BEFORE", "CLAIMS", "STEPS", "LATER"].into_iter().map(|l| (l, tables::step_names(l))).collect();
    let t = std::time::Instant::now();
    let got = tables::run(&rows, jobs, |e| {
        let t = std::time::Instant::now();
        let (last, mut steps) = tables::answers(e, !quick);
        // 段の後の道の答えも、1 つの段として比べる
        if after_too && !steps.is_empty() {
            if let Some(kind) = later(e).filter(|k| !k.starts_with("誤り: ")) {
                steps.push(graph_core::step_answers::StepAnswer { list: "", at: 0, row: steps[steps.len() - 1].row.clone(), kind, ms: 0 });
            }
        }
        ((last, steps), t.elapsed().as_millis())
    });
    let (mut kinds, mut wrong, mut file) = (BTreeMap::<&str, usize>::new(), BTreeMap::<String, usize>::new(), std::io::BufWriter::new(std::fs::File::create(out).expect("出力")));
    let (mut stopped, mut slow) = (0, 0);
    for (e, got) in rows.iter().zip(got) {
        let Some(((last, steps), ms)) = got else {
            stopped += 1;
            writeln!(file, "止まった\t{}\t\t{}", e.place, e.row).expect("書く");
            continue;
        };
        slow += usize::from(ms > 10_000);
        let mut texts: Vec<&str> = steps.iter().map(|s| s.row.as_str()).collect();
        texts.dedup();
        for text in texts {
            let own: Vec<_> = steps.iter().filter(|s| s.row == text).cloned().collect();
            let found = tables::conflict_of(&own);
            if found.is_none() && own.len() < 2 && !all {
                continue;
            }
            *kinds.entry(found.unwrap_or("重なり")).or_default() += 1;
            let told: Vec<String> = own
                .iter()
                .map(|s| {
                    let name = lists.get(s.list).map_or("後の道", |l| l[s.at].as_str());
                    let v = tables::verdict(&s.kind);
                    let bad = matches!((e.truth, v), (Some(true), Verdict::False) | (Some(false), Verdict::True));
                    if bad {
                        *wrong.entry(name.to_string()).or_default() += 1;
                    }
                    format!("{}{name}={}（{}）", if bad { "✗" } else { "" }, s.kind.replace(['\t', '\n'], " "), s.ms)
                })
                .collect();
            let want = e.truth.map_or("―", |t| if t { "真" } else { "偽" });
            // 段に渡した文が、もとの行と違うときは、もとの行も
            let place = if *text == e.row { e.place.clone() } else { format!("{} ← {}", e.place, e.row) };
            let before = e.sliders.iter().map(|(n, v)| format!("${n}={v}")).chain(e.before.iter().cloned()).chain([text.to_string()]).collect::<Vec<_>>().join(" ; ");
            writeln!(file, "{}\t{}\t{want}\t{before}\t{}\t{}", found.unwrap_or("重なり"), place, last.replace(['\t', '\n'], " "), told.join("\t")).expect("書く");
        }
    }
    println!("{} 行・{} 秒・止まった {stopped}・10 秒を超えた {slow}", rows.len(), t.elapsed().as_secs());
    kinds.iter().for_each(|(k, n)| println!("{k}\t{n}"));
    println!("手で決めた答えと逆の答えを言った段:");
    let mut wrong: Vec<_> = wrong.into_iter().collect();
    wrong.sort_by_key(|w| std::cmp::Reverse(w.1));
    wrong.iter().for_each(|(k, n)| println!("{n}\t{k}"));
}
