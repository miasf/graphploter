//! 剰余類の群の間の写像 $f:\mathbb Z\to\mathbb Z/n\mathbb Z$・$f:\mathbb Z/m\mathbb Z\to\mathbb Z/n\mathbb Z$ の値・核・像・逆像を使う行を、代表元の文に。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $f:\mathbb Z\to\mathbb Z/4\mathbb Z,\ f(n)=\bar n$ の下の $f(5)=\bar1$ | $5-1\equiv0\pmod4$ |
//! | $\forall a,b\in\mathbb Z\ f(a+b)=f(a)+f(b)$ | $\forall a,b\in\mathbb Z\ (a+b)-(a+b)\equiv0\pmod4$ |
//! | $\ker f$（定義域が $\mathbb Z$） | $\{n\in\mathbb Z\mid n\bmod4=0\}$ |
//! | $\ker f$（定義域が $\mathbb Z/6\mathbb Z$、$f(x)=2x$） | $\{x\in\{0,\dots,5\}\mid 2x\bmod6=0\}$ |
//! | $\mathrm{Im}f$・$f(\mathbb Z)$・$f(\mathbb Z/6\mathbb Z)$ | $\{2x\bmod6\mid x\in\{0,\dots,5\}\}$ |
//! | $f^{-1}(\{0,1\})$ | $\{n\in\mathbb Z\mid n\bmod4=0\lor(n-1)\bmod4=0\}$ |
//!
//! 整数の間の写像 $f:\mathbb Z\to\mathbb Z,\ f(n)=3n$（と、$f(n)=3n$ の行）の $f(\mathbb Z)$・$\mathrm{Im}f$・$\ker f$ は、集合 $\{3n\mid n\in\mathbb Z\}$・$\{n\in\mathbb Z\mid3n=0\}$ に開く。
//!
//! - 写像は、代表元の取り方によらないもの（$f(x+m)\equiv f(x)\pmod n$）で、整数の係数の多項式だけを受ける
//! - 類は $\bar k$・$[k]$・$k$ のどれで書いてもよい。写像の値の入った等号は、行き先の中の等号。$\mathbb Z/m\mathbb Z$ を動く文字だけの等号は、その中の等号
//! - 法の合わない式（$f(x)=x$ の両辺が別の群、など）の行には手を出さない

use fieldnum::trees::CollectTree as _;
use crate::exact::num::{as_int, Rat};
use crate::views::set_of_sets::{bare, braced, matching, outside, split};

/// 並べる元の数
const MOST: u32 = 400;
/// 論理のつなぎ
const LOGIC: [char; 4] = ['∧', '∨', '⇒', '⇔'];
/// 等号・所属・包含・大小・割り切る
const RELATIONS: [char; 18] = ['=', '≠', '∈', '∉', '⊆', '⊂', '⊊', '⊈', '⊄', '⊇', '⊃', '<', '>', '≤', '≥', '∣', '≅', '∤'];

pub(crate) const NOTE: &str = "類は代表元の整数で書き、写像の値の等号は、行き先の ℤ/nℤ の中の等号として読みました";

struct Map {
    name: String,
    /// 定義域 $\mathbb Z/m\mathbb Z$ の m。$\mathbb Z$ なら None
    from: Option<u32>,
    to: u32,
    var: String,
    rule: String,
}

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `ℤ/6ℤ`・`ℤ/(6)ℤ`、または行 $G=\mathbb Z/6\mathbb Z$ の名前
fn cyclic(text: &str, names: &[(String, u32)]) -> Option<u32> {
    let t = tight(bare(text));
    if let Some(n) = names.iter().find(|n| n.0 == t) {
        return Some(n.1);
    }
    // 有限体 𝔽_p は ℤ/pℤ と同じ（p は素数。𝔽_4 などは別のもの）
    if let Some(p) = t.strip_prefix("{vec_F}_").or_else(|| t.strip_prefix("𝔽_")) {
        let p: u32 = p.strip_prefix('(').and_then(|i| i.strip_suffix(')')).unwrap_or(p).parse().ok()?;
        return Some(p).filter(|p| (2..=MOST).contains(p) && (2..*p).take_while(|d| d * d <= *p).all(|d| p % d != 0));
    }
    let inner = t.strip_prefix("ℤ/")?.strip_suffix('ℤ')?;
    let inner = inner.strip_prefix('(').and_then(|i| i.strip_suffix(')')).unwrap_or(inner);
    inner.parse().ok().filter(|m| (1..=MOST).contains(m))
}

/// 類の印 `[3]`・`@gauss(3)`・`conj(n)`・`n+4ℤ` を外す
fn unmarked(text: &str, to: Option<u32>) -> String {
    let mut out = text.trim().to_string();
    if let Some(n) = to {
        let t = tight(&out);
        if let Some(rest) = t.strip_suffix(&format!("+{n}ℤ")).filter(|r| !r.is_empty()) {
            out = rest.to_string();
        }
    }
    for head in ["@gauss(", "conj("] {
        while let Some(k) = out.find(head) {
            out.replace_range(k..k + head.len(), "(");
        }
    }
    let mut from = 0;
    while let Some(k) = out[from..].find('[').map(|k| k + from) {
        let Some(end) = matching(&out[k..]).map(|e| e + k) else { break };
        if out[end..].starts_with(']') && split(&out[k + 1..end], |c| c == ',').len() == 1 {
            out.replace_range(end..=end, ")");
            out.replace_range(k..=k, "(");
        }
        from = k + 1;
    }
    out
}

