//! 性質の行の答えの文と、導いた式の文（計算エンジンの式・LaTeX）（文書 35 の DT3）

use fieldnum::multilinear::{Keeps, Poly, Rat};

use super::solve::{spot, Solved, State, Told, Verdict, What};
use super::value::{Ctx, Shape};
use crate::expand::{pretty_name, screen_name};

/// 下付きの数字
pub(super) fn sub(n: usize) -> String {
    n.to_string().chars().map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect()
}

/// 名前の LaTeX
pub(crate) fn latex_name(name: &str) -> String {
    if let Some(i) = name.strip_prefix(super::read::BASIS) {
        return format!("e_{i}");
    }
    let (bold, n) = name.strip_prefix("vec_").map_or((false, name), |n| (true, n));
    let digits = n.len() - n.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (head, rest) = n.split_at(n.len() - digits);
    let head = head.trim_end_matches('_');
    let head = if bold { format!("\\boldsymbol{{{head}}}") } else if head.chars().count() > 1 { format!("\\{head}") } else { head.to_string() };
    if rest.is_empty() { head } else { format!("{head}_{{{rest}}}") }
}

/// 書いた文（計算エンジンの式）を、説明に出す LaTeX に
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let word = |t: &str| t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>();
        if let Some(t) = rest.strip_prefix('{') {
            let name = word(t);
            if t[name.len()..].starts_with('}') && !name.is_empty() {
                out.push_str(&latex_name(&name));
                out.push(' ');
                rest = &t[name.len() + 1..];
                continue;
            }
        }
        if let Some(t) = rest.strip_prefix("@forall(") {
            let end = t.char_indices().scan(1, |d, (k, c)| { *d += i32::from(c == '(') - i32::from(c == ')'); Some((k, *d)) }).find(|x| x.1 == 0).map(|x| x.0);
            if let Some(end) = end {
                let inner = &t[..end];
                let (v, range) = inner.split_once('∈').unwrap_or((inner, "ℝ"));
                let n = range.matches("[-∞,∞]").count();
                let range = if n > 0 && range.replace("[-∞,∞]", "").chars().all(|c| c == '×') { if n == 1 { "\\mathbb{R}".into() } else { format!("\\mathbb{{R}}^{n}") } } else { range.replace('∞', "\\infty ").replace('ℝ', "\\mathbb{R}").replace('ℤ', "\\mathbb{Z}").replace('ℕ', "\\mathbb{N}").replace('ℚ', "\\mathbb{Q}") };
                out.push_str(&format!("\\forall {}\\in {range}\\ ", quoted(v)));
                rest = &t[end + 1..];
                continue;
            }
        }
        if let Some((i, t)) = rest.strip_prefix("@dot({basis_").and_then(|t| t.split_once("},{basis_")) {
            if let Some((j, t)) = t.split_once("})") {
                out.push_str(&format!("\\delta_{{{i}{j}}}"));
                rest = t;
                continue;
            }
        }
        if let Some(t) = rest.strip_prefix('@') {
            let name = word(t);
            out.push_str(&if name == "dot" { String::new() } else { format!("\\operatorname{{{name}}}") });
            rest = &t[name.len()..];
            continue;
        }
        match c {
            '⟦' => out.push_str("\\begin{pmatrix}"),
            '⟧' => out.push_str("\\end{pmatrix}"),
            ';' => out.push_str("\\\\ "),
            '*' => out.push_str("\\,"),
            '×' => out.push_str("\\times "),
            c => out.push(c),
        }
        rest = &rest[c.len_utf8()..];
    }
    // 行列の列の区切りは、括弧の中だけ
    let mut fixed = String::new();
    for (k, part) in out.split("\\begin{pmatrix}").enumerate() {
        if k == 0 {
            fixed.push_str(part);
        } else {
            let (inner, after) = part.split_once("\\end{pmatrix}").unwrap_or((part, ""));
            fixed.push_str(&format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}{after}", inner.replace(',', "&")));
        }
    }
    fixed
}

/// 式の書き方
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Style {
    Engine,
    Latex,
    /// 記号だけの短い字（種類の文）
    Plain,
}

