//! 番号つきの集合の極限 $\lim_{n\to\infty}A_n$ と、その略記 $A_\infty$（2026-12-24 の利用者の頼み）。
//!
//! 集合の列の極限は、上極限 $\bigcap_n\bigcup_{k\ge n}A_k$ と下極限 $\bigcup_n\bigcap_{k\ge n}A_k$ が同じ集合になるときの、その集合。
//! 番号に $\infty$ を代入した集合ではない（$A_n=[0,1-\frac1n]$ の極限は $[0,1)$ で、1 は入らない）。
//!
//! - 行と定義の文の `@lim(n,∞) A_(n)` は数の極限と同じ文で届くので、中身が集合なら [`OP`] に書き直す。数・点の列の極限は変えない
//! - `{A_infty}` は、名前 $A$ が番号つきの集合で、$A_\infty$ をほかの行もスライダーも決めていないときだけ、この極限と読む
//! - 段を重ねて作る列 $C_{n+1}=\frac13C_n\cup\dots$ は、初めの 2 段の包含が決まれば、どの段も同じ向きに変わる（右辺が ∖ などを使わないとき）
//!   ので、$\bigcap_nC_n$ か $\bigcup_nC_n$ に直す
//! - 端が振動する列（文書 33 の残りの組 2）: $[0,2+\sin\frac{n\pi}2]$ は、周期の類に分ける（[`classes`]）。$[0,2+\sin n]$ は、端の値が
//!   $[1,3]$ に詰まり、どの値も限り無く多くの番号では取らないことから決める（[`swinging`]）
//! - 集合に直すのは解析器（`parser/notation.rs`）と [`settled`]。上極限と下極限が違えば「極限はありません」と言う

use std::cell::RefCell;

use crate::eval::Params;
use crate::parser::{Expr, SetE};
use crate::textbook::waves;

/// 集合の極限の命令 `@limset(n,∞) A_(n)`
pub(crate) const OP: &str = "limset";
const PLAIN: &str = "@lim(";

thread_local! {
    /// 今の行を読む間に見つけた、極限の無い列の誤り
    static NONE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// 行を読む。極限の無い列に当たって読めなかったのなら、その誤りを言う（読み手は集合と読めないと次の読み方へ進み、別の誤りになる）
pub(crate) fn explained<T>(read: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    NONE.with(|n| n.borrow_mut().take());
    let out = read();
    match NONE.with(|n| n.borrow_mut().take()) {
        Some(why) => out.map_err(|_| why),
        None => out,
    }
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '{' | '}')
}

/// `{A_infty}` の A
fn endless_name(word: &str) -> Option<&str> {
    let name = word.strip_prefix('{')?.strip_suffix('}')?;
    let name = name.strip_suffix("_infty").or_else(|| name.strip_suffix("_∞"))?;
    (!name.is_empty()).then_some(name)
}

