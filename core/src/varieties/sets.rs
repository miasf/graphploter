//! $\mathbb C^n$ の集合どうしの $=$・$\subseteq$・$\subsetneq$ の行（部分への分け方は [`super::pieces`]）。
//!
//! 部分の閉包は既約（多項式の零点の集合の和に分かれない）なので、左の部分 1 つが右の和に含まれるのは、右の部分どれか 1 つの閉包に含まれ、
//! その部分に欠けた点（$(t,\frac1t)$ の端など）も右のどこかにあるとき。閉包に含まれることは、式の恒等式で確かめる。
//! 含まれないと言うのは、点 1 つを見つけて、右のどの部分にも無いことを厳密に確かめたときだけ。どちらでもなければ None

use super::field::Poly;
use super::pieces::{pieces, Piece};
use crate::complex_rows::{Page, Told};
use crate::parser::Expr;
use crate::views::set_of_sets::{matching, split};
use crate::views::singular::numbers::{self, Cx};

/// 左が右に含まれるか。含まれなければ、左にあって右に無い点。`real` なら実数の点だけを例にする
fn inside(a: &[Piece], b: &[Piece], real: bool) -> Option<Result<(), Vec<Cx>>> {
    let anywhere = |p: &[Cx]| -> Option<bool> {
        let v: Vec<Option<bool>> = b.iter().map(|y| y.has(p)).collect();
        if v.contains(&Some(true)) { Some(true) } else if v.contains(&None) { None } else { Some(false) }
    };
    for x in a {
        if let Piece::Flat { from, along } = x {
            if along.is_empty() {
                match anywhere(from)? {
                    true => continue,
                    false => return Some(Err(from.clone())),
                }
            }
        }
        let mut found = false;
        for y in b.iter().filter(|y| !matches!(y, Piece::Curve { real: true, .. } | Piece::Real { .. })) {
            let Some(eqs) = y.equations() else { continue };
            if !eqs.iter().all(|g| x.satisfies(g)) {
                continue;
            }
            let Some(gaps) = y.missing() else { continue };
            for q in gaps {
                if x.has(&q)? && !anywhere(&q)? {
                    return Some(Err(q));
                }
            }
            found = true;
            break;
        }
        // ℚ の上でだけ既約な部分は、右の部分いくつかに分かれて入ってもよい
        if let (false, Piece::Zero { f }) = (found, x) {
            let all = b.iter().filter_map(|y| match y { Piece::Zero { f } => Some(f), _ => None }).fold(Poly::constant(f.n, Cx::one()), |p, f| p.mul(f));
            found = all.degree() > 0 && x.satisfies(&all);
        }
        if found {
            continue;
        }
        let p = x.samples().into_iter().filter(|p| !real || p.iter().all(Cx::is_real)).find(|p| anywhere(p) == Some(false))?;
        return Some(Err(p));
    }
    Some(Ok(()))
}

/// 集合の文を、∪ で分けて部分に（$\ker A$・$\operatorname{span}_{\mathbb C}\{\dots\}$ も）
pub(super) fn read(page: &Page, text: &str, n: &mut Option<usize>) -> Option<Vec<Piece>> {
    let text = text.trim();
    let text = if text.starts_with('(') && matching(text) == Some(text.len() - 1) { &text[1..text.len() - 1] } else { text };
    let parts = split(text, |c| c == '∪');
    if parts.len() > 1 {
        let mut out = Vec::new();
        for p in parts {
            out.extend(read(page, p, n)?);
        }
        return Some(out);
    }
    if let Some(both) = signs(text) {
        return read(page, &both, n);
    }
    // ∩ は、集合の文として読む
    if split(text, |c| matches!(c, '∖' | '△' | '×' | '+')).len() > 1 {
        return None;
    }
    if let Some(p) = linear(page, text) {
        let p = p?;
        if n.is_some_and(|n| n != p.size()) {
            return None;
        }
        *n = Some(p.size());
        return Some(vec![p]);
    }
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(text, &crate::expand::names())).ok()?;
    pieces(&s, n, page.params, 0)
}

