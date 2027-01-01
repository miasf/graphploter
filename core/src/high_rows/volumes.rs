//! $n$ 次元の球・球面・立方体の体積。命令 $\operatorname{vol}(B^4)$ と、定義の式のままの測度・積分を、同じ厳密な式に置き換える。
//!
//! | 形（半径 r・次元 n は文字でもよい） | 式 |
//! |---|---|
//! | $B^n$・$D^n$・$\{x\in\mathbb R^n\mid\lVert x\rVert\le r\}$・$\{x\mid x_1^2+\dots+x_n^2\le r^2\}$ | $\frac{\pi^{n/2}}{\Gamma(n/2+1)}r^n$ |
//! | $\lVert x\rVert_p\le r$（$p\ge1$・∞） | $\frac{(2\Gamma(1/p+1))^n}{\Gamma(n/p+1)}r^n$・$(2r)^n$ |
//! | $S^k$（$\operatorname{vol}$ だけ。k 次元の体積） | $\frac{2\pi^{(k+1)/2}}{\Gamma((k+1)/2)}r^k$ |
//! | $[a,b]^n$・区間の直積 | 長さの積 |
//!
//! - 命令は $\operatorname{vol}(X)$・$\operatorname{vol}_n(X)$・$\mu(X)$・$\lambda(X)$・$\lvert B^n\rvert$ と、積分 $\int_{\lVert x\rVert\le1}dx$・$\int_{\mathbb R^4}\mathbf1_{\lVert x\rVert\le1}\,dx$
//! - B・D・S・μ・λ・vol を自分で決めた一覧では、その名前。μ・λ は、今まで計算できなかった 4 次元からだけ読む
//! - $\operatorname{vol}_n$ の n が図形の次元と違えば、答えない（低ければ ∞、高ければ 0 と決まるが、書き間違いかもしれないので断る）

use crate::eval::Params;
use crate::generic::left_name;
use crate::views::{matching, split_args, split_outside};

struct Page<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
}

/// 大きさの決まった図形
struct Body {
    /// 次元（文字のこともある）
    dim: String,
    /// 体積の式
    text: String,
    note: String,
    /// 半径の式（1 なら None）
    radius: Option<String>,
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文の全体を囲む丸括弧を外す
fn bare(text: &str) -> &str {
    let t = text.trim();
    let c: Vec<char> = t.chars().collect();
    if c.len() > 1 && c[0] == '(' && c.last() == Some(&')') && matching(&c, 0) == Some(c.len() - 1) { bare(&t[1..t.len() - 1]) } else { t }
}

fn number(text: &str) -> Option<usize> {
    bare(text).parse().ok()
}

/// 数だけ・文字の式（関係・集合の記号が無い）
fn plain(text: &str) -> bool {
    !text.is_empty() && !text.contains(['∈', '⦃', '∣', '=', '<', '>', '≤', '≥', ',', ';', '@', '∞', '×', '[']) && text.matches('(').count() == text.matches(')').count()
}

fn ball(n: &str, r: Option<&str>) -> Body {
    let scale = r.map_or(String::new(), |r| format!("({r})^({n})"));
    Body { dim: n.into(), text: format!("(((pi)^(({n})/2))/(gamma(({n})/2+1))){scale}"), note: format!("{}の体積 πⁿᐟ²/Γ(n/2 + 1)·rⁿ", called(n, "球")), radius: r.map(str::to_string) }
}

fn sphere(k: &str, r: Option<&str>) -> Body {
    let scale = r.map_or(String::new(), |r| format!("({r})^({k})"));
    Body {
        dim: k.into(),
        text: format!("((2(pi)^((({k})+1)/2))/(gamma((({k})+1)/2))){scale}"),
        note: format!("{}の体積 2π⁽ᵏ⁺¹⁾ᐟ²/Γ((k + 1)/2)·rᵏ（k は球面の次元）", called(k, "球面")),
        radius: r.map(str::to_string),
    }
}

fn called(n: &str, what: &str) -> String {
    format!("{} 次元の{what}", super::shown(n))
}

/// $\lVert x\rVert_p\le r$
fn norm_ball(n: &str, p: &str, r: Option<&str>) -> Option<Body> {
    let scale = r.map_or(String::new(), |r| format!("({r})^({n})"));
    if p == "2" {
        return Some(ball(n, r));
    }
    if p == "∞" {
        return Some(Body { dim: n.into(), text: format!("2^({n}){scale}"), note: "‖x‖∞ ≤ r は、1 辺 2r の立方体".into(), radius: r.map(str::to_string) });
    }
    // p < 1 も同じ式だが、三角不等式の無い「ノルム」なので読まない
    if !p.parse::<f64>().is_ok_and(|p| p >= 1.0) {
        return None;
    }
    Some(Body { dim: n.into(), text: format!("(((2gamma(1/{p}+1))^({n}))/(gamma(({n})/{p}+1))){scale}"), note: format!("‖x‖ₚ ≤ r の体積は (2Γ(1/p + 1))ⁿ/Γ(n/p + 1)·rⁿ（p = {p}）"), radius: r.map(str::to_string) })
}

impl Page<'_> {
    fn open(&self, name: &str) -> bool {
        !self.params.contains_key(name) && !self.lines.iter().any(|l| left_name(l).as_deref() == Some(name) && !self.claims(l))
    }

