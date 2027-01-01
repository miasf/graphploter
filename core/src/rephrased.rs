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
                    // 呼ぶ所は、閉じる字が 1 バイトだと見て、すぐ後ろを読む。`(a⦄` のように壊れた文の閉じは使わない
                    return c.is_ascii().then_some(k);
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
        if body.contains("@converges") || marks.iter().any(|(_, c)| "⇔∧∨⇒:,;∣≡∼→←↦⊨⊭⊢⊬⊩⊕⊻∈∉⊂⊆¬≈≅≃≤≥⊥∥".contains(*c) || ('ぁ'..='ヿ').contains(c) || ('一'..='鿿').contains(c)) {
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
        let gap = if self.left.starts_with("@int(") { " " } else { "" };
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
        // くくったかっこは 1 組だけ外す。((((2)/(5))))-(1)=0 の中身は、ルジャンドルの記号
        let side = |t: &str| stripped_once(t).to_string();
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

/// 分数 ((a)/(b)) の、外のかっこを除いた形 `(a)/(b)` か
fn fraction(inner: &str) -> bool {
    closing(inner).is_some_and(|k| inner.starts_with('(') && inner[k + 1..].starts_with("/(") && closing(&inner[k + 2..]) == Some(inner.len() - k - 3))
}

fn stripped_once(t: &str) -> &str {
    if !t.starts_with('(') || closing(t) != Some(t.len() - 1) {
        return t;
    }
    let inner = t[1..t.len() - 1].trim();
    let cycle = inner.contains(' ') && inner.chars().all(|c| c.is_ascii_digit() || c == ' ');
    // 分数 ((a)/(b)) のかっこは、分数の一部
    if inner.is_empty() || cycle || fraction(inner) || outside(inner).is_none_or(|m| m.iter().any(|(_, c)| ",;∣".contains(*c))) { t } else { inner }
}

/// ほかの段が読む前に外すかっこ: 集合・命令の式の全体をくくったもの、二重のもの。$(6)$・$(x^2+1)$ はイデアル、`(((2)/(5)))` はルジャンドルの記号
/// のことがあるので、残す
fn unwrapped(text: &str) -> &str {
    let mut t = text.trim();
    loop {
        let inner = stripped_once(t);
        let sets = inner.starts_with(['@', '⦃']) || inner.starts_with('{') && !bare_name(inner) || inner.starts_with("mod(") || inner.contains(['∪', '∩', '∖', '∅']);
        // 記号の積 (((p)/(q)))(((q)/(p))) をくくったもの
        let symbols = inner.starts_with("(((") && !fraction(inner);
        // ((0,0)) は、点 1 つの集合
        let tuple = inner.starts_with('(') && closing(inner) == Some(inner.len() - 1) && outside(&inner[1..inner.len() - 1]).is_some_and(|m| m.iter().any(|m| m.1 == ','));
        let doubled = symbols || !tuple && inner.starts_with('(') && closing(inner) == Some(inner.len() - 1) && !fraction(inner[1..inner.len() - 1].trim());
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

/// 1 文字の名前の呼び出し `p(4)`・`C(1-p)`・`H_2(x)` だけの式か
fn called(text: &str) -> bool {
    let t = text.trim();
    let Some(open) = t.find('(') else { return false };
    // H_2(x) も
    let (name, index) = t[..open].split_once('_').unwrap_or((&t[..open], "0"));
    name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) && !index.is_empty() && index.chars().all(|c| c.is_ascii_digit()) && closing(t) == Some(t.len() - 1)
}

/// 大文字 1 つか（曲率 K・行列 C。イデアルの生成元ではない）
fn capital(text: &str) -> bool {
    text.len() == 1 && text.chars().all(|c| c.is_ascii_uppercase())
}

/// 左辺に置くと、自分の名前で自分を決める行になるか（$f(a)=\lim_{x\to a}f(x)$ を f の定義と読むと、f の中の f を開き続けて止まる）
fn circular(left: &str, right: &str) -> bool {
    head_like(left) && left.split(['(', '_']).next().is_some_and(|n| bare_name(n) && mentions(right, n))
}

/// 縁が無いことを書いた式 $\partial M=\emptyset$ の両辺か
fn edgeless(left: &str, right: &str) -> bool {
    left.trim_start().starts_with('∂') && right.trim() == "∅"
}

/// 式が名前 `name` を使うか
fn mentions(text: &str, name: &str) -> bool {
    crate::generic::Scan::new(text).is_some_and(|s| s.names().iter().any(|n| n == name.trim()))
}

/// 一覧の別の行で決めた名前か
fn decided(name: &str, src: &str, row: &str) -> bool {
    bare_name(name) && src.lines().any(|l| l.trim() != row.trim() && l.split_once('=').is_some_and(|(n, r)| n.trim() == name.trim() && !r.contains(['=', '<', '>']) && crate::generic::Scan::new(r).is_some_and(|s| !s.names().iter().any(|m| m == name.trim()))))
}

/// 名前を決める行の左辺の形か: 名前 1 つ・`g(x,y)`・`a_(n+1)`・`f_(X)(x)`・`K_2`
fn head_like(text: &str) -> bool {
    let t = text.trim();
    let mut rest = if let Some(r) = t.strip_prefix('{') {
        let Some((_, after)) = r.split_once('}') else { return false };
        after
    } else {
        let Some(c) = t.chars().next().filter(|c| c.is_alphabetic()) else { return false };
        &t[c.len_utf8()..]
    }
    .trim_start();
    if let Some(r) = rest.strip_prefix('_') {
        rest = if r.starts_with('(') {
            let Some(k) = closing(r) else { return false };
            &r[k + 1..]
        } else {
            r.trim_start_matches(|c: char| c.is_ascii_alphanumeric())
        };
    }
    // K(P,Q)(x,y) も
    let mut rest = rest.trim();
    while rest.starts_with('(') {
        let Some(k) = closing(rest) else { return false };
        rest = rest[k + 1..].trim_start();
    }
    rest.is_empty()
}

/// 番号の付いた名前を決める行（数列・漸化式・密度 `f_(X)(x)`）の左辺か
fn indexed_head(text: &str) -> bool {
    head_like(text) && text.contains('_')
}

/// 右辺を左に置かないと、ほかの段が別の意味（定義・点の座標）に読む等式か
fn backward(c: &Claim, src: &str) -> bool {
    if c.sign != "=" {
        return false;
    }
    let squeezed: String = c.right.chars().filter(|c| !c.is_whitespace()).collect();
    let others = || src.lines().map(str::trim).filter(|l| l.contains('='));
    // テイラーの定理の Σ f^(k)(a)/k!…=f(x) と、決めた y(t)=… の方程式 f(t)=y''+y: 名前だけの f(x) は、数 f と x の積ではない
    let own = |t: &str| t.split_once('(').map(|(n, _)| n.trim().to_string());
    if called(&c.right) && !head_like(&c.left) && own(&c.right).is_some_and(|n| c.left.contains(&format!("{n}^((")) && c.left.contains("@sum(")) {
        return true;
    }
    // （引数も書いた g(x)=x-f(x)/f'(x) は、g を決める行）
    let unargued = |n: &str| c.right.match_indices(&format!("{n}'")).any(|(k, m)| !c.right[k + m.len()..].trim_start_matches('\'').trim_start().starts_with('('));
    if called(&c.left) && own(&c.left).is_some_and(|n| !others().any(|l| l.starts_with(&format!("{n}(")))) && others().filter_map(|l| crate::parser::definition_head(l)).any(|h| h.1.len() == 1 && unargued(&h.0)) {
        return true;
    }
    // 決めた関数の値・導関数だけの右辺 2x=f'(x)・(x-1)(x-2)=P(x)
    let bare: String = c.right.replacen("^(-1)(", "(", 1).chars().filter(|c| *c != '\'').collect();
    let apart = |n: &str| !c.left.contains(&format!("{n}(")) && !c.left.contains(&format!("{n}'")) && !c.left.contains(&format!("{n}^"));
    let others_only = |n: &str| !c.left.contains("@toward") && crate::generic::Scan::new(&c.left).is_some_and(|s| !s.names().iter().any(|m| m == n));
    // 引数は 1 つで、左辺も同じ文字の式（a^2=f(x,y) は、f の値の曲線）
    let same_letter = || bare.split_once('(').is_some_and(|(_, a)| a.strip_suffix(')').is_some_and(|a| bare_name(a) && crate::generic::Scan::new(&c.left).is_some_and(|s| s.names().iter().any(|n| n == a.trim()))));
    if called(&bare) && same_letter() && !head_like(&c.left) && own(&bare).is_some_and(|n| others_only(&n)) && own(&bare).is_some_and(|n| apart(&n) && others().filter_map(|l| crate::parser::definition_head(l)).any(|h| h.0 == n)) {
        return true;
    }
    // 番号で決めた関数 H_n(x)=… の H_2(x)
    if called(&c.right) && !head_like(&c.left) && squeezed.split_once('_').is_some_and(|(n, _)| others().any(|l| l.starts_with(&format!("{n}_(")))) {
        return true;
    }
    // 漸化式で決めた数列の a_(n) だけ
    if let Some((name, index)) = squeezed.split_once("_(") {
        let whole = index.strip_suffix(')').is_some_and(|k| k.len() == 1 && k.chars().all(|c| c.is_ascii_lowercase()));
        if whole && bare_name(name) && !head_like(&c.left) && !c.left.contains(&format!("{name}_(")) && others().any(|l| l.starts_with(&format!("{name}_(")) && l.contains(&format!("{name}_({}+", &index[..index.len() - 1]))) {
            return true;
        }
    }
    // 単位の列 e_2=S(e_1)
    if c.left.strip_prefix("e_").is_some_and(|k| k.chars().all(|c| c.is_ascii_digit())) && called(&c.right) {
        return true;
    }
    // 5=p(4): 決まった意味の数 p(n)
    let parts = squeezed.strip_prefix("p(").and_then(|r| r.strip_suffix(')')).is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()));
    if parts && c.left.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    // 条件の行 ABC=E の下の E=BCA
    if matches!(c.left.as_str(), "E" | "O") && others().any(|l| ["=E", "=-E", "=O"].iter().any(|w| l.ends_with(w))) {
        return true;
    }
    // 自分の名前を、決めた作用素の中で使う a=S(T(a))
    // 番号で決めた作用素 (Qu)_n=… の v=Q(R(v)) も: 入れ子の呼び出しの中に自分の名前があれば、定義ではない
    let nested = called(&c.right) && c.right.split_once('(').is_some_and(|(_, a)| a.contains('('));
    if nested && bare_name(&c.left) && mentions(&c.right, &c.left) {
        return true;
    }
    if bare_name(&c.left) && mentions(&c.right, &c.left) && others().filter_map(|l| l.split_once('(')).any(|(head, _)| bare_name(head) && squeezed.starts_with(&format!("{}(", head.trim()))) {
        return true;
    }
    // (1,2) は、共通部分・和集合・定義域との等式なら区間
    if c.left.starts_with(['(', '[']) && closing(&c.left) == Some(c.left.len() - 1) && ["@bigcap(", "@bigcup(", "{dom}", "{ran}", "Im(x↦", "@interior", "@cl("].iter().any(|w| squeezed.starts_with(w)) {
        return true;
    }
    // ほかの「名前だけの右辺」（4=M_12・1/2=h_12・ℤ=A）は、左に置くと定義の行になる
    // （「仮定 ⇒ 0=n」の結論は、定義にならない）
    if c.head.is_empty() && head_like(&c.right) {
        return false;
    }
    // 不定積分 @int(x)(…)
    let family = |t: &str| t.trim_start().strip_prefix("@int(").and_then(|r| r.split_once(')')).is_some_and(|(v, _)| !v.contains(','));
    if family(&c.right) && !c.left.contains("@int(") && !head_like(&c.left) {
        return true;
    }
    // f(a)=lim f(x)
    if squeezed.starts_with("@lim(") && circular(&c.left, &c.right) {
        return true;
    }
    // ∅=∂M は、∂M=∅ と同じ答えに
    if edgeless(&c.right, &c.left) {
        return true;
    }
    // ℤ=[0]∪[1]・ℝ=⋃(A+n)
    if matches!(c.left.as_str(), "ℤ" | "ℕ" | "ℚ" | "ℝ" | "ℂ" | "∅") && (c.right.contains("@gauss(") || c.right.contains("@bigcup(")) || c.left == "0" && c.right != "0" && !c.right.contains(['∅', '⦃']) {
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
    // φ(n)=Σ_{d|n}…
    if ["phi (n)", "sigma (n)", "mu (n)"].contains(&c.left.as_str()) && squeezed.starts_with("@sumset(") {
        return true;
    }
    // 1/2=E[X]・1={argmin}…: 数だけの左辺と、文字のある右辺
    // （(7)+(3)=(1) in R はイデアル、(-1,1)=U は区間）
    let ideal = src.contains("ℤ/") || c.right.contains(" in ");
    let wrapped = |t: &str| t.starts_with('(') && closing(t) == Some(t.len() - 1) && !fraction(&t[1..t.len() - 1]);
    let number = |t: &str| !ideal && !wrapped(t) && !t.contains(['@', '⦃', '⟦', '[', ']', '{', '∞', '…', ',']) && crate::generic::Scan::new(t).is_some_and(|s| s.names().is_empty() && !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(crate::parser::Tok::Const(crate::parser::Constant::E | crate::parser::Constant::I))))) && t.contains(|c: char| c.is_ascii_digit());
    if number(&c.left) && !number(&c.right) && crate::generic::Scan::new(&c.right).is_some_and(|s| !s.names().is_empty()) {
        return true;
    }
    // I=AB-BA・I_60=⟦…⟧ の I は、単位行列（決めた行があれば、その名前）
    let unit = c.left == "I" || c.left == "O" || c.left.strip_prefix("I_").is_some_and(|k| k.chars().all(|c| c.is_ascii_digit()));
    if unit && (c.right.contains(['⟦', '∘']) || c.right.starts_with('[') || src.lines().any(|l| l.contains('⟦') || ["∈M_(", "∈O(", "∈SO(", "∈GL(", "∈SL(", "∈U("].iter().any(|w| l.contains(w)) || l.starts_with("@arrow"))) && !c.right.contains("@int") && !others().any(|l| l.starts_with(&format!("{}=", c.left)) && l != format!("{}={}", c.left, c.right)) {
        return true;
    }
    // 2xz=det J。r=rank [I_r O; O O] は、右辺に自分の名前があるので、r の定義ではない（定義と読むと、r の中の r を開き続けて止まる）
    let itself = || crate::generic::Scan::new(&c.right).is_some_and(|s| s.names().iter().any(|n| n == c.left.trim()));
    if ["@det", "@tr", "@rank", "@div", "@lap", "@diff("].iter().any(|w| squeezed.starts_with(w)) && (!head_like(&c.left) && !c.left.contains(|c: char| c.is_ascii_uppercase() || c == '{') || itself()) && !c.left.contains(['@', '⟦']) {
        return true;
    }
    // e=π^4 の e は、置換・群の元の式が相手なら単位元
    // 巡回置換 s=(1 2 3)
    let cycle = |l: &str| l.split('(').skip(1).any(|t| t.split_once(')').is_some_and(|(t, _)| t.contains(' ') && t.chars().all(|c| c.is_ascii_digit() || c == ' ')));
    if c.left == "e" && src.lines().any(|l| cycle(l) || l.contains("∈S_") || l.trim_end().ends_with("∈G") || l.contains('⟦')) {
        return true;
    }
    // もう決めた群 G=(ℤ/7ℤ)^× と、元で書いた集合
    if bare_name(&c.left) && c.right.starts_with('⦃') && others().any(|l| l.split_once('=').is_some_and(|(n, r)| n.trim() == c.left && r.contains("ℤ/"))) {
        return true;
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
    let mut now = open_once(src, row)?;
    // ((A)-(B))=(0) は、かっこを外してから移項する
    for _ in 0..3 {
        let Some(next) = open_once(&now.0, &now.1) else { break };
        now = (next.0, next.1, if next.2.is_empty() { now.2 } else { next.2 });
    }
    Some(now)
}

