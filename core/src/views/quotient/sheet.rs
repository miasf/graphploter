//! 式の一覧を見て読む、商の行（ほかの段より先に、文のまま開く）。
//!
//! | 書き方 | 部品 |
//! |---|---|
//! | $f:\mathbb Z/7\mathbb Z\to\mathbb Z/7\mathbb Z,\ f([a])=[5a]$・$F([x,y])=\sin2\pi x$・$\varphi:\mathbb R\to S^1$ と、その値 $f([3])$ | [`map`]（変わり方の計算は [`change`]） |
//! | $\operatorname{ord}([\frac38])$・$[\frac38]\in\mathbb Z[\frac12]/\mathbb Z$・$8[\frac38]_{\mathbb Q/\mathbb Z}=[0]_{\mathbb Q/\mathbb Z}$ | [`torsion`] |
//! | $\{[\frac{3n}7]\mid n\in\mathbb N\}\subset\mathbb R/\mathbb Z$ と、その個数 | [`torsion`] |
//! | $\mathbb C^\times/(z\sim3z)$・$\mathbb C/(z\sim-z)$ と、その類 | [`plane`] |
//! | $\mathbb{CP}^n$・$[1:i]\in\mathbb{CP}^1$・$\mathbb{CP}^1\cong S^2$ | [`shapes`] |
//! | $(a,b)\sim(c,d)\iff a+d=b+c$・$ps=qr$ の類の計算と、演算の決まり $[(a,b)]\cdot[(c,d)]=[(ac+bd,ad+bc)]$ | [`pairs`] |
//! | $\langle6,10,15\rangle_{\mathbb Z}=\mathbb Z$ | [`spans`] |
//!
//! [`open`] は `generic::install` が、定義の表を作る前に呼ぶ。自分で答える行は `@quot(番号)` に替え、[`row`] が答える（計算は、定義の表が
//! できてから）。数や集合になる行は、今までの道が読む文に書き直す。当てはまらない行は、何もしない

use std::cell::RefCell;
use std::rc::Rc;

use crate::eval::Params;
use crate::scene::Scene;
use crate::views::set_of_sets::{matching, split};
use crate::views::{Row, Settings, Shaped};

mod change;
mod map;
mod named;
mod pairs;
mod picture;
mod plane;
mod shapes;
mod space;
mod spans;
mod torsion;

use space::Space;

const HEAD: &str = "@quot(";

/// 行を読んだ後の計算
type Draw = Rc<dyn Fn(&Row) -> Result<Scene, String>>;

/// 行の答え方
enum Answer {
    /// 今までの道が読む文と、行の注
    Text(String, Vec<String>),
    /// 自分で答える
    Own(Draw),
}

/// 自分で答える行
#[derive(Clone)]
struct Line {
    key: String,
    draw: Draw,
    /// 使った定義とスライダーの名前
    uses: Vec<String>,
    /// 決める名前
    defines: Option<String>,
}

