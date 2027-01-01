//! `core/tests/data/` の表の全部の行を、同じ形（答え・前の行・スライダー・調べる行）で読む。段どうしの食い違いを調べる道具
//! （`core/examples/step_conflicts.rs`・`core/tests/step_conflicts.rs`）が使う。
//!
//! 表ごとに欄の並びが違う（それぞれのテストの頭に書いてある）ので、ここで 1 つの形にそろえる。絵のビットの表は読まない
#![allow(dead_code)]

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::step_answers::{watch, without, StepAnswer};
use num_complex::Complex64;

/// 表の 1 行
#[derive(Clone, Debug)]
pub struct Entry {
    /// 表の名前と、行の番号（1 から）
    pub place: String,
    /// 手で決めた答え（真・偽の表だけ）
    pub truth: Option<bool>,
    pub before: Vec<String>,
    pub sliders: Vec<(String, f64)>,
    pub row: String,
    /// 一覧に自分の行も入れて読むか（画面は、条件の形の行をこう渡す。ふつうは自分の行を除く）
    pub own: bool,
}

/// 全部の行を、自分の行も入れた一覧で
pub fn with_own(rows: &[Entry]) -> Vec<Entry> {
    rows.iter().map(|e| Entry { own: true, ..e.clone() }).collect()
}

fn truth(word: &str) -> Option<bool> {
    match word.trim() {
        "真" | "真?" | "T" | "≠偽" => Some(true),
        "偽" | "偽?" | "F" | "≠真" => Some(false),
        _ => None,
    }
}

/// 「 ; 」などで区切った行。`plain`: `d=0.2` もスライダーと読む（`common/sets.rs` の `check_table` と同じ）
fn entry(place: String, truth: Option<bool>, rows: Vec<&str>, plain: bool) -> Option<Entry> {
    let mut rows = rows;
    let row = rows.pop()?.trim().to_string();
    let (mut before, mut sliders) = (Vec::new(), Vec::new());
    for r in rows {
        let marked = r.trim().strip_prefix('$');
        let pair = marked.or(plain.then_some(r)).and_then(|r| r.split_once('=')).filter(|(n, _)| n.trim().chars().all(|c| c.is_alphanumeric() || "{}_".contains(c)));
        match pair.and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) if n.contains('_') => sliders.push((n.replace(['_', '{', '}', ' '], ""), v)),
            Some((n, v)) => sliders.push((n.to_string(), v)),
            None => before.push(r.to_string()),
        }
    }
    (!row.is_empty()).then_some(Entry { place, truth, before, sliders, row, own: false })
}

/// 表の全部の行。`name` は拡張子まで入れたファイルの名前
fn table(name: &str, text: &str, partner: Option<&str>) -> Vec<Entry> {
    let real = |l: &&str| !l.trim().is_empty() && !l.starts_with('#');
    let answers: Vec<Option<bool>> = partner.map_or(Vec::new(), |t| t.lines().filter(real).map(|l| l.split('\t').find_map(truth)).collect());
    let paired = partner.is_some() && answers.len() == text.lines().filter(real).count();
    let mut out = Vec::new();
    for (k, (n, l)) in text.lines().enumerate().filter(|(_, l)| real(l)).enumerate() {
        let place = format!("{name}:{}", n + 1);
        let cols: Vec<&str> = l.split('\t').collect();
        let mut add = |t: Option<bool>, rows: Vec<&str>, plain: bool| out.extend(entry(place.clone(), t, rows, plain));
        let marked = |t: &'static str| l.split_once(t).filter(|(w, _)| w.chars().count() <= 3);
        match name {
            "boolean.txt" => cols.iter().take(2).for_each(|c| add(answers.get(k).copied().flatten(), c.split('␞').collect(), true)),
            "definition_pairs.txt" => cols.iter().skip(4).filter(|c| !c.is_empty()).for_each(|c| add(None, c.split('␞').collect(), true)),
            "wrapped_definitions.txt" => add(None, l.split(" ⇒ ").next().unwrap_or(l).split(";;").collect(), true),
            "property_words.tsv" => {
                let defs = cols[1].split('␞').filter(|d| !d.is_empty());
                cols[2..].iter().filter(|c| !c.is_empty()).for_each(|c| add(truth(cols[0]), defs.clone().chain([*c]).collect(), false));
            }
            "integral_rows.tsv" => add(None, vec![cols[0]], false),
            _ if name.ends_with(".tsv") && cols.len() >= 2 => {
                // 答えの欄の次が行（analysis_formulas は、その次に LaTeX が付く）
                let at = if name == "analysis_formulas.tsv" { 0 } else { cols.len() - 2 };
                add(truth(cols[at]), cols[at + 1].split(" ; ").collect(), false);
            }
            _ if paired => add(answers[k], l.split(" ; ").collect(), true),
            _ => match marked(" | ").or(marked("|")).or(marked("\t")) {
                Some((w, rows)) => add(truth(w), rows.split(" ; ").collect(), false),
                None => add(None, l.split(" ; ").collect(), true),
            },
        }
    }
    out
}

/// 1 行に 1 つ「 ; 」でつないだ、答えの無い行（`真 | ` などの印があれば答え）
pub fn lines(name: &str, text: &str) -> Vec<Entry> {
    table(name, text, None)
}

