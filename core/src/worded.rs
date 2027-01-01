//! 言葉と式の混ざった教科書の文のままの主張（「$f(x)=\lvert x\rvert$ は $x=0$ で連続だが微分可能でない」）の真偽を、文の部分ごとの答えから決める段。
//!
//! 画面の変換（`web/src/lib/wordedClaims.ts`）が、行を、閉じた文の組み合わせ `@worded⟪今までの変換の文⟫⟪定義の行⟫木` に直してから渡す。
//! ほかの行の条件として読むとき（「$f$ は単射」の下の行）と、この段で決まらないときは、今までの変換の文のまま読む。
//!
//! | 木 | 意味 |
//! |---|---|
//! | `L⟪閉じる文字␟文␟見せる文⟫` | 文 1 つ。今までの読み方・判定（[`crate::generic::install`] と [`crate::equation::compile_with`]）にそのまま渡す |
//! | `A⟪…⟫`・`O⟪…⟫`・`N⟪…⟫`・`I⟪…⟫`・`E⟪…⟫` | かつ・または・でない・ならば・同値 |
//! | `T⟪…⟫` | 同じ意味の書き方。前から順に読み、真偽の決まったものを使う（⇔ と、⇒ 2 つなど） |
//! | `C⟪…⟫`・`X⟪…⟫` | 文字に値を入れた文。どれかが偽なら ∀ の文は偽、どれかが真なら ∃ の文は真。ほかは決めない |
//! | `M⟪葉⟫` | 葉の否定。文字に全部値があるときだけ（そうでないと、∀ の否定になる） |
//! | `P⟪木⟫` | 述語 1 つの文。今までの読み方で真偽が決まれば、行をその文に戻す |
//! | `W⟪A⇒B B⇒A⟫` | 「B のときに限り A」。A⇒B が偽なら偽、どちらも真なら真。A⇒B だけが真のときは、本によって意味が違うので決めない |
//!
//! - ここでは新しい判定をしない。部分のどれかが決まらず、全体の真偽がそれによるときは「決められません」、部分が読めなければ、その部分を示して断る
//! - 「閉じる文字」は、値を決めていない文字。上の行かスライダーで値が決まっていれば、その値のまま読み、決まっていなければ ∀ を付ける。
//!   `!` の付いたもの（必要条件・同値）は、どの文字にも値があるときは、文字を動かして読む

use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::expand::Installed;
use std::cell::{Cell, RefCell};

/// 文の印（`wordedClaims.ts` の `WORDED`）
const SIGN: &str = "@worded";
const FIELD: char = '␟';
/// 部分を読み始めてよいのは、読み始めてからここまで（1 行の判定が 1 秒を超えないように）
const LAST_MS: f64 = 600.0;

/// 文の木
#[derive(Debug, Clone, PartialEq)]
enum Tree {
    Leaf { over: Vec<(String, String)>, varies: bool, text: String, shown: String },
    Node(char, Vec<Tree>),
}

/// 部分の答え
#[derive(Debug, Clone, PartialEq)]
enum Said {
    Sure(bool),
    Open,
    Unread(String),
}

/// 1 行の答え
#[derive(Clone)]
struct Found {
    /// 無ければ、今までの読み方のまま
    kind: Option<Result<String, String>>,
    notes: Vec<String>,
    used: Vec<String>,
    sliders: Vec<String>,
}