impl Style {
    fn rat(self, r: Rat) -> String {
        match self {
            _ if r.d == 1 => if self == Style::Plain { r.n.to_string().replace('-', "−") } else { r.n.to_string() },
            Style::Engine => format!("(({})/({}))", r.n, r.d),
            Style::Latex => format!("{}\\frac{{{}}}{{{}}}", if r.n < 0 { "-" } else { "" }, r.n.abs(), r.d),
            Style::Plain => format!("{}/{}", r.n, r.d).replace('-', "−"),
        }
    }

    fn name(self, n: &str) -> String {
        match self {
            Style::Engine => crate::views::written(n),
            Style::Latex => latex_name(n),
            Style::Plain => screen_name(n),
        }
    }

    /// 係数 × 文字の並び（係数 1 は書かない）を、前の項につなぐ
    fn join(self, out: &mut String, k: Rat, letters: &[String]) {
        let minus = k.n < 0;
        let size = Rat { n: k.n.abs(), d: k.d };
        let (plus, neg) = if self == Style::Plain { (" + ", if out.is_empty() { "−" } else { " − " }) } else { ("+", "-") };
        if minus {
            out.push_str(neg);
        } else if !out.is_empty() {
            out.push_str(plus);
        }
        let mut parts: Vec<String> = Vec::new();
        if size != Rat::ONE || letters.is_empty() {
            parts.push(self.rat(size));
        }
        parts.extend(letters.iter().cloned());
        out.push_str(&parts.join(match self {
            Style::Engine => "*",
            Style::Latex => " ",
            Style::Plain => "",
        }));
    }

    /// 定数だけの式
    pub fn poly(self, ctx: &Ctx, p: &Poly) -> String {
        let mut out = String::new();
        for (m, k) in &p.0 {
            let letters: Vec<String> = m
                .iter()
                .map(|(v, e)| {
                    let n = self.name(&ctx.atom_name(*v));
                    match (self, e) {
                        (_, 1) => n,
                        (Style::Engine, e) => format!("{n}^({e})"),
                        (Style::Latex, e) => format!("{n}^{{{e}}}"),
                        (Style::Plain, e) => format!("{n}^{e}"),
                    }
                })
                .collect();
            self.join(&mut out, *k, &letters);
        }
        if out.is_empty() { "0".into() } else { out }
    }
}

/// 導いた式の引数の文字
pub(super) fn letters(ctx: &Ctx, style: Style) -> Vec<String> {
    let k = ctx.takes.len();
    let vectors: &[&str] = if style == Style::Engine { &["u", "v", "p", "q", "r", "s"] } else { &["u", "v", "w", "p", "q", "r"] };
    ctx.takes.iter().enumerate().map(|(j, s)| match s {
        Shape::Num if k == 1 => "x".into(),
        Shape::Mat(_) => ["A", "B", "M", "N"].get(j).map_or_else(|| format!("A_{j}"), |s| s.to_string()),
        _ => vectors.get(j).map_or_else(|| format!("u_{j}"), |s| s.to_string()),
    }).collect()
}

