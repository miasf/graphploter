//! 行の文の中の、$T$ の中の演算・有限集合の逆像・位相を作る式・開集合を動く条件の集合を、計算した有限集合か、定義の式に直す（[`settle`]）。
//!
//! | 文 | 書いた形 |
//! |---|---|
//! | `@relcl(T) (A)`・`@relint(T)`・`@relbd(T)`・`@relext(T)`・`{der_T} (A)`・`@diff(T) A` | $\operatorname{cl}_T(A)$・$\operatorname{int}_T$・$\operatorname{bd}_T$・$\operatorname{ext}_T$・$\operatorname{der}_T(A)$・$\partial_TA$（添字は $T$・$S=(X,T)$ の $S$・台 $X$） |
//! | `conj(A)`・`@cl(A)`・`@interior(A)`・`A^(°)`・`∂A`・`@ext(A)`・`A'` | 添字の無い形。空間の行が 1 つだけで $A\subseteq X$ のときだけ |
//! | `f^(-1)(U)` | 有限集合の中だけの逆像。定義域は、写像の行か空間の行から |
//! | `{top}_(X)(B)`・`{top_X} (B)` | $B$ を含むいちばん小さい位相 |
//! | `⦃x∣(x∈X)∧(@forall(U∈T) …)⦄` | 開集合を動く条件で選んだ、元の集合 |

use super::super::set_of_sets::{self, bare, braced, holds_sets, matching, name_of, point_of, split, value_of, Item, Set};
use super::{generated, item_text, sheet, written, Op, Pair, Sheet, Space, OPENS};
use crate::eval::Params;
use crate::expand::{Defs, Installed};
use crate::parser::Tok;

/// まだ計算していない行の名前を使っている
const PENDING: &str = "@pending";
/// 定義の式で動かす開集合・元の文字
const OPEN: &str = "{topu}";
const POINT: &str = "{topp}";

/// 両側が集合の記号
const BESIDE: [char; 10] = ['=', '≠', '⊆', '⊂', '⊇', '⊃', '∪', '∩', '∖', '△'];

/// 直す形があるかもしれない文か（字の並びだけ）
fn maybe(line: &str) -> bool {
    ["@relcl(", "@relint(", "@relbd(", "@relext(", "{der_", "@diff(", "conj(", "@cl", "@interior", "@ext", "∂", "^(°)", "{top", "^(-1)", "'"].iter().any(|w| line.contains(w)) || line.contains('⦃') && line.contains('∣')
}

