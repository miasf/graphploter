//! 不定積分の書き方を、1 つの形「中身 $f$ と、積む文字 $x$」（[`Side::Functions`]）か、1 次形式（[`Side::Form`]）にそろえる。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\int f\,dx$・$\int f$（文字が 1 つ）・$\int\omega$（$\omega=f\,dx$） | $\{F\mid F'=f\}$ |
//! | $\{F\mid F'=f\}$・$\{F\mid F'(x)=f\}$・$\{F\mid dF=f\,dx\}$ | 同じ |
//! | $\int f\,dx+C$・$\int f\,dx+x^2$・$2\int f\,dx-\int g\,dx$ | 和・数の倍も、関数の集合どうしの計算で同じ形になる |
//! | $\int_a^xf(t)\,dt+C$（$C$ は決めていない文字） | $\{F\mid F'=f\}$（微積分学の基本定理） |
//! | $\int P\,dx+Q\,dy$・$\int(P\,dx)+Q\,dy$・$\int\omega$ | 中身は 1 次形式 $P\,dx+Q\,dy$ の全部。$dx$ は中身の終わりの印でない |
//! | $\left(\int P\,dx\right)+Q\,dy$ | 関数（0 次）と 1 次形式は足せないので、断る |

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

/// 行を読むときに分かっていること
pub(super) struct Ctx<'a> {
    pub lines: Vec<&'a str>,
    pub params: &'a Params,
}

impl Ctx<'_> {
    /// ほかの行が決めた名前か（F(0)=1 は、F を決める行ではない）
    pub(super) fn defined(&self, name: &str) -> bool {
        self.lines.iter().any(|l| {
            let bare = Scan::new(l).is_some_and(|s| matches!((s.tok(0), s.tok(1)), (Some(Tok::Var(v)), Some(Tok::Rel(crate::parser::Rel::Eq))) if v == name));
            bare || crate::parser::definition_head(l).is_some_and(|h| h.0 == name && !h.1.iter().any(|a| self.params.contains_key(a)))
        })
    }

    /// 1 変数の関数として決めた名前か
    pub(super) fn function(&self, name: &str) -> bool {
        self.lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == name && h.1.len() == 1))
    }

    /// 決めていない文字か
    pub(super) fn open(&self, name: &str) -> bool {
        !self.params.contains_key(name) && !self.defined(name)
    }

    /// 積分定数に使う、決めていない文字 $C$・$C_1$・$K$・$c$ か
    pub(super) fn constant(&self, name: &str) -> bool {
        let digits = name.strip_prefix('C').is_some_and(|r| r.trim_start_matches('_').chars().all(|c| c.is_ascii_digit()));
        (digits || matches!(name, "K" | "c")) && self.open(name)
    }
}

/// 不定積分 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Side {
    /// $\{F\mid F'=f\}$
    Functions {
        var: String,
        body: String,
        /// 足してある、文字の無い数（$C$ のスライダーなど。集合は変わらず、太く描く 1 つだけが変わる）
        shift: Option<String>,
        /// 書いた形と違うなら、読み方の注
        said: Vec<String>,
    },
    /// 1 次形式の不定積分
    Form { text: String, said: Vec<String> },
    /// 意味の無い書き方（わけ）
    Refused(String),
}

const DEGREES: &str = "関数（0 次）と 1 次形式は足せません。1 つの不定積分なら、∫ P dx + Q dy か ∫ (P dx + Q dy) と書いてください（∫ (P dx) + Q dy も同じに読みます）";

/// 全体を包む括弧を外した文
fn bare(text: &str) -> &str {
    let t = text.trim();
    let Some(s) = Scan::new(t) else {
        // F:ℝ→ℝ のような、式でない文
        let chars: Vec<char> = t.chars().collect();
        return if chars.first() == Some(&'(') && crate::views::matching(&chars, 0) == Some(chars.len() - 1) { bare(&t[1..t.len() - 1]) } else { t };
    };
    if s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) {
        // 組 (a, b) は括弧のまま
        if s.arguments(0, s.len_tokens() - 1).len() == 1 {
            return bare(&t[1..t.len() - 1]);
        }
    }
    t
}

