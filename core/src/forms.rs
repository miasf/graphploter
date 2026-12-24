//! 微分形式 $\omega=P\,dx+Q\,dy$・$f\,dx\wedge dy$ と、数のベクトルの $u\wedge v$（文書 36 の RG2）。
//!
//! 係数は計算エンジンの文のまま持ち（[`Form`]）、読む・∧・外微分 d はどれも文の書き直しだけでする。値・図・真偽は、係数の式を今までの道に渡して出す:
//!
//! - 積分 $\int_D d\omega$・$\oint_{\partial D}\omega$（`latex.ts` の印 `{form}` か、d の文字が形式の名前 `{d_omega}`）は、[`rewrite`] が係数ごとの
//!   今までの積分（$\int P\,dx$・$\iint f\,dx\,dy$・$\iint(P,Q,R)\cdot d\mathbf S$）の和に書き直す
//! - 形式の行は [`crate::views::forms`]（図と種類の文）と [`report`]（右下の式）、等式の行はそこの真偽
//! - `∧` は「かつ」と同じ字。形式と読むのは、`d` と座標（`dx`）・形式の名前のある式だけ（[`Book::is_form`]）。
//!   `d` というスライダー・定義があれば、`d x` は今までどおり積。両側が数のベクトルなら [`vectors`]。どちらでもなければ今までの読み
//!
//! $dx_i\wedge dx_i=0$、$dx_j\wedge dx_i=-dx_i\wedge dx_j$ なので、項は座標の順に並べた組ごとに 1 つ（並べ替えの符号を係数に付ける）。

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::parser::{tokenize, Rel, Tok, Token};

/// 微分形式: 座標の番号の組（小さい順）→ 係数（計算エンジンの文）。0 次は空の組
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Form {
    pub degree: usize,
    pub terms: BTreeMap<Vec<usize>, String>,
}

/// 形式の座標（この順に並べる）。x, y, z のほかは、極座標・媒介変数の文字
const COORDS: [&str; 10] = ["x", "y", "z", "w", "r", "s", "t", "u", "v", "theta"];
const PHI: &str = "phi";

fn coord(name: &str) -> Option<usize> {
    if name == PHI {
        return Some(COORDS.len());
    }
    COORDS.iter().position(|c| *c == name)
}

pub(crate) fn coord_name(k: usize) -> &'static str {
    COORDS.get(k).copied().unwrap_or(PHI)
}

/// 式の一覧（形式の名前・関数の引数の文字を引く）
pub(crate) struct Book<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
}

/// 字句と、元の文（文字の並び）
struct Text {
    chars: Vec<char>,
    toks: Vec<Token>,
}

impl Text {
    fn read(s: &str) -> Option<Text> {
        // 集合の個数 |𝒫(A)| は、字句の頭で命令に替わる（字句の位置は、替えた後の文のもの）
        let counted = crate::views::set_of_sets::counted(s);
        let s = counted.as_deref().unwrap_or(s);
        let mut toks = tokenize(s).ok()?;
        if matches!(toks.last().map(|t| &t.tok), Some(Tok::Eof)) {
            toks.pop();
        }
        let chars: Vec<char> = s.chars().collect();
        toks.iter().all(|t| t.pos < chars.len()).then_some(Text { chars, toks })
    }

    /// 字句 a..b の元の文
    fn slice(&self, a: usize, b: usize) -> String {
        if a >= b {
            return String::new();
        }
        let end = self.toks.get(b).map_or(self.chars.len(), |t| t.pos);
        self.chars[self.toks[a].pos..end].iter().collect::<String>().trim().to_string()
    }

    fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    fn var(&self, k: usize) -> Option<&str> {
        if let Some(Tok::Var(v)) = self.tok(k) { Some(v) } else { None }
    }

    /// 開き括弧の字句 k に合う閉じ括弧
    fn close(&self, k: usize) -> Option<usize> {
        let mut depth = 0;
        for j in k..self.toks.len() {
            depth += step(&self.toks[j].tok);
            if depth == 0 {
                return Some(j);
            }
        }
        None
    }

    /// 括弧の外で `at` に当たる字句の位置
    fn outside(&self, a: usize, b: usize, at: impl Fn(usize) -> bool) -> Vec<usize> {
        let mut depth = 0;
        let mut out = Vec::new();
        for k in a..b {
            if depth == 0 && at(k) {
                out.push(k);
            }
            depth += step(&self.toks[k].tok);
        }
        out
    }
}

fn step(t: &Tok) -> i32 {
    match t {
        Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => 1,
        Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => -1,
        _ => 0,
    }
}

/// 積の中の 1 つ
enum Factor {
    Scalar(String),
    Form(Form),
}

fn times(a: &str, b: &str) -> String {
    match (a, b) {
        ("1", c) | (c, "1") => c.to_string(),
        _ => format!("({a})*({b})"),
    }
}

