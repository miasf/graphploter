//! 終わりの無い列挙 $\{1,2,3,\dots\}$・$\{\dots,-1,0,1,\dots\}$・$\{5,4,3,\dots\}$・$\{0,\pm1,\pm2,\dots\}$（文書 34 の NS7 の A）を、
//! 条件で書いた等差の集合に直す。`latex.ts` の `braceList` が `⦃1,2,3,…⦄` の形で渡す。
//!
//! 当て推量はしない: 書いた数が 3 つ以上並び、差がちょうど（分数・根号・スライダーの式のまま）同じときと、4 つ以上並び、
//! 等比・べき・階乗・2 次式などの規則が 1 つに決まるとき（[`crate::ellipsis::rule_of`]）だけ読む。決まらなければ、何が足りないかを言う。
//! 波括弧の無い並びの行 `1,3,6,10,…` と、数列の行 `a_(n)=[1,3,6,10,…]` も同じ

use super::{Read, Sheet};
use crate::exact::num::{as_int, Int, Rat};
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, quoted, split};

/// 規則を書いてもらうときの例
const RULE: &str = "規則を条件で書いてください（例 {2ⁿ ∣ n ∈ ℕ₀}）";

fn dots(item: &str) -> bool {
    matches!(item, "…" | "⋯" | "⋱")
}

/// 行の中の、終わりの無い列挙を全部
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('…') || !line.contains('⦃') {
        return Ok(None);
    }
    const OPEN: usize = '⦃'.len_utf8();
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(k) = rest.find('⦃') {
        let Some(end) = matching(&rest[k..]).map(|e| k + e) else { break };
        let items = split(&rest[k + OPEN..end], |c| c == ',');
        if items.len() > 1 && (dots(items[0]) || dots(items[items.len() - 1])) {
            out.push_str(&rest[..k]);
            out.push_str(&progression(&items, line, sheet, notes)?);
            rest = &rest[end + '⦄'.len_utf8()..];
            hit = true;
        } else {
            // 中の集合も見る
            out.push_str(&rest[..k + OPEN]);
            rest = &rest[k + OPEN..];
        }
    }
    out.push_str(rest);
    Ok(hit.then_some(out))
}

/// 書いた項（`±` が付いていたか）
struct Term {
    text: String,
    expr: Expr,
    both: bool,
}

/// 並びの両端の … の有無（左・右）
type Ends = (bool, bool);

fn progression(items: &[&str], line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    let ends = (dots(items[0]), dots(items[items.len() - 1]));
    let written = &items[usize::from(ends.0)..items.len() - usize::from(ends.1)];
    let shown = format!("{{{}}}", items.iter().map(|t| quoted(t)).collect::<Vec<_>>().join(", "));
    if written.iter().any(|i| dots(i)) {
        return Err(format!("{shown} の … は、始めか終わりにだけ書いてください"));
    }
    if written.iter().any(|i| i.is_empty()) {
        return Err(format!("{shown} の要素が空です"));
    }
    if written.len() < 3 {
        return Err(format!("{shown} は、並び方が分かるように 3 つ以上並べてください（例 {{1, 2, 3, …}}）。または、{RULE}"));
    }
    let terms = written
        .iter()
        .map(|t| {
            let (both, text) = t.strip_prefix('±').map_or((false, *t), |r| (true, r.trim()));
            let e = crate::parser::parse_with(text, &[]).map_err(|_| format!("{shown} の並べた数「{}」を読めません。{RULE}", quoted(t)))?;
            Ok(Term { text: text.into(), expr: crate::judge::with_digits(text, &e).unwrap_or(e), both })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let gap = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(b.clone()), Box::new(a.clone()));
    let zero = |e: &Expr| crate::belongs::is_exact_zero(e, sheet.params);
    let step = gap(&terms[0].expr, &terms[1].expr);
    if zero(&step) {
        return Err(format!("{shown} は同じ数が並んでいるので、続きを決められません。{RULE}"));
    }
    if !terms.windows(2).all(|w| zero(&gap(&step, &gap(&w[0].expr, &w[1].expr)))) {
        return other(&terms, ends, &shown, &super::letter(sheet, line), sheet, notes);
    }
    let k = super::letter(sheet, line);
    let sign = terms.iter().any(|t| t.both);
    // 文字の入らない数だけの並びは、いちばん簡単な形に
    let number = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.is_empty().then(|| crate::belongs::exact_rational(e, sheet.params)).flatten()
    };
    // 番号の始まりになる端: 左へ続く並びでは、終わりの数
    let end = if ends == (true, false) { &terms[terms.len() - 1] } else { &terms[0] };
    if let (Some(a), Some(d)) = (number(&end.expr), number(&step)) {
        if sign {
            return signed(&terms, &a, &d, ends, &shown, &k, notes);
        }
        notes.push(described(&a, &d, ends));
        return Ok(rule(&a, &d, ends, &k));
    }
    if sign {
        return Err(format!("{shown} の ± は、数の並びにだけ書けます。{RULE}"));
    }
    let range = match ends {
        (true, true) => String::new(),
        (false, _) => format!("∧({k}>=0)"),
        _ => format!("∧({k}<={})", terms.len() - 1),
    };
    notes.push("同じ数ずつ進む並び（等差）と読みました".into());
    Ok(format!("⦃({first})+{k}*(({second})-({first}))∣({k}∈ℤ){range}⦄", first = terms[0].text, second = terms[1].text))
}

