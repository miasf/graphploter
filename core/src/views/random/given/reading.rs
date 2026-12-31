//! 分布を決める行の見分けと、命令の文への書き直し（表は [`super`] の頭）。文字の並びだけを見る（値は計算しない）

use super::*;
use crate::generic::Scan;
use crate::views::{matching, split_outside, unwritten};

/// 何を決める行か
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views::random) enum Kind {
    /// 密度 $f_X$
    Density,
    /// とびとびの値の確率 $p_X(k)$・$P(X=k)$
    Mass,
    /// 分布関数 $F_X$
    Below,
}

/// 分布を決める行
#[derive(Debug, Clone, PartialEq)]
pub(in crate::views::random) struct Given {
    /// 名前と引数の文（`X_1`・`x_1`）
    pub names: Vec<String>,
    pub letters: Vec<String>,
    pub kind: Kind,
    /// 右辺（範囲は場合分けの条件。範囲の外は 0）
    pub body: String,
    /// 値の並びを書いた引数（`k=1,2,3,4`）
    pub lists: Vec<(String, Vec<String>)>,
    /// 範囲を書いていないか
    pub bare: bool,
    /// どの引数にも上の端と下の端があるか（1 ≤ k ≤ 6）
    pub ends: bool,
    /// 右辺の式と条件（等高線の文を作る）
    parts: Option<(String, Vec<String>)>,
}

/// いちばん外の `=` で分けた左と右
pub(super) fn equal(line: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut before = ' ';
    for (k, c) in line.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            '=' if depth == 0 => return (!matches!(before, '<' | '>' | '!' | ':')).then(|| (line[..k].trim(), line[k + 1..].trim())),
            '<' | '>' | '∼' | '⇔' | '∈' if depth == 0 => return None,
            _ => {}
        }
        before = c;
    }
    None
}

/// 大文字で始まる名前 1 つ `X`・`X_1`
fn capital(t: &str) -> bool {
    let (h, d) = t.split_once('_').map_or((t, None), |(h, d)| (h, Some(d)));
    h.chars().count() == 1 && h.chars().all(char::is_uppercase) && d.is_none_or(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()))
}

/// 引数の文字 1 つ `x`・`x_1`
fn small(t: &str) -> bool {
    let (h, d) = t.split_once('_').map_or((t, None), |(h, d)| (h, Some(d)));
    h.chars().count() == 1 && h.chars().all(|c| c.is_lowercase() && c.is_alphabetic()) && d.is_none_or(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()))
}

fn list(t: &str, by: char) -> Option<Vec<String>> {
    Some(split_outside(t, by)?.into_iter().map(|a| a.text.trim().to_string()).collect())
}

/// 全体を囲む丸括弧を外す
fn peeled(t: &str) -> &str {
    let t = t.trim();
    let c: Vec<char> = t.chars().collect();
    if c.first() == Some(&'(') && matching(&c, 0) == Some(c.len() - 1) { peeled(&t[1..t.len() - 1]) } else { t }
}

/// 左辺 `f_(X,Y)(x,y)`・`@prob(@cases(1,(X=j)∧(Y=k);0))` の、種類・名前・引数
fn head(left: &str) -> Option<(Kind, Vec<String>, Vec<String>)> {
    let (kind, names, letters) = if let Some(inner) = left.strip_prefix("@prob(").and_then(|r| r.trim().strip_prefix("@cases(1,")).and_then(|r| r.strip_suffix(";0))")) {
        let mut both = (Vec::new(), Vec::new());
        for t in list(inner, '∧')? {
            let (a, b) = peeled(&t).split_once('=').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))?;
            both.0.push(a);
            both.1.push(b);
        }
        (Kind::Mass, both.0, both.1)
    } else {
        let kind = match left.chars().next()? {
            'f' => Kind::Density,
            'p' => Kind::Mass,
            'F' => Kind::Below,
            _ => return None,
        };
        let c: Vec<char> = left.chars().collect();
        if c.get(1) != Some(&'_') || c.get(2) != Some(&'(') {
            return None;
        }
        let close = matching(&c, 2)?;
        let sub: String = c[3..close].iter().collect();
        let args: String = c[close + 1..].iter().collect();
        let args = list(args.trim().strip_prefix('(')?.strip_suffix(')')?, ',')?;
        let mut names = list(&sub, ',')?;
        // f_{XY}(x,y)
        if names.len() == 1 && args.len() > 1 && names[0].chars().count() == args.len() {
            names = names[0].chars().map(String::from).collect();
        }
        (kind, names, args)
    };
    let apart = |v: &[String]| (1..v.len()).all(|k| !v[..k].contains(&v[k]));
    let fine = !names.is_empty() && names.len() == letters.len() && names.iter().all(|n| capital(n)) && letters.iter().all(|l| small(l)) && apart(&names) && apart(&letters);
    // 引数が名前と同じ字か（X と x）、乱数によく使う名前だけ。p_A(x)=det(xI−A)・f_K(x) は、ほかの意味のことが多い
    let usual = names.iter().zip(&letters).all(|(n, l)| n.to_lowercase() == *l) || names.iter().all(|n| matches!(n.split('_').next(), Some("X" | "Y" | "Z" | "W")));
    (fine && usual && !(kind == Kind::Below && names.len() > 1)).then_some((kind, names, letters))
}