impl Form {
    fn scalar(text: &str) -> Form {
        Form { degree: 0, terms: BTreeMap::from([(Vec::new(), text.to_string())]) }
    }

    fn single(k: usize) -> Form {
        Form { degree: 1, terms: BTreeMap::from([(vec![k], "1".to_string())]) }
    }

    fn put(&mut self, key: Vec<usize>, coef: String) {
        let new = match self.terms.remove(&key) {
            Some(old) => format!("{old}+({coef})"),
            None => coef,
        };
        self.terms.insert(key, new);
    }

    fn scaled(&self, by: &str) -> Form {
        Form { degree: self.degree, terms: self.terms.iter().map(|(k, c)| (k.clone(), times(by, c))).collect() }
    }

    /// 足し算。0（項の無い形式・数の 0）は、どの次数にも足せる
    fn plus(self, other: Form) -> Result<Form, String> {
        let nothing = |f: &Form| f.terms.values().all(|c| c.trim_matches(['(', ')', '-', ' ']) == "0");
        if self.degree != other.degree {
            if nothing(&other) {
                return Ok(self);
            }
            if nothing(&self) {
                return Ok(other);
            }
            return Err(format!("{} 次の形式と {} 次の形式は足せません", self.degree, other.degree));
        }
        let mut out = self;
        other.terms.into_iter().for_each(|(k, c)| out.put(k, c));
        Ok(out)
    }

    pub(crate) fn minus(self, other: Form) -> Result<Form, String> {
        self.plus(other.scaled("-1"))
    }

    pub(crate) fn wedge(&self, other: &Form) -> Form {
        let mut out = Form { degree: self.degree + other.degree, ..Default::default() };
        for (a, f) in &self.terms {
            for (b, g) in &other.terms {
                if let Some((key, odd)) = ordered(a, b) {
                    let c = times(f, g);
                    out.put(key, if odd { format!("-({c})") } else { c });
                }
            }
        }
        out
    }
}

/// 2 つの組をつなげて小さい順に並べた組と、入れ替えの回数が奇数か。同じ座標があれば None（$dx\wedge dx=0$）
fn ordered(a: &[usize], b: &[usize]) -> Option<(Vec<usize>, bool)> {
    let mut all = [a, b].concat();
    let mut odd = false;
    for i in 1..all.len() {
        let mut j = i;
        while j > 0 && all[j - 1] > all[j] {
            all.swap(j - 1, j);
            odd = !odd;
            j -= 1;
        }
    }
    all.windows(2).all(|w| w[0] != w[1]).then_some((all, odd))
}

const DEEP: usize = 24;