/// 和の項（負か・文）
pub(super) fn terms(text: &str) -> Option<Vec<(bool, String)>> {
    let s = Scan::new(text)?;
    let n = s.len_tokens();
    let mut depth = 0i32;
    let mut out = Vec::new();
    let (mut from, mut negative) = (0, false);
    let mut push = |a: usize, b: usize, neg: bool| {
        if a < b {
            out.push((neg, s.chars(s.start(a), if b < n { s.start(b) } else { s.len() }).trim().to_string()));
        }
    };
    for k in 0..n {
        let t = s.tok(k)?;
        let step = |t: &Tok| match t {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sub | Tok::Sym('⦃') => 1,
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => -1,
            _ => 0,
        };
        let sign = matches!(t, Tok::Plus | Tok::Minus);
        let after = k == 0 || !matches!(s.tok(k - 1), Some(Tok::Star | Tok::Slash | Tok::Caret | Tok::Plus | Tok::Minus | Tok::Cross | Tok::Mod));
        if depth == 0 && sign && after {
            push(from, k, negative);
            from = k + 1;
            negative = *t == Tok::Minus;
        }
        depth += step(t);
    }
    push(from, n, negative);
    (depth == 0 && !out.is_empty()).then_some(out)
}

/// `[係数] @int(引数)(中身)` だけの項の（係数, 引数, 中身）
fn integral(term: &str) -> Option<(String, Vec<String>, String)> {
    let s = Scan::new(term)?;
    let mut depth = 0i32;
    let k = (0..s.len_tokens()).find(|k| {
        let hit = depth == 0 && matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int");
        depth += i32::from(matches!(s.tok(*k), Some(Tok::LParen | Tok::Sub | Tok::LBracket))) - i32::from(matches!(s.tok(*k), Some(Tok::RParen | Tok::RBracket)));
        hit
    })?;
    let close = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
    let open = close + 1;
    let end = s.close(open).filter(|_| s.tok(open) == Some(&Tok::LParen))?;
    if end + 1 != s.len_tokens() {
        return None;
    }
    let mut factor = s.until(k).trim().trim_end_matches('*').trim().to_string();
    if factor.ends_with('/') || factor.ends_with('^') || factor.contains(['@', '⦃', '[']) {
        return None;
    }
    if factor.is_empty() {
        factor = "1".into();
    }
    Some((factor, s.arguments(k + 1, close), s.chars(s.end(open), s.start(end)).trim().to_string()))
}

/// 文に、範囲の無い積分 `@int(x)(…)` があるか
pub(super) fn has_indefinite(text: &str) -> bool {
    text.match_indices("@int(").any(|(i, w)| {
        let rest = &text[i + w.len()..];
        let end = rest.find([')', ',']).unwrap_or(rest.len());
        rest[end..].starts_with(')')
    })
}

pub(super) fn letters(text: &str) -> Vec<String> {
    let bound = |t: &str| Scan::new(t).map(|s| s.bound(&|_| false)).unwrap_or_default();
    let own = bound(text);
    Scan::new(text).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| !own.contains(n)).collect()
}

/// 文字 `from` を `to` に替えた文
pub(super) fn renamed(text: &str, from: &str, to: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let mut out = String::new();
    let mut at = 0;
    for k in s.uses(from).collect::<Vec<_>>() {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!("({})", crate::views::written(to)));
        at = s.end(k);
    }
    out.push_str(&s.chars(at, s.len()));
    out
}

fn sum(parts: &[String]) -> String {
    match parts {
        [one] => one.clone(),
        v => v.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("+"),
    }
}