/// 文が、引数の文字を使うか
fn uses(text: &str, letter: &str) -> bool {
    has_letter(text, letter) || crate::parser::tokenize(text).is_ok_and(|t| t.iter().any(|t| matches!(&t.tok, Tok::Var(v) if *v == unwritten(letter))))
}

/// 読んだ範囲
#[derive(Default)]
struct Range {
    on: Vec<String>,
    lists: Vec<(String, Vec<String>)>,
    /// とびとびの値と分かる書き方があったか
    whole: bool,
}

impl Range {
    /// 値の並び（… があれば、1 ずつ増えるものだけ）
    fn listed(&mut self, letter: &str, items: Vec<String>) -> Option<()> {
        self.whole = true;
        let Some(dots) = items.iter().position(|t| matches!(t.as_str(), "…" | "⋯" | "...")) else {
            self.lists.push((letter.into(), items));
            return Some(());
        };
        let number = |t: &String| t.parse::<i64>().ok();
        let first = number(items.first().filter(|_| dots > 0)?)?;
        if !(1..dots).all(|k| number(&items[k]) == Some(first + k as i64)) {
            return None;
        }
        self.on.push(format!("{first}<={letter}"));
        match &items[dots + 1..] {
            [] => Some(()),
            [last] => {
                self.on.push(format!("{letter}<={last}"));
                Some(())
            }
            _ => None,
        }
    }

    /// 条件の並びを読む
    fn read(&mut self, conds: &[String], letters: &[String]) -> Option<()> {
        // k=1,2,3,4 は、カンマで切れて届く
        let mut open: Option<(String, Vec<String>)> = None;
        for c in conds {
            let c = peeled(c);
            if !is_condition(c) {
                open.as_mut()?.1.push(c.to_string());
                continue;
            }
            if let Some((l, items)) = open.take() {
                self.listed(&l, items)?;
            }
            if let Some((l, v)) = c.split_once('=').filter(|(l, v)| letters.iter().any(|x| x == l.trim()) && !v.contains(['<', '>', '='])) {
                match v.trim().strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
                    Some(v) => self.listed(l.trim(), list(v, ',')?)?,
                    None => open = Some((l.trim().into(), vec![v.trim().into()])),
                }
                continue;
            }
            match c.split_once('∈') {
                Some((l, set)) => self.inside(l.trim(), set.trim(), letters)?,
                None => self.on.push(c.to_string()),
            }
        }
        match open {
            Some((l, items)) => self.listed(&l, items),
            None => Some(()),
        }
    }

    /// 所属の条件: 有限集合・ℕ・区間・区間の積
    fn inside(&mut self, l: &str, set: &str, letters: &[String]) -> Option<()> {
        if let Some(items) = l.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
            let (items, sets) = (list(items, ',')?, list(set, '×')?);
            return (items.len() == sets.len()).then(|| items.iter().zip(&sets).try_for_each(|(l, s)| self.inside(l, s, letters)))?;
        }
        if !letters.iter().any(|x| x == l) {
            return None;
        }
        if let Some(items) = set.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) {
            return self.listed(l, list(items, ',')?);
        }
        if set == "ℕ" {
            self.whole = true;
            self.on.push(format!("1<={l}"));
            return Some(());
        }
        if set == "ℝ" {
            return Some(());
        }
        let c: Vec<char> = set.chars().collect();
        let (a, b) = (*c.first()?, *c.last()?);
        let (true, true) = (matches!(a, '[' | '('), matches!(b, ']' | ')')) else { return None };
        let ends = list(&c[1..c.len() - 1].iter().collect::<String>(), ',')?;
        let [lo, hi] = ends.as_slice() else { return None };
        if !lo.contains('∞') {
            self.on.push(format!("{lo}{}{l}", if a == '[' { "<=" } else { "<" }));
        }
        if !hi.contains('∞') {
            self.on.push(format!("{l}{}{hi}", if b == ']' { "<=" } else { "<" }));
        }
        Some(())
    }
}

