//! 微分形式の式を読む（文書 36 の RG2・文書 39 の WF0〜WF2）。字句の並びを、和 → ∧・⊗ → 積 の順に分けて、[`Form`] にする。
//!
//! 積の因子は、数の式・微分 `dx`・`d(…)`・形式の名前・括弧でくくった形式・演算（引き戻し $F^*$・挿入 $\iota_X$。[`super::operate`]）のどれか。
//! 演算は、右の積の終わり（次の ∧・+ の前）までに掛かる。因子のすぐ後ろの `_(p)` は点、`(v,w)`（どれもベクトル）は入れるベクトル。

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::algebra::{ordered, reserved, times, Coord, Form};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{tokenize, Rel, Tok, Token};

/// 式の一覧（形式の名前・関数の引数の文字を引く）
pub(crate) struct Book<'a> {
    pub(super) lines: Vec<&'a str>,
    pub(super) params: &'a Params,
    /// この行で座標になった、ふだんは座標でない文字（`da` のある行の a・引き戻す写像の引数）
    extra: RefCell<BTreeSet<String>>,
    /// 決めていない係数の関数と、その引数（[`super::unknown`]）
    pub(super) unknown: RefCell<BTreeMap<String, Vec<Coord>>>,
    /// 行に出る座標（標準の計量の次元を決める。[`super::metric`]）
    pub(super) world: RefCell<BTreeSet<Coord>>,
    /// 作った計量
    pub(super) metrics: RefCell<Vec<std::rc::Rc<super::metric::Metric>>>,
    /// 行の下に書く約束（計量・向き・符号）
    pub(super) said: RefCell<Vec<String>>,
    /// ベクトルを計算できなかった理由
    pub(super) fault: RefCell<Option<String>>,
    /// 整理する前の係数・計量が割っている式（整理で消えても、0 になる所では決まらない）
    pub(super) poles: RefCell<Vec<crate::exact::term::Term>>,
    /// 複素数と読んだ文字（[`super::complex`]）
    pub(super) plane: RefCell<super::complex::Plane>,
    /// 端の ∞ を、箱でなく球で切る（[`super::stokes`]）
    pub(super) round_cut: std::cell::Cell<bool>,
    /// 今たどっている名前（めぐり合う定義 A = A∪A で、右辺の名前の数だけ枝分かれし続けない）
    following: RefCell<BTreeSet<String>>,
}

/// 字句と、元の文（文字の並び）
pub(super) struct Text {
    pub chars: Vec<char>,
    pub toks: Vec<Token>,
}