/// 不定積分の式を読む（不定積分でなければ None）
pub(super) fn side(text: &str, ctx: &Ctx) -> Option<Side> {
    let text = bare(text);
    if let Some(s) = set_builder(text, ctx) {
        return Some(s);
    }
    // {x²/2+C ∣ C∈ℝ}: 文字が 1 つだけなら
    if let Some((_, g)) = shifts(text) {
        let moving: Vec<String> = letters(&g).into_iter().filter(|n| ctx.open(n)).collect();
        let [v] = moving.as_slice() else { return None };
        return Some(Side::Functions { var: v.clone(), body: format!("@diff({})({g})", crate::views::written(v)), shift: None, said: Vec::new() });
    }
    if !text.contains("@int(") {
        return None;
    }
    let list = terms(text)?;
    if let Some(form) = one_form(&list, ctx) {
        return Some(form);
    }
    let (mut parts, mut said, mut var) = (Vec::new(), Vec::new(), None::<String>);
    let (mut shift, mut rest, mut moving) = (Vec::new(), Vec::new(), Vec::new());
    let mut whole = false;
    let mut agree = |v: String| match &var {
        None => {
            var = Some(v);
            true
        }
        Some(w) => *w == v,
    };
    let signed = |neg: bool, factor: &str, body: &str| {
        let t = if factor == "1" { body.to_string() } else { format!("({factor})*({body})") };
        if neg { format!("-({t})") } else { t }
    };
    for (neg, term) in &list {
        let inner = bare(term);
        if let Some((factor, args, body)) = integral(inner) {
            match args.as_slice() {
                [v] => {
                    let v = crate::views::unwritten(v);
                    let (v, body, notes) = if v == "auto" { filled(&body, ctx)? } else { (v, body, Vec::new()) };
                    if letters(&factor).contains(&v) || !agree(v) {
                        return None;
                    }
                    whole = true;
                    said.extend(notes);
                    parts.push(signed(*neg, &factor, &body));
                    continue;
                }
                // ∫_a^x f(t) dt
                [t, lo, hi] => {
                    let (t, x) = (crate::views::unwritten(t), crate::views::unwritten(bare(hi)));
                    let one = Scan::new(hi).is_some_and(|s| s.names() == [x.clone()]) && bare(hi) == crate::views::written(&x);
                    if one && ctx.open(&x) && !letters(lo).contains(&x) && !letters(&body).contains(&x) && !letters(&factor).contains(&x) {
                        moving.push((x.clone(), signed(*neg, &factor, &renamed(&body, &t, &x)), (*neg, term.clone())));
                        continue;
                    }
                }
                _ => {}
            }
        }
        // (∫ f dx + 1) のような括弧の中の和
        if inner != term.as_str() && has_indefinite(inner) {
            match side(inner, ctx)? {
                Side::Functions { var: v, body, shift: s, said: n } => {
                    if !agree(v) {
                        return None;
                    }
                    whole = true;
                    parts.push(signed(*neg, "1", &body));
                    shift.extend(s.map(|s| signed(*neg, "1", &s)));
                    said.extend(n);
                    continue;
                }
                other => return Some(other),
            }
        }
        rest.push((*neg, term.clone()));
    }
    // 決めていない文字の C は、どの定数でもよい
    let mut free = false;
    rest.retain(|(_, t)| {
        let hit = Scan::new(bare(t)).is_some_and(|s| s.len_tokens() == 1 && s.names().iter().any(|n| ctx.constant(n)));
        free |= hit;
        !hit
    });
    if whole {
        rest.extend(moving.into_iter().map(|m| m.2));
    } else if free && !moving.is_empty() {
        for (x, body, _) in moving {
            if !agree(x) {
                return None;
            }
            parts.push(body);
        }
        said.push("C がどの定数でもよいので、下の端をどこにしても、同じ関数の集合です".into());
    } else {
        return None;
    }
    let var = var?;
    if ctx.params.contains_key(&var) {
        return None;
    }
    for (neg, t) in rest {
        if has_indefinite(&t) || t.contains("@int(") && letters(&t).is_empty() {
            return None;
        }
        let names = letters(&t);
        if names.contains(&var) || names.iter().any(|n| !ctx.params.contains_key(n)) {
            // 動く文字のある項 h(x) を足すと、中身に h′(x) が足される
            if names.iter().any(|n| *n != var && ctx.open(n) && crate::equation::coord_index(n).is_none()) {
                return None;
            }
            parts.push(signed(neg, "1", &format!("@diff({})({t})", crate::views::written(&var))));
        } else {
            shift.push(signed(neg, "1", &t));
        }
    }
    Some(Side::Functions { var, body: sum(&parts), shift: (!shift.is_empty()).then(|| sum(&shift)), said })
}

/// d の無い中身: 積む文字と、書き直した中身と、注
fn filled(body: &str, ctx: &Ctx) -> Option<(String, String, Vec<String>)> {
    let (v, text) = crate::forms::letter(body, &ctx.lines, ctx.params)?;
    let note = format!("d{} を補って読みました", crate::expand::screen_name(&v));
    Some((v, text, vec![note]))
}