/// 後ろに付けた範囲 `式 (0<=x<=1)` を分ける
fn trailing(body: &str) -> Option<(String, String)> {
    let c: Vec<char> = body.trim().chars().collect();
    (c.last() == Some(&')')).then_some(())?;
    let open = (0..c.len()).rev().filter(|k| c[*k] == '(').find(|k| matching(&c, *k) == Some(c.len() - 1))?;
    let inner: String = c[open + 1..c.len() - 1].iter().collect();
    let first = list(&inner, ',')?;
    let fits = open > 0 && matches!(c[open - 1], ' ' | ')') && first.first().is_some_and(|t| is_condition(t));
    let before: String = c[..open].iter().collect();
    // @cases(…) などの引数でない
    (fits && !before.trim_end().is_empty()).then(|| (before.trim().to_string(), inner))
}

/// 分布を決める形の行を読む（名前がほかの行で決めてあるかは見ない）
fn read(line: &str) -> Option<Given> {
    let line = line.trim();
    let (left, right) = equal(line)?;
    let (kind, names, letters) = head(left)?;
    let mut parts = list(right, ',')?;
    if parts.iter().any(String::is_empty) || parts.is_empty() {
        return None;
    }
    let mut value = parts.remove(0);
    if let Some((v, conds)) = trailing(&value).filter(|_| parts.is_empty()) {
        value = v;
        parts = list(&conds, ',')?;
    }
    // 場合が 1 つだけの場合分けは、範囲つきの式と同じ
    let inner = |v: &str| -> Option<String> {
        let c: Vec<char> = v.trim().chars().collect();
        let t: String = c.iter().collect();
        (t.starts_with("@cases(") && matching(&c, 6) == Some(c.len() - 1)).then(|| c[7..c.len() - 1].iter().collect())
    };
    let mut several = false;
    if let Some(cases) = inner(&value).filter(|_| parts.is_empty()) {
        let cases = list(&cases, ';')?;
        let own = list(cases.first()?, ',')?;
        if own.len() > 1 && (cases.len() == 1 || cases.len() == 2 && cases[1] == "0") {
            value = own[0].clone();
            parts = own[1..].to_vec();
        } else {
            several = true;
            // 場合の外を書いていなければ、0
            if list(cases.last()?, ',')?.len() > 1 {
                value = format!("@cases({};0)", cases.join(";"));
            }
        }
    }
    let mut range = Range::default();
    range.read(&parts, &letters)?;
    let bare = parts.is_empty() && !several;
    let used = letters.iter().any(|l| uses(&value, l));
    if !used && bare || value.contains(['∼', '⇔', '⦃', '∣']) {
        return None;
    }
    let kind = if range.whole { Kind::Mass } else { kind };
    let body = if range.on.is_empty() { value.clone() } else { format!("@cases({value},{};0)", range.on.join(",")) };
    // 上と下の端が、どちらも書いてあるか
    let ends = letters.iter().all(|l| {
        range.lists.iter().any(|t| t.0 == *l) || {
            let chain = |c: &String| {
                let t: Vec<&str> = c.split(['<', '>']).map(|t| t.trim_start_matches('=').trim()).collect();
                let at = t.iter().position(|t| t == l);
                at.map(|k| (k > 0, k + 1 < t.len(), c.contains('>')))
            };
            let sides: Vec<_> = range.on.iter().filter_map(chain).collect();
            sides.iter().any(|(a, b, back)| if *back { *b } else { *a }) && sides.iter().any(|(a, b, back)| if *back { *a } else { *b })
        }
    });
    Some(Given { names, letters, kind, body, lists: range.lists, bare, ends, parts: (!several).then_some((value, range.on)) })
}