/// `±` のある集合を、上の符号の集合と下の符号の集合の和に（z = ±w は z = w か z = −w）
fn signs(text: &str) -> Option<String> {
    if !text.contains(['±', '∓']) || !text.starts_with('⦃') || matching(text) != Some(text.len() - '⦄'.len_utf8()) {
        return None;
    }
    let one = |upper: bool| {
        let mut out = String::new();
        for c in text.chars() {
            match c {
                '±' | '∓' => {
                    let head = out.trim_end().ends_with(['=', '(', ',', '∣', '∧', '∨', '≠']);
                    out.push_str(if (c == '±') != upper { "-" } else if head { "" } else { "+" });
                }
                c => out.push(c),
            }
        }
        out
    };
    Some(format!("{}∪{}", one(true), one(false)))
}

/// 点の式 $s(1,i)+t(0,1)$ を、成分の組の文に
fn spelled(point: &str) -> Option<String> {
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    // 括弧の外の + − で分ける（頭の − も）
    let mut from = 0;
    let mut cuts: Vec<usize> = crate::views::set_of_sets::outside(point, |c| matches!(c, '+' | '-')).into_iter().map(|x| x.0).filter(|k| !point[..*k].trim().is_empty()).collect();
    cuts.push(point.len());
    for k in cuts {
        let t = point[from..k].trim();
        from = k;
        let open = t.rfind(')').filter(|e| *e + 1 == t.len()).and_then(|_| (0..t.len()).filter(|i| t[*i..].starts_with('(')).find(|i| matching(&t[*i..]) == Some(t.len() - i - 1)))?;
        let v: Vec<String> = split(&t[open + 1..t.len() - 1], |c| c == ',').into_iter().map(|x| x.trim().to_string()).collect();
        if v.len() < 2 {
            return None;
        }
        let c = t[..open].trim().trim_end_matches('*').trim();
        let (sign, c) = match c.strip_prefix('-') { Some(c) => ("-", c.trim()), None => ("+", c.strip_prefix('+').unwrap_or(c).trim()) };
        parts.push((if c.is_empty() { sign.to_string() } else { format!("{sign}({c})*") }, v));
    }
    let n = parts.first()?.1.len();
    // 組 1 つだけなら、もう成分の形
    if parts.iter().any(|p| p.1.len() != n) || parts.len() == 1 && parts[0].0 == "+" {
        return None;
    }
    Some(format!("({})", (0..n).map(|k| parts.iter().map(|(c, v)| format!("{c}({})", v[k])).collect::<String>().trim_start_matches('+').to_string()).collect::<Vec<_>>().join(",")))
}

/// 文の中の $\{t(1,i)\mid t\in\mathbb C\}$ を $\{(t\cdot1,t\cdot i)\mid\dots\}$ に（所属の行・定義の行。前は t の呼び出しと読んで、$(1,i)$ が入らないと答えていた）
pub(crate) fn opened(line: &str) -> Option<String> {
    let mut now = line.to_string();
    let (mut from, mut any) = (0, false);
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let end = a + matching(&now[a..])?;
        from = a + '⦃'.len_utf8();
        let Some((point, cond)) = now[from..end].split_once('∣') else { continue };
        if !cond.contains('ℂ') {
            continue;
        }
        if let Some(t) = spelled(point) {
            now = format!("{}{t}∣{}{}", &now[..from], cond, &now[end..]);
            any = true;
        }
    }
    any.then_some(now)
}