/// 整数・文字・`+ - * ^ ( )` だけの式か（べきは、非負の整数だけ）
fn whole(text: &str) -> bool {
    let t = tight(text);
    let plain = t.chars().all(|c| c.is_alphanumeric() && !matches!(c, 'ℤ' | 'ℕ' | 'ℝ' | 'ℚ' | 'ℂ') || matches!(c, '+' | '-' | '*' | '·' | '^' | '(' | ')'));
    let power = |p: &str| {
        let p = p.strip_prefix('(').and_then(|r| r.split_once(')')).map_or_else(|| p.chars().take_while(char::is_ascii_digit).collect(), |r| r.0.to_string());
        !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
    };
    plain && !t.is_empty() && t.split('^').skip(1).all(power)
}

/// 直積 $\mathbb F_5^2$・$\mathbb Z/5\mathbb Z\times\mathbb Z/5\mathbb Z$ の因子の法
fn product(text: &str, names: &[(String, u32)]) -> Option<Vec<u32>> {
    let t = bare(text);
    if let Some((base, k)) = t.strip_suffix(')').and_then(|r| r.rsplit_once("^(")) {
        let k: usize = k.trim().parse().ok().filter(|k| (2..=4).contains(k))?;
        return Some(vec![cyclic(base, names)?; k]);
    }
    let parts = split(t, |c| c == '×');
    (parts.len() > 1).then(|| parts.iter().map(|p| cyclic(p, names)).collect::<Option<Vec<_>>>()).flatten()
}

/// 組 `(x,y)` の成分
fn tuple(text: &str) -> Option<Vec<&str>> {
    let t = text.trim();
    let inner = t.strip_prefix('(')?.strip_suffix(')').filter(|_| matching(t) == Some(t.len() - 1))?;
    Some(split(inner, |c| c == ',')).filter(|v| v.len() > 1)
}

fn letter(t: &str) -> Option<&str> {
    let t = t.trim();
    (t.chars().count() == 1 && t.chars().all(|c| c.is_alphabetic() && !matches!(c, 'ℤ' | 'ℕ' | 'ℝ' | 'ℚ' | 'ℂ'))).then_some(t)
}

/// 写像の名前: 1 字か、ギリシャ文字 `phi`・`{varphi}`
fn map_name(t: &str) -> Option<&str> {
    let t = t.trim();
    let word = t.strip_prefix('{').and_then(|r| r.strip_suffix('}')).unwrap_or(t);
    (letter(t).is_some() || word.len() > 2 && word.bytes().all(|b| b.is_ascii_lowercase())).then_some(t)
}

/// 宣言の行 `@arrow f=⦃(n,y)∣((n,y)∈A×B)∧(y=式)⦄` の、名前・A・B・文字・式
fn arrow(line: &str) -> Option<[String; 5]> {
    let (f, set) = line.trim().strip_prefix("@arrow")?.split_once('=')?;
    let [head, cond] = split(braced(set.trim())?, |c| c == '∣')[..] else { return None };
    let [v, _] = split(bare(head).strip_prefix('(')?.strip_suffix(')')?, |c| c == ',')[..] else { return None };
    let [over, value] = split(cond, |c| c == '∧')[..] else { return None };
    let [a, b] = split(bare(over).split_once('∈')?.1, |c| c == '×')[..] else { return None };
    Some([f.trim().into(), a.into(), b.into(), v.into(), bare(value).split_once('=')?.1.trim().into()])
}

/// 整数の間の写像
struct Whole {
    name: String,
    /// 定義域 `ℤ`・`ℕ`。`f(n)=3n` の行だけなら None
    over: Option<String>,
    var: String,
    rule: String,
}

fn between_integers(line: &str) -> Option<Whole> {
    let numbers = |t: &str| matches!(tight(bare(t)).as_str(), "ℤ" | "ℕ" | "ℝ" | "ℚ");
    let (name, over, var, rule) = match arrow(line) {
        Some([f, a, b, v, r]) => (f, Some(tight(bare(&a))).filter(|a| matches!(a.as_str(), "ℤ" | "ℕ") && numbers(&b)), v, r),
        None => {
            let (head, args) = crate::parser::definition_head(line)?;
            let [v] = args.as_slice() else { return None };
            (head.to_string(), None, v.to_string(), line.split_once('=')?.1.trim().to_string())
        }
    };
    let ours = map_name(&name).is_some() && letter(&var).is_some() && whole(&rule) && rule.chars().all(|c| !c.is_alphabetic() || c.to_string() == var) && rule.contains(&var);
    (ours && (over.is_some() || !line.starts_with('@'))).then_some(Whole { name, over, var, rule })
}

/// 集合の関係の行の中の、整数の間の写像の像・核を、集合に
fn integer_sets(line: &str, maps: &[Whole]) -> Option<String> {
    let own = ["@ker", "@forall(", "@exists(", "@unique("].iter().any(|h| line.starts_with(h));
    let related = own && !line.starts_with("@ker") || !outside(line, |c| matches!(c, '=' | '≠' | '⊆' | '⊂' | '⊊' | '⊇' | '⊃' | '⊈' | '∈' | '∉')).is_empty();
    if maps.is_empty() || line.starts_with('@') && !own || !related {
        return None;
    }
    let mut now = line.to_string();
    for Whole { name, over, var, rule } in maps {
        // 集合の条件 {n∈ℤ∣f(n)=0} の中の値は、式に
        if over.is_some() && line.contains('∣') {
            while let Some((at, open)) = called(&now, name) {
                let Some(end) = matching(&now[open..]).map(|e| e + open) else { break };
                let arg = now[open + 1..end].to_string();
                if !whole(&arg) {
                    break;
                }
                now.replace_range(at..=end, &format!("({})", rule.replace(var.as_str(), &format!("({arg})"))));
            }
        }
        for set in ["ℤ", "ℕ"].iter().filter(|s| over.as_deref().is_none_or(|o| o == **s)) {
            let image = format!("⦃{rule}∣{var}∈{set}⦄");
            let call = format!("{name}({set})");
            let mut from = 0;
            while let Some(k) = now[from..].find(&call).map(|k| k + from) {
                from = k + call.len();
                if !now[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@' | '{' | '\'' | ')')) {
                    now.replace_range(k..from, &image);
                    from = k + image.len();
                }
            }
            if over.is_some() {
                now = replaced(&now, &["@ker"], name, &format!("⦃{var}∣({var}∈{set})∧({rule}=0)⦄"));
                now = replaced(&now, &["Im", "{Im}", "{im}", "@im"], name, &image);
            }
        }
    }
    (now != line).then(|| zero_set(&now))
}