/// 1 次形式の不定積分 `@int(x)(P) +Q dy`・`@int({auto})(ω)`
fn one_form(list: &[(bool, String)], ctx: &Ctx) -> Option<Side> {
    let is_form = |t: &str| crate::forms::is_form(t, &ctx.lines, ctx.params);
    let ((neg, first), rest) = list.split_first()?;
    let after = rest.iter().map(|(n, t)| format!("{}{t}", if *n { " - " } else { " + " })).collect::<String>();
    let formal = rest.iter().any(|(_, t)| !t.contains("@int(") && is_form(t));
    let Some((factor, args, body)) = integral(first) else {
        // (∫ x dx) + y dy
        return (formal && has_indefinite(first)).then(|| Side::Refused(DEGREES.into()));
    };
    let [v] = args.as_slice() else { return None };
    let own = is_form(&body);
    if !own && !formal {
        return None;
    }
    if rest.iter().any(|(_, t)| t.contains("@int(")) || formal && rest.iter().any(|(_, t)| !is_form(t)) {
        return Some(Side::Refused(DEGREES.into()));
    }
    let head = match (crate::views::unwritten(v).as_str(), own) {
        ("auto", true) => format!("({body})"),
        // 中身の終わりの d を外して渡された ∫(x dx)+y dy
        (_, true) => format!("({body} d{v})"),
        ("auto", false) => return None,
        (_, false) => format!("({body}) d{v}"),
    };
    let head = if factor == "1" { head } else { format!("({factor}) {head}") };
    let text = format!("{}{head}{}", if *neg { "-" } else { "" }, if formal { after.as_str() } else { "" });
    // 1 変数の f(x) dx なら、関数の集合
    match crate::forms::single(&text, &ctx.lines, ctx.params) {
        Ok(Some((var, body))) => Some(Side::Functions { var, body, shift: None, said: Vec::new() }),
        Ok(None) => Some(Side::Form { text, said: Vec::new() }),
        Err(e) => Some(Side::Refused(e)),
    }
}

/// 導関数を決める文 `F'=f`・`F'(x)=f`・`@diff(x) F(x)=f`・`dF=f dx` の（名前, 文字, 中身）
pub(super) fn slope(cond: &str, ctx: &Ctx) -> Option<(String, String, String)> {
    let cond = bare(cond);
    let (left, right) = cond.split_once('=').filter(|(_, r)| !r.contains(['=', '<', '>', '≤', '≥', '≠', '∈', '∧', '∨', '⇒']))?;
    let s = Scan::new(left)?;
    let one = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None };
    // F(x) か F の終わりまでなら、書いた文字
    let call = |k: usize| -> Option<Option<String>> {
        match s.tok(k) {
            None => Some(None),
            Some(Tok::LParen) if s.close(k) == Some(s.len_tokens() - 1) && k + 3 == s.len_tokens() => Some(Some(one(k + 1)?)),
            _ => None,
        }
    };
    let (name, var) = if matches!(s.tok(0), Some(Tok::Op(o)) if o == "diff") {
        let close = s.close(1)?;
        let [v] = s.arguments(1, close).try_into().ok().map(|v: [String; 1]| v)?;
        let v = crate::views::unwritten(&v);
        let name = one(close + 1)?;
        match call(close + 2)? {
            Some(w) if w != v => return None,
            _ => (name, Some(v)),
        }
    } else if s.tok(1) == Some(&Tok::Prime) {
        (one(0)?, call(2)?)
    } else {
        // dF = f dx
        let name = tight(left).strip_prefix('d').map(str::to_string).filter(|n| !n.is_empty())?;
        let name = name.split('(').next()?.to_string();
        let (var, body) = crate::forms::single(right, &ctx.lines, ctx.params).ok()??;
        // dμ=dF・dν=2x dx は、測度の行
        return (function_like(&name) && letter_like(&name) && ctx.open(&name) && ctx.open(&var)).then_some((name, var, body));
    };
    let (var, body) = match var {
        Some(v) => (v, right.trim().to_string()),
        // F'=f: 引数を書かないのは、関数の名前だけ（q'=∂H/∂p は、力学系の行）
        None if function_like(&name) => filled(right, ctx).map(|(v, b, _)| (v, b))?,
        None => return None,
    };
    // d/dx ν=2x: 引数の無い名前は、測度の密度のこともある
    if !function_like(&name) && !matches!(s.tok(1), Some(Tok::Prime)) && matches!(s.tok(s.len_tokens() - 1), Some(Tok::Var(_))) {
        return None;
    }
    // F′ = F のような微分方程式は、中身の決まった積分でない
    (!letters(&body).contains(&name) && ctx.open(&var) && !body.contains('\'')).then_some((name, var, body))
}

fn tight(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 関数に使う名前 $F$・$f,g,h$・$\varphi,\psi$ か
fn function_like(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase) || matches!(name, "f" | "g" | "h" | "phi" | "varphi" | "psi" | "Phi" | "Psi")
}