thread_local! {
    /// 最後に答えた行（1 回描く間に、同じ行が何度か読み込まれる）
    static LAST: RefCell<Option<(String, Found)>> = const { RefCell::new(None) };
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// `⟪…⟫` の中身と、その後ろ
fn group(t: &str) -> Option<(&str, &str)> {
    let t = t.strip_prefix('⟪')?;
    let mut depth = 1;
    for (k, c) in t.char_indices() {
        match c {
            '⟪' => depth += 1,
            '⟫' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((&t[..k], &t[k + c.len_utf8()..]));
        }
    }
    None
}

impl Tree {
    fn read(t: &str) -> Option<(Tree, &str)> {
        let op = t.chars().next()?;
        let (inner, rest) = group(&t[op.len_utf8()..])?;
        if op == 'L' {
            let [over, text, shown] = inner.split(FIELD).collect::<Vec<_>>()[..] else { return None };
            let varies = over.starts_with('!');
            let over = over.trim_start_matches('!').split(';').filter(|o| !o.is_empty()).map(|o| o.split_once('∈').map(|(v, d)| (v.trim().to_string(), d.trim().to_string()))).collect::<Option<Vec<_>>>()?;
            return Some((Tree::Leaf { over, varies, text: text.trim().into(), shown: shown.trim().into() }, rest));
        }
        let mut parts = Vec::new();
        let mut at = inner;
        while !at.is_empty() {
            let (p, next) = Tree::read(at)?;
            parts.push(p);
            at = next;
        }
        let count = match op {
            'N' | 'M' | 'P' => parts.len() == 1,
            'I' | 'E' | 'W' => parts.len() == 2,
            'A' | 'O' | 'T' | 'C' | 'X' => !parts.is_empty(),
            _ => false,
        };
        count.then_some((Tree::Node(op, parts), rest))
    }
}

/// 名前の、印を除いた字（`a_(1)` とスライダーの `a1`）
fn letters(n: &str) -> String {
    n.chars().filter(|c| !matches!(c, '_' | '(' | ')' | '{' | '}' | ' ')).collect()
}

/// 種類の文が言い切っている真か偽
fn truth(kind: &str) -> Option<bool> {
    if let Some(v) = crate::consistent::verdict(kind) {
        return Some(v);
    }
    let head: String = kind.chars().take(80).collect();
    if ["調べた", "見積もり", "近似", "決められません", "判定できません", "決まりません", "分かりません"].iter().any(|w| head.contains(w)) {
        return None;
    }
    let first = |words: &[&str]| words.iter().filter_map(|w| head.find(w)).min();
    match (first(&["（真）"]), first(&["（偽）", "としては偽"])) {
        (Some(a), Some(b)) => Some(a < b),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        _ => None,
    }
}

/// 見せる文・答え・計算エンジンの文・注
type Part = (String, Said, String, Vec<String>);

struct Reader<'a> {
    src: String,
    params: &'a Params,
    start: f64,
    /// 部分ごとの、見せる文・答え・計算エンジンの文・注
    parts: Vec<Part>,
}