/// $\ker A$・$\operatorname{span}_{\mathbb C}\{v_1,\dots\}$ の文なら
fn linear(page: &Page, text: &str) -> Option<Option<Piece>> {
    let number = |e: &Expr| super::pieces::fraction(e, &[], page.params)?.poly()?.as_constant();
    // 列の張る集合 Im A
    if let Some(m) = text.strip_prefix("Im").map(str::trim).filter(|m| m.starts_with('⟦') || crate::views::set_of_sets::name_of(m).and_then(|n| page.value(&n)).is_some_and(|v| v.contains('⟦'))) {
        let go = || {
            let e = crate::parser::parse_with(m, &crate::expand::names()).ok()?;
            let (rows, cols, items) = crate::expand::matrix_value(&e, page.params).ok()??;
            let items: Vec<Cx> = items.iter().map(number).collect::<Option<_>>()?;
            super::pieces::spanned((0..cols).map(|c| (0..rows).map(|r| items[r * cols + c].clone()).collect()).collect())
        };
        return Some(go());
    }
    if let Some(m) = text.strip_prefix("@ker") {
        let go = || {
            let e = crate::parser::parse_with(m.trim(), &crate::expand::names()).ok()?;
            let (rows, cols, items) = crate::expand::matrix_value(&e, page.params).ok()??;
            let items: Vec<Cx> = items.iter().map(number).collect::<Option<_>>()?;
            let sys: Vec<Poly<Cx>> = (0..rows).map(|r| (0..cols).fold(Poly::zero(cols), |p, c| p.add(&Poly::var(cols, c).scale(&items[r * cols + c])))).collect();
            super::pieces::flat_of(&sys, cols)
        };
        return Some(go());
    }
    // 体を書かない span は、虚数の成分があれば ℂ の上（[`crate::space`] と同じ読み）
    let bare = text.strip_prefix("@span").map(str::trim);
    let rest = if bare.is_some() { "" } else { text.strip_prefix("{scalars}")?.trim_start() };
    let real = rest.starts_with("(ℝ)");
    let inner = bare.or_else(|| rest.strip_prefix("(ℂ)").or_else(|| rest.strip_prefix("(ℝ)")).map(str::trim_start).and_then(|r| r.strip_prefix("@span")).map(str::trim));
    let Some(list) = inner.filter(|t| t.starts_with('(') && matching(t) == Some(t.len() - 1)) else { return Some(None) };
    let go = || {
        let vs: Vec<Vec<Cx>> = split(&list[1..list.len() - 1], |c| c == ',').into_iter().map(|v| {
            let e = crate::parser::parse_with(v.trim(), &crate::expand::names()).ok()?;
            let Expr::Tuple(v) = crate::expand::expand(&e, page.params).ok()? else { return None };
            v.iter().map(number).collect::<Option<Vec<_>>>()
        }).collect::<Option<_>>()?;
        let plain = bare.is_some() && vs.iter().flatten().all(Cx::is_real);
        if real || plain {
            let n = vs.first()?.len();
            return vs.iter().all(|v| v.len() == n).then(|| Piece::Real { from: vec![Cx::zero(); n], along: vs });
        }
        super::pieces::spanned(vs)
    };
    Some(go())
}