/// 等差でない並び: 数が 4 つ以上あって、等比・べき・階乗・2 次式などの規則が 1 つに決まれば、番号の式の集合に
fn other(terms: &[Term], ends: Ends, shown: &str, k: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    let values: Option<Vec<f64>> = terms.iter().map(|t| crate::belongs::exact_rational(&t.expr, sheet.params).filter(|_| !t.both).map(|q| q.to_f64().value())).collect();
    let Some(mut values) = values.filter(|_| ends.0 != ends.1) else {
        return Err(format!("{shown} は等差（同じ数ずつ進む並び）ではないので、続きを決められません。{RULE}"));
    };
    // 左へ続く並びは、右の端から数える
    if ends.0 {
        values.reverse();
    }
    let (from, text, shown) = crate::ellipsis::rule_of(&values, k, None).map_err(|e| if e.ends_with("書くか") { format!("{e}、{RULE}") } else { format!("{e}{RULE}") })?;
    notes.push(format!("書いた {} 項に合う規則 {}（{k} = {from}, {}, …）で続く並びと読みました", values.len(), shown, from + 1));
    Ok(if from == 1 { format!("⦃{text}∣{k}∈ℕ⦄") } else { format!("⦃{text}∣({k}∈ℤ)∧({k}>={from})⦄") })
}

/// 終わりの無い並びだけの行 `1,3,6,10,…` と、数列の行 `a_(n)=[1,3,6,10,…]`
pub(super) fn sequence(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Read {
    numbered(line, notes)
}

fn numbered(line: &str, notes: &mut Vec<String>) -> Read {
    if !line.contains('…') || line.contains('⦃') {
        return Ok(None);
    }
    let numbers = |t: &str| -> Option<Vec<f64>> {
        let items = split(t, |c| c == ',');
        let (last, own) = items.split_last()?;
        (dots(last) && own.len() > 1).then_some(())?;
        own.iter().map(|t| {
            let e = crate::parser::parse_with(t, &[]).ok()?;
            crate::belongs::exact_rational(&e, &Default::default()).map(|q| q.to_f64().value())
        }).collect()
    };
    let finish = |e: String| if e.ends_with("書くか") { format!("{e}、一般項を a_n = … の行で決めてください") } else { format!("{e}一般項を a_n = … の行で決めてください") };
    let t = line.trim();
    if let Some((head, right)) = t.split_once('=') {
        let head = head.trim();
        let Some(n) = head.strip_suffix(')').and_then(|h| h.rsplit_once("_(")).map(|h| h.1).filter(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_lowercase())) else { return Ok(None) };
        let Some(v) = right.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')).and_then(numbers) else { return Ok(None) };
        // 初めの項を n = 1 とする
        let (_, text, shown) = crate::ellipsis::rule_of(&v, n, Some(1)).map_err(finish)?;
        notes.push(format!("初めの項を {n} = 1 として、書いた {} 項に合う規則 {} と読みました", v.len(), shown));
        return Ok(Some(format!("{head}={text}")));
    }
    if t.starts_with(['(', '[', '⦃', '@']) {
        return Ok(None);
    }
    // 終わりのある並び 2,4,8,…,64 はリスト
    let ended = split(t, |c| c == ',');
    if let [before @ .., d, last] = ended.as_slice() {
        if dots(d) && before.len() >= 2 && numbers(&format!("{},{last},…", before.join(","))).is_some() {
            return Ok(Some(format!("[{t}]")));
        }
    }
    let Some(v) = numbers(t) else { return Ok(None) };
    // 等差（1,2,3,…）は 3 項で決まる
    let even = v.len() >= 3 && v.windows(3).all(|w| (w[2] - 2.0 * w[1] + w[0]).abs() < 1e-12 * (1.0 + w[2].abs()));
    if !even {
        crate::ellipsis::rule_of(&v, "k", None).map_err(finish)?;
    }
    if v.len() < 3 {
        return Err(finish(format!("{} 項だけでは、続きの規則が決まりません。", v.len())));
    }
    Ok(Some(format!("[{t}]")))
}