/// 呼び出し `f(` の、頭と開き括弧の位置（像 `f(ℤ)` は除く）
fn called(text: &str, name: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(k) = text[from..].find(&format!("{name}(")).map(|k| k + from) {
        let open = k + name.len();
        let free = !text[..k].ends_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '@' | '{'));
        if free && !text[open + 1..].starts_with(['ℤ', 'ℕ', 'ℝ', '⦃', '[']) {
            return Some((k, open));
        }
        from = open;
    }
    None
}

/// 集合の相手の `{0}` は、小数部分の記号でなく、集合 $\{0\}$
fn zero_set(line: &str) -> String {
    let mut out = line.to_string();
    while let Some(k) = out.find("@fracpart(") {
        let open = k + "@fracpart".len();
        let Some(end) = matching(&out[open..]).map(|e| e + open) else { break };
        out.replace_range(end..=end, "⦄");
        out.replace_range(k..=open, "⦃");
    }
    out
}

/// 宣言 `f:ℤ→ℤ/4ℤ` と別の行の式 `f(n)=…`。有限の群の間の写像は、前からある群の道（`groups`）が読む
fn apart(f: &str, a: &str, b: &str, lines: &[&str]) -> Option<(String, String, String, String, String)> {
    let rule = lines.iter().filter(|_| tight(bare(a)) == "ℤ").find_map(|l| {
        let (l, r) = l.split_once('=')?;
        let v = l.trim().strip_prefix(f.trim())?.trim().strip_prefix('(')?.strip_suffix(')')?;
        Some((v.to_string(), r.to_string()))
    })?;
    Some((f.trim().into(), a.trim().into(), b.trim().into(), rule.0, rule.1))
}

/// 宣言の行。`f:ℤ→ℤ/4ℤ` と `f(n)=…` が別の行のときは、`rules` から値の式を探す
fn declared(line: &str, lines: &[&str], names: &[(String, u32)]) -> Option<Map> {
    let line = line.trim();
    let (name, from, to, var, rule): (String, String, String, String, String) = if let Some(inner) = ["@quotmap(", "@spacemap("].iter().find_map(|h| line.strip_prefix(h)).and_then(|l| l.strip_suffix(')')) {
        let [f, a, b, v, r] = split(inner, |c| c == ';')[..] else { return None };
        (f.into(), a.into(), b.into(), v.into(), r.into())
    } else if let Some(inner) = line.strip_prefix("@groupmap(").and_then(|l| l.strip_suffix(')')) {
        let [f, a, rest] = split(inner, |c| c == ';')[..] else { return None };
        match split(rest, |c| c == ',')[..] {
            [b, def] => {
                let (l, r) = def.split_once('=')?;
                let l = l.trim().strip_prefix(f)?.trim();
                (f.into(), a.into(), b.into(), l.strip_prefix('(')?.strip_suffix(')')?.into(), r.into())
            }
            _ => apart(f, a, rest, lines)?,
        }
    } else if line.starts_with("@arrow") {
        arrow(line)?.into()
    } else {
        let (f, sides) = line.split_once(':')?;
        let (a, b) = sides.split_once('→')?;
        apart(f, a, b, lines)?
    };
    map_name(&name)?;
    let to = cyclic(&to, names)?;
    let from = if tight(bare(&from)) == "ℤ" { None } else { Some(cyclic(&from, names)?) };
    let var = letter(bare(&unmarked(&var, None)))?.to_string();
    let rule = unmarked(&rule, Some(to));
    let used = |c: char| !c.is_alphabetic() || c.to_string() == var;
    if !whole(&rule) || !rule.chars().all(used) {
        return None;
    }
    // 整数の値の式で、代表元によらないこと
    let e = crate::parser::parse(&rule).ok()?;
    let at = |k: u32| crate::judge::rational(&e.substitute(&|v| (v == var).then(|| crate::parser::Expr::Num(f64::from(k))))).filter(|r| as_int(r).is_some());
    let modulus = Rat::from(to);
    let same = |k: u32, m: u32| Some(as_int(&((at(k + m)? - at(k)?) / &modulus)).is_some());
    let period = from.unwrap_or(to);
    (0..period.max(to)).all(|k| same(k, period) == Some(true)).then_some(Map { name, from, to, var, rule })
}

