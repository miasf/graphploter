//! 行の文から、どの図を頼まれたか（[`Reading`]）と、2 つの複素数の多項式へ。
//!
//! 行の文を見るのは定義の表ができる前なので、ここで決めるのは「どの行の・どの文字の・どの等式か」だけ。式の値は、描くときに展開して読む

use fieldnum::trees::CollectTree as _;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::generic::body::Scan;
use crate::parser::{BinOp, Expr, Rel};
use num_complex::Complex64 as C;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// 画面が、組の行に渡すほかの等式の行の頭（`web/src/lib/logImages.ts`）
pub(super) const UNDER: &str = "@under ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 対数の絶対値の平面
    Log,
    /// 偏角の平面
    Arg,
    /// 最大の項の塗り分け
    Dominant,
    /// 項をつないだ矢印
    Terms,
}

/// 読んだ行 1 つ
#[derive(Debug, Clone)]
pub(super) struct Reading {
    pub kind: Kind,
    /// 2 つの複素数の文字
    pub letters: [String; 2],
    /// 等式の左辺・右辺（式だけなら右辺は無し。= 0 と読む）
    pub left: String,
    pub right: Option<String>,
    /// 組の成分の文（命令なら無し）
    pub axes: Option<[String; 2]>,
    /// ほかの条件（$\lvert z\rvert\le2$ など）
    pub bounds: Vec<String>,
    /// 値を決めた点（$(\ln\lvert z\rvert,\ln\lvert w\rvert)=(0,1)$ の右辺・項の多角形の点）
    pub at: Option<[String; 2]>,
    /// 点 `at` が像に入るか（∈ なら真・∉ なら偽）を聞く行
    pub member: Option<bool>,
    /// 行が決める名前 A = …
    pub name: Option<String>,
    /// 中身を読んだ、ほかの行の名前（その行を直したら、この行も計算し直す）
    pub uses: Vec<String>,
    /// 読めない理由
    pub wrong: Option<String>,
}

pub(super) fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 括弧の外の `by` のどれかで分ける
pub(super) fn split_at(text: &str, by: &[char]) -> Vec<String> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0i32, 0);
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟧' => depth -= 1,
            _ if depth == 0 && by.contains(&c) => {
                out.push(text[from..k].to_string());
                from = k + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(text[from..].to_string());
    out
}

/// 全体を囲む 1 組の括弧を外す
fn inside(text: &str, open: char, close: char) -> Option<&str> {
    let inner = text.strip_prefix(open)?.strip_suffix(close)?;
    let mut depth = 0i32;
    inner
        .chars()
        .all(|c| {
            depth += i32::from(c == open) - i32::from(c == close);
            depth >= 0
        })
        .then_some(inner)
}

fn pair(text: &str) -> Option<[String; 2]> {
    <[String; 2]>::try_from(split_at(inside(text, '(', ')')?, &[','])).ok()
}

/// 「かつ」で並べた条件。条件ごとの括弧 $((z,w)\in V)\land(z+w=1)$ は外す
fn conjuncts(text: &str) -> Vec<String> {
    let parts = split_at(text, &[',', '∧']);
    parts
        .into_iter()
        .flat_map(|p| match inside(&p, '(', ')').filter(|i| i.contains(['=', '<', '>', '≤', '≥', '≠', '∈'])) {
            Some(i) => conjuncts(i),
            None => vec![p],
        })
        .collect()
}

/// 名前 1 つの文（`z`・`z_1`・`{zeta}`）の名前
fn name_of(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, crate::parser::Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }
}

/// 所属の右辺が、0 を除いてもよい複素数の全体の積なら、その個数
fn planes(text: &str) -> Option<usize> {
    let factors = split_at(text, &['×']);
    if factors.len() > 1 {
        return factors.iter().map(|f| planes(f)).sum();
    }
    if matches!(text, "ℂ" | "ℂ∖⦃0⦄" | "ℂ^*" | "ℂ^(*)" | "ℂ^∗" | "ℂ^(∗)" | "ℂ^×" | "ℂ^(×)") {
        return Some(1);
    }
    if let Some(inner) = inside(text, '(', ')') {
        return planes(inner);
    }
    let (base, power) = text.rsplit_once('^')?;
    let n: usize = inside(power, '(', ')').unwrap_or(power).parse().ok().filter(|n| (1..100).contains(n))?;
    planes(base).map(|k| k * n)
}

/// 文字が全部の複素数を動く所属の文 `(z,w)∈ℂ^(2)`・`z,w∈ℂ` の文字
fn complex_letters(line: &str) -> Option<Vec<String>> {
    let (left, right) = line.split_once('∈')?;
    if right.contains('∈') {
        // z∈ℂ,w∈ℂ
        let parts = split_at(line, &[',', '∧']);
        return (parts.len() > 1).then(|| parts.iter().map(|p| complex_letters(p)).collect::<Option<Vec<_>>>().map(|v| v.concat()))?;
    }
    let (names, tuple) = match inside(left, '(', ')') {
        Some(inner) => (split_at(inner, &[',']), true),
        None => (split_at(left, &[',']), false),
    };
    let n = planes(right)?;
    let names: Vec<String> = names.iter().map(|n| name_of(n)).collect::<Option<_>>()?;
    (if tuple { names.len() == n } else { n == 1 }).then_some(names)
}