thread_local! {
    static SHOWN: RefCell<Vec<Line>> = const { RefCell::new(Vec::new()) };
    /// 書き直した行の注と、使った名前
    static TOLD: RefCell<(Vec<String>, Vec<String>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// 式の一覧
pub(super) struct Page<'a> {
    params: &'a Params,
    lines: Vec<String>,
    /// 使った名前
    used: RefCell<Vec<String>>,
}

impl Page<'_> {
    fn uses(&self, name: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == name) {
            u.push(name.into());
        }
    }

    /// 文の中のスライダーを、使った名前に
    fn reads(&self, text: &str) {
        let Ok(toks) = crate::parser::tokenize(text) else { return };
        for t in toks {
            if let crate::parser::Tok::Var(v) = t.tok {
                if self.params.contains_key(&v) {
                    self.uses(&v);
                }
            }
        }
    }

    /// 名前つきの商の行 `T=ℝ/ℤ`
    fn named(&self, name: &str) -> Option<Space> {
        let own = crate::expand::set_def_name(name);
        self.lines.iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            (crate::views::set_of_sets::name_of(h)? == own).then(|| Space::read(r)).flatten().filter(Space::divided)
        })
    }

    /// 空間の文か、名前つきの商・関係で割った商
    fn space(&self, text: &str) -> Option<Space> {
        let t = text.trim();
        if let Some(s) = Space::read(t).or_else(|| by_relation(t, self)).or_else(|| by_difference(t, self)) {
            self.reads(t);
            return Some(s);
        }
        let named = crate::views::set_of_sets::name_of(t).filter(|n| !self.params.contains_key(n)).and_then(|n| self.named(&n));
        if named.is_some() {
            self.uses(&crate::expand::set_def_name(t));
        }
        named
    }

    /// 一覧の商の行（名前つきも）の、違うもの
    fn quotients(&self) -> Vec<Space> {
        let mut out: Vec<Space> = Vec::new();
        for l in &self.lines {
            let body = l.split_once('=').filter(|(h, _)| crate::views::set_of_sets::name_of(h).is_some()).map_or(l.as_str(), |p| p.1);
            let Some(s) = Some(body).filter(|b| b.contains('/') || b.contains("ℂP")).and_then(|b| Space::read(b).or_else(|| by_relation(b, self))).filter(Space::divided) else { continue };
            if !out.iter().any(|o| o.label() == s.label()) {
                out.push(s);
            }
        }
        out
    }

    /// 順序でない、記号の関係の行
    fn relations(&self) -> Vec<(String, Vec<String>, Vec<String>, String)> {
        let mut out: Vec<(String, Vec<String>, Vec<String>, String)> = Vec::new();
        for r in self.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)) {
            if !"≼≺≽≻".contains(r.0.as_str()) && !out.iter().any(|o| o.0 == r.0) {
                out.push(r);
            }
        }
        out
    }

    /// 下付きの無い類 $[a]$ の商: 関係の行が無く、一覧の商が 1 つだけのとき
    fn only(&self) -> Option<Space> {
        if !self.relations().is_empty() {
            return None;
        }
        let mut all = self.quotients();
        (all.len() == 1).then(|| all.remove(0))
    }
}

/// 差で決まる関係 $x-y\in\mathbb Z$ で割った `ℝ/∼`（行そのものは、今までの道が読む）
fn by_difference(text: &str, page: &Page) -> Option<Space> {
    let t = space::tidy(text);
    let (left, sign) = space::peel(&t).rsplit_once('/')?;
    let (_, x, y, body) = page.relations().into_iter().find(|r| r.0 == space::peel(sign))?;
    let ([x], [y], "ℝ") = (x.as_slice(), y.as_slice(), left) else { return None };
    let compact: String = body.split_whitespace().collect();
    let l = [format!("{x}-{y}∈"), format!("{y}-{x}∈")].iter().find_map(|h| compact.strip_prefix(h.as_str()).map(String::from))?;
    page.uses(space::peel(sign));
    Space::read(&format!("ℝ/({l})"))
}

/// `ℂ/∼`・`ℂ^(×)/∼`: 割る関係の行から
fn by_relation(text: &str, page: &Page) -> Option<Space> {
    let t = space::tidy(text);
    let (left, sign) = space::peel(&t).rsplit_once('/')?;
    let sign = space::peel(sign);
    if sign.chars().count() != 1 || sign.starts_with(char::is_alphanumeric) || !left.contains('ℂ') {
        return None;
    }
    let (_, x, y, body) = page.relations().into_iter().find(|r| r.0 == sign)?;
    let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return None };
    // 差で決まる関係は、足し算の群
    let compact: String = body.split_whitespace().collect();
    if let Some(l) = [format!("{x}-{y}∈"), format!("{y}-{x}∈")].iter().find_map(|h| compact.strip_prefix(h.as_str())) {
        return Space::read(&format!("{left}/({l})"));
    }
    let p = plane::Text::of_relation(left, x, y, &body)?;
    page.uses(sign);
    Some(Space { text: format!("{left}/{sign}"), kind: space::Kind::Plane(p) })
}

/// 行の中の類 1 つ
#[derive(Debug, Clone)]
struct Class {
    from: usize,
    to: usize,
    inner: String,
    /// 下付きの商の文
    space: Option<String>,
}

/// 量化の頭 `@forall(a∈ℤ)` で終わる文か
fn quantified(before: &str) -> bool {
    let mut depth = 0;
    let open = before.trim_end().char_indices().rev().find(|(_, c)| {
        depth += i32::from(*c == ')') - i32::from(*c == '(');
        depth == 0
    });
    open.is_some_and(|(k, c)| c == '(' && ["@forall", "@exists", "@unique"].iter().any(|q| before[..k].ends_with(q)))
}

