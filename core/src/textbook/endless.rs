//! 終わりの無い列挙 $\{1,2,3,\dots\}$・$\{\dots,-1,0,1,\dots\}$・$\{5,4,3,\dots\}$・$\{0,\pm1,\pm2,\dots\}$（文書 34 の NS7 の A）を、
//! 条件で書いた等差の集合に直す。`latex.ts` の `braceList` が `⦃1,2,3,…⦄` の形で渡す。
//!
//! 当て推量はしない: 書いた数が 3 つ以上並び、差がちょうど（分数・根号・スライダーの式のまま）同じときだけ読む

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
    if !line.contains('⦃') || !line.contains('…') {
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
        return Err(format!("{shown} は等差（同じ数ずつ進む並び）ではないので、続きを決められません。{RULE}"));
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