/// 行の頭の `@declared(まとまり)` を外す
fn unmarked(line: &str) -> &str {
    line.strip_prefix("@declared(").and_then(|r| r.split_once(')')).map_or(line, |x| x.1)
}

/// 式の一覧
pub(super) struct Book<'a> {
    lines: Vec<String>,
    /// 画面が印を付けて渡した、組の行の等式
    under: Vec<String>,
    /// 範囲の行 `@within(z)…`
    within: Vec<String>,
    /// [`Book::define`] が中身を返した名前
    used: RefCell<Vec<String>>,
    params: &'a Params,
}

impl<'a> Book<'a> {
    pub fn new(src: &str, params: &'a Params) -> Book<'a> {
        let mut b = Book { lines: Vec::new(), under: Vec::new(), within: Vec::new(), used: RefCell::default(), params };
        for l in src.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if let Some(rest) = l.strip_prefix(UNDER.trim_end()) {
                b.under.push(squeezed(rest));
            } else if let Some((_, rest)) = l.strip_prefix("@within(").and_then(|r| r.split_once(')')) {
                b.within.push(squeezed(rest));
            } else {
                b.lines.push(squeezed(l));
            }
        }
        b
    }

    /// 一覧で宣言した複素数の文字（スライダーは除く）
    fn declared(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for n in self.lines.iter().filter_map(|l| complex_letters(unmarked(l))).flatten() {
            if !out.contains(&n) && !self.params.contains_key(&n) {
                out.push(n);
            }
        }
        out
    }

    /// 名前を決めた行 `名前(文字, …) = 中身`・`名前 = 中身` の、文字と中身
    fn define(&self, name: &str) -> Option<(Vec<String>, String)> {
        let found = self.lines.iter().find_map(|l| {
            let (head, body) = l.split_once('=')?;
            let (own, args) = match head.split_once('(') {
                Some((n, a)) if !n.is_empty() => (n, split_at(a.strip_suffix(')')?, &[',']).iter().map(|a| name_of(a)).collect::<Option<Vec<_>>>()?),
                Some(_) => return None,
                None => (head, Vec::new()),
            };
            // f(z,w)=0 は、f の定義でなく等式（中身が引数を使わない）
            let uses = |b: &str| Scan::new(b).is_some_and(|s| s.names().iter().any(|n| args.contains(n)));
            (name_of(own)? == name && (args.is_empty() || uses(body))).then(|| (args, body.to_string()))
        });
        if found.is_some() && !self.used.borrow().iter().any(|n| n == name) {
            self.used.borrow_mut().push(name.to_string());
        }
        found
    }