/// 行の中の類 `[a]`・`@gauss(a)`・`[a]_(X)`・`@class(a,T)` の全部
fn classes(text: &str) -> Vec<Class> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(k) = text[at..].find(['[', '@']).map(|k| k + at) {
        let rest = &text[k..];
        let Some(h) = ["@gauss(", "@class(", "["].into_iter().find(|h| rest.starts_with(h)) else {
            at = k + 1;
            continue;
        };
        let Some(end) = matching(&rest[h.len() - 1..]).map(|e| h.len() - 1 + e) else { break };
        let inner = rest[h.len()..end].trim();
        // 像 f[A]・区間 [a,b)・評価の角括弧は、ちがう
        let image = h == "[" && !quantified(&text[..k]) && text[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() && c != 'ℤ' && !c.is_ascii_digit() || c == '}' || c == ')');
        let ring = text[..k].trim_end().ends_with(['ℤ', 'ℚ', 'ℝ', 'ℂ']);
        if image || ring || inner.is_empty() || h == "[" && !rest[end..].starts_with(']') {
            at = k + h.len();
            continue;
        }
        let mut to = k + end + 1;
        if h == "@class(" {
            // @class(5,q) は q 整数 [5]_q、@class(W,3) は過程の 2 乗変分。商の類は、記号 ∼ か空間の下付きのとき
            let number = |s: &str| s.trim().chars().all(|c| c.is_ascii_alphanumeric()) && !s.trim().starts_with(|c: char| c.is_ascii_uppercase());
            if let Some((p, s)) = inner.rsplit_once(',').filter(|p| !number(p.1)) {
                out.push(Class { from: k, to, inner: p.trim().into(), space: Some(s.trim().into()) });
            }
            at = to;
            continue;
        }
        let mut space = None;
        let after = text[to..].trim_start();
        if let Some(body) = after.strip_prefix('_') {
            if let Some(e) = matching(body).filter(|_| body.starts_with('(')) {
                space = Some(body[1..e].trim().to_string());
                to = text.len() - body.len() + e + 1;
            } else {
                let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                if digits > 0 {
                    space = Some(body[..digits].into());
                    to = text.len() - body.len() + digits;
                }
            }
        }
        out.push(Class { from: k, to, inner: inner.into(), space });
        at = to;
    }
    out
}

/// 類の所を書き直した文
fn replaced(text: &str, all: &[Class], new: impl Fn(&Class) -> String) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for c in all {
        out.push_str(&text[from..c.from]);
        out.push_str(&new(c));
        from = c.to;
    }
    out + &text[from..]
}

/// 写像の宣言 `@quotmap(f;A;B;引数;値)`・`@groupmap(f;A;B)`・`@spacemap(f;A;B;;)`
struct Declared {
    name: String,
    from: Space,
    to: Space,
    /// 引数と値の文（宣言だけなら None）
    rule: Option<(String, String)>,
}

fn plain_name(t: &str) -> String {
    t.trim().trim_matches(['{', '}']).trim().to_string()
}

fn declared(line: &str, page: &Page) -> Option<Declared> {
    let head = ["@quotmap(", "@groupmap(", "@spacemap("].into_iter().find(|h| line.starts_with(h))?;
    let inner = line.strip_prefix(head)?.strip_suffix(')')?;
    let parts = split(inner, |c| c == ';');
    let (name, a, b) = (parts.first()?, parts.get(1)?, parts.get(2)?);
    let rest: Vec<&str> = parts[3..].iter().map(|t| t.trim()).collect();
    let rule = match (head, rest.as_slice()) {
        (_, [] | ["", ""]) => None,
        ("@quotmap(", [args, body]) => Some((args.to_string(), body.to_string())),
        _ => return None,
    };
    let (from, to) = (page.space(a)?, page.space(b)?);
    // 有限の群の間の宣言だけの行は、f(x)=… の行と一緒に、群の道が読む。ここでは f([x])=… と一緒のときだけ
    (from.divided() || to.divided() || head == "@quotmap(").then(|| Declared { name: plain_name(name), from, to, rule })
}

