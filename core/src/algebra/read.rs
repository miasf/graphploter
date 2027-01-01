//! 代数の行を読む: 組の行 `K=(D,gcd,lcm,x↦30/x,1,30)`・演算の行 `x∧_(D)y=gcd(x,y)`・`x⋆y=…`・演算表の行 `T=@optable(…)`。
//!
//! 群・環・距離・関係・集合の族・作用の組（文書 31 の LF6）も、同じ読み手が受ける。何の組かは [`Shape`]、答えと図は `crate::structure`

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::parser::{tokenize, Rel, Tok};
use crate::views::{matching, split_args, split_outside, unwritten, written};

/// 演算の役目
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    And,
    Or,
    Not,
    Imp,
}

impl Role {
    pub fn sign(self) -> char {
        match self {
            Role::And => '∧',
            Role::Or => '∨',
            Role::Not => '¬',
            Role::Imp => '⇒',
        }
    }

    pub fn of(c: char) -> Option<Role> {
        Some(match c {
            '∧' | '⊓' => Role::And,
            '∨' | '⊔' => Role::Or,
            '¬' => Role::Not,
            '⇒' => Role::Imp,
            _ => return None,
        })
    }

    /// 隠れた定義の名前の終わり
    pub fn tail(self) -> &'static str {
        match self {
            Role::And => "and",
            Role::Or => "or",
            Role::Not => "not",
            Role::Imp => "imp",
        }
    }
}

/// 演算の書き方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum OpDef {
    /// 記号（∧・∩・+・⋆ など）
    Sign(char),
    /// 用意された関数（gcd・min）
    Func(String),
    /// 名前の無い関数・演算の行。引数ごとの文字（組なら 2 つ以上）と右辺
    Rule(Vec<Vec<String>>, String),
    /// 利用者の関数の名前
    Name(String),
    /// 見出しつきの演算表
    Table(OpTable),
    /// 補集合 ᶜ
    Complement,
    /// 代数の順序で最大（`true`）・最小の元 `a⇒_(K)b=max⦃z∣…a∧_(K)z<=_(K)b⦄`: 引数の文字・動く文字・条件の文
    Best(Vec<String>, bool, String, String),
}

/// 見出しつきの演算表（1 つの引数の表は `rows` が空）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct OpTable {
    pub name: String,
    pub cols: Vec<String>,
    pub rows: Vec<String>,
    /// 行ごとの値（1 つの引数の表は 1 行）
    pub cells: Vec<Vec<String>>,
}

/// 組の行が決めるもの（文書 31 の LF6。演算の組でないものは `crate::structure` が受け持つ）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Shape {
    /// 束・ブール代数・多値（∧・∨・¬）
    #[default]
    Algebra,
    /// 演算 1 つ（群など）
    One,
    /// 和と積（環・体）
    Two,
    /// 距離 $(D,d)$
    Distance,
    /// 関係 $(D,\sim)$・$(D,\preceq)$
    Relation,
    /// 集合の族 $(X,T)$
    Family,
    /// 作用 $(G,X,\cdot)$
    Action,
    /// 和と定数倍を自分で決めた、ℝ の上の空間 $(V,\oplus,\odot)$（文書 37 の LN5。答えは `space/custom.rs`）
    Linear,
}

impl Shape {
    /// 台の上の演算だけでできた組か（演算の表・法則・K⊨φ が使える）
    pub fn operates(self) -> bool {
        matches!(self, Shape::Algebra | Shape::One | Shape::Two)
    }
}

/// 台の書き方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Form {
    /// 書き並べた元
    Listed(Vec<String>),
    /// 書き並べた集合の部分集合の全部
    Power(Vec<String>),
    /// 計算エンジンの集合（条件で書いた集合・直積）。元は計算して並べる。`tuples`: 元が組
    Set { tuples: bool },
    /// 数直線の開集合の全部 {cal_O}(ℝ)（`algebra/opens.rs`）
    Opens,
    /// 条件で選んだ部分集合の集まり ⦃U∣(U∈{cal_P}(W))∧…⦄・⦃U⊆W∣…⦄（文書 32 の BA10。元は計算して並べる）
    Family,
    /// 区間・数の集合
    Infinite,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Carrier {
    /// 計算エンジンの集合の文（名前なら名前）
    pub text: String,
    /// 名前か
    pub named: bool,
    pub form: Form,
}

/// 代数 1 つ（行に書いてあるまま）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Source {
    pub name: String,
    pub carrier: Option<Carrier>,
    pub ops: BTreeMap<Role, OpDef>,
    pub zero: Option<String>,
    pub one: Option<String>,
    /// 指定値の集合の文
    pub designated: Option<String>,
    /// 演算 1 つの構造
    pub single: bool,
    /// 順序だけで決めた代数（`K=(D,≼)`）の、順序の関係の記号・名前
    pub order: Option<String>,
    /// 書き並べた関係 `R=⦃(a,b),…⦄` の組
    pub pairs: Option<Vec<(String, String)>>,
    /// 見せる演算の記号（演算の行 (a,s)⋆(b,t)=… の右辺を入れたとき）
    pub sign: Option<char>,
    /// 何の組か
    pub shape: Shape,
    /// 台が $\mathbb Z/n\mathbb Z$ のときの n（演算の値は、n で割った余りにする）
    pub modulus: Option<u64>,
    /// 余りを取る式の中の n の文（スライダーなら名前のまま。動かしても描く式の形が変わらないように）
    pub divisor: Option<String>,
    /// 集合の族 $T$・作用を受ける集合
    pub other: Option<Carrier>,
    /// 関係の書き方（`∼`・`R`・`⦃(1,1),(1,2)⦄`）
    pub relation: Option<String>,
    /// 台が、2 元の集合とも開区間とも読める行 B=(0,1) か（2 元の集合と読んだ）
    pub unclear: bool,
    /// 作用する群の名前
    pub group: Option<String>,
    /// ほかの代数から作る（K/I・K×L・free(x,y)）
    pub derived: Option<crate::views::set_algebra::derived::Derived>,
    /// 決めている行に出てくるスライダー
    pub sliders: Vec<String>,
    /// この代数を決めている行の名前（変わったら計算し直す）
    pub from: Vec<String>,
}

