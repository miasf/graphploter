//! 行の文の書き直し（[`open`]）と、多項式・点・数の地の文。
//!
//! - $\operatorname{Sing}(f)$ は、定義の集合 $\{(x,y)\mid f=0,\ f_x=0,\ f_y=0\}$ に開く
//! - 集合の条件・連立の行の中で、2 変数以上の関数を名前だけで書いた $f$・$f_x$・$\partial_xf$・$\nabla f=0$ は、その式に開く
//!   （点の組が関数の引数と同じ並びのときだけ）。偏微分は、多項式なら展開した式、ほかは微分の記号のまま

use fieldnum::trees::CollectTree as _;
use super::germ::{Cx, Local};
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::parser::Expr;
use crate::textbook::resultants::expanded;
use crate::views::set_of_sets::{bare, matching, split};

/// 特異点の集合の名前
const NAMES: [&str; 2] = ["{Sing}", "{sing}"];

/// 2 変数以上の関数の定義の行
pub(super) struct Function {
    pub name: String,
    pub args: Vec<String>,
    pub body: String,
}

pub(super) fn functions<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Function> {
    lines
        .filter_map(|l| {
            let (head, body) = l.split_once('=')?;
            let (name, args) = head.trim().strip_suffix(')')?.split_once('(')?;
            let name = name.trim();
            let args: Vec<String> = args.split(',').map(|a| a.trim().to_string()).collect();
            let letters = args.iter().all(|a| a.chars().count() == 1 && a.chars().all(char::is_alphabetic));
            let own = name.chars().next().is_some_and(char::is_alphabetic) && name.chars().skip(1).all(|c| c == '_' || c.is_ascii_digit());
            (letters && own && args.len() > 1 && !body.contains(['=', '⦃', '∈', ','])).then(|| Function { name: name.into(), args, body: body.trim().into() })
        })
        .collect()
}

/// 係数が有理数の多項式として読む（変数の並びは `names`）
pub(super) fn polynomial(text: &str, names: &[String]) -> Option<MPoly> {
    expanded(&crate::parser::parse(text).ok()?, names)
}

/// 計算エンジンの文
pub(super) fn engine(p: &MPoly, names: &[String]) -> String {
    let mut out = String::new();
    for (e, c) in p.t.iter().rev() {
        let size = if *c < Rat::ZERO { -c.clone() } else { c.clone() };
        out.push_str(match (*c < Rat::ZERO, out.is_empty()) {
            (true, _) => "-",
            (false, true) => "",
            (false, false) => "+",
        });
        let mut parts: Vec<String> = e.iter().zip(names).filter(|(k, _)| **k > 0).map(|(k, n)| if *k == 1 { n.clone() } else { format!("{n}^({k})") }).collect();
        if parts.is_empty() || size != Rat::ONE {
            parts.insert(0, if size.denominator().is_one() { size.to_string() } else { format!("(({})/({}))", size.numerator(), size.denominator()) });
        }
        out.push_str(&parts.join("*"));
    }
    if out.is_empty() { "0".into() } else { out }
}

impl Function {
    fn value(&self) -> String {
        format!("({})", self.body)
    }

    /// 偏微分の文
    fn slope(&self, v: &str) -> Option<String> {
        let k = self.args.iter().position(|a| a == v)?;
        Some(match polynomial(&self.body, &self.args) {
            Some(p) => format!("({})", engine(&super::zeros::partial(&p, k), &self.args)),
            None => format!("(@diff({v}) ({}))", self.body),
        })
    }
}

/// 2 変数以上の関数の名前だけの `f`・`f(x,s)` なら右辺を、`f_(x)`・`f_(x)(x,s)` なら右辺と微分する文字を
pub(crate) fn named<'a>(text: &str, lines: impl Iterator<Item = &'a str>) -> Option<(String, Option<String>)> {
    let t = text.replace(' ', "");
    functions(lines).into_iter().find_map(|f| {
        let call = format!("({})", f.args.join(","));
        let rest = t.strip_prefix(f.name.as_str())?;
        if rest.is_empty() || rest == call {
            return Some((f.body.clone(), None));
        }
        let rest = rest.strip_suffix(call.as_str()).unwrap_or(rest);
        f.args.iter().find(|v| rest == format!("_({v})") || rest == format!("_{v}")).map(|v| (f.body.clone(), Some(v.clone())))
    })
}

fn wordy(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '{' | '}' | '@')
}