/// 規則の行 `f([a])=[5a]` の、名前・引数・値
fn rule(line: &str, params: &Params) -> Option<(String, String, String)> {
    let (left, body) = line.split_once('=')?;
    let left = left.trim();
    if body.contains(['=', '≠', '⇔', '∈', '<', '>', '→']) || left.contains(['∀', '∃', ';']) || left.starts_with('@') {
        return None;
    }
    let open = left.find('(')?;
    let name = plain_name(&left[..open]);
    let inner = left[open + 1..].strip_suffix(')')?.trim();
    let one = classes(inner);
    let [c] = one.as_slice() else {
        // F([x,y]) は、類 1 つの角括弧
        return None;
    };
    let whole = c.from == 0 && c.to == inner.len() && c.space.is_none();
    let word = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') && name.starts_with(char::is_alphabetic);
    let open = letters(&c.inner).is_some_and(|v| v.iter().all(|v| !params.contains_key(v)));
    (whole && word && open).then(|| (name, c.inner.clone(), body.trim().to_string()))
}

/// 引数の文 `x,y`・`(x,y)`・`z:w`・`a` の文字
fn letters(args: &str) -> Option<Vec<String>> {
    let t = args.trim();
    let one = classes(t);
    let inner = match one.as_slice() {
        [c] if c.from == 0 && c.to == t.len() => c.inner.clone(),
        _ => t.to_string(),
    };
    let v: Vec<String> = map::arguments(&inner);
    let fine = v.iter().all(|x| crate::parser::tokenize(x).is_ok_and(|t| matches!(t.first().map(|t| &t.tok), Some(crate::parser::Tok::Var(_))) && t.len() == 2));
    let mut seen = v.clone();
    seen.sort();
    seen.dedup();
    (fine && seen.len() == v.len()).then(|| v.iter().map(|x| plain_name(x)).collect())
}

/// 一覧の写像の全部
fn maps(page: &Page) -> Vec<map::MapText> {
    let mut out: Vec<map::MapText> = Vec::new();
    let decls: Vec<Declared> = page.lines.iter().filter_map(|l| declared(l, page)).collect();
    let mut put = |name: &str, from: &Space, to: Option<&Space>, args: &str, body: &str| -> Option<()> {
        let vars = letters(args)?;
        let inner = classes(body);
        let class = match inner.as_slice() {
            [c] if body[..c.from].trim().is_empty() && body[c.to..].trim().is_empty() => Some(c.inner.clone()),
            _ => None,
        };
        // 値の類の行き先は、宣言が無ければ同じ商
        let to = match to {
            Some(t) => t.clone(),
            None if class.is_some() => from.clone(),
            None => {
                let imaginary = |t: &crate::parser::Tok| matches!(t, crate::parser::Tok::Const(crate::parser::Constant::I));
                let complex = matches!(from.kind, space::Kind::Plane(_) | space::Kind::Proj(_)) || crate::parser::tokenize(body).is_ok_and(|t| t.iter().any(|t| imaginary(&t.tok)));
                Space::read(if complex { "ℂ" } else { "ℝ" })?
            }
        };
        // 行き先が商でないのに類で書いた値は、床関数
        if class.is_some() && !to.divided() || class.is_none() && !inner.is_empty() {
            return None;
        }
        let body = class.clone().unwrap_or_else(|| body.to_string());
        let body = if map::arguments(&body).len() > 1 && !body.trim_start().starts_with('(') { format!("({})", map::arguments(&body).join(",")) } else { body };
        if !out.iter().any(|m| m.name == name) {
            out.push(map::MapText { name: name.into(), from: from.clone(), to, vars, body, class: class.is_some() });
        }
        Some(())
    };
    for d in &decls {
        if let Some((args, body)) = &d.rule {
            put(&d.name, &d.from, Some(&d.to), args, body);
        }
    }
    let rules: Vec<(String, String, String)> = page.lines.iter().filter_map(|l| rule(l, page.params)).collect();
    let only = page.only();
    for (name, args, body) in &rules {
        match (decls.iter().find(|d| d.name == *name), &only) {
            (Some(d), _) => put(name, &d.from, Some(&d.to), args, body),
            (None, Some(s)) => put(name, s, None, args, body),
            _ => None,
        };
    }
    out
}

/// 商の行がありそうか（字の並びだけ。全部の行で呼ばれる）
fn maybe(line: &str) -> bool {
    named::maybe(line) || line.contains(['[', 'ℂ', '≅']) || line.contains('×') && line.contains('/') && line.contains('∼') || line.contains("{gen}_(ℤ)(") || line.contains("abs(") && line.contains('⦃') && (line.contains("floor(") || line.contains(",1)")) || ["@gauss(", "@class(", "@quotmap(", "@dot(", "@gen(", "@zspan(", "^(×)", "/(±1)", "/⦃±1⦄", "(ℝ^(2))/", "ℝ^(2)/"].iter().any(|w| line.contains(w))
}

