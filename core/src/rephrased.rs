//! 同じ意味の書き方に直して読み直す段。
//!
//! 段の多くは、教科書の書き方 $A=B$ のまま読む。意味の同じ $(A)=(B)$・$A-B=0$・$B=A$ は、段の形から外れて、誤りか「決められません」になることがあった。
//! そこで、ふつうに読んで真偽が決まらなかった行だけを、次の順に書き直して読み、**真か偽に決まったときだけ**、どう直したかを断って答える。
//!
//! | 書いた行 | 読み直す行 |
//! |---|---|
//! | $(A)=(B)$ | $A=B$（片側の全体をくくったかっこを外す） |
//! | $(A)-(B)=0$・$0=(A)-(B)$ | $A=B$（移項） |
//! | $A=B$ | $B=A$（両辺の入れ替え。不等号は向きも） |
//! | $n^2+\dots+2^2+1^2$・$O(h^2)+f(x)$ | $1^2+2^2+\dots+n^2$・$f(x)+O(h^2)$（項の順番） |
//! | $\lim_{m\to\infty}$・$\int f(y)\,dy$・$\forall w\in\mathbb C$ | 慣用の名前 $n$・$x$・$z$ の文（その名前が、どの行にも無いとき） |
//!
//! ほかの段が読む前に直す書き方（[`open`]。直さないと、真偽を逆に言う段がある）:
//!
//! - 集合・命令の式の全体をくくったかっこ、二重のかっこ
//! - 積の順番や次元が意味を持つ（行列式・群・閉包・同値類）のに、引き算の形で書いた $(A)-(B)=0$。数の式と読むと、$\det(2A)-2\det A=0$ が「真」になる
//! - 右辺にだけ不定積分・番号の付いた集合の共通部分がある等式、決めた数列 $a_n$ だけの右辺、自分の名前を右辺に使う $a=S(T(a))$
//!
//! 図になる行・真偽の決まった行の答えは変えない。かっこが意味を持つ書き方（置換 $(1\ 2\ 3)$・生成するイデアル $(x^2+1)$・組 $(1,2)$）があるので、始めから外さずに、
//! 読めなかった後に試す

use crate::equation::{Plot, Space};
use crate::eval::Params;
use std::cell::{Cell, RefCell};

