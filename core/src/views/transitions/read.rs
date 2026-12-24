//! 0・1 の状態の動きの行を読む: どの書き方も、1 つの表（[`Model`]）にする。
//!
//! | 書き方 | 状態 | 入力 |
//! |---|---|---|
//! | 関数の名前 `transitions(G)`・定義の行 `G(x,y)=(x⊕y,x)`・`(x,y)↦(…)` | 値の成分の数だけの、初めの引数 | 残りの引数（`transitions(G)` だけ） |
//! | 漸化式 `x_(n+1)=…,y_(n+1)=…`（1 行でも、行を分けても） | 左辺の名前 | 右辺のほかの項 `u_(n)`・`T_(n+1)` と、決めていない文字 |
//! | 次の値 `Q'=T⊕Q` | 左辺の名前 | 決めていない文字 |
//!
//! 文字は、書けない名前（[`slot`]）に替えてから、いつもの式の道（`value_logic` の書き直し → 展開 → まとめて計算）に通す。
//! 同じ名前の座標・スライダーと混ざらず、`mod(x+y,2)` のように論理の記号を使わない式も同じ計算になる。
//! **0・1 でない値が 1 つでもあれば表にしない**（$x+y$ を黙ってブール関数と読まない）

use crate::expand::screen_name;
use crate::parser::{tokenize, Rel, Tok, Token};
use crate::timing::{self, Resumed};
use crate::views::{split_args, unwritten, written, Row};

/// 状態と入力の文字の数の上限。表は 2ⁿ 個なので、これより多いと覚えておけない（`value_logic/table.rs` と同じ）
const LARGEST: usize = 24;
/// 1 度に計算する組の数
const CHUNK: usize = 1 << 12;

/// 状態の動き 1 つ
#[derive(Debug, Clone)]
pub struct Model {
    /// 状態の文字（画面に出す名前。先頭が最上位のビット）
    pub states: Vec<String>,
    /// 入力の文字
    pub inputs: Vec<String>,
    /// 番号 状態 · 2^m + 入力 の、次の状態
    pub table: Vec<u32>,
    /// 行で決めた初めの状態
    pub start: Option<usize>,
    /// 入力の値が決まっていれば、t 歩目の入力の番号
    pub feed: Option<Vec<usize>>,
}

/// 読んだだけの行（まだ計算していない）
#[derive(Debug, Clone, Default)]
pub struct Rule {
    /// 状態の文字（計算エンジンの名前）
    pub states: Vec<String>,
    /// 入力（出す名前と、値の文）
    pub inputs: Vec<Input>,
    /// 値の成分の文。状態は [`slot`] の 0〜n−1、入力は n〜
    bodies: Vec<String>,
    /// 番号の文字（漸化式だけ）
    index: Option<String>,
    /// 誤りの文での呼び名（「G」「この写像」）
    called: String,
}

/// 入力 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub name: String,
    /// `u_(mod(t,3)+1)` のような、番号の入った項の文（番号の文字は [`INDEX`] に替えてある）。空なら、決めていない文字
    term: String,
    /// 番号が `n`・`n+1` そのものなら、そのずれ
    plain: Option<i64>,
}

/// 書けない名前（利用者の文字と混ざらない）
fn slot(k: usize) -> String {
    format!("{{stbit{k}}}")
}

const INDEX: &str = "{stindex}";

/// 論理の演算（書いたままの記号か、書き直した後の呼び出し）のある文か
pub fn logical(text: &str) -> bool {
    text.contains(['∧', '∨', '⊕', '⊙', '⊼', '⊽', '¬', '⇒', '⇔']) || ["@band(", "@bor(", "@bxor(", "@bnot(", "@bimp("].iter().any(|o| text.contains(o))
}

/// 文の字句と、字句ごとの文
struct Scan {
    toks: Vec<Token>,
    chars: Vec<char>,
}