/// 値の成分 `w` の式
fn formula(ctx: &Ctx, w: usize, style: Style) -> String {
    let Some(values) = &ctx.values else { return String::new() };
    let size = values.len() / ctx.gives.size();
    let list: Vec<(usize, &Poly)> = values[w * size..(w + 1) * size].iter().enumerate().filter(|p| !p.1.is_zero()).collect();
    let Some((_, first)) = list.first() else { return "0".into() };
    let names = letters(ctx, style);
    let part = |k: usize| -> Vec<String> {
        ctx.place(k).1.iter().zip(&ctx.takes).zip(&names).map(|((i, s), n)| match (s, style) {
            (Shape::Num, _) => n.clone(),
            (Shape::Vec(_), Style::Plain) => format!("{n}{}", sub(i + 1)),
            (Shape::Vec(_), _) => format!("{n}_{}", i + 1),
            (Shape::Mat(m), Style::Engine) => format!("{n}_({},{})", i / m + 1, i % m + 1),
            (Shape::Mat(m), _) => format!("{n}_{{{},{}}}", i / m + 1, i % m + 1),
        }).collect()
    };
    // どの係数も、同じ定数の式の有理数倍なら、外へくくる
    let lead = |p: &Poly| p.0.values().next().copied().unwrap_or(Rat::ONE);
    let unit = lead(first).inv().and_then(|k| first.scale(k)).unwrap_or_else(|| (*first).clone());
    let ratios: Option<Vec<(usize, Rat)>> = list.iter().map(|(k, p)| (unit.scale(lead(p)).as_ref() == Some(p)).then(|| (*k, lead(p)))).collect();
    let mut out = String::new();
    match ratios {
        Some(r) => {
            r.iter().for_each(|(k, q)| style.join(&mut out, *q, &part(*k)));
            if unit.number() == Some(Rat::ONE) {
                return out;
            }
            let c = style.poly(ctx, &unit);
            let c = if unit.0.len() > 1 { format!("({c})") } else { c };
            if r.len() == 1 && r[0].1 == Rat::ONE {
                return format!("{c}{}{out}", if style == Style::Engine { "*" } else { " " });
            }
            format!("{c}{}({out})", match style {
                Style::Engine => "*",
                Style::Latex => "\\,",
                Style::Plain => " ",
            })
        }
        None => {
            for (k, p) in list {
                let c = style.poly(ctx, p);
                let c = if p.0.len() > 1 { format!("({c})") } else { c };
                let whole = p.number();
                match whole {
                    Some(q) => style.join(&mut out, q, &part(k)),
                    None => {
                        let mut l = vec![c];
                        l.extend(part(k));
                        if let (Some(q), 1) = (p.0.values().next(), p.0.len()) {
                            let bare = p.scale(q.inv().unwrap_or(Rat::ONE)).map(|p| style.poly(ctx, &p)).unwrap_or_default();
                            l[0] = bare;
                            style.join(&mut out, *q, &l);
                        } else {
                            style.join(&mut out, Rat::ONE, &l);
                        }
                    }
                }
            }
            out
        }
    }
}

/// 値の全体の式（組なら括弧つき）
pub(super) fn body(ctx: &Ctx, style: Style) -> String {
    let items: Vec<String> = (0..ctx.gives.size()).map(|w| formula(ctx, w, style)).collect();
    match ctx.gives {
        Shape::Num => items.into_iter().next().unwrap_or_default(),
        _ => format!("({})", items.join(if style == Style::Engine { "," } else { ",\\ " })),
    }
}

/// `D(u,v)`
pub(super) fn call(ctx: &Ctx, style: Style) -> String {
    let name = if style == Style::Engine { crate::views::written(ctx.name) } else { latex_name(ctx.name) };
    format!("{name}({})", letters(ctx, style).join(","))
}

fn places(at: &[usize], arity: usize) -> String {
    if arity == 1 {
        return String::new();
    }
    format!("{}の引数で", at.iter().map(|j| format!("{} つ目", j + 1)).collect::<Vec<_>>().join("と "))
}

/// 性質の行が言っていること
fn meaning(t: &Told) -> Option<String> {
    Some(match &t.what {
        What::Keeps(k) => {
            let n = k.len();
            let at = |f: &dyn Fn(&Keeps) -> bool| (0..n).filter(|&j| f(&k[j])).collect::<Vec<_>>();
            let (both, sum, multiple) = (at(&|k| k.both()), at(&|k| k.sum && !k.multiple), at(&|k| k.multiple && !k.sum));
            let list = [(both, "線型"), (sum, "和を保つ"), (multiple, "定数倍を保つ")];
            list.iter().filter(|x| !x.0.is_empty()).map(|(j, w)| format!("{}{w}", places(j, n))).collect::<Vec<_>>().join("、")
        }
        What::Swap(to, q) => {
            let moved: Vec<usize> = (0..to.len()).filter(|&j| to[j] != j).collect();
            let who = match moved.as_slice() {
                [a, b] if to.len() == 2 => format!("{} つ目と {} つ目を入れ替えると", a + 1, b + 1),
                [a, b] => format!("{} つ目と {} つ目の引数を入れ替えると", a + 1, b + 1),
                _ => "引数を並べ替えると".into(),
            };
            if *q == Rat::ONE { format!("{who}同じ") } else if *q == Rat::int(-1) { format!("{who}符号が変わる") } else { format!("{who} {} 倍", Style::Plain.rat(*q)) }
        }
        What::Repeat(at) => format!("{}が同じなら 0", at.iter().map(|j| format!("{} つ目", j + 1)).collect::<Vec<_>>().join("と ")),
        What::Functional => "関数の等式".into(),
        What::Value => "値を 1 つ決める".into(),
        What::Other => return None,
    })
}