/// `text` の中の関数の名前だけの書き方を、式に開く。開く所が無い・呼び出し f(x,y) だけなら None（今までの道が読む）
pub(super) fn opened(text: &str, fs: &[Function], vars: &[&str]) -> Option<String> {
    let mut out = String::new();
    let mut at = 0;
    let mut hit = false;
    'next: while at < text.len() {
        let rest = &text[at..];
        let before = text[..at].chars().next_back();
        for f in fs.iter().filter(|f| f.args == vars) {
            // f(x,y) と、名前だけの f の長さ
            let own = |t: &str| -> Option<usize> {
                let tail = t.strip_prefix(f.name.as_str())?;
                let call = format!("({})", f.args.join(","));
                let skip = tail.len() - tail.trim_start().len();
                if tail[skip..].replace(' ', "").starts_with(&call) {
                    let end = matching(&tail[skip..])?;
                    return Some(f.name.len() + skip + end + 1);
                }
                (!tail.starts_with(|c: char| wordy(c) || matches!(c, '(' | '\''))).then_some(f.name.len())
            };
            // ∇f = 0
            if let Some(t) = rest.strip_prefix("@grad") {
                let gap = t.len() - t.trim_start().len();
                if let Some(n) = own(t.trim_start()) {
                    let tail = &t[gap + n..];
                    let right = tail.trim_start().strip_prefix('=').map(str::trim_start);
                    let origin = format!("({})", vec!["0"; f.args.len()].join(","));
                    if let Some(end) = right.and_then(|r| {
                        let used = if r.starts_with('0') && !r[1..].starts_with(['.', '^', '*']) { 1 } else { matching(r).filter(|e| r[..=*e].replace(' ', "") == origin)? + 1 };
                        Some(text.len() - r.len() + used)
                    }) {
                        let each: Vec<String> = f.args.iter().map(|v| Some(format!("{}=0", f.slope(v)?))).collect::<Option<_>>()?;
                        out.push_str(&each.join(", "));
                        (at, hit) = (end, true);
                        continue 'next;
                    }
                }
            }
            for v in &f.args {
                // ∂f/∂x
                let sign = format!("@diff({v})");
                if let Some(t) = rest.strip_prefix(sign.as_str()) {
                    let gap = t.len() - t.trim_start().len();
                    if let Some(n) = own(t.trim_start()) {
                        out.push_str(&f.slope(v)?);
                        (at, hit) = (at + sign.len() + gap + n, true);
                        continue 'next;
                    }
                }
                // f_x・f_x(x,y)
                if before.is_some_and(|c| wordy(c) && !c.is_ascii_digit()) {
                    continue;
                }
                for head in [format!("{}_({v})", f.name), format!("{}_{v}", f.name)] {
                    let Some(t) = rest.strip_prefix(head.as_str()) else { continue };
                    if t.starts_with(wordy) {
                        continue;
                    }
                    let call = format!("({})", f.args.join(","));
                    let skip = t.len() - t.trim_start().len();
                    let used = if t.replace(' ', "").starts_with(&call) { skip + matching(&t[skip..])? + 1 } else { 0 };
                    if used == 0 && t.starts_with('(') {
                        continue;
                    }
                    out.push_str(&f.slope(v)?);
                    (at, hit) = (at + head.len() + used, true);
                    continue 'next;
                }
            }
            // 添字の f（H_f・K_f）は、関数の値ではない
            if before.is_none_or(|c| !wordy(c) || c.is_ascii_digit()) && !text[..at].trim_end().ends_with("_(") {
                if let Some(n) = own(rest) {
                    out.push_str(&f.value());
                    (at, hit) = (at + n, hit || n == f.name.len());
                    continue 'next;
                }
            }
        }
        let c = rest.chars().next()?;
        out.push(c);
        at += c.len_utf8();
    }
    hit.then_some(out)
}