    /// 式の文の、まだ決まっていない文字（定義した名前は、その中身の文字）
    fn free(&self, text: &str, depth: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        // Σ・Π の番号は、その中だけの文字
        let bound: Vec<&str> = ["@sum(", "@prod("].iter().flat_map(|h| text.match_indices(h).filter_map(move |(k, _)| text[k + h.len()..].split(',').next())).collect();
        for n in Scan::new(text).map(|s| s.names()).unwrap_or_default() {
            if self.params.contains_key(&n) || bound.contains(&n.as_str()) {
                continue;
            }
            // 宣言した文字の行 w=z²+1 は、w の定義でなく等式
            let more = match self.define(&n).filter(|_| !self.declared().contains(&n)) {
                Some((args, body)) if depth < 8 => {
                    let own = self.free(&body, depth + 1);
                    own.into_iter().filter(|v| !args.contains(v)).collect()
                }
                Some(_) => Vec::new(),
                None => vec![n],
            };
            for n in more {
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        out
    }

    /// 引数の無い名前 $P=z+w-1$ のうち、文字 `letters` を使うものを、中身に開いた文
    fn opened(&self, text: &str, letters: &[String; 2], depth: usize) -> String {
        let Some(s) = Scan::new(text).filter(|_| depth < 8) else { return text.to_string() };
        let (mut out, mut at) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(crate::parser::Tok::Var(n)) = s.tok(k) else { continue };
            if letters.contains(n) || self.params.contains_key(n) {
                continue;
            }
            let Some((_, body)) = self.define(n).filter(|(args, body)| args.is_empty() && self.free(body, 0).iter().any(|v| letters.contains(v))) else { continue };
            out += &s.chars(at, s.start(k));
            out += &format!("({})", self.opened(&body, letters, depth + 1));
            at = s.end(k);
        }
        out + &s.chars(at, s.len())
    }

    /// 行が、文字 `letters` を結ぶ等式か（定義・宣言・不等式でない）
    fn relates(&self, line: &str, letters: &[String; 2]) -> bool {
        let sides = split_at(line, &['=']);
        if sides.len() != 2 || line.contains(|c| "∈∣⦃⦄<>≤≥≠∧∨⇒⇔@↦∼'".contains(c)) || split_at(line, &[',']).len() > 1 {
            return false;
        }
        let names = self.free(line, 0);
        if names.is_empty() || !names.iter().all(|n| letters.contains(n)) {
            return false;
        }
        match crate::generic::left_name(line) {
            Some(n) if letters.contains(&n) => true,
            // 別の行が決めた名前の等式 f(z,w)=0・P=0
            Some(n) => self.define(&n).is_some_and(|d| d.1 != sides[1]),
            None => true,
        }
    }

    /// 条件の並び → 等式 1 つと、ほかの条件。集合・組の後ろに書いたもの
    fn conditions(&self, parts: &[String], letters: &[String; 2], r: &mut Reading) {
        for p in parts {
            if complex_letters(p).is_some() || nonzero(p, letters) {
                continue;
            }
            // (z,w)∈V: V の決まりの条件
            if let Some((_, set)) = p.split_once('∈') {
                match self.set(set) {
                    Some((_, own, more)) if own == *letters => self.conditions(&more, letters, r),
                    _ => r.fail(format!("条件 {p} の集合を、2 つの複素数の等式で決めた集合 V = {{(z, w) ∈ ℂ² | f(z, w) = 0}} として読めません")),
                }
                continue;
            }
            if self.relates(p, letters) && !magnitude(p) {
                if !r.left.is_empty() {
                    r.fail("等式が 2 つ以上あります。像を描けるのは、2 つの複素数を結ぶ等式 1 つです".into());
                }
                let sides = split_at(p, &['=']);
                (r.left, r.right) = (sides[0].clone(), Some(sides[1].clone()));
            } else if p.contains(['<', '>', '≤', '≥']) || magnitude(p) {
                r.bounds.push(p.clone());
            } else {
                r.fail(format!("条件 {p} は、像の図では読めません（f(z, w) = 0 の形の等式と、|z| ≤ 2 の形の範囲だけです）"));
            }
        }
    }

    /// 集合の文か、集合の名前: (点の成分, 文字, 条件)。点が文字の組そのものなら、V の決まり
    fn set(&self, text: &str) -> Option<(Vec<String>, [String; 2], Vec<String>)> {
        let own;
        let text = if text.starts_with('⦃') {
            text
        } else {
            own = self.define(&name_of(text)?)?.1;
            own.as_str()
        };
        let inner = inside(text, '⦃', '⦄')?;
        let (point, cond) = {
            let mut parts = split_at(inner, &['∣']);
            (parts.len() == 2).then(|| (parts.remove(0), parts.remove(0)))?
        };
        let mut parts = conjuncts(&cond);
        // {(z,w)∈ℂ² ∣ …}
        let (point, head) = match point.split_once('∈') {
            Some((p, _)) => (p.to_string(), complex_letters(&point)),
            None => (point, None),
        };
        // z∈ℂ,w∈ℂ・z,w∈ℂ はカンマで切れるので、つないで読む
        let mut said: Vec<String> = head.unwrap_or_default();
        let mut waiting: Vec<String> = Vec::new();
        parts.retain(|p| {
            if name_of(p).is_some() {
                waiting.push(p.clone());
                return false;
            }
            match complex_letters(p) {
                Some(v) => {
                    said.extend(waiting.drain(..).filter_map(|w| name_of(&w)));
                    said.extend(v);
                    false
                }
                None => true,
            }
        });
        for p in &parts {
            if let Some((l, r)) = p.split_once('∈') {
                if let (Some([a, b]), Some((_, own, _))) = (pair(l).and_then(|[a, b]| Some([name_of(&a)?, name_of(&b)?])), (r != text).then(|| self.set(r)).flatten()) {
                    // 点の名前が違う V は、そのままでは読まない
                    if [a.clone(), b.clone()] == own {
                        said.extend([a, b]);
                    }
                }
            }
        }
        let declared = self.declared();
        let point = pair(&point)?.to_vec();
        let used = self.free(&point.join("+"), 0);
        said.extend(declared.into_iter().filter(|n| used.contains(n)));
        let mut letters: Vec<String> = Vec::new();
        said.into_iter().for_each(|n| if !letters.contains(&n) { letters.push(n) });
        let letters = <[String; 2]>::try_from(letters).ok()?;
        (waiting.is_empty() && used.iter().all(|n| letters.contains(n))).then_some((point, letters, parts))
    }

    /// 命令の引数（関数の名前 f・式・等式・集合の名前 V）を等式に
    fn relation(&self, text: &str, r: &mut Reading) {
        if let Some(name) = name_of(text) {
            if let Some((args, body)) = self.define(&name) {
                if body.starts_with('⦃') {
                    return match self.set(&body) {
                        Some((_, letters, parts)) => {
                            r.letters = letters.clone();
                            self.conditions(&parts, &letters, r);
                        }
                        None => r.fail(format!("{} は、2 つの複素数の等式で決めた集合ではありません", crate::expand::screen_name(&name))),
                    };
                }
                if args.len() == 2 {
                    r.letters = [args[0].clone(), args[1].clone()];
                    r.left = format!("{text}({},{})", crate::generic::body::written(&args[0]), crate::generic::body::written(&args[1]));
                    return;
                }
                // 1 変数の関数は、項の矢印と最大の項だけ
                if args.len() == 1 && matches!(r.kind, Kind::Terms | Kind::Dominant) {
                    r.letters = [args[0].clone(), super::UNUSED.into()];
                    r.left = format!("{text}({})", crate::generic::body::written(&args[0]));
                    return;
                }
                if !args.is_empty() {
                    return r.fail(format!("{} の変数は {} 個です。2 つの複素数の関数 f(z, w) を渡してください", crate::expand::screen_name(&name), args.len()));
                }
            }
        }
        if text.starts_with('⦃') {
            return match self.set(text) {
                Some((_, letters, parts)) => {
                    r.letters = letters.clone();
                    self.conditions(&parts, &letters, r);
                }
                None => r.fail("2 つの複素数の等式で決めた集合ではありません".into()),
            };
        }
        let sides = split_at(text, &['=']);
        if sides.len() > 2 || text.contains(['<', '>', '≤', '≥', '≠']) {
            return r.fail("渡すのは、2 つの複素数の式 f(z, w) か、等式 1 つです".into());
        }
        (r.left, r.right) = (sides[0].clone(), sides.get(1).cloned());
        match self.letters(&self.free(text, 0)) {
            Ok(l) => r.letters = l,
            Err(e) => r.fail(e),
        }
    }

    /// 式の文字から、2 つの複素数の文字（宣言があれば、その順）
    fn letters(&self, used: &[String]) -> Result<[String; 2], String> {
        let declared = self.declared();
        if declared.len() == 2 && used.iter().all(|n| declared.contains(n)) {
            return Ok([declared[0].clone(), declared[1].clone()]);
        }
        let mut v = used.to_vec();
        // z, w の順（座標の番号では z, w、x, y）
        v.sort_by_key(|n| crate::equation::coord_index(n).unwrap_or(usize::MAX));
        match v.as_slice() {
            [a, b] => Ok([a.clone(), b.clone()]),
            [a] if matches!(a.as_str(), "z" | "w") => Ok(["z".into(), "w".into()]),
            [a] if matches!(a.as_str(), "x" | "y") => Ok(["x".into(), "y".into()]),
            _ => {
                let told = v.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ");
                Err(format!("2 つの複素数の文字が決まりません（{}）。(z, w) ∈ ℂ² の行を足すか、ほかの文字をスライダーにしてください", if told.is_empty() { "文字がありません".into() } else { format!("決まっていない文字: {told}") }))
            }
        }
    }

    /// 組の行の等式を、ほかの行から
    fn listed(&self, letters: &[String; 2], own: &str, r: &mut Reading) -> bool {
        let mut all: Vec<&String> = self.under.iter().chain(&self.lines).filter(|l| *l != own && self.relates(l, letters) && !magnitude(l)).collect();
        all.sort();
        all.dedup();
        match all.as_slice() {
            [] => return false,
            [one] => {
                let sides = split_at(one, &['=']);
                (r.left, r.right) = (sides[0].clone(), Some(sides[1].clone()));
            }
            many => r.fail(format!(
                "{} の等式の行が {} つあるので、どれの像かが決まりません。この行の後ろに「, 等式」を書き足してください",
                letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", "),
                many.len()
            )),
        }
        true
    }