impl Given {
    /// 命令の文
    fn text(&self, command: &str) -> String {
        let kind = match self.kind {
            Kind::Density => 0,
            Kind::Mass => 1,
            Kind::Below => 2,
        };
        let mut out = vec![kind.to_string(), u8::from(self.bare).to_string(), u8::from(self.ends).to_string(), self.names.len().to_string()];
        out.extend(self.names.iter().chain(&self.letters).cloned());
        out.push(self.body.clone());
        out.extend(self.lists.iter().map(|(l, v)| format!("@oneof({l},{})", v.join(","))));
        format!("{command}{})", out.join(","))
    }

    /// 命令の文 `command…` を読む
    pub(in crate::views::random) fn parse(line: &str, command: &str) -> Option<Given> {
        let mut all = list(line.trim().strip_prefix(command)?.strip_suffix(')')?, ',')?.into_iter();
        let kind = match all.next()?.as_str() {
            "0" => Kind::Density,
            "1" => Kind::Mass,
            _ => Kind::Below,
        };
        let (bare, ends) = (all.next()? == "1", all.next()? == "1");
        let n: usize = all.next()?.parse().ok()?;
        let names: Vec<String> = all.by_ref().take(n).collect();
        let letters: Vec<String> = all.by_ref().take(n).collect();
        let body = all.next()?;
        let lists = all.map(|t| {
            let mut v = list(t.strip_prefix("@oneof(")?.strip_suffix(')')?, ',')?;
            let l = v.remove(0);
            Some((l, v))
        }).collect::<Option<Vec<_>>>()?;
        Some(Given { names, letters, kind, body, lists, bare, ends, parts: None })
    }

    fn shares(&self, o: &Given) -> bool {
        self.names.iter().any(|n| o.names.contains(n))
    }
}

/// 文の中の変数の名前を替える
pub(super) fn renamed(text: &str, to: &[(String, String)]) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let v = match s.tok(k) {
            Some(Tok::Var(v)) => v.clone(),
            // 引数の文字 i・e は、定数の字句で届く
            Some(Tok::Const(Constant::I)) => "i".into(),
            Some(Tok::Const(Constant::E)) => "e".into(),
            _ => continue,
        };
        let Some((_, new)) = to.iter().find(|t| unwritten(&t.0) == v) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" {new} "));
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 命令に直した行 `line` が分布を決める名前
pub(crate) fn named(line: &str) -> Vec<String> {
    Given::parse(line, LAW).map_or_else(Vec::new, |g| g.names)
}

/// 行 `line` が、名前 `n` の分布を決めているか（命令に直した行）
pub(crate) fn declares(line: &str, n: &str) -> bool {
    Given::parse(line, LAW).is_some_and(|g| g.names.iter().any(|m| m == n))
}

/// 等高線の行 $f_{X,Y}(x,y)=1$ の文
fn level(line: &str, laws: &[Given]) -> Option<String> {
    let (left, right) = equal(line.trim())?;
    let (_, names, letters) = head(left)?;
    if letters.iter().any(|l| uses(right, l)) || right.contains(['∼', '∣', '=', '<', '>', '∈', ',']) {
        return None;
    }
    let g = laws.iter().find(|g| g.kind == Kind::Density && g.names == names)?;
    let to: Vec<(String, String)> = g.letters.iter().cloned().zip(letters).collect();
    Some(match &g.parts {
        Some((value, on)) => std::iter::once(format!("{}={right}", renamed(value, &to))).chain(on.iter().map(|c| renamed(c, &to))).collect::<Vec<_>>().join(","),
        None => format!("{}={right}", renamed(&g.body, &to)),
    })
}