    /// 行 `vol(B^(4))=…`・`vol(B)=…`（B はほかの行の集合）は、vol の定義でなく主張。仮の引数だけの `vol(A)=…` は定義
    fn claims(&self, line: &str) -> bool {
        let c: Vec<char> = line.chars().collect();
        let Some(open) = c.iter().position(|c| *c == '(').filter(|k| !c[..*k].contains(&'=')) else { return false };
        let Some(close) = matching(&c, open) else { return false };
        let inner: String = c[open + 1..close].iter().filter(|c| !c.is_whitespace()).collect();
        let named = |v: &str| self.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| squeezed(h) == v));
        !inner.split(',').all(|v| v.trim_matches(['{', '}']).chars().all(char::is_alphanumeric) && !named(v))
    }

    /// 図形の文
    fn body(&self, text: &str, depth: usize) -> Option<Body> {
        let t = squeezed(bare(text));
        if t.starts_with('⦃') {
            return self.set(&t);
        }
        // 自分で決めた集合の名前
        let name = crate::views::unwritten(&t);
        if depth > 0 && !name.is_empty() && name.chars().all(char::is_alphanumeric) && !self.open(&name) {
            let right = self.lines.iter().find(|l| left_name(l).as_deref() == Some(name.as_str()))?.split_once('=')?.1;
            return self.body(right, depth - 1);
        }
        if let Some(b) = cuboid(&t) {
            return Some(b);
        }
        for (head, round) in [("{vec_B}", false), ("{bb_B}", false), ("B", false), ("D", false), ("{vec_S}", true), ("S", true)] {
            let letter = head.trim_matches(['{', '}']);
            // 前に半径を掛けた rB^(4)
            let Some(at) = t.find(head).filter(|_| self.open(letter)) else { continue };
            let (before, rest) = (&t[..at], &t[at + head.len()..]);
            // D_(f) は不連続点の集合。番号だけの形は B_4 だけ
            if !rest.contains('^') && (letter != "B" && letter != "bb_B" || !rest.trim_start_matches('_').chars().all(|c| c.is_ascii_digit())) {
                continue;
            }
            let (dim, radius) = exponent(rest)?;
            let front = if before.is_empty() { None } else { Some(before.trim_end_matches('*')) };
            let r = match (front, radius) {
                (Some(_), Some(_)) => return None,
                (Some(r), None) | (None, Some(r)) if plain(r) => Some(r.to_string()),
                (None, None) => None,
                _ => return None,
            };
            // |B^A| の A は集合（A から B への写像の全体の個数）。次元の大文字は N だけ
            let set = bare(&dim);
            if set.len() == 1 && set != "N" && set.starts_with(|c: char| c.is_ascii_uppercase()) && !self.params.contains_key(set) {
                return None;
            }
            if !plain(&dim) || number(&dim) == Some(0) {
                return None;
            }
            return Some(if round { sphere(&dim, r.as_deref()) } else { ball(&dim, r.as_deref()) });
        }
        None
    }

    /// 集合 `⦃x∣(x∈ℝ^(4))∧(@norm(x)<=1)⦄`・`⦃(x,y,z,w)∣x^(2)+…<=1⦄`
    fn set(&self, t: &str) -> Option<Body> {
        let inner = t.strip_prefix('⦃')?.strip_suffix('⦄')?;
        let (point, cond) = inner.split_once('∣')?;
        let parts = split_outside(cond, '∧')?;
        let mut parts: Vec<&str> = parts.iter().map(|p| bare(&p.text)).collect();
        let mut n = None;
        if let Some(k) = parts.iter().position(|p| p.starts_with(&format!("{point}∈"))) {
            n = Some(dimension(parts.remove(k).split_once('∈')?.1)?);
        }
        let names: Vec<String> = match bare(point).split(',').map(str::to_string).collect::<Vec<_>>() {
            v if v.len() > 1 => v,
            _ => Vec::new(),
        };
        if names.len() > 1 {
            if n.as_ref().is_some_and(|n| number(n) != Some(names.len())) {
                return None;
            }
            n = Some(names.len().to_string());
        }
        let [cond] = parts.as_slice() else { return None };
        self.inside(cond, point, &names, &n?)
    }

    /// 条件 `@norm(x)<=r`・`x_1^(2)+…<=r` の球（端は体積に関わらない）
    fn inside(&self, cond: &str, point: &str, names: &[String], n: &str) -> Option<Body> {
        let same = cond.replace("<=", "≤").replace('<', "≤");
        if let [a, middle, b] = same.split('≤').collect::<Vec<_>>().as_slice() {
            // 半径の小さい方が 0 以上の数のときだけ
            if a.parse::<f64>().ok()? < 0.0 || a.parse::<f64>().ok()? >= b.parse::<f64>().ok()? {
                return None;
            }
            let (inner, outer) = (self.inside(&format!("{middle}≤{a}"), point, names, n)?, self.inside(&format!("{middle}≤{b}"), point, names, n)?);
            return Some(Body { dim: outer.dim, text: format!("({}-{})", outer.text, inner.text), note: format!("外側の球から内側の球を引く（{}）", outer.note), radius: None });
        }
        let (left, right) = split_relation(cond)?;
        let radius = |r: &str, squared: bool| -> Option<Option<String>> {
            if !plain(r) {
                return None;
            }
            // 半径が負なら空なので、数と分かっているものか、文字だけ
            let r = bare(r);
            if r.starts_with('-') || r == "0" {
                return None;
            }
            Some(match (r, squared) {
                ("1", _) => None,
                (r, true) => Some(r.strip_suffix("^(2)").map_or_else(|| format!("sqrt({r})"), str::to_string)),
                (r, false) => Some(r.to_string()),
            })
        };
        let (left, squared) = match left.strip_suffix("^(2)") {
            Some(l) if l.starts_with("@norm(") || l.starts_with("abs(") => (l, true),
            _ => (left.as_str(), false),
        };
        // ‖x‖・‖x − c‖（中心は体積に関わらない）
        let centred = |inner: &str| inner == point || inner.strip_prefix(point).is_some_and(|r| r.starts_with(['-', '+']) && !squeezed(r).contains(&format!("{point}_")) && r.matches(point).count() == 0);
        for head in ["@norm(", "abs("] {
            if let Some(inner) = left.strip_prefix(head).and_then(|l| l.strip_suffix(')')).filter(|i| names.is_empty() && centred(i)) {
                let _ = inner;
                return Some(ball(n, radius(&right, squared)?.as_deref()));
            }
        }
        if let Some(inner) = left.strip_prefix("@lpnorm(").and_then(|l| l.strip_suffix(')')).filter(|_| !squared && names.is_empty()) {
            let (v, p) = inner.rsplit_once(',')?;
            return centred(v).then(|| norm_ball(n, p, radius(&right, false)?.as_deref()))?;
        }
        // 成分の 2 乗の和
        let count = number(n)?;
        let mut terms: Vec<String> = split_outside(&left, '+')?.into_iter().map(|p| p.text).collect();
        let mut want: Vec<String> = if names.is_empty() { (1..=count).map(|k| format!("{point}_{k}^(2)")).collect() } else { names.iter().map(|v| format!("{v}^(2)")).collect() };
        terms.sort();
        want.sort();
        (terms == want).then(|| radius(&right, true).map(|r| ball(n, r.as_deref())))?
    }
}