/// 文の中の名前
fn words(text: &str) -> Vec<String> {
    // @cupof などの命令は、字句に分けられないので外す
    let mut plain = String::new();
    let mut rest = text;
    while let Some(k) = rest.find('@') {
        plain.push_str(&rest[..k]);
        plain.push(' ');
        rest = rest[k + 1..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
    }
    plain.push_str(rest);
    crate::parser::tokenize(&plain).unwrap_or_default().into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect()
}

/// 文の中で束縛した文字: ∀・∃ の文字、条件の集合の動く文字、関係・関数の定義の頭
fn binders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for q in ["@forall(", "@exists(", "@unique("] {
        for (k, _) in text.match_indices(q) {
            let rest = &text[k + q.len()..];
            out.extend(words(rest.split(['∈', '⊆', ';', ')']).next().unwrap_or("")));
        }
    }
    for (k, _) in text.match_indices('⦃') {
        let Some(end) = matching(&text[k..]) else { continue };
        let inner = &text[k + '⦃'.len_utf8()..k + end];
        let [head, cond] = split(inner, |c| c == '∣')[..] else { continue };
        match head.split_once(['∈', '⊆']) {
            Some((n, _)) => out.extend(words(n)),
            None => {
                let ranges: Vec<String> = set_of_sets::conjuncts(cond).iter().filter_map(|c| name_of(bare(c).split(['∈', '⊆', '⊂']).next()?)).collect();
                out.extend(words(head).into_iter().filter(|n| ranges.contains(n)));
            }
        }
    }
    if let Some((head, _)) = text.split_once('⇔').filter(|(h, _)| !h.contains(['@', '∈', '⦃', '='])|| h.contains("<=") || h.contains(">=")) {
        out.extend(words(head));
    }
    // 関数の定義 g(y)=…
    if let Some((head, _)) = text.split_once('=').filter(|(h, _)| h.trim().ends_with(')') && !h.contains(['@', '∈', '⦃', '⇔'])) {
        if let Some(k) = head.find('(').filter(|k| *k > 0 && name_of(&head[..*k]).is_some_and(|n| !["top", "Top", "der_"].iter().any(|w| n.starts_with(w)))) {
            out.extend(words(&head[k..]));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// 直した文に付ける注と、使った名前
#[derive(Default)]
struct Told {
    notes: Vec<String>,
    used: Vec<String>,
}

impl Told {
    fn note(&mut self, t: String) {
        if !self.notes.contains(&t) {
            self.notes.push(t);
        }
    }
}

struct Page {
    sheet: Sheet,
    /// まだ計算していない行の名前
    pending: Vec<String>,
    /// 定義の行（名前と右辺）
    lines: Vec<(String, String)>,
    /// 数直線の無限集合の行がある（添字の無い閉包が、どちらの中か決まらない）
    line_sets: std::cell::OnceCell<bool>,
}

/// 演算を取る所の空間
struct Place {
    space: Space,
    /// 台と族の、計算エンジンの文
    x: String,
    t: String,
}

impl Page {
    fn new(src: &[String], sheet: Sheet, pending: Vec<String>) -> Page {
        let lines = src.iter().filter_map(|l| l.split_once('=')).filter_map(|(h, r)| Some((name_of(h)?, r.trim().to_string()))).collect();
        Page { sheet, pending, lines, line_sets: std::cell::OnceCell::new() }
    }

    fn value(&self, text: &str) -> Result<Set, String> {
        if words(text).iter().any(|w| self.pending.contains(w)) {
            return Err(PENDING.into());
        }
        value_of(text)
    }

    /// 演算の引数の値。1 要素の波括弧・並べた数は、保存した行では丸括弧の数で届く
    fn argument(&self, text: &str) -> Result<Set, String> {
        let t = bare(text);
        let set = braces(t);
        match self.value(&set) {
            Err(e) if e != PENDING => {
                // A=(2) と保存した {2}
                let saved = name_of(t).and_then(|n| self.lines.iter().find(|l| l.0 == n)).filter(|l| l.1.starts_with('(') && !l.1.contains('⦃')).map(|l| braces_of_saved(&l.1));
                saved.map_or(Err(e), |s| self.value(&s))
            }
            r => r,
        }
    }

    fn place(&self, p: &Pair) -> Result<Place, String> {
        let space = Space::new(&self.value(&p.first)?, &self.value(&p.second)?).map_err(|e| format!("{}: {e}", p.shown()))?;
        let space = space.checked(&p.shown())?;
        Ok(Place { space, x: format!("({})", p.first), t: format!("({})", p.second) })
    }

    /// 空間の行 1 つか（同じ台と族の行は 1 つと数える）。族でない組 $(X,d)$ は数えない
    fn spaces(&self) -> Result<Vec<&Pair>, String> {
        let mut out: Vec<&Pair> = Vec::new();
        for p in &self.sheet.pairs {
            if words(&p.first).iter().chain(&words(&p.second)).any(|w| self.pending.contains(w)) {
                return Err(PENDING.into());
            }
            if p.is_space() && !out.iter().any(|q| q.first == p.first && q.second == p.second) {
                out.push(p);
            }
        }
        Ok(out)
    }

    /// 添字 `T`・`S`・`X` の空間。族でも空間の名前でもなければ None
    fn indexed(&self, index: &str, told: &mut Told) -> Result<Option<Place>, String> {
        let n = name_of(bare(index));
        if n.as_ref().is_some_and(|n| self.pending.contains(n)) {
            return Err(PENDING.into());
        }
        let spaces = self.spaces()?;
        if let Some(p) = self.sheet.pairs.iter().find(|p| p.name.is_some() && p.name == n) {
            told.used.push(p.key());
            return if p.is_space() { self.place(p).map(Some) } else { Ok(None) };
        }
        let same = |t: &str| bare(t) == bare(index);
        let by: Vec<&&Pair> = spaces.iter().filter(|p| same(&p.second)).collect();
        if by.len() > 1 {
            return Err(format!("{} を族に持つ空間の行が 2 つあります（S=(X,T) と名前を付けて、cl の添字に S と書いてください）", written(index)));
        }
        // 台の名前 cl_X(A)
        let by = if by.is_empty() { spaces.iter().filter(|p| same(&p.first)).collect() } else { by };
        if let [p] = by[..] {
            told.used.push(p.key());
            return self.place(p).map(Some);
        }
        if by.len() > 1 {
            return Err(format!("{} の位相が 2 つ以上あります。族の名前を添字に書いてください", written(index)));
        }
        if !holds_sets(index) {
            return Ok(None);
        }
        // 空間の行が無ければ、台は開集合を全部合わせたもの（位相なら、いつもそう）
        let t = self.value(index)?;
        let mut x = Set::empty();
        for i in t.listed()?.items().unwrap_or_default() {
            if let Item::Set(u) = i {
                x = x.combine('∪', u)?;
            }
        }
        let space = Space::new(&x, &t)?.checked(&written(index))?;
        let x = space.text(space.whole())?;
        Ok(Some(Place { space, x: format!("({x})"), t: format!("({index})") }))
    }

    /// 添字の無い演算の空間: 空間の行が 1 つだけのとき。`fits`: 引数がその台の部分集合か
    fn only(&self, told: &mut Told, fits: impl Fn(&Space) -> bool) -> Result<Option<Place>, String> {
        let spaces = self.spaces()?;
        let mut near = Vec::new();
        for p in &spaces {
            let space = Space::new(&self.value(&p.first)?, &self.value(&p.second)?);
            if space.as_ref().is_ok_and(&fits) {
                near.push((*p, space?));
            }
        }
        let Some((first, space)) = near.first() else { return Ok(None) };
        told.used.extend(spaces.iter().map(|p| p.key()).chain(spaces.iter().flat_map(|p| [&p.first, &p.second]).filter_map(|n| name_of(n))));
        // 文字の元は、ℝ の中では読めない
        let letters = space.names.iter().any(|n| n.contains(char::is_alphabetic));
        let line = *self.line_sets.get_or_init(|| self.lines.iter().any(|l| crate::expand::is_set_name(&l.0) && value_of(&l.0).is_ok_and(|s| matches!(s, Set::Region(_)))));
        if spaces.len() == 1 && (letters || !line) {
            told.note(format!("{} の中で読みました", first.shown()));
            return self.place(first).map(Some);
        }
        let how = "cl・int・∂ の添字に、族の名前を書いてください";
        if letters {
            return Err(format!("どの位相の中か決まりません（空間の行が {} つあります。{how}）", spaces.len()));
        }
        told.note(format!("ℝ の中で読みました（{} の中で読むなら、{how}）", first.shown()));
        Ok(None)
    }

    /// 演算を掛けた文。空間が決まらず、今までの読みのままにするなら None
    fn apply(&self, op: Op, index: Option<&str>, raw: &str, bound: &[String], told: &mut Told) -> Result<Option<String>, String> {
        let free = open(raw, bound);
        if let (None, false) = (index, free) {
            // 数・行列の共役・微分 f' など、集合でない引数は、今までの読みのまま
            match self.argument(raw) {
                Err(e) if e == PENDING => return Err(e),
                Err(_) => return Ok(None),
                Ok(s) if s.items().is_none_or(|v| v.iter().any(|i| matches!(i, Item::Set(_)))) => return Ok(None),
                Ok(_) => {}
            }
        }
        let place = match index {
            Some(t) => self.indexed(t, told)?,
            None if free => self.only(told, |_| true)?,
            None => {
                let a = self.argument(raw)?;
                let place = self.only(told, |s| s.code(&a).is_ok())?;
                if place.is_none() && a.text().contains(char::is_alphabetic) {
                    return Err(format!("{} は、位相を決めてある台の部分集合ではありません", a.text()));
                }
                place
            }
        };
        let Some(Place { space, x, t }) = place else { return Ok(None) };
        let arg = self.rewrite(raw, bound, told)?;
        if free {
            return Ok(Some(defined(op, &x, &t, &format!("({})", braces(bare(&arg))))));
        }
        let a = self.argument(&arg)?;
        let shown = || if name_of(bare(raw)).is_some() { written(bare(raw)) } else { a.text() };
        let code = space.code(&a).map_err(|e| format!("{} は台の部分集合ではありません（{e}）", shown()))?;
        let points: Vec<&Item> = space.members(space.apply(op, code)).map(|k| &space.points[k]).collect();
        finite(&points).map(Some)
    }

    /// `f^(-1)(U)`。有限集合の写像と決まらなければ None
    fn preimage(&self, f: &str, raw: &str, bound: &[String], line: &str, told: &mut Told) -> Result<Option<String>, String> {
        let name = name_of(f).unwrap_or_default();
        let free = open(raw, bound);
        let spaces = self.spaces()?;
        if !free && spaces.is_empty() && !self.sheet.arrows.iter().any(|a| a.0 == name) {
            return Ok(None);
        }
        // ∀U∈T の U のように、集合の族を動く文字だけ
        if free && !words(raw).iter().any(|w| over(line, w).is_some_and(holds_sets)) {
            return Ok(None);
        }
        if self.pending.contains(&name) {
            return Err(PENDING.into());
        }
        let target = if free { None } else {
            match self.argument(raw) {
                Err(e) if e == PENDING => return Err(e),
                Ok(s) if s.items().is_some_and(|v| !v.iter().any(|i| matches!(i, Item::Set(_)))) => Some(s),
                _ => return Ok(None),
            }
        };
        let table = value_of(f).ok().filter(|s| s.items().is_some_and(|v| !v.is_empty() && v.iter().all(|i| matches!(i, Item::Point(p) if p.len() > 1))));
        // 定義域: 写像の行 → 逆像が入るかを聞いた族 f^(-1)(U)∈S の台 → 空間の行が 1 つなら、その台
        let declared: Vec<&(String, String, String)> = self.sheet.arrows.iter().filter(|a| a.0 == name).collect();
        let domain = if let [a, ..] = declared[..] {
            told.used.push(format!("{}:{}→{}", a.0, a.1, a.2));
            super::side(&a.1).map_or_else(|| a.1.clone(), |p| p.first)
        } else if let Some(p) = asked(line, f, raw).and_then(|t| spaces.iter().find(|p| p.second == t)) {
            told.used.push(p.key());
            p.first.clone()
        } else if let Some(t) = asked(line, f, raw).filter(|t| holds_sets(t)) {
            format!("@cupof {t}")
        } else if let [p] = spaces[..] {
            told.used.push(p.key());
            p.first.clone()
        } else {
            return Err(format!("{} の定義域が決まりません（{0}:(X,S)→(Y,T) の行を足してください）", written(f)));
        };
        let arg = self.rewrite(raw, bound, told)?;
        let points = super::points_of(&self.value(&domain)?)?;
        let values = super::maps::values(f, &points, table.as_ref())?;
        let Some(target) = target else {
            // 点ごとに「p = 1 なら f(1)∈U」を並べる
            let one = |(p, y): (&Item, &Item)| Ok(format!("∧({POINT}∈⦃{}⦄⇒{}∈({arg}))", item_text(p)?, item_text(y)?));
            let rules = points.iter().zip(&values).map(one).collect::<Result<String, String>>()?;
            return Ok(Some(format!("⦃{POINT}∣({POINT}∈({domain})){rules}⦄")));
        };
        let mut out = Vec::new();
        for (p, y) in points.iter().zip(values) {
            if target.has(&y) == Some(true) {
                out.push(p);
            }
        }
        finite(&out).map(Some)
    }

    /// `{top}_(X)(B)`: B を含むいちばん小さい位相
    fn generated(&self, x: &str, raw: &str, bound: &[String], told: &mut Told) -> Result<String, String> {
        if open(raw, bound) || open(x, bound) {
            return Err("top の中には、∀・∃ などで動く文字を書けません（族に名前を付けてください）".into());
        }
        let b = self.rewrite(raw, bound, told)?;
        let family = if b.trim() == "∅" { Set::empty() } else { self.value(&b)? };
        let s = Space::new(&self.value(x)?, &family).map_err(|e| format!("top: {e}"))?;
        let all = generated(&s.sets, s.whole()).ok_or_else(|| format!("計算が大きすぎます（作られる位相の集合が {OPENS} 個を超えます）"))?;
        Ok(format!("⦃{}⦄", all.iter().map(|c| s.text(*c)).collect::<Result<Vec<_>, _>>()?.join(",")))
    }

    /// 文の中の、直す形を直した文
    fn rewrite(&self, text: &str, bound: &[String], told: &mut Told) -> Result<String, String> {
        let mut out = String::new();
        let mut at = 0;
        while at < text.len() {
            let rest = &text[at..];
            if let Some((len, new)) = self.token(rest, out.chars().last(), text, bound, told)? {
                let set = new.contains(['⦃', '∅']);
                if set {
                    out = before_set(&out);
                }
                out.push_str(&new);
                at += len;
                // 集合の隣の {1}（小数部分と同じ字で届く。文書 42 の D2）
                let after = text[at..].trim_start();
                if let (true, Some(c)) = (set, after.chars().next().filter(|c| BESIDE.contains(c))) {
                    let r = after[c.len_utf8()..].trim_start();
                    if let Some(end) = r.strip_prefix("@fracpart").and_then(matching) {
                        let end = "@fracpart".len() + end + 1;
                        out.push(c);
                        out.push_str(&braces(&r[..end]));
                        at = text.len() - r.len() + end;
                    }
                }
                continue;
            }
            // 名前は途中から見ない
            let len = name_len(rest).unwrap_or_else(|| rest.chars().next().map_or(1, char::len_utf8));
            out.push_str(&rest[..len]);
            at += len;
        }
        Ok(out)
    }

    /// 文の頭の、直す形の長さと、直した文
    fn token(&self, rest: &str, before: Option<char>, line: &str, bound: &[String], told: &mut Told) -> Result<Option<(usize, String)>, String> {
        // 添字つき
        for (head, op) in [("@relcl(", Op::Closure), ("@relint(", Op::Interior), ("@relbd(", Op::Boundary), ("@relext(", Op::Exterior), ("@diff(", Op::Boundary)] {
            if !rest.starts_with(head) {
                continue;
            }
            let open = head.len() - 1;
            let Some(end) = matching(&rest[open..]) else { return Ok(None) };
            let after = open + end + 1;
            let Some(len) = operand(&rest[after..]) else { return Ok(None) };
            // 添字に、作った位相 top_X(B) を直に書いた形
            let index = self.rewrite(&rest[open + 1..open + end], bound, told)?;
            let new = self.apply(op, Some(&index), &rest[after..after + len], bound, told)?;
            return Ok(new.map(|t| (after + len, t)));
        }
        if let Some((index, after)) = rest.strip_prefix("{der_").and_then(|r| r.split_once('}')).map(|(i, r)| (i, rest.len() - r.len())) {
            let Some(len) = operand(&rest[after..]) else { return Ok(None) };
            let index = if index.contains('_') { format!("{{{index}}}") } else { index.to_string() };
            let new = self.apply(Op::Derived, Some(&index), &rest[after..after + len], bound, told)?;
            return Ok(new.map(|t| (after + len, t)));
        }
        if rest.starts_with("{top") && !crate::expand::is_defined("top") {
            let found = match (rest.strip_prefix("{top_").and_then(|r| r.split_once('}')), rest.strip_prefix("{top}_")) {
                (Some((x, r)), _) => Some((if x.contains('_') { format!("{{{x}}}") } else { x.to_string() }, r)),
                (_, Some(r)) => crate::views::set_of_sets::round(r).map(|e| (r[1..e].to_string(), &r[e + 1..])),
                _ => None,
            };
            if let Some((x, r)) = found {
                let after = rest.len() - r.len();
                let len = operand(r).ok_or("top の後ろに、部分集合を並べた族を書いてください（top_X({U, V}) の形）")?;
                return Ok(Some((after + len, self.generated(&x, &r[..len], bound, told)?)));
            }
        }
        // 個数 |cl_T(A)|・#cl_T(A)
        for head in ["abs(", "{count}"] {
            let after = head.trim_end_matches('(').len();
            let Some(len) = rest.starts_with(head).then(|| operand(&rest[after..])).flatten() else { continue };
            let raw = bare(rest[after..after + len].trim());
            if open(raw, bound) {
                continue;
            }
            let new = self.rewrite(raw, bound, told)?;
            if new != raw {
                if let Some(n) = self.value(&new).ok().and_then(|s| s.items().filter(|v| !v.iter().any(|i| matches!(i, Item::Set(_)))).map(<[Item]>::len)) {
                    return Ok(Some((after + len, format!("({n})"))));
                }
            }
        }
        // 添字の無い形
        if !self.sheet.pairs.is_empty() {
            for (head, op) in [("conj(", Op::Closure), ("@cl", Op::Closure), ("@interior", Op::Interior), ("@ext", Op::Exterior), ("∂", Op::Boundary)] {
                if !rest.starts_with(head) || before.is_some_and(char::is_alphanumeric) && head == "conj(" {
                    continue;
                }
                let after = head.trim_end_matches('(').len();
                if rest[after..].starts_with(|c: char| c.is_alphanumeric()) && head.starts_with('@') {
                    continue;
                }
                let Some(len) = operand(&rest[after..]) else { continue };
                let new = self.apply(op, None, &rest[after..after + len], bound, told)?;
                return Ok(new.map(|t| (after + len, t)));
            }
        }
        // 名前か括弧の後ろに付く形 A^(°)・A'・f^(-1)(U)
        let group = |r: &str| r.starts_with(['(', '⦃']).then(|| matching(r).map(|e| e + r[e..].chars().next().map_or(1, char::len_utf8))).flatten();
        let word = name_len(rest).filter(|_| !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '@'));
        if let Some(len) = word.or_else(|| group(rest)) {
            let (first, tail) = rest.split_at(len);
            let mark = [("^(°)", Op::Interior), ("'", Op::Derived)].into_iter().find(|(m, _)| tail.starts_with(m) && !tail[m.len()..].starts_with(['(', '\'']));
            if let (Some((m, op)), false) = (mark, self.sheet.pairs.is_empty()) {
                if let Some(t) = self.apply(op, None, first, bound, told)? {
                    return Ok(Some((len + m.len(), t)));
                }
            }
            if let (Some(_), Some(r)) = (word, tail.strip_prefix("^(-1)")) {
                if let Some(n) = group(r) {
                    let new = self.preimage(first, &r[..n], bound, line, told)?;
                    return Ok(new.map(|t| (rest.len() - r.len() + n, t)));
                }
            }
        }
        // 開集合を動く条件の集合
        if rest.starts_with('⦃') {
            let Some(len) = group(rest) else { return Ok(None) };
            let raw = &rest[..len];
            if open(raw, bound) || !set_of_sets::over_families(raw) {
                return Ok(None);
            }
            let inner = format!("⦃{}⦄", self.rewrite(braced(raw).unwrap_or(""), &all_binders(raw, bound), told)?);
            let Ok(s) = self.value(&inner) else { return Ok(None) };
            let Some(items) = s.items().filter(|v| !v.iter().any(|i| matches!(i, Item::Set(_)))) else { return Ok(None) };
            return Ok(finite(&items.iter().collect::<Vec<_>>()).ok().map(|t| (len, t)));
        }
        Ok(None)
    }

    /// 行 1 つ。定義の行の左辺はそのまま
    fn line(&self, line: &str, told: &mut Told) -> Result<String, String> {
        let bound = binders(line);
        let head = line.split_once('=').filter(|(h, r)| name_of(h).is_some() && !r.starts_with('=')).map_or(0, |(h, _)| h.len() + 1);
        Ok(format!("{}{}", &line[..head], self.rewrite(&line[head..], &bound, told)?))
    }
}

fn all_binders(text: &str, bound: &[String]) -> Vec<String> {
    binders(text).into_iter().chain(bound.iter().cloned()).collect()
}

/// ∀・∃ で束縛した文字 `n` の動く範囲
fn over<'t>(line: &'t str, n: &str) -> Option<&'t str> {
    ["@forall(", "@exists(", "@unique("].iter().flat_map(|q| line.match_indices(q).map(|(k, q)| k + q.len() - 1)).find_map(|k| {
        let (v, range) = line[k + 1..k + matching(&line[k..])?].split_once('∈')?;
        (name_of(v)? == n).then_some(range)
    })
}