/// 行の種類の文
pub(super) fn kind(s: &Solved, t: &Told) -> String {
    let name = pretty_name(s.ctx.name);
    let what = meaning(t);
    let of = |more: &str| match (&what, more) {
        (Some(w), "") => format!("{name} の性質（{w}）"),
        (Some(w), m) => format!("{name} の性質（{w}。{m}）"),
        (None, "") => format!("{name} の性質"),
        (None, m) => format!("{name} の性質（{m}）"),
    };
    match &t.verdict {
        Verdict::New => of(""),
        Verdict::Follows => match t.what {
            What::Value | What::Other => format!("成り立つ（真）: {name} の性質から出ます"),
            _ => of("ほかの性質からも出る"),
        },
        Verdict::Now(_) => format!("今の値では成り立つ: {name} のほかの性質と合います"),
        Verdict::Clash(_) => format!("成り立たない: {name} のほかの性質とぶつかります"),
        Verdict::Unused(_) => of("決めるのには使っていません"),
    }
}

/// 行の注: ぶつかる相手・使えない理由
pub(super) fn notes(s: &Solved, t: &Told, line: &dyn Fn(usize) -> String) -> Vec<String> {
    let name = pretty_name(s.ctx.name);
    match &t.verdict {
        // 値を変えてぶつかったときと、説明の行の数をそろえる（動かしている間に、下の行が動かない）
        Verdict::Now(with) | Verdict::Clash(with) => {
            let list: Vec<String> = with.iter().map(|k| format!("${}$", quoted(&line(*k)))).collect();
            let with = if list.is_empty() { "線型であること".into() } else { list.join("、") };
            if matches!(t.verdict, Verdict::Now(_)) {
                return vec![format!("{with} と、この行をすべて満たす {name} は今の値だけ")];
            }
            vec![format!("{with} と、この行をすべて満たす {name} はありません")]
        }
        Verdict::Unused(why) if !why.is_empty() => vec![why.clone()],
        _ => Vec::new(),
    }
}

/// まとめの文（性質の最後の行に 1 回だけ）
pub(super) fn summary(s: &Solved) -> Vec<String> {
    let name = pretty_name(s.ctx.name);
    match &s.state {
        State::Missing(why) => vec![format!("{name} はまだ決まりません: {why}")],
        State::Clash(None) => vec![format!("性質をすべて満たす写像 {name} はありません")],
        State::Known { left } | State::Clash(Some(left)) => {
            // 長さをそろえる（スライダーを動かしてぶつかっても、説明の行の数が変わらない）
            let all = !matches!(s.state, State::Clash(_));
            let map = format!("${}$ から ${}$ へ", s.ctx.takes.iter().map(|s| s.latex()).collect::<Vec<_>>().join("\\times "), s.ctx.gives.latex());
            let formula = format!("${}={}$", call(&s.ctx, Style::Latex), body(&s.ctx, Style::Latex));
            if left.is_empty() {
                return vec![format!("{}: {formula}（{map}）", if all { "これで 1 つに決まります" } else { "ぶつかる行を除くと決まります" })];
            }
            let free: Vec<String> = left.iter().map(|(n, k)| format!("${}$ = {}", latex_name(n), spot(&s.ctx, *k))).collect();
            let count = if left.len() == 1 { "値を 1 つ".into() } else { format!("{} つの値を", left.len()) };
            vec![format!("{}: {formula}（{map}）", if all { "定数を除いて決まります" } else { "ぶつかる行と定数を除いて決まります" }), format!("{} の{count}決めれば、1 つに決まります", free.join("、"))]
        }
    }
}