impl Text {
    pub(super) fn read(s: &str) -> Option<Text> {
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
    pub(super) fn slice(&self, a: usize, b: usize) -> String {
        // 途中で切れた行では、始めの字句がもう無いこともある
        if a >= b || a >= self.toks.len() {
            return String::new();
        }
        let end = self.toks.get(b).map_or(self.chars.len(), |t| t.pos);
        self.chars[self.toks[a].pos..end].iter().collect::<String>().trim().to_string()
    }

    pub(super) fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    pub(super) fn var(&self, k: usize) -> Option<&str> {
        if let Some(Tok::Var(v)) = self.tok(k) { Some(v) } else { None }
    }

    /// 開き括弧の字句 k に合う閉じ括弧
    pub(super) fn close(&self, k: usize) -> Option<usize> {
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
    pub(super) fn outside(&self, a: usize, b: usize, at: impl Fn(usize) -> bool) -> Vec<usize> {
        self.outside_by(a, b, &at)
    }

    fn outside_by(&self, a: usize, b: usize, at: &dyn Fn(usize) -> bool) -> Vec<usize> {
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

    /// 字句 a..b を、括弧の外の字句 `by` で分けた範囲
    pub(super) fn split(&self, a: usize, b: usize, by: &Tok) -> Vec<(usize, usize)> {
        let mut from = a;
        let mut out = Vec::new();
        for cut in self.outside(a, b, |k| self.toks[k].tok == *by).into_iter().chain([b]) {
            out.push((from, cut));
            from = cut + 1;
        }
        out
    }

    /// 項の頭の符号と、項の間の + −（`^-1` のような、演算の直後の符号は項の間でない）
    pub(super) fn signs(&self, a: usize, b: usize) -> Vec<usize> {
        self.outside(a, b, |k| {
            matches!(self.toks[k].tok, Tok::Plus | Tok::Minus)
                && (k == a || !matches!(self.toks[k - 1].tok, Tok::Star | Tok::Slash | Tok::Caret | Tok::Sym(_) | Tok::Plus | Tok::Minus))
        })
    }

    /// 和の項: 頭が − か・項の範囲
    pub(super) fn terms(&self, a: usize, b: usize) -> Vec<(bool, usize, usize)> {
        let cuts = self.signs(a, b);
        let mut edges = cuts.clone();
        if edges.first() != Some(&a) {
            edges.insert(0, a);
        }
        let pick = |(i, &from): (usize, &usize)| {
            let signed = cuts.contains(&from);
            (signed && self.toks[from].tok == Tok::Minus, from + usize::from(signed), edges.get(i + 1).copied().unwrap_or(b))
        };
        edges.iter().enumerate().map(pick).collect()
    }
}

pub(super) fn step(t: &Tok) -> i32 {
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

pub(super) const DEEP: usize = 24;

impl<'a> Book<'a> {
    pub(crate) fn new(lines: Vec<&'a str>, params: &'a Params) -> Book<'a> {
        Book {
            lines,
            params,
            extra: RefCell::default(),
            unknown: RefCell::default(),
            world: RefCell::default(),
            metrics: RefCell::default(),
            said: RefCell::default(),
            fault: RefCell::default(),
            poles: RefCell::default(),
            plane: RefCell::default(),
            round_cut: Default::default(),
            following: Default::default(),
        }
    }

    /// 座標か。x, y, z, … は、名前の行があっても座標（呼ぶ側が名前の行を先に見る）。番号つき・q・p は、名前もスライダーも無いときだけ
    pub(crate) fn coord(&self, name: &str) -> Option<Coord> {
        if reserved(name) {
            return Some(Coord::named(name));
        }
        if self.extra.borrow().contains(name) {
            return Some(Coord::named(name));
        }
        Coord::standard(name).filter(|_| !self.params.contains_key(name) && self.sides(name).is_none())
    }

    /// 写像の引数などを、この行の座標にする
    pub(super) fn declare(&self, name: &str) {
        if !reserved(name) {
            self.extra.borrow_mut().insert(name.to_string());
        }
    }

    /// `d a` と書いてある、決めていない 1 文字は、その行の座標（ほかに `dx` か ∧ があるときだけ。`b d c` のような積は積のまま）
    pub(super) fn scan(&self, t: &Text) {
        let n = t.toks.len();
        let after_d = |k: usize| t.var(k) == Some("d") && t.var(k + 1).is_some();
        let sure = t.toks.iter().any(|t| matches!(t.tok, Tok::Sym('∧' | '⊗'))) || (0..n).any(|k| after_d(k) && t.var(k + 1).is_some_and(|v| Coord::standard(v).is_some()));
        if !sure || !self.free() {
            return;
        }
        for v in (0..n).filter(|k| after_d(*k)).filter_map(|k| t.var(k + 1)) {
            let letter = v.trim_end_matches(|c: char| c.is_ascii_digit());
            // ギリシャ文字は、測度 dμ・dν や形式の名前のことが多いので、座標にしない（θ・φ だけは、いつも座標）
            let small = letter.chars().count() == 1 && letter.chars().all(|c| c.is_ascii_lowercase());
            // df = f'(x)dx の f は、座標でなく関数
            let function = self.is_unknown(v) || (0..n).any(|k| t.var(k) == Some(v) && (t.tok(k + 1) == Some(&Tok::Prime) || matches!(v, "f" | "g" | "h") && t.tok(k + 1) == Some(&Tok::LParen)));
            if small && !function && !matches!(v, "d" | "e" | "i") && Coord::standard(v).is_none() && !self.params.contains_key(v) && self.sides(v).is_none() {
                self.declare(v);
            }
        }
    }

    /// `d` が微分の印か（同じ名前のスライダー・定義があれば、積の文字）
    pub(super) fn free(&self) -> bool {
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
    pub(super) fn named(&self, name: &str, depth: usize) -> Option<&'a str> {
        let (args, right) = self.sides(name).filter(|(a, _)| a.is_empty())?;
        if !args.is_empty() || depth >= DEEP || self.params.contains_key(name) || !self.following.borrow_mut().insert(name.to_string()) {
            return None;
        }
        let formal = self.formal(right, depth + 1);
        self.following.borrow_mut().remove(name);
        formal.then_some(right)
    }

    /// 早く帰るための目安: d の字も、形式を決めていそうな行も無ければ、形式の行でない
    pub(super) fn worth(&self, text: &str) -> bool {
        text.contains(['d', '∂']) || super::operate::hinted(text) || self.lines.iter().any(|l| l.contains('d') && l.contains('='))
    }

    /// 式の文が、次数 1 以上の微分形式か
    pub(crate) fn is_form(&self, text: &str) -> bool {
        self.formal(text, 0)
    }

    /// 数（とスライダー）のほかの文字があるか。無ければ d(12)・d(n) は約数の個数（文書 36 の RG3）で、外微分でない
    /// ほかの行か同じ行に dx などがある一覧では、外微分（定数の微分は 0）
    fn varies(&self, text: &str) -> bool {
        Text::read(text).is_none_or(|t| (0..t.toks.len()).any(|k| t.var(k).is_some_and(|v| v != "d" && !self.params.contains_key(v)))) || self.lines.iter().any(|l| moves_in(l))
    }

    fn formal(&self, text: &str, depth: usize) -> bool {
        if !self.worth(text) {
            return false;
        }
        let open = self.opened(text);
        // ∂・∂̄ のある複素の形式で、開けない理由のある行は、その理由を言う（読むときに出す）
        if open.is_none() && text.contains('∂') && self.trouble().is_err() {
            return true;
        }
        let Some(t) = Text::read(open.as_deref().unwrap_or(text)) else { return false };
        self.scan(&t);
        self.formal_in(&t, 0, t.toks.len(), depth)
    }

    pub(super) fn formal_in(&self, t: &Text, a: usize, b: usize, depth: usize) -> bool {
        // 座標・組・行列・命令の入った文は、形式の式でない。ただし、形式に入れるベクトルの中の括弧・コンマは見ない
        let mut found = false;
        let mut k = a;
        while k < b {
            if let Some(end) = self.applies(t, k, b, depth) {
                // 決めていない演算だけの式 ⋆d⋆X^♭((1,0)) は無いので、値は数
                k = end;
                continue;
            }
            // 演算の頭（𝓛_X・⋆・δ）と、X^♭・⟨α,β⟩・vol
            if let Some((next, sure)) = self.head(t, k, b, depth) {
                found = found || sure;
                k = next;
                continue;
            }
            // ♯ の付いた式は、ベクトル
            if t.tok(k) == Some(&Tok::Sym('♯')) {
                return false;
            }
            // 点を入れた形式 ω_(p) の点の組
            if t.tok(k) == Some(&Tok::Sub) && t.tok(k + 1) == Some(&Tok::LParen) && found {
                let Some(end) = t.close(k + 1) else { return false };
                k = end + 1;
                continue;
            }
            match &t.toks[k].tok {
                Tok::Op(o) if o == "diff" => {
                    // @diff(x) の括弧の中は、変数の名前
                    k = t.close(k + 1).map_or(b, |e| e + 1);
                    continue;
                }
                // 発散・ラプラシアンの値は数なので、係数に書ける（(div X) dx∧dy∧dz）
                Tok::Op(o) if matches!(o.as_str(), "div" | "lap") && self.operand(t, k + 1, b).is_some() => {
                    k = self.operand(t, k + 1, b).unwrap_or(b);
                    continue;
                }
                Tok::Rel(_) | Tok::Op(_) | Tok::Comma | Tok::LMat | Tok::Str(_) => {
                    if !self.inside_call(t, a, k) {
                        return false;
                    }
                }
                _ => {}
            }
            found = found || self.differential(t, k, b, depth).is_some() || t.var(k).is_some_and(|v| !opens(t, k + 1, b) && self.named(v, depth).is_some());
            k += 1;
        }
        found
    }

    /// 字句 k のコンマが、決めた関数の呼び出し `K(x,y)`・決めていない関数 `P(x,y)` の引数を分けるコンマか
    fn inside_call(&self, t: &Text, a: usize, k: usize) -> bool {
        if t.toks[k].tok != Tok::Comma {
            return false;
        }
        let mut depth = 0;
        for j in (a..k).rev() {
            depth += step(&t.toks[j].tok);
            if depth == 1 {
                let Some(end) = t.close(j) else { return false };
                let letters = || t.split(j + 1, end, &Tok::Comma).into_iter().all(|(p, q)| q == p + 1 && t.var(p).is_some_and(|v| self.coord(v).is_some()));
                return j > a && t.toks[j].tok == Tok::LParen && t.var(j - 1).is_some_and(|v| if let Some(s) = self.sides(v) { !s.0.is_empty() } else { v != "d" && self.coord(v).is_none() && !self.params.contains_key(v) && letters() });
            }
        }
        false
    }

    /// 字句 k から始まる形式のまとまり（演算つきの名前・`dω`・`(…)`）の終わり
    pub(super) fn primary(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<usize> {
        if k >= b {
            return None;
        }
        if let Some(next) = self.operator_end(t, k, b) {
            // 0 次の相手 𝓛_X f・⋆1 は、名前・括弧 1 つまで
            return self.primary(t, next, b, depth).or_else(|| self.operand(t, next, b).filter(|_| self.head(t, k, b, depth).is_some_and(|h| h.1)));
        }
        if let Some(end) = self.differential(t, k, b, depth) {
            return Some(end);
        }
        if let Some(end) = self.unit(t, k, b, depth) {
            return Some(end);
        }
        if t.toks[k].tok == Tok::LParen {
            let end = t.close(k).filter(|j| *j < b)?;
            return self.formal_in(t, k + 1, end, depth).then_some(end + 1);
        }
        t.var(k).filter(|v| self.named(v, depth).is_some()).map(|_| k + 1)
    }

    /// 字句 k から、ベクトルを入れた形式 `ω_(p)(v,w)` が始まるなら、その終わり
    pub(super) fn applies(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<usize> {
        // 早い帰り道: すぐ後ろに括弧の続くまとまりが無ければ、当たらない
        if !(k + 1..b).any(|j| matches!(t.toks[j].tok, Tok::LParen | Tok::LMat)) || k > 0 && self.calls(t, k - 1) && t.toks[k].tok == Tok::LParen {
            return None;
        }
        if t.toks[k].tok == Tok::LParen && !t.close(k).is_some_and(|e| matches!(t.tok(e + 1), Some(Tok::LParen | Tok::LMat | Tok::Sub | Tok::Caret))) {
            return None;
        }
        let end = self.primary(t, k, b, depth)?;
        self.application(t, end, b).filter(|a| a.vectors.is_some()).map(|a| a.end)
    }

    /// 字句 k の後ろの括弧が、引数・指数の括弧か
    pub(super) fn calls(&self, t: &Text, k: usize) -> bool {
        matches!(t.toks[k].tok, Tok::Func(_) | Tok::Recip(..) | Tok::Op(_) | Tok::Caret | Tok::Sub) || t.var(k).is_some_and(|v| self.sides(v).is_some_and(|s| !s.0.is_empty()))
    }

    /// 字句 k が微分の `d` で、後ろが座標・形式の名前・関数・括弧なら、その中身の終わり
    pub(super) fn differential(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<usize> {
        // ∂・∂̄（[`super::complex`]）は、d と同じ所に書く
        let operator = |v: Option<&str>| matches!(v, Some(super::complex::HOLO | super::complex::ANTI));
        if t.var(k) != Some("d") && !operator(t.var(k)) || k + 1 >= b || !self.free() {
            return None;
        }
        // d F^*ω・d ι_Xω
        if self.operator_end(t, k + 1, b).is_some() {
            return self.primary(t, k + 1, b, depth);
        }
        // d X^♭・d⟨α,β⟩
        if let Some(end) = self.unit(t, k + 1, b, depth) {
            return Some(end);
        }
        if matches!(t.tok(k + 1), Some(Tok::LParen)) {
            let end = t.close(k + 1).filter(|j| *j < b)?;
            // d(p,q) は 2 つの点の距離など
            if end == k + 2 || !t.outside(k + 2, end, |j| t.toks[j].tok == Tok::Comma).is_empty() {
                return None;
            }
            let vars: Vec<&str> = (k + 2..end).filter_map(|j| t.var(j)).collect();
            let known = |v: &str| operator(Some(v)) || matches!(v, "d" | "∗" | "cal_L" | "delta" | "vol") || v.starts_with("iota") || v.starts_with("i_") || self.coord(v).is_some() || self.params.contains_key(v) || self.sides(v).is_some();
            let moves = vars.iter().any(|v| !self.params.contains_key(*v) && self.coord(v).is_some() || self.sides(v).is_some());
            // 中身は、座標か決めた関数・形式の式か、数だけの式。座標と並ぶ、決めていない 1 文字は定数 d(ax)。
            // 分割の幅 d(Δ) のような、決めていない名前だけなら形式でない
            let letter = |v: &str| moves && v.chars().count() == 1 && v.is_ascii();
            return (vars.iter().all(|v| known(v) || letter(v)) && (moves || vars.iter().all(|v| self.params.contains_key(*v)))).then_some(end + 1);
        }
        let v = t.var(k + 1)?;
        // d d ω
        if v == "d" || operator(Some(v)) {
            return self.differential(t, k + 1, b, depth);
        }
        let defined = self.sides(v);
        let unknown = defined.is_none() && self.is_unknown(v);
        if k + 2 < b && t.tok(k + 2) == Some(&Tok::LParen) && (unknown || defined.as_ref().is_some_and(|(a, _)| !a.is_empty())) {
            let end = t.close(k + 2).filter(|j| *j < b)?;
            // 決めた関数の微分にベクトルを入れた df(v) は、f の呼び出し f(x,y) でない
            let vectors = self.application(t, k + 2, b).is_some_and(|a| a.vectors.is_some());
            return Some(if vectors { k + 2 } else { end + 1 });
        }
        (defined.is_some() || unknown || self.coord(v).is_some() && !self.params.contains_key(v)).then_some(k + 2)
    }

    /// 式の文を微分形式に。0 次（関数・数）でもよい
    pub(crate) fn read(&self, text: &str) -> Result<Form, String> {
        let open = self.opened(text);
        self.trouble()?;
        let text = open.as_deref().unwrap_or(text);
        self.gather(text);
        self.survey(text);
        self.read_at(text, 0)
    }

    pub(super) fn read_at(&self, text: &str, depth: usize) -> Result<Form, String> {
        if depth >= DEEP {
            return Err("微分形式の定義が、自分自身を使っています".into());
        }
        let open = self.opened(text);
        let text = open.as_deref().unwrap_or(text);
        let text = self.indexed(text)?.unwrap_or_else(|| text.to_string());
        let t = Text::read(&text).ok_or("微分形式の式を読めません")?;
        self.scan(&t);
        // 計量の行 dx²+dy²
        if let Some(q) = self.quadratic(&t, false) {
            return q;
        }
        self.sum(&t, 0, t.toks.len(), depth)
    }

    pub(super) fn sum(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        if a >= b {
            return Err("微分形式の式が途中です".into());
        }
        let mut out: Option<Form> = None;
        for (minus, from, to) in t.terms(a, b) {
            let f = self.wedges(t, from, to, depth)?;
            let f = if minus { f.scaled("-1") } else { f };
            out = Some(match out {
                None => f,
                Some(o) => o.plus(f)?,
            });
        }
        out.ok_or_else(|| "微分形式の式が途中です".into())
    }

    /// ∧ と ⊗（同じ強さで、左から）
    fn wedges(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        let mut out: Option<Form> = None;
        let mut from = a;
        let mut tensor = false;
        for to in t.outside(a, b, |k| matches!(t.toks[k].tok, Tok::Sym('∧' | '⊗'))).into_iter().chain([b]) {
            // ∧ の直後の − は、その因子の符号
            let minus = t.tok(from) == Some(&Tok::Minus) && from < to;
            let f = self.product(t, from + usize::from(minus), to, depth)?;
            let f = if minus { f.scaled("-1") } else { f };
            out = Some(match out {
                None => f,
                Some(o) if tensor => o.tensored(&f)?,
                Some(o) => o.wedge(&f)?,
            });
            tensor = t.tok(to) == Some(&Tok::Sym('⊗'));
            from = to + 1;
        }
        out.ok_or_else(|| "微分形式の式が途中です".into())
    }

    pub(super) fn product(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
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
            // 相手の決まらない星を、掛け算の係数と読まない
            if p < q && from == a && matches!(t.toks[p].tok, Tok::Star | Tok::Ast | Tok::Sym('⋆')) {
                return Err("星 ⋆ の右に、微分形式を書いてください".into());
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
                    return Err("微分形式では割れません。1 次元の dx の逆にあたるのは、対になるベクトル ∂/∂x です（(dx)^{-1} と書けます）".into());
                }
                let s = self.coefficient(t, p, q);
                factors.push(Factor::Scalar(if divide { format!("1/({s})") } else { s }));
            }
            Ok(())
        };
        while k < b {
            // ベクトルを入れた値 ω_(p)(v,w)
            if let Some(end) = self.applies(t, k, b, depth) {
                flush(from, k, &mut factors)?;
                factors.push(Factor::Scalar(self.evaluation(t, k, b, depth)?));
                (from, k) = (end, end);
                continue;
            }
            // X^♭・⟨α,β⟩・vol
            if let Some(end) = self.unit(t, k, b, depth) {
                flush(from, k, &mut factors)?;
                let (f, end) = self.pointed(t, end, b, self.unit_form(t, k, end, depth)?)?;
                factors.push(Factor::Form(f));
                (from, k) = (end, end);
                continue;
            }
            // ∇²f・∇·X・f∘F
            if let Some((end, text)) = self.scalar_unit(t, k, b)? {
                flush(from, k, &mut factors)?;
                factors.push(Factor::Scalar(text));
                (from, k) = (end, end);
                continue;
            }
            // 演算 F^*・ι_X は、右の積の終わりまで
            if self.operator_end(t, k, b).is_some() {
                flush(from, k, &mut factors)?;
                factors.push(Factor::Form(self.operate(t, k, b, depth)?));
                from = b;
                break;
            }
            if let Some(end) = self.differential(t, k, b, depth) {
                flush(from, k, &mut factors)?;
                let (f, end) = self.pointed(t, end, b, match t.var(k) {
                    Some(v @ (super::complex::HOLO | super::complex::ANTI)) => self.dolbeault(&self.sum(t, k + 1, end, depth)?, v == super::complex::ANTI)?,
                    _ => self.exterior(t, k + 1, end, depth)?,
                })?;
                factors.push(Factor::Form(f));
                (from, k) = (end, end);
                continue;
            }
            // 形式の共役・実部・虚部
            if let Tok::Func(what @ (Func::Conj | Func::Re | Func::Im)) = t.toks[k].tok {
                if let Some(end) = t.close(k + 1).filter(|j| *j < b && self.formal_in(t, k + 2, *j, depth)) {
                    flush(from, k, &mut factors)?;
                    factors.push(Factor::Form(self.part_of(&self.sum(t, k + 2, end, depth)?, what)));
                    (from, k) = (end + 1, end + 1);
                    continue;
                }
            }
            if t.toks[k].tok == Tok::LParen {
                let end = t.close(k).filter(|j| *j < b).ok_or("括弧が閉じていません")?;
                // 0 次の式でも、演算 G^*h のある括弧は形式の式として読む
                let worked = ((k + 1..end).any(|j| self.operator_end(t, j, end).is_some() || self.acting(t, j, end).is_some()) || self.curved_laplacian(t, k + 1, end)) && (k == a || !self.calls(t, k - 1));
                if !worked && !self.formal_in(t, k + 1, end, depth) {
                    k = end + 1;
                    continue;
                }
                if k > a && self.calls(t, k - 1) {
                    return Err("関数の引数・指数に、微分形式は書けません".into());
                }
                flush(from, k, &mut factors)?;
                let (f, end) = self.pointed(t, end + 1, b, self.sum(t, k + 1, end, depth)?)?;
                let (f, end) = self.powered(t, end, b, f)?;
                // 括弧で並べた (dx)(dy) は、対称な積
                if let Some(Factor::Form(o)) = factors.last().filter(|_| f.degree == 1 && !f.tensor && t.tok(k - usize::from(k > 0)) == Some(&Tok::RParen)) {
                    if o.degree == 1 && !o.tensor {
                        let both = o.tensored(&f)?.plus(f.tensored(o)?)?.scaled("1/2");
                        self.say("括弧で並べた 1 次形式の積は、対称な積 (dx)(dy) = ½(dx⊗dy + dy⊗dx) と読みました（向きの付いた積は ∧）".into());
                        factors.pop();
                        factors.push(Factor::Form(both));
                        (from, k) = (end, end);
                        continue;
                    }
                }
                factors.push(Factor::Form(f));
                (from, k) = (end, end);
                continue;
            }
            if let Some(right) = t.var(k).filter(|_| !opens(t, k + 1, b)).and_then(|v| self.named(v, depth)) {
                flush(from, k, &mut factors)?;
                let (f, end) = self.pointed(t, k + 1, b, self.read_at(right, depth + 1)?)?;
                let (f, end) = self.powered(t, end, b, f)?;
                factors.push(Factor::Form(f));
                (from, k) = (end, end);
                continue;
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
                        Some(o) if o.degree == 0 => f.scaled_by_scalar(&o),
                        Some(o) if f.degree == 0 => o.scaled_by_scalar(&f),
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

    /// 括弧の後ろの累乗 $(dx)^3=dx\otimes dx\otimes dx$・$\omega^2=\omega\wedge\omega$（2 次以上の形式）
    fn powered(&self, t: &Text, at: usize, b: usize, f: Form) -> Result<(Form, usize), String> {
        if at >= b || t.toks[at].tok != Tok::Caret || f.degree == 0 {
            return Ok((f, at));
        }
        let end = t.close(at + 1).filter(|e| *e < b).ok_or("微分形式の累乗は (dx)^2 のように書いてください")?;
        let n: usize = t.slice(at + 2, end).trim().parse().ok().filter(|n| (1..=6).contains(n)).ok_or("微分形式の累乗の指数は、1 から 6 までの整数です")?;
        let mut out = f.clone();
        for _ in 1..n {
            out = if f.degree == 1 || f.tensor { out.tensored(&f)? } else { out.wedge(&f)? };
        }
        if n > 1 && f.degree > 1 && !f.tensor {
            self.say("2 次以上の微分形式の累乗は、∧ の積 ω² = ω∧ω と読みました".into());
        }
        Ok((out, end + 1))
    }

    /// 係数の字句 a..b に、まだ無い形式の演算・決まっていない文字があれば断る（読み飛ばすと、値や真偽が変わる）
    fn known(&self, t: &Text, a: usize, b: usize) -> Result<(), String> {
        for k in a..b {
            match t.toks[k].tok {
                Tok::Sym('⋆') => return Err("⋆ の両側に微分形式があります。積は ∧、星は ⋆α のように書いてください".into()),
                Tok::Sym('⌟') => return Err("X⌟α の X が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください）".into()),
                Tok::Sym('♭') => return Err("X^♭ の X が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください）".into()),
                Tok::Sym('♯') => return Err(self.fault().unwrap_or_else(|| "α^♯ はベクトル場です。微分形式とは、足したり ∧ を取ったりできません".into())),
                _ => {}
            }
            let Some(v) = t.var(k) else { continue };
            let undefined = !self.params.contains_key(v) && self.sides(v).is_none();
            if v == "∗" {
                let map = (k >= 3).then(|| t.slice(k - 3, k - 2)).unwrap_or_default();
                return Err(format!("引き戻し {map}^* の {map} が写像として決まっていません（F(t) = (t, t^3) のような行を足してください）"));
            }
            if v == "cal_L" && undefined {
                return Err(match self.lie_head(t, k) {
                    Some(_) => "𝓛_X の右に、微分形式か関数を書いてください（ベクトル場 𝓛_X Y は、ベクトルの式です）".into(),
                    None => "リー微分 𝓛_X の X が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください）".into(),
                });
            }
            if v.strip_prefix("i_").is_some_and(|x| x.starts_with(|c: char| c.is_ascii_uppercase())) && undefined {
                return Err(format!("{} の {} が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください）", crate::expand::screen_name(v), &v[2..]));
            }
            if v.starts_with("iota") && undefined {
                return Err("挿入 ι_X の X が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください）".into());
            }
            // 右辺に ∧ があるのに形式と読めない名前を、数の関数と読まない（外微分が 0 になる）
            if self.sides(v).is_some_and(|(args, right)| args.is_empty() && right.contains('∧') && right.contains('d')) && !self.is_form(v) {
                return Err(format!("{v} を、微分形式として読めません（{v} = … の行を確かめてください）"));
            }
            if !undefined && !self.params.contains_key(v) && self.circular(v) {
                let shown = crate::expand::screen_name(v);
                return Err(format!("{shown} の定義が {shown} 自身を使っています"));
            }
            if v == "delta" && undefined {
                return Err("余微分 δ の右に、微分形式を書いてください".into());
            }
        }
        Ok(())
    }

    /// 係数の文。引数を書かない関数の名前 `f` は、定義の文字の `f(x,y)` に
    pub(super) fn coefficient(&self, t: &Text, a: usize, b: usize) -> String {
        self.coefficient_at(t, a, b, 0)
    }

    fn coefficient_at(&self, t: &Text, a: usize, b: usize, depth: usize) -> String {
        let mut out = String::new();
        for k in a..b {
            // 引数を書かない関数でできた名前 g=u+v は、右辺を u(x,y)+v(x,y) に開く（u, v は座標の文字でもあるので、そのままでは座標と混ざる）
            if let Some(r) = t.var(k).filter(|v| !self.params.contains_key(*v) && !self.circular(v)).and_then(|v| self.sides(v)).filter(|s| s.0.is_empty()).and_then(|s| Text::read(s.1)).filter(|r| depth < DEEP && self.leans(r, &mut BTreeSet::new())) {
                glue(&mut out, &format!("({})", self.coefficient_at(&r, 0, r.toks.len(), depth + 1)));
                continue;
            }
            glue(&mut out, &t.slice(k, k + 1));
            if let Some((args, _)) = t.var(k).filter(|_| k + 1 >= b || !matches!(t.tok(k + 1), Some(Tok::LParen | Tok::Prime))).and_then(|v| self.sides(v)).filter(|s| !s.0.is_empty()) {
                out.push_str(&format!("({}) ", args.join(",")));
            }
        }
        out.trim().to_string()
    }

    /// 名前の右辺をたどると、自分に戻るか（g=g+u）
    pub(super) fn circular(&self, name: &str) -> bool {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut todo = vec![name.to_string()];
        while let Some(v) = todo.pop() {
            let Some(r) = self.sides(&v).and_then(|(_, right)| Text::read(right)) else { continue };
            for w in (0..r.toks.len()).filter_map(|k| r.var(k)) {
                if w == name {
                    return true;
                }
                if seen.insert(w.to_string()) {
                    todo.push(w.to_string());
                }
            }
        }
        false
    }

    /// 右辺に、引数を書かない関数の名前があるか（名前の行の中も）
    fn leans(&self, r: &Text, seen: &mut BTreeSet<String>) -> bool {
        (0..r.toks.len()).any(|k| {
            let Some((v, (args, right))) = r.var(k).filter(|v| !self.params.contains_key(*v)).and_then(|v| Some((v, self.sides(v)?))) else { return false };
            if !args.is_empty() {
                return !matches!(r.tok(k + 1), Some(Tok::LParen | Tok::Prime));
            }
            seen.insert(v.to_string()) && Text::read(right).is_some_and(|n| self.leans(&n, seen))
        })
    }

    /// `d` の後ろの中身（字句 a..b）の外微分
    pub(super) fn exterior(&self, t: &Text, a: usize, b: usize, depth: usize) -> Result<Form, String> {
        if let Some(k) = t.var(a).filter(|_| b == a + 1).filter(|v| self.sides(v).is_none()).and_then(|v| self.coord(v)) {
            return Ok(Form::single(k));
        }
        self.derivative(&self.sum(t, a, b, depth)?)
    }

    /// 外微分 $d(f\,dx_I)=\sum_k\frac{\partial f}{\partial x_k}dx_k\wedge dx_I$
    pub(crate) fn derivative(&self, f: &Form) -> Result<Form, String> {
        if f.tensor {
            return Err("⊗ でできた式の外微分はありません（d は、∧ で書いた微分形式に使ってください）".into());
        }
        let mut out = Form { degree: f.degree + 1, mixed: f.mixed, ..Default::default() };
        for (key, c) in &f.terms {
            // 決めていない関数 P(x,y) の入った係数は、記号のまま
            if let Some(slopes) = self.complex_slopes(c)?.map_or_else(|| self.jet_slopes(c), |s| Ok(Some(s)))? {
                for (k, s) in slopes {
                    if let Some((all, odd)) = ordered(std::slice::from_ref(&k), key) {
                        out.put(all, if odd { format!("-({s})") } else { s });
                    }
                }
                continue;
            }
            for k in self.letters(c, 0) {
                if let Some((all, odd)) = ordered(std::slice::from_ref(&k), key) {
                    out.put(all, format!("{}@diff({}) ({c})", if odd { "-" } else { "" }, k.written()));
                }
            }
        }
        Ok(out)
    }

    /// 係数の文に出る座標（名前の値の右辺の中も）
    pub(crate) fn letters(&self, c: &str, depth: usize) -> BTreeSet<Coord> {
        let Some(t) = Text::read(c) else { return BTreeSet::new() };
        let mut out = BTreeSet::new();
        for k in 0..t.toks.len() {
            let Some(v) = t.var(k) else { continue };
            match self.sides(v) {
                Some((args, right)) if args.is_empty() && depth < DEEP => {
                    // θ=g^{-1}dg, g=θ… のようにめぐり合う行は、1 度たどれば同じ文字しか出ない
                    if self.following.borrow_mut().insert(v.to_string()) {
                        out.extend(self.letters(right, depth + 1));
                        self.following.borrow_mut().remove(v);
                    }
                }
                // 引数を書かない関数の名前（f=u+v の u）は、その引数の座標で動く
                Some((args, _)) if t.tok(k + 1) != Some(&Tok::LParen) => out.extend(args.iter().filter_map(|a| self.coord(&crate::views::unwritten(a)))),
                Some(_) => {}
                None if self.params.contains_key(v) => {}
                None => out.extend(self.coord(v)),
            }
        }
        out
    }

    /// 面積・体積の要素 `d A`・`d V`（A・V を決めていないとき）
    fn element(&self, side: &str) -> bool {
        let text: String = side.chars().filter(|c| !c.is_whitespace()).collect();
        matches!(text.as_str(), "dA" | "dV") && self.free() && self.sides(&text[1..]).is_none() && !self.params.contains_key(&text[1..])
    }

    /// ベクトルを入れた形式 $\omega(v)$ があるか
    fn fed(&self, text: &str) -> bool {
        text.contains('(') && Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| self.applies(&t, k, t.toks.len(), 0).is_some()))
    }

    /// $\omega(v)=-y$ のような、ベクトルを入れた値の等式の行か（$z=\omega(v)$ の図と、$g(x,y)=\omega(v)$ の定義は除く）
    pub(super) fn valued_row(&self, source: &str) -> bool {
        source.split_once('=').is_some_and(|(l, _)| !plotted(l)) && !source.contains('@') && self.worth(source) && self.fed(source) && self.equation(source).is_some()
    }

    /// 等式の行の両側（右が 0 でもよい）。どちらも微分形式でなければ None。`dx+dy=0` のように、名前も d(…) も ∧ も無い 1 次の式だけの等式は、
    /// 微分方程式の書き方なので受けない
    pub(crate) fn equation(&self, text: &str) -> Option<(String, String)> {
        let laplace = text.contains("@lap");
        if !text.contains('=') || !self.worth(text) && !laplace {
            return None;
        }
        // 名前を決めている行 ω = z̄ dz そのものは、z を開く前の右辺で見分ける
        let named = |l: &str, r: &str| {
            let name = crate::views::unwritten(l);
            // {i_X} {alpha} のような 2 つの名前の並びは、名前 1 つでない
            !name.contains(['{', '}', ' ']) && self.sides(&name).is_some_and(|(a, right)| a.is_empty() && right == r.trim())
        };
        if text.split_once('=').is_some_and(|(l, r)| named(l, r)) {
            return None;
        }
        let open = self.opened(text);
        let text = open.as_deref().unwrap_or(text);
        let t = Text::read(text)?;
        self.gather(text);
        self.scan(&t);
        self.survey(text);
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        let [k] = cuts[..] else { return None };
        if t.toks[k].tok != Tok::Rel(Rel::Eq) || k == 0 || k + 1 == n {
            return None;
        }
        let (l, r) = (t.slice(0, k), t.slice(k + 1, n));
        let zero = |s: &str| s.trim() == "0";
        if laplace && self.polar_laplacian(&t) && self.scalar(&l) && self.scalar(&r) {
            return Some((l, r));
        }
        // (dx)^2 = 0・(dx)^2 = 1 の (dx)^2 は、dx⊗dx
        let squared = |s: &str| s.contains('^') && Text::read(s).and_then(|t| self.quadratic(&t, false)).is_some_and(|f| f.is_ok());
        let flat = |s: &str| Text::read(s).is_some_and(|t| t.toks.iter().all(|t| matches!(t.tok, Tok::Num(_) | Tok::Minus | Tok::Eof)));
        if flat(&r) && squared(&l) || flat(&l) && squared(&r) {
            return Some((l, r));
        }
        let (a, b) = (self.is_form(&l), self.is_form(&r));
        let constant = |s: &str| Text::read(s).is_some_and(|t| t.var(0) == Some("d") && (1..t.toks.len()).all(|k| t.var(k).is_none()));
        // dx = 1・dx⊗dx = 1 は、次数の違う等式。ω(v) = −y は、ベクトルを入れた値の等式
        if !text.contains('@') && !text.contains("{form}") {
            if a && flat(&r) && !zero(&r) && !constant(&l) || b && flat(&l) && !zero(&l) && !constant(&r) || !plotted(&l) && (self.fed(&l) || self.fed(&r)) && self.scalar(&l) && self.scalar(&r) {
                return Some((l, r));
            }
        }
        // dx のある一覧の d(1)=1 は、数との等式でも、外微分どうしの比べ方で（文字のある d(ax)=1 は、今までの読み）
        let number = |s: &str| Text::read(s).is_some_and(|t| t.toks.iter().all(|t| matches!(t.tok, Tok::Num(_) | Tok::Minus | Tok::Eof)));
        if self.free() && (a && constant(&l) && number(&r) || b && constant(&r) && number(&l)) && self.lines.iter().any(|x| moves_in(x)) {
            return Some((l, r));
        }
        if a && self.element(&r) || b && self.element(&l) {
            return Some((l, r));
        }
        // 片側が 0 次だけの式の等式 (1+dx)∧(1−dx) = 1: もう片方に ∧ があり、決めていない文字の無いとき
        let wedge = |s: &str| s.contains('∧');
        let plain_side = |s: &str| self.scalar(s) && Text::read(s).is_some_and(|t| (0..t.toks.len()).all(|j| t.var(j).is_none_or(|v| self.params.contains_key(v) || self.coord(v).is_some() || self.sides(v).is_some())));
        if a && !b && !zero(&r) && wedge(&l) && plain_side(&r) || b && !a && !zero(&l) && !(k == 1 && t.var(0).is_some()) && wedge(&r) && plain_side(&l) {
            return Some((l, r));
        }
        // 0 次の答えになる演算 𝓛_X f・⋆d⋆X^♭・⟨α,β⟩ のある等式: もう片方は、ふつうの式でよい
        let usual = a && b || zero(&l) || zero(&r);
        // 形式の積分 ∫_D da∧⋆β = −16/45・∫_0^{2π}G^*α = 2π は、数の等式
        if !usual && !text.contains("{form}") && !text.contains("{auto}") && !(k == 1 && self.own(&t, k)) && (self.worked(&l) || self.worked(&r)) && super::metric::interval(text).is_none() && (a || self.scalar(&l)) && (b || self.scalar(&r)) {
            return Some((l, r));
        }
        if !(a || zero(&l)) || !(b || zero(&r)) || !(a || b) {
            return None;
        }
        // その名前を決めている行そのものは、定義
        if t.var(0).filter(|_| k == 1).and_then(|v| self.sides(v)).is_some_and(|(a, right)| a.is_empty() && right == r) {
            return None;
        }
        // 名前 1 つだけの左辺は、その名前の定義の行（ほかの行が決めていれば、等しいかの主張）
        let plain = open.is_none() && !self.worked(text) && (0..n).all(|j| match t.tok(j) {
            Some(Tok::Sym('∧' | '⊗')) => false,
            // (dx)^3 = 0
            Some(Tok::Caret) => j == 0 || t.tok(j - 1) != Some(&Tok::RParen),
            Some(Tok::Var(v)) => !(v == "d" && (t.tok(j + 1) == Some(&Tok::LParen) || t.var(j + 1).is_some_and(|w| self.coord(w).is_none() || self.sides(w).is_some()))) && v != "∗" && self.named(v, 0).is_none(),
            _ => true,
        });
        // 1+dx=0 のように微分の無い項が混じれば、微分方程式でなく次数の混じった形式
        let side = if zero(&l) { (k + 1, n) } else { (0, k) };
        let bare = plain && t.terms(side.0, side.1).iter().all(|(_, a, b)| self.formal_in(&t, *a, *b, 0));
        (!bare || !(zero(&l) || zero(&r))).then_some((l, r))
    }
}

/// 左辺が、図の $z=\dots$ か、関数の定義の頭 $g(x,y)=\dots$ か
fn plotted(left: &str) -> bool {
    matches!(left.trim(), "x" | "y" | "z") || crate::parser::definition_head(&format!("{}=0", left.trim())).is_some_and(|(n, args)| !args.is_empty() && n != "d")
}

/// 字句の範囲 `..b` の中で、字句 k が開き括弧か
fn opens(t: &Text, k: usize, b: usize) -> bool {
    k < b && t.tok(k) == Some(&Tok::LParen)
}

impl Form {
    /// 0 次の形式を掛ける
    fn scaled_by_scalar(&self, by: &Form) -> Form {
        self.scaled(by.terms.get(&Vec::new()).map_or("0", String::as_str))
    }
}

/// 字句の文をつなぐ（添字の `_` の後ろに空白を入れない）
pub(super) fn glue(out: &mut String, piece: &str) {
    out.push_str(piece);
    if !piece.is_empty() && !piece.ends_with('_') {
        out.push(' ');
    }
}

/// 形式を決める行 `{omega}=x dy-y dx` の名前と右辺
pub(crate) fn definition<'b>(line: &'b str, book: &Book) -> Option<(String, &'b str)> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let name = crate::views::unwritten(left);
    let simple = crate::views::written(&name) == left && name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_') && name != "d";
    (simple && !right.contains('=') && (!reserved(&name) || matches!(name.as_str(), "theta" | "phi")) && !book.params.contains_key(&name) && !super::matrix::entry(&name, book) && book.is_form(right) && book.varies(right)).then_some((name, right.trim()))
}

/// 行に、座標の微分 dx・dy・dt があるか
fn moves_in(line: &str) -> bool {
    line.contains('d') && Text::read(line).is_some_and(|t| (1..t.toks.len()).any(|k| t.var(k - 1) == Some("d") && t.var(k).is_some_and(|v| Coord::standard(v).is_some())))
}

/// 決めていない関数 `name` の微分 $df$・$d(f(x))$ を書いた行か（$f'$ があっても、微分方程式でない）
pub(crate) fn differential_of(source: &str, name: &str) -> bool {
    Text::read(source).is_some_and(|t| (1..t.toks.len()).any(|k| t.var(k - 1) == Some("d") && (t.var(k) == Some(name) || t.tok(k) == Some(&Tok::LParen) && t.close(k).is_some_and(|e| (k..e).any(|j| t.var(j) == Some(name))))))
}

/// 数だけの $d(1)$ の 2 つの読み（外微分・約数の個数）の、どちらで読んだかの注
pub(crate) fn constant_note(source: &str, as_form: bool, params: &Params) -> Option<&'static str> {
    let t = Text::read(source).filter(|_| source.contains("d(") && !params.contains_key("d") && !crate::expand::is_defined("d"))?;
    let numbers = |k: usize| t.close(k).is_some_and(|e| e > k + 1 && (k + 1..e).all(|j| matches!(t.tok(j), Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star))));
    (1..t.toks.len()).any(|k| t.var(k - 1) == Some("d") && t.tok(k) == Some(&Tok::LParen) && numbers(k)).then_some(())?;
    Some(if as_form { "d は外微分と読みました（定数の微分は 0）" } else { "d(n) は n の約数の個数と読みました。外微分なら、dx などのある行と並べてください（d(定数) = 0）" })
}

/// 微分形式の行（定義・式・等式）か。`∧` を値の論理として書き直さないため（[`crate::value_logic`]）
pub(crate) fn owns(line: &str, lines: &[&str], params: &Params) -> bool {
    let book = Book::new(lines.to_vec(), params);
    book.is_form(line) && book.varies(line) || definition(line, &book).is_some() || book.equation(line).is_some() || book.wirtinger_row(line).is_some() || book.metric_row(line).is_some() || super::operate::hinted(line) && (book.fields(line).is_some() || book.field(line).is_some()) || super::matrix::ours(line, lines, params)
}