impl Reader<'_> {
    /// 上の行か、スライダーで値の決まった文字か
    fn fixed(&self, name: &str) -> bool {
        let n = letters(name);
        self.params.keys().any(|p| letters(p) == n) || self.src.lines().filter_map(|l| l.split_once('=')).any(|(h, _)| letters(h) == n)
    }

    /// 宣言の行 `A,B∈M_2(ℝ)` の、その文字の範囲
    fn declared(&self, name: &str) -> Option<String> {
        let n = letters(name);
        self.src.lines().filter(|l| !l.contains(['⇒', '⇔', '∧', '∨', '∀', '∃', '@', '=', '<', '>'])).find_map(|l| {
            let (names, range) = l.split_once('∈')?;
            (!range.contains('∈') && names.split(',').any(|v| letters(v) == n)).then(|| range.trim().to_string())
        })
    }

    fn leaf(&mut self, over: &[(String, String)], varies: bool, text: &str, shown: &str) -> Said {
        let mut open: Vec<&(String, String)> = over.iter().filter(|(v, _)| !self.fixed(v)).collect();
        if open.is_empty() && varies {
            open = over.iter().collect();
        }
        let heads: String = open.iter().map(|(v, d)| format!("@forall({v}∈{}) ", self.declared(v).as_ref().unwrap_or(d))).collect();
        let row = if heads.is_empty() { text.to_string() } else { format!("{heads}({text})") };
        let late = !crate::mesh::fixed_timing() && crate::timing::now_ms() - self.start > LAST_MS;
        let (said, kind, notes) = if late { (Said::Open, String::new(), Vec::new()) } else { self.answer(&row) };
        self.parts.push((shown.to_string(), said.clone(), kind, notes));
        said
    }

    /// 1 つの行として読んだ答え
    fn answer(&self, row: &str) -> (Said, String, Vec<String>) {
        let read = crate::expand::isolated(|| {
            let mut own = [row.to_string()];
            let _defs = crate::generic::install(&self.src, &mut own, self.params)?;
            let plot = crate::equation::compile_with(&own[0], self.params, &Space::standard())?;
            let kind = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
            let mut notes = crate::expand::notes();
            if let Plot::Scene(s) = &plot {
                notes.extend(s.notes.iter().cloned());
            }
            Ok::<_, String>((kind, notes))
        });
        match read {
            Ok((kind, notes)) => {
                let said = truth(&kind).map_or(Said::Open, Said::Sure);
                // 決めていない名前（約数の個数 σ_0 など）に値を入れた反例は、その名前の意味を読めていない
// 式に値の無い点（0 で割るなど）も、反例ではない
                let guessed = |t: &str| t.contains("決めていないので、どの値でも") || t.contains("辺に値がありません");
                let loose = said == Said::Sure(false) && (guessed(&kind) || notes.iter().any(|n| guessed(n)));
                (if loose { Said::Open } else { said }, kind, notes)
            }
            Err(e) => (Said::Unread(e), String::new(), Vec::new()),
        }
    }

    /// 同じ意味の書き方（`T`）・値を入れた文（`C`・`X`）を前から順に読み、真偽の決まったところで止める。ほかの書き方の記録は残さない
    fn ways(&mut self, t: &Tree) -> Said {
        let Tree::Node(op, parts) = t else { return Said::Open };
        let from = self.parts.len();
        let mut best: Option<(Said, Vec<Part>)> = None;
        for p in parts {
            let said = self.tree(p);
            let told = self.parts.split_off(from);
            let stop = match op {
                'C' => said == Said::Sure(false),
                'X' => said == Said::Sure(true),
                _ => matches!(said, Said::Sure(_)),
            };
            if stop {
                self.parts.extend(told);
                return said;
            }
            if *op == 'T' && best.as_ref().is_none_or(|(b, told)| matches!(b, Said::Unread(_)) && said == Said::Open && !told.is_empty()) {
                best = Some((said, told));
            }
        }
        let Some((said, told)) = best else { return Said::Open };
        self.parts.extend(told);
        said
    }

    fn tree(&mut self, t: &Tree) -> Said {
        use Said::{Open, Sure, Unread};
        let (op, parts) = match t {
            Tree::Leaf { over, varies, text, shown } => return self.leaf(over, *varies, text, shown),
            Tree::Node('T' | 'C' | 'X', _) => return self.ways(t),
            Tree::Node('P', parts) => return self.tree(&parts[0]),
            // 決まったものについての文だけは、否定の答えが、答えの逆になる
            Tree::Node('M', parts) => match &parts[0] {
                Tree::Leaf { over, .. } if over.iter().all(|(v, _)| self.fixed(v)) => ('N', parts),
                _ => return Said::Open,
            },
            Tree::Node(op, parts) => (*op, parts),
        };
        // かつ・またはは、決まったところで止める
        let mut all: Vec<Said> = Vec::new();
        for p in parts {
            all.push(self.tree(p));
            if all.last() == Some(&Said::Sure(op == 'O')) && matches!(op, 'A' | 'O') {
                break;
            }
        }
        let flip = |s: &Said| if let Sure(b) = s { Sure(!b) } else { s.clone() };
        let any = |want: bool, v: &[Said]| {
            if v.contains(&Sure(want)) {
                return Sure(want);
            }
            v.iter().find(|s| matches!(s, Unread(_))).or_else(|| v.iter().find(|s| **s == Open)).cloned().unwrap_or(Sure(!want))
        };
        match op {
            'N' => flip(&all[0]),
            'A' => any(false, &all),
            'O' => any(true, &all),
            'I' => any(true, &[flip(&all[0]), all[1].clone()]),
            'E' => match (&all[0], &all[1]) {
                (Sure(a), Sure(b)) => Sure(a == b),
                _ => any(false, &all.iter().filter(|s| !matches!(s, Sure(_))).cloned().collect::<Vec<_>>()),
            },
            _ => match (&all[0], &all[1]) {
                (Sure(false), _) => Sure(false),
                (Sure(true), Sure(false)) => Open,
                _ => any(false, &all),
            },
        }
    }
}

/// 計算エンジンの「成り立たない（偽）。x = −1 で…」の、真偽の後
fn reason(kind: &str) -> String {
    let rest = ["成り立つ（真）", "一般には成り立たない（偽）", "成り立たない（偽）"].iter().find_map(|h| kind.strip_prefix(h)).unwrap_or("");
    let rest = rest.trim_start_matches(['。', '：', ':', ' ']);
    // 全体が括弧 1 組なら外す
    rest.strip_prefix('（').and_then(|r| r.strip_suffix('）')).filter(|r| !r.contains('（') || r.find('（') < r.find('）')).unwrap_or(rest).to_string()
}

/// 今までの変換の文と、述語 1 つの文か
fn kept(row: &str) -> Option<(String, bool)> {
    let (old, rest) = group(row.trim().strip_prefix(SIGN)?)?;
    let (_, tree) = group(rest)?;
    Some((old.trim().to_string(), tree.starts_with('P')))
}