/// 行の全部を見て、分布を決める行を命令に直す（変わらなければ `None`）。[`crate::generic::install`] が、ほかの書き直しより先に呼ぶ
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let marks = ["f_(", "p_(", "F_(", "G_(", "M_(", "@prob(@cases(1,"];
    let before: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let all: Vec<String> = before.iter().cloned().chain(rows.iter().map(|r| r.trim().to_string())).collect();
    if !all.iter().any(|l| l.contains('=') && marks.iter().any(|m| l.starts_with(m))) {
        return None;
    }
    // P(X=k)=… の k がスライダーなら、値 1 つの等式
    let fixed = |l: &str, g: &Given| l.starts_with('@') && g.letters.iter().any(|t| params.contains_key(&unwritten(t)));
    let found: Vec<Option<Given>> = all.iter().map(|l| read(l).filter(|g| !fixed(l, g))).collect();
    // ほかの行で決めた名前: X∼…（X∼f_X は、この行の密度のこと）と、X=…
    let itself = |l: &str| -> Option<String> {
        let (a, b) = l.split_once('∼')?;
        let b = b.trim().trim_start_matches('{').trim_end_matches('}');
        let sub = b.strip_prefix("f_").or_else(|| b.strip_prefix("p_")).or_else(|| b.strip_prefix("F_"))?;
        (peeled(sub) == a.trim() && capital(a.trim())).then(|| a.trim().to_string())
    };
    let drawn = |n: &str| {
        all.iter().filter(|l| itself(l).is_none()).filter_map(|l| l.split_once('∼')).any(|(l, r)| !r.contains('⇔') && l.split(['(', ')', ',', ' ']).any(|w| w == n || w.split_once('_').is_some_and(|(h, _)| h == n)))
    };
    let made = |n: &str| all.iter().find_map(|l| equal(l).filter(|(a, _)| *a == n).map(|p| p.1));
    // 自分で決めた乱数・宣言した乱数から作った名前か
    let mut random: Vec<String> = found.iter().flatten().flat_map(|g| g.names.clone()).filter(|n| made(n).is_none()).collect();
    for l in &all {
        if let Some((a, _)) = l.split_once('∼') {
            random.extend(a.split(['(', ')', ',', ' ']).filter(|t| capital(t)).map(String::from));
        }
    }
    let from_random = |n: &str| made(n).is_some_and(|r| random.iter().any(|m| uses(r, m)));
    let fresh = |g: &Given| g.names.iter().all(|n| !params.contains_key(&unwritten(n)) && !drawn(n) && made(n).is_none());
    // 同じ名前なら、多くの名前をまとめて決めた行・上の行
    let mut laws: Vec<Given> = Vec::new();
    // 右辺が自分の名前を使う F_X(x)=∫f_X(t)dt は、決める行にならない。分布関数より密度の行を先に
    let mut order: Vec<&Given> = found.iter().flatten().filter(|g| fresh(g) && !g.names.iter().any(|n| uses(&g.body, n))).collect();
    order.sort_by_key(|g| (std::cmp::Reverse(g.names.len()), g.kind == Kind::Below));
    for g in order {
        if !laws.iter().any(|l| l.shares(g)) {
            laws.push(g.clone());
        }
    }
    let all_names: Vec<String> = random.iter().cloned().chain(all.iter().filter_map(|l| equal(l)).map(|p| p.0.to_string()).filter(|n| capital(n))).collect();
    let known_name = |n: &String| laws.iter().any(|l| l.names.contains(n)) || drawn(n) || from_random(n);
    // 母数の文字が決まっていない分布 X∼Po(λ) の行は、どの λ でもの文として比べる（textbook/chance/density.rs）
    let lettered = |n: &String| {
        let loose = |v: &String| !params.contains_key(v) && !all.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| unwritten(h.trim()) == *v));
        all.iter().filter_map(|l| l.split_once('∼')).filter(|(a, _)| a.split(',').any(|a| a.trim() == n)).filter_map(|(_, r)| crate::views::random_law(r)).any(|(_, args)| args.iter().any(|a| crate::generic::Scan::new(a).is_some_and(|s| s.names().iter().any(loose))))
    };
    // 1 つの名前の、範囲の無い定数 f_X(x)=1 は、密度がどこでも同じ値の分布（一様分布）なら確かめる行（ほかは等高線）
    let steady = |line: &str| -> Option<String> {
        let (left, right) = equal(line)?;
        let (kind, names, letters) = head(left)?;
        let even = |n: &String| {
            laws.iter().any(|l| l.names == names && l.parts.as_ref().is_some_and(|p| !uses(&p.0, &l.letters[0])))
                || all.iter().filter_map(|l| l.split_once('∼')).any(|(a, b)| a.split(',').any(|a| a.trim() == n) && b.trim_start().starts_with('U') && !b.contains('⦃'))
        };
        if names.len() != 1 || lettered(&names[0]) || kind != Kind::Density || right.contains([',', '∣', '∼', '=', '<', '>']) || !even(&names[0]) || params.contains_key(&unwritten(&names[0])) {
            return None;
        }
        Some(Given { names, letters, kind, body: right.into(), lists: Vec::new(), bare: true, ends: false, parts: None }.text(CHECK))
    };
    // 決めた名前についての、文字を残した主張
    let claim = |line: &str| -> Option<String> {
        let (left, right) = equal(line)?;
        // 母関数・平均の法則を、定義の式のまま書いた行 E[e^{tX}]=e^{t²/2}・E[aX+b]=aE[X]+b: 両辺に出る、ほかで決めていない小文字 1 つ
        if ["@mean(", "@var("].iter().any(|h| left.starts_with(h)) {
            let c: Vec<char> = left.chars().collect();
            let open = c.iter().position(|c| *c == '(')?;
            let inside: String = c[open + 1..c.len() - 1].iter().collect();
            let own = |t: &str| -> Vec<char> {
                let c: Vec<char> = t.chars().collect();
                let word = |k: Option<usize>| k.and_then(|k| c.get(k)).is_some_and(|c| c.is_ascii_lowercase() || matches!(c, '_' | '@'));
                (0..c.len()).filter(|&k| c[k].is_ascii_lowercase() && !matches!(c[k], 'e' | 'i') && !word(k.checked_sub(1)) && !word(Some(k + 1)) && c.get(k + 1) != Some(&'(')).map(|k| c[k]).collect()
            };
            let known = |l: &char| params.contains_key(&l.to_string()) || made(&l.to_string()).is_some();
            let shared = own(right).into_iter().filter(|l| own(&inside).contains(l)).any(|l| !known(&l));
            let whole = matching(&c, open) == Some(c.len() - 1) && list(right, ',').is_some_and(|v| v.len() == 1) && !right.contains(['∼', '⇔', '<', '>', '≤', '≥', '∣']);
            return (whole && shared && !inside.contains(['∣', ';', '=', '<', '>', '≤', '≥']) && all_names.iter().any(|n| uses(&inside, n) && known_name(n))).then(|| format!("{CLAIM}{left},{right})"));
        }
        let c: Vec<char> = left.chars().collect();
        if !matches!(c.first(), Some('f' | 'p' | 'F' | 'G' | 'M')) || c.get(1) != Some(&'_') || c.get(2) != Some(&'(') {
            return None;
        }
        let close = matching(&c, 2)?;
        let (sub, args): (String, String) = (c[3..close].iter().collect(), c[close + 1..].iter().collect());
        let args = args.trim().strip_prefix('(')?.strip_suffix(')')?;
        let letters: Vec<&str> = args.split([',', '∣']).map(str::trim).collect();
        let about = |q: &str| all_names.iter().any(|n| uses(q, n) && known_name(n));
        let whole = list(right, ',').is_some_and(|v| v.len() == 1) && !right.contains(['∼', '⇔']);
        let own = matches!(c[0], 'G' | 'M') || sub.contains(['∣', '+', '-', '^', '*']);
        (own && whole && letters.iter().all(|l| small(l)) && sub.split(['∣', ',']).all(about) && letters.iter().any(|l| uses(right, l))).then(|| format!("{CLAIM}{left},{right})"))
    };
    let put = |line: &str, g: &Option<Given>| -> Option<String> {
        if let Some(n) = itself(line) {
            return laws.iter().find(|l| l.names == [n.clone()]).map(|l| l.text(LAW));
        }
        match g {
            Some(g) if laws.contains(g) => Some(g.text(LAW)),
            Some(g) if g.names.iter().any(lettered) => None,
            Some(g) if g.names.iter().all(known_name) && !g.names.iter().any(|n| params.contains_key(&unwritten(n))) => Some(g.text(CHECK)),
            Some(_) => None,
            None => steady(line).or_else(|| level(line, &laws)).or_else(|| claim(line)),
        }
    };
    let mut changed = false;
    let mut out = Vec::new();
    for (k, l) in all.iter().enumerate() {
        let new = put(l, &found[k]);
        changed |= new.is_some();
        let new = new.unwrap_or_else(|| l.clone());
        if k < before.len() {
            out.push(new);
        } else if new != *l {
            rows[k - before.len()] = new;
        }
    }
    changed.then(|| out.join("\n"))
}