fn letter_like(name: &str) -> bool {
    name.chars().all(|c| c.is_alphanumeric() || "_{}".contains(c)) && !matches!(name, "x" | "y" | "z" | "t" | "u" | "v")
}

/// $\{G(x)+C\mid C\in\mathbb R\}$ の $G(x)+C$（$C$ は和の項 1 つ）と、$C$ を外した $G(x)$
pub(super) fn shifts(text: &str) -> Option<(String, String)> {
    let inner = bare(text).strip_prefix('⦃')?.strip_suffix('⦄')?;
    let parts = crate::views::split_outside(inner, '∣')?;
    let [point, cond] = parts.as_slice() else { return None };
    let letter = tight(&cond.text).strip_suffix("∈ℝ")?.to_string();
    let none = Params::new();
    if !(Ctx { lines: Vec::new(), params: &none }).constant(&crate::views::unwritten(&letter)) {
        return None;
    }
    let list = terms(&point.text)?;
    let (own, rest): (Vec<_>, Vec<_>) = list.into_iter().partition(|(_, t)| tight(t) == letter);
    let rest: Vec<String> = rest.into_iter().map(|(neg, t)| if neg { format!("-({t})") } else { t }).collect();
    let clean = own.len() == 1 && !rest.is_empty() && !letters(&rest.concat()).contains(&crate::views::unwritten(&letter));
    clean.then(|| (point.text.trim().to_string(), sum(&rest)))
}

/// `⦃F∣F'=f⦄`・`⦃F∣(F:ℝ→ℝ)∧(F'(x)=f)⦄`
fn set_builder(text: &str, ctx: &Ctx) -> Option<Side> {
    let inner = text.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let parts = crate::views::split_outside(inner, '∣')?;
    let [point, cond] = parts.as_slice() else { return None };
    let (name, space) = point.text.split_once(':').map_or((point.text.trim(), None), |(a, b)| (a.trim(), Some(b)));
    let plain = |s: &str| tight(s) == "ℝ→ℝ";
    if space.is_some_and(|s| !plain(s)) || !name.chars().all(char::is_alphanumeric) || !name.starts_with(char::is_alphabetic) {
        return None;
    }
    let all = crate::views::split_outside(bare(&cond.text), '∧')?;
    let mut conds: Vec<&str> = all.iter().map(|c| bare(&c.text)).collect();
    conds.retain(|c| !c.split_once(':').is_some_and(|(a, b)| a.trim() == name && plain(b)));
    let [cond] = conds[..] else { return None };
    let Some((own, var, body)) = slope(cond, ctx) else {
        // dF = P dx + Q dy
        let (left, right) = cond.split_once('=')?;
        let formal = tight(left) == format!("d{name}") && crate::forms::is_form(right, &ctx.lines, ctx.params);
        return formal.then(|| Side::Form { text: format!("({})", right.trim()), said: Vec::new() });
    };
    (own == name).then(|| Side::Functions { var, body, shift: None, said: Vec::new() })
}

/// 不定積分の定義と条件をカンマで並べた行 `F(x)=∫x dx, F(0)=1`・`F(0)=1, F(2)=3` の、1 つずつの文（並べた行でなければ None）
pub(super) fn listed(line: &str) -> Option<Vec<String>> {
    if !line.contains(',') || line.matches('=').count() < 2 {
        return None;
    }
    let parts = crate::views::split_args(line)?;
    let relation = |t: &str| relation(&Scan::new(t)?);
    (parts.len() > 1 && parts.iter().all(|p| relation(&p.text).is_some())).then(|| parts.into_iter().map(|p| p.text.trim().to_string()).collect())
}

/// 行の形
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    /// 式だけの行
    Alone(Side),
    /// $F(x)=\int f\,dx$・$F\in\int f\,dx$・$F'(x)=f$: 名前と、書いた引数（無ければ空）
    Named { name: String, args: Vec<String>, side: Side },
    /// 等式（左・右。どちらか一方は不定積分）
    Equal(Side, Other),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Other {
    Family(Side),
    /// $\{G(x)+C\mid C\in\mathbb R\}$ の $G(x)+C$
    Shifts(String),
    Text(String),
}

/// 括弧の外の関係・∈ の位置（字句）。1 つでなければ None
fn relation(s: &Scan) -> Option<(usize, bool)> {
    match relations(s)[..] {
        [(k, true, member)] => Some((k, member)),
        _ => None,
    }
}

