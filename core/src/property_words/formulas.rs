//! 言葉の定義の式のうち、ほかの段が読まない形を、読める形に。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\exists k\in\mathbb N\ A^k=O$（$A$ は $n$ 次の行列） | $A^n=O$（固有多項式から、べきが $O$ になるなら $n$ 乗までに $O$） |
//! | $\vec a\parallel\vec b$・$\ell\parallel m$ | 「平行」の定義（[`super::vectors`]・[`super::things`]） |
//! | $P(A\cap B)=P(A)P(B)$・$P(A)=\frac12$（$P$ を決めていなくて、$\Omega$ の行がある） | どの元も同じ確からしさ $\frac{\lvert A\rvert}{\lvert\Omega\rvert}$ |
//! | $\exists c_1,c_2\ ((c_1,c_2)\ne(0,0)\land\dots)$ | $c_1\ne0\lor c_2\ne0$ |
//! | $v\ne0\land Av=3v$ | 2 つの文（$0\land Av$ を外積と読まない） |
//! | $\forall S\subseteq V\ (\dots\exists u\in S\dots)$（$V$ は並べた集合） | 部分集合を 1 つずつ入れる（[`super::graphs`]） |

use super::*;

/// この段が見る記号があるか（字の並びだけ）
pub(super) fn about(l: &str) -> bool {
    l.contains(['∥', '∦']) || l.contains("@dim") || l.contains("{null}") || l.contains("P(") || l.contains("gcd(") || l.contains('_') && l.contains('∧') || l.contains("@exists(") && (l.contains("^(") || l.contains('⊆')) || l.contains("@forall(") && l.contains('⊆') || l.contains('≠') && l.contains('∧')
}

/// ∀・∃ で始まる文
pub(super) fn quantified(sheet: &mut Sheet, t: &str) -> Text {
    let (some, head) = if t.starts_with("@exists(") { (true, "@exists(") } else { (false, "@forall(") };
    let Some(end) = matching(&t[head.len() - 1..]).map(|k| k + head.len() - 1) else { return Ok(None) };
    let (inside, body) = (&t[head.len()..end], t[end + 1..].trim());
    // 部分集合を動く文。中に ∀・∃ が無ければ、今までの道
    if let Some((s, v)) = inside.split_once('⊆') {
        let Some(s) = name_of(s).filter(|_| sheet.whole && sheet.scope.is_empty()) else { return Ok(None) };
        return if body.contains("@forall(") || body.contains("@exists(") { graphs::subsets(sheet, &s, v.trim(), some, body) } else { Ok(None) };
    }
    if !some || !inside.contains('∈') {
        return Ok(None);
    }
    if sheet.whole && sheet.scope.is_empty() {
        if let Some(x) = matrices::conjugate(sheet, t)? {
            return Ok(Some(x));
        }
    }
    let Some((k, range)) = inside.split_once('∈') else { return Ok(None) };
    let Some(k) = name_of(k).filter(|_| tight(range) == "ℕ") else { return Ok(None) };
    let Some((l, r)) = bare(body).split_once('=').filter(|(_, r)| matches!(tight(r).as_str(), "O" | "0")) else { return Ok(None) };
    let Some(m) = l.trim().strip_suffix(')').and_then(|l| l.rsplit_once("^(")).filter(|(_, e)| name_of(e).as_deref() == Some(&k)).map(|x| x.0) else { return Ok(None) };
    if !clean(m) || sheet.page.taken("O") && tight(r) == "O" {
        return Ok(None);
    }
    let Kind::Matrix(n, c) = sheet.kind(m) else { return Ok(None) };
    if n != c {
        return Ok(None);
    }
    sheet.note(format!("{n} 次の行列では、{0}^{k} = O となる {k} があることは {0}^{n} = O と同じです", show(m)));
    Ok(Some(format!("{}^({n})=O", wrap(m))))
}