/// 関係の記号 1 つで分けた両辺
fn related(line: &str) -> Option<(&str, char, &str)> {
    let ops = |c: char| matches!(c, '=' | '≠' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈' | '⇒' | '⇔' | '∧' | '∨' | ',' | ';' | '<' | '>' | '∈' | '∉');
    let parts = split(line, ops);
    let [a, b] = parts[..] else { return None };
    let op = line[a.as_ptr() as usize - line.as_ptr() as usize + a.len()..].trim_start().chars().next()?;
    matches!(op, '=' | '≠' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈').then_some((a.trim(), op, b.trim()))
}

fn point(p: &[Cx]) -> String {
    numbers::point(p)
}

/// 集合どうしの関係の行の答え
pub(super) fn claim(page: &Page, line: &str) -> Option<(String, Told)> {
    if line.contains('@') && ["@forall", "@exists", "@sum", "@int", "@bigcup", "@bigcap"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let (left, op, right) = related(line)?;
    // 名前だけの左辺の = は、定義の行（前の行で決めた名前なら、等しいという主張）
    if op == '=' && crate::views::set_of_sets::name_of(left).is_some() && page.lines.iter().find(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == left)).is_none_or(|l| l == line) {
        return None;
    }
    // ⦃…⦄ か、その名前が 1 つも無い行（核と張る集合だけ）は、今までの道
    let set = |t: &str| t.contains('⦃') || crate::views::set_of_sets::name_of(t).and_then(|n| page.value(&n)).is_some_and(|v| v.contains(['⦃', '∪']));
    if !set(left) && !set(right) {
        return None;
    }
    let (mut a, mut b) = page.with(line, |_| {
        let mut n = None;
        Ok(read(page, left, &mut n).and_then(|a| Some((a, read(page, right, &mut n)?))).filter(|_| n.is_some_and(|n| n >= 2)))
    }).ok()??;
    // 成分が実数の行列の Im A・ker A は、実数の文字で動く集合 {t(1,2) | t∈ℝ} と比べるとき、ℝⁿ の部分空間
    let (was_a, was_b) = (a.clone(), b.clone());
    for (text, own, other) in [(left, &mut a, &was_b), (right, &mut b, &was_a)] {
        if !(text.starts_with("Im") || text.starts_with("@ker")) || !other.iter().any(|p| matches!(p, Piece::Real { .. })) {
            continue;
        }
        for p in own.iter_mut() {
            if let Piece::Flat { from, along } = p {
                if from.iter().chain(along.iter().flatten()).all(Cx::is_real) {
                    *p = Piece::Real { from: std::mem::take(from), along: std::mem::take(along) };
                }
            }
        }
    }
    // どちらも有限個の点なら、今までの道（∩ のある行は、像の共通部分を取り違えることがあるので、ここで）
    if !line.contains('∩') && a.iter().chain(&b).all(|p| matches!(p, Piece::Flat { along, .. } if along.is_empty())) {
        return None;
    }
    // 実数の文字で動く平らな集合があり、どれも平らなら、実部と虚部の並びの中で比べる
    let flat = |v: &[Piece]| v.iter().map(super::pieces::real_form).collect::<Option<Vec<_>>>();
    let forms = if a.iter().chain(&b).any(|p| matches!(p, Piece::Real { .. })) { flat(&a).zip(flat(&b)) } else { None };
    let two = |p: Vec<Cx>| -> Vec<Cx> { p.chunks(2).map(|c| Cx { re: c[0].re.clone(), im: c[1].re.clone() }).collect() };
    let test = |a: &[Piece], b: &[Piece], fa: Option<&Vec<Piece>>, fb: Option<&Vec<Piece>>| match (fa, fb) {
        (Some(x), Some(y)) => inside(x, y, true).map(|r| r.map_err(two)),
        _ => inside(a, b, false),
    };
    let (sub, sup) = (|| test(&a, &b, forms.as_ref().map(|f| &f.0), forms.as_ref().map(|f| &f.1)), || test(&b, &a, forms.as_ref().map(|f| &f.1), forms.as_ref().map(|f| &f.0)));
    let left_only = |p: &[Cx]| format!("反例: {} は左にあって右にありません", point(p));
    let right_only = |p: &[Cx]| format!("反例: {} は右にあって左にありません", point(p));
    const EVERY: &str = "ℂ の上の既約な成分ごとに、相手に含まれることを式の恒等式で確かめました";
    let (truth, why) = match op {
        '=' | '≠' => {
            let (x, y) = (sub(), sup());
            let gap = match (&x, &y) {
                (Some(Err(p)), _) => Some(left_only(p)),
                (_, Some(Err(p))) => Some(right_only(p)),
                (Some(Ok(())), Some(Ok(()))) => None,
                _ => return None,
            };
            let same = gap.is_none();
            let why = gap.unwrap_or_else(|| EVERY.into());
            if op == '=' { (same, why) } else { (!same, if same { EVERY.into() } else { why.replacen("反例", "例", 1) }) }
        }
        '⊂' | '⊆' | '⊄' | '⊈' => {
            let r = sub()?;
            let no = matches!(op, '⊄' | '⊈');
            match r {
                Ok(()) => (!no, EVERY.into()),
                Err(p) => (no, if no { left_only(&p).replacen("反例", "例", 1) } else { left_only(&p) }),
            }
        }
        '⊃' | '⊇' => match sup()? {
            Ok(()) => (true, EVERY.into()),
            Err(p) => (false, right_only(&p)),
        },
        _ => {
            let (x, y) = if op == '⊊' { (sub()?, sup()?) } else { (sup()?, sub()?) };
            match (x, y) {
                (Err(p), _) => (false, if op == '⊊' { left_only(&p) } else { right_only(&p) }),
                (Ok(()), Ok(())) => (false, "2 つの集合は等しい".into()),
                (Ok(()), Err(p)) => (true, format!("{} は、大きいほうだけにあります", point(&p))),
            }
        }
    };
    let mut told = Told::default();
    let vars = letters(left).or_else(|| letters(right)).unwrap_or_else(|| ["z", "w", "u", "v", "s", "t"].iter().map(|v| v.to_string()).collect());
    for (side, t, v) in [("左", left, &a), ("右", right, &b)] {
        if t.contains('⦃') || crate::views::set_of_sets::name_of(t).is_some() {
            if let Some(w) = parts_text(v, &vars) {
                told.note(format!("{side}の成分: {w}"));
            }
        }
    }
    told.uses(page.lines.iter().filter_map(|l| l.split_once('=').map(|(h, _)| h.split('(').next().unwrap_or(h).trim().to_string())).filter(|n| !n.is_empty() && crate::generic::Scan::new(line).is_some_and(|s| s.names().contains(n))));
    Some((super::verdict(truth, &why), told))
}

/// `⦃(z,w)∣…` の点の文字
fn letters(t: &str) -> Option<Vec<String>> {
    let inner = t.trim().trim_start_matches('(').strip_prefix('⦃')?.split_once('∣')?.0.trim().strip_prefix('(')?.strip_suffix(')')?.to_string();
    let v: Vec<String> = inner.split(',').map(|x| x.trim().to_string()).collect();
    let apart = v.iter().enumerate().all(|(k, x)| !v[..k].contains(x));
    (apart && v.iter().all(|x| crate::views::set_of_sets::name_of(x).is_some())).then_some(v)
}

/// 成分の並びの文
fn parts_text(v: &[Piece], names: &[String]) -> Option<String> {
    if v.is_empty() {
        return Some("空集合".into());
    }
    let shown: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let mut out: Vec<String> = Vec::new();
    for p in v {
        let t = match p {
            Piece::Flat { from, along } if along.is_empty() => format!("点 {}", point(from)),
            p if p.size() > shown.len() || matches!(p, Piece::Real { .. }) => return None,
            Piece::Zero { .. } | Piece::Flat { .. } => p.equations()?.iter().map(|f| format!("{} = 0", super::pieces::text(&super::pieces::leading(f), &shown[..f.n.min(shown.len())]))).collect::<Vec<_>>().join(", "),
            Piece::Curve { real: true, .. } | Piece::Real { .. } => return None,
            Piece::Curve { .. } => {
                let mut t = p.equations()?.iter().map(|f| format!("{} = 0", super::pieces::text(&super::pieces::leading(f), &shown[..2]))).collect::<Vec<_>>().join(", ");
                let gaps = p.missing()?;
                if !gaps.is_empty() {
                    t.push_str(&format!("（{} を除く）", gaps.iter().map(|q| point(q)).collect::<Vec<_>>().join("・")));
                }
                t
            }
        };
        if !out.contains(&t) {
            out.push(t);
        }
    }
    (out.len() <= 8).then(|| out.join(" ／ "))
}