    /// 行を読む。自分の行でなければ None
    pub fn read(&self, line: &str) -> Option<Reading> {
        self.used.borrow_mut().clear();
        let mut r = self.told(line)?;
        r.left = self.opened(&r.left, &r.letters, 0);
        r.right = r.right.map(|t| self.opened(&t, &r.letters, 0));
        r.uses = self.used.take();
        Some(r)
    }

    fn told(&self, line: &str) -> Option<Reading> {
        let line = squeezed(line);
        let own = line.clone();
        let mut r = Reading { kind: Kind::Log, letters: ["z".into(), "w".into()], left: String::new(), right: None, axes: None, bounds: Vec::new(), at: None, member: None, name: None, uses: Vec::new(), wrong: None };
        // 名前を付けた行 A = …
        let line = match line.split_once('=') {
            Some((n, rest)) if name_of(n).is_some() && (rest.starts_with('⦃') || command(rest).is_some()) => {
                r.name = name_of(n);
                rest.to_string()
            }
            _ => line,
        };
        if let Some((kind, name, inner)) = command(&line) {
            if self.define(name).is_some() || self.params.contains_key(name) {
                return None;
            }
            r.kind = kind;
            let args = split_at(inner, &[',']);
            match (kind, args.as_slice()) {
                (Kind::Terms, _) => self.polygon(&args, &mut r),
                (_, [one]) if !one.is_empty() => self.relation(one, &mut r),
                _ => r.fail(format!("{name} には、2 つの複素数の式か等式を 1 つ渡してください")),
            }
            return Some(r);
        }
        if line.starts_with('⦃') {
            let (point, letters, parts) = self.set(&line)?;
            let axes = <[String; 2]>::try_from(point).ok()?;
            r.kind = kind_of(&axes, &letters, self.params)?;
            (r.letters, r.axes) = (letters.clone(), Some(axes));
            self.conditions(&parts, &letters, &mut r);
            if r.left.is_empty() {
                r.fail("2 つの複素数を結ぶ等式がありません".into());
            }
            return Some(r);
        }
        if !line.starts_with('(') {
            return None;
        }
        if let Some(r) = self.asked(&line) {
            return Some(r);
        }
        // 組 (ln|z|, ln|w|)[ = (a, b)][, 条件…]
        let mut parts = split_at(&line, &[',']);
        let head = parts.remove(0);
        let sides = split_at(&head, &['=']);
        let axes = pair(&sides[0])?;
        let used = self.free(&axes.join("+"), 0);
        let declared = self.declared();
        let mut own_letters: Vec<String> = parts.iter().filter_map(|p| complex_letters(p)).flatten().collect();
        own_letters.extend(declared);
        let letters: Vec<String> = own_letters.into_iter().filter(|n| used.contains(n)).fold(Vec::new(), |mut v, n| {
            if !v.contains(&n) {
                v.push(n);
            }
            v
        });
        let letters = <[String; 2]>::try_from(letters).ok()?;
        r.kind = kind_of(&axes, &letters, self.params)?;
        (r.letters, r.axes) = (letters.clone(), Some(axes));
        match sides.len() {
            1 => {}
            2 => r.at = Some(pair(&sides[1])?),
            _ => return None,
        }
        self.conditions(&parts, &letters, &mut r);
        r.bounds.extend(self.within.iter().filter(|l| !nonzero(l, &letters)).cloned());
        if r.left.is_empty() && !self.listed(&letters, &own, &mut r) {
            return None;
        }
        Some(r)
    }