/// 文の中の `f^(-1)(U)∈S` の S
fn asked<'t>(line: &'t str, f: &str, raw: &str) -> Option<&'t str> {
    let head = format!("{f}^(-1){raw}");
    let rest = line[line.find(&head)? + head.len()..].trim_start().strip_prefix('∈')?.trim_start();
    Some(&rest[..name_len(rest)?])
}

/// 外で束縛した文字が入っているか
fn open(text: &str, bound: &[String]) -> bool {
    let own = binders(text);
    words(text).iter().any(|w| bound.contains(w) && !own.contains(w))
}

/// 名前（`A`・`A_1`・`{cal_F}`・英字の並び）の長さ
fn name_len(t: &str) -> Option<usize> {
    let first = t.chars().next()?;
    if first == '{' {
        let end = t.find('}')?;
        return t[1..end].chars().all(|c| c.is_alphanumeric() || c == '_').then_some(end + 1);
    }
    if !first.is_alphabetic() || "∈ℝℤℕℚℂ".contains(first) {
        return None;
    }
    let word = t.find(|c: char| !c.is_alphabetic()).unwrap_or(t.len());
    // 添字 A_1
    let digits = t[word..].strip_prefix('_').map_or(0, |r| r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit()).len());
    Some(if digits > 0 { word + 1 + digits } else { word })
}