impl Scan {
    fn new(text: &str) -> Option<Scan> {
        // 字句に分ける所が、集合の個数・階数を命令に替えるので、位置が合うように、先に替えた文で見る
        let counted = crate::views::set_of_sets::counted(text);
        let text = counted.as_deref().unwrap_or(text);
        Some(Scan { toks: tokenize(text).ok()?, chars: text.chars().collect() })
    }

    /// 終わりの印を除いた字句の数
    fn len(&self) -> usize {
        self.toks.len().saturating_sub(1)
    }

    fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).filter(|_| k < self.len()).map(|t| &t.tok)
    }

    fn var(&self, k: usize) -> Option<&str> {
        if let Some(Tok::Var(v)) = self.tok(k) { Some(v) } else { None }
    }

    /// 字句 a から b の手前までの文
    fn text(&self, a: usize, b: usize) -> String {
        self.chars[self.toks[a].pos..self.toks[b].pos].iter().collect()
    }

    /// `(` の字句に合う閉じ括弧
    fn close(&self, open: usize) -> Option<usize> {
        let mut depth = 0;
        for k in open..self.len() {
            match self.tok(k)? {
                Tok::LParen => depth += 1,
                Tok::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(k);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// 字句 k が `名前_(` なら、番号の字句の範囲
    fn index(&self, k: usize) -> Option<(usize, usize)> {
        (self.var(k).is_some() && self.tok(k + 1) == Some(&Tok::Sub) && self.tok(k + 2) == Some(&Tok::LParen)).then_some(())?;
        Some((k + 3, self.close(k + 2)?))
    }

    /// 番号 `n`・`n+1` の、文字とずれ
    fn shift(&self, (a, b): (usize, usize)) -> Option<(&str, u32)> {
        let v = self.var(a)?;
        match b - a {
            1 => Some((v, 0)),
            3 if self.tok(a + 1) == Some(&Tok::Plus) && self.tok(a + 2) == Some(&Tok::Num(1.0)) => Some((v, 1)),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// 行の形
// ---------------------------------------------------------------------------

/// `(x,y)` と、値の文
fn mapping(vars: &str, value: &str, called: &str) -> Option<Rule> {
    let vars = vars.trim();
    let inner = vars.strip_prefix('(').and_then(|v| v.strip_suffix(')')).unwrap_or(vars);
    let states: Vec<String> = split_args(inner)?.iter().map(|a| letter(&a.text)).collect::<Option<_>>()?;
    let distinct = states.iter().enumerate().all(|(k, s)| !states[..k].contains(s));
    if states.is_empty() || !distinct {
        return None;
    }
    let scan = Scan::new(value)?;
    let body = renamed(&scan, 0, scan.len(), &|k| scan.var(k).and_then(|v| states.iter().position(|s| s == v)).map(|p| (slot(p), k + 1)));
    Some(Rule { states, bodies: vec![body], called: called.into(), ..Default::default() })
}

/// 名前 1 つの文
fn letter(text: &str) -> Option<String> {
    let scan = Scan::new(text)?;
    (scan.len() == 1).then(|| scan.var(0).map(String::from)).flatten()
}

/// 字句 a..b の文を、`put` の言うとおりに替えたもの（`put` は、替えた文と、次に読む字句の番号）
fn renamed(scan: &Scan, a: usize, b: usize, put: &dyn Fn(usize) -> Option<(String, usize)>) -> String {
    let mut out = String::new();
    let mut k = a;
    while k < b {
        match put(k) {
            Some((text, next)) => {
                out += &text;
                // 後ろの空白（{and} の中など、隣の字とくっつくと別の名前になる所）を残す
                out.push(' ');
                k = next;
            }
            None => {
                out += &scan.text(k, k + 1);
                k += 1;
            }
        }
    }
    out
}

/// 式の一覧の関数（引数の数と値の数が分かるもの）
pub fn function(row: &Row, name: &str) -> Result<Rule, String> {
    let defs = crate::expand::current_defs();
    let shown = screen_name(name);
    let Some(arity) = crate::expand::function_arity(name) else {
        return Err(format!("{shown} は定義されていません（{shown}(x, y) = (x ⊕ y, x) のような写像の行を足してください）"));
    };
    let args = match defs.get(name) {
        Some(crate::expand::Def::Function { args, .. }) if args.len() == arity => args.clone(),
        _ => (0..arity).map(crate::equation::coord_name).collect(),
    };
    crate::expand::note_used(name);
    let call = format!("{}({})", written(name), (0..arity).map(slot).collect::<Vec<_>>().join(","));
    let count = row.exprs(&call)?.len();
    if count > arity {
        return Err(format!("{shown} の値は {count} 成分ですが、引数は {arity} 個です。状態の動きには、値の成分と同じ数の引数（とその後ろに、入力の引数）が要ります"));
    }
    let inputs = args[count..].iter().map(|a| Input { name: a.clone(), term: String::new(), plain: None }).collect();
    Ok(Rule { states: args[..count].to_vec(), inputs, bodies: vec![call], called: shown, index: None })
}

/// `(x,y)↦(…)` の文
pub fn arrow(text: &str) -> Option<Rule> {
    let (vars, value) = text.split_once('↦')?;
    mapping(vars, value, "この写像")
}

/// 名前の無い写像の行 `{mapping}((x,y),(…))`
pub fn unnamed(row: &Row) -> Option<Rule> {
    let args = row.args();
    let [vars, value] = args.as_slice() else { return None };
    logical(&value.text).then(|| mapping(&vars.text, &value.text, "この写像")).flatten().filter(|r| r.states.len() > 1)
}

/// 定義の行 `G(x,y)=(…)` の名前と写像（右辺が 2 つ以上の成分の組で、論理の演算があるもの）
pub fn definition(line: &str) -> Option<(String, Rule)> {
    if !line.contains('(') || !logical(line) {
        return None;
    }
    let (name, args) = crate::parser::definition_head(line)?;
    let (_, right) = line.split_once('=')?;
    let right = right.trim();
    let parts = split_args(right.strip_prefix('(')?.strip_suffix(')')?)?;
    if parts.len() < 2 || parts.len() != args.len() {
        return None;
    }
    let list = format!("({})", args.iter().map(|a| written(a)).collect::<Vec<_>>().join(","));
    Some((name.clone(), mapping(&list, right, &screen_name(&name))?))
}

/// 漸化式の行の部分
#[derive(Debug, Clone, PartialEq)]
enum Part {
    /// `x_(n+1)=…`（番号の文字, 右辺）か `Q'=…`（番号なし）
    Step { name: String, index: Option<String>, right: String },
    /// `x_0=1`（番号, 値の文）
    Start { name: String, at: i64, right: String },
}

/// 行の全部が漸化式と初めの値でできていれば、その並び
fn parts(line: &str) -> Option<Vec<Part>> {
    if !line.contains('=') || !line.contains(['_', '\'', '′']) && !line.contains(PLUS) {
        return None;
    }
    equations(line)?.iter().map(|p| part(p)).collect()
}

/// 名前 `name` を、2 つ以上先の番号 `x_(n+2)=…` で決めている行の、進む数
pub fn ahead(name: &str) -> Option<u32> {
    let head = format!("{}_(", written(name));
    crate::expand::current_defs().views.lines().iter().filter_map(|l| l.trim().strip_prefix(&head)?.split_once(')')).find_map(|(index, rest)| {
        let k: u32 = index.split_once('+')?.1.trim().parse().ok()?;
        (k > 1 && rest.trim_start().starts_with('=')).then_some(k)
    })
}

/// 次の値の印 $Q^{+}$
const PLUS: &str = "^(+)";

/// 「,」で並んだ等式。組どうしの等式 `(x_(n+1),y_(n+1))=(…,…)` は、成分ごとに分ける
fn equations(line: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for a in split_args(line)? {
        let inside = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(split_args);
        let pairs = a.text.split_once('=').and_then(|(l, r)| Some((inside(l)?, inside(r)?))).filter(|(l, r)| l.len() > 1 && l.len() == r.len());
        match pairs {
            Some((l, r)) => out.extend(l.iter().zip(&r).map(|(l, r)| format!("{}={}", l.text, r.text))),
            None => out.push(a.text),
        }
    }
    Some(out)
}

/// 番号でなく、′ か ⁺ で次の値を書く行か（`Q'=…`・`Q^(+)=…`）
pub fn primed(line: &str) -> bool {
    line.contains(['\'', '′']) || line.contains(PLUS)
}

fn part(text: &str) -> Option<Part> {
    let scan = Scan::new(text)?;
    let eq = (0..scan.len()).find(|&k| scan.tok(k) == Some(&Tok::Rel(Rel::Eq)))?;
    if eq + 1 >= scan.len() || (eq + 1..scan.len()).any(|k| matches!(scan.tok(k), Some(Tok::Rel(_)))) {
        return None;
    }
    let right = scan.text(eq + 1, scan.len()).trim().to_string();
    let head = scan.var(0)?;
    if eq == 2 && scan.tok(1) == Some(&Tok::Prime) || eq == 5 && scan.text(1, eq).trim() == PLUS {
        return Some(Part::Step { name: head.into(), index: None, right });
    }
    if let Some(range) = scan.index(0).filter(|r| r.1 + 1 == eq) {
        if let (1, Some(Tok::Num(v))) = (range.1 - range.0, scan.tok(range.0)) {
            return (v.fract() == 0.0 && v.abs() < 1e9).then(|| Part::Start { name: head.into(), at: *v as i64, right });
        }
        let (n, shift) = scan.shift(range)?;
        return (shift == 1 && n != head).then(|| Part::Step { name: head.into(), index: Some(n.into()), right });
    }
    let (name, digits) = crate::expand::split_subscript(head).filter(|_| eq == 1)?;
    Some(Part::Start { name: name.into(), at: digits.parse().ok()?, right })
}

/// 漸化式の集まり
pub struct System {
    pub rule: Rule,
    /// 初めの値（行で決めた番号と、状態の番号）
    pub start: Option<(i64, usize)>,
    /// 初めの値を決めていない状態の数
    pub missing: usize,
    /// 使った行のうち、いちばん上の段の行が決める名前
    pub first: String,
}

/// 行の中の漸化式が決める名前（1 行に何本でも。初めの値だけの行は空）
pub fn stepped(line: &str) -> Vec<String> {
    parts(line).unwrap_or_default().into_iter().filter_map(|p| if let Part::Step { name, .. } = p { Some(name) } else { None }).collect()
}

/// 1 行に並べた漸化式を、1 本ずつの定義の行 `x_(n+1)=…,x_0=1` に分けた文（番号の無い `Q'=…` は、ほかの行から使えないので None）。
/// 初めの値は、同じ名前の漸化式の後ろに付ける（数列の定義の行の書き方）
pub fn separated(line: &str) -> Option<Vec<String>> {
    let list = parts(line)?;
    let texts = equations(line)?;
    let mut out: Vec<(String, String)> = Vec::new();
    for (p, t) in list.iter().zip(&texts) {
        match p {
            Part::Step { index: None, .. } => return None,
            Part::Step { name, .. } => out.push((name.clone(), t.clone())),
            Part::Start { .. } => {}
        }
    }
    if out.len() < 2 {
        return None;
    }
    for (p, t) in list.iter().zip(&texts) {
        if let Part::Start { name, .. } = p {
            let own = out.iter_mut().find(|o| o.0 == *name)?;
            own.1 += &format!(",{t}");
        }
    }
    Some(out.into_iter().map(|o| o.1).collect())
}

/// 名前 `wanted` の漸化式と、その右辺が使うほかの漸化式を、式の一覧の行と `own`（今の行）から集めて 1 つにする。
/// 漸化式でなければ `Ok(None)`、漸化式だが 0・1 の動きとして読めない書き方なら `Err`
pub fn system(row: &Row, own: Option<&str>, wanted: &[String]) -> Result<Option<System>, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let mut all: Vec<Part> = Vec::new();
    let known = own.is_some_and(|o| lines.contains(&o));
    for l in own.filter(|_| !known).into_iter().chain(lines) {
        for p in parts(l).unwrap_or_default() {
            let same = |q: &Part| match (q, &p) {
                (Part::Step { name: a, .. }, Part::Step { name: b, .. }) => a == b,
                (Part::Start { name: a, at: i, .. }, Part::Start { name: b, at: j, .. }) => a == b && i == j,
                _ => false,
            };
            // 同じ名前の行が 2 つあれば、上の行
            if !all.iter().any(same) {
                all.push(p);
            }
        }
    }
    let step = |n: &str| all.iter().find_map(|p| if let Part::Step { name, index, right } = p { (name == n).then_some((index, right)) } else { None });
    // 右辺が使う漸化式も状態
    let mut used: Vec<String> = Vec::new();
    let mut work: Vec<String> = wanted.to_vec();
    while let Some(n) = work.pop() {
        let Some((_, right)) = step(&n).filter(|_| !used.contains(&n)) else { continue };
        used.push(n);
        let Some(scan) = Scan::new(right) else { return Ok(None) };
        work.extend((0..scan.len()).filter_map(|k| scan.var(k)).filter(|v| step(v).is_some()).map(String::from));
    }
    // 並びは、頼まれた名前の順、残りは行の順
    let rest = all.iter().filter_map(|p| if let Part::Step { name, .. } = p { Some(name.clone()) } else { None }).filter(|n| used.contains(n));
    let first = rest.clone().next();
    let mut states: Vec<String> = Vec::new();
    for n in wanted.iter().filter(|n| used.contains(n)).cloned().chain(rest) {
        if !states.contains(&n) {
            states.push(n);
        }
    }
    let Some(first) = first else { return Ok(None) };
    states.iter().for_each(|s| crate::expand::note_used(s));
    let mut rule = Rule { states: states.clone(), called: "この漸化式".into(), ..Default::default() };
    let mut rights: Vec<Vec<Piece>> = Vec::new();
    for s in &states {
        let Some((index, right)) = step(s) else { return Ok(None) };
        if rule.index.is_none() {
            rule.index = index.clone();
        }
        rights.push(pieces(row, right, index.as_deref(), &states, &mut rule.inputs)?);
    }
    rule.bodies = (0..states.len()).map(|k| assemble(&rights, k, states.len(), &mut Vec::new())).collect::<Result<_, _>>()?;
    // 初めの値: 全部の状態に同じ番号で決めてあるもの
    let given = |n: &str| -> Vec<(i64, Result<f64, String>)> {
        let own = all.iter().filter_map(|p| if let Part::Start { name, at, right } = p { (name == n).then(|| (*at, row.number(right, "初めの値"))) } else { None });
        // x_0 という名前のスライダー
        let sliders = [0i64, 1].into_iter().filter_map(|k| Some((k, Ok(row.params.get(&format!("{n}{k}")).filter(|v| v.im == 0.0)?.re))));
        let list: Vec<_> = own.collect();
        if list.is_empty() {
            let list: Vec<_> = sliders.collect();
            list.iter().for_each(|(k, _)| crate::expand::note_params(&[format!("{n}{k}")]));
            list
        } else {
            list
        }
    };
    let values: Vec<Vec<(i64, Result<f64, String>)>> = states.iter().map(|s| given(s)).collect();
    let missing = values.iter().filter(|v| v.is_empty()).count();
    let mut start = None;
    if let Some((at, _)) = values.first().and_then(|v| v.iter().min_by_key(|v| v.0)).filter(|_| missing == 0) {
        let mut code = 0;
        for (s, list) in states.iter().zip(&values) {
            let Some((_, v)) = list.iter().find(|v| v.0 == *at) else { return Err(format!("初めの値の番号をそろえてください（{}_{at} がありません）", screen_name(s))) };
            code = code * 2
                + match v.clone()? {
                    0.0 => 0,
                    1.0 => 1,
                    v => return Err(format!("{}_{at} は {} です。状態の動きの初めの値は 0 か 1 にしてください", screen_name(s), crate::equation::format_number(v))),
                };
        }
        start = Some((*at, code));
    }
    Ok(Some(System { rule, start, missing, first }))
}

/// 右辺の文を分けたもの
#[derive(Debug, Clone)]
enum Piece {
    Text(String),
    /// 状態か入力の番号（入力は、状態の後ろ）
    Now(usize),
    Input(usize),
    /// 状態の、次の値 `x_(n+1)`（順に替える書き方）
    Next(usize),
}

/// 右辺を読む。状態でも、決めた名前でもない文字は入力に足す
fn pieces(row: &Row, right: &str, index: Option<&str>, states: &[String], inputs: &mut Vec<Input>) -> Result<Vec<Piece>, String> {
    let scan = Scan::new(right).ok_or("漸化式の右辺が読めません")?;
    let defs = crate::expand::current_defs();
    let mut out = Vec::new();
    let mut add = |name: String, term: String, plain: Option<i64>| {
        inputs.iter().position(|i| i.name == name && i.term == term).unwrap_or_else(|| {
            inputs.push(Input { name, term, plain });
            inputs.len() - 1
        })
    };
    let mut k = 0;
    while k < scan.len() {
        let Some(v) = scan.var(k) else {
            out.push(Piece::Text(scan.text(k, k + 1)));
            k += 1;
            continue;
        };
        let state = states.iter().position(|s| s == v);
        if let Some(range) = scan.index(k) {
            let at = scan.shift(range).filter(|(n, _)| Some(*n) == index);
            match (state, at) {
                (Some(s), Some((_, 0))) => out.push(Piece::Now(s)),
                (Some(s), Some((_, _))) => out.push(Piece::Next(s)),
                (Some(_), None) => {
                    let n = index.unwrap_or("n");
                    return Err(format!("{0} の番号は {n} か {n}+1 にしてください（状態の動きは、1 つ前の値だけで次が決まるもの。2 つ前の値を使うなら、それを覚える文字の漸化式を足してください）", screen_name(v)));
                }
                (None, _) => {
                    let term = renamed(&scan, k, range.1 + 1, &|j| (scan.var(j) == index && index.is_some()).then(|| (INDEX.to_string(), j + 1)));
                    out.push(Piece::Input(add(v.to_string(), term, at.map(|a| i64::from(a.1)))));
                }
            }
            k = range.1 + 1;
            continue;
        }
        match state {
            Some(s) if index.is_none() => out.push(Piece::Now(s)),
            Some(_) => return Err(format!("{0} には番号を付けてください（{0}_{1}）", screen_name(v), index.unwrap_or("n"))),
            None if Some(v) == index => return Err(format!("番号 {v} を式の中で直接使うと、状態だけでは次が決まりません。u_{v} = … の行にして、入力 u_{v} として使ってください")),
            None if row.params.contains_key(v) || defs.get(v).is_some() || scan.tok(k + 1) == Some(&Tok::LParen) => out.push(Piece::Text(scan.text(k, k + 1))),
            None => out.push(Piece::Input(add(v.to_string(), String::new(), None))),
        }
        k += 1;
    }
    Ok(out)
}

/// 状態 k の右辺の文。`x_(n+1)` の所には、x の右辺を入れる
fn assemble(rights: &[Vec<Piece>], k: usize, n: usize, open: &mut Vec<usize>) -> Result<String, String> {
    if open.contains(&k) {
        return Err("次の値どうしが、互いを使っています（どちらから決めるかが決まりません）".into());
    }
    open.push(k);
    let mut out = String::new();
    for p in &rights[k] {
        match p {
            Piece::Text(t) => out += t,
            Piece::Now(s) => out += &format!("{} ", slot(*s)),
            Piece::Input(s) => out += &format!("{} ", slot(n + s)),
            Piece::Next(s) => out += &format!("({})", assemble(rights, *s, n, open)?),
        }
    }
    open.pop();
    Ok(out)
}

// ---------------------------------------------------------------------------
// 表にする
// ---------------------------------------------------------------------------

impl Rule {
    /// 論理の演算があるか
    pub fn logical(&self) -> bool {
        self.bodies.iter().any(|b| logical(b))
    }

    /// 0・1 の式らしい書き方か（論理の演算か、mod がある）
    pub fn boolean(&self) -> bool {
        self.logical() || self.bodies.iter().any(|b| b.contains("mod"))
    }

    /// 状態・入力の出す名前。同じ文字の入力が 2 つ（T_n と T_{n+1}）あれば、番号も出す
    fn shown(&self) -> (Vec<String>, Vec<String>) {
        let n = self.index.as_deref().unwrap_or("n");
        let inputs = self.inputs.iter().map(|i| {
            let same = self.inputs.iter().filter(|j| j.name == i.name).count() > 1;
            let term: String = i.term.replace(INDEX, n).split_whitespace().collect();
            if same && !term.is_empty() { term } else { screen_name(&i.name) }
        });
        (self.states.iter().map(|s| screen_name(s)).collect(), inputs.collect())
    }

    /// 全部の組で計算して、表にする（長くかかれば区切って、`Ok(None)`）
    pub fn table(&self, row: &Row) -> Result<Option<Vec<u32>>, String> {
        let (n, m) = (self.states.len(), self.inputs.len());
        let k = n + m;
        if k > LARGEST {
            return Err(format!("{} の状態と入力の文字は {k} 個です。0・1 の全部の組を調べられるのは {LARGEST} 個までです", self.called));
        }
        let slots: Vec<String> = (0..k).map(slot).collect();
        let head = format!("{{stmap}}({})=", slots.join(","));
        let mut exprs = Vec::new();
        for body in &self.bodies {
            let line = format!("{head}{body}");
            let line = crate::value_logic::row(&line, row.params)?.unwrap_or(line);
            exprs.extend(row.exprs(line.split_once('=').map_or("", |l| l.1))?);
        }
        if exprs.len() != n {
            return Err(format!("{} の値は {} 成分ですが、状態の文字は {n} 個です（同じ数にしてください）", self.called, exprs.len()));
        }
        let vars: Vec<&str> = slots.iter().map(|s| s.trim_matches(['{', '}'])).collect();
        let progs = exprs.iter().map(|e| row.compile(e, &vars)).collect::<Result<Vec<_>, _>>()?;
        let bit = |code: usize, j: usize| code >> (k - 1 - j) & 1;
        let total = 1usize << k;
        let key = row.key(&format!("transitions {:?}", self.bodies));
        let mut table: Vec<u32> = match timing::resume(&key) {
            Resumed::Done(t) => {
                timing::save::<Vec<u32>>(&key, Vec::clone(&t), true);
                return Ok(Some(t));
            }
            Resumed::Paused(t) => {
                timing::save::<Vec<u32>>(&key, t, false);
                return Ok(None);
            }
            Resumed::Continue(t) => t.unwrap_or_default(),
        };
        let job = timing::job();
        let mut out = vec![0.0; CHUNK];
        while table.len() < total {
            let from = table.len();
            let len = CHUNK.min(total - from);
            let cols: Vec<Vec<f64>> = (0..k).map(|j| (from..from + len).map(|c| bit(c, j) as f64).collect()).collect();
            let cols: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            table.resize(from + len, 0);
            for (j, p) in progs.iter().enumerate() {
                p.eval_batch_real(&cols, &mut out[..len]);
                for (i, v) in out[..len].iter().enumerate() {
                    // 計算の丸め（三角関数など）だけは 0・1 とみなす
                    let near = v.round();
                    if !((v - near).abs() <= 1e-12 && (near == 0.0 || near == 1.0)) {
                        return Err(self.not_bits(from + i, j, *v));
                    }
                    table[from + i] = table[from + i] * 2 + near as u32;
                }
            }
            if table.len() < total && job.out_of_time() {
                timing::note_unfinished(&format!("状態 {} 個まで", table.len() >> m));
                timing::save(&key, table, false);
                return Ok(None);
            }
        }
        timing::save(&key, table.clone(), true);
        Ok(Some(table))
    }

    /// 0・1 でない値が出たときの文
    fn not_bits(&self, code: usize, j: usize, v: f64) -> String {
        let k = self.states.len() + self.inputs.len();
        let (states, inputs) = self.shown();
        let at: Vec<String> = states.iter().chain(&inputs).enumerate().map(|(j, s)| format!("{s} = {}", code >> (k - 1 - j) & 1)).collect();
        let got = if v.is_finite() { format!("が {}", crate::equation::format_number(v)) } else { "に値がありません".into() };
        let which = if self.states.len() > 1 { format!(" {} 番目の成分", j + 1) } else { "値".into() };
        format!("{} は 0・1 の状態の動きではありません（{} のとき、次の{which}{got}）。0 と 1 の組での値が、いつも 0 か 1 になる式にしてください", self.called, at.join("、"))
    }

    /// 初めの番号 `first` から `count` 歩の入力の番号。決めていない文字か、値の無い項があれば None
    fn feed(&self, row: &Row, first: i64, count: usize) -> Result<Option<Vec<usize>>, String> {
        if self.inputs.is_empty() || self.inputs.iter().any(|i| i.term.is_empty()) {
            return Ok(None);
        }
        let mut out = Vec::with_capacity(count);
        for t in 0..count as i64 {
            let mut code = 0;
            for i in &self.inputs {
                let text = i.term.replace(INDEX, &format!("({})", first + t));
                // 値を 1 つずつ書いた T_0=1・T_1=1 は、番号つきの名前のスライダー
                let each = i.plain.and_then(|k| {
                    let name = format!("{}{}", i.name, first + t + k);
                    let v = row.params.get(&name).filter(|v| v.im == 0.0)?.re;
                    crate::expand::note_params(&[name]);
                    Some(v)
                });
                let Ok(v) = each.map_or_else(|| row.number(&text, "入力"), Ok) else { return if t == 0 { Ok(None) } else { Ok(Some(out)) } };
                if v != 0.0 && v != 1.0 {
                    return Err(format!("入力 {} の番号 {} の値は {} です。0 か 1 にしてください", screen_name(&i.name), first + t, crate::equation::format_number(v)));
                }
                code = code * 2 + v as usize;
            }
            out.push(code);
        }
        Ok(Some(out))
    }

    /// 表と、入力の値（`count` 歩）
    pub fn model(&self, row: &Row, start: Option<(i64, usize)>, count: usize) -> Result<Option<Model>, String> {
        let Some(table) = self.table(row)? else { return Ok(None) };
        let feed = self.feed(row, start.map_or(0, |s| s.0), count)?;
        let (states, inputs) = self.shown();
        Ok(Some(Model { states, inputs, table, start: start.map(|s| s.1), feed }))
    }
}

/// 引数の文が名前 1 つなら、その名前
pub fn name(text: &str) -> Option<String> {
    letter(text).map(|n| unwritten(&n))
}