    /// 点が像に入るかを聞く行 $(0,1)\in A$・$(0,1)\notin\{\dots\}$・`(0,1)∈{amoeba}(f)`
    fn asked(&self, line: &str) -> Option<Reading> {
        let sides = split_at(line, &['∈', '∉']);
        let [point, set] = sides.as_slice() else { return None };
        let at = pair(point)?;
        if !self.free(&at.join("+"), 0).is_empty() {
            return None;
        }
        let set = match name_of(set) {
            Some(n) => self.define(&n)?.1,
            None => set.clone(),
        };
        if !set.starts_with(['{', '⦃']) {
            return None;
        }
        let r = self.told(&set).filter(|r| matches!(r.kind, Kind::Log | Kind::Arg))?;
        Some(Reading { at: Some(at), member: Some(line.contains('∈')), name: None, ..r })
    }

    /// 複素数 1 つの式か: 引数 1 つの関数の名前か、決まっていない文字が 1 つの式
    fn single(&self, f: &str) -> bool {
        match name_of(f).and_then(|n| self.define(&n)) {
            Some((args, _)) if !args.is_empty() => args.len() == 1,
            _ => !f.contains('=') && self.free(f, 0).len() == 1,
        }
    }

    /// 項の多角形の引数: `f,(a,b)`・`f,a,b`・`f(a,b)`・足し算の式
    fn polygon(&self, args: &[String], r: &mut Reading) {
        let (f, at) = match args {
            [one] => {
                let call = one.strip_suffix(')').and_then(|t| t.split_once('(')).and_then(|(n, inner)| {
                    let v = <[String; 2]>::try_from(split_at(inner, &[','])).ok()?;
                    (self.define(&name_of(n)?)?.0.len() == 2).then(|| (n.to_string(), v))
                });
                // 1 変数の f(z₀)
                let call = call.or_else(|| {
                    let n = &one[..one.find('(')?];
                    let inner = inside(&one[n.len()..], '(', ')')?;
                    (split_at(inner, &[',']).len() == 1 && self.define(&name_of(n)?)?.0.len() == 1).then(|| (n.to_string(), [inner.to_string(), "0".into()]))
                });
                match call {
                    Some(c) => c,
                    None => {
                        // 足し算の式そのもの
                        r.left = one.clone();
                        return;
                    }
                }
            }
            [f, p] => match pair(p) {
                Some(v) => (f.clone(), v),
                None => {
                    // 点の名前 p=(a,b)
                    match name_of(p).and_then(|n| self.define(&n)).and_then(|d| pair(&d.1)) {
                        Some(v) => (f.clone(), v),
                        // 1 変数の式と、複素数 1 つの点（点の名前 p = 1 + i は、その中身）
                        None if self.single(f) => {
                            let named = name_of(p).filter(|n| !self.params.contains_key(n)).and_then(|n| self.define(&n)).filter(|d| d.0.is_empty());
                            (f.clone(), [named.map_or_else(|| p.clone(), |d| format!("({})", d.1)), "0".into()])
                        }
                        None => return r.fail(format!("点 {p} を (z₀, w₀) の形で書いてください")),
                    }
                }
            },
            [f, a, b] => (f.clone(), [a.clone(), b.clone()]),
            _ => return r.fail("項の多角形は、式と点 (z₀, w₀) で書いてください".into()),
        };
        self.relation(&f, r);
        // f = z³ − 2z + 2 と点 1 つ: 文字は 1 つ
        if at[1] == "0" && r.letters[1] != super::UNUSED && self.single(&f) {
            if let [z] = self.free(&f, 0).as_slice() {
                r.letters = [z.clone(), super::UNUSED.into()];
            }
        }
        r.at = Some(at);
    }
}

impl Reading {
    fn fail(&mut self, why: String) {
        self.wrong.get_or_insert(why);
    }
}

/// 命令 `{名前}(引数)` の行の、図の種類・名前・引数
fn command(line: &str) -> Option<(Kind, &str, &str)> {
    let (name, rest) = line.strip_prefix('{')?.split_once('}')?;
    let kind = match name {
        "amoeba" | "Amoeba" => Kind::Log,
        "coamoeba" | "Coamoeba" => Kind::Arg,
        "dominant" => Kind::Dominant,
        "termpolygon" => Kind::Terms,
        _ => return None,
    };
    Some((kind, name, inside(rest, '(', ')')?))
}