/// 演算の後ろの引数の長さ（括弧・波括弧・名前・続く演算）
fn operand(t: &str) -> Option<usize> {
    let r = t.trim_start();
    let skip = t.len() - r.len();
    let group = |r: &str| matching(r).map(|e| e + r[e..].chars().next().map_or(1, char::len_utf8));
    if r.starts_with(['(', '⦃']) {
        return Some(skip + group(r)?);
    }
    if r.starts_with('∅') {
        return Some(skip + '∅'.len_utf8());
    }
    for head in ["@relcl", "@relint", "@relbd", "@relext", "@diff", "conj", "@cl", "@interior", "@ext", "@fracpart", "∂"] {
        if let Some(a) = r.strip_prefix(head) {
            let indexed = head.starts_with("@rel") || head == "@diff";
            let first = if indexed || head == "conj" { group(a)? } else { 0 };
            let more = if head == "conj" { 0 } else { operand(&a[first..])? };
            return Some(skip + head.len() + first + more);
        }
    }
    Some(skip + name_len(r)?)
}

/// 集合に直した所のすぐ左が `@fracpart(1)=` なら、`⦃1⦄=` に
fn before_set(out: &str) -> String {
    let t = out.trim_end();
    let Some(c) = t.chars().last().filter(|c| BESIDE.contains(c)) else { return out.into() };
    let left = t[..t.len() - c.len_utf8()].trim_end();
    match left.rfind("@fracpart") {
        Some(k) if matching(&left[k + "@fracpart".len()..]) == Some(left.len() - k - "@fracpart".len() - 1) => format!("{}{}{c}", &left[..k], braces(&left[k..])),
        _ => out.into(),
    }
}