/// 一覧の中の順番に頼る段のために、行を並べ直す: 計量 $ds^2=\dots$ は始めに、$f(z)=\sum_{n=-\infty}^\infty c_n(z-a)^n$ は、同じ $f(z)$ の式の後に
pub(crate) fn ordered(src: &str) -> Option<String> {
    if !src.contains("ds^(2)=") && !src.contains("@sum(n,-∞,∞)") {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let head = |l: &str| l.split_once('=').map(|(h, _)| h.trim().to_string());
    let rank = |l: &&str| {
        let t = l.trim();
        let series = t.contains("=@sum(n,-∞,∞)") || t.contains("= @sum(n,-∞,∞)");
        if t.starts_with("ds^(2)=") { 0 } else if series && lines.iter().any(|m| m.trim() != t && head(m).is_some() && head(m) == head(t)) { 2 } else { 1 }
    };
    let mut sorted = lines.clone();
    sorted.sort_by_key(rank);
    (sorted != lines).then(|| sorted.join("\n"))
}

fn open_once(src: &str, row: &str) -> Option<(String, String, &'static str)> {
    let claim = Claim::read(row)?;
    // 両側をくくってあり、片側が二重なら、もう片側のかっこも、くくっただけのもの。(0) はイデアルと書かないので、相手のかっこも。1 組ずつ一緒に外す
    let wrapped = |t: &str| stripped_once(t) != t;
    let zero = (claim.left == "(0)" || claim.right == "(0)") && !claim.left.contains('∩');
    let (mut left, mut right) = (claim.left.as_str(), claim.right.as_str());
    while wrapped(left) && wrapped(right) && (zero || unwrapped(left) != left || unwrapped(right) != right) {
        (left, right) = (stripped_once(left), stripped_once(right));
    }
    let mut plain = Claim { left: unwrapped(left).into(), right: unwrapped(right).into(), ..claim.clone() };
    // (L_21)=(2)・(…)=(a_(n)): 番号の付いた名前
    let indexed = |t: &str| t.split_once('_').is_some_and(|(n, k)| n.len() == 1 && n.chars().all(|c| c.is_ascii_alphabetic()) && (k.chars().all(|c| c.is_ascii_digit()) || k.starts_with('(') && closing(k) == Some(k.len() - 1)));
    // (M)=(⟦…⟧)・(C(p))=(C(1-p)): 決めた名前・関数の値は、イデアルでなくその値
    let value = |t: &str| t.starts_with('(') && (stripped(t) == "e" || capital(stripped(t)) || indexed(stripped(t)) || called(&stripped(t).replacen("^(-1)(", "(", 1)) || decided(stripped(t), src, row));
    if value(&plain.left) || value(&plain.right) {
        (plain.left, plain.right) = (stripped(&plain.left).into(), stripped(&plain.right).into());
    }
    // 名前を決める行 N=(ℤ∩[0,∞)) の右辺は、そのまま
    if claim.sign == "=" && claim.head.is_empty() && head_like(&claim.left) {
        plain.right.clone_from(&claim.right);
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
    // 自分の行 f(t)=y''+y は、f を決める行に数えない
    let rest = src.lines().filter(|l| l.trim() != row.trim()).collect::<Vec<_>>().join("\n");
    if backward(&now, &rest) {
        (now, why) = (now.turned(), TURNED);
    }
    let text = if now == claim { row.to_string() } else { now.text() };
    // もう決めた名前の 2 つ目の行 P=(3,6) は、主張（画面は、一覧に入れない）。前の行 P=2A の A が、その後の行で決まるときは、
    // 前の行を読めずに 2 つ目の行どうしを比べて「真」になるので、外しておく
    let later = || {
        let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| *l != row.trim()).collect();
        let at = lines.iter().position(|l| l.split_once('=').is_some_and(|(n, _)| n.trim() == now.left))?;
        let used = crate::generic::Scan::new(lines[at].split_once('=')?.1)?.names();
        lines[at + 1..].iter().any(|l| l.split_once('=').is_some_and(|(n, _)| used.iter().any(|u| u == n.trim()))).then_some(())
    };
    let twice = now.sign == "=" && now.head.is_empty() && src.lines().any(|l| l.trim() == row.trim()) && decided(&now.left, src, row) && later().is_some();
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
    // ∀m∈ℕ
    let counted = || after("@forall(").filter(|v| matches!(v.as_str(), "m" | "k" | "l") && (row.contains(&format!("({v}∈ℕ")) || row.contains(&format!("({v}∈(ℕ")))).map(|v| (v, "n"));
    let whole = after("@lim(").filter(|v| matches!(v.as_str(), "m" | "k" | "l") && row.contains(&format!("@lim({v},∞)"))).map(|v| (v, "n"));
    let complex = || after("@forall(").or_else(|| after("@exists(")).filter(|v| row.contains(&format!("({v}∈ℂ"))).map(|v| (v, "z"));
    let inner = || after("@int(").filter(|v| !matches!(v.as_str(), "r" | "d")).map(|v| (v, "x"));
    let (old, new) = whole.or_else(counted).or_else(complex).or_else(inner)?;
    let uses = |line: &str, n: &str| crate::generic::Scan::new(line).is_none_or(|s| s.names().iter().any(|v| v.strip_prefix(n).is_some_and(|r| r.chars().all(|c| c.is_ascii_digit()))));
    // ほかの関数 h(x)=… の中の x は、その行だけの変数
    let own = |l: &str| crate::parser::definition_head(l).is_some_and(|h| h.1.iter().any(|a| a == new));
    if old == new || uses(row, new) || src.lines().filter(|l| l.trim() != row.trim() && !own(l)).any(|l| uses(l, &old) || uses(l, new)) {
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
    Claim::read(row).is_some_and(|c| c.sign == "=" && c.head.is_empty() && (head_like(&c.left) && (bare_name(&c.left) || crate::parser::definition_head(row).is_some())))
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
    // 縁の無い図形 ∂M=∅ の M は、多様体かもしれない
    if edgeless(&claim.left, &claim.right) {
        return Vec::new();
    }
    // 自分の名前を右辺に使う A=A∪A は、定義にならない行（誤りのまま）
    if claim.sign == "=" && claim.head.is_empty() && bare_name(&claim.left) && mentions(&claim.right, &claim.left) {
        return Vec::new();
    }
    // 漸化式・数列の項の式 a_(n+1)=…・密度 f_(X)(x)=… は、主張ではない
    if claim.sign == "=" && claim.head.is_empty() && indexed_head(&claim.left) {
        return Vec::new();
    }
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
        if !circular(&m.right, &m.left) {
            add(&m.turned(), MOVED);
        }
    }
    let (l, r) = (sorted(&plain.left), sorted(&plain.right));
    if l.is_some() || r.is_some() {
        add(&Claim { left: l.unwrap_or_else(|| plain.left.clone()), right: r.unwrap_or_else(|| plain.right.clone()), ..plain.clone() }, SORTED);
    }
    if !circular(&plain.right, &plain.left) {
        add(&plain.turned(), TURNED);
    }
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
const SLOW_MS: f64 = 250.0;
/// 読み直しを始めてよいのは、読み始めてからここまで（1 行の判定が 1 秒を超えないように）
const LAST_MS: f64 = 600.0;

pub(crate) fn kept(source: &str) -> Kept {
    Kept(if INSIDE.with(Cell::get) || crate::second_reading::busy() { None } else { GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)) }, crate::timing::now_ms())
}