/// 引き受けた行（分布を決める行と、確かめる行）
pub(in crate::views::random) fn claimed(line: &str) -> Option<(Vec<String>, Option<Given>)> {
    if let Some(g) = Given::parse(line, LAW) {
        // 代表の名前は # で始める: 同じ X を決める行が 2 つあっても、画面が「隠れた定義」とみて片方を渡さなくなることがないように
        let own = std::iter::once(format!("#law{}", g.names.join(","))).chain(g.names.iter().map(|n| unwritten(n)));
        return Some((own.collect(), Some(g)));
    }
    let check = line.starts_with(CLAIM) || Given::parse(line, CHECK).is_some();
    check.then(|| (vec![format!("#check{}", fieldnum::rng::name_id(line))], None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law(line: &str) -> String {
        let mut rows = [line.to_string()];
        open(line, &mut rows, &Params::new());
        rows[0].clone()
    }

    /// 同じ分布を決めるどの書き方も、同じ文になる
    #[test]
    fn spellings_of_a_law() {
        let want = "@givenlaw(0,0,1,2,X,Y,x,y,@cases(x+y,0<=x<=1,0<=y<=1;0))";
        for t in ["f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1", "f_(XY)(x,y)= @cases(x+y,0<=x<=1,0<=y<=1)", "f_(X,Y)(x,y)= @cases(x+y, 0<=x<=1,0<=y<=1; 0)", "f_(X,Y)(x,y)=x+y (0<=x<=1,0<=y<=1)"] {
            assert_eq!(law(t), want, "{t}");
        }
        let want = "@givenlaw(1,0,1,1,X,k,((k)/(10)),@oneof(k,1,2,3,4))";
        for t in ["p_(X)(k)=((k)/(10)), k=[1,2,3,4]", "p_(X)(k)=((k)/(10)) (k=1,2,3,4)", "p_(X)(k)= @cases(((k)/(10)),k∈⦃1,2,3,4⦄)", "@prob(@cases(1,X=k;0)) =((k)/(10)), k=[1,2,3,4]"] {
            assert_eq!(law(t), want, "{t}");
        }
        assert_eq!(law("p_(X)(k)=((1)/(2^(k))) (k=1,2,…)"), "@givenlaw(1,0,0,1,X,k,@cases(((1)/(2^(k))),1<=k;0))");
        assert_eq!(law("p_(X)(k)=((1)/(6)), k=[1,2,…,6]"), "@givenlaw(1,0,1,1,X,k,@cases(((1)/(6)),1<=k,k<=6;0))");
    }

    /// 分布でない行は、そのまま
    #[test]
    fn other_lines_stay() {
        for t in ["f_(n)(x)=x^(n)", "p_(A)(x)=x^(2)-3x+2", "f(x)=2x", "f_(X)(1)=2", "f_(X,Y)(x,y)=1", "F_(n+1)(x)=F_(n)(x)+x", "f_(K)(x)=x"] {
            assert_eq!(law(t), t);
        }
    }

    /// 等高線と、確かめる行
    #[test]
    fn rows_that_follow_a_law() {
        let read = |src: &str, row: &str| {
            let mut rows = [row.to_string()];
            open(src, &mut rows, &Params::new());
            rows[0].clone()
        };
        assert_eq!(read("f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1", "f_(X,Y)(x,y)=1").replace(' ', ""), "x+y=1,0<=x<=1,0<=y<=1");
        assert!(read("f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1", "f_(Y∣X)(y∣x)=((x+y)/(x+1/2))").starts_with(CLAIM));
        assert!(read("p_(X)(k)=((k)/(10)), k=[1,2,3,4]", "G_(X)(s)=s").starts_with(CLAIM));
        assert_eq!(read("X∼U(0,1)", "f_(X+1)(z)=0.5"), "f_(X+1)(z)=0.5");
        assert!(read("X∼U(0,1)", "f_(X)(x)=2x").starts_with(CHECK));
        assert!(read("f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1", "f_(X)(x)=x+((1)/(2)),0<=x<=1").starts_with(CHECK));
        assert!(read("X∼U(0,1)\nY=X^(2)", "f_(Y)(y)=1,0<y<1").starts_with(CHECK));
    }
}