/// 計算した有限集合の文。元が 1 つでも、保存した行でも、小数部分や数の並びと読まれない形
fn finite(items: &[&Item]) -> Result<String, String> {
    let v: Vec<String> = items.iter().map(|i| item_text(i)).collect::<Result<_, _>>()?;
    let plane = items.iter().any(|i| matches!(i, Item::Point(p) if p.len() > 1));
    Ok(if v.is_empty() { "∅".into() } else if plane { format!("(⦃{}⦄)", v.join(",")) } else { format!("⦃q∣q∈⦃{}⦄⦄", v.join(",")) })
}

/// 小数部分と同じ字の `@fracpart(2)`・並べた数 `(1,2)` を、集合の波括弧に
fn braces(t: &str) -> String {
    let t = t.trim();
    if let Some(r) = t.strip_prefix("@fracpart").filter(|r| matching(r) == Some(r.len() - 1)) {
        return format!("⦃{}⦄", &r[1..r.len() - 1]);
    }
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() > 1 {
        return format!("⦃{}⦄", &t[1..t.len() - 1]);
    }
    t.to_string()
}

/// 名前に付けて保存した `(2)`・`(1,2)` の波括弧
fn braces_of_saved(t: &str) -> String {
    let t = t.trim();
    if matching(t) == Some(t.len() - 1) { format!("⦃{}⦄", &t[1..t.len() - 1]) } else { t.to_string() }
}