/// 括弧の外の関係・論理の記号・コンマの（位置, = か ∈ か, ∈ か）
fn relations(s: &Scan) -> Vec<(usize, bool, bool)> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(t) = s.tok(k) else { continue };
        match t {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sub | Tok::Sym('⦃') => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
            Tok::Rel(r) if depth == 0 => out.push((k, *r == crate::parser::Rel::Eq, false)),
            Tok::Sym('∈') if depth == 0 => out.push((k, true, true)),
            Tok::Sym('∉' | '≠' | '∧' | '∨' | '⇒' | '⇔' | '¬' | '⊆' | '⊂') | Tok::Comma | Tok::Semi if depth == 0 => out.push((k, false, false)),
            _ => {}
        }
    }
    out
}

/// 不定積分のある行を読む
pub(super) fn shape(line: &str, ctx: &Ctx) -> Option<Shape> {
    let plain = undeclared(line.trim());
    let line = plain.as_str();
    if !hinted(line) {
        return None;
    }
    // ∫ f dg・∫ u dv = uv − ∫ v du
    let parts = super::parts::opened(line, ctx);
    let line = parts.as_deref().unwrap_or(line);
    let s = Scan::new(line)?;
    let Some((k, member)) = relation(&s) else {
        return if relations(&s).is_empty() { side(line, ctx).map(Shape::Alone) } else { None };
    };
    let (left, right) = (s.until(k).trim().to_string(), s.from(k + 1).trim().to_string());
    // 名前だけ・名前と引数だけの左辺
    if let Some(name) = crate::generic::left_name(&format!("{left}=0")).filter(|n| letter_like(n) && ctx.open(n)) {
        let args = crate::parser::definition_head(&format!("{left}=0")).map(|h| h.1);
        let bare_name = crate::views::written(&name) == left;
        if bare_name || args.is_some() && !member {
            if let Some(side) = side(&right, ctx) {
                return Some(Shape::Named { name, args: args.unwrap_or_default(), side });
            }
        }
    }
    // F′(x) = f
    if !member && !has_indefinite(line) && !line.contains('⦃') {
        let (name, var, body) = slope(line, ctx)?;
        let own = Side::Functions { var: var.clone(), body, shift: None, said: Vec::new() };
        return (letter_like(&name) && ctx.open(&name)).then_some(Shape::Named { name, args: vec![var], side: own });
    }
    let (a, b) = (side(&left, ctx), side(&right, ctx));
    if !member {
        for (family, set) in [(&a, &right), (&b, &left)] {
            if let (Some(f @ Side::Functions { .. }), Some((g, _))) = (family, shifts(set)) {
                return Some(Shape::Equal(f.clone(), Other::Shifts(g)));
            }
        }
    }
    match (a, b) {
        (Some(a), Some(b)) if !member => Some(Shape::Equal(a, Other::Family(b))),
        (Some(a), None) if !member => Some(Shape::Equal(a, Other::Text(right))),
        (None, Some(b)) => Some(Shape::Equal(b, Other::Text(left))),
        _ => None,
    }
}

/// `{F∣(F:ℝ→ℝ)∧(F'=f)}`・`{F:ℝ→ℝ∣F'=f}` の、写像の宣言を外した文
fn undeclared(line: &str) -> String {
    let mut out = line.to_string();
    while let Some(at) = out.find(":ℝ→ℝ") {
        let end = at + ":ℝ→ℝ".len();
        let head = out[..at].trim_end();
        let start = head.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map_or(at, |(i, _)| i);
        let (before, after) = (out[..start].trim_end(), out[end..].trim_start());
        let next = if let Some(b) = before.strip_suffix('⦃').filter(|_| after.starts_with('∣')) {
            format!("{b}⦃{}{after}", &out[start..at])
        } else if let (Some(b), Some(a)) = (before.strip_suffix('('), after.strip_prefix(')')) {
            match a.trim_start().strip_prefix('∧') {
                Some(a) => format!("{b}{}", a.trim_start()),
                None => return line.into(),
            }
        } else {
            return line.into();
        };
        out = next;
    }
    out
}

/// 不定積分の行かもしれない文（字だけを見て、早く帰るため）
pub(super) fn hinted(line: &str) -> bool {
    has_indefinite(line) || line.contains('⦃') && line.contains("∈ℝ") && line.contains(['C', 'K', 'c']) || line.contains('=') && (line.contains('\'') || line.contains("@diff(") || line.trim().strip_prefix('d').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase() || "fgh{".contains(c))) || line.contains("⦃") && line.contains('d')) || line.contains("@int(") && line.contains('+')
}