/// 読んでいる行: 一覧・書いたままの文・書き直した後の文
#[derive(Clone)]
struct Given {
    src: String,
    row: String,
    read: String,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    /// 読み直している間
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

const MOVED: &str = "移項した等式・不等式に直して確かめました";
const SORTED: &str = "項の順番を替えて確かめました";
const RENAMED: &str = "束縛変数の名前を替えて確かめました";
const TURNED: &str = "両辺を入れ替えて確かめました（左・右と書いた値は、入れ替えた後のものです）";

/// 行の終わりの主張 1 つ: 前置き（∀・「仮定 ⇒」）・左・関係・右
#[derive(Clone, Debug, PartialEq)]
struct Claim {
    head: String,
    left: String,
    sign: &'static str,
    right: String,
}

/// かっこの外にある文字と場所。かっこが閉じていなければ None。区間 `[0,1)` があるので、種類は見ない
fn outside(text: &str) -> Option<Vec<(usize, char)>> {
    let (mut depth, mut out) = (0i32, Vec::new());
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' | '{' | '⟨' | '⌊' | '⌈' => depth += 1,
            ')' | ']' | '⦄' | '⟧' | '}' | '⟩' | '⌋' | '⌉' => depth -= 1,
            _ if depth == 0 => out.push((k, c)),
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then_some(out)
}

/// 始めのかっこが、どこで閉じるか
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' | '{' | '⟨' | '⌊' | '⌈' => depth += 1,
            ')' | ']' | '⦄' | '⟧' | '}' | '⟩' | '⌋' | '⌉' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

impl Claim {
    fn read(row: &str) -> Option<Self> {
        let mut at = 0;
        loop {
            let rest = &row[at..];
            let t = rest.trim_start();
            let Some(name) = ["@forall(", "@exists("].iter().find(|q| t.starts_with(**q)) else { break };
            let open = row.len() - t.len() + name.len() - 1;
            at = open + closing(&row[open..])? + 1;
        }
        if let Some((k, c)) = outside(&row[at..])?.into_iter().rfind(|p| p.1 == '⇒') {
            at += k + c.len_utf8();
        }
        let body = &row[at..];
        // 仮定の後ろにもう 1 つの ∀・∃
        if body.trim_start().starts_with("@forall(") || body.trim_start().starts_with("@exists(") {
            return Self::read(body.trim_start()).map(|c| Self { head: format!("{}{}", row[..at].trim(), c.head), ..c });
        }
        let marks = outside(body)?;
        // 定義・つないだ文・鎖・合同・条件の付いた文は、どこまでが片側かが決まらない
        if body.contains("@converges") || marks.iter().any(|(_, c)| "⇔∧∨⇒:,;∣≡∼→↦∈∉⊂⊆¬≈≅≃≤≥⊥∥".contains(*c) || ('ぁ'..='ヿ').contains(c) || ('一'..='鿿').contains(c)) {
            return None;
        }
        let mut found: Vec<(usize, &'static str)> = Vec::new();
        for (k, c) in &marks {
            let (before, after) = (&body[..*k], &body[*k + c.len_utf8()..]);
            match c {
                '=' if before.ends_with(['<', '>']) => {}
                '=' => found.push((*k, "=")),
                '≠' => found.push((*k, "≠")),
                '<' => found.push((*k, if after.starts_with('=') { "<=" } else { "<" })),
                '>' => found.push((*k, if after.starts_with('=') { ">=" } else { ">" })),
                _ => {}
            }
        }
        let [(k, sign)] = found[..] else { return None };
        let (left, right) = (body[..k].trim(), body[k + sign.len()..].trim());
        (!left.is_empty() && !right.is_empty()).then(|| Self { head: row[..at].trim().into(), left: left.into(), sign, right: right.into() })
    }

    fn text(&self) -> String {
        let space = if self.head.is_empty() { "" } else { " " };
        // 画面の変換は、積分の式の後ろに空白を置く。`@int(x,0,1)(y)=2` と詰めると、y(…)=2 の行と読む段がある
        let gap = if self.left.starts_with("@int") { " " } else { "" };
        format!("{}{space}{}{gap}{}{}", self.head, self.left, self.sign, self.right)
    }

    fn turned(&self) -> Self {
        let sign = match self.sign {
            "<" => ">",
            ">" => "<",
            "<=" => ">=",
            ">=" => "<=",
            s => s,
        };
        Self { head: self.head.clone(), left: self.right.clone(), sign, right: self.left.clone() }
    }

    /// $(A)-(B)=0$ を $A=B$ に。かっこの外の、最後の引き算で分ける
    fn moved(&self) -> Option<Self> {
        let (whole, zero_left) = if self.right == "0" { (&self.left, false) } else { (&self.right, true) };
        if zero_left && self.left != "0" {
            return None;
        }
        let marks = outside(whole)?;
        let at = marks.iter().rfind(|(k, c)| *c == '-' && *k > 0)?.0;
        let (a, b) = (whole[..at].trim(), whole[at + 1..].trim());
        // 総和・積分・極限の中身がどこまでかは、くくっていなければ決まらない。b+c の前の - は、b だけに掛かる
        let bare = |t: &str| !t.starts_with('(') && ["@sum", "@prod", "@int", "@lim", "@diff(", "@big", "@max(", "@min(", "@sup", "@inf", "@toward("].iter().any(|w| t.contains(w));
        if a.is_empty() || b.is_empty() || bare(a) || outside(b)?.iter().any(|m| m.1 == '+') || a.ends_with(['*', '/', '^', '+', '=']) {
            return None;
        }
        let side = |t: &str| stripped(t).to_string();
        let (left, right) = if zero_left { (side(b), side(a)) } else { (side(a), side(b)) };
        Some(Self { head: self.head.clone(), left, sign: self.sign, right })
    }
}

/// 全体をくくったかっこを外した文。組 (1,2)・置換 (1 2 3) のかっこは外さない
fn stripped(text: &str) -> &str {
    let mut t = text.trim();
    while stripped_once(t) != t {
        t = stripped_once(t);
    }
    t
}

fn stripped_once(t: &str) -> &str {
    if !t.starts_with('(') || closing(t) != Some(t.len() - 1) {
        return t;
    }
    let inner = t[1..t.len() - 1].trim();
    let cycle = inner.contains(' ') && inner.chars().all(|c| c.is_ascii_digit() || c == ' ');
    // 分数 ((a)/(b)) のかっこは、分数の一部
    let fraction = closing(inner).is_some_and(|k| inner.starts_with('(') && inner[k + 1..].starts_with("/(") && closing(&inner[k + 2..]) == Some(inner.len() - k - 3));
    if inner.is_empty() || cycle || fraction || outside(inner).is_none_or(|m| m.iter().any(|(_, c)| ",;∣".contains(*c))) { t } else { inner }
}

/// ほかの段が読む前に外すかっこ: 集合・命令の式の全体をくくったもの、二重のもの。$(6)$・$(x^2+1)$ はイデアル、`(((2)/(5)))` はルジャンドルの記号
/// のことがあるので、残す
fn unwrapped(text: &str) -> &str {
    let mut t = text.trim();
    loop {
        let inner = stripped_once(t);
        let sets = inner.starts_with(['@', '⦃']) || inner.starts_with('{') && !bare_name(inner) || inner.starts_with("mod(") || inner.contains(['∪', '∩', '∖', '∅']);
        let doubled = inner.starts_with('(') && stripped_once(inner) != inner;
        if inner == t || !(sets || doubled) {
            return t;
        }
        t = inner;
    }
}

/// 名前だけの式か（`a`・`{alpha}`）
fn bare_name(text: &str) -> bool {
    let t = text.trim();
    t.chars().count() == 1 && t.chars().all(char::is_alphabetic) || t.starts_with('{') && t.ends_with('}') && !t[1..].contains('{')
}

/// 1 文字の名前の呼び出し `p(4)`・`C(1-p)` だけの式か
fn called(text: &str) -> bool {
    let t = text.trim();
    let Some(open) = t.find('(') else { return false };
    let name = &t[..open];
    name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) && closing(t) == Some(t.len() - 1)
}

/// 一覧の別の行で決めた名前か
fn decided(name: &str, src: &str, row: &str) -> bool {
    bare_name(name) && src.lines().any(|l| l.trim() != row.trim() && l.split_once('=').is_some_and(|(n, r)| n.trim() == name.trim() && !r.contains(['=', '<', '>'])))
}

/// 右辺を左に置かないと、ほかの段が別の意味（定義・点の座標）に読む等式か
fn backward(c: &Claim, src: &str) -> bool {
    if c.sign != "=" {
        return false;
    }
    let squeezed: String = c.right.chars().filter(|c| !c.is_whitespace()).collect();
    // 不定積分 @int(x)(…)
    let family = |t: &str| t.trim_start().strip_prefix("@int(").and_then(|r| r.split_once(')')).is_some_and(|(v, _)| !v.contains(','));
    if family(&c.right) && !c.left.contains("@int(") {
        return true;
    }
    // (1,2) は、共通部分・和集合・定義域との等式なら区間
    if c.left.starts_with(['(', '[']) && ["@bigcap(", "@bigcup(", "{dom}", "{ran}", "@interior", "@cl("].iter().any(|w| squeezed.starts_with(w)) {
        return true;
    }
    // ℤ=[0]∪[1]・∅=A∩B
    if matches!(c.left.as_str(), "ℤ" | "ℕ" | "ℚ" | "ℝ" | "ℂ" | "∅") && !matches!(c.right.as_str(), "ℤ" | "ℕ" | "ℚ" | "ℝ" | "ℂ" | "∅") || c.left == "0" && squeezed.starts_with("mod(") {
        return true;
    }
    // もう決めた E と、E から作ったもの E=E°（定義なら、右辺に自分の名前は無い）
    if decided(&c.left, src, &c.text()) && crate::generic::Scan::new(&c.right).is_some_and(|s| s.names().iter().any(|n| n == c.left.trim())) {
        return true;
    }
    // 決めた場 F(x,y)=… の名前だけと、計算した場 F=grad f
    if c.left.starts_with("{vec_") && bare_name(&c.left) && c.right.starts_with('@') && src.lines().any(|l| l.trim().strip_prefix(c.left.as_str()).is_some_and(|r| r.trim_start().starts_with('('))) {
        return true;
    }
    // 単位の列 e_2=S(e_1)
    if c.left.strip_prefix("e_").is_some_and(|k| k.chars().all(|c| c.is_ascii_digit())) && called(&c.right) {
        return true;
    }
    let others = || src.lines().map(str::trim).filter(|l| l.contains('='));
    // 5=p(4): 決まった意味の数 p(n)
    if c.left.chars().all(|c| c.is_ascii_digit()) && called(&c.right) {
        return true;
    }
    // I=AB-BA・I_60=⟦…⟧ の I は、単位行列（決めた行があれば、その名前）
    let unit = c.left == "I" || c.left == "O" || c.left.strip_prefix("I_").is_some_and(|k| k.chars().all(|c| c.is_ascii_digit()));
    if unit && (c.right.contains(['⟦', '∘']) || c.right.starts_with('[') || src.lines().any(|l| l.contains('⟦') || l.contains("∈M_("))) && !c.right.contains("@int") && !others().any(|l| l.starts_with(&format!("{}=", c.left)) && l != format!("{}={}", c.left, c.right)) {
        return true;
    }
    // e=π^4 の e は、置換・群の元の式が相手なら単位元
    if c.left == "e" && src.lines().any(|l| l.contains("∈S_") || l.trim_end().ends_with("∈G") || l.contains('⟦')) {
        return true;
    }
    // もう決めた群 G=(ℤ/7ℤ)^× と、元で書いた集合
    if bare_name(&c.left) && c.right.starts_with('⦃') && others().any(|l| l.split_once('=').is_some_and(|(n, r)| n.trim() == c.left && r.contains("ℤ/"))) {
        return true;
    }
    // 漸化式で決めた数列の a_(n) だけ
    if let Some((name, index)) = squeezed.split_once("_(") {
        let whole = index.strip_suffix(')').is_some_and(|k| k.len() == 1 && k.chars().all(|c| c.is_ascii_lowercase()));
        if whole && bare_name(name) && !c.left.contains(&format!("{name}_(")) && others().any(|l| l.starts_with(&format!("{name}_(")) && l.contains(&format!("{name}_({}+", &index[..index.len() - 1]))) {
            return true;
        }
    }
    // 自分の名前を、決めた作用素の中で使う a=S(T(a))
    if bare_name(&c.left) && crate::generic::Scan::new(&c.right).is_some_and(|s| s.names().iter().any(|n| *n == c.left.trim())) {
        return others().filter_map(|l| l.split_once('(')).any(|(head, _)| bare_name(head) && squeezed.starts_with(&format!("{}(", head.trim())));
    }
    false
}

/// 引き算の形 $(A)-(B)=0$ を、等式に戻して読むか: 両側をくくってある（移項した）か、数でないものの差
fn differences(c: &Claim, src: &str) -> bool {
    let whole = if c.right == "0" { &c.left } else { &c.right };
    let wrapped = outside(whole).is_some_and(|m| m.iter().all(|(_, c)| *c == '-' || c.is_whitespace()));
    let matrices = ["@det", "@tr", "@rank"].iter().any(|w| whole.contains(w));
    // 元の積の順番が意味を持つ群 a,b∈G
    let group = src.lines().filter_map(|l| l.split_once('∈')).any(|(a, g)| g.trim() == "G" && !a.contains(['@', '⦃', '(']));
    wrapped && whole.starts_with('(') || matrices || group
}

/// ほかの段が読む前に、意味の同じ、読める書き方へ。返すのは一覧・行・断り
pub(crate) fn open(src: &str, row: &str) -> Option<(String, String, &'static str)> {
    let claim = Claim::read(row)?;
    let mut plain = Claim { left: unwrapped(&claim.left).into(), right: unwrapped(&claim.right).into(), ..claim.clone() };
    // (M)=(⟦…⟧)・(C(p))=(C(1-p)): 決めた名前・関数の値は、イデアルでなくその値
    let value = |t: &str| t.starts_with('(') && (stripped(t) == "e" || called(stripped(t)) || decided(stripped(t), src, row));
    if value(&plain.left) || value(&plain.right) {
        (plain.left, plain.right) = (stripped(&plain.left).into(), stripped(&plain.right).into());
    }
    // 積分・和の値の相手の (2) は、イデアルでなく数
    // （記号 (((2)/(5))) の相手の (-1) も。点の集合 {-1} は (-1) の文で届くので、ほかの行では外さない）
    let valued = |t: &str| ["(((", "-(((", "@int", "@sum", "@prod", "@lim", "@det", "@tr", "@diff"].iter().any(|w| t.starts_with(w));
    let number = |t: &str| if t.starts_with("(((") { t.to_string() } else { stripped(t).to_string() };
    if valued(&plain.left) {
        plain.right = number(&plain.right);
    } else if valued(&plain.right) {
        plain.left = number(&plain.left);
    }
    let (mut now, mut why) = (plain, "");
    if differences(&claim, src) {
        if let Some(m) = claim.moved() {
            (now, why) = (m, MOVED);
        }
    }
    if backward(&now, src) {
        (now, why) = (now.turned(), TURNED);
    }
    let text = if now == claim { row.to_string() } else { now.text() };
    // もう決めた名前の 2 つ目の行 P=(3,6) は、主張（画面は、一覧に入れない）
    let twice = now.sign == "=" && now.head.is_empty() && src.lines().any(|l| l.trim() == row.trim()) && decided(&now.left, src, row);
    if twice {
        let rest: Vec<&str> = src.lines().filter(|l| l.trim() != row.trim()).collect();
        return Some((rest.join("\n"), text, why));
    }
    (now != claim).then(|| (followed(src, row, &text), text, why))
}

/// 直した行の断りを、読み終わった後に付ける（[`settled`]）
pub(crate) fn late(row: &str, why: &'static str) {
    LATE.with(|l| *l.borrow_mut() = (!why.is_empty()).then(|| (row.to_string(), why)));
}

/// かっこの外の + でつないだ項。引き算のある文・大きな命令で始まる文は None
fn terms(text: &str) -> Option<Vec<&str>> {
    let marks = outside(text)?;
    if text.starts_with('@') || marks.iter().any(|m| matches!(m.1, '-' | '±')) {
        return None;
    }
    let (mut from, mut out) = (0, Vec::new());
    for (k, _) in marks.iter().filter(|m| m.1 == '+') {
        out.push(text[from..*k].trim());
        from = k + 1;
    }
    out.push(text[from..].trim());
    (out.len() > 1 && out.iter().all(|t| !t.is_empty())).then_some(out)
}

/// 大きい番号から書いた並びは小さい番号から、誤差の項 $O(h^2)$ は終わりに
fn sorted(text: &str) -> Option<String> {
    let mut list = terms(text)?;
    if list.contains(&"…") {
        list.reverse();
        return Some(list.join("+"));
    }
    let at = list[..list.len() - 1].iter().position(|t| t.starts_with("O(") || t.starts_with("o("))?;
    let small = list.remove(at);
    list.push(small);
    Some(list.join("+"))
}

/// 束縛変数を、慣用の名前（番号の極限の n・積分の x・複素数の z）に。その名前が、行にも一覧にもあれば None
fn renamed(row: &str, src: &str) -> Option<String> {
    let s = crate::generic::Scan::new(row)?;
    let letter = |t: &str| t.len() == 1 && t.chars().all(|c| c.is_ascii_lowercase());
    let after = |head: &str| row.match_indices(head).filter_map(|(k, _)| row[k + head.len()..].split_once([',', ')', '∈'])).map(|p| p.0.trim().to_string()).find(|v| letter(v));
    let whole = after("@lim(").filter(|v| matches!(v.as_str(), "m" | "k" | "l") && row.contains(&format!("@lim({v},∞)"))).map(|v| (v, "n"));
    let complex = || after("@forall(").or_else(|| after("@exists(")).filter(|v| row.contains(&format!("({v}∈ℂ"))).map(|v| (v, "z"));
    let inner = || after("@int(").filter(|v| !matches!(v.as_str(), "r" | "d")).map(|v| (v, "x"));
    let (old, new) = whole.or_else(complex).or_else(inner)?;
    let uses = |line: &str, n: &str| crate::generic::Scan::new(line).is_none_or(|s| s.names().iter().any(|v| v.strip_prefix(n).is_some_and(|r| r.chars().all(|c| c.is_ascii_digit()))));
    if old == new || uses(row, new) || src.lines().filter(|l| l.trim() != row.trim()).any(|l| uses(l, &old) || uses(l, new)) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let crate::parser::Tok::Var(v) = s.tok(k)? else { continue };
        if v.strip_prefix(old.as_str()).is_some_and(|r| r.chars().all(|c| c.is_ascii_digit())) && s.chars(s.start(k), s.start(k) + 1) == old {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(new);
            from = s.start(k) + 1;
        }
    }
    (from > 0).then(|| out + &s.from_char(from))
}

/// 名前を決める行 $g(x)=f(x)+1$・$a=b+c$ の形か。主張でなく定義かもしれないので、読み直して偽になっても「偽」と言わない（真になる $f(x)=\frac d{dx}\int_0^xf$ は、主張）
fn names_it(row: &str) -> bool {
    Claim::read(row).is_some_and(|c| c.sign == "=" && c.head.is_empty() && (bare_name(&c.left) || crate::parser::definition_head(row).is_some()))
}

/// 読み直した答えを使ってよいか
fn usable(row: &str, kind: &str) -> bool {
    crate::consistent::verdict(kind) == Some(true) || !names_it(row)
}

/// 読み直す文と、断り（無ければ空）
fn alternatives(row: &str, src: &str) -> Vec<(String, &'static str)> {
    let mut out = rewritten(row);
    if let Some(t) = renamed(row, src) {
        out.push((t, RENAMED));
    }
    out
}

fn rewritten(row: &str) -> Vec<(String, &'static str)> {
    let Some(claim) = Claim::read(row) else { return Vec::new() };
    let plain = Claim { left: stripped(&claim.left).into(), right: stripped(&claim.right).into(), ..claim.clone() };
    let mut out: Vec<(String, &'static str)> = Vec::new();
    let mut add = |c: &Claim, why| {
        let t = c.text();
        if t != claim.text() && out.iter().all(|o| o.0 != t) {
            out.push((t, why));
        }
    };
    add(&plain, "");
    if let Some(m) = claim.moved().or_else(|| plain.moved()) {
        add(&m, MOVED);
        add(&m.turned(), MOVED);
    }
    let (l, r) = (sorted(&plain.left), sorted(&plain.right));
    if l.is_some() || r.is_some() {
        add(&Claim { left: l.unwrap_or_else(|| plain.left.clone()), right: r.unwrap_or_else(|| plain.right.clone()), ..plain.clone() }, SORTED);
    }
    add(&plain.turned(), TURNED);
    out
}

fn kind(plot: &Plot) -> String {
    crate::expand::kind_label().unwrap_or_else(|| plot.kind_label())
}

/// 種類の文が言い切っている真か偽
fn sure(kind: &str) -> bool {
    !kind.contains("決められません") && crate::consistent::verdict(kind).is_some()
}

/// 一覧の中の自分の行も、書き直した文にそろえる（元の文が残ると、それを条件と読む）
fn followed(src: &str, row: &str, new: &str) -> String {
    src.lines().map(|l| if l.trim() == row.trim() { new } else { l }).collect::<Vec<_>>().join("\n")
}

/// 一覧に入れられなかった行を、真偽の決まる書き方に直した文（[`crate::generic::install`] が、誤りのときだけ呼ぶ）
pub(crate) fn instead(src: &str, row: &str, params: &Params) -> Option<(String, String)> {
    if INSIDE.with(Cell::get) || crate::second_reading::busy() {
        return None;
    }
    let space = Space::standard();
    INSIDE.with(|i| i.set(true));
    let found = alternatives(row, src).into_iter().find_map(|(new, why)| {
        let src = followed(src, row, &new);
        answer(&src, &new, params, &space).filter(|a| usable(row, &a.0)).map(|_| {
            // 断りは、読み終わった後に付ける
            LATE.with(|l| *l.borrow_mut() = Some((new.clone(), why)));
            (src, new)
        })
    });
    INSIDE.with(|i| i.set(false));
    found
}

thread_local! {
    /// [`instead`] で直した文と断り
    static LATE: RefCell<Option<(String, &'static str)>> = const { RefCell::new(None) };
}

/// 一覧を入れた後に、書いたままの文を覚える
pub(crate) fn remember(src: &str, row: Option<String>, read: Option<&String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    let given = row.zip(read).filter(|(r, _)| !alternatives(r, src).is_empty()).map(|(row, read)| Given { src: src.into(), row, read: read.clone() });
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// これから読む行の控え（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Option<Given>, f64);

/// ふつうの読みにこれ（ミリ秒）より長くかかった行は、読み直さない（書き直すたびに、同じだけかかる）
const SLOW_MS: f64 = 400.0;

pub(crate) fn kept(source: &str) -> Kept {
    Kept(if INSIDE.with(Cell::get) || crate::second_reading::busy() { None } else { GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)) }, crate::timing::now_ms())
}

/// 1 つの行として読んだ、言い切った真偽の文と注
fn answer(src: &str, row: &str, params: &Params, space: &Space) -> Option<(String, Vec<String>)> {
    if crate::timing::overtime() {
        return None;
    }
    crate::expand::isolated(|| {
        let mut own = [row.to_string()];
        let _defs = crate::generic::install(src, &mut own, params).ok()?;
        let plot = crate::equation::compile_with(&own[0], params, space).ok()?;
        let k = kind(&plot);
        sure(&k).then(|| (k, crate::expand::notes()))
    })
}

/// 真偽の決まらなかった行を、同じ意味の書き方で読み直す
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(given) = kept.0 else { return read };
    let slow = !crate::mesh::fixed_timing() && crate::timing::now_ms() - kept.1 > SLOW_MS;
    let open = !slow && match &read {
        Ok(plot) => kind(plot).contains("決められません"),
        Err(_) => true,
    };
    // 「P でない」が真なら、P は真でない。log10=1 のように約束で読む等式は、否定の側も同じ約束で
    let denied = Some(()).filter(|_| !slow).and_then(|_| read.as_ref().ok()).filter(|p| crate::consistent::verdict(&kind(p)) == Some(true)).and_then(|_| Claim::read(&given.row)).filter(|c| c.sign == "≠" && c.head.is_empty());
    if let Some(c) = denied {
        let equal = Claim { sign: "=", ..c }.text();
        INSIDE.with(|i| i.set(true));
        let (found, ..) = crate::expand::recorded(|| {
            let found = answer(&followed(&given.src, &given.row, &equal), &equal, params, space);
            let mut own = [given.row.clone()];
            crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
            found
        });
        INSIDE.with(|i| i.set(false));
        if let Some((_, notes)) = found.filter(|f| crate::consistent::verdict(&f.0) == Some(true)) {
            crate::expand::clear_notes();
            crate::expand::set_kind("成り立たない（偽）（否定する前の文が真）".into());
            notes.iter().for_each(|n| crate::expand::add_note(n));
            return Ok(Plot::Multi(Vec::new()));
        }
    }
    if !open {
        LATE.with(|l| {
            if let Some((_, why)) = l.borrow_mut().take().filter(|l| l.0 == given.row && !l.1.is_empty()) {
                crate::expand::add_note(why);
            }
        });
        return read;
    }
    INSIDE.with(|i| i.set(true));
    let (found, ..) = crate::expand::recorded(|| {
        let found = alternatives(&given.row, &given.src).into_iter().find_map(|(new, why)| answer(&followed(&given.src, &given.row, &new), &new, params, space).filter(|a| usable(&given.row, &a.0)).map(|a| (a, why)));
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        found
    });
    INSIDE.with(|i| i.set(false));
    let Some(((k, notes), why)) = found else { return read };
    crate::expand::clear_notes();
    crate::expand::set_kind(k);
    notes.iter().for_each(|n| crate::expand::add_note(n));
    if !why.is_empty() {
        crate::expand::add_note(why);
    }
    Ok(Plot::Multi(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(row: &str) -> Vec<String> {
        alternatives(row, "").into_iter().map(|a| a.0).collect()
    }

    #[test]
    fn the_same_claim_in_other_words() {
        assert_eq!(of("(a+b)=(c)"), ["a+b=c", "c=a+b"]);
        assert_eq!(of("(a+b)-(c d)=0"), ["a+b=c d", "c d=a+b", "0=(a+b)-(c d)"]);
        assert_eq!(of("0=(a)-(b)"), ["b=a", "a=b", "(a)-(b)=0"]);
        assert_eq!(of("@forall(x∈[0,1)) x<=1"), ["@forall(x∈[0,1)) 1>=x"]);
        assert_eq!(of("a=1⇒(b)<2"), ["a=1⇒ b<2", "a=1⇒ 2>b"]);
    }

    #[test]
    fn what_other_steps_would_misread() {
        let of = |src: &str, row: &str| open(src, row).map(|o| o.1);
        let some = |t: &str| Some(t.to_string());
        assert_eq!(of("", "(⦃1,2⦄)=(@bigcap(k; k∈ℕ) [0,k])"), some("⦃1,2⦄=@bigcap(k; k∈ℕ) [0,k]"));
        assert_eq!(of("", "((((2)/(5))))=(-1)"), some("(((2)/(5)))=-1"));
        assert_eq!(of("", "(((2)/(5)))=-1"), None);
        assert_eq!(of("", "-(((3)/(7)))=(((7)/(3)))"), None);
        assert_eq!(of("", "(6)=(2)"), None);
        assert_eq!(of("", "(@int(x,0,1)(y))=(2)"), some("@int(x,0,1)(y) =2"));
        assert_eq!(of("", "(((a)/(b)))-(((c)/(d)))=0"), some("((a)/(b))=((c)/(d))"));
        assert_eq!(of("", "(x^(2)+1)=(x+1)"), None);
        assert_eq!(of("", "@det (2A)-2 @det A=0"), some("@det (2A)=2 @det A"));
        assert_eq!(of("a,b∈G", "(ab)^(2)-a^(2)b^(2)=0"), some("(ab)^(2)=a^(2)b^(2)"));
        assert_eq!(of("", "x^(2)-4=0"), None);
        assert_eq!(of("", "F(x)+C=@int(x)(f(x))"), some("@int(x)(f(x)) =F(x)+C"));
        assert_eq!(of("", "I=@int(x,0,1)(x)"), None);
        assert_eq!(of("a_(n+1)=2a_(n)", "2^(n)=a_(n)"), some("a_(n)=2^(n)"));
        assert_eq!(of("S(a)=(0,a_1,…)", "a=S(a)"), some("S(a)=a"));
        assert_eq!(of("", "a=a^(2)"), None);
        assert_eq!(of("", "5=p(4)"), some("p(4)=5"));
        assert_eq!(of("E=⦃x∣x∈((0,1])⦄", "E=@interior E"), some("@interior E=E"));
        assert_eq!(of("", "(1,∞)={dom} (t↦ ln t)"), some("{dom} (t↦ ln t)=(1,∞)"));
        assert_eq!(of("", "ℤ=@gauss(0)∪@gauss(1)"), some("@gauss(0)∪@gauss(1)=ℤ"));
        assert_eq!(of("", "ℕ=ℤ"), None);
        assert_eq!(of("", "(C(p))=(C(1-p))"), some("C(p)=C(1-p)"));
        assert_eq!(of("M=⟦A,O;O,I⟧", "(M)=(⟦1,2;3,4⟧)"), some("M=⟦1,2;3,4⟧"));
        assert_eq!(of("", "(a)=(b)"), None);
        assert_eq!(of("A,B∈M_(n)(ℝ)", "I=AB-BA"), some("AB-BA=I"));
        assert_eq!(of("", "I=2A"), None);
        assert_eq!(open("P=2A\nA=(1,2)\nP=(3,6)", "P=(3,6)").unwrap().0, "P=2A\nA=(1,2)");
    }

    #[test]
    fn meaningful_parentheses_stay() {
        assert_eq!(of("(1 2 3)=(1,2)"), ["(1,2)=(1 2 3)"]);
        // 和の中身・b+c の前の引き算は、移項できない
        assert_eq!(of("@sum(k,1,n) k-1=0"), ["0=@sum(k,1,n) k-1"]);
        assert_eq!(of("a-b+c=0"), ["0=a-b+c"]);
        assert_eq!(of("a-b-c=0")[0], "a-b=c");
    }

    #[test]
    fn terms_and_bound_letters() {
        assert_eq!(of("n^(2)+…+2^(2)+1^(2)=3")[0], "1^(2)+2^(2)+…+n^(2)=3");
        assert_eq!(of("f(a+h)=O(h)+f(a)")[0], "f(a+h)=f(a)+O(h)");
        let name = |row: &str, src: &str| renamed(row, src);
        assert_eq!(name("@lim(m,∞) (floor(m)/m)=1", "").as_deref(), Some("@lim(n,∞) (floor(n)/n)=1"));
        assert_eq!(name("@lim(m,∞) (floor(m)/m)=1", "n=3"), None);
        assert_eq!(name("@lim(m,∞) (m/n)=1", ""), None);
        assert_eq!(name("f(y)>=0⇒ @int(y,a,b)(f(y)) >=0", "").as_deref(), Some("f(x)>=0⇒ @int(x,a,b)(f(x)) >=0"));
        assert_eq!(name("@forall(w∈ℂ^(2)) (w_1=w_2)", "").as_deref(), Some("@forall(z∈ℂ^(2)) (z_1=z_2)"));
    }

    #[test]
    fn rows_with_no_single_claim() {
        for row in ["g(x)=f(x)+1", "a=b+c", "y=2x"] {
            assert!(names_it(row) && !usable(row, "成り立たない（偽）") && usable(row, "成り立つ（真）"), "{row}");
        }
        assert!(!names_it("f(1)=2") && !names_it("2=a") && !names_it("@forall(x) a=x"));
        assert_eq!(Claim::read("x∉F⇒ @exists(r∈(0,∞)) r≠1").unwrap().head, "x∉F⇒@exists(r∈(0,∞))");
        for row in ["a=b=c", "f(x):=x", "a=1∧b=2", "x=1, y=2", "a≡b mod n", "x", "(a=b", "R は対称的"] {
            assert!(of(row).is_empty(), "{row}");
        }
    }
}