/// 文の頭が集合か: 波括弧・端が 2 つの角括弧の区間・番号つきの集合の名前（括弧で包んだものも）
fn starts_with_set(text: &str, family: &dyn Fn(&str) -> bool) -> bool {
    let t = text.trim_start();
    if t.starts_with('⦃') || t.starts_with("@big") {
        return true;
    }
    if let Some(inner) = t.strip_prefix('(') {
        return starts_with_set(inner, family);
    }
    if t.starts_with('[') {
        // [a, b]・[a, b)
        let mut depth = 0i32;
        let mut commas = 0;
        for c in t.chars() {
            match c {
                '(' | '[' | '⦃' => depth += 1,
                ')' | ']' | '⦄' => depth -= 1,
                ',' if depth == 1 => commas += 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        return commas == 1;
    }
    let name: String = t.chars().take_while(|c| word(*c)).collect();
    // 名前の後の `_(` まで読んでいる。A(t) は、文字ごとの集合の名前に `(` を付けて聞く
    t[name.len()..].starts_with('(')
        && match name.strip_suffix('_') {
            Some(n) => family(&crate::expand::set_def_name(n)),
            None => !name.is_empty() && family(&format!("{}(", crate::expand::set_def_name(&name))),
        }
}

/// 開いた括弧の続きの、閉じ括弧の位置
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    text.char_indices().find_map(|(k, c)| {
        depth += i32::from("([⦃".contains(c)) - i32::from(")]⦄".contains(c));
        (depth < 0).then_some(k)
    })
}

/// `[a, b)` で始まるか
fn half_open(t: &str) -> bool {
    t.strip_prefix('[').and_then(|r| closing(r).map(|k| r[k..].starts_with(')'))) == Some(true)
}

/// 書き直した文（変わらなければ None）
fn rewritten(text: &str, family: &dyn Fn(&str) -> bool, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    let mut changed = false;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(PLAIN) {
            let end = closing(after).unwrap_or(after.len());
            // 閉じ括弧の後ろ（閉じ間違いの ⦄ は 3 バイト）
            let next = end + after[end..].chars().next().map_or(0, char::len_utf8);
            if end < after.len() && starts_with_set(&after[next..], family) {
                out.push_str(&format!("@{OP}({})", &after[..end]));
                rest = &after[next..];
                changed = true;
                continue;
            }
            out.push_str(PLAIN);
            rest = after;
            continue;
        }
        let c = rest.chars().next()?;
        let free = !out.ends_with(word);
        if let Some(close) = rest.find('}').filter(|_| c == '{' && free) {
            let name = &rest[..close + 1];
            // 左辺の A_∞ = … は、自分で決める行
            let defines = out.trim().is_empty() && rest[close + 1..].trim_start().starts_with('=');
            if let Some(a) = endless_name(name).filter(|a| !defines && family(&crate::expand::set_def_name(a)) && !taken(&crate::expand::set_def_name(name))) {
                let shown = if a.chars().count() > 1 && !a.chars().all(char::is_alphanumeric) { format!("{{{a}}}") } else { a.to_string() };
                let whole = |t: &str, end: bool| t.trim().is_empty() || if end { t.trim_start().starts_with('=') } else { t.trim_end().ends_with('=') };
                let limit = format!("@{OP}(n,∞) {shown}_(n)");
                let alone = whole(&out, false) && whole(&rest[close + 1..], true);
                let held = out.trim_end().ends_with('(') && rest[close + 1..].trim_start().starts_with(')');
                out.push_str(&if alone || held { limit } else { format!("({limit})") });
                rest = &rest[close + 1..];
                changed = true;
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    changed.then_some(out)
}

/// `(a, b]` か
fn half_shut(t: &str) -> bool {
    t.strip_prefix('(').and_then(|r| closing(r).map(|k| &r[k..] == "]")) == Some(true)
}

fn candidate(text: &str) -> bool {
    text.contains(PLAIN) || text.contains("_infty}") || text.contains("_∞}")
}

/// 番号つきの集合の定義の行 `A_(n)=[0,1/n]`・`C_(n+1)=…` の名前（定義の表ができる前に、文だけで見る）
fn numbered(line: &str) -> Option<String> {
    let (head, body) = line.split_once('=')?;
    let (name, index) = head.trim().split_once('(')?;
    let (name, call) = name.strip_suffix('_').map_or((name, "("), |n| (n, ""));
    if !index.trim_end().ends_with(')') || name.trim().is_empty() || !name.trim().chars().all(word) || name.contains("infty") {
        return None;
    }
    let set = starts_with_set(body, &|_| false) || body.contains(['∪', '∩', '∖', '△', '×']) || body.trim_start().starts_with('(') && half_shut(body.trim());
    set.then(|| format!("{}{call}", crate::expand::set_def_name(name.trim())))
}

/// 定義の行（変わらなければ None）
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    if !lines.iter().any(|l| candidate(l)) {
        return None;
    }
    let families: Vec<String> = lines.iter().filter_map(|l| numbered(l)).collect();
    let heads: Vec<String> = lines.iter().filter_map(|l| l.split_once('=')).map(|(h, _)| crate::expand::set_def_name(h)).collect();
    let taken = |n: &str| params.contains_key(n) || heads.iter().any(|h| h == n);
    let mut changed = false;
    let out = lines
        .iter()
        .map(|l| match rewritten(l, &|n| families.iter().any(|f| f == n), &taken) {
            Some(t) => {
                changed = true;
                t
            }
            None => l.to_string(),
        })
        .collect();
    changed.then_some(out)
}

/// 名前が、番号つきの集合か（点の列 $(0,\frac1n)$ は、点の極限のまま）
fn is_family(name: &str, intervals: bool) -> bool {
    use crate::views::families::{member, Style};
    // 文字ごとの集合 A(t)
    if let Some(n) = name.strip_suffix('(') {
        // 値が組の関数 F(t) = (sin t, t²) は、使う側が集合のときだけ区間
        // （引数の数は、集合の族なら 1 つと限らない。右辺が組だけの F(x,y) = (x² − y, xy) は、開かずに点の値の写像）
        return (intervals || !crate::views::families::pair_valued(n)) && member(n, Style::Call, &[Expr::Num(1.0)]).is_some();
    }
    match crate::expand::seq_def(name) {
        Some(s) => s.single_step().is_some_and(|(_, _, body)| match body {
            Expr::List(v, ..) => v.len() == 2,
            // 点とも開区間とも読める (0, 1 + 1/n)
            Expr::Tuple(v) => intervals && v.len() == 2,
            _ => false,
        }),
        None => crate::views::measure::numbered_set(name, &Expr::Num(1.0)).is_some(),
    }
}

/// 行が、$A_n=(0,1+\frac1n)$ の列を開区間として使っているか: 関係のもう片側が、点とは読めない集合か、∪・∩・∖・∈ がある
fn wants_sets(source: &str) -> bool {
    let (sides, _) = sides(source);
    let set = |t: &str| {
        let t = t.trim();
        let half = t.starts_with('(') && half_shut(t) || half_open(t);
        half || t.starts_with(['⦃', '[', '∅', 'ℝ', 'ℤ', 'ℕ', 'ℚ']) || ["@big", "@limsup(", "@liminf("].iter().any(|h| t.starts_with(h)) || (crate::expand::is_set_name(&crate::expand::set_def_name(t)))
    };
    source.contains(['∪', '∩', '∖', '△', '∈', '∉']) || sides.len() > 1 && (source.contains(|c| crate::parser::SUBSET_CHARS.contains(c)) || sides.iter().any(|t| set(t)))
}

/// 行の文（変わらなければ None）
pub(crate) fn row(source: &str, params: &Params) -> Option<String> {
    let ops = [format!("@{OP}("), "@limsup(".into(), "@liminf(".into(), "@bigcup(".into(), "@bigcap(".into()];
    if !candidate(source) && !ops.iter().any(|h| source.contains(h)) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let heads: Vec<String> = defs.views.lines().iter().filter_map(|l| l.split_once('=')).map(|(h, _)| crate::expand::set_def_name(h)).collect();
    let taken = |n: &str| params.contains_key(n) || heads.iter().any(|h| h == n);
    let intervals = wants_sets(source);
    let first = rewritten(source, &|n| is_family(n, intervals), &taken);
    // 書いた記号を極限と読んだことを、黙っていない
    if first.is_some() && (source.contains("_infty}") || source.contains("_∞}")) {
        crate::expand::add_note("A_∞ のような集合の ∞ の添字は、極限 lim A_n の略記と読みました");
    }
    // 集合の極限と比べる (2, 5) は、点でなく開区間
    let first = open_pairs(first.as_deref().unwrap_or(source)).or(first);
    let text = first.as_deref().unwrap_or(source);
    stacked(text, params).or(first).or_else(|| points(source, params, &taken))
}

/// 関係 =・≠・⊆ などで分けた辺と、その記号
fn sides(source: &str) -> (Vec<String>, Vec<char>) {
    let mut depth = 0i32;
    let (mut sides, mut signs) = (vec![String::new()], Vec::new());
    for c in source.chars() {
        depth += i32::from("([⦃".contains(c)) - i32::from(")]⦄".contains(c));
        if depth == 0 && (matches!(c, '=' | '≠') || crate::parser::SUBSET_CHARS.contains(c)) {
            sides.push(String::new());
            signs.push(c);
        } else if let Some(s) = sides.last_mut() {
            s.push(c);
        }
    }
    (sides, signs)
}

/// 集合の極限・⋃・⋂ の辺と並ぶ `(a,b)` を、開区間の集合に（変わらなければ None）
fn open_pairs(source: &str) -> Option<String> {
    let (mut sides, signs) = sides(source);
    let limit = |t: &str| -> bool {
        let t = t.trim_start();
        t.starts_with(&format!("@{OP}(")) || t.starts_with("@bigcup(") || t.starts_with("@bigcap(") || {
            let body = t.strip_prefix("@limsup(").or_else(|| t.strip_prefix("@liminf("));
            body.and_then(|r| closing(r).map(|k| starts_with_set(&r[k + 1..], &|n| is_family(n, true)))) == Some(true)
        }
    };
    if signs.is_empty() || !sides.iter().any(|t| limit(t)) {
        return None;
    }
    let mut changed = false;
    for t in &mut sides {
        let Some(inner) = t.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| closing(r).is_none()) else { continue };
        let mut depth = 0i32;
        let commas: Vec<usize> = inner
            .char_indices()
            .filter(|(_, c)| {
                depth += i32::from("([⦃".contains(*c)) - i32::from(")]⦄".contains(*c));
                depth == 0 && *c == ','
            })
            .map(|(k, _)| k)
            .collect();
        let [k] = commas.as_slice() else { continue };
        let finite = |e: &str| !e.contains('∞');
        let (a, b) = (inner[..*k].trim(), inner[k + 1..].trim());
        let cond = match (finite(a), finite(b)) {
            (true, true) => format!("{a}<x<{b}"),
            (true, false) => format!("x>{a}"),
            (false, true) => format!("x<{b}"),
            _ => continue,
        };
        *t = format!("⦃x∣{cond}⦄");
        changed = true;
    }
    changed.then(|| {
        let mut out = sides[0].clone();
        signs.iter().zip(&sides[1..]).for_each(|(c, s)| out.push_str(&format!("{c}{s}")));
        out
    })
}

/// 点とも開区間とも読める列 $A_n=(0,1+\frac1n)$ の極限で、使う側からは区間と決まらない行。もう片側があれば点の列と読んで、
/// 右辺を直に書いた極限に直す。極限だけの行は（点の列の名前では今まで誤りだった）開区間の列と読み、そう言う
fn points(source: &str, params: &Params, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let at = source.find(PLAIN)?;
    let after = &source[at + PLAIN.len()..];
    let end = closing(after).filter(|&k| after[k..].starts_with(')'))?;
    let (n, _) = after[..end].split_once(',')?;
    let rest = after[end + 1..].trim_start();
    let name: String = rest.chars().take_while(|c| word(*c)).collect();
    let key = crate::expand::set_def_name(name.strip_suffix('_')?);
    let index = &rest[name.len()..];
    let whole = index.strip_prefix(&format!("({})", n.trim()))?;
    if params.contains_key(&key) || !matches!(crate::expand::seq_def(&key)?.single_step()?.2, Expr::Tuple(v) if v.len() == 2) {
        return None;
    }
    if source[..at].trim().is_empty() && whole.trim().is_empty() {
        crate::expand::add_note("点とも開区間とも読める列なので、開区間の列と読みました（点の列の極限なら、lim の右に点の式を直に書いてください）");
        return rewritten(source, &|n| is_family(n, true), taken);
    }
    let defs = crate::expand::current_defs();
    let line = defs.views.lines().iter().find_map(|l| {
        let (h, body) = l.split_once('=')?;
        let (name, letter) = h.trim().strip_suffix(')')?.split_once("_(")?;
        (crate::expand::set_def_name(name) == key).then(|| (letter.trim().to_string(), body.trim().to_string()))
    });
    let (letter, body) = line?;
    crate::expand::add_note("点の列の極限と読みました（区間の列なら、もう片側を (0,1] や {x | 0<x<1} のように集合で書いてください）");
    Some(format!("{}{PLAIN}{}) {}{whole}", &source[..at], &after[..end], replaced(&body, &letter, n.trim())))
}

/// 計算エンジンの文の中の文字 1 つを替える（長い名前の一部は替えない）
fn replaced(text: &str, from: &str, to: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let joined = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | '{' | '}'));
    (0..c.len()).map(|k| if from.chars().eq([c[k]]) && !joined(k.checked_sub(1).and_then(|j| c.get(j))) && !joined(c.get(k + 1)) { to.to_string() } else { c[k].to_string() }).collect()
}