/// z ≠ 0・zw ≠ 0（どのみち図に出ない点を除くだけの条件）
fn nonzero(text: &str, letters: &[String; 2]) -> bool {
    text.strip_suffix("≠0").or_else(|| text.strip_suffix("!=0")).is_some_and(|l| Scan::new(l).is_some_and(|s| s.names().iter().all(|n| letters.contains(n)) && (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(crate::parser::Tok::Var(_) | crate::parser::Tok::Star)))))
}

/// 大きさ・偏角の値を決める等式 |z| = 1（像を切る条件で、像の元の等式ではない）
fn magnitude(text: &str) -> bool {
    let sides = split_at(text, &['=']);
    let whole = |s: &String| ["lnabs", "logabs", "abs", "arg", "{Arg}"].iter().find_map(|h| s.strip_prefix(h)).is_some_and(|r| inside(r, '(', ')').is_some() || name_of(r).is_some());
    sides.len() == 2 && sides.iter().any(whole)
}

/// 文を式に（`Arg` は主値の偏角 `arg` と、`Log` は自然対数と同じ）
pub(super) fn parsed(text: &str) -> Option<Expr> {
    crate::parser::parse_with(&text.replace("{Arg}", " arg ").replace("{Log}", " ln "), &crate::expand::names()).ok()
}

/// 上下の端が数の Σ・Π の、項の並び（番号に数を入れた式）と、足し算か
pub(in crate::views) fn listed(e: &Expr, params: &Params) -> Option<(Vec<Expr>, bool)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ([lo, hi], true) = (args.as_slice(), matches!(op.as_str(), "sum" | "prod")) else { return None };
    let end = |e: &Expr| constant(e, params).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() <= 1e4).map(|v| v.re as i64);
    let (lo, hi) = (end(lo)?, end(hi)?);
    let at = |k: i64| {
        let k = Expr::Num(k as f64);
        let put = body.substitute(&|v| (v == var).then(|| k.clone()));
        // 番号 i は、虚数単位として読まれている
        if var == "i" { put.rewrite(&|e| matches!(e, Expr::Const(crate::parser::Constant::I)).then(|| k.clone())) } else { put }
    };
    Some(((lo..=hi).map(at).collect(), op == "sum"))
}

/// 端が数の Σ・Π を、1 項ずつの足し算・掛け算に書き直した式（$\sum_{k=0}^4z^k$ を多項式として読むため）
pub(in crate::views) fn unrolled(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|e| {
        let (terms, sum) = listed(e, params)?;
        let op = if sum { BinOp::Add } else { BinOp::Mul };
        terms.into_iter().map(|t| unrolled(&t, params)).reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b))).or(Some(Expr::Num(if sum { 0.0 } else { 1.0 })))
    })
}

/// 数だけの式の値
pub(in crate::views) fn constant(e: &Expr, params: &Params) -> Option<C> {
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    (out[0].re.is_finite() && out[0].im.is_finite()).then_some(out[0])
}

/// $c+pX+qY$ の係数 [c, p, q]
pub(super) type Affine = [f64; 3];

/// 式を、`atom` が値を決める部品の 1 次式に
pub(super) fn affine(e: &Expr, params: &Params, atom: &dyn Fn(&Expr) -> Option<Affine>) -> Option<Affine> {
    if let Some(a) = atom(e) {
        return Some(a);
    }
    let plain = |a: Affine| a[1] == 0.0 && a[2] == 0.0;
    let times = |a: Affine, k: f64| a.map(|v| v * k);
    match e {
        Expr::Neg(a) => affine(a, params, atom).map(|a| times(a, -1.0)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (affine(a, params, atom)?, affine(b, params, atom)?);
            let s = if *op == BinOp::Add { 1.0 } else { -1.0 };
            Some([a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]])
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (affine(a, params, atom)?, affine(b, params, atom)?);
            if plain(a) { Some(times(b, a[0])) } else { plain(b).then(|| times(a, b[0])) }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (affine(a, params, atom)?, affine(b, params, atom)?);
            (plain(b) && b[0] != 0.0).then(|| times(a, 1.0 / b[0]))
        }
        _ => constant(e, params).filter(|c| c.im == 0.0).map(|c| [c.re, 0.0, 0.0]),
    }
}

/// 単項式の大きさ $\lvert cz^pw^q\rvert$ の対数の 1 次式
fn size_log(e: &Expr, letters: &[String; 2], params: &Params) -> Option<Affine> {
    let go = |e: &Expr| size_log(e, letters, params);
    let sum = |a: Affine, b: Affine, s: f64| [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]];
    match e {
        Expr::Var(n) if *n == letters[0] => Some([0.0, 1.0, 0.0]),
        Expr::Var(n) if *n == letters[1] => Some([0.0, 0.0, 1.0]),
        Expr::Neg(a) => go(a),
        Expr::Call(Func::Abs, v) => go(&v[0]),
        Expr::Bin(BinOp::Mul, a, b) => Some(sum(go(a)?, go(b)?, 1.0)),
        Expr::Bin(BinOp::Div, a, b) => Some(sum(go(a)?, go(b)?, -1.0)),
        Expr::Bin(BinOp::Pow, a, b) if letters.iter().any(|n| a.uses_var(n)) => {
            let k = constant(b, params).filter(|k| k.im == 0.0)?.re;
            go(a).map(|a| a.map(|v| v * k))
        }
        _ if letters.iter().any(|n| e.uses_var(n)) => None,
        _ => constant(e, params).map(|c| c.norm()).filter(|c| *c > 0.0).map(|c| [c.ln(), 0.0, 0.0]),
    }
}