/// `@dim ⦃Ax∣x∈ℝ^(n)⦄` は像の次元、`{null} A` は退化次数
fn images(sheet: &mut Sheet, t: &str) -> Option<String> {
    if let Some(k) = t.find("{null}") {
        let rest = t[k + "{null}".len()..].trim_start();
        let end = rest.find(|c: char| matches!(c, '=' | '+' | '<' | '>' | '≠' | '≤' | '≥' | '∧' | ')')).unwrap_or(rest.len());
        let (m, after) = rest.split_at(end);
        if !t.contains('⦃') && !after.contains("@ker") && clean(m) && matches!(sheet.kind(m), Kind::Matrix(..)) && !sheet.page.taken("null") {
            sheet.note(format!("null {0} は、退化次数 dim ker {0} と読みました", show(m)));
            return Some(format!("{}@dim (@ker {}){after}", &t[..k], wrap(m)));
        }
    }
    let k = t.find("@dim")? + "@dim".len();
    let rest = t[k..].trim_start();
    let at = t.len() - rest.len();
    // @dim ⦃…⦄ と、⦃…⦄ で決めた名前
    let (set, end) = if rest.starts_with('⦃') {
        let end = matching(rest)? + '⦄'.len_utf8();
        (rest[..end].to_string(), end)
    } else {
        let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
        (sheet.row(&name_of(&rest[..end])?)?, end)
    };
    let inner = braced(set.trim())?;
    let written = |x: String| Some(format!("{}{x}{}", &t[..at], &rest[end..]));
    let [point, cond] = split(inner, |c| c == '∣')[..] else { return None };
    let (v, range) = cond.split_once('∈').filter(|(_, r)| clean(r) && !r.contains(['=', '<', '>']))?;
    let v = name_of(v)?;
    let whole = tight(range).split('×').all(|p| p == "[-∞,∞]" || p == "ℝ") || tight(range).starts_with("ℝ^(");
    let Kind::Vector(n) = Sheet::kind_in(range) else { return None };
    let s = Scan::new(point)?;
    let last = s.len_tokens().checked_sub(1)?;
    let alone = s.uses(&v).collect::<Vec<_>>() == [last];
    let m = s.chars(0, s.start(last)).trim().trim_end_matches('*').trim().to_string();
    if !whole || !alone || m.is_empty() || !matches!(sheet.kind(&m), Kind::Matrix(_, c) if c == n) {
        return None;
    }
    sheet.note(format!("{{{0}{1} ∣ {1} ∈ ℝ^{n}}} は、{0} の像です", show(&m), show(&v)));
    written(format!("(Im {})", wrap(&m)))
}

/// 決めていない確率 `P(…)`（中身は、行で決めた有限集合とその演算）
fn chances(sheet: &mut Sheet, t: &str) -> Option<String> {
    if !t.contains("P(") || t.contains(['∣', '∼']) || sheet.page.taken("P") && sheet.page.function("P").is_some() || sheet.page.lines.iter().any(|l| l.contains('∼')) {
        return None;
    }
    let finite = |n: &str| sheet.row(n).is_some_and(|r| r == "∅" || r.starts_with('⦃') && !r.contains('∣'));
    // P(A)=1/2 のような行で確率を与えてあれば、数えない
    if !finite("Omega") || sheet.page.lines.iter().any(|l| l.trim_start().starts_with("P(")) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for (k, _) in t.match_indices("P(") {
        if k < from || t[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '{')) {
            continue;
        }
        let end = matching(&t[k + 1..])? + k + 1;
        let set = &t[k + 2..end];
        let names = Scan::new(set)?.names();
        let plain = set.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || "_(){}∩∪∖ᶜ".contains(c));
        if !plain || names.is_empty() || !names.iter().all(|n| finite(n)) {
            return None;
        }
        out += &t[from..k];
        out += &format!("(({{count}}({set}))/({{count}}({{Omega}})))");
        from = end + 1;
    }
    (from > 0).then(|| out + &t[from..])
}