/// 段を重ねて作る列の極限 `@limset(n,∞) C_(n)` を、終わりの無い ⋂・⋃ に
fn stacked(text: &str, params: &Params) -> Option<String> {
    let mark = format!("@{OP}(");
    let at = text.find(&mark)?;
    let (n, after) = text[at + mark.len()..].split_once(",∞)").or_else(|| text[at + mark.len()..].split_once(",infty)"))?;
    let name: String = after.trim_start().chars().take_while(|c| word(*c)).collect();
    let key = crate::expand::set_def_name(name.strip_suffix('_')?);
    let from = crate::views::families::monotone_steps(&key)?;
    let set = |k: i64| crate::views::measure::numbered_set(&key, &Expr::Num(k as f64));
    let (a, b) = (set(from)?, set(from + 1)?);
    let inside = |x: &SetE, y: &SetE| crate::claim::includes(x, y, params) == Some(true);
    let (op, sign, way) = if inside(&b, &a) {
        ("bigcap", "⋂", "縮んで")
    } else if inside(&a, &b) {
        ("bigcup", "⋃", "広がって")
    } else {
        return None;
    };
    crate::expand::add_note(&format!("段ごとに{way}いく列なので、極限は {sign} です"));
    Some(format!("{}@{op}({n}; {from}<={n}<=∞){after}", &text[..at]))
}