impl Source {
    /// 演算 1 つの構造で、その演算が +（$(\mathbb Z/4\mathbb Z,+)$）か
    pub fn additive(&self) -> bool {
        self.shape == Shape::One && self.ops.get(&Role::And) == Some(&OpDef::Sign('+'))
    }
}

/// 式の一覧の、引数の無い定義の右辺・関数の引数の数
pub(crate) struct Lines<'a> {
    pub params: &'a Params,
    values: BTreeMap<String, String>,
    arity: BTreeMap<String, usize>,
    pub tables: BTreeMap<String, OpTable>,
    /// 名前 → 決めている行の文
    texts: BTreeMap<String, String>,
    /// `x≼y⇔…`・`a H b⇔…` で決めた関係の名前
    relations: Vec<String>,
    /// 行 `x⊕y=xy`・`a⊙x=x^(a)` で決めた ⊕・⊙（組の行の成分に書いたときだけ使う。ほかの行の ⊕・⊙ は論理のまま）
    signs: BTreeMap<char, OpDef>,
}

/// 順序の記号（台の後ろに書く。`K=(D,≼)`）
const ORDERS: [&str; 9] = ["≼", "≽", "<=", ">=", "∣", "⊆", "⊇", "⊂", "⊃"];

/// 台が元の並びだけの集合 `⦃a,b⦄` の中身
fn braces(t: &str) -> Option<&str> {
    let cs: Vec<char> = t.chars().collect();
    (cs.first() == Some(&'⦃') && cs.last() == Some(&'⦄') && matching(&cs, 0) == Some(cs.len() - 1)).then(|| t['⦃'.len_utf8()..t.len() - '⦄'.len_utf8()].trim())
}

/// $\mathbb Z/n\mathbb Z$ の n の文
pub(crate) fn residues(t: &str) -> Option<&str> {
    let t = t.trim();
    let n = t.strip_prefix('ℤ')?.trim_start().strip_prefix('/')?.trim().strip_suffix('ℤ')?.trim();
    (!n.is_empty() && !n.contains(['ℤ', '×', ',', '=', '∈'])).then_some(n)
}

/// $\mathbb R^k$・$\mathbb Z^k$ の k
pub(crate) fn plane(t: &str) -> Option<usize> {
    let mut cs = t.trim().chars();
    let k = matches!(cs.next(), Some('ℝ' | 'ℤ' | 'ℚ' | 'ℕ')).then(|| cs.as_str())?;
    k.trim().strip_prefix('^')?.trim_matches(['(', ')', ' ']).parse().ok().filter(|k| *k >= 1)
}

/// 距離の名前（d・d_1・ρ・δ）か
fn distance_name(n: &str) -> bool {
    let base = crate::expand::split_subscript(n).map_or(n, |x| x.0);
    matches!(base, "d" | "rho" | "varrho" | "delta" | "dist" | "ρ" | "δ")
}

/// 関係の記号か
fn relation_sign(t: &str) -> bool {
    matches!(t, "∼" | "≼" | "≽" | "≺" | "≻" | "≈" | "≅" | "≃" | "≡" | "∣" | "<=" | ">=" | "<" | ">" | "=" | "⊂" | "⊆")
}

/// 並べた集合の冪 `⦃0,1⦄^(2)` の元の全部 `(0, 0)`・`(0, 1)`・…（多すぎれば None）
pub(super) fn powered(text: &str) -> Option<Vec<String>> {
    let t = set_text(text);
    let (base, n) = t.strip_suffix(')')?.rsplit_once("^(")?;
    let items: Vec<String> = split_args(braces(&set_text(base))?)?.into_iter().map(|a| a.text).collect();
    let n: u32 = n.trim().parse().ok()?;
    (n > 1 && items.len().checked_pow(n)? <= 64).then_some(())?;
    let mut out = vec![Vec::new()];
    for _ in 0..n {
        out = out.iter().flat_map(|p: &Vec<String>| items.iter().map(|i| p.iter().cloned().chain([i.clone()]).collect::<Vec<_>>())).collect();
    }
    Some(out.into_iter().map(|p| format!("({})", p.join(", "))).collect())
}

/// 全体を囲む丸括弧の中身
pub(crate) fn parens(t: &str) -> Option<&str> {
    let cs: Vec<char> = t.chars().collect();
    (cs.first() == Some(&'(') && cs.last() == Some(&')') && matching(&cs, 0) == Some(cs.len() - 1)).then(|| t[1..t.len() - 1].trim())
}

/// 集合の文にそろえる: `(⦃0,1⦄)` の外の括弧を外し、1 つだけの波括弧（画面では小数部分と同じ字）`@fracpart(1)` と、保存した行の
/// `(0,1/2,1)` を `⦃…⦄` に
pub(crate) fn set_text(t: &str) -> String {
    let t = t.trim();
    if let Some(one) = crate::textbook::braces::as_set(t) {
        return one;
    }
    match parens(t) {
        Some(inner) => match split_args(inner) {
            Some(v) if v.len() > 1 => format!("⦃{inner}⦄"),
            _ => set_text(inner),
        },
        None => t.to_string(),
    }
}

/// 数直線の開集合の全部 `{cal_O} (ℝ)`・`⦃U⊆ℝ∣@interior (U)=U⦄`・`⦃U∣(U∈{cal_P} (ℝ))∧(U=U^(°))⦄` か
fn opens(t: &str) -> bool {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if matches!(t.as_str(), "{cal_O}(ℝ)" | "{scr_O}(ℝ)") {
        return true;
    }
    let Some((head, cond)) = braces(&t).and_then(|i| i.split_once('∣')) else { return false };
    let (u, cond) = match head.strip_suffix("⊆ℝ") {
        Some(u) => (u, cond.to_string()),
        None => match cond.strip_prefix(&format!("({head}∈{{cal_P}}(ℝ))∧")) {
            Some(c) => (head, c.trim_start_matches('(').to_string()),
            None => return false,
        },
    };
    // 前提の外の括弧は、1 つだけ外してある
    let cond = if cond.matches(')').count() > cond.matches('(').count() { &cond[..cond.len() - 1] } else { &cond[..] };
    let inside = [format!("@interior({u})"), format!("{u}^(°)")];
    is_word(u) && cond.split_once('=').is_some_and(|(a, b)| a == u && inside.iter().any(|i| i == b) || b == u && inside.iter().any(|i| i == a))
}