/// 組の成分の 1 次式。対数の成分なら $\ln\lvert z\rvert,\ln\lvert w\rvert$、偏角の成分なら $\arg z,\arg w$ の
pub(super) fn axis(text: &str, kind: Kind, letters: &[String; 2], params: &Params) -> Option<Affine> {
    let e = parsed(text)?;
    let real = |e: &Expr| -> bool {
        // 絶対値の付いていない ln z は、複素数の値
        matches!(e, Expr::Call(Func::Abs, _)) || matches!(e, Expr::Bin(BinOp::Pow, a, _) if matches!(**a, Expr::Call(Func::Abs, _)))
    };
    let atom = |e: &Expr| -> Option<Affine> {
        match (kind, e) {
            (Kind::Log, Expr::Call(Func::Ln, v)) if real(&v[0]) => size_log(&v[0], letters, params),
            (Kind::Log, Expr::Call(Func::Log10, v)) if real(&v[0]) => size_log(&v[0], letters, params).map(|a| a.map(|v| v / std::f64::consts::LN_10)),
            (Kind::Arg, Expr::Call(Func::Arg, v)) => match &v[0] {
                Expr::Var(n) if *n == letters[0] => Some([0.0, 1.0, 0.0]),
                Expr::Var(n) if *n == letters[1] => Some([0.0, 0.0, 1.0]),
                _ => None,
            },
            _ => None,
        }
    };
    affine(&e, params, &atom)
}

/// 組が、対数か偏角の図か（どちらの文字も使い、2 つの成分が独立なもの）
fn kind_of(axes: &[String; 2], letters: &[String; 2], params: &Params) -> Option<Kind> {
    let text = axes.join(",");
    if !["ln", "log", "Log", "arg", "Arg"].iter().any(|w| text.contains(w)) {
        return None;
    }
    [Kind::Log, Kind::Arg].into_iter().find(|k| {
        let (Some(a), Some(b)) = (axis(&axes[0], *k, letters, params), axis(&axes[1], *k, letters, params)) else { return false };
        a[1] * b[2] != a[2] * b[1]
    })
}

/// 条件 $\lvert z\rvert\le2$・$0\le\ln\lvert w\rvert\le1$ を、$c+pu+qv\ge0$ の並びに
pub(super) fn half_planes(text: &str, letters: &[String; 2], params: &Params) -> Result<Vec<Affine>, String> {
    let bad = || format!("条件 {text} は、対数の像に掛けられません（|z| ≤ 2・ln|w| ≥ 0 の形の、絶対値の範囲だけです）");
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).map_err(|_| bad())?;
    // |z| は対数を取り、ln|z| はそのまま比べる
    enum Side {
        Size(Affine),
        Log(Affine),
        Num(f64),
    }
    let side = |e: &Expr| -> Option<Side> {
        if !letters.iter().any(|n| e.uses_var(n)) {
            return constant(e, params).filter(|c| c.im == 0.0).map(|c| Side::Num(c.re));
        }
        let sized = |e: &Expr| matches!(e, Expr::Call(Func::Abs, _));
        if sized(e) || matches!(e, Expr::Bin(BinOp::Mul | BinOp::Div | BinOp::Pow, a, b) if sized(a) || sized(b)) {
            return size_log(e, letters, params).map(Side::Size);
        }
        let atom = |e: &Expr| match e {
            Expr::Call(Func::Ln, v) if sized(&v[0]) => size_log(&v[0], letters, params),
            _ => None,
        };
        affine(e, params, &atom).map(Side::Log)
    };
    let mut out = Vec::new();
    for c in &chains {
        let sides: Vec<Side> = c.exprs.iter().map(side).collect::<Option<_>>().ok_or_else(bad)?;
        for (k, rel) in c.rels.iter().enumerate() {
            let sized = matches!(sides[k], Side::Size(_)) || matches!(sides[k + 1], Side::Size(_));
            let form = |s: &Side| match s {
                Side::Size(a) if sized => Some(*a),
                Side::Log(a) if !sized => Some(*a),
                Side::Num(v) if !sized => Some([*v, 0.0, 0.0]),
                // |z| ≤ 0・|z| ≥ −1 は、対数では書けない
                Side::Num(v) if *v > 0.0 => Some([v.ln(), 0.0, 0.0]),
                _ => None,
            };
            let (a, b) = (form(&sides[k]).ok_or_else(bad)?, form(&sides[k + 1]).ok_or_else(bad)?);
            let less = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            match rel {
                Rel::Lt | Rel::Le => out.push(less),
                Rel::Gt | Rel::Ge => out.push(less.map(|v| -v)),
                _ => return Err(bad()),
            }
        }
    }
    Ok(out)
}

/// 項の並び: 指数の組 → 係数。負の指数もよい
pub(in crate::views) type Terms = BTreeMap<(i32, i32), C>;

/// 多項式の分数
#[derive(Debug, Clone)]
pub(in crate::views) struct Fraction {
    pub top: Terms,
    pub under: Terms,
}

fn put(t: &mut Terms, k: (i32, i32), c: C) {
    let v = t.entry(k).or_insert(C::new(0.0, 0.0));
    *v += c;
    if v.norm() <= 1e-15 * c.norm() {
        t.remove(&k);
    }
}