/// 決まった集合の文（端の式が長ければ None）
fn shown(s: &SetE, params: &Params) -> Option<String> {
    crate::views::measure::set_text(s, params).filter(|t| t.chars().count() <= 40)
}

/// 上極限と下極限（`one(上極限か, 近づく側)`）から、極限の集合。違うか、同じかを決められなければ誤り。`two` は、右と左の両側から近づくとき
pub(crate) fn settled(one: &dyn Fn(bool, i32) -> SetE, side: i32, two: bool) -> Result<SetE, String> {
    let params = crate::expand::sliders();
    let open = |s: SetE| crate::views::measure::open_endless(&s, &params).or_else(|| crate::logic::endless::drawn(&s, &params)).unwrap_or(s);
    let refuse = |why: String| {
        NONE.with(|n| *n.borrow_mut() = Some(why.clone()));
        Err(why)
    };
    let (upper, lower) = (open(one(true, side)), open(one(false, side)));
    // 番号の類が 1 つで済む列は、2 つが同じ形になる
    if upper == lower {
        return Ok(upper);
    }
    let said = |s: &SetE| if s.has_big() { "決められません".to_string() } else { shown(s, &params).unwrap_or_else(|| "決まりました".into()) };
    if upper.has_big() || lower.has_big() {
        // どちらも決まらなければ、上極限の道が「決められません」と言う
        if upper.has_big() && lower.has_big() {
            return Ok(upper);
        }
        return refuse(format!("極限があるかは決められません（上極限 lim sup は {}、下極限 lim inf は {}）", said(&upper), said(&lower)));
    }
    match includes(&upper, &lower, &params) {
        Some(true) => Ok(lower),
        Some(false) => {
            // 右と左で違うなら、それを言う
            if two {
                let of = |side: i32| {
                    let (p, q) = (open(one(true, side)), open(one(false, side)));
                    (p == q || includes(&p, &q, &params) == Some(true)).then_some(q)
                };
                if let (Some(right), Some(left)) = (of(1), of(-1)) {
                    return refuse(match (shown(&right, &params), shown(&left, &params)) {
                        (Some(right), Some(left)) => format!("この集合に極限はありません。右からの極限は {right}、左からの極限は {left} です"),
                        _ => "この集合に極限はありません。右からの極限と左からの極限が、違う集合です".into(),
                    });
                }
            }
            let sets = match (shown(&upper, &params), shown(&lower, &params)) {
                (Some(p), Some(q)) => format!("上極限 lim sup は {p}、下極限 lim inf は {q} です"),
                _ => "上極限 lim sup と下極限 lim inf が違います".into(),
            };
            refuse(format!("この集合の列に極限はありません。いくら近づけても、入ったり出たりし続ける点があります（{sets}）"))
        }
        None => refuse(format!("極限があるかは決められません（上極限 lim sup は {}、下極限 lim inf は {}。2 つが同じ集合かが決まりません）", said(&upper), said(&lower))),
    }
}