/// 全部の表の行。同じ行は 1 つにする
pub fn all() -> Vec<Entry> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut names: Vec<String> = std::fs::read_dir(&dir).expect("tests/data").filter_map(|f| f.ok()?.file_name().into_string().ok()).collect();
    names.sort();
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).expect("表");
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for n in &names {
        let Some((stem, kind)) = n.rsplit_once('.') else { continue };
        let converted = format!("{stem}.txt");
        // 絵のビット・シェーダーの文の表と、隣に .txt のある LaTeX の表は読まない
        if !matches!(kind, "tsv" | "txt") || ["k0_bits", "glsl_real_snapshot", "recheck_readings"].contains(&stem) || kind == "tsv" && names.contains(&converted) {
            continue;
        }
        let partner = format!("{stem}.tsv");
        let partner = (kind == "txt" && names.contains(&partner)).then(|| read(&partner));
        out.extend(table(n, &read(n), partner.as_deref()).into_iter().filter(|e| seen.insert((e.before.clone(), e.sliders.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>(), e.row.clone()))));
    }
    out
}

/// 段ごとの答えと、`last` なら行の最後の答え（種類の文。誤りは「誤り: …」）
pub fn answers(e: &Entry, last: bool) -> (String, Vec<StepAnswer>) {
    graph_core::mesh::set_fixed_timing(true);
    let params: Params = e.sliders.iter().map(|(n, v)| (n.clone(), Complex64::new(*v, 0.0))).collect();
    let mut own = [e.row.clone()];
    let lines: Vec<&str> = e.before.iter().map(String::as_str).chain(e.own.then_some(e.row.as_str())).collect();
    let (defs, steps) = watch(|| graph_core::generic::install(&lines.join("\n"), &mut own, &params));
    let kind = match &defs {
        Err(w) => format!("誤り: {w}"),
        Ok(_) if !last => String::new(),
        Ok(_) => graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true").map_or_else(|w| format!("誤り: {w}"), |l| l.kind),
    };
    (kind, steps)
}

/// 段を使わずに読んだ、行の答え
pub fn later(e: &Entry) -> String {
    without(|| answers(e, true).0)
}

/// 答えの種類
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    True,
    False,
    /// 「決められない」
    Open,
    /// 「条件の式」・「値によります」
    Condition,
    Error,
    Rewritten,
    Other,
}

pub fn verdict(kind: &str) -> Verdict {
    let has = |w: &[&str]| w.iter().any(|w| kind.contains(w));
    match () {
        _ if kind.starts_with("誤り: ") => Verdict::Error,
        _ if kind.starts_with("書き直し: ") => Verdict::Rewritten,
        _ if kind.starts_with("真か偽か") => Verdict::Open,
        _ if has(&["（偽）", "恒等式としては偽", "の下では偽"]) => Verdict::False,
        _ if has(&["（真）", "真。恒等式"]) => Verdict::True,
        _ if has(&["決められません"]) => Verdict::Open,
        _ if has(&["条件の式", "によります"]) => Verdict::Condition,
        _ => Verdict::Other,
    }
}

/// 食い違いの種類の名前（強い順）
pub const KINDS: [&str; 5] = ["真と偽", "条件と偽", "誤りと真偽", "真と決められない", "偽と決められない"];

/// 食い違いの種類。同じ行の文に 2 つ以上の段が、両立しない答えを返すとき
pub fn conflict(a: Verdict, b: Verdict) -> Option<&'static str> {
    use Verdict::*;
    match (a.min(b), a.max(b)) {
        (True, False) => Some("真と偽"),
        (True, Open) => Some("真と決められない"),
        (False, Condition) => Some("条件と偽"),
        (False, Open) => Some("偽と決められない"),
        (True | False, Error) => Some("誤りと真偽"),
        _ => None,
    }
}

/// 段の答えの並び `steps` の中の食い違い（強いものから 1 つ）
pub fn conflict_of(steps: &[StepAnswer]) -> Option<&'static str> {
    let found: Vec<&str> = steps.iter().enumerate().flat_map(|(k, a)| steps[k + 1..].iter().filter(move |b| b.row == a.row).filter_map(move |b| conflict(verdict(&a.kind), verdict(&b.kind)))).collect();
    KINDS.into_iter().find(|w| found.contains(w))
}

/// 段の名前。`ahead.rs` の並びの文から読む（並びに名前の欄を足すと、ほかの変更とぶつかるため）
pub fn step_names(list: &str) -> Vec<String> {
    let text = include_str!("../../src/derivatives/ahead.rs");
    let from = text.find(&format!("const {list}: &[Step] = &[")).expect("段の並び");
    let body = text[from..].split_once("= &[").expect("並びの始め").1;
    body.split_once("];").expect("並びの終わり").0.split(',').map(|s| s.trim().trim_start_matches("crate::").trim_start_matches("textbook::").trim_start_matches("super::").to_string()).filter(|s| !s.is_empty()).collect()
}

/// 全部の行 `rows` を、行ごとに新しいスレッドで（前の行の覚え書きが残らないように）`jobs` 個ずつ並べて読む
pub fn run<T: Send>(rows: &[Entry], jobs: usize, work: impl Fn(&Entry) -> T + Sync) -> Vec<Option<T>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new((0..rows.len()).map(|_| None).collect::<Vec<Option<T>>>());
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(e) = rows.get(k) else { break };
                let got = std::thread::scope(|t| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(t, || work(e)).expect("糸").join().ok());
                out.lock().unwrap()[k] = got;
            });
        }
    });
    out.into_inner().unwrap()
}