/// 上の行 $f(b)=0$ を「f はいつも 0」と読んだせいの「真」か: 行が $f'$ を使い、f を決める行がほかに無いのに、条件の行を使ったと言わない答え
fn pointwise(src: &str, row: &str, kind: &str) -> Option<String> {
    if crate::consistent::verdict(kind) != Some(true) || kind.contains("条件の行を満たす") {
        return None;
    }
    let lines = || src.lines().map(str::trim).filter(|l| *l != row.trim());
    lines().filter_map(|l| crate::derivatives::value_at_point(l).map(|n| (n, l))).find_map(|(n, l)| {
        let other = lines().any(|m| crate::derivatives::value_at_point(m).is_none() && crate::parser::definition_head(m).is_some_and(|h| h.0 == n));
        (row.contains(&format!("{n}'")) && !other).then(|| l.to_string())
    })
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
        let mut notes = crate::expand::notes();
        // 集合・群の行の反例は、図の説明にある
        if let Plot::Scene(s) = &plot {
            notes.extend(s.notes.iter().cloned());
        }
        (sure(&k) && pointwise(src, row, &k).is_none()).then_some((k, notes))
    })
}

/// 真偽の決まらなかった行を、同じ意味の書き方で読み直す
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(given) = kept.0 else { return read };
    let slow = !crate::mesh::fixed_timing() && crate::timing::now_ms() - kept.1 > SLOW_MS;
    let doubt = read.as_ref().ok().and_then(|p| pointwise(&given.src, &given.row, &kind(p)));
    let open = doubt.is_some() || !slow && match &read {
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
        // 図になる行には、書き直しの断りは要らない
        let said = read.as_ref().is_ok_and(|p| crate::consistent::verdict(&kind(p)).is_some());
        LATE.with(|l| {
            if let Some((_, why)) = l.borrow_mut().take().filter(|l| said && l.0 == given.row && !l.1.is_empty()) {
                crate::expand::add_note(why);
            }
        });
        return read;
    }
    INSIDE.with(|i| i.set(true));
    let (found, ..) = crate::expand::recorded(|| {
        let early = |_: &(String, &'static str)| crate::mesh::fixed_timing() || crate::timing::now_ms() - kept.1 < LAST_MS;
        let found = alternatives(&given.row, &given.src).into_iter().take_while(early).find_map(|(new, why)| answer(&followed(&given.src, &given.row, &new), &new, params, space).filter(|a| usable(&given.row, &a.0)).map(|a| (a, why)));
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        found
    });
    INSIDE.with(|i| i.set(false));
    let Some(((k, notes), why)) = found else {
        let Some(line) = doubt else { return read };
        crate::expand::clear_notes();
        crate::expand::set_kind(format!("真か偽か、この方法では決められません（{line} は、1 点での値の条件と読みました）"));
        return Ok(Plot::Multi(Vec::new()));
    };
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
        // 組み立てに時間がかかるので、違うものを全部出してから落ちる
        let bad = std::cell::RefCell::new(Vec::new());
        macro_rules! same {
            ($a:expr, $b:expr $(, $($m:tt)*)?) => {{ let (a, b) = (&$a, &$b); if *a != *b { bad.borrow_mut().push(format!("{}: {a:?} ≠ {b:?}", stringify!($a))); } }};
        }
        macro_rules! holds {
            ($a:expr) => { if !$a { bad.borrow_mut().push(stringify!($a).to_string()); } };
        }
        let of = |src: &str, row: &str| open(src, row).map(|o| o.1);
        let some = |t: &str| Some(t.to_string());
        same!(of("", "(⦃1,2⦄)=(@bigcap(k; k∈ℕ) [0,k])"), some("⦃1,2⦄=@bigcap(k; k∈ℕ) [0,k]"));
        same!(of("", "((((2)/(5))))=(-1)"), some("(((2)/(5)))=-1"));
        same!(of("", "(((2)/(5)))=-1"), None);
        same!(of("", "-(((3)/(7)))=(((7)/(3)))"), None);
        same!(of("", "((((6)/(7))))=((((2)/(7)))(((3)/(7))))"), some("(((6)/(7)))=(((2)/(7)))(((3)/(7)))"));
        same!(of("", "((((2)/(5))))-(-1)=0"), some("(((2)/(5)))=-1"));
        same!(of("", "(A∩B)=((1,2))"), some("A∩B=(1,2)"));
        same!(of("", "((A∩B))=(((1,2)))"), some("A∩B=(1,2)"));
        same!(of("", "((((5)/(7))))=((((7)/(5))))"), some("(((5)/(7)))=(((7)/(5)))"));
        same!(of("", "((((p)/(q)))(((q)/(p))))=((-1)^(k))"), some("(((p)/(q)))(((q)/(p)))=(-1)^(k)"));
        same!(of("y(t)=sin t", "f(t)=y''+y"), some("y''+y=f(t)"));
        same!(of("y(t)=sin t\nf(t)=y+y''", "f(t)=y+y''"), some("y+y''=f(t)"));
        same!(of("", "a+b=3⇒ 0=n"), some("a+b=3⇒ n=0"));
        same!(of("", "v=Q(R(v))"), some("Q(R(v))=v"));
        same!(of("", "f(x)=g'(x)"), None);
        same!(of("", "(6)=(2)"), None);
        same!(of("", "(@int(x,0,1)(y))=(2)"), some("@int(x,0,1)(y) =2"));
        same!(of("", "(((a)/(b)))-(((c)/(d)))=0"), some("((a)/(b))=((c)/(d))"));
        same!(of("", "(x^(2)+1)=(x+1)"), None);
        same!(of("", "@det (2A)-2 @det A=0"), some("@det (2A)=2 @det A"));
        same!(of("a,b∈G", "(ab)^(2)-a^(2)b^(2)=0"), some("(ab)^(2)=a^(2)b^(2)"));
        same!(of("a,b∈G", "(((ab)^(2))-(a^(2)b^(2)))=(0)"), some("(ab)^(2)=a^(2)b^(2)"));
        same!(of("", "(K)=(0)"), some("K=0"));
        same!(of("", "(L_21)=(2)"), some("L_21=2"));
        same!(of("a_(n+1)=2a_(n)", "(2^(n))=(a_(n))"), some("a_(n)=2^(n)"));
        same!(of("ABC=E", "E=BCA"), some("BCA=E"));
        same!(of("", "x^(2)-4=0"), None);
        same!(of("", "F(x)+C=@int(x)(f(x))"), some("@int(x)(f(x)) =F(x)+C"));
        same!(of("", "I=@int(x,0,1)(x)"), None);
        same!(of("a_(n+1)=2a_(n)", "2^(n)=a_(n)"), some("a_(n)=2^(n)"));
        same!(of("S(a)=(0,a_1,…)", "a=S(a)"), some("S(a)=a"));
        same!(of("", "a=a^(2)"), None);
        same!(of("", "5=p(4)"), some("p(4)=5"));
        same!(of("f(x)=x^(2)", "2x=f'(x)"), some("f'(x)=2x"));
        same!(of("", "2x=f'(x)"), None);
        same!(of("f(x)=2^(x)", "@logbase(2) x=f^(-1)(x)"), some("f^(-1)(x)=@logbase(2) x"));
        same!(of("", "((1)/(2))=E[X]"), some("E[X]=((1)/(2))"));
        same!(of("", "3x=@diff(x) (x^(2))+x"), some("@diff(x) (x^(2))+x=3x"));
        same!(of("", "2=1+1"), None);
        same!(of("", "r=@rank ⟦I_(r),O;O,O⟧"), some("@rank ⟦I_(r),O;O,O⟧=r"));
        same!(of("A=⟦1,2;3,4⟧", "d=@det A"), None);
        same!(of("R=ℤ/16ℤ", "(3)+(7)=(1) in R"), None);
        same!(of("U=(-1,0)∪(0,1)", "(-1,1)=U"), None);
        same!(of("f(x)=e^(x)", "f'(x)=f(x)"), None);
        same!(of("s=(1 2 3)", "e=s^(3)"), some("s^(3)=e"));
        same!(of("s=3", "e=s^(3)"), None);
        same!(of("H_(n)(x)=(x+1)^(n)", "(x+1)^(2)=H_2(x)"), some("H_2(x)=(x+1)^(2)"));
        same!(of("S_(n)=@sum(k,1,n) a_(k)", "2+a=S_(n)"), None);
        same!(of("", "0=f''(x)+f(x)"), some("f''(x)+f(x)=0"));
        same!(of("E=⦃x∣x∈((0,1])⦄", "E=@interior E"), some("@interior E=E"));
        same!(of("", "(1,∞)={dom} (t↦ ln t)"), some("{dom} (t↦ ln t)=(1,∞)"));
        same!(of("N=ℕ", "N=(ℤ∩[0,∞))"), None);
        same!(of("R(c)=(0,c_1,…)", "c=R(L(c))"), some("R(L(c))=c"));
        same!(of("", "ℤ=@gauss(0)∪@gauss(1)"), some("@gauss(0)∪@gauss(1)=ℤ"));
        same!(of("", "ℕ=ℤ"), None);
        same!(of("", "(C(p))=(C(1-p))"), some("C(p)=C(1-p)"));
        same!(of("M=⟦A,O;O,I⟧", "(M)=(⟦1,2;3,4⟧)"), some("M=⟦1,2;3,4⟧"));
        same!(of("", "(a)=(b)"), None);
        same!(of("A,B∈M_(n)(ℝ)", "I=AB-BA"), some("AB-BA=I"));
        same!(of("", "I=2A"), None);
        // 定義の行
        for (src, row) in [("f(x,y)=xy", "g(x,y)=@diff(x) f"), ("K_(n)=⟦1⟧", "a_(n)=@det K_(n)"), ("x_(n+1)=y_(n)", "y_(n+1)=x_(n)"), ("", "B(x)=@int(x)(x)"), ("A=(⦃1,2⦄)", "ℤ=A"), ("O(x)=x^(2)", "@toward(x,0)sin x=O(x)"), ("R=ℤ/2ℤ", "R⊨x-y=0"), ("", "e^(2)=s"), ("", "0=∅"), ("f(x)=x^(3)", "g(x)=x-((f(x))/(f'(x)))"), ("", "S^(3)=@tr (S)S^(2)"), ("", "[0,5]∖A=@bigcap(i; i∈I) B_(i)"), ("", "4=M_12"), ("", "((1)/(2))=h_(1,2)"), ("f(t)=t^(2)", "Df(3)=f(1)"), ("f(x,y)=xy", "a^(2)=f(x,y)"), ("", "{Sing} (f)=((0,0))"), ("P(x,y)=x", "K(P,Q)(x,y)=@diff(x) Q")] {
            same!(of(src, row), None, "{row}");
        }
        holds!(rewritten("@lim(x,a) f(x)=f(a)").is_empty() && of("", "f(a)=@lim(x,a) f(x)") == some("@lim(x,a) f(x)=f(a)"));
        holds!(rewritten("∂M=∅").is_empty() && of("", "∅=∂M") == some("∂M=∅"));
        holds!(rewritten("a_(n+1)=a_(n)+d").is_empty() && rewritten("f_(X)(x)=2x").is_empty());
        same!(open("P=2A\nA=(1,2)\nP=(3,6)", "P=(3,6)").unwrap().0, "P=2A\nA=(1,2)");
        assert!(bad.borrow().is_empty(), "{}", bad.borrow().join("\n"));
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
    fn rows_that_come_first() {
        assert_eq!(ordered("f(z)= @sum(n,-∞,∞) c_(n)z^(n)\nf(z)=((1)/(z))").as_deref(), Some("f(z)=((1)/(z))\nf(z)= @sum(n,-∞,∞) c_(n)z^(n)"));
        assert_eq!(ordered("A(r)=r\nds^(2)=dr^(2)").as_deref(), Some("ds^(2)=dr^(2)\nA(r)=r"));
        assert_eq!(ordered("ds^(2)=dr^(2)\nA(r)=r"), None);
        assert_eq!(ordered("g(z)= @sum(n,-∞,∞) c_(n)z^(n)\nf(z)=z"), None);
    }

    #[test]
    fn terms_and_bound_letters() {
        assert_eq!(of("n^(2)+…+2^(2)+1^(2)=3")[0], "1^(2)+2^(2)+…+n^(2)=3");
        assert_eq!(of("f(a+h)=O(h)+f(a)")[0], "f(a+h)=f(a)+O(h)");
        let name = |row: &str, src: &str| renamed(row, src);
        assert_eq!(name("@lim(m,∞) (floor(m)/m)=1", "").as_deref(), Some("@lim(n,∞) (floor(n)/n)=1"));
        assert_eq!(name("@lim(m,∞) (floor(m)/m)=1", "n=3"), None);
        assert_eq!(name("@forall(m∈ℕ) m>=1", "").as_deref(), Some("@forall(n∈ℕ) n>=1"));
        assert_eq!(name("@lim(m,∞) (m/n)=1", ""), None);
        assert!(name("g(y)>=0⇒ @int(y,a,b)(g(y)) >=0", "h(x)=x^(2)").is_some());
        assert_eq!(name("f(y)>=0⇒ @int(y,a,b)(f(y)) >=0", "").as_deref(), Some("f(x)>=0⇒ @int(x,a,b)(f(x)) >=0"));
        assert_eq!(name("@forall(w∈ℂ^(2)) (w_1=w_2)", "").as_deref(), Some("@forall(z∈ℂ^(2)) (z_1=z_2)"));
    }

    #[test]
    fn torn_rows() {
        for row in ["(a⦄=(b", "(a⦄)=(b)", "((⦃a)=b⦄", "{a=b}", "_(⦃=1", "f(⦃x⦄=)", "a_(⦄=1", "(⟦1⟧=⦃⦄)"] {
            let _ = (open("A=A∪A", row), of(row), renamed(row, ""), head_like(row));
        }
        assert_eq!(open("A = A∪A", "A=A∪A"), None);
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