/// 1 行を書き直す（変わらなければ None）
pub(super) fn open(line: &str, fs: &[Function], taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut now = line.to_string();
    let mut hit = false;
    for word in NAMES.iter().filter(|n| line.contains(**n) && !taken(n.trim_matches(['{', '}']))) {
        while let Some(k) = now.find(word) {
            let tail = &now[k + word.len()..];
            let group = tail.trim_start();
            let end = matching(group).filter(|_| group.starts_with('('))?;
            let (set, after) = (singular_set(&group[1..end], fs)?, group[end + 1..].to_string());
            // 1 点だけの集合は、丸括弧の組の並びで届くことがある
            let after = match after.trim_start().strip_prefix('=').map(str::trim) {
                Some(r) if r.starts_with("((") && matching(r) == Some(r.len() - 1) => format!("=⦃{}⦄", &r[1..r.len() - 1]),
                _ => after,
            };
            now = format!("{}{set}{after}", &now[..k]);
            hit = true;
        }
    }
    // 判別式の条件だけの集合の文字は、実数
    if let Some((letter, rest)) = now.strip_prefix('⦃').and_then(|r| r.split_once('∣')) {
        let letter = letter.trim();
        let simple = letter.chars().count() == 1 && letter.chars().all(|c| c.is_ascii_lowercase()) && !matches!(letter, "x" | "y" | "z" | "w" | "t" | "u" | "v");
        if simple && !rest.contains(['∈', '∣', '⦃']) && ["{disc}", "{Disc}", "@resultant("].iter().any(|w| rest.contains(w)) {
            if let Some(body) = rest.trim_end().strip_suffix('⦄') {
                now = format!("⦃{letter}∣({letter}∈ℝ)∧({body})⦄");
                hit = true;
            }
        }
    }
    // 集合の条件の中の f・f_x・∇f
    if fs.iter().any(|f| now.contains(f.name.as_str())) {
        if now.contains('⦃') {
            let mut out = String::new();
            let mut at = 0;
            while let Some(k) = now[at..].find('⦃').map(|k| k + at) {
                let Some(end) = matching(&now[k..]).map(|e| k + e) else { break };
                let inner = &now[k + '⦃'.len_utf8()..end];
                out.push_str(&now[at..k + '⦃'.len_utf8()]);
                let changed = inner.split_once('∣').and_then(|(point, cond)| {
                    let point = point.trim();
                    let vars = split(point.strip_prefix('(')?.strip_suffix(')')?, |c| c == ',');
                    Some(format!("{point}∣{}", opened(cond, fs, &vars)?))
                });
                hit |= changed.is_some();
                out.push_str(changed.as_deref().unwrap_or(inner));
                at = end;
            }
            out.push_str(&now[at..]);
            now = out;
        } else if !now.contains(['∈', '⇒', '⇔', '∧', '∨', ';']) && split(&now, |c| c == '=').len() > 1 {
            // 片側が名前だけの等式 f=0 と、その連立 f=0, f_x=0, f_y=0（関数を渡す K(P,Q)=∂Q/∂x−… や δJ/δu=0 は、名前だけの側が無い）
            // {delta} f=f のように、記号を f に掛けた所があれば、関数そのものの等式
            let applied = |f: &Function| now.match_indices(f.name.as_str()).any(|(k, w)| {
                let operator = now[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, '}' | ')' | '⋆' | '@'));
                operator && !now[..k].trim_end().ends_with(|c: char| c.is_ascii_digit()) && !now[k + w.len()..].starts_with(wordy) && !now[..k].contains("@diff(")
            });
            let lone = |f: &Function| !applied(f) && split(&now, |c| c == ',').iter().any(|p| split(p, |c| c == '=').contains(&f.name.as_str()));
            if let Some(f) = fs.iter().find(|f| lone(f)) {
                let vars: Vec<&str> = f.args.iter().map(String::as_str).collect();
                // f = xy は、名前を決める行
                let naming = split(&now, |c| c == ',').iter().any(|p| p.split_once('=').is_some_and(|(l, r)| l.trim() == f.name && r.contains(|c: char| c.is_alphabetic()) && !r.contains(f.name.as_str())));
                let coordinates = vars.iter().all(|v| matches!(*v, "x" | "y" | "z" | "w"));
                if let Some(t) = opened(&now, fs, &vars).filter(|_| coordinates && !naming && !now.contains("@grad")) {
                    now = t;
                    hit = true;
                }
            }
        }
    }
    hit.then_some(now)
}

/// $\operatorname{Sing}(f)$ の定義の集合
fn singular_set(arg: &str, fs: &[Function]) -> Option<String> {
    let arg = bare(arg);
    let own = fs.iter().find(|f| f.name == arg || arg.replace(' ', "") == format!("{}({})", f.name, f.args.join(",")));
    let made;
    let f = match own {
        Some(f) => f,
        None => {
            // 式をそのまま書いた Sing(y² − x³)・Sing(y² = x³)
            let sides = split(arg, |c| c == '=');
            let body = match sides[..] {
                [a] => a.to_string(),
                [a, b] => format!("({a})-({b})"),
                _ => return None,
            };
            let e = crate::parser::parse(&body).ok()?;
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            let has = |n: &str| used.iter().any(|v| v == n);
            let args: &[&str] = match (has("w"), has("z"), has("x") || has("y")) {
                (true, _, false) => &["z", "w"],
                (true, ..) => return None,
                (false, true, _) => &["x", "y", "z"],
                _ => &["x", "y"],
            };
            made = Function { name: String::new(), args: args.iter().map(|s| s.to_string()).collect(), body };
            &made
        }
    };
    let point = f.args.join(",");
    let rows: Vec<String> = f.args.iter().map(|v| Some(format!("{}=0", f.slope(v)?))).collect::<Option<_>>()?;
    let cond = format!("{}=0, {}", f.value(), rows.join(", "));
    Some(if f.args == ["z", "w"] { format!("⦃({point})∣(({point})∈ℂ^(2))∧({cond})⦄") } else { format!("⦃({point})∣{cond}⦄") })
}