/// $x\subseteq y$ か（有理数の条件のある集合は、格子の道で）
fn includes(x: &SetE, y: &SetE, params: &Params) -> Option<bool> {
    use crate::logic::lattice::{subset, Outcome};
    match subset(x, y, params) {
        Some(Outcome::Holds) => Some(true),
        Some(Outcome::Fails(_)) => Some(false),
        _ => crate::claim::includes(x, y, params),
    }
}

// ---------------------------------------------------------------------------
// 振動する端
// ---------------------------------------------------------------------------

/// 分ける類の数の限り
const CLASSES: i64 = 60;

/// 端が番号の周期で回る列を、周期の類 $n=pm+j$ ごとの列に（どの類でも、回る部分は定数）。回らなければ None
pub(crate) fn classes(body: &SetE, n: &str, params: &Params) -> Option<Vec<SetE>> {
    let all = std::cell::Cell::new(1i64);
    body.rewrite_exprs(&|e| {
        let (p, q) = (all.get(), waves::period(e, n, params));
        let (mut a, mut b) = (p, q);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        all.set((p / a.max(1)).saturating_mul(q));
        None
    });
    let p = all.get();
    (p > 1 && p <= CLASSES).then(|| (0..p).map(|j| body.rewrite_exprs(&|e| e.uses_var(n).then(|| waves::on_class(e, n, (p, j), params)))).collect())
}