/// `左<=右`・`右>=左` を、小さい側と大きい側に
fn split_relation(cond: &str) -> Option<(String, String)> {
    let c = cond.replace("<=", "≤").replace(">=", "≥").replace('<', "≤").replace('>', "≥");
    if c.matches(['≤', '≥']).count() != 1 || c.contains('=') {
        return None;
    }
    c.split_once('≤').map(|(a, b)| (a.to_string(), b.to_string())).or_else(|| c.split_once('≥').map(|(a, b)| (b.to_string(), a.to_string())))
}

/// 台 `ℝ^(4)` の次元
fn dimension(set: &str) -> Option<String> {
    let t = squeezed(set);
    if t.split('×').all(|f| f == "[-∞,∞]") {
        return Some(t.split('×').count().to_string());
    }
    t.strip_prefix("ℝ^").map(|n| bare(n).to_string()).filter(|n| plain(n))
}

/// 名前の後ろの `^(4)`・`^(4)(r)`・`_(r)^(4)`・`_4` の次元と半径
fn exponent(rest: &str) -> Option<(String, Option<&str>)> {
    let group = |s: &str| -> Option<usize> {
        let c: Vec<char> = s.chars().collect();
        if c.first() == Some(&'(') { matching(&c, 0).map(|k| c[..=k].iter().map(|c| c.len_utf8()).sum()) } else { Some(c.iter().take_while(|c| c.is_ascii_digit()).count()).filter(|k| *k > 0) }
    };
    let (mut rest, mut low) = (rest, None);
    if let Some(r) = rest.strip_prefix('_') {
        let k = group(r).or_else(|| r.chars().next().map(char::len_utf8))?;
        low = Some(bare(&r[..k]));
        rest = &r[k..];
    }
    let Some(up) = rest.strip_prefix('^') else {
        // B_4 は 4 次元の球
        return (rest.is_empty()).then_some((low?.to_string(), None));
    };
    let k = group(up)?;
    let n = bare(&up[..k]).to_string();
    let tail = &up[k..];
    match (low, tail) {
        (r, "") => Some((n, r)),
        (None, t) if group(t) == Some(t.len()) => Some((n, Some(bare(t)))),
        _ => None,
    }
}