pub(super) fn read(sheet: &mut Sheet, t: &str) -> Text {
    if let Some(x) = chances(sheet, t) {
        sheet.note("P を決めていないので、Ω のどの元も同じ確からしさとしました");
        return Ok(Some(x));
    }
    for (by, no) in [('∥', false), ('∦', true)] {
        let k = outside(t, |c| c == by);
        let [(k, _)] = k[..] else { continue };
        let (a, b) = (t[..k].trim(), t[k + by.len_utf8()..].trim());
        if !clean(a) || !clean(b) || t.contains(['⇒', '∧', '∨', '⇔']) {
            continue;
        }
        // 点の名前からできたベクトル \vec{AB}・決めていない名前は、今までの道（textbook/figures.rs）で
        if ![a, b].iter().all(|t| matches!(sheet.kind(t), Kind::Vector(_) | Kind::Set)) {
            return Ok(None);
        }
        let pair = format!("{a},{b}");
        let said = Said { subject: &pair, rest: "平行".into(), word: "平行".into(), no: false };
        return Ok(vectors::read(sheet, &said)?.map(|x| denied(x, no)));
    }
    if let Some(x) = images(sheet, t) {
        return Ok(Some(x));
    }
    // 決めた行列どうしの A ∼ B は相似（∼ を関係・分布として決めた一覧では、そちら）
    if let ([(k, _)], true) = (outside(t, |c| c == '∼').as_slice(), !sheet.page.lines.iter().any(|l| l.contains('∼'))) {
        let (a, b) = (t[..*k].trim(), t[k + '∼'.len_utf8()..].trim());
        if clean(a) && clean(b) && [a, b].iter().all(|m| matches!(sheet.kind(m), Kind::Matrix(r, c) if r == c && r > 1)) {
            let items = format!("{a},{b}");
            return matrices::read(sheet, &Said { subject: &items, rest: "相似".into(), word: "相似".into(), no: false });
        }
    }
    // 「A と B は互いに素」は、画面から gcd(A,B)=1 で届く。集合なら、共通部分が空
    if let Some((a, b, sign)) = coprime(t) {
        if sheet.kind(&a) == Kind::Set && sheet.kind(&b) == Kind::Set {
            sheet.by(format!("{}∩{} = ∅", show(&a), show(&b)));
            return Ok(Some(format!("{}∩{}{sign}∅", wrap(&a), wrap(&b))));
        }
    }
    // D_12=0∧D_21=0 の左は、行列の成分（番号の付いた名前を決める行ではない）
    if let Some(x) = entry_claims(sheet, t) {
        return Ok(Some(x));
    }
    // (c_1,c_2)≠(0,0) と、ほかの条件
    let parts = split(t, |c| c == '∧');
    if parts.len() > 1 && t.contains('≠') && outside(t, |c| matches!(c, '⇒' | '⇔' | '∨')).is_empty() {
        let mut changed = false;
        let mut out = Vec::new();
        for (k, p) in parts.iter().enumerate() {
            let from = parts[..k].iter().map(|p| p.len()).sum::<usize>();
            // 量化は、行の終わりまで掛かる
            if p.starts_with("@forall(") || p.starts_with("@exists(") {
                let at = t[from..].find(p).map(|i| i + from).unwrap_or(from);
                out.push(format!("({})", self::walked(sheet, &t[at..])?));
                break;
            }
            let Some((l, r)) = p.split_once('≠') else {
                out.push(format!("({p})"));
                continue;
            };
            let (l, r) = (l.trim(), r.trim());
            let tuple = |x: &str| (x.starts_with('(') && matching(x) == Some(x.len() - 1)).then(|| split(&x[1..x.len() - 1], |c| c == ',').iter().map(|x| x.to_string()).collect::<Vec<_>>()).filter(|v| v.len() > 1);
            if let (Some(a), Some(b)) = (tuple(l), tuple(r)) {
                let moving = a.len() == b.len() && b.iter().all(|x| x == "0") && a.iter().all(|x| name_of(x).is_some_and(|n| sheet.bound(&n).is_some()));
                if moving {
                    changed = true;
                    out.push(format!("({})", a.iter().map(|x| format!("{x}≠0")).collect::<Vec<_>>().join("∨")));
                    continue;
                }
            }
            // ベクトル・行列の v≠0 の後の ∧ は、文をつなぐ
            changed |= matches!(r, "0" | "O") && sheet.scope.is_empty() && matches!(sheet.kind(l), Kind::Vector(_) | Kind::Matrix(..));
            out.push(format!("({p})"));
        }
        if changed {
            return Ok(Some(out.join("∧")));
        }
    }
    Ok(None)
}

/// `gcd(A,B)=1`・`≠1` の中身
fn coprime(t: &str) -> Option<(String, String, &'static str)> {
    let rest = t.trim().strip_prefix("gcd(")?;
    let (inner, sign) = rest.strip_suffix(")=1").map(|i| (i, "=")).or_else(|| rest.strip_suffix(")≠1").map(|i| (i, "≠")))?;
    let [a, b] = split(inner, |c| c == ',')[..] else { return None };
    Some((a.to_string(), b.to_string(), sign))
}

/// 行列の成分の等式だけを「かつ」でつないだ文
fn entry_claims(sheet: &Sheet, t: &str) -> Option<String> {
    let parts = split(t, |c| c == '∧');
    if parts.len() < 2 || !t.contains('_') || !sheet.whole || !outside(t, |c| matches!(c, '⇒' | '⇔' | '∨')).is_empty() {
        return None;
    }
    let entry = |p: &&str| {
        let (l, _) = p.split_once('=')?;
        let (m, k) = l.trim().split_once('_')?;
        (k.chars().all(|c| c.is_ascii_digit()) && k.len() == 2 && matches!(sheet.kind(m), Kind::Matrix(..))).then_some(())
    };
    parts.iter().any(|p| entry(p).is_some()).then(|| parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧"))
}

fn walked(sheet: &mut Sheet, t: &str) -> Result<String, String> {
    let whole = std::mem::replace(&mut sheet.whole, false);
    let out = sheet.walk(t);
    sheet.whole = whole;
    Ok(out?.unwrap_or_else(|| t.to_string()))
}