/// 定義のままの式
fn defined(op: Op, x: &str, t: &str, a: &str) -> String {
    let inside = |a: &str| format!("(@cupof ⦃{OPEN}∣({OPEN}∈{t})∧({OPEN}⊆{a})⦄)");
    let closure = |a: &str| format!("({x}∖(@cupof ⦃{OPEN}∣({OPEN}∈{t})∧({OPEN}∩{a}=∅)⦄))");
    match op {
        Op::Closure => closure(a),
        Op::Interior => inside(a),
        Op::Boundary => format!("({}∖{})", closure(a), inside(a)),
        Op::Exterior => inside(&format!("({x}∖{a})")),
        Op::Derived => format!("⦃{POINT}∣({POINT}∈{x})∧({POINT}∈{})⦄", closure(&format!("({a}∖⦃{POINT}⦄)"))),
    }
}

/// 定義の表ができた後に、式の一覧 `src` とこれから読む行 `rows` を直す。返すのは、直した一覧の文（変わらなければ None）と、その定義の表
pub(crate) fn settle(src: &str, rows: &mut [String], params: &Params, installed: Installed) -> Result<(Option<String>, Installed), String> {
    let families = |src: &str| crate::expand::current_defs().views.iter().any(|c| c.label == set_of_sets::LABEL) || src.contains("{top") || rows.iter().any(|r| r.contains("{top") || holds_family(r));
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) || !families(src) {
        return Ok((None, installed));
    }
    let sheet = sheet();
    let mut installed = installed;
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let original = lines.clone();
    let mut left: Vec<usize> = (0..lines.len()).filter(|k| maybe(&lines[*k])).collect();
    let mut changed: Vec<String> = Vec::new();
    while !left.is_empty() {
        let name = |l: &str| l.split_once('=').and_then(|(h, _)| name_of(h.split('(').next().unwrap_or(h)));
        let without: Vec<&str> = lines.iter().enumerate().filter(|(k, _)| !left.contains(k)).map(|p| p.1.as_str()).collect();
        drop(installed);
        installed = crate::expand::install(Defs::parse(&without.join("\n"), params));
        let page = Page::new(&lines, sheet.clone(), left.iter().filter_map(|k| name(&lines[*k])).collect());
        let before = left.len();
        left.retain(|k| {
            let own = name(&lines[*k]);
            if words(&lines[*k]).iter().any(|w| page.pending.contains(w) && own.as_ref() != Some(w)) {
                return true;
            }
            match page.line(&lines[*k], &mut Told::default()) {
                Err(e) if e == PENDING => return true,
                // 誤りの行の名前は、決まっていない名前にする（違う意味の値で、ほかの行を答えない）
                Err(_) => lines[*k].clear(),
                Ok(t) if t != lines[*k] => lines[*k] = t,
                Ok(_) => return false,
            }
            changed.extend(own);
            false
        });
        if left.len() == before {
            break;
        }
    }
    let new = lines.iter().filter(|l| !l.is_empty()).cloned().collect::<Vec<_>>().join("\n");
    drop(installed);
    let installed = crate::expand::install(Defs::parse(&new, params));
    let page = Page::new(&lines, sheet, Vec::new());
    for r in rows.iter_mut() {
        let mut told = Told::default();
        let text = page.line(r.trim(), &mut told)?;
        let mut used = told.used.clone();
        used.extend(words(r));
        let used = closure_of(used, &original, &page.sheet);
        if text != r.trim() || used.iter().any(|n| changed.contains(n)) {
            crate::textbook::remember(r.trim(), &text, Vec::new());
            crate::textbook::depends(&text, used);
        }
        for n in &told.notes {
            crate::textbook::tell(&text, n);
        }
        if text != r.trim() {
            super::settled(r, &text);
            *r = text;
        }
    }
    Ok(((new != src).then_some(new), installed))
}