/// 区間の直積 `[0,2]^(5)`・`[0,1]×[0,2]`
fn cuboid(t: &str) -> Option<Body> {
    let mut lengths = Vec::new();
    let mut dims: Vec<String> = Vec::new();
    for f in split_outside(t, '×')? {
        let f = f.text;
        let c: Vec<char> = f.chars().collect();
        let end = if matches!(c.first(), Some('[' | '(')) { c.iter().position(|c| matches!(c, ']')).or_else(|| matching(&c, 0))? } else { return None };
        let inner: String = c[1..end].iter().collect();
        let ends = split_args(&inner)?;
        let [a, b] = ends.as_slice() else { return None };
        if !plain(&a.text) || !plain(&b.text) {
            return None;
        }
        // 端が数なら、小さい順か
        if let (Ok(p), Ok(q)) = (a.text.parse::<f64>(), b.text.parse::<f64>()) {
            if p >= q {
                return None;
            }
        }
        let length = if a.text == "0" { format!("({})", b.text) } else { format!("(({})-({}))", b.text, a.text) };
        let rest: String = c[end + 1..].iter().collect();
        let n = if rest.is_empty() { "1".to_string() } else { bare(rest.strip_prefix('^')?).to_string() };
        if !plain(&n) {
            return None;
        }
        lengths.push(if n == "1" { length } else { format!("{length}^({n})") });
        dims.push(n);
    }
    let dim = match dims.iter().map(|d| d.parse::<usize>().ok()).sum::<Option<usize>>() {
        Some(n) => n.to_string(),
        None => dims.iter().map(|d| format!("({d})")).collect::<Vec<_>>().join("+"),
    };
    Some(Body { dim, text: format!("({})", lengths.join("*")), note: "直積の体積は、辺の長さの積".into(), radius: None })
}

const HEADS: [&str; 10] = ["{vol}", "{Vol}", "{volume}", "vol", "Vol", "{area}", "{Area}", "mu", "{lambda}", "abs"];