fn product(a: &Terms, b: &Terms) -> Terms {
    let mut out = Terms::new();
    for (p, c) in a {
        for (q, d) in b {
            put(&mut out, (p.0 + q.0, p.1 + q.1), c * d);
        }
    }
    out
}

fn sum(a: &Terms, b: &Terms, sign: f64) -> Terms {
    let mut out = a.clone();
    b.iter().for_each(|(k, c)| put(&mut out, *k, c * sign));
    out
}

fn whole(c: C) -> Fraction {
    let mut top = Terms::new();
    if c.norm() > 0.0 {
        top.insert((0, 0), c);
    }
    Fraction { top, under: Terms::from([((0, 0), C::new(1.0, 0.0))]) }
}

/// 分母が項 1 つなら、分子に入れる
fn tidy(f: Fraction) -> Fraction {
    if f.under.len() != 1 {
        return f;
    }
    let (k, c) = f.under.iter().next().map(|(k, c)| (*k, *c)).unwrap_or(((0, 0), C::new(1.0, 0.0)));
    Fraction { top: f.top.iter().map(|(p, a)| ((p.0 - k.0, p.1 - k.1), a / c)).collect_tree(), ..whole(C::new(1.0, 0.0)) }
}

/// 割り切れるなら、商
pub(super) fn divided(top: &Terms, under: &Terms) -> Option<Terms> {
    let low = |t: &Terms| (t.keys().map(|k| k.0).min().unwrap_or(0), t.keys().map(|k| k.1).min().unwrap_or(0));
    let (a, b) = (low(top), low(under));
    let (last, lead) = under.iter().next_back()?;
    let size = top.values().map(|c| c.norm()).fold(0.0, f64::max);
    let (mut rest, mut out) = (top.clone(), Terms::new());
    while let Some((k, c)) = rest.iter().next_back().map(|(k, c)| (*k, *c)) {
        let q = (k.0 - last.0, k.1 - last.1);
        // 商の指数は、低い側の差より下がらない
        if q.0 < a.0 - b.0 || q.1 < a.1 - b.1 {
            return None;
        }
        let c = c / lead;
        rest = sum(&rest, &under.iter().map(|(p, d)| ((p.0 + q.0, p.1 + q.1), d * c)).collect_tree(), -1.0);
        rest.remove(&k);
        rest.retain(|_, v| v.norm() > 1e-13 * size);
        out.insert(q, c);
    }
    Some(out)
}

/// 展開した式を、文字 2 つの多項式の分数に
pub(in crate::views) fn fraction(e: &Expr, letters: &[String; 2], params: &Params) -> Result<Fraction, String> {
    let bad = || {
        let [a, b] = [crate::expand::screen_name(&letters[0]), crate::expand::screen_name(&letters[1])];
        format!("{a} と {b} の多項式（分数も可）の等式だけを描けます。共役・絶対値や e^{a}・√{a} のような関数のある式では、列ごとに解の全体を求められません")
    };
    if !letters.iter().any(|n| e.uses_var(n)) {
        return constant(e, params).map(whole).ok_or_else(|| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.retain(|n| !params.contains_key(n));
            if v.is_empty() { "係数が有限の数になりません".to_string() } else { format!("係数の文字 {} が決まっていません。スライダーか定義の行を足してください", v.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ")) }
        });
    }
    let go = |e: &Expr| fraction(e, letters, params);
    let times = |a: Fraction, b: Fraction| tidy(Fraction { top: product(&a.top, &b.top), under: product(&a.under, &b.under) });
    Ok(match e {
        Expr::Var(n) => {
            let k = if *n == letters[0] { (1, 0) } else { (0, 1) };
            Fraction { top: Terms::from([(k, C::new(1.0, 0.0))]), ..whole(C::new(1.0, 0.0)) }
        }
        Expr::Neg(a) => {
            let mut f = go(a)?;
            f.top.values_mut().for_each(|c| *c = -*c);
            f
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let s = if *op == BinOp::Add { 1.0 } else { -1.0 };
            if a.under == b.under {
                Fraction { top: sum(&a.top, &b.top, s), under: a.under }
            } else {
                tidy(Fraction { top: sum(&product(&a.top, &b.under), &product(&b.top, &a.under), s), under: product(&a.under, &b.under) })
            }
        }
        Expr::Bin(BinOp::Mul, a, b) => times(go(a)?, go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let b = go(b)?;
            if b.top.is_empty() {
                return Err("分母が 0 です".into());
            }
            times(go(a)?, Fraction { top: b.under, under: b.top })
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = constant(k, params).filter(|k| k.im == 0.0 && k.re.fract() == 0.0 && k.re.abs() < 1e4).ok_or_else(bad)?.re as i32;
            let mut a = go(a)?;
            if k < 0 {
                if a.top.is_empty() {
                    return Err("分母が 0 です".into());
                }
                a = tidy(Fraction { top: a.under, under: a.top });
            }
            let (mut out, mut n) = (whole(C::new(1.0, 0.0)), k.unsigned_abs());
            while n > 0 {
                if n & 1 == 1 {
                    out = times(out, a.clone());
                }
                n >>= 1;
                if n > 0 {
                    a = times(a.clone(), a);
                }
            }
            out
        }
        _ => return Err(bad()),
    })
}