thread_local! {
    /// 先に規則の式へ直した行 `a_(n)=…` の、直した後の文と注
    static TOLD: std::cell::RefCell<Vec<(String, Vec<String>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 新しい一覧を読み始める（前の一覧の、同じ文の行の注を消す）
pub(crate) fn forget() {
    TOLD.with(|t| t.borrow_mut().clear());
}

/// 数列の行 `a_(n)=[1,2,4,8,…]` を、ほかの段が「…」を読む前に規則の式に。3 項などで決まらなければ、断りの文
pub(crate) fn sequences_first(src: &str, rows: &mut [String]) -> Result<Option<String>, String> {
    let read = |l: &str| -> Result<Option<String>, String> {
        if !l.contains('…') || !l.contains("_(") {
            return Ok(None);
        }
        let mut notes = Vec::new();
        let out = numbered(l, &mut notes)?;
        if let Some(t) = &out {
            TOLD.with(|x| x.borrow_mut().push((t.trim().to_string(), notes)));
        }
        Ok(out)
    };
    let mut changed = false;
    for r in rows.iter_mut() {
        if let Some(t) = read(r)? {
            *r = t;
            changed = true;
        }
    }
    let mut lines = Vec::new();
    for l in src.lines() {
        match read(l) {
            Ok(t) => {
                changed |= t.is_some();
                lines.push(t.unwrap_or_else(|| l.to_string()));
            }
            Err(e) => {
                // 決まらない数列の行は、それを使わない行の答えを変えない（使う行だけ、同じ断りの文）
                let name = l.split_once("_(").map_or("", |x| x.0).trim();
                if rows.iter().any(|r| uses(r, name)) {
                    return Err(e);
                }
                changed = true;
            }
        }
    }
    Ok(changed.then(|| lines.join("\n")))
}

/// 行 `row` に、番号の付いた名前 `name` があるか（`a_5`・`a_(n)`・スライダーの名前 `a5`）
fn uses(row: &str, name: &str) -> bool {
    crate::generic::Scan::new(row).is_none_or(|s| s.names().iter().any(|n| n.strip_prefix(name).is_some_and(|r| r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit()))))
}

/// [`sequences_first`] で直した行の注
pub(super) fn told(row: &str) -> Vec<String> {
    TOLD.with(|t| t.borrow().iter().find(|x| x.0 == row.trim()).map(|x| x.1.clone()).unwrap_or_default())
}

/// 端の数 `a`・差 `d` の等差の集合の文
pub(super) fn rule(a: &Rat, d: &Rat, (before, after): Ends, k: &str) -> String {
    // 差は正にそろえる
    let (up, d) = if *d < Rat::ZERO { (!after, -d.clone()) } else { (after, d.clone()) };
    // 番号の始まり: a = d·m + r（0 ≤ r < d）
    let m: Int = (a.clone() / d.clone()).floor();
    let r = a.clone() - d.clone() * Rat::from(m.clone());
    let one = |q: &Rat| as_int(q).map_or_else(|| format!("(({})/({}))", q.numerator(), q.denominator()), |i| i.to_string());
    let head = match (r == Rat::ZERO, d == Rat::ONE) {
        (true, true) => k.to_string(),
        (true, false) => format!("{}{k}", one(&d)),
        (false, true) => format!("{k}+{}", one(&r)),
        (false, false) => format!("{}{k}+{}", one(&d), one(&r)),
    };
    let range = if before && after { String::new() } else { format!("∧({k}{}{m})", if up { ">=" } else { "<=" }) };
    format!("⦃{head}∣({k}∈ℤ){range}⦄")
}

/// 読んだ規則の注
fn described(a: &Rat, d: &Rat, (before, after): Ends) -> String {
    let n = |q: &Rat| q.to_string().replace('-', "−");
    let size = if *d < Rat::ZERO { -d.clone() } else { d.clone() };
    let way = format!("{} ずつ{}", n(&size), if *d < Rat::ZERO { "減る" } else { "増える" });
    match (before, after) {
        (true, true) => format!("{} を通り、両側に {} 間隔で限りなく続く並び（等差）と読みました", n(a), n(&size)),
        (false, _) => format!("{} から {way}並び（等差）と読みました", n(a)),
        _ => format!("{way}並び（等差。左へ限りなく続く）と読みました"),
    }
}

/// $\{0,\pm1,\pm2,\dots\}$・$\{\pm1,\pm3,\pm5,\dots\}$
fn signed(terms: &[Term], a: &Rat, d: &Rat, ends: Ends, shown: &str, k: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let zero = *a == Rat::ZERO;
    if ends != (false, true) || terms.iter().skip(usize::from(zero)).any(|t| !t.both) {
        return Err(format!("{shown} の ± は、{{0, ±1, ±2, …}} のように、0 以外のすべての数に付けてください"));
    }
    notes.push("± の両方を入れた並び（等差）と読みました".into());
    // 折り返した所も同じ間隔（−a と a の間が d の 0 倍か 1 倍）なら、両側に続く 1 つの並び
    let twice = a.clone() + a.clone();
    if zero || twice == *d || twice == -d.clone() {
        return Ok(rule(a, d, (true, true), k));
    }
    Ok(format!("({}∪{})", rule(a, d, ends, k), rule(&-a.clone(), &-d.clone(), ends, k)))
}