fn evaluate(src: &str, row: &str, params: &Params) -> Result<(String, Vec<String>), String> {
    let broken = || "この文の読み方を組み立てられません".to_string();
    let (_, rest) = group(&row[SIGN.len()..]).ok_or_else(broken)?;
    let (defs, rest) = group(rest).ok_or_else(broken)?;
    let (tree, "") = Tree::read(rest).ok_or_else(broken)? else { return Err(broken()) };
    let defs: Vec<&str> = defs.split(FIELD).filter(|d| !d.is_empty()).collect();
    // 文の中で決めた f(x)=… は、上の行の同じ名前より先
    let heads: Vec<String> = defs.iter().filter_map(|d| d.split_once('=')).map(|(h, _)| letters(h)).collect();
    let mut lines: Vec<&str> = src.lines().filter(|l| !l.split_once('=').is_some_and(|(h, _)| heads.contains(&letters(h)))).collect();
    lines.extend(&defs);
    let mut r = Reader { src: lines.join("\n"), params, start: crate::timing::now_ms(), parts: Vec::new() };
    let said = r.tree(&tree);
    let mut notes: Vec<String> = Vec::new();
    for (.., n) in &r.parts {
        n.iter().for_each(|n| if !notes.contains(n) { notes.push(n.clone()) });
    }
    let word = |s: &Said| match s {
        Said::Sure(true) => "真",
        Said::Sure(false) => "偽",
        _ => "決められません",
    };
    let listed = r.parts.iter().map(|(shown, s, ..)| format!("「{shown}」は{}", word(s))).collect::<Vec<_>>().join("、");
    let why: Vec<String> = r.parts.iter().filter(|p| matches!(p.1, Said::Sure(_))).map(|p| (p.0.clone(), reason(&p.2))).filter(|p| !p.1.is_empty()).map(|(shown, w)| if r.parts.len() == 1 { w } else { format!("「{shown}」: {w}") }).collect();
    let head = match said {
        Said::Sure(true) => "成り立つ（真）",
        Said::Sure(false) => "成り立たない（偽）",
        Said::Open => {
            let limited = matches!(&tree, Tree::Node('W', _)) && !r.parts.iter().any(|p| p.1 == Said::Open);
            let more = if limited { "。「〜のときに限る」を、〜のときはいつも成り立つ、という意味も含めて読むかで、答えが変わります" } else { "" };
            let told = if listed.is_empty() { String::new() } else { format!("（{listed}{more}）") };
            return Ok((format!("真か偽か、この方法では決められません{told}"), notes));
        }
        Said::Unread(e) => {
            let shown = r.parts.iter().find(|p| p.1 == Said::Unread(e.clone())).map_or("", |p| p.0.as_str());
            // 言葉そのものが読めないとき、中の誤りの文（変数 'は' …）は手がかりにならない
            return Err(if e.contains("の部分が読めません") { format!("「{shown}」の部分が読めません。{ASK}") } else { format!("「{shown}」の部分が読めません: {e}") });
        }
    };
    let mut kind = if r.parts.len() == 1 { format!("{head}（{} と読みました）", r.parts[0].0) } else { format!("{head}（{listed}）") };
    for w in why {
        kind.push_str(&format!("（{w}）"));
    }
    Ok((kind, notes))
}

const ASK: &str = "式か、ほかの言い方で書いてください";

/// 言葉の残った行の誤り「変数 '空' はここでは使えません」「余分な文字があります」を、読めない言葉を示す文に
pub(crate) fn unread(source: &str, err: &str) -> Option<String> {
    let word = |c: char| matches!(c, '\u{3041}'..='\u{309f}' | '\u{30a1}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}' | '々');
    let name = err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')).map(|x| x.0);
    let letter = name.and_then(|n| n.chars().next()).filter(|c| word(*c));
    let broken = ["ここで式が終わるはずです", "使えない文字"].iter().any(|h| err.starts_with(h));
    if letter.is_none() && !broken {
        return None;
    }
    // 続いた言葉（2 字以上）。名前 1 字の集合・事象は言葉でない
    let runs: Vec<&str> = source.split(|c: char| !word(c)).filter(|r| r.chars().count() > 1 || letter.is_some_and(|c| r.starts_with(c))).collect();
    let run = letter.and_then(|c| runs.iter().find(|r| r.contains(c))).or_else(|| runs.iter().max_by_key(|r| r.chars().count()))?;
    Some(format!("「{run}」の部分が読めません。{ASK}"))
}