/// `heads` のどれかの後に写像の名前 `f` か `(f)` があれば、`new` に
fn replaced(line: &str, heads: &[&str], f: &str, new: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    'all: while let Some(c) = rest.chars().next() {
        let free = !out.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '@' | '_' | '{'));
        for h in heads.iter().filter(|_| free) {
            let Some(after) = rest.strip_prefix(h) else { continue };
            let spaced = after.starts_with(' ') || h.ends_with('}');
            let t = after.trim_start();
            let alone = |r: &&str| spaced && !r.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '(' | '^'));
            if let Some(next) = t.strip_prefix(&format!("({f})")).or_else(|| t.strip_prefix(f).filter(alone)) {
                out.push_str(new);
                rest = next;
                continue 'all;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// 類を動く文字と、その法（整数を動く文字は 0）
type Env = Vec<(String, u32)>;

struct Page {
    maps: Vec<Map>,
    names: Vec<(String, u32)>,
    /// スライダー（類の計算に使える、整数の値の名前）
    sliders: Vec<String>,
}

impl Page {
    fn read(src: &str, params: &crate::eval::Params) -> Page {
        let lines: Vec<&str> = src.lines().collect();
        let names: Vec<(String, u32)> = lines.iter().filter_map(|l| l.split_once('=')).filter_map(|(a, b)| Some((tight(a), cyclic(b, &[])?))).filter(|n| n.0.chars().all(char::is_alphanumeric)).collect();
        let sliders = params.iter().filter(|(_, v)| v.im == 0.0 && v.re.fract() == 0.0).map(|(n, _)| n.clone()).collect();
        let mut maps: Vec<Map> = Vec::new();
        for l in &lines {
            if let Some(m) = declared(l, &lines, &names) {
                if !maps.iter().any(|k| k.name == m.name) {
                    maps.push(m);
                }
            }
        }
        Page { maps, names, sliders }
    }

    fn map(&self, name: &str) -> Option<&Map> {
        self.maps.iter().find(|m| m.name == name)
    }

    /// 写像 `f` の呼び出し `f(`（前に文字が続かない）の、写像と、開き括弧の位置
    fn call(&self, text: &str) -> Option<(usize, usize, &Map)> {
        text.char_indices().find_map(|(at, _)| {
            let m = self.maps.iter().find(|m| text[at..].starts_with(m.name.as_str()))?;
            let rest = &text[at + m.name.len()..];
            let open = at + m.name.len() + (rest.len() - rest.trim_start().len());
            let ahead = text[..at].chars().rev().take_while(char::is_ascii_alphabetic).count();
            // 1 字の名前は、係数の文字 1 つのすぐ後ろでもよい（af(x)）
            let apart = !text[..at].ends_with(['_', '@', '{', 'ǀ']) && (ahead == 0 || ahead == 1 && letter(&m.name).is_some());
            (text[open..].starts_with('(') && apart).then_some((at, open, m))
        })
    }

    /// 写像の値を、代表元の式に開く。返すのは式と、値の法（写像が無ければ None）
    fn opened(&self, text: &str, env: &Env) -> Option<(String, Option<u32>)> {
        let mut now = text.to_string();
        let mut to: Option<u32> = None;
        for _ in 0..64 {
            let Some((at, open, m)) = self.call(&now) else { break };
            let end = open + matching(&now[open..])?;
            let (arg, inner) = self.opened(&now[open + 1..end], env)?;
            match (inner, m.from) {
                (Some(a), Some(b)) if a % b == 0 => {}
                (Some(_), _) => return None,
                (None, _) => self.plain(&arg, m.from, env).then_some(())?,
            }
            // 開いた値は、あとの確かめで写像の呼び出しと見ないように、すぐ式に
            let arg = unmarked(&arg, m.from);
            let value: String = m.rule.chars().map(|c| if c.to_string() == m.var { format!("({arg})") } else { c.to_string() }).collect();
            to = match to {
                Some(n) if n != m.to => return None,
                _ => Some(m.to),
            };
            now.replace_range(at..=end, &format!("⟪{value}⟫"));
        }
        // 呼び出しの外に残る文字
        if let Some(n) = to {
            let mut rest = String::new();
            let mut depth = 0;
            for c in now.chars() {
                match c {
                    '⟪' => depth += 1,
                    '⟫' => {
                        depth -= 1;
                        rest.push('0');
                    }
                    c if depth == 0 => rest.push(c),
                    _ => {}
                }
            }
            if !self.plain(&rest, Some(n), env) {
                return None;
            }
        }
        Some((now.replace('⟪', "(").replace('⟫', ")"), to))
    }

    /// 法 `n`（ℤ なら None）の中で計算できる式か: 整数と、整数か、法が `n` の倍数の類を動く文字だけ
    fn plain(&self, text: &str, n: Option<u32>, env: &Env) -> bool {
        let t = unmarked(text, n);
        let letters = |c: char| {
            let v = c.to_string();
            match env.iter().rev().find(|e| e.0 == v) {
                Some((_, 0)) => true,
                Some((_, m)) => n.is_some_and(|n| m % n == 0),
                None => self.sliders.contains(&v),
            }
        };
        whole(&t) && t.chars().filter(|c| c.is_alphabetic()).all(letters)
    }

    /// 代表元の全部
    fn list(n: u32) -> String {
        format!("⦃{}⦄", (0..n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
    }

    /// 並べた類 `⦃[0],conj(2)⦄` を、法 `n` の代表元に
    fn listed(set: &str, n: u32) -> Option<String> {
        let inner = braced(bare(set)).filter(|i| !i.contains('∣'))?;
        let one = |e: &str| {
            let v = crate::judge::rational(&crate::parser::parse(&unmarked(e, Some(n))).ok()?)?;
            let v: i64 = as_int(&v)?.to_string().parse().ok()?;
            Some(v.rem_euclid(i64::from(n)).to_string())
        };
        let items = split(inner, |c| c == ',').into_iter().map(|e| match tuple(e) {
            Some(v) => Some(format!("({})", v.into_iter().map(one).collect::<Option<Vec<_>>>()?.join(","))),
            None => one(e),
        });
        let mut items = items.collect::<Option<Vec<_>>>()?;
        let mut seen = std::collections::BTreeSet::new();
        items.retain(|i| seen.insert(i.clone()));
        Some(format!("⦃{}⦄", items.join(",")))
    }

    /// 写像の核・像・逆像の文。返すのは集合の文と、元の法（ℤ の部分集合なら 0）
    fn set(&self, text: &str) -> Option<(String, u32)> {
        let t = bare(text);
        if let Some(n) = cyclic(t, &self.names) {
            return Some((Self::list(n), n));
        }
        for m in &self.maps {
            let Map { name, from, to, var, rule } = m;
            let over = from.map_or("ℤ".to_string(), |n| format!("(ℤ∩[0,{}])", n - 1));
            let mark = "\u{1}";
            if replaced(t, &["@ker"], name, mark) == mark {
                return Some((format!("⦃{var}∣({var}∈{over})∧(mod({rule},{to})=0)⦄"), from.unwrap_or(0)));
            }
            let image = |set: &str| (format!("⦃mod({rule},{to})∣{var}∈{set}⦄"), *to);
            let all = Self::list(from.unwrap_or(*to));
            if replaced(t, &["Im", "{Im}", "{im}", "@im"], name, mark) == mark {
                return Some(image(&all));
            }
            let Some(rest) = t.strip_prefix(name.as_str()).map(str::trim_start) else { continue };
            let back = rest.strip_prefix("^(-1)").map(str::trim_start);
            let inner = back.unwrap_or(rest);
            if !inner.starts_with(['(', '[']) || matching(inner) != Some(inner.len() - 1) {
                continue;
            }
            let inner = bare(&inner[1..inner.len() - 1]);
            if back.is_some() {
                let one = format!("⦃{inner}⦄");
                let items = Self::listed(if braced(inner).is_some() { inner } else { &one }, *to)?;
                let each: Vec<String> = split(braced(&items)?, |c| c == ',').iter().map(|k| format!("mod({rule}-{k},{to})=0")).collect();
                return Some((format!("⦃{var}∣({var}∈{over})∧({})⦄", each.join("∨")), from.unwrap_or(0)));
            }
            let whole_side = tight(inner) == "ℤ" && from.is_none() || from.is_some() && cyclic(inner, &self.names) == *from;
            if whole_side {
                return Some(image(&all));
            }
            if let (Some(n), Some(_)) = (from, braced(inner)) {
                return Some(image(&Self::listed(inner, *n)?));
            }
        }
        // 核・像どうしの演算
        let ops = outside(t, |c| matches!(c, '∩' | '∪' | '∖'));
        if ops.is_empty() {
            return None;
        }
        let parts: Vec<&str> = split(t, |c| matches!(c, '∩' | '∪' | '∖'));
        let n = parts.iter().find_map(|p| self.set(p))?.1;
        let mut out = String::new();
        for (k, p) in parts.iter().enumerate() {
            if k > 0 {
                out.push(ops[k - 1].1);
            }
            match self.set(p) {
                Some((s, m)) if m == n => out += &s,
                Some(_) => return None,
                None if n > 0 => out += &Self::listed(p, n)?,
                None => out += p,
            }
        }
        Some((format!("({out})"), n))
    }

    /// 個数 `abs(@ker f)`・`{count}(…)` の中の集合
    fn sized(&self, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some((at, h)) = ["abs(", "{count}(", "{count} ("].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
            let open = at + h.len() - 1;
            let Some(end) = matching(&rest[open..]).map(|e| e + open) else { break };
            match self.set(&rest[open + 1..end]).or_else(|| self.builder(&rest[open + 1..end], &Vec::new())) {
                Some((s, _)) => out += &format!("{}abs({s})", &rest[..at]),
                None => out += &rest[..=end],
            }
            rest = &rest[end + 1..];
        }
        out + rest
    }

    /// 文を、代表元の文に。読めない所があれば None（行に手を出さない）
    fn statement(&self, text: &str, env: &Env) -> Option<String> {
        let t = text.trim();
        for q in ["@forall(", "@exists(", "@unique("] {
            let Some(rest) = t.strip_prefix(q) else { continue };
            let end = matching(&t[q.len() - 1..])? + q.len() - 1;
            let head = &rest[..end - q.len()];
            // 範囲を略した $\exists b\ b^2=a$ の b は、a と同じ ℤ/nℤ の元（剰余類の文字がどれも同じ法のとき）
            let same = env.iter().map(|e| e.1).next().filter(|n| *n > 0 && env.iter().all(|e| e.1 == *n) && !head.contains(','));
            let whole = same.map(|n| format!("{}∈ℤ/{n}ℤ", head.trim()));
            let (v, over) = head.split_once('∈').or_else(|| whole.as_deref().and_then(|w| w.split_once('∈')))?;
            if let (Some(v), Some(n)) = (tuple(v), product(over, &self.names)) {
                (v.len() == n.len()).then_some(())?;
                let mut inside = env.clone();
                inside.extend(v.iter().zip(&n).map(|(v, n)| (v.trim().to_string(), *n)));
                let heads: String = v.iter().zip(&n).map(|(v, n)| format!("{q}{}∈{}) ", v.trim(), Self::list(*n))).collect();
                return Some(format!("{heads}{}", self.statement(&t[end + 1..], &inside)?));
            }
            let (n, over) = match self.set(over) {
                Some((s, n)) => (n, s),
                None => (0, over.trim().to_string()),
            };
            if n == 0 && !(tight(&over).starts_with(['ℤ', 'ℕ']) || tight(&over).starts_with("(ℤ") || over.starts_with('⦃')) {
                return None;
            }
            let mut inside = env.clone();
            inside.extend(split(v, |c| c == ',').iter().map(|v| (v.to_string(), n)));
            let after = self.statement(&t[end + 1..], &inside)?;
            return Some(format!("{q}{}∈{over}) {after}", v.trim()));
        }
        if let Some(rest) = t.strip_prefix('¬') {
            let quantified = ["@forall(", "@exists(", "@unique("].iter().any(|q| rest.trim_start().starts_with(q));
            if quantified || outside(rest, |c| LOGIC.contains(&c)).is_empty() {
                return Some(format!("¬({})", self.statement(rest, env)?));
            }
        }
        if let Some((k, c)) = outside(t, |c| LOGIC.contains(&c)).first() {
            return Some(format!("{}{c}{}", self.statement(&t[..*k], env)?, self.statement(&t[k + c.len_utf8()..], env)?));
        }
        if t.starts_with('(') && matching(t) == Some(t.len() - 1) && t.contains(|c| RELATIONS.contains(&c) || LOGIC.contains(&c)) {
            return Some(format!("({})", self.statement(&t[1..t.len() - 1], env)?));
        }
        self.atom(t, env)
    }

    /// 条件で決めた集合 $\{x\in\mathbb F_7\mid x^2=2\}$・$\{(x,y)\in\mathbb F_5^2\mid\dots\}$・$\{f(n)\mid n\in\mathbb Z\}$ の、代表元の文と、元の法（整数なら 0）
    fn builder(&self, text: &str, env: &Env) -> Option<(String, u32)> {
        let sides = split(braced(bare(text))?, |c| c == '∣');
        let [head, cond] = sides.as_slice() else { return None };
        // 並べた条件 `x∈S, x^2=1` の , は「かつ」
        // （`x,y∈S` の並びは、まとめて 1 つの条件）
        let mut parts: Vec<String> = Vec::new();
        for p in split(cond, |c| c == ',') {
            match parts.last_mut() {
                Some(last) if letter(last.rsplit(',').next().unwrap_or_default()).is_some() => *last = format!("{last},{}", p.trim()),
                _ => parts.push(p.trim().to_string()),
            }
        }
        let joined = parts.join("∧");
        let cond = if self.statement_like(cond) && !cond.contains("mod(") { joined.as_str() } else { cond };
        // 条件の v∈ℤ/6ℤ・v∈ℤ・(x,y)∈𝔽_5² で、動く文字の法を決める
        let mut inside = env.clone();
        for p in split(bare(cond), |c| c == '∧') {
            let Some((v, over)) = bare(p).split_once('∈') else { continue };
            if let (Some(v), Some(n)) = (tuple(v), product(over, &self.names)) {
                inside.extend(v.iter().zip(n).map(|(v, n)| (v.trim().to_string(), n)));
            } else {
                for v in split(v, |c| c == ',').into_iter().filter(|v| letter(v).is_some()) {
                    match self.set(over) {
                        Some((_, n)) => inside.push((v.trim().to_string(), n)),
                        None if tight(over).starts_with(['ℤ', 'ℕ']) => inside.push((v.trim().to_string(), 0)),
                        None => {}
                    }
                }
            }
        }
        let cond = if self.statement_like(cond) { self.statement(cond, &inside)? } else { cond.to_string() };
        let of = |t: &str| inside.iter().rev().find(|e| e.0 == t.trim()).map(|e| e.1);
        if let Some(v) = tuple(head) {
            let n = v.iter().find_map(|v| of(v)).filter(|n| v.iter().all(|v| of(v) == Some(*n)))?;
            return Some((format!("⦃{head}∣{cond}⦄"), n));
        }
        let (value, to) = self.opened(head, &inside)?;
        let n = to.or_else(|| of(head)).or_else(|| inside.iter().find(|e| e.1 > 0 && head.contains(e.0.as_str())).map(|e| e.1)).unwrap_or(0);
        let head = if n == 0 || letter(head).is_some() {
            value
        } else {
            self.fits(head, n, &inside).then_some(())?;
            format!("mod({},{n})", unmarked(&value, Some(n)))
        };
        Some((format!("⦃{head}∣{cond}⦄"), n))
    }

    /// 集合の辺。`n` は相手の集合の法
    fn side(&self, text: &str, n: Option<u32>, env: &Env) -> Option<String> {
        if let Some((s, _)) = self.set(text) {
            return Some(s);
        }
        if let Some((s, _)) = self.builder(text, env) {
            return Some(s);
        }
        if braced(bare(text)).is_some_and(|i| i.contains('∣')) {
            return None;
        }
        // 並べた類の集合の和など
        if let (Some(n), Some((k, c))) = (n.filter(|n| *n > 0), outside(text, |c| matches!(c, '∩' | '∪' | '∖')).last()) {
            return Some(format!("{}{c}{}", self.side(&text[..*k], Some(n), env)?, self.side(&text[k + c.len_utf8()..], Some(n), env)?));
        }
        match n {
            // 並べた類か、名前（K = ker f の K など）
            Some(n) if n > 0 => Self::listed(text, n).or_else(|| (tight(text) == "∅" || letter(text).is_some()).then(|| text.trim().to_string())),
            _ => (self.call(text).is_none()).then(|| text.trim().to_string()),
        }
    }

    fn statement_like(&self, t: &str) -> bool {
        t.contains(|c| RELATIONS.contains(&c))
    }

    fn atom(&self, t: &str, env: &Env) -> Option<String> {
        let at = outside(t, |c| RELATIONS.contains(&c));
        if at.is_empty() {
            return self.set(t).or_else(|| self.builder(t, env)).map(|s| s.0).or_else(|| self.call(t).is_none().then(|| self.sized(t)));
        }
        let sides = split(t, |c| RELATIONS.contains(&c));
        // 類の式の法: 写像の値の法か、類を動く文字の法
        let class = |s: &str| -> Option<Option<u32>> {
            let (_, to) = self.opened(s, env)?;
            Some(to.or_else(|| env.iter().find(|e| e.1 > 0 && s.contains(e.0.as_str())).map(|e| e.1)))
        };
        let is_set = |s: &str| self.set(s).is_some() || braced(bare(s)).is_some() || matches!(tight(bare(s)).as_str(), "ℤ" | "ℕ" | "∅");
        let mut out = Vec::new();
        for (k, (_, c)) in at.iter().enumerate() {
            let (a, b) = (sides[k], sides[k + 1]);
            out.push(match c {
                '∈' if tuple(a).is_some() => {
                    let (v, n) = (tuple(a)?, product(b, &self.names)?);
                    (v.len() == n.len()).then_some(())?;
                    let each = v.iter().zip(&n).map(|(v, n)| if letter(v).is_some() { format!("{}∈{}", v.trim(), Self::list(*n)) } else { format!("mod({v},{n})∈{}", Self::list(*n)) });
                    each.collect::<Vec<_>>().join("∧")
                }
                // 並べた文字 x,y∈𝔽_5
                '∈' if split(a, |c| c == ',').len() > 1 => {
                    let n = self.set(b)?;
                    let v = split(a, |c| c == ',');
                    v.iter().all(|v| letter(v).is_some()).then_some(())?;
                    v.iter().map(|v| format!("{v}∈{}", n.0)).collect::<Vec<_>>().join("∧")
                }
                '∈' | '∉' => {
                    let from = class(a)?;
                    let (to, m) = self.set(b).map_or((None, None), |s| (Some(s.0), Some(s.1)));
                    match from {
                        // 類の所属は、代表元で
                        Some(n) => {
                            m.is_none_or(|m| m == n).then_some(())?;
                            let to = to.or_else(|| self.side(b, Some(n), env))?;
                            let (v, _) = self.opened(a, env)?;
                            self.fits(a, n, env).then_some(())?;
                            if letter(&v).is_some() { format!("{v}{c}{to}") } else { format!("mod({},{n}){c}{to}", unmarked(&v, Some(n))) }
                        }
                        None => {
                            let to = to.or_else(|| self.side(b, None, env))?;
                            match m {
                                Some(n) if n > 0 => {
                                    self.plain(a, Some(n), env).then_some(())?;
                                    format!("mod({},{n}){c}{to}", unmarked(a, Some(n)))
                                }
                                _ => format!("{a}{c}{to}"),
                            }
                        }
                    }
                }
                _ if is_set(a) || is_set(b) => {
                    let n = [a, b].iter().find_map(|s| self.set(s).or_else(|| self.builder(s, env))).map(|s| s.1);
                    format!("{}{c}{}", self.side(a, n, env)?, self.side(b, n, env)?)
                }
                '=' | '≠' => match (class(a)?, class(b)?) {
                    (None, None) => format!("{}{c}{}", self.sized(a), self.sized(b)),
                    (Some(p), Some(q)) if p != q => return None,
                    (p, q) => {
                        let n = p.or(q)?;
                        (self.fits(a, n, env) && self.fits(b, n, env)).then_some(())?;
                        let (x, y) = (self.opened(a, env)?.0, self.opened(b, env)?.0);
                        format!("mod(({})-({}),{n}){c}0", unmarked(&x, Some(n)), unmarked(&y, Some(n)))
                    }
                },
                _ if class(a)?.is_none() && class(b)?.is_none() => format!("{}{c}{}", self.sized(a), self.sized(b)),
                _ => return None,
            });
        }
        Some(if out.len() == 1 { out.remove(0) } else { format!("({})", out.join("∧")) })
    }

    /// 辺が、法 `n` の類の式か
    fn fits(&self, side: &str, n: u32, env: &Env) -> bool {
        match self.opened(side, env) {
            Some((_, Some(m))) => m == n,
            Some((t, None)) => self.plain(&t, Some(n), env),
            None => false,
        }
    }

    /// 写像を使わない行の、有限体・直積・個数: $\#\{x\in\mathbb F_7\mid x^3=1\}=3$・$\exists a\in\mathbb F_7\ p(a)=0$（多項式 p の行は `polynomials`）
    fn counted(&self, line: &str, polynomials: &[Whole]) -> Option<String> {
        let field = line.contains("{vec_F}_");
        let ring = line.contains("ℤ/");
        if !field && !ring || line.contains("@gauss(") || line.contains("@residue(") || ["@quotmap(", "@spacemap(", "@groupmap(", "@arrow", "@poly"].iter().any(|h| line.starts_with(h)) || line.contains(['→', '≅', '[', '⟦']) {
            return None;
        }
        // 集合だけの行（図と、点の一覧の札）は、今までの道
        if braced(bare(line)).is_some() || line.split_once('=').is_some_and(|(n, s)| crate::views::set_of_sets::name_of(n).is_some() && braced(bare(s)).is_some()) {
            return None;
        }
        let mut now = line.to_string();
        let mut opened = false;
        for Whole { name, var, rule, .. } in polynomials {
            while let Some((at, open)) = called(&now, name) {
                let end = matching(&now[open..])? + open;
                let arg = now[open + 1..end].to_string();
                whole(&arg).then_some(())?;
                now.replace_range(at..=end, &format!("({})", rule.replace(var.as_str(), &format!("({arg})"))));
                opened = true;
            }
        }
        let pairs = (now.contains(")∈") || now.contains(",y∈")) && (field || now.contains(")^(2)") || now.contains('×'));
        let sets = now.contains('⦃') && (field || now.contains("{count}")) || field && now.contains("abs(");
        if !(field && opened) && !pairs && !sets {
            return None;
        }
        self.statement(&now, &Vec::new()).filter(|t| t != line && !t.contains("{vec_F}_") && !t.contains("ℤ/"))
    }

    /// 写像の宣言か、規則の行 `f(n)=…`
    fn own(&self, line: &str) -> bool {
        let t = line.trim();
        if ["@quotmap(", "@spacemap(", "@groupmap(", "@arrow"].iter().any(|h| t.starts_with(h)) || t.contains('→') {
            return true;
        }
        let rule = |m: &Map| {
            let (left, right) = t.split_once('=')?;
            let v = unmarked(left.trim().strip_prefix(m.name.as_str())?.trim().strip_prefix('(')?.strip_suffix(')')?, None);
            let v = letter(bare(&v))?;
            // f(a)=2 は、a についての条件
            Some(!self.sliders.iter().any(|s| s == v) && (v == m.var || right.contains(v)))
        };
        self.maps.iter().filter_map(rule).any(|own| own)
    }

    /// 商の行の段がまだ読めない宣言（$n\mapsto\bar n$・$f(\bar n)=\bar n$・$G\to G$・宣言と式が別の行）を、`@quotmap(…)` に
    fn declaration(&self, line: &str, lines: &[&str]) -> Option<String> {
        let t = line.trim();
        if t.starts_with("@quotmap(") {
            return None;
        }
        let m = match declared(t, lines, &self.names) {
            Some(_) if t.contains('→') || t.starts_with("@groupmap(") && !t.contains('=') => return None,
            Some(m) => self.map(&m.name)?,
            // f:ℤ→ℤ/4ℤ の行と別に書いた f(n)=…
            None => self.maps.iter().find(|m| {
                let rule = || t.split_once('=')?.0.trim().strip_prefix(m.name.as_str())?.trim().strip_prefix('(')?.strip_suffix(')').and_then(|v| letter(bare(v)).map(|v| v == m.var));
                rule() == Some(true) && lines.iter().any(|l| l.split_once(':').is_some_and(|(f, s)| f.trim() == m.name && s.contains('→')) || l.starts_with(&format!("@groupmap({};", m.name)))
            })?,
        };
        // ℤ/mℤ からの x↦3x は、前からある群の写像の行が読む
        if t.starts_with("@arrow") && m.from.is_some() {
            return None;
        }
        let from = m.from.map_or("ℤ".into(), |n| format!("ℤ/{n}ℤ"));
        Some(format!("@quotmap({};{from};ℤ/{}ℤ;{};{})", m.name, m.to, m.var, m.rule))
    }

    fn rewritten(&self, line: &str) -> Option<String> {
        if self.own(line) || !self.maps.iter().any(|m| line.contains(m.name.as_str())) {
            return None;
        }
        // 合成 (g∘f)(x) は g(f(x))
        let mut now = line.to_string();
        for g in &self.maps {
            for f in &self.maps {
                let head = format!("({}∘{})(", g.name, f.name);
                while let Some(k) = now.find(&head) {
                    let open = k + head.len() - 1;
                    let end = matching(&now[open..])? + open;
                    let arg = now[open + 1..end].to_string();
                    now.replace_range(k..=end, &format!("{}({}({arg}))", g.name, f.name));
                }
            }
        }
        // 値のまだ決まっていない文字は、整数（$f(a)=\bar2$ の a）
        let free: Env = now
            .chars()
            .filter(|c| c.is_ascii_lowercase() && !self.sliders.contains(&c.to_string()) && self.map(&c.to_string()).is_none())
            .map(|c| (c.to_string(), 0))
            .collect_tree()
            .into_iter()
            .collect();
        // 写像を使っていない行（同じ字の別の使い方）には触らない
        let kernels = self.maps.iter().any(|m| replaced(&now, &["@ker", "Im", "{Im}", "{im}", "@im"], &m.name, "\u{1}") != now || now.contains(&format!("{}^(-1)", m.name)));
        if !kernels && self.call(&now).is_none() {
            return None;
        }
        if kernels {
            now = zero_set(&now);
        }
        let read = self.statement(&now, &free).or_else(|| {
            // 文の全体を読めなくても、核・像だけは集合の文に
            let sets = self.maps.iter().filter(|m| m.from.is_some()).fold(now.clone(), |t, m| {
                let of = |h: &str| self.set(&format!("{h} {}", m.name)).map_or(String::new(), |s| s.0);
                replaced(&replaced(&t, &["@ker"], &m.name, &of("@ker")), &["Im", "{Im}", "{im}", "@im"], &m.name, &of("Im"))
            });
            Some(sets).filter(|t| *t != now)
        });
        read.filter(|t| t != line).filter(|t| self.call(t).is_none())
    }
}

/// 剰余類の群の間の写像を使う行を書き直す。写像の行は、この後で商の行の段（`views/quotient/sheet.rs`）が読んで消すので、その前に呼ぶ。
/// 返すのは、書き直した一覧と、これから読む行を書き直したか
pub(crate) fn open(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Option<(String, bool)> {
    let ring = |t: &str| t.contains("ℤ/") || t.contains("{vec_F}_");
    let classes = ring(src) && (src.contains(['→', '@', '⦃']) || src.contains("abs(")) || rows.iter().any(|r| ring(r));
    let sets = src.contains("@arrow") && rows.iter().any(|r| r.contains('∣')) || ["(ℤ)", "(ℕ)", "@ker", "Im"].iter().any(|w| src.contains(w) || rows.iter().any(|r| r.contains(w)));
    if !classes && !sets {
        return None;
    }
    let page = if classes { Page::read(src, params) } else { Page { maps: Vec::new(), names: Vec::new(), sliders: Vec::new() } };
    let whole: Vec<Whole> = src.lines().filter(|_| sets || classes).filter_map(between_integers).filter(|w| page.map(&w.name).is_none()).collect();
    if page.maps.is_empty() && whole.is_empty() && !classes {
        return None;
    }
    let polynomials: Vec<Whole> = src.lines().filter(|_| classes).filter_map(between_integers).filter(|w| w.over.is_none() && page.map(&w.name).is_none()).collect();
    let all: Vec<&str> = src.lines().collect();
    let (mut told, mut changed) = (false, false);
    for r in rows.iter_mut() {
        if let Some(t) = page.declaration(r, &all) {
            *r = t;
            changed = true;
            continue;
        }
        if let Some(t) = page.rewritten(r).or_else(|| page.counted(r, &polynomials)) {
            *r = t;
            told = true;
        } else if let Some(t) = integer_sets(r, &whole) {
            *r = t;
            changed = true;
        }
    }
    changed |= told;
    let lines: Vec<String> = src.lines().map(|l| match page.declaration(l, &all).or_else(|| page.rewritten(l)).or_else(|| page.counted(l, &polynomials)).or_else(|| integer_sets(l, &whole)) {
        Some(t) => {
            changed = true;
            t
        }
        None => l.to_string(),
    }).collect();
    changed.then(|| (lines.join("\n"), told))
}