/// 字の位置 `at` から始まる命令なら、終わりの位置と置き換える図形
fn command(c: &[char], at: usize, page: &Page) -> Option<(usize, Body)> {
    let head = HEADS.iter().find(|h| c[at..].starts_with(&h.chars().collect::<Vec<_>>()))?;
    if at > 0 && (c[at - 1].is_alphabetic() || matches!(c[at - 1], '_' | '@')) {
        return None;
    }
    let name = head.trim_matches(['{', '}']);
    if name != "abs" && !page.open(name) {
        return None;
    }
    let mut k = at + head.chars().count();
    let mut size = None;
    if c.get(k) == Some(&'_') {
        let end = if c.get(k + 1) == Some(&'(') { matching(c, k + 1)? + 1 } else { (k + 1..c.len()).find(|j| !c[*j].is_ascii_alphanumeric()).unwrap_or(c.len()) };
        size = Some(bare(&c[k + 1..end].iter().collect::<String>()).to_string());
        k = end;
    }
    while c.get(k) == Some(&' ') {
        k += 1;
    }
    if c.get(k) != Some(&'(') {
        return None;
    }
    let close = matching(c, k)?;
    let inner: String = c[k + 1..close].iter().collect();
    let volume = name.eq_ignore_ascii_case("vol") || name == "volume";
    // area・volume は、集合の測度の命令（views/measure.rs）。球面・立方体の記号だけをここで
    let taken = matches!(name, "area" | "volume") && !squeezed(&inner).contains('^') || name == "area" && !squeezed(&inner).contains("S^");
    if taken || matches!(name, "area" | "volume") && squeezed(&inner).contains('⦃') {
        return None;
    }
    let Some(body) = page.body(&inner, 4) else {
        // ほかの集合は、測度 μ の道に
        let t = squeezed(&inner);
        let named = page.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| squeezed(h) == t && r.contains('⦃')));
        let measured = name.eq_ignore_ascii_case("vol") && size.is_none() && page.open("mu") && (t.starts_with('⦃') || named);
        return measured.then(|| (close + 1, Body { dim: String::new(), text: format!("mu ({inner})"), note: String::new(), radius: None }));
    };
    let area = name.eq_ignore_ascii_case("area");
    let round = squeezed(&inner).contains('S') && !squeezed(&inner).contains('⦃');
    if size.is_some_and(|s| s != body.dim) || area && body.dim != "2" {
        return None;
    }
    if !volume && !area {
        // λ([0,1]^3) の形は、3 次元までもここで
        let power = name == "lambda" && squeezed(&inner).starts_with('[') && inner.contains('^');
        let measured = (power || number(&body.dim).is_none_or(|n| n > 3)) && !round;
        // |B⁴| は、集合の記号のときだけ（|r| などの数でなく）
        let named = name != "abs" || squeezed(&inner).contains('^') && !squeezed(&inner).starts_with('[') && !squeezed(&inner).starts_with('⦃');
        if !measured || !named {
            return None;
        }
    }
    Some((close + 1, body))
}