fn is_word(t: &str) -> bool {
    let n = unwritten(t);
    !n.is_empty() && n.starts_with(char::is_alphabetic) && n.chars().all(|c| c.is_alphanumeric() || c == '_') && !t.contains(['(', ' ', '^'])
}

impl<'a> Lines<'a> {
    pub fn read(lines: &[String], params: &'a Params) -> Lines<'a> {
        let mut out = Lines { params, values: BTreeMap::new(), arity: BTreeMap::new(), tables: BTreeMap::new(), texts: BTreeMap::new(), relations: Vec::new(), signs: BTreeMap::new() };
        for l in lines {
            let l = l.trim();
            if l.contains(['⊕', '⊙']) {
                if let Some((c, None, op)) = out.operation_of(l, &|c| matches!(c, '⊕' | '⊙')) {
                    out.signs.entry(c).or_insert(op);
                    continue;
                }
            }
            if let Some(name) = related(l) {
                out.texts.entry(name.clone()).or_insert(l.to_string());
                out.relations.push(name);
                continue;
            }
            let Some((left, right)) = l.strip_prefix("@arrow").unwrap_or(l).split_once('=') else { continue };
            let (left, right) = (left.trim(), right.trim());
            let (head, args) = match left.split_once('(') {
                Some((h, a)) if !h.ends_with('_') => (h.trim(), a.trim_end().strip_suffix(')').and_then(split_args).map_or(0, |v| v.len())),
                _ => (left, 0),
            };
            if !is_word(head) {
                continue;
            }
            let name = crate::expand::set_def_name(head);
            if params.contains_key(&name) {
                continue;
            }
            out.texts.entry(name.clone()).or_insert(l.to_string());
            if let Some(t) = optable(&name, right) {
                out.tables.entry(name).or_insert(t);
            } else if args > 0 {
                out.arity.entry(name).or_insert(args);
            } else {
                out.values.entry(name).or_insert(right.to_string());
            }
        }
        out
    }

    /// 文に出てくるスライダー（名前で使ったほかの行の中も）
    pub fn mentions(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = Vec::new();
        let mut rest = vec![text.to_string()];
        while let Some(t) = rest.pop() {
            // 演算表の印は、字句に無い命令なので外す
            for t in tokenize(&t.replace("@optable", "")).unwrap_or_default() {
                let Tok::Var(v) = t.tok else { continue };
                if self.params.contains_key(&v) {
                    if !out.contains(&v) {
                        out.push(v);
                    }
                } else if let (Some(l), false) = (self.texts.get(&v), seen.contains(&v)) {
                    rest.push(l.clone());
                    seen.push(v);
                }
            }
        }
        out
    }

    /// 引数の無い定義の右辺
    pub fn values(&self) -> BTreeMap<String, String> {
        self.values.clone()
    }

    /// 式の一覧が決めている名前か
    pub fn defines(&self, name: &str) -> bool {
        self.values.contains_key(name) || self.arity.contains_key(name) || self.tables.contains_key(name)
    }

    /// 数と決まる式か（スライダー・定義・定数だけ）
    pub fn numeric(&self, t: &str) -> bool {
        let Ok(toks) = tokenize(t) else { return false };
        toks.len() > 1
            && toks.iter().all(|t| match &t.tok {
                Tok::Var(v) => self.params.contains_key(v) || self.arity.contains_key(v) || self.values.get(v).is_some_and(|r| self.numeric(r)),
                Tok::Num(_) | Tok::Const(_) | Tok::Func(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Eof => true,
                _ => false,
            })
    }

    /// 台の書き方（集合と読めなければ None）
    pub fn carrier(&self, text: &str) -> Option<Carrier> {
        self.carrier_at(text, 0)
    }

    fn carrier_at(&self, text: &str, depth: usize) -> Option<Carrier> {
        let t = set_text(text);
        let own = |form| Some(Carrier { text: t.clone(), named: false, form });
        if depth > 8 {
            return None;
        }
        // 開区間 (-1,1) の印の空白 `( -1,1)`（画面の latex.ts の markPowers。印の無い (0,1) は、保存した行の {0,1} と同じ字）
        if text.trim().starts_with("( ") && matches!(parens(text.trim()).and_then(split_args), Some(v) if v.len() == 2) {
            return Some(Carrier { text: format!("({}", text.trim()[2..].trim_start()), named: false, form: Form::Infinite });
        }
        // (0,∞) は、書き並べた 2 つの元ではない
        if braces(&t).and_then(split_args).is_some_and(|v| v.len() == 2 && v[1].text.trim() == "∞") {
            return Some(Carrier { text: text.trim().to_string(), named: false, form: Form::Infinite });
        }
        if let Some(inner) = braces(&t).filter(|_| !opens(&t)) {
            return match split_outside(inner, '∣') {
                Some(v) if v.len() > 1 && (v[0].text.contains('⊆') || !v[0].text.contains([',', '(']) && inner.contains(&format!("({}∈{{cal_P}}", v[0].text))) => own(Form::Family),
                Some(v) if v.len() > 1 => own(Form::Set { tuples: v[0].text.starts_with('(') && v[0].text.contains(',') }),
                _ => own(Form::Listed(split_args(inner)?.into_iter().map(|a| a.text).collect())),
            };
        }
        if opens(&t) {
            return own(Form::Opens);
        }
        if let Some(of) = t.strip_prefix("{cal_P}") {
            return match self.carrier_at(of, depth + 1)?.form {
                Form::Listed(items) => own(Form::Power(items)),
                // 𝒫({0,1}^2)
                Form::Set { tuples: true } => own(Form::Power(powered(of)?)),
                _ => None,
            };
        }
        let cs: Vec<char> = t.chars().collect();
        // 区間 [0,1]・(0,1]（(0,1) は、保存した行の {0,1} と同じ字なので、上で書き並べた集合と読む）
        if matches!(cs.first(), Some('[' | '(')) && matches!(cs.last(), Some(']' | ')')) && matching(&cs, 0) == Some(cs.len() - 1) {
            let inner: String = cs[1..cs.len() - 1].iter().collect();
            return if split_args(&inner)?.len() == 2 { own(Form::Infinite) } else { None };
        }
        if matches!(t.as_str(), "ℝ" | "ℤ" | "ℕ" | "ℚ") || plane(&t).is_some() || crate::structure::matrices::size(&t).is_some() {
            return own(Form::Infinite);
        }
        if let Some(n) = residues(&t) {
            let items: Vec<String> = (0..self.modulus(n).ok()?).map(|k| k.to_string()).collect();
            return Some(Carrier { text: format!("⦃{}⦄", items.join(",")), named: false, form: Form::Listed(items) });
        }
        // ℝ∖{-1}: 左が無限なら無限（文書 43 の OP4）
        if let Some([left, right]) = split_outside(&t, '∖').and_then(|v| <[_; 2]>::try_from(v.into_iter().map(|a| a.text).collect::<Vec<_>>()).ok()) {
            if !right.trim().is_empty() && !t.contains('×') {
                return own(match self.carrier_at(&left, depth + 1)?.form {
                    Form::Infinite => Form::Infinite,
                    _ => Form::Set { tuples: false },
                });
            }
        }
        // (ℝ∖{0})×ℝ: どれかの成分が無限なら無限
        if t.contains('×') && split_outside(&t, '×').is_some_and(|v| v.len() > 1 && v.iter().any(|f| self.carrier_at(&f.text, depth + 1).is_some_and(|c| c.form == Form::Infinite))) {
            return own(Form::Infinite);
        }
        // {0,1}^2・C×C
        if t.starts_with(['⦃', '(']) && t.contains("^(") || t.contains('×') {
            return own(Form::Set { tuples: true });
        }
        if is_word(&t) {
            let name = unwritten(&t);
            let right = self.values.get(&name)?;
            // 名前が組の行 G=(D,…) なら、その台
            if let Some(first) = parens(right).and_then(split_args).filter(|v| v.len() > 1).map(|v| v[0].text.clone()) {
                let line = self.texts.get(&name).cloned().unwrap_or_default();
                if self.structure(&line, depth + 1).is_some() || self.operations(&line, depth + 1).is_some() {
                    return self.carrier_at(&first, depth + 1);
                }
            }
            let inner = self.carrier_at(right, depth + 1)?;
            return Some(Carrier { text: written(&name), named: true, form: inner.form });
        }
        None
    }

    /// $\mathbb Z/n\mathbb Z$ の n の値
    pub fn modulus(&self, n: &str) -> Result<u64, String> {
        let bad = |now: String| format!("ℤ/{n}ℤ の {n} は、1 以上の整数にしてください{now}");
        let name = unwritten(n);
        let v = n.parse::<f64>().ok().or_else(|| self.params.get(&name).filter(|v| v.im == 0.0).map(|v| v.re)).or_else(|| self.values.get(&name)?.trim().parse().ok());
        match v {
            Some(v) if v >= 1.0 && v.fract() == 0.0 && v <= 1e6 => Ok(v as u64),
            Some(v) => Err(bad(format!("（今は {v}）"))),
            None => Err(bad(String::new())),
        }
    }

    /// 余りを取る式に書く n の文
    fn divisor(&self, n: &str) -> Option<String> {
        let v = self.modulus(n).ok()?;
        Some(if self.params.contains_key(&unwritten(n)) { n.to_string() } else { v.to_string() })
    }

    /// 関係の書き方（関係と読めなければ None）
    fn relation(&self, text: &str) -> Option<String> {
        let t = text.trim();
        if relation_sign(t) {
            return Some(t.to_string());
        }
        // 組を並べた集合 {(1,1),(1,2)}・条件で書いた集合 {(x,y) | …} と、その名前
        let pairs = |s: &str| {
            let s = set_text(s);
            let inner = braces(&s)?.to_string();
            let first = split_args(split_outside(&inner, '∣')?.first()?.text.as_str())?;
            (first.iter().all(|e| parens(&e.text).and_then(split_args).is_some_and(|v| v.len() == 2)) && !first.is_empty()).then_some(s)
        };
        if is_word(t) {
            return self.values.get(&unwritten(t)).and_then(|r| pairs(r)).map(|_| t.to_string());
        }
        pairs(t)
    }

    /// 集合の族の書き方: 集合を並べた集合・冪集合
    fn family(&self, text: &str) -> Option<Carrier> {
        let c = self.carrier(text)?;
        let set = |e: &String| parens(e).is_none() && matches!(set_text(e).chars().next(), Some('⦃' | '∅'));
        let sets = match &c.form {
            Form::Power(_) => true,
            Form::Listed(v) => !v.is_empty() && v.iter().all(set),
            _ => false,
        };
        sets.then_some(c)
    }

    /// 台の上の演算でない組の行（距離・関係・集合の族・作用）。どれでもなければ None
    fn structure(&self, line: &str, depth: usize) -> Option<(String, Result<Source, String>)> {
        let (left, right) = line.trim().split_once('=')?;
        let left = left.trim();
        let inner = parens(right.trim())?;
        if !is_word(left) || depth > 8 {
            return None;
        }
        let parts: Vec<String> = split_args(inner)?.into_iter().map(|a| a.text).collect();
        if parts.len() < 2 {
            return None;
        }
        let name = crate::expand::set_def_name(left);
        if let Some(Err(e)) = residues(&parts[0]).map(|n| self.modulus(n)) {
            return Some((name, Err(e)));
        }
        let carrier = self.carrier_at(&parts[0], depth)?;
        // 使った行の名前は、台・残りの成分の順
        let new = |shape, more: &[&String]| {
            let words = more.iter().filter(|t| is_word(t)).map(|t| unwritten(t));
            let from = carrier.named.then(|| unwritten(&carrier.text)).into_iter().chain(words).collect();
            Source { name: name.clone(), shape, carrier: Some(carrier.clone()), from, ..Source::default() }
        };
        let finite = matches!(carrier.form, Form::Listed(_) | Form::Set { .. });
        // 和と定数倍: 定数倍 a⊙x の 1 つ目の文字が、和 x⊕y の文字でない（x⊙y の形なら積）
        if let ([p, m], false) = (&parts[1..], finite) {
            if let (Some(OpDef::Rule(add, sum)), Some(OpDef::Rule(act, scaled))) = (self.op(p), self.op(m)) {
                let of = |v: &Vec<Vec<String>>| v.iter().flatten().cloned().collect::<Vec<_>>();
                let point = |n: &String| add.iter().flatten().any(|m| m == n) || "xyzuvwpq".contains(n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_'));
                if add.len() == 2 && act.len() == 2 && act[0].len() == 1 && !point(&act[0][0]) && act[1].len() == add[0].len() && of(&act)[1..].iter().all(point) {
                    let ops = BTreeMap::from([(Role::And, OpDef::Rule(add.clone(), sum)), (Role::Or, OpDef::Rule(act.clone(), scaled))]);
                    let mut made = Source { ops, ..new(Shape::Linear, &[]) };
                    made.from.extend([p.trim().to_string(), m.trim().to_string()]);
                    return Some((name.clone(), Ok(made)));
                }
            }
        }
        let made = match &parts[1..] {
            [r] => {
                if let Some(text) = self.relation(r) {
                    Source { relation: Some(text), ..new(Shape::Relation, &[r]) }
                } else if let Some(t) = self.family(r).filter(|_| finite) {
                    Source { other: Some(t), ..new(Shape::Family, &[r]) }
                } else {
                    let op = self.op(r)?;
                    let tuples = plane(&carrier.text).is_some_and(|d| d > 1) || self.tuples(&carrier);
                    let apart = match &op {
                        OpDef::Name(n) => self.arity.get(n) == Some(&2) && (distance_name(n) || tuples),
                        // 組の台で、値が組でない式
                        OpDef::Rule(p, body) => p.len() == 2 && tuples && parens(body).and_then(split_args).is_none_or(|v| v.len() < 2),
                        _ => false,
                    };
                    if !apart {
                        return None;
                    }
                    Source { ops: BTreeMap::from([(Role::And, op)]), ..new(Shape::Distance, &[r]) }
                }
            }
            [x, act] if finite => {
                let (set, op) = (self.carrier(x)?, self.op(act)?);
                if self.sides(&op) != 2 {
                    return None;
                }
                let g = unwritten(parts[0].trim());
                let group = is_word(parts[0].trim()) && self.texts.get(&g).is_some_and(|l| self.operations(l, depth + 1).is_some());
                let modulus = residues(x).and_then(|n| self.modulus(n).ok());
                Source { other: Some(set), modulus, divisor: residues(x).and_then(|n| self.divisor(n)), group: group.then_some(g), ops: BTreeMap::from([(Role::And, op)]), ..new(Shape::Action, &[x, act, &parts[0]]) }
            }
            _ => return None,
        };
        Some((name, Ok(made)))
    }

    /// 元が組の台か
    fn tuples(&self, c: &Carrier) -> bool {
        match &c.form {
            Form::Set { tuples } => *tuples,
            Form::Listed(v) => v.iter().any(|e| parens(e).and_then(split_args).is_some_and(|p| p.len() > 1)),
            _ => false,
        }
    }

    /// 演算の書き方（演算と読めなければ None）
    fn op(&self, text: &str) -> Option<OpDef> {
        let t = text.trim();
        let mut cs = t.chars();
        if let (Some(c), None) = (cs.next(), cs.next()) {
            if let Some(op) = self.signs.get(&c) {
                return Some(op.clone());
            }
            if "∧∨¬⇒⊕∩∪△∖+-*·×⊓⊔⋆⊗⊞⊠∘".contains(c) || crate::operations::is_own(c) {
                return Some(OpDef::Sign(if c == '·' { '*' } else { c }));
            }
        }
        if matches!(t.replace(' ', "").as_str(), "()^(c)" | "^(c)" | "ᶜ" | "()ᶜ" | "∁") {
            return Some(OpDef::Complement);
        }
        if let Some((left, right)) = t.split_once('↦') {
            return Some(OpDef::Rule(patterns(left)?, right.trim().to_string()));
        }
        let word = t.trim_start_matches('{').trim_end_matches('}');
        if matches!(word, "min" | "max" | "gcd" | "lcm") {
            return Some(OpDef::Func(word.to_string()));
        }
        if word == "luk" && !self.arity.contains_key(word) {
            return Some(OpDef::Func("{luk}".into()));
        }
        if !is_word(t) {
            return None;
        }
        let name = unwritten(t);
        match self.tables.get(&name) {
            Some(table) => Some(OpDef::Table(table.clone())),
            None => self.arity.contains_key(&name).then_some(OpDef::Name(name)),
        }
    }

    /// 演算の引数の数（どちらとも読めれば 0）
    fn sides(&self, op: &OpDef) -> usize {
        match op {
            OpDef::Sign('¬') | OpDef::Complement => 1,
            OpDef::Sign(_) | OpDef::Func(_) => 2,
            // (a,b)↦(b,a) は、組を 1 つ受ける関数とも読める
            OpDef::Rule(p, body) if p.len() == 2 => if parens(body).and_then(split_args).is_some_and(|v| v.len() > 1) && p.iter().all(|q| q.len() == 1) { 0 } else { 2 },
            OpDef::Rule(p, _) => p.len(),
            OpDef::Best(p, ..) => p.len(),
            OpDef::Name(n) => self.arity.get(n).copied().unwrap_or(0),
            OpDef::Table(t) => if t.rows.is_empty() { 1 } else { 2 },
        }
    }

    /// 組の行 `K=(台,∧,∨,¬,0,1;E)`。代数の形でなければ None、形は代数で読めなければ Err
    pub fn algebra(&self, line: &str) -> Option<(String, Result<Source, String>)> {
        self.order_row(line).or_else(|| self.structure(line, 0)).or_else(|| self.operations(line, 0))
    }

    /// 台と順序だけの組 `K=(D,≼)`。半順序でなければ、行の答えは関係の構造（[`Shape::Relation`] と同じ表）
    fn order_row(&self, line: &str) -> Option<(String, Result<Source, String>)> {
        let (left, right) = line.trim().split_once('=')?;
        let left = left.trim();
        let mut halves = split_outside(parens(right.trim()).filter(|_| is_word(left))?, ';')?.into_iter();
        let parts: Vec<String> = split_args(&halves.next()?.text)?.into_iter().map(|a| a.text).collect();
        let [first, sign] = &parts[..] else { return None };
        let s = self.ordered(first, sign)?;
        let name = crate::expand::set_def_name(left);
        let extra = halves.next().is_some();
        Some((name.clone(), if extra { Err(format!("{name} は順序で決めた代数なので、指定値は書けません")) } else { Ok(Source { name, ..s }) }))
    }

    /// 台の上の演算の組
    fn operations(&self, line: &str, depth: usize) -> Option<(String, Result<Source, String>)> {
        let (left, right) = line.trim().split_once('=')?;
        let left = left.trim();
        let inner = parens(right.trim())?;
        if !is_word(left) {
            return None;
        }
        let mut halves = split_outside(inner, ';')?.into_iter();
        let parts: Vec<String> = split_args(&halves.next()?.text)?.into_iter().map(|a| a.text).collect();
        let first = parts.first()?;
        // 1 つ目が集合で、2 つ目が演算
        let named = is_word(first);
        let mut carrier = self.carrier_at(first, depth)?;
        let second = self.op(parts.get(1)?);
        // 組の台の名前 S=ℝ×ℝ は、成分の数が分かるように、書いた集合のまま（文書 43 の OP5）
        if named && carrier.form == Form::Infinite && matches!(second, Some(OpDef::Sign(_))) {
            let mut name = unwritten(first);
            for _ in 0..8 {
                let Some(right) = self.values.get(&name) else { break };
                if !is_word(right) || crate::structure::matrices::size(right).is_some() || matches!(right.as_str(), "ℝ" | "ℤ" | "ℚ" | "ℕ") {
                    if crate::structure::solved::factors(right).is_some_and(|f| f.len() > 1) || crate::structure::matrices::size(right).is_some() {
                        carrier = self.carrier_at(right, depth + 1)?;
                    }
                    break;
                }
                name = unwritten(right);
            }
        }
        // 名前を付けた区間 V=(-1,1)（文書 43 の OP3）
        let mut unclear = false;
        if named && parts.len() == 2 {
            if let (Form::Listed(ends), Some(OpDef::Sign(c))) = (&carrier.form, &second) {
                match self.interval(&unwritten(first), ends, *c) {
                    Some((text, true)) => carrier = Carrier { text, named: false, form: Form::Infinite },
                    Some(_) => unclear = true,
                    None => {}
                }
            }
        }
        let shaped = parts.len() >= 5 && is_word(&parts[1]) && !self.numeric(&parts[1]);
        if second.is_none() && !shaped || named && carrier.form == Form::Infinite && second.is_none() {
            return None;
        }
        let name = crate::expand::set_def_name(left);
        let designated = halves.next().map(|a| set_text(&a.text));
        let mut read = self.parts(&name, carrier, &parts, designated);
        if let Ok(s) = &mut read {
            s.unclear = unclear;
            let n = residues(first).or_else(|| residues(self.values.get(&unwritten(first)).filter(|_| named)?));
            s.modulus = n.and_then(|n| self.modulus(n).ok());
            s.divisor = n.and_then(|n| self.divisor(n));
            // (D,+,×)・(ℤ/nℤ,*,*) は、和と積
            let sum = matches!(s.ops.get(&Role::And), Some(OpDef::Sign(c)) if crate::operations::sums(*c));
            let only = s.designated.is_none() && s.ops.len() == 2 && s.ops.contains_key(&Role::Or);
            s.shape = if s.single { Shape::One } else if only && (sum || s.modulus.is_some()) { Shape::Two } else { Shape::Algebra };
        }
        Some((name, if halves.next().is_some() { Err("代数の行の「;」は 1 つだけです（; の後ろは指定値の集合）".into()) } else { read }))
    }

    /// 名前 `k` の行 `k=(a,b)` が、演算 `c` の台として開区間か。字の上では、保存した行の 2 元の集合 {a,b} と同じなので、
    /// 演算が {a,b} で閉じていれば、今までどおり 2 元の集合。閉じていなければ（または $\star:V\times V\to V$ の宣言があれば）区間（真）。
    /// 小さい順の 2 つの数でなければ None
    fn interval(&self, k: &str, ends: &[String], c: char) -> Option<(String, bool)> {
        let [a, b] = ends else { return None };
        let text = self.values.get(k)?.trim();
        parens(text).filter(|t| !t.starts_with('⦃'))?;
        let value = |t: &str| crate::equation::eval_constant_complex(t, self.params).ok().filter(|v| v.im == 0.0).map(|v| v.re);
        let (lo, hi) = (value(a)?, value(b)?);
        let (ps, body) = crate::operations::formula(c)?;
        if lo >= hi || ps.iter().any(|p| p.len() != 1) {
            return None;
        }
        let names: Vec<&String> = ps.iter().flatten().collect();
        let closed = [(a, a), (a, b), (b, a), (b, b)].iter().all(|(x, y)| {
            let v = super::rewrite::substitute(&body, &names, &[(*x).clone(), (*y).clone()]).and_then(|t| value(&t));
            v.is_some_and(|v| v == lo || v == hi)
        });
        Some((text.to_string(), !closed || crate::operations::typed_on(c, k)))
    }

    /// 書き並べた関係 `R=⦃(a,b),…⦄` の組
    pub fn pairs(&self, name: &str) -> Option<Vec<(String, String)>> {
        let listed = set_text(self.values.get(name)?);
        let inner = braces(&listed).filter(|t| !t.contains('∣'))?;
        split_args(inner)?
            .iter()
            .map(|p| match &split_args(parens(&p.text)?)?[..] {
                [x, y] => Some((x.text.clone(), y.text.clone())),
                _ => None,
            })
            .collect()
    }

    /// 台と順序の組 `(D,≼)`・`(D,R)`。順序と読めなければ None
    pub fn ordered(&self, set: &str, sign: &str) -> Option<Source> {
        let sign = sign.trim();
        let name = unwritten(sign);
        let listed = self.values.get(&name).map(|r| set_text(r)).filter(|r| r.starts_with("⦃("));
        let named = is_word(sign) && (self.relations.contains(&name) || listed.is_some());
        if !named && !ORDERS.contains(&sign) {
            return None;
        }
        let carrier = self.carrier(set)?;
        // 開集合の全部は、包含の順序で ∩・∪・int(ℝ∖U)
        if carrier.form == Form::Opens {
            let not = OpDef::Rule(vec![vec!["U".into()]], "@interior(ℝ∖U)".into());
            let ops = [(Role::And, OpDef::Sign('∩')), (Role::Or, OpDef::Sign('∪')), (Role::Not, not)].into_iter().collect_tree();
            return (sign == "⊆").then(|| Source { carrier: Some(carrier), ops, zero: Some("∅".into()), one: Some("ℝ".into()), ..Source::default() });
        }
        let from = carrier.named.then(|| unwritten(&carrier.text)).into_iter().chain((named || self.relations.contains(&name)).then(|| name.clone())).collect();
        // (a, a) の組が 1 つも無い並びは順序ではなく、グラフ G=(V,E) などの組
        let pairs = self.pairs(&name);
        if pairs.as_ref().is_some_and(|p| !p.iter().any(|(x, y)| x == y)) {
            return None;
        }
        Some(Source { carrier: Some(carrier), order: Some(sign.to_string()), relation: self.relation(sign).or_else(|| Some(sign.to_string())), pairs, from, ..Source::default() })
    }

    fn parts(&self, name: &str, carrier: Carrier, parts: &[String], designated: Option<String>) -> Result<Source, String> {
        let mut s = Source { name: name.into(), designated, ..Source::default() };
        s.from.extend(carrier.named.then(|| unwritten(&carrier.text)));
        let points = matches!(&carrier.form, Form::Set { tuples: true }) || matches!(&carrier.form, Form::Listed(v) if v.iter().any(|e| parens(e).and_then(split_args).is_some_and(|p| p.len() > 1)));
        let mut consts: Vec<String> = Vec::new();
        for (k, p) in parts.iter().enumerate().skip(1) {
            let op = if consts.is_empty() { self.op(p) } else { None };
            let Some(mut op) = op else {
                if k <= 1 || k == 2 && parts.len() >= 5 {
                    return Err(format!("{name} の演算 {} が分かりません（{} の定義の行か、演算表の行を書いてください）", p.trim(), p.trim()));
                }
                consts.push(p.trim().to_string());
                continue;
            };
            match &op {
                OpDef::Name(n) => s.from.push(n.clone()),
                OpDef::Table(t) => s.from.push(t.name.clone()),
                _ => {}
            }
            let sides = match (self.sides(&op), k) {
                (0, 1 | 2) => 2,
                (0, _) if points => 1,
                (0, _) => 2,
                (n, _) => n,
            };
            // 組を 1 つ受ける関数 (a,b)↦(b,a)
            if let (1, OpDef::Rule(p, body)) = (sides, &op) {
                if p.len() > 1 {
                    op = OpDef::Rule(vec![p.iter().flatten().cloned().collect()], body.clone());
                }
            }
            let role = match (sides, k) {
                (2, 1) => Role::And,
                (2, 2) => Role::Or,
                (1, _) => Role::Not,
                (2, _) => Role::Imp,
                (n, _) => return Err(format!("{name} の演算 {} は、引数が {n} 個です（1 個か 2 個にしてください）", p.trim())),
            };
            if s.ops.insert(role, op).is_some() {
                return Err(format!("{name} の {} が 2 つあります（台・∧・∨・¬・0・1 の順に書いてください）", role.sign()));
            }
        }
        s.single = !s.ops.contains_key(&Role::Or);
        match (consts.len(), s.single) {
            (0, _) => {}
            // 群の単位元
            (1, true) => s.zero = Some(consts.remove(0)),
            (2, false) => {
                s.one = consts.pop();
                s.zero = consts.pop();
            }
            _ => return Err(format!("{name} の終わりには、0 と 1 に当たる元を 2 つ書いてください（台・∧・∨・¬・0・1 の順）")),
        }
        s.carrier = Some(carrier);
        Ok(s)
    }

    /// 演算の行 `x∧_(D)y=gcd(x,y)`・`¬_(D)x=30/x`・`x⋆y=max(0,x+y-1)`: 演算の記号・代数の名前・演算
    pub fn operation(&self, line: &str) -> Option<(char, Option<String>, OpDef)> {
        let found = self.operation_of(line, &|c| crate::operations::is_star(c) || matches!(c, '⊓' | '⊔'))?;
        // 決めた演算を右辺でも使う行 $a\star b=b\star a$ は、決め直しでなく法則の文
        let own = found.1.is_none() && crate::operations::is_star(found.0);
        (!own || !line.split_once('=').is_some_and(|(_, r)| r.contains(found.0))).then_some(found)
    }

    /// `own`: 添字が無くても、演算の定義と読む記号
    fn operation_of(&self, line: &str, own: &dyn Fn(char) -> bool) -> Option<(char, Option<String>, OpDef)> {
        if !line.contains(own) && !line.contains(['∧', '∨', '¬', '⇒', '⋆', '⊗', '⊓', '⊔', '⊞', '⊠']) {
            return None;
        }
        let toks = tokenize(line).ok()?;
        let eq = toks.iter().position(|t| t.tok == Tok::Rel(Rel::Eq))?;
        let chars: Vec<char> = line.chars().collect();
        // 左辺の形: 文字の組・記号・（添字）・文字の組
        let mut k = 0;
        let pattern = |k: &mut usize| -> Option<Vec<String>> {
            match &toks.get(*k)?.tok {
                Tok::Var(v) => {
                    *k += 1;
                    Some(vec![v.clone()])
                }
                Tok::LParen => {
                    let mut out = Vec::new();
                    loop {
                        let Tok::Var(v) = &toks.get(*k + 1)?.tok else { return None };
                        out.push(v.clone());
                        *k += 2;
                        match toks.get(*k)?.tok {
                            Tok::Comma => {}
                            Tok::RParen => break,
                            _ => return None,
                        }
                    }
                    *k += 1;
                    Some(out)
                }
                _ => None,
            }
        };
        let mut args = Vec::new();
        if toks[0].tok != Tok::Sym('¬') {
            args.push(pattern(&mut k)?);
        }
        let Tok::Sym(c) = toks.get(k)?.tok else { return None };
        k += 1;
        let mut of = None;
        if toks.get(k)?.tok == Tok::Sub {
            let (Tok::LParen, Tok::Var(n), Tok::RParen) = (&toks.get(k + 1)?.tok, &toks.get(k + 2)?.tok, &toks.get(k + 3)?.tok) else { return None };
            of = Some(n.clone());
            k += 4;
        }
        args.push(pattern(&mut k)?);
        if k != eq {
            return None;
        }
        let names: Vec<&String> = args.iter().flatten().collect();
        let repeated = names.iter().enumerate().any(|(j, n)| names[..j].contains(n));
        let right: String = chars[toks[eq + 1].pos..].iter().collect();
        if repeated || right.trim().is_empty() || names.iter().any(|n| !crate::operations::coordinate(n) && self.defines(n)) {
            return None;
        }
        match (&of, c) {
            (Some(_), _) if Role::of(c).is_some() => {}
            // 添字の無い記号は、x⋆y=1 のような等式と見分ける: 右辺が左辺の文字の式で、左辺の文字がスライダーでない
            (None, c) if own(c) => {
                let uses = toks[eq + 1..].iter().any(|t| matches!(&t.tok, Tok::Var(v) if names.contains(&v)));
                // 括弧の中の関係は、場合分けの条件
                let mut depth = 0i32;
                let single = !toks[eq + 1..].iter().any(|t| {
                    depth += i32::from(matches!(t.tok, Tok::LParen | Tok::LBracket)) - i32::from(matches!(t.tok, Tok::RParen | Tok::RBracket));
                    depth == 0 && matches!(t.tok, Tok::Rel(_))
                });
                if !uses || !single || names.iter().any(|n| self.params.contains_key(*n) || n.starts_with(char::is_uppercase)) {
                    return None;
                }
            }
            _ => return None,
        }
        if let (Some(k), Some((up, z, cond))) = (&of, best(&right)) {
            if args.iter().all(|a| a.len() == 1) && [">=_(", "<=_(", "<_(", ">_("].iter().any(|s| cond.contains(&format!("{s}{k})"))) {
                return Some((c, of, OpDef::Best(args.concat(), up, z, cond)));
            }
        }
        Some((c, of, OpDef::Rule(args, right.trim().to_string())))
    }
}

/// `max⦃z∣…⦄`・`min⦃z∣…⦄` の、最大か・動く文字・条件
pub(super) fn best(text: &str) -> Option<(bool, String, String)> {
    let t = text.trim();
    let (up, rest) = match t.strip_prefix("max") {
        Some(r) => (true, r),
        None => (false, t.strip_prefix("min")?),
    };
    let set = set_text(rest);
    let inner = split_outside(braces(&set)?, '∣')?;
    let [z, cond @ ..] = &inner[..] else { return None };
    (is_word(&z.text) && !cond.is_empty()).then(|| (up, unwritten(&z.text), cond.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join("∣")))
}

/// 関係の行 `x≼y⇔…`・`a H b⇔…` が決める関係の名前
fn related(line: &str) -> Option<String> {
    let (left, _) = line.split_once('⇔')?;
    let toks = tokenize(left).ok()?;
    let mut depth = 0i32;
    let mut out = Vec::new();
    for t in &toks {
        match &t.tok {
            Tok::LParen => {
                if depth == 0 {
                    out.push(None);
                }
                depth += 1;
            }
            Tok::RParen => depth -= 1,
            Tok::Eof => {}
            _ if depth > 0 => {}
            Tok::Var(v) => out.push(Some(v.clone())),
            Tok::Sym(c @ ('≼' | '≽' | '∼')) => out.push(Some(c.to_string())),
            _ => return None,
        }
    }
    if let [_, Some(r), _] = &out[..] { Some(r.clone()) } else { None }
}

/// `x`・`(x,y)`・`((a,b),(c,d))` の、引数ごとの文字
fn patterns(left: &str) -> Option<Vec<Vec<String>>> {
    let left = left.trim();
    let letter = |t: &str| is_word(t.trim()).then(|| unwritten(t.trim()));
    match parens(left) {
        None => Some(vec![vec![letter(left)?]]),
        Some(inner) => split_args(inner)?
            .iter()
            .map(|a| match parens(&a.text) {
                Some(p) => split_args(p)?.iter().map(|x| letter(&x.text)).collect(),
                None => Some(vec![letter(&a.text)?]),
            })
            .collect(),
    }
}

/// 見出しつきの表 `@optable(見出しの行; 行; …)`。画面は `array` の表を、左上の欄を除いて送る。
/// 行が 1 つで見出しが 2 つ以上、または見出しが 1 つなら、1 つの引数の演算
fn optable(name: &str, right: &str) -> Option<OpTable> {
    let inner = parens(right.trim().strip_prefix("@optable")?.trim())?;
    let rows: Vec<Vec<String>> = split_outside(inner, ';')?.iter().map(|r| split_args(&r.text).map(|v| v.into_iter().map(|a| a.text).collect())).collect::<Option<_>>()?;
    let (head, body) = rows.split_first()?;
    let mut t = OpTable { name: name.into(), ..OpTable::default() };
    if head.len() == 1 && body.iter().all(|r| r.len() == 2) {
        // 縦に並べた 1 つの引数の表
        t.cols = body.iter().map(|r| r[0].clone()).collect();
        t.cells = vec![body.iter().map(|r| r[1].clone()).collect()];
    } else if let [one] = body {
        t.cols = head.clone();
        t.cells = vec![one.get(1..)?.to_vec()];
    } else {
        t.cols = head.clone();
        t.rows = body.iter().map(|r| r.first().cloned()).collect::<Option<_>>()?;
        t.cells = body.iter().map(|r| r[1..].to_vec()).collect();
    }
    Some(t)
}