/// 値の詰まる波の端がある列の、上極限（`upper`）・下極限。`still` は、振動しない葉の極限。
///
/// 波 $w_n=\sin(\alpha n+\beta)$（$\alpha/\pi$ が無理数）は、どの開いた範囲にも限り無く多くの番号で入り、1 つの値は多くて 2 つの番号でしか取らない。
/// それで端 $c+dw_n$ の上側の条件 $x\le c+dw_n$ は、上極限で $x<c+|d|$、下極限で $x\le c-|d|$（もとの端の開閉によらない）。
/// 振動する葉は 1 つまで（2 つあると、動きの重なりが決まらない）
pub(crate) fn swinging(body: &SetE, n: &str, upper: bool, params: &Params, still: &dyn Fn(&SetE) -> Option<SetE>) -> Option<SetE> {
    fn go(s: &SetE, upper: bool, leaf: &mut dyn FnMut(&SetE, bool) -> Option<SetE>) -> Option<SetE> {
        let mut two = |a: &SetE, p: bool, b: &SetE, q: bool| Some((Box::new(go(a, p, leaf)?), Box::new(go(b, q, leaf)?)));
        Some(match s {
            SetE::Union(a, b) => two(a, upper, b, upper).map(|(a, b)| SetE::Union(a, b))?,
            SetE::Inter(a, b) => two(a, upper, b, upper).map(|(a, b)| SetE::Inter(a, b))?,
            SetE::Diff(a, b) => two(a, upper, b, !upper).map(|(a, b)| SetE::Diff(a, b))?,
            SetE::Complement(a) => SetE::Complement(Box::new(go(a, !upper, leaf)?)),
            s => leaf(s, upper)?,
        })
    }
    let mut moving = 0;
    let out = go(body, upper, &mut |s, upper| {
        if let Some(s) = still(s) {
            return Some(s);
        }
        moving += 1;
        swinging_leaf(s, n, upper, params, still)
    });
    out.filter(|_| moving == 1)
}