fn row_of<'a>(source: &'a str, params: &'a Params, space: &'a crate::equation::Space, settings: &'a Settings) -> Row<'a> {
    Row { source, params, space, view: [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], flat: true, coarse: false, draw: false, settings }
}

/// 値を求めるだけの、図の無い行として
fn quietly<T>(page: &Page, text: &str, go: impl FnOnce(&Row) -> Result<T, String>) -> Result<T, String> {
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    page.reads(text);
    go(&row_of(text, page.params, &space, &settings))
}

/// 行の中の `f([1/3])` を、値の文に
fn used(line: &str, page: &Page, all: &[map::MapText]) -> Result<Option<(String, Vec<String>)>, String> {
    let mut text = line.to_string();
    let mut notes = Vec::new();
    // 入れ子 f(g([1])) は、内側から（何回でも。書き直すたびに写像の名前が 1 つ減る）
    for m in std::iter::repeat_n(all, line.matches('(').count().max(1)).flatten() {
        let mut from = 0;
        while let Some(k) = text[from..].find(m.name.as_str()).map(|k| k + from) {
            from = k + m.name.len();
            let before = text[..k].trim_end_matches('{').chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || "_@".contains(c)) {
                continue;
            }
            let rest = &text[from..];
            let skip = rest.len() - rest.trim_start_matches('}').trim_start().len();
            let Some(end) = matching(&rest[skip..]).filter(|_| rest[skip..].starts_with('(')) else { continue };
            let inner = rest[skip + 1..skip + end].trim().to_string();
            let own = classes(&inner);
            let point = match own.as_slice() {
                [c] if m.from.divided() && c.from == 0 && c.to == inner.len() => {
                    // 下付きのある類は、写像の始まりと同じ商のときだけ
                    if c.space.as_ref().is_some_and(|s| page.space(s).is_none_or(|s| s.label() != m.from.label())) {
                        return Err(format!("{} に渡した {inner} は、{} の類ではありません", m.shown(), m.from.label()));
                    }
                    c.inner.clone()
                }
                [] if !m.from.divided() => inner.clone(),
                _ => continue,
            };
            let Some(value) = m.at(&map::arguments(&point)) else { continue };
            // 文字の入った値（∀a など）は、同じ道で読む
            quietly(page, &m.body, |row| map::usable(row, m))?;
            page.uses(&m.name);
            let value = if m.class { format!("[{value}]_({})", m.to.text) } else { format!("({value})") };
            let start = text[..k].trim_end_matches('{').len();
            let stop = from + skip + end + 1;
            text.replace_range(start..stop, &value);
            from = start + value.len();
            let note = format!("{} の値は代表の取り方によらないので、書いた代表で計算しました", m.left());
            if m.from.divided() && !notes.contains(&note) {
                notes.push(note);
            }
        }
    }
    if text == line {
        return Ok(None);
    }
    // 値の類と並べた、下付きの無い類も、行き先の類
    if let Some(m) = all.iter().find(|m| m.class && line.contains(m.name.as_str())) {
        let all = classes(&text);
        text = replaced(&text, &all, |c| match &c.space {
            Some(_) => text[c.from..c.to].to_string(),
            None => format!("[{}]_({})", c.inner, m.to.text),
        });
    }
    Ok(Some((text, notes)))
}

/// 行 1 つを読む
fn read(line: &str, page: &Page, all: &[map::MapText]) -> Result<Option<Answer>, String> {
    // 写像の宣言か、規則の行
    let named = if line.starts_with('@') { declared(line, page).map(|d| d.name) } else { rule(line, page.params).map(|r| r.0) };
    if let Some(n) = named {
        if let Some(m) = all.iter().find(|m| m.name == n) {
            let m = m.clone();
            page.reads(&m.body);
            return Ok(Some(Answer::Own(Rc::new(move |row| map::row(row, &m)))));
        }
    }
    if line.starts_with("@quotmap(") {
        return Err("写像の行を読めません。f: ℤ/7ℤ → ℤ/7ℤ, f([a]) = [5a] のように、始まりと行き先を数の集合の商で書いてください".into());
    }
    let mut notes = Vec::new();
    let given = used(line, page, all)?;
    let rewritten = given.is_some();
    let text = match given {
        Some((t, n)) => {
            notes = n;
            t
        }
        None => line.to_string(),
    };
    let own = |t: &str, p: &Page| torsion::read(t, p, rewritten);
    for step in [&own as &dyn Fn(&str, &Page) -> Result<Option<Answer>, String>, &pairs::read, &spans::read, &shapes::read] {
        match step(&text, page)? {
            Some(Answer::Text(t, n)) => {
                notes.extend(n);
                return Ok(Some(Answer::Text(t, notes)));
            }
            Some(a) => return Ok(Some(a)),
            None => {}
        }
    }
    Ok(rewritten.then(|| Answer::Text(text, notes)))
}