/// 積分の書き方 `@intset((x),@norm(x)<=1; {d_x})(1)`・`@boxint(x;-∞;∞;4)(@indicator(@cases(1,@norm(x)<=1;0)))` の、終わりの位置と図形
fn integral(c: &[char], at: usize, page: &Page, given: Option<&str>) -> Option<(usize, Body)> {
    let rest: String = c[at..].iter().collect();
    let open = c[at..].iter().position(|c| *c == '(')? + at;
    let close = matching(c, open)?;
    let end = matching(c, close + 1).filter(|_| c.get(close + 1) == Some(&'('))?;
    let head: String = c[open + 1..close].iter().collect();
    let body: String = squeezed(&c[close + 2..end].iter().collect::<String>());
    if rest.starts_with("@intset(") {
        if bare(&body) != "1" {
            return None;
        }
        let (over, form) = head.rsplit_once(';')?;
        let parts: Vec<String> = split_args(over)?.into_iter().map(|p| squeezed(&p.text)).collect();
        let (points, conds) = parts.split_first()?;
        let form = squeezed(form);
        // ∫_{B⁴} dx
        if let [one] = conds {
            if let Some((left, set)) = one.split_once('∈').filter(|(l, _)| l.starts_with('(')) {
                let b = page.body(set, 4).filter(|b| number(&b.dim).is_none_or(|n| n > 3) && form.starts_with("{d_") && !form.contains(','))?;
                let _ = left;
                return (!set.contains('S')).then_some((end + 1, b));
            }
        }
        let point = bare(points).to_string();
        if form != format!("{{d_{point}}}") {
            return None;
        }
        let mut n = given.map(str::to_string);
        let mut left: Vec<&String> = conds.iter().collect();
        if let Some(k) = left.iter().position(|p| p.starts_with(&format!("{point}∈"))) {
            n = Some(dimension(left.remove(k).split_once('∈')?.1)?);
        }
        let [cond] = left.as_slice() else { return None };
        // 成分を全部書いた和なら、次元はその数
        let n = n.or_else(|| {
            let (sum, _) = split_relation(cond)?;
            let k = split_outside(&sum, '+')?.len();
            sum.starts_with(&format!("{point}_1^")).then(|| k.to_string())
        })?;
        let b = page.inside(cond, &point, &[], &n).filter(|b| number(&b.dim).is_none_or(|n| n > 3))?;
        return Some((end + 1, b));
    }
    if rest.starts_with("@boxint(") {
        let args: Vec<String> = squeezed(&head).split(';').map(str::to_string).collect();
        let [point, lo, hi, n] = args.as_slice() else { return None };
        let cond = body.strip_prefix("@indicator(@cases(1,")?.strip_suffix(";0))")?;
        return ((lo.as_str(), hi.as_str()) == ("-∞", "∞")).then(|| page.inside(cond, point, &[], n)).flatten().map(|b| (end + 1, b));
    }
    None
}

/// 1 行を書き直す
fn rewritten(line: &str, page: &Page) -> Option<(String, Vec<String>)> {
    if !HEADS.iter().any(|h| line.contains(h)) && !line.contains("@intset(") && !line.contains("@boxint(") {
        return None;
    }
    // 行の後ろの宣言 `, x∈ℝ^(4)` は、積分の文字の次元
    let mut text = line.to_string();
    let mut given = None;
    if line.contains("@intset(") {
        if let Some(parts) = split_args(line).filter(|p| p.len() == 2) {
            if let Some(n) = parts[1].text.split_once('∈').and_then(|(_, s)| dimension(s)) {
                given = Some(n);
                text = parts[0].text.clone();
            }
        }
    }
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut notes, mut k, mut hit) = (String::new(), Vec::new(), 0, false);
    let mut radii: Vec<String> = Vec::new();
    while k < c.len() {
        let found = if c[k] == '@' { integral(&c, k, page, given.as_deref()) } else { command(&c, k, page) };
        match found {
            Some((end, b)) => {
                out.push_str(&b.text);
                if !b.note.is_empty() && !notes.contains(&b.note) {
                    notes.push(b.note);
                }
                if let Some(r) = b.radius.filter(|r| r.chars().count() == 1 && r.chars().all(char::is_alphabetic) && page.open(r) && !radii.contains(r)) {
                    radii.push(r);
                }
                k = end;
                hit = true;
            }
            None => {
                out.push(c[k]);
                k += 1;
            }
        }
    }
    // 半径の文字は正の数（等式の行。範囲を書いた行は、そのまま）
    if hit && out.contains('=') && left_name(line).is_none_or(|_| page.claims(line)) && !out.contains([',', '<', '>', '≤', '≥', '⇒', '∈']) {
        for r in radii {
            out.push_str(&format!(",{r}>0"));
        }
    }
    hit.then_some((out, notes))
}

pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let page = Page { lines: src.lines().collect(), params };
    let mut changed = false;
    let out: Vec<String> = src
        .lines()
        .map(|l| match rewritten(l, &page) {
            Some((t, _)) => {
                changed = true;
                t
            }
            None => l.to_string(),
        })
        .collect();
    for (k, r) in rows.iter_mut().enumerate() {
        if let Some((t, notes)) = rewritten(r, &page) {
            *r = t;
            changed = true;
            if k == 0 {
                notes.into_iter().for_each(super::inline::tell);
            }
        }
    }
    changed.then(|| out.join("\n"))
}