fn swinging_leaf(s: &SetE, n: &str, upper: bool, params: &Params, still: &dyn Fn(&SetE) -> Option<SetE>) -> Option<SetE> {
    // 端の、番号の全部での大きいほうと小さいほう
    let range = |e: &Expr| -> Option<(Expr, Expr)> {
        let w = waves::swing(e, n, params).filter(|w| !w.scale.uses_var(n))?;
        Some((w.end(false, &w.scale, params)?.0, w.end(true, &w.scale, params)?.0))
    };
    match s {
        // 動く点は、どの x にも多くて 2 度しか当たらない
        SetE::Finite(items) => {
            let rest: Vec<Expr> = items.iter().filter(|e| range(e).is_none()).cloned().collect();
            if rest.is_empty() { Some(SetE::Empty) } else { still(&SetE::Finite(rest)) }
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let far = |up: bool| Expr::Num(if up { f64::INFINITY } else { f64::NEG_INFINITY });
            let below = |e: Expr, open: bool| SetE::Interval { lo: far(false), hi: e, lo_open: true, hi_open: open };
            let above = |e: Expr, open: bool| SetE::Interval { lo: e, hi: far(true), lo_open: open, hi_open: true };
            let ray = |under: bool, (min, max): (Expr, Expr)| match (under, upper) {
                (true, true) => below(max, true),
                (true, false) => below(min, false),
                (false, true) => above(min, true),
                (false, false) => above(max, false),
            };
            let joined = |a: SetE, b: SetE| match (a, b) {
                (SetE::Interval { lo, lo_open, .. }, SetE::Interval { hi, hi_open, .. }) => Some(SetE::Interval { lo, hi, lo_open, hi_open }),
                _ => None,
            };
            match (range(lo), range(hi)) {
                (None, Some(h)) => joined(still(&above(lo.clone(), *lo_open))?, ray(true, h)),
                (Some(l), None) => joined(ray(false, l), still(&below(hi.clone(), *hi_open))?),
                (Some(l), Some(h)) => {
                    // 両端が同じ幅でいっしょに動く区間
                    let slope = |e: &Expr| waves::swing(e, n, params).map(|w| (w.base, w.scale, w.folded));
                    let (a, b) = (slope(lo)?, slope(hi)?);
                    let same = a.2 == b.2 && crate::belongs::order(&a.1, &b.1, params) == Some(0) && waves::same_wave(lo, hi, n);
                    if same && crate::belongs::order(&b.0, &a.0, params) == Some(1) { joined(ray(false, l), ray(true, h)) } else { None }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_limits_of_sets_are_rewritten() {
        let family = |n: &str| n == "A" || n == "Dcal";
        let go = |t: &str| rewritten(t, &family, &|n| n == "Binfty").unwrap_or_else(|| "そのまま".into());
        for (text, want) in [
            ("@lim(n,∞) A_(n)", "@limset(n,∞) A_(n)"),
            ("B= @lim(n,∞) A_(n)", "B= @limset(n,∞) A_(n)"),
            ("@lim(k,∞) (A_(k)∩[0,1])", "@limset(k,∞) (A_(k)∩[0,1])"),
            ("@lim(n,∞) [0,1+((1)/(n))]", "@limset(n,∞) [0,1+((1)/(n))]"),
            ("@lim(n,∞) ⦃x∣x<n⦄", "@limset(n,∞) ⦃x∣x<n⦄"),
            ("{A_infty}", "@limset(n,∞) A_(n)"),
            ("{A_infty}=[0,1)", "そのまま"),
            ("B={A_infty}", "B=@limset(n,∞) A_(n)"),
            ("x∈ {A_infty}", "x∈ (@limset(n,∞) A_(n))"),
            ("abs( {A_infty} )", "abs( @limset(n,∞) A_(n) )"),
            // 数・点の列、集合でない名前
            ("@lim(n,∞) a_(n)", "そのまま"),
            ("@lim(n,∞) ((1)/(n))", "そのまま"),
            ("@lim(n,∞) (1/n,2)", "そのまま"),
            ("@lim(n,∞) {lambda} (A_(n))", "そのまま"),
            // 実数の文字の極限も
            ("@lim(x,0) [x,1]", "@limset(x,0) [x,1]"),
            ("@lim(t,((1)/(2)),-1) A_(t)", "@limset(t,((1)/(2)),-1) A_(t)"),
            ("@lim(t,0,1) (t,1)", "そのまま"),
            ("{a_infty}+1", "そのまま"),
        ] {
            assert_eq!(go(text), want, "{text}");
        }
    }
}