/// 族を直に書いた行か
fn holds_family(row: &str) -> bool {
    row.contains("⦃⦃") || row.contains("⦃∅") || row.contains("_P}")
}

/// 名前の定義の行をたどって、使う名前（スライダーも）の全部
fn closure_of(mut names: Vec<String>, lines: &[String], sheet: &Sheet) -> Vec<String> {
    let mut k = 0;
    names.sort();
    names.dedup();
    while k < names.len() {
        let n = names[k].clone();
        let mut more: Vec<String> = lines.iter().filter_map(|l| l.split_once('=')).filter(|(h, _)| name_of(h.split('(').next().unwrap_or(h)).as_ref() == Some(&n)).flat_map(|(_, r)| words(r)).collect();
        if let Some(p) = sheet.pairs.iter().find(|p| p.key() == n) {
            more.extend(words(&p.first));
            more.extend(words(&p.second));
        }
        for m in more {
            if !names.contains(&m) {
                names.push(m);
            }
        }
        k += 1;
    }
    // 行の中だけの文字は、定義でもスライダーでもない
    names.retain(|n| crate::expand::is_slider(n) || lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h.split('(').next().unwrap_or(h)).as_ref() == Some(n))) || sheet.pairs.iter().any(|p| p.key() == *n) || n.contains('→'));
    names
}

/// 関数 $f$ の点 $x$ での値
pub(super) fn applied(f: &str, x: &Item) -> Result<Item, String> {
    let at = item_text(x)?;
    point_of(&if at.starts_with('(') && at.contains(',') { format!("{f}{at}") } else { format!("{f}({at})") })
}