impl<'a> Book<'a> {
    pub(crate) fn new(lines: Vec<&'a str>, params: &'a Params) -> Book<'a> {
        Book { lines, params }
    }

    /// `d` が微分の印か（同じ名前のスライダー・定義があれば、積の文字）
    fn free(&self) -> bool {
        // d(f)=0 は、f が決めてある関数・形式なら、d という関数の定義でなく等式
        !self.params.contains_key("d") && self.sides("d").is_none_or(|(args, _)| matches!(args.as_slice(), [a] if *a != "d" && self.sides(a).is_some()))
    }

    /// 名前を決めた行の、引数の文字と右辺
    pub(crate) fn sides(&self, name: &str) -> Option<(Vec<&'a str>, &'a str)> {
        let written = crate::views::written(name);
        self.lines.iter().find_map(|l| {
            let (left, right) = l.split_once('=')?;
            let rest = left.trim().strip_prefix(written.as_str())?.trim();
            if right.starts_with('=') || right.trim().is_empty() {
                return None;
            }
            if rest.is_empty() {
                return Some((Vec::new(), right.trim()));
            }
            let args = rest.strip_prefix('(')?.strip_suffix(')')?;
            let args: Vec<&str> = args.split(',').map(str::trim).collect();
            // 引数の i は、虚数単位でなく番号の文字
            let name = |a: &str| a == "i" || a == "e" || Text::read(a).is_some_and(|t| matches!(t.toks.as_slice(), [Token { tok: Tok::Var(_), .. }]));
            args.iter().all(|a| name(a)).then_some((args, right.trim()))
        })
    }

    /// 形式を決めた名前の右辺
    fn named(&self, name: &str, depth: usize) -> Option<&'a str> {
        let (args, right) = self.sides(name).filter(|(a, _)| a.is_empty())?;
        (args.is_empty() && depth < DEEP && !self.params.contains_key(name) && self.formal(right, depth + 1)).then_some(right)
    }

    /// 早く帰るための目安: d の字も、形式を決めていそうな行も無ければ、形式の行でない
    fn worth(&self, text: &str) -> bool {
        text.contains('d') || self.lines.iter().any(|l| l.contains('d') && l.contains('='))
    }

    /// 式の文が、次数 1 以上の微分形式か
    pub(crate) fn is_form(&self, text: &str) -> bool {
        self.formal(text, 0)
    }

    fn formal(&self, text: &str, depth: usize) -> bool {
        if !self.worth(text) {
            return false;
        }
        let Some(t) = Text::read(text) else { return false };
        self.formal_in(&t, 0, t.toks.len(), depth)
    }

    fn formal_in(&self, t: &Text, a: usize, b: usize, depth: usize) -> bool {
        let plain = t.toks[a..b].iter().any(|t| matches!(t.tok, Tok::Rel(_) | Tok::Op(_) | Tok::Comma | Tok::LMat | Tok::Str(_)) && !matches!(&t.tok, Tok::Op(o) if o == "diff"));
        !plain && (a..b).any(|k| self.differential(t, k, b, depth).is_some() || t.var(k).is_some_and(|v| t.tok(k + 1) != Some(&Tok::LParen) && self.named(v, depth).is_some()))
    }

    /// 字句 k が微分の `d` で、後ろが座標・形式の名前・関数・括弧なら、その中身の終わり
    fn differential(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<usize> {
        if t.var(k) != Some("d") || k + 1 >= b || !self.free() {
            return None;
        }
        if matches!(t.tok(k + 1), Some(Tok::LParen)) {
            let end = t.close(k + 1).filter(|j| *j < b)?;
            // 中身は、座標か決めた関数・形式の式（分割の幅 d(Δ) のような、決めていない名前は形式でない）
            let known = |j: usize| t.var(j).is_none_or(|v| v == "d" || coord(v).is_some() || self.params.contains_key(v) || self.sides(v).is_some());
            let moves = (k + 2..end).any(|j| t.var(j).is_some_and(|v| coord(v).is_some() || self.sides(v).is_some()));
            return ((k + 2..end).all(known) && moves).then_some(end + 1);
        }
        let v = t.var(k + 1)?;
        // d d ω
        if v == "d" {
            return self.differential(t, k + 1, b, depth);
        }
        let defined = self.sides(v);
        if t.tok(k + 2) == Some(&Tok::LParen) && defined.as_ref().is_some_and(|(a, _)| !a.is_empty()) {
            return t.close(k + 2).filter(|j| *j < b).map(|j| j + 1);
        }
        (defined.is_some() || coord(v).is_some() && !self.params.contains_key(v)).then_some(k + 2)
    }

    /// 式の文を微分形式に。0 次（関数・数）でもよい
    pub(crate) fn read(&self, text: &str) -> Result<Form, String> {
        self.read_at(text, 0)
    }

    fn read_at(&self, text: &str, depth: usize) -> Result<Form, String> {
        if depth >= DEEP {
            return Err("微分形式の定義が、自分自身を使っています".into());
        }
        let t = Text::read(text).ok_or("微分形式の式を読めません")?;
        self.sum(&t, 0, t.toks.len(), depth)
    }

    fn sum(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        if a >= b {
            return Err("微分形式の式が途中です".into());
        }
        // 項の頭の − と、項の間の + −（`^-1` のような、演算の直後の符号は項の間でない）
        let cuts = t.outside(a, b, |k| {
            matches!(t.toks[k].tok, Tok::Plus | Tok::Minus) && (k == a || !matches!(t.toks[k - 1].tok, Tok::Star | Tok::Slash | Tok::Caret | Tok::Sym(_) | Tok::Plus | Tok::Minus))
        });
        let mut edges = cuts.clone();
        if edges.first() != Some(&a) {
            edges.insert(0, a);
        }
        let mut out: Option<Form> = None;
        for (i, &from) in edges.iter().enumerate() {
            let to = edges.get(i + 1).copied().unwrap_or(b);
            let signed = cuts.contains(&from);
            let f = self.wedges(t, from + usize::from(signed), to, depth)?;
            let f = if signed && t.toks[from].tok == Tok::Minus { f.scaled("-1") } else { f };
            out = Some(match out {
                None => f,
                Some(o) => o.plus(f)?,
            });
        }
        out.ok_or_else(|| "微分形式の式が途中です".into())
    }

    fn wedges(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        let mut out: Option<Form> = None;
        let mut from = a;
        for to in t.outside(a, b, |k| t.toks[k].tok == Tok::Sym('∧')).into_iter().chain([b]) {
            // ∧ の直後の − は、その因子の符号
            let minus = t.tok(from) == Some(&Tok::Minus) && from < to;
            let f = self.product(t, from + usize::from(minus), to, depth)?;
            let f = if minus { f.scaled("-1") } else { f };
            out = Some(match out {
                None => f,
                Some(o) => o.wedge(&f),
            });
            from = to + 1;
        }
        out.ok_or_else(|| "微分形式の式が途中です".into())
    }

    fn product(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        if a >= b {
            return Err("∧・+・− の隣に、微分形式を書いてください".into());
        }
        let mut factors: Vec<Factor> = Vec::new();
        let mut from = a;
        let mut k = a;
        let flush = |from: usize, to: usize, factors: &mut Vec<Factor>| -> Result<(), String> {
            let (mut p, mut q) = (from, to);
            // 形式を割る `ω/2`: 後ろの数の部分の全部で割る
            let divide = p < q && t.toks[p].tok == Tok::Slash;
            // まだ無い演算を、掛け算の係数と読まない（文書 39 で作る）
            if p < q && from == a && matches!(t.toks[p].tok, Tok::Star | Tok::Sym('⋆')) {
                return Err("微分形式の星 ⋆ は、まだ計算できません".into());
            }
            self.known(t, p, q)?;
            while p < q && matches!(t.toks[p].tok, Tok::Star | Tok::Slash) {
                p += 1;
            }
            while p < q && t.toks[q - 1].tok == Tok::Star {
                q -= 1;
            }
            if p < q {
                if t.toks[q - 1].tok == Tok::Slash {
                    return Err("微分形式では割れません".into());
                }
                let s = self.coefficient(t, p, q);
                factors.push(Factor::Scalar(if divide { format!("1/({s})") } else { s }));
            }
            Ok(())
        };
        while k < b {
            if let Some(end) = self.differential(t, k, b, depth) {
                flush(from, k, &mut factors)?;
                factors.push(Factor::Form(self.exterior(t, k + 1, end, depth)?));
                (from, k) = (end, end);
                continue;
            }
            let call = k > a && (matches!(t.toks[k - 1].tok, Tok::Func(_) | Tok::Recip(..) | Tok::Op(_) | Tok::Caret) || t.var(k - 1).is_some_and(|v| self.sides(v).is_some_and(|s| !s.0.is_empty())));
            if t.toks[k].tok == Tok::LParen {
                let end = t.close(k).filter(|j| *j < b).ok_or("括弧が閉じていません")?;
                if self.formal_in(t, k + 1, end, depth) {
                    if call {
                        return Err("関数の引数・指数に、微分形式は書けません".into());
                    }
                    flush(from, k, &mut factors)?;
                    factors.push(Factor::Form(self.sum(t, k + 1, end, depth)?));
                    from = end + 1;
                }
                k = end + 1;
                continue;
            }
            if let Some(right) = t.var(k).filter(|_| t.tok(k + 1) != Some(&Tok::LParen)).and_then(|v| self.named(v, depth)) {
                flush(from, k, &mut factors)?;
                factors.push(Factor::Form(self.read_at(right, depth + 1)?));
                from = k + 1;
            }
            k += 1;
        }
        flush(from, b, &mut factors)?;
        let mut coef = String::from("1");
        let mut form: Option<Form> = None;
        for f in factors {
            match f {
                Factor::Scalar(s) => coef = times(&coef, &s),
                Factor::Form(f) => {
                    form = Some(match form {
                        None => f,
                        Some(o) if o.degree == 0 || f.degree == 0 => o.wedge(&f),
                        Some(_) => return Err("微分形式どうしの積は、∧ で書いてください（dx ∧ dy）".into()),
                    })
                }
            }
        }
        Ok(match form {
            None => Form::scalar(&coef),
            Some(f) => f.scaled(&coef),
        })
    }

    /// 係数の字句 a..b に、まだ無い形式の演算・決まっていない文字があれば断る（読み飛ばすと、値や真偽が変わる）
    fn known(&self, t: &Text, a: usize, b: usize) -> Result<(), String> {
        for k in a..b {
            if t.toks[k].tok == Tok::Sym('⋆') {
                return Err("微分形式の星 ⋆ は、まだ計算できません".into());
            }
            let Some(v) = t.var(k) else { continue };
            if v == "∗" {
                return Err("微分形式の引き戻し F^* は、まだ計算できません".into());
            }
            if v.starts_with("iota") || v == "delta" && !self.params.contains_key(v) && self.sides(v).is_none() {
                return Err("微分形式の ι_X・δ は、まだ計算できません".into());
            }
            // 右辺に ∧ があるのに形式と読めない名前（座標にまだ使えない dx_5 など）を、数の関数と読まない（dA が 0 になる）
            if self.sides(v).is_some_and(|(args, right)| args.is_empty() && right.contains('∧') && right.contains('d')) && !self.is_form(v) {
                return Err(format!("{v} を、微分形式として読めません（座標は x, y, z, w などで書いてください）"));
            }
            // x_5 のような番号つきの文字は、座標にまだ使えない
            // （x_5 は、字句では 1 つの名前 x5）
            let numbered = v.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').len() < v.len();
            if numbered && !self.params.contains_key(v) && self.sides(v).is_none() {
                return Err(format!("{v} は、微分形式の座標にまだ使えません（x, y, z, w などで書いてください）"));
            }
        }
        Ok(())
    }

    /// 係数の文。引数を書かない関数の名前 `f` は、定義の文字の `f(x,y)` に
    fn coefficient(&self, t: &Text, a: usize, b: usize) -> String {
        let mut out = String::new();
        for k in a..b {
            out.push_str(&t.slice(k, k + 1));
            out.push(' ');
            if let Some((args, _)) = t.var(k).filter(|_| t.tok(k + 1) != Some(&Tok::LParen)).and_then(|v| self.sides(v)).filter(|s| !s.0.is_empty()) {
                out.push_str(&format!("({}) ", args.join(",")));
            }
        }
        out.trim().to_string()
    }

    /// `d` の後ろの中身（字句 a..b）の外微分
    fn exterior(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        if let Some(k) = t.var(a).filter(|_| b == a + 1).and_then(coord).filter(|_| t.var(a).is_some_and(|v| self.sides(v).is_none())) {
            return Ok(Form::single(k));
        }
        Ok(self.derivative(&self.sum(t, a, b, depth)?))
    }

    /// 外微分 $d(f\,dx_I)=\sum_k\frac{\partial f}{\partial x_k}dx_k\wedge dx_I$
    pub(crate) fn derivative(&self, f: &Form) -> Form {
        let mut out = Form { degree: f.degree + 1, ..Default::default() };
        for (key, c) in &f.terms {
            for k in self.letters(c, 0) {
                if let Some((all, odd)) = ordered(&[k], key) {
                    let v = coord_name(k);
                    out.put(all, format!("{}@diff({v}) ({c})", if odd { "-" } else { "" }));
                }
            }
        }
        out
    }

    /// 係数の文に出る座標の番号（名前の値の右辺の中も）
    pub(crate) fn letters(&self, c: &str, depth: usize) -> Vec<usize> {
        let Some(t) = Text::read(c) else { return Vec::new() };
        let mut out: Vec<usize> = Vec::new();
        for k in 0..t.toks.len() {
            let Some(v) = t.var(k) else { continue };
            match self.sides(v) {
                Some((args, right)) if args.is_empty() && depth < DEEP => out.extend(self.letters(right, depth + 1)),
                Some(_) => {}
                None if self.params.contains_key(v) => {}
                None => out.extend(coord(v)),
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// 等式の行の両側（右が 0 でもよい）。どちらも微分形式でなければ None。`dx+dy=0` のように、名前も d(…) も ∧ も無い 1 次の式だけの等式は、
    /// 微分方程式の書き方なので受けない
    pub(crate) fn equation(&self, text: &str) -> Option<(String, String)> {
        if !text.contains('=') || !self.worth(text) {
            return None;
        }
        let t = Text::read(text)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        let [k] = cuts[..] else { return None };
        if t.toks[k].tok != Tok::Rel(Rel::Eq) || k == 0 || k + 1 == n {
            return None;
        }
        let (l, r) = (t.slice(0, k), t.slice(k + 1, n));
        let zero = |s: &str| s.trim() == "0";
        let (a, b) = (self.is_form(&l), self.is_form(&r));
        if !(a || zero(&l)) || !(b || zero(&r)) || !(a || b) {
            return None;
        }
        // その名前を決めている行そのものは、定義
        if t.var(0).filter(|_| k == 1).and_then(|v| self.sides(v)).is_some_and(|(a, right)| a.is_empty() && right == r) {
            return None;
        }
        // 名前 1 つだけの左辺は、その名前の定義の行（ほかの行が決めていれば、等しいかの主張）
        let bare = (0..n).all(|j| match t.tok(j) {
            Some(Tok::Sym('∧')) => false,
            Some(Tok::Var(v)) => !(v == "d" && (t.tok(j + 1) == Some(&Tok::LParen) || t.var(j + 1).is_some_and(|w| coord(w).is_none() || self.sides(w).is_some()))) && self.named(v, 0).is_none(),
            _ => true,
        });
        (!bare || !(zero(&l) || zero(&r))).then_some((l, r))
    }
}

/// 形式を決める行 `{omega}=x dy-y dx` の名前と右辺
pub(crate) fn definition<'b>(line: &'b str, book: &Book) -> Option<(String, &'b str)> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let name = crate::views::unwritten(left);
    let simple = crate::views::written(&name) == left && name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_') && name != "d";
    (simple && !right.contains('=') && coord(&name).is_none() && !book.params.contains_key(&name) && book.is_form(right)).then_some((name, right.trim()))
}

/// 微分形式の行（定義・式・等式）か。`∧` を値の論理として書き直さないため（[`crate::value_logic`]）
pub(crate) fn owns(line: &str, lines: &[&str], params: &Params) -> bool {
    let book = Book::new(lines.to_vec(), params);
    book.is_form(line) || definition(line, &book).is_some() || book.equation(line).is_some()
}

// ---------------------------------------------------------------------------
// 積分とベクトルの ∧ の書き直し
// ---------------------------------------------------------------------------

/// 定義の行の、形式の積分・ベクトルの ∧ を書き直す（どれも変わらなければ None）
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    let wanted = |l: &str| l.contains("@intset(") || l.contains('∧');
    if !lines.iter().any(|l| wanted(l)) {
        return None;
    }
    let mut changed = false;
    let out = lines
        .iter()
        .map(|l| match wanted(l).then(|| rewrite_with(l, lines, params)) {
            Some(Ok(Some(t))) => {
                changed = true;
                t
            }
            _ => l.to_string(),
        })
        .collect();
    changed.then_some(out)
}

/// これから読む行の、形式の積分・ベクトルの ∧ を書き直す（変わらなければ None）
pub(crate) fn rewrite(source: &str, params: &Params) -> Result<Option<String>, String> {
    if !source.contains("@intset(") && !source.contains('∧') {
        return Ok(None);
    }
    let defs = crate::expand::current_defs();
    let out = rewrite_with(source, &defs.views.lines(), params)?;
    if out.is_some() {
        // 使った形式・集合・ベクトルの行が変われば、計算し直す
        note_names(source, &defs.views.lines(), params);
    }
    Ok(out)
}

/// 文に出る名前（名前の行の右辺の中も）を、使ったと数える
pub(crate) fn note_names(text: &str, lines: &[&str], params: &Params) {
    let book = Book::new(lines.to_vec(), params);
    let mut seen: Vec<String> = Vec::new();
    let mut todo = vec![text.to_string()];
    while let Some(s) = todo.pop() {
        crate::views::note_sliders(&s, params);
        let Some(t) = Text::read(&s) else { continue };
        for k in 0..t.toks.len() {
            let Some(v) = t.var(k).map(|v| v.strip_prefix("d_").unwrap_or(v)) else { continue };
            if seen.iter().any(|n| n == v) {
                continue;
            }
            seen.push(v.to_string());
            if let Some((_, right)) = book.sides(v) {
                crate::expand::note_used(v);
                todo.push(right.to_string());
            }
        }
    }
}

fn rewrite_with(source: &str, lines: &[&str], params: &Params) -> Result<Option<String>, String> {
    let book = Book::new(lines.to_vec(), params);
    let integrals = book.integrals(source)?;
    let text = integrals.as_deref().unwrap_or(source);
    Ok(book.vectors(text).or(integrals))
}

/// 文字の並び `chars` の `(` に合う閉じ括弧
fn matching(chars: &[char], open: usize) -> Option<usize> {
    crate::views::matching(chars, open)
}

impl Book<'_> {
    /// 微分形式の積分 `@intset(範囲; {form})(ω)`・`@intset(範囲; {d_omega})(1)` を、係数ごとの積分の和に
    fn integrals(&self, source: &str) -> Result<Option<String>, String> {
        const HEAD: &str = "@intset(";
        let mut out = String::new();
        let mut rest = source;
        let mut changed = false;
        while let Some(at) = rest.find(HEAD) {
            let (before, tail) = rest.split_at(at);
            out.push_str(before);
            let chars: Vec<char> = tail.chars().collect();
            let open = HEAD.len() - 1;
            let whole = matching(&chars, open).and_then(|close| {
                let body = (close + 1..chars.len()).find(|k| chars[*k] != ' ').filter(|k| chars[*k] == '(')?;
                Some((close, body, matching(&chars, body)?))
            });
            let Some((close, body, end)) = whole else {
                out.push_str(HEAD);
                rest = &tail[HEAD.len()..];
                continue;
            };
            let head: String = chars[open + 1..close].iter().collect();
            let inner: String = chars[body + 1..end].iter().collect();
            let len: usize = chars[..=end].iter().map(|c| c.len_utf8()).sum();
            match self.integral(&head, &inner)? {
                Some(t) => {
                    out.push_str(&t);
                    changed = true;
                }
                None => {
                    // 中身の中の積分も見る
                    out.push_str(&format!("{HEAD}{head})({})", self.integrals(&inner)?.inspect(|_| changed = true).unwrap_or(inner)));
                }
            }
            rest = &tail[len..];
        }
        out.push_str(rest);
        Ok(changed.then_some(out))
    }

    fn integral(&self, head: &str, body: &str) -> Result<Option<String>, String> {
        let Some((region, marks)) = head.rsplit_once(';') else { return Ok(None) };
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        let rev = marks.contains(&"{rev}");
        let form = if marks.contains(&"{form}") {
            if !self.is_form(body) {
                return Err("積分の変数を dx のように書いてください（微分形式の名前なら、ω = x dy − y dx のように行で決めてください）".into());
            }
            self.read(body)?
        } else {
            let names: Vec<&str> = marks.iter().filter_map(|m| m.strip_prefix("{d_")?.strip_suffix('}')).collect();
            let [name] = names[..] else { return Ok(None) };
            let Some(right) = self.named(name, 0) else { return Ok(None) };
            self.derivative(&self.read(right)?).scaled(body)
        };
        let points = self.region(region);
        let named = |k: usize| form.terms.keys().any(|key| key.contains(&k));
        if form.terms.keys().flatten().any(|k| *k > 2) {
            return Err("微分形式の積分は、座標 x, y, z の形式で書いてください".into());
        }
        // 範囲の座標の数。分からなければ、形式に出る文字から
        let solid = points.as_ref().map_or(named(2) || form.degree == 3, |p| p.1 == 3) || named(2);
        let region = match points {
            Some((text, _)) if solid => text.replace("(x,y)", "(x,y,z)"),
            Some((text, _)) => text,
            None => region.trim().to_string(),
        };
        let minus = if rev { ",{rev}" } else { "" };
        let get = |key: &[usize]| form.terms.get(key).cloned();
        let one = |marks: &str, c: &str| format!("@intset({region}; {marks})({c})");
        let parts: Vec<String> = match form.degree {
            1 => (0..3).filter_map(|k| Some(one(&format!("{{d_{}}}{minus}", coord_name(k)), &get(&[k])?))).collect(),
            2 if solid => {
                // P dy∧dz + Q dz∧dx + R dx∧dy = (P, Q, R)·dS
                let part = |key: [usize; 2], flip: bool| get(&key).map_or("0".to_string(), |c| if flip { format!("-({c})") } else { c });
                vec![one(&format!("{{vec}},{{d_S}}{minus}"), &format!("({},{},{})", part([1, 2], false), part([0, 2], true), part([0, 1], false)))]
            }
            // 平面の領域・立体は、dx∧dy・dx∧dy∧dz の向き。逆の向きなら符号を変える
            2 => get(&[0, 1]).map(|c| one("{d_x},{d_y}", &if rev { format!("-({c})") } else { c })).into_iter().collect(),
            3 => get(&[0, 1, 2]).map(|c| one("{d_x},{d_y},{d_z}", &if rev { format!("-({c})") } else { c })).into_iter().collect(),
            _ => Vec::new(),
        };
        Ok(Some(match parts.as_slice() {
            [] => "0".to_string(),
            [p] => format!("({p})"),
            _ => format!("({})", parts.join("+")),
        }))
    }

    /// 範囲の文 `(x,y),条件` と、点の座標の数。名前の集合 `(x,y),(x,y)∈D`・`∈∂(D)` なら、その定義の点の数
    fn region(&self, text: &str) -> Option<(String, usize)> {
        let text = text.trim();
        let chars: Vec<char> = text.chars().collect();
        let end = matching(&chars, 0)?;
        let point: String = chars[..=end].iter().filter(|c| **c != ' ').collect();
        let written = point.split(',').count();
        let rest: String = chars[end + 1..].iter().collect();
        let member = rest.trim_start_matches(',').trim().strip_prefix(&point).and_then(|r| r.trim().strip_prefix('∈'));
        let set = member.map(|s| {
            let s = s.trim().trim_start_matches('∂').trim();
            s.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(s).trim()
        });
        let count = set.and_then(|s| {
            let body = if s.starts_with('⦃') { s } else { self.sides(&crate::views::unwritten(s))?.1.trim() };
            let inner: Vec<char> = body.strip_prefix('⦃')?.trim_start().chars().collect();
            let close = matching(&inner, 0)?;
            crate::views::split_args(&inner[1..close].iter().collect::<String>()).map(|v| v.len())
        });
        Some((format!("{point}{rest}"), count.unwrap_or(written)))
    }

    // ---- 数のベクトルの u∧v ----

    /// 数のベクトルどうしの `u∧v` を、外積 `(u)×(v)` に（平面なら符号つきの面積、空間なら 3 成分。無ければ None）
    fn vectors(&self, source: &str) -> Option<String> {
        if !source.contains('∧') {
            return None;
        }
        let t = Text::read(source)?;
        let n = t.toks.len();
        let k = (0..n).find(|k| t.toks[*k].tok == Tok::Sym('∧') && self.sides_of(&t, *k).is_some())?;
        let (a, b) = self.sides_of(&t, k)?;
        // 両側の文（位置は文字の単位）
        let (l, r) = (t.slice(a, k), t.slice(k + 1, b));
        let head: String = t.chars[..t.toks[a].pos].iter().collect();
        let tail: String = t.toks.get(b).map_or(String::new(), |x| t.chars[x.pos..].iter().collect());
        let once = format!("{head}(({l})×({r})){tail}");
        Some(self.vectors(&once).unwrap_or(once))
    }

    /// 字句 k の ∧ の両側（積のまとまり）が、同じ数の成分のベクトルなら、その端
    fn sides_of(&self, t: &Text, k: usize) -> Option<(usize, usize)> {
        let stop = |x: &Tok| matches!(x, Tok::Plus | Tok::Minus | Tok::Comma | Tok::Rel(_) | Tok::Semi) || matches!(x, Tok::Sym(c) if *c != '∧');
        let mut a = k;
        let mut depth = 0;
        while a > 0 {
            let x = &t.toks[a - 1].tok;
            depth -= step(x);
            if depth < 0 || depth == 0 && (stop(x) || *x == Tok::Sym('∧')) && step(x) == 0 {
                break;
            }
            a -= 1;
        }
        let mut b = k + 1;
        depth = 0;
        while b < t.toks.len() {
            let x = &t.toks[b].tok;
            depth += step(x);
            if depth < 0 || depth == 0 && (stop(x) || *x == Tok::Sym('∧')) && step(x) == 0 {
                break;
            }
            b += 1;
        }
        let (l, r) = (self.components(t, a, k, 0)?, self.components(t, k + 1, b, 0)?);
        (l == r && (2..=3).contains(&l)).then_some((a, b))
    }

    /// 積のまとまり（字句 a..b）がベクトル 1 つと数の積なら、成分の数
    fn components(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<usize> {
        let mut found = None;
        let mut k = a;
        while k < b {
            let mut end = k + 1;
            let one = match t.tok(k)? {
                Tok::LParen => {
                    end = t.close(k).filter(|j| *j < b)? + 1;
                    let commas = t.outside(k + 1, end - 1, |j| t.toks[j].tok == Tok::Comma);
                    if commas.is_empty() {
                        // (u+v): どの項も同じ数の成分
                        let cuts = t.outside(k + 1, end - 1, |j| matches!(t.toks[j].tok, Tok::Plus | Tok::Minus));
                        let mut from = k + 1;
                        let mut dims = Vec::new();
                        for c in cuts.into_iter().chain([end - 1]) {
                            if from < c {
                                dims.push(self.components(t, from, c, depth + 1));
                            }
                            from = c + 1;
                        }
                        let first = dims.first().copied().flatten();
                        if dims.iter().any(|d| *d != first) {
                            return None;
                        }
                        first
                    } else {
                        Some(commas.len() + 1)
                    }
                }
                Tok::Var(v) if t.tok(k + 1) != Some(&Tok::LParen) && t.tok(k + 1) != Some(&Tok::Sub) && !self.params.contains_key(v) => self.vector(v, depth),
                Tok::Func(_) | Tok::Op(_) | Tok::Var(_) if matches!(t.tok(k + 1), Some(Tok::LParen | Tok::Sub)) => {
                    end = t.close(k + 1).filter(|j| *j < b)? + 1;
                    None
                }
                Tok::Num(_) | Tok::Const(_) | Tok::Var(_) | Tok::Star | Tok::Slash => None,
                _ => return None,
            };
            if one.is_some() && found.is_some() {
                return None;
            }
            found = found.or(one);
            k = end;
        }
        found
    }

    /// 名前の行が決めたベクトルの成分の数（`u=(1,2)`・`w=2u`）
    fn vector(&self, name: &str, depth: usize) -> Option<usize> {
        let (args, right) = self.sides(name)?;
        if !args.is_empty() || depth >= DEEP {
            return None;
        }
        let t = Text::read(right)?;
        self.components(&t, 0, t.toks.len(), depth + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str, lines: &[&str]) -> Form {
        Book::new(lines.to_vec(), &Params::new()).read(text).unwrap()
    }

    #[test]
    fn differentials_are_ordered_with_signs() {
        assert_eq!(read("dx∧dy", &[]).terms, BTreeMap::from([(vec![0, 1], "1".to_string())]));
        assert_eq!(read("dy∧dx", &[]).terms, BTreeMap::from([(vec![0, 1], "-(1)".to_string())]));
        assert!(read("dx∧dx", &[]).terms.is_empty());
        assert_eq!(ordered(&[2], &[0, 1]), Some((vec![0, 1, 2], false)));
        assert_eq!(ordered(&[1], &[0, 2]), Some((vec![0, 1, 2], true)));
        assert_eq!(ordered(&[1], &[0, 1]), None);
    }

    #[test]
    fn a_form_needs_d_and_a_coordinate() {
        let params = Params::new();
        let book = Book::new(vec!["{omega}=x dy-y dx", "f(x,y)=x y", "a=3"], &params);
        for yes in ["x dy", "d {omega}", "2 {omega}", "d f", "d(x y)", "{omega}∧dx", "((x dy-y dx)/(x^(2)+y^(2)))", "sin x dx"] {
            assert!(book.is_form(yes), "{yes}");
        }
        for no in ["x y", "x>0∧y>0", "a", "f(x,y)", "sin x", "@diff(x) y", "p∧q", "x=1∧y=2"] {
            assert!(!book.is_form(no), "{no}");
        }
        let mut params = Params::new();
        params.insert("d".into(), num_complex::Complex64::new(2.0, 0.0));
        assert!(!Book::new(vec![], &params).is_form("d x"));
    }

    #[test]
    fn a_differential_equation_is_not_an_identity_row() {
        let params = Params::new();
        let book = Book::new(vec!["{omega}=x dy-y dx"], &params);
        assert!(book.equation("2 x y dx+x^(2) dy=0").is_none());
        assert!(book.equation("d(d {omega})=0").is_some());
        assert!(book.equation("dx∧dx=0").is_some());
        assert!(book.equation("d {omega}=2 dx∧dy").is_some());
        assert!(book.equation("x=0").is_none());
    }
}