/// 一覧の中のこの形の行を読む。`rows` に無く、一覧にも無ければ None（ふつうの読み方へ）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<Result<Installed, String>> {
    let ours = |l: &str| l.trim_start().starts_with(SIGN);
    if !rows.iter().any(|r| ours(r)) && !src.contains(SIGN) {
        return None;
    }
    // ほかの行は、今までの変換の文のまま（自分の行は除く）
    let own: Vec<String> = rows.iter().filter(|r| ours(r)).map(|r| r.trim().to_string()).collect();
    let plain = src.lines().filter(|l| !own.iter().any(|o| o == l.trim())).map(|l| if ours(l) { kept(l).map_or_else(String::new, |k| k.0) } else { l.to_string() }).collect::<Vec<_>>().join("\n");
    let mut told: Vec<Found> = Vec::new();
    for r in rows.iter_mut().filter(|r| ours(r)) {
        if INSIDE.with(Cell::get) {
            return Some(Err("文の中の文は読めません".into()));
        }
        let (old, alone) = kept(r).unwrap_or_default();
        let key = format!("{plain}\n{r}\n{params:?}\n{}", crate::mesh::fixed_timing());
        let known = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == key).map(|x| x.1.clone()));
        let found = known.unwrap_or_else(|| {
            INSIDE.with(|i| i.set(true));
            let (found, used, sliders) = crate::expand::recorded(|| {
                let reader = Reader { src: format!("{plain}\n{old}"), params, start: crate::timing::now_ms(), parts: Vec::new() };
                // 今までの読み方で、読み残しなく真偽が決まるか
                let before = || if old.is_empty() { None } else { Some(reader.answer(&old)) };
                let sure = |a: &Option<(Said, String, Vec<String>)>| a.as_ref().is_some_and(|a| matches!(a.0, Said::Sure(_)) && !a.1.contains("決めてい") && !a.2.iter().any(|n| n.contains("決めてい")));
                if alone && sure(&before()) {
                    return None;
                }
                let new = evaluate(&plain, r.trim(), params);
                let decided = new.as_ref().is_ok_and(|(k, _)| matches!(truth(k), Some(_)));
                if !decided && !alone {
                    let a = before();
                    if sure(&a) || new.is_err() && a.is_some_and(|a| !matches!(a.0, Said::Unread(_))) {
                        return None;
                    }
                }
                Some(new)
            });
            INSIDE.with(|i| i.set(false));
            let (kind, notes) = match found {
                None => (None, Vec::new()),
                Some(Ok((k, n))) => (Some(Ok(k)), n),
                Some(Err(e)) => (Some(Err(e)), Vec::new()),
            };
            Found { kind, notes, used, sliders }
        });
        LAST.with(|l| *l.borrow_mut() = Some((key, found.clone())));
        match &found.kind {
            // 今までの読み方のまま
            None => {
                *r = old;
                continue;
            }
            Some(Ok(k)) => *r = crate::complex_rows::said(k.clone(), String::new()),
            Some(Err(e)) => return Some(Err(e.clone())),
        }
        told.push(found);
    }
    // 自分の行も一覧に入っているときは、戻した文で
    let back: Vec<&String> = rows.iter().filter(|r| !own.contains(r)).collect();
    let plain = if src.lines().any(|l| own.iter().any(|o| o == l.trim())) { back.iter().fold(plain, |p, r| format!("{p}\n{r}")) } else { plain };
    let out = crate::generic::install(&plain, rows, params);
    for f in &told {
        f.used.iter().for_each(|n| crate::expand::note_used(n));
        crate::expand::note_params(&f.sliders);
        rows.iter().for_each(|r| f.notes.iter().for_each(|n| crate::textbook::tell(r, n)));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees() {
        let (t, rest) = Tree::read("A⟪L⟪x∈ℝ␟x=1⇒x^(2)=1␟x = 1 ⇒ x² = 1⟫N⟪L⟪!x∈ℝ;n∈ℤ␟x=n␟x = n⟫⟫⟫").expect("木");
        assert_eq!(rest, "");
        let Tree::Node('A', parts) = t else { panic!() };
        assert_eq!(parts.len(), 2);
        let Tree::Node('N', inner) = &parts[1] else { panic!() };
        let Tree::Leaf { over, varies, .. } = &inner[0] else { panic!() };
        assert!(*varies);
        assert_eq!(over[1], ("n".to_string(), "ℤ".to_string()));
        assert!(Tree::read("N⟪⟫").is_none());
    }

    #[test]
    fn verdicts() {
        assert_eq!(truth("成り立つ（真）（x = 1）"), Some(true));
        assert_eq!(truth("真か偽か、この方法では決められません"), None);
        assert_eq!(reason("成り立たない（偽）（x = −1）"), "x = −1");
    }

    #[test]
    fn the_words_left_are_named() {
        let said = unread("空集合はすべての集合の部分集合である", "変数 '空' はここでは使えません（使える変数: x, y）");
        assert_eq!(said.as_deref(), Some("「空集合はすべての集合の部分集合である」の部分が読めません。式か、ほかの言い方で書いてください"));
        assert_eq!(unread("x+k", "変数 'k' はここでは使えません"), None);
    }
}