/// 式の一覧 `src`（改行区切り）と、これから読む行 `rows` の、商の行を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    TOLD.with(|t| *t.borrow_mut() = (Vec::new(), Vec::new()));
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) {
        return Ok(None);
    }
    let lines = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let page = Page { params, lines, used: RefCell::new(Vec::new()) };
    let all = maps(&page);
    // 書き直しで足す行（ℤ/12ℤ など）
    let mut extra: Vec<String> = Vec::new();
    for r in rows.iter_mut() {
        let t = r.trim().to_string();
        page.used.borrow_mut().clear();
        if let Some(new) = named::renamed(&t) {
            *r = new;
            continue;
        }
        match read(&t, &page, &all)? {
            None => {}
            Some(Answer::Text(new, notes)) => {
                let new = match new.split_once('\u{1}') {
                    Some((line, more)) => {
                        extra.push(more.to_string());
                        line.to_string()
                    }
                    None => new,
                };
                TOLD.with(|x| *x.borrow_mut() = (notes, page.used.borrow().clone()));
                *r = new;
            }
            Some(Answer::Own(draw)) => {
                let n = page.lines.iter().flat_map(|l| l.bytes()).chain(t.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
                let key = format!("{HEAD}{})", n % 1_000_000_007);
                let defines = declared(&t, &page).map(|d| d.name).or_else(|| rule(&t, params).map(|x| x.0)).or_else(|| shapes::defines(&t, &page)).or_else(|| pairs::defines(&t));
                let uses = page.used.borrow().iter().filter(|u| defines.as_ref() != Some(u)).cloned().collect();
                SHOWN.with(|s| s.borrow_mut().push(Line { key: key.clone(), draw, uses, defines }));
                *r = key;
            }
        }
    }
    // ほかの機能に渡す一覧: 商の写像の行は外し、商でない所からの写像は関数の定義に
    let mut changed = !extra.is_empty();
    let mut out: Vec<String> = Vec::new();
    // φ: ℝ → (−1, 1) などの宣言の行は、値 φ(1/3) を使う行には、関数の定義として渡す
    let values = named::values(&page, rows);
    for l in src.lines() {
        let t = l.trim();
        if let Some((_, def)) = values.iter().find(|v| v.0 == t) {
            changed = true;
            out.push(def.clone());
            continue;
        }
        if t.starts_with("@quotmap(") {
            changed = true;
            if let Some(m) = declared(t, &page).and_then(|d| all.iter().find(|m| m.name == d.name)).filter(|m| !m.from.divided() && !m.class) {
                let name = if m.name.chars().count() > 1 { format!("{{{}}}", m.name) } else { m.name.clone() };
                out.push(format!("{name}({})={}", m.vars.join(","), m.body));
            }
            continue;
        }
        // 商の行 $\mathbb C/(z\sim-z)$ と、類の写像の規則の行は、ほかの機能の定義ではない
        if rule(t, params).is_some_and(|r| all.iter().any(|m| m.name == r.0)) || shapes::own(t, &page) {
            changed = true;
            continue;
        }
        out.push(l.to_string());
    }
    out.extend(extra);
    Ok(changed.then(|| out.join("\n")))
}

/// 行を読んだ後に、書き直した行の注と、使った名前を付ける
pub(crate) fn explain(params: &Params) {
    TOLD.with(|t| {
        let t = t.borrow();
        crate::space::note(&t.1, params);
        t.0.iter().for_each(|n| crate::expand::add_note(n));
    });
}

/// 行 `@quot(番号)`
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.starts_with(HEAD) {
        return Ok(Shaped::No);
    }
    let Some(line) = SHOWN.with(|s| s.borrow().iter().find(|l| l.key == row.source.trim()).cloned()) else { return Ok(Shaped::No) };
    crate::space::note(&line.uses, row.params);
    let scene = (line.draw)(row)?;
    if let Some(n) = &line.defines {
        crate::expand::mark_def_line(n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}