// ---------------------------------------------------------------------------
// 地の文
// ---------------------------------------------------------------------------

fn up(k: u32) -> String {
    if k == 1 { String::new() } else { crate::rings::ring::raised(k as usize) }
}

/// 小数の文（有効 6 桁）
pub(super) fn decimal(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let places = (5 - v.abs().log10().floor() as i32).clamp(0, 12) as usize;
    let t = format!("{v:.places$}");
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t };
    if t == "-0" { "0".into() } else { t.replace('-', "−") }
}

fn root_text(q: &crate::exact::algebraic::QRad) -> String {
    match q.as_rational() {
        Some(r) => r.to_string().replace('-', "−"),
        None => crate::exact::plain::text(&q.to_term()).unwrap_or_else(|| format!("≈{}", decimal(q.approx()))),
    }
}

/// 数の文
pub(super) fn number(c: &Cx) -> String {
    if c.is_real() {
        return root_text(&c.re);
    }
    let im = match c.im.as_rational() {
        Some(r) if r == Rat::ONE => "i".into(),
        Some(r) if r == -Rat::ONE => "−i".into(),
        _ => {
            let t = root_text(&c.im);
            if t.contains(['/', '+']) || t.chars().skip(1).any(|c| c == '−') { format!("({t})i") } else { format!("{t}i") }
        }
    };
    if c.re.is_zero() {
        im
    } else if let Some(t) = im.strip_prefix('−') {
        format!("{} − {t}", root_text(&c.re))
    } else {
        format!("{} + {im}", root_text(&c.re))
    }
}

pub(super) fn point(p: &[Cx]) -> String {
    format!("({})", p.iter().map(number).collect::<Vec<_>>().join(", "))
}

/// 点からのずれの文字: x・(x − 1)・(x + √2)
pub(super) fn gaps(names: &[String], at: &[Cx]) -> Vec<String> {
    names
        .iter()
        .zip(at)
        .map(|(n, a)| {
            let n = crate::expand::screen_name(n);
            if a.is_zero() {
                return n;
            }
            let less = number(&a.neg());
            let more = number(a);
            if a.is_real() && !more.contains(' ') && !more.starts_with('−') && !more.contains(['+', '−']) {
                format!("({n} − {more})")
            } else if a.is_real() && !less.contains(' ') && !less.starts_with('−') && !less.contains(['+', '−']) {
                format!("({n} + {less})")
            } else {
                format!("({n} − ({more}))")
            }
        })
        .collect()
}

/// 多項式の文（`names` は文字か、ずれの括弧の式）
pub(super) fn shown(p: &Local, names: &[String]) -> String {
    let mut terms: Vec<(&Vec<u32>, &Cx)> = p.iter().collect();
    terms.sort_by_key(|(e, _)| std::cmp::Reverse((e.iter().sum::<u32>(), (*e).clone())));
    let mut out = String::new();
    for (e, c) in terms {
        let negative = c.is_real() && c.sign() < 0;
        let size = if negative { c.neg() } else { c.clone() };
        let mut parts: Vec<String> = e.iter().zip(names).filter(|(k, _)| **k > 0).map(|(k, n)| format!("{n}{}", up(*k))).collect();
        if parts.is_empty() || size != Cx::one() {
            let t = number(&size);
            parts.insert(0, if t.chars().any(|c| matches!(c, '/' | '+' | '−' | ' ' | '≈')) { format!("({t})") } else { t });
        }
        out.push_str(match (out.is_empty(), negative) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        });
        out.push_str(&parts.join(""));
    }
    if out.is_empty() { "0".into() } else { out }
}

pub(super) fn plain(p: &MPoly, names: &[String]) -> String {
    let local: Local = p.t.iter().map(|(e, c)| (e.to_vec(), Cx::rational(c.clone()))).collect_tree();
    shown(&local, &names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>())
}

/// 展開した式を、スライダーの値を入れた多項式にする
pub(super) fn with_values(e: &Expr, names: &[String], params: &crate::eval::Params) -> Option<MPoly> {
    let e = e.substitute(&|v: &str| params.get(v).filter(|c| c.im == 0.0 && !names.iter().any(|n| n == v)).map(|c| if c.re < 0.0 { Expr::Neg(Box::new(Expr::Num(-c.re))) } else { Expr::Num(c.re) }));
    expanded(&e, names)
}
