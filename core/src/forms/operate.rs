//! 形式に働く演算（文書 39 の WF1・WF2・WF4）: 点での値 $\omega_p(v)$・引き戻し $F^*\alpha$・挿入 $\iota_X\alpha$（$i_X\alpha$・$X\lrcorner\alpha$ も）と、
//! 左に書く演算の見分け（リー微分・星・余微分・ラプラス。計算は [`super::lie`]・[`super::metric`]）。
//!
//! - 引き戻しは、係数の座標に写像の成分を**同時に**入れ、$dx_i$ を $dF_i=\sum_j\frac{\partial F_i}{\partial u_j}du_j$ に替えて ∧ を取る
//!   （小行列式。$F(u,v)=(v,u)$ でも文字が混ざらない）
//! - ベクトル・写像・範囲の「k 番目の成分」と座標の対応は、形式に出る文字から決める（[`Book::ambient`]）。決まらなければ断る
//! - 星 ⋆・`*` は、左に掛ける相手が無いか、右だけが形式のとき。`2*dx` は今までどおり積。δ・$i_X$ は、右に形式があるとき（$\delta(x)$・虚数単位と分ける）
//! - 記号の見分けは、作用する相手で: `F^*` は、F が写像（引数のある行・合成 $G\circ F$）で右に式があるときだけ。行列 A の `A^*` は今までどおり

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::algebra::{Coord, Form};
use super::read::{glue, Book, Text, DEEP};
use crate::exact::vanish;
use crate::functions::Func;
use crate::parser::Tok;

/// 写像 `F(u,v)=(…)`
#[derive(Debug, Clone)]
pub(super) struct Map {
    pub args: Vec<String>,
    pub comps: Vec<String>,
    /// 行の終わりに書いた、引数の範囲の条件
    pub conds: Vec<String>,
}

/// ベクトル（成分の文）。ベクトル場 `X(x,y)=(…)` なら、引数の名前も
#[derive(Debug, Clone)]
pub(super) struct Vector {
    pub comps: Vec<String>,
    pub args: Option<Vec<String>>,
    /// 決めていない `e_2`（成分の数の決まらない基本ベクトル）
    pub basis: bool,
}

/// 形式の後ろに書いた点とベクトル
pub(super) struct Application {
    point: Option<Vector>,
    pub vectors: Option<Vec<Vector>>,
    pub end: usize,
}

impl Application {
    /// 書いてある点
    pub(super) fn place(&self) -> Option<&Vector> {
        self.point.as_ref()
    }
}

/// 形式の左に書く演算
pub(super) enum Operator {
    Pull(Map),
    Insert(Vector),
    Lie(Vector),
    /// 計量の名前（$\star_g$ の g）
    Star(Option<String>),
    Codifferential,
    Laplace,
}

/// WF4 の記号のある文か（早く帰るための目安）
pub(super) fn hinted(text: &str) -> bool {
    text.contains(['⋆', '⌟', '♭', '♯', '∗', '⊛', '[']) || ["cal_L", "{delta}", "dirac", "@fdiff(", "vol", "{iota}", "i_", "@dot(", "@norm(", "@lpnorm("].iter().any(|w| text.contains(w))
}

/// 字句 `at` から `^(♭)`・`^♭` か、計量の名前つきの `^(♭_(h))` が続くなら、その終わり
pub(super) fn raised(t: &Text, at: usize, mark: char) -> Option<usize> {
    match (t.tok(at)?, t.tok(at + 1)?) {
        (Tok::Caret, Tok::LParen) if t.tok(at + 2) == Some(&Tok::Sym(mark)) => {
            let end = subscript(t, at + 3).map_or(at + 3, |s| s.1);
            (t.tok(end) == Some(&Tok::RParen)).then_some(end + 1)
        }
        (Tok::Caret, Tok::Sym(c)) if *c == mark => Some(at + 2),
        _ => None,
    }
}

/// 字句 `at` から続く、計量の名前の添字 `_(h)` と、その終わり
pub(super) fn subscript(t: &Text, at: usize) -> Option<(String, usize)> {
    match (t.tok(at)?, t.tok(at + 1)?, t.var(at + 2), t.tok(at + 3)?) {
        (Tok::Sub, Tok::LParen, Some(g), Tok::RParen) => Some((g.to_string(), at + 4)),
        _ => None,
    }
}

/// `^(♭_(h))`・`^(♯_(h))`（字句 `at` の ^ から）の h
pub(super) fn raised_name(t: &Text, at: usize) -> Option<String> {
    subscript(t, at + 3).filter(|_| t.tok(at + 1) == Some(&Tok::LParen)).map(|s| s.0)
}

impl Book<'_> {
    // ---- 写像とベクトル ----

    /// 引数のある行 `F(u,v)=(…)` か、合成だけの行 `H=G∘F` の写像
    pub(super) fn map(&self, name: &str, depth: usize) -> Option<Map> {
        let (args, right) = self.sides(name).filter(|_| depth < DEEP)?;
        if args.is_empty() {
            let t = Text::read(right).filter(|t| t.toks.iter().any(|t| t.tok == Tok::Compose))?;
            return self.map_in(&t, 0, t.toks.len(), depth + 1);
        }
        let mut parts = crate::views::split_args(right)?.into_iter().map(|a| a.text);
        let first = parts.next()?;
        let conds: Vec<String> = parts.collect();
        let t = Text::read(&first)?;
        let n = t.toks.len();
        // 範囲を書いた写像の行 γ(t)=(cos t, sin t), 0 ≤ t ≤ π
        if first.contains("@cases(") && t.tok(0) == Some(&Tok::LParen) && t.close(0) == Some(n - 1) {
            let comps: Vec<String> = t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| t.slice(a, b)).collect();
            let (comps, own) = super::chains::parted(&comps)?;
            return Some(Map { args: args.into_iter().map(String::from).collect(), comps, conds: [conds, own].concat() });
        }
        if t.toks.iter().any(|t| matches!(t.tok, Tok::LMat | Tok::LBracket | Tok::Rel(_) | Tok::Sym(_))) || conds.iter().any(|c| !c.contains(['<', '>', '≤', '≥', '∈'])) {
            return None;
        }
        let comps = match t.tok(0) {
            Some(Tok::LParen) if t.close(0) == Some(n - 1) => t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| t.slice(a, b)).collect(),
            _ => vec![first],
        };
        comps.iter().all(|c| !c.is_empty()).then(|| Map { args: args.into_iter().map(String::from).collect(), comps, conds })
    }

    /// 字句 a..b の写像 `F`・`(G∘F)`
    fn map_in(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Map> {
        if t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
            return self.map_in(t, a + 1, b - 1, depth);
        }
        let mut parts = t.split(a, b, &Tok::Compose).into_iter().rev();
        let one = |(p, q): (usize, usize)| if q == p + 1 { self.map(t.var(p)?, depth) } else if t.tok(p) == Some(&Tok::LParen) { self.map_in(t, p, q, depth) } else { None };
        let mut inner = one(parts.next()?)?;
        for p in parts {
            let outer = one(p)?;
            if outer.args.len() != inner.comps.len() {
                return None;
            }
            let put: BTreeMap<String, String> = outer.args.iter().cloned().zip(inner.comps.iter().cloned()).collect_tree();
            let comps = outer.comps.iter().map(|c| self.substitute(c, &put).ok()).collect::<Option<Vec<_>>>()?;
            inner = Map { comps, ..inner };
        }
        Some(inner)
    }

    /// 字句 a..b がベクトルなら、その成分。`(1,2)`・行で決めた名前・ベクトル場・`2v-w`・`(u+v)/2`
    pub(super) fn arrow(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        if a >= b || depth >= DEEP {
            return None;
        }
        let mut out: Option<Vector> = None;
        for (minus, p, q) in t.terms(a, b) {
            let mut v = self.multiple(t, p, q, depth)?;
            if minus {
                v.comps.iter_mut().for_each(|c| *c = format!("-({c})"));
            }
            out = Some(match out {
                None => v,
                Some(o) => {
                    if o.comps.len() != v.comps.len() || o.basis || v.basis || o.args.is_some() && v.args.is_some() && o.args != v.args {
                        return None;
                    }
                    Vector { comps: o.comps.iter().zip(&v.comps).map(|(a, b)| format!("({a})+({b})")).collect(), args: o.args.or(v.args), basis: false }
                }
            });
        }
        out
    }

    /// ベクトル 1 つと数の積
    fn multiple(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        let mut found: Option<(usize, usize, Vector)> = None;
        let mut k = a;
        while k < b {
            // α(X) は数
            if let Some(end) = self.applies(t, k, b, depth) {
                k = end;
                continue;
            }
            // [X,Y]・(df)^♯・𝓛_X Y・∇f
            if let Some((end, v)) = self.made(t, k, b, depth) {
                if found.is_some() || k > a && matches!(t.tok(k - 1), Some(Tok::Caret | Tok::Slash)) {
                    return None;
                }
                found = Some((k, end, v));
                k = end;
                continue;
            }
            let end = match t.tok(k)? {
                Tok::LParen => t.close(k).filter(|e| *e < b)? + 1,
                _ if matches!(t.tok(k + 1), Some(Tok::LParen)) && !matches!(t.tok(k)?, Tok::Star | Tok::Slash | Tok::Num(_)) => {
                    // 呼び出し X(1,2)・sin(x)。`a(…)` の a が数なら積
                    let call = matches!(t.tok(k)?, Tok::Func(_) | Tok::Op(_)) || t.var(k).is_some_and(|v| self.sides(v).is_some_and(|s| !s.0.is_empty()));
                    if call { t.close(k + 1).filter(|e| *e < b)? + 1 } else { k + 1 }
                }
                Tok::LMat => t.close(k).filter(|e| *e < b)? + 1,
                Tok::Rel(_) | Tok::Comma | Tok::Sym(_) | Tok::LBracket | Tok::RParen | Tok::Op(_) | Tok::Compose => return None,
                _ => k + 1,
            };
            let before = k.checked_sub(1).filter(|j| *j >= a).and_then(|j| t.tok(j));
            let factor = !matches!(before, Some(Tok::Caret | Tok::Slash | Tok::Func(_) | Tok::Sub));
            if let Some(v) = self.atom(t, k, end, depth).filter(|_| factor) {
                if found.is_some() || t.tok(end) == Some(&Tok::Caret) && end < b {
                    return None;
                }
                found = Some((k, end, v));
            }
            k = end;
        }
        let (p, q, mut v) = found?;
        let head = self.coefficient(t, a, p);
        let head = head.trim_end_matches(['*', ' ', '·']);
        let tail = self.coefficient(t, q, b);
        if head.is_empty() && tail.is_empty() {
            return Some(v);
        }
        for c in &mut v.comps {
            let left = if head.is_empty() { format!("({c})") } else { format!("({head})*({c})") };
            *c = match tail.trim_start().strip_prefix(['*', '·']) {
                Some(rest) => format!("{left}*{rest}"),
                None if tail.is_empty() || tail.starts_with('/') => format!("{left}{tail}"),
                None => format!("{left}*{tail}"),
            };
        }
        Some(v)
    }

    /// ベクトル 1 つ: 組・名前・ベクトル場とその点での値
    fn atom(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        // 縦に書いたベクトル ⟦5;-2⟧（横の ⟦5,-2⟧ も）
        if t.tok(a) == Some(&Tok::LMat) {
            let rows = t.split(a + 1, b - 1, &Tok::Semi);
            let cells = if rows.len() > 1 { rows } else { t.split(a + 1, b - 1, &Tok::Comma) };
            let single = cells.len() > 1 && cells.iter().all(|(p, q)| p < q && t.outside(*p, *q, |k| t.toks[k].tok == Tok::Comma).is_empty());
            return single.then(|| Vector { comps: cells.iter().map(|(p, q)| self.coefficient(t, *p, *q)).collect(), args: None, basis: false });
        }
        if t.tok(a) == Some(&Tok::LParen) {
            let parts = t.split(a + 1, b - 1, &Tok::Comma);
            if parts.len() < 2 {
                return self.arrow(t, a + 1, b - 1, depth + 1);
            }
            // 成分が組なら、点の並び
            let comps: Vec<String> = parts.iter().map(|(p, q)| self.coefficient(t, *p, *q)).collect();
            let flat = parts.iter().all(|(p, q)| p < q && self.arrow(t, *p, *q, depth + 1).is_none());
            return flat.then_some(Vector { comps, args: None, basis: false });
        }
        let name = t.var(a)?;
        if self.params.contains_key(name) {
            return None;
        }
        let Some((args, right)) = self.sides(name) else {
            // 点の行 P(2,1) と、決めていない基本ベクトル e_1
            let head = format!("{}(", crate::views::written(name));
            let point = self.lines.iter().find_map(|l| l.trim().strip_prefix(head.as_str())?.strip_suffix(')').filter(|_| !l.contains('=')));
            if let Some(inner) = point {
                let comps: Vec<String> = crate::views::split_args(inner)?.into_iter().map(|a| a.text).collect();
                return (b == a + 1 && comps.len() > 1).then_some(Vector { comps, args: None, basis: false });
            }
            let k: usize = name.strip_prefix('e')?.parse().ok().filter(|k| (1..=32).contains(k))?;
            return (b == a + 1).then(|| Vector { comps: (1..=k).map(|j| if j == k { "1".into() } else { "0".into() }).collect(), args: None, basis: true });
        };
        if args.is_empty() {
            let r = Text::read(super::lie::unset(right)).filter(|_| b == a + 1)?;
            return self.arrow(&r, 0, r.toks.len(), depth + 1);
        }
        let map = self.map(name, depth + 1).filter(|m| m.comps.len() > 1)?;
        if b == a + 1 {
            // ベクトル場の名前だけ（引数と成分の数が同じもの）
            return (map.args.len() == map.comps.len()).then_some(Vector { comps: map.comps, args: Some(map.args), basis: false });
        }
        let given = t.split(a + 2, b - 1, &Tok::Comma);
        if given.len() != map.args.len() {
            return None;
        }
        let put: BTreeMap<String, String> = map.args.iter().cloned().zip(given.iter().map(|(p, q)| self.coefficient(t, *p, *q))).collect_tree();
        let comps = map.comps.iter().map(|c| self.substitute(c, &put).ok()).collect::<Option<_>>()?;
        Some(Vector { comps, args: None, basis: false })
    }

    /// 形式 `f` の座標の上の成分。ベクトル場の引数が f の座標を全部含めばその座標、ほかは座標の名前に替える
    pub(super) fn along(&self, v: &Vector, f: &Form) -> Result<BTreeMap<Coord, String>, String> {
        let n = v.comps.len();
        let own = v.names(self);
        let names = if v.basis {
            (n..n + 8).find_map(|n| self.ambient(f, n).ok()).ok_or("基本ベクトルの成分と座標の対応が決まりません（成分を (1, 0) のように書いてください）")?
        } else if v.args.is_some() && own.len() == n && self.used(f).iter().all(|c| own.contains(c)) {
            own
        } else {
            self.ambient(f, n)?
        };
        self.along_names(v, &names)
    }

    // ---- 座標の対応 ----

    /// 形式に出る座標（組と係数の文字）
    pub(super) fn used(&self, f: &Form) -> BTreeSet<Coord> {
        let mut out = f.coords();
        f.terms.values().for_each(|c| out.extend(self.letters(c, 0)));
        out
    }

    /// n 個の成分に当たる座標の並び。形式に出る文字を全部含む、ふつうの並び（x, y, z, w・x_1, …, x_n・r, θ, z・q, p など）
    pub(super) fn ambient(&self, f: &Form, n: usize) -> Result<Vec<Coord>, String> {
        self.ambient_of(&self.used(f), n)
    }

    pub(super) fn ambient_of(&self, used: &BTreeSet<Coord>, n: usize) -> Result<Vec<Coord>, String> {
        let list = |names: &[&str]| names.iter().map(|n| Coord::named(n)).collect::<Vec<_>>();
        let numbered = |stem: &str, n: usize| (1..=n).map(|k| Coord::named(&format!("{stem}{k}"))).collect::<Vec<_>>();
        let mut families: Vec<Vec<Coord>> = Vec::new();
        if n <= 4 {
            families.push(list(&["x", "y", "z", "w"][..n]));
        }
        families.push(numbered("x", n));
        // 文字 1 種類の番号つき y_1, …, y_n
        if let Some((stem, _)) = used.first().and_then(Coord::numbered) {
            families.push(numbered(stem, n));
        }
        if n % 2 == 0 {
            families.push([numbered("q", n / 2), numbered("p", n / 2)].concat());
        }
        let common: &[&[&str]] = &[&["q", "p"], &["u", "v"], &["s", "t"], &["r", "theta"], &["u", "v", "w"], &["r", "theta", "z"], &["r", "theta", "phi"], &["r", "phi", "theta"], &["t", "x", "y", "z"], &["t"], &["r"], &["s"], &["u"], &["theta"]];
        families.extend(common.iter().filter(|c| c.len() == n).map(|c| list(c)));
        // 成分 1 つなら、書いた文字がその成分（z = G(x, y) の G^*dz）。書いた文字がちょうど n 個（t, x など）。(x, z) のように、途中の座標が抜けた組は、写像の成分がどれに当たるか決まらない
        let skipped = used.iter().all(|c| matches!(c.name().as_str(), "x" | "y" | "z" | "w")) || used.iter().all(|c| c.numbered().is_some());
        if used.len() == n && (n == 1 || !skipped) {
            families.push(used.iter().cloned().collect());
        }
        // 複素の形式: 複素数ごとに実部・虚部を並べた x₁, y₁, x₂, y₂（ℂⁿ の向き）
        if n % 2 == 0 {
            families.extend(self.paired(used).filter(|v| v.len() == n));
        }
        families.into_iter().find(|names| used.iter().all(|c| names.contains(c))).ok_or_else(|| {
            let shown: Vec<String> = used.iter().map(|c| crate::expand::screen_name(&c.name())).collect();
            format!("{n} 個の成分と、形式の座標（{}）の対応が決まりません", shown.join(", "))
        })
    }

    /// 座標などの文字に、式を同時に入れた文
    pub(super) fn substitute(&self, text: &str, put: &BTreeMap<String, String>) -> Result<String, String> {
        self.replace(text, put, 0)
    }

    fn replace(&self, text: &str, put: &BTreeMap<String, String>, depth: usize) -> Result<String, String> {
        if depth >= DEEP {
            return Err("定義が、自分自身を使っています".into());
        }
        let t = Text::read(text).ok_or_else(|| format!("式 {text} を読めません"))?;
        // 導関数・積分などの命令があれば、束縛の文字と混ざらないように、式の木の上で入れる
        if t.toks.iter().any(|t| matches!(t.tok, Tok::Op(_) | Tok::Prime)) {
            return self.replace_term(text, put);
        }
        let mut out = String::new();
        for k in 0..t.toks.len() {
            let name = t.var(k);
            if let Some(new) = name.and_then(|v| put.get(v)).filter(|_| t.tok(k + 1) != Some(&Tok::LParen) || self.sides(name.unwrap_or_default()).is_none_or(|s| s.0.is_empty())) {
                glue(&mut out, &format!("({new})"));
                continue;
            }
            match name.filter(|_| t.tok(k + 1) != Some(&Tok::LParen)).and_then(|v| self.sides(v)) {
                // 引数を書かない関数の名前 f は f(x,y)
                Some((args, _)) if !args.is_empty() => {
                    let args: Vec<String> = args.iter().map(|a| put.get(&crate::views::unwritten(a)).cloned().unwrap_or_else(|| a.to_string())).collect();
                    glue(&mut out, &format!("{}({})", t.slice(k, k + 1), args.join(",")));
                }
                // 座標の入った名前 c=x^2+y^2 は、右辺を開く
                Some((_, right)) if Text::read(right).is_some_and(|r| (0..r.toks.len()).any(|j| r.var(j).is_some_and(|v| put.contains_key(v) || self.sides(v).is_some()))) => {
                    glue(&mut out, &format!("({})", self.replace(right, put, depth + 1)?));
                }
                _ => glue(&mut out, &t.slice(k, k + 1)),
            }
        }
        Ok(out.trim().to_string())
    }

    fn replace_term(&self, text: &str, put: &BTreeMap<String, String>) -> Result<String, String> {
        let (mut term, assume) = self.term(text)?;
        let marks: Vec<String> = (0..put.len()).map(|k| format!("#f{k}")).collect();
        let change = |t: &crate::exact::term::Term, v: &str, e: &crate::exact::term::Term| crate::exact::diff::subst_checked(t, v, e).map_err(|_| format!("式 {text} の {v} に式を入れられません"));
        for (v, m) in put.keys().zip(&marks) {
            term = change(&term, v, &crate::exact::term::Term::Sym(m.clone()))?;
        }
        for (e, m) in put.values().zip(&marks) {
            term = change(&term, m, &self.term(e)?.0)?;
        }
        engine_text(&super::metric::simple(&term, &assume)).ok_or_else(|| format!("式 {text} に文字を入れた式を書けません"))
    }

    /// 係数の文を、座標と決めていない 1 文字を文字のまま残した式に
    pub(crate) fn term(&self, text: &str) -> Result<(crate::exact::term::Term, crate::exact::assume::Assumptions), String> {
        let jets = self.jets(text)?;
        let text = jets.as_deref().unwrap_or(text);
        let mut free: Vec<String> = Vec::new();
        self.free_names(text, 0, &mut free);
        let text = self.valued(text, &crate::expand::current_defs(), 0);
        vanish::term_with(&text, self.params, &free)
    }

    /// 数を決めただけの行 c=5 は、計算エンジンの定義の表に入らない（画面ではスライダーになる）ので、値の文に替える
    fn valued(&self, text: &str, defs: &crate::expand::Defs, depth: usize) -> String {
        let Some(t) = Text::read(text).filter(|_| depth < DEEP) else { return text.to_string() };
        let value = |k: usize| t.var(k).filter(|v| defs.get(v).is_none() && !self.params.contains_key(*v)).and_then(|v| self.sides(v)).filter(|(a, _)| a.is_empty()).map(|s| s.1);
        if !(0..t.toks.len()).any(|k| value(k).is_some()) {
            return text.to_string();
        }
        let mut out = String::new();
        for k in 0..t.toks.len() {
            match value(k) {
                Some(right) => glue(&mut out, &format!("({})", self.valued(right, defs, depth + 1))),
                None => glue(&mut out, &t.slice(k, k + 1)),
            }
        }
        out.trim().to_string()
    }

    /// 文に出る、決めていない名前（座標と、定数と見る文字）。名前の行の右辺の中も
    fn free_names(&self, text: &str, depth: usize, out: &mut Vec<String>) {
        let Some(t) = Text::read(text).filter(|_| depth < DEEP) else { return };
        for v in (0..t.toks.len()).filter_map(|k| t.var(k)) {
            match self.sides(v) {
                Some((args, right)) if args.is_empty() => self.free_names(right, depth + 1, out),
                Some(_) => {}
                None if self.params.contains_key(v) || out.iter().any(|o| o == v) => {}
                None => out.push(v.to_string()),
            }
        }
    }

    /// 決めていない、座標でもない文字（定数と読んだもの）
    pub(crate) fn constants(&self, text: &str) -> Vec<String> {
        let mut free = Vec::new();
        self.free_names(text, 0, &mut free);
        free.retain(|v| !super::unknown::is_jet(v) && !self.is_unknown(v) && v != "d" && v != "∗" && !v.starts_with("iota") && v != "cal_L" && v != "delta" && self.coord(v).is_none());
        free
    }

    /// 整理した係数（0 の項は除く）。式のまま計算できない係数は、文のまま
    pub(super) fn tidy(&self, f: Form) -> Form {
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in f.terms {
            match self.term(&c).ok().map(|(t, a)| {
                self.note_poles(&t);
                super::metric::simple(&t, &a)
            }) {
                Some(t) if t.is_zero() => {}
                Some(t) => {
                    out.terms.insert(key, engine_text(&t).unwrap_or(c));
                }
                None => {
                    out.terms.insert(key, c);
                }
            }
        }
        out
    }

    // ---- 点とベクトルを入れる ----

    /// 字句 `at` から始まる、点 `_(p)` とベクトルの組 `(v,w)`
    pub(super) fn application(&self, t: &Text, at: usize, b: usize) -> Option<Application> {
        let mut end = at;
        let mut point = None;
        if t.tok(at) == Some(&Tok::Sub) && t.tok(at + 1) == Some(&Tok::LParen) {
            let close = t.close(at + 1).filter(|e| *e < b)?;
            let v = self.arrow(t, at + 2, close, 0).filter(|v| v.args.is_none());
            // 座標が 1 つの形式の点 ω_(3)
            point = Some(v.unwrap_or_else(|| Vector { comps: vec![self.coefficient(t, at + 2, close)], args: None, basis: false }));
            end = close + 1;
        }
        let vectors = (t.tok(end) == Some(&Tok::LParen) && end < b).then(|| {
            let close = t.close(end).filter(|e| *e < b)?;
            let vs = t.split(end + 1, close, &Tok::Comma).into_iter().map(|(p, q)| self.arrow(t, p, q, 0)).collect::<Option<Vec<_>>>()?;
            Some((vs, close + 1))
        });
        // dx⟦5;-2⟧: 括弧の無い縦のベクトル 1 本
        let column = || {
            let close = t.close(end).filter(|e| t.tok(end) == Some(&Tok::LMat) && *e < b)?;
            Some((vec![self.arrow(t, end, close + 1, 0)?], close + 1))
        };
        match vectors.flatten().or_else(column) {
            Some((vs, end)) => Some(Application { point, vectors: Some(vs), end }),
            None => point.is_some().then_some(Application { point, vectors: None, end }),
        }
    }

    /// ベクトルを入れた形式（[`Book::applies`] が見つけたもの）の値の文
    pub(super) fn evaluation(&self, t: &Text, k: usize, b: usize, depth: usize) -> Result<String, String> {
        let end = self.primary(t, k, b, depth).ok_or("微分形式の式を読めません")?;
        let app = self.application(t, end, b).ok_or("ベクトルを読めません")?;
        let f = self.sum(t, k, end, depth)?;
        let vectors = app.vectors.unwrap_or_default();
        // 成分と座標の対応は、点を入れる前の形式の文字で決める
        let mut parts = vectors.iter().map(|v| self.along(v, &f)).collect::<Result<Vec<_>, _>>()?;
        let mut f = f;
        if let Some(p) = &app.point {
            let put = self.place(p, &f)?;
            f = self.at(&f, &put)?;
            for v in &mut parts {
                for c in v.values_mut() {
                    *c = self.substitute(c, &put)?;
                }
            }
        }
        Ok(format!("({})", f.applied(&parts)?))
    }

    fn place(&self, p: &Vector, f: &Form) -> Result<BTreeMap<String, String>, String> {
        Ok(self.along(p, f)?.into_iter().map(|(k, c)| (k.name(), c)).collect_tree())
    }

    fn at(&self, f: &Form, put: &BTreeMap<String, String>) -> Result<Form, String> {
        let terms = f.terms.iter().map(|(k, c)| Ok((k.clone(), self.substitute(c, put)?))).collect::<Result<_, String>>()?;
        Ok(Form { terms, ..f.clone() })
    }

    /// 形式の後ろの点 `ω_(p)` を係数に入れる（ベクトルを書いていないとき）
    pub(super) fn pointed(&self, t: &Text, end: usize, b: usize, f: Form) -> Result<(Form, usize), String> {
        match self.application(t, end, b) {
            Some(Application { point: Some(p), vectors: None, end }) => {
                let put = self.place(&p, &f)?;
                Ok((self.at(&f, &put)?, end))
            }
            _ => {
                // ω(0,3) は、点の組でなくベクトルの並びに見える
                if t.tok(end) == Some(&Tok::LParen) && t.close(end).is_some_and(|e| e < b && t.split(end + 1, e, &Tok::Comma).len() > 1) {
                    return Err("形式に入れるベクトルは、ω((0, 3)) のように、成分を括弧でくくって書いてください".into());
                }
                Ok((f, end))
            }
        }
    }

    // ---- 演算 ----

    /// 字句 k から演算 `F^(∗)`・`(G∘F)^(∗)`・`{iota}_(X)`・`{cal_L}_(X)`・`⋆` などが始まり、後ろに働く相手があれば、相手の始まり
    pub(super) fn operator_end(&self, t: &Text, k: usize, b: usize) -> Option<usize> {
        self.operator(t, k, b).map(|o| o.1)
    }

    /// 演算の相手が書いてあるか
    fn follows(&self, t: &Text, next: usize, b: usize) -> bool {
        next < b && !matches!(t.tok(next), None | Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::RParen | Tok::RBracket | Tok::Comma | Tok::Rel(_))) && !matches!(t.tok(next), Some(Tok::Sym(c)) if *c != '⋆')
    }

    /// 字句 a からの積（次の ∧・+ の前まで）が、微分形式か
    fn formal_product(&self, t: &Text, a: usize, b: usize) -> bool {
        let stop = |k: usize| k > a && matches!(t.toks[k].tok, Tok::Sym('∧' | '⊗') | Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma) && !matches!(t.toks[k - 1].tok, Tok::Star | Tok::Slash | Tok::Caret);
        let end = t.outside(a, b, stop).first().copied().unwrap_or(b);
        // 囲む括弧の終わりを越えない
        let mut depth = 0;
        let close = (a..end).find(|k| {
            depth += super::read::step(&t.toks[*k].tok);
            depth < 0
        });
        self.formal_in(t, a, close.unwrap_or(end), 0)
    }

    /// 字句 k のすぐ左が、微分形式の終わりか
    fn formal_before(&self, t: &Text, k: usize) -> bool {
        let Some(j) = k.checked_sub(1) else { return false };
        match t.tok(j) {
            Some(Tok::RParen) => {
                let open = (0..j).rev().find(|o| t.tok(*o) == Some(&Tok::LParen) && t.close(*o) == Some(j));
                open.is_some_and(|o| self.formal_in(t, o + 1, j, 0) || o > 0 && self.formal_before(t, o - 1) && matches!(t.tok(o - 1), Some(Tok::Caret | Tok::Sub)))
            }
            Some(Tok::Var(v)) => self.named(v, 0).is_some() || j > 0 && t.var(j - 1) == Some("d") && self.differential(t, j - 1, k, 0).is_some(),
            _ => false,
        }
    }

    /// 字句 k の ⋆・`*`・`⊛` が星か。その計量の名前と、相手の始まり
    fn star_head(&self, t: &Text, k: usize, b: usize) -> Option<(Option<String>, usize)> {
        let sign = matches!(t.tok(k)?, Tok::Sym('⋆'));
        if !sign && !matches!(t.tok(k)?, Tok::Star | Tok::Ast) {
            return None;
        }
        // ⋆_(g)
        let (name, next) = match (t.tok(k + 1), t.var(k + 3), t.tok(k + 4)) {
            (Some(Tok::Sub), Some(g), Some(Tok::RParen)) => (Some(g.to_string()), k + 5),
            _ => (None, k + 1),
        };
        if !self.follows(t, next, b) {
            return None;
        }
        let first = k == 0 || matches!(t.tok(k - 1), Some(Tok::LParen | Tok::LBracket | Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Sym('∧' | '⊗' | '⋆' | '⌟'))) || t.var(k - 1) == Some("d") && self.free();
        let yes = if sign { first || self.formal_product(t, next, b) && !self.formal_before(t, k) } else { first && self.formal_product(t, next, b) };
        yes.then_some((name, next))
    }

    /// 文に微分形式の星があるか（代数の道が ⋆ を積に替える前に見る）
    pub(super) fn has_star(&self, text: &str) -> bool {
        Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| t.tok(k) == Some(&Tok::Sym('⋆')) && self.star_head(&t, k, t.toks.len()).is_some()))
    }

    pub(super) fn operator(&self, t: &Text, k: usize, b: usize) -> Option<(Operator, usize)> {
        let unset = |v: &str| !self.params.contains_key(v) && self.sides(v).is_none();
        let name_vector = |name: &str| {
            let r = Text::read(&crate::views::written(name))?;
            self.arrow(&r, 0, r.toks.len(), 0)
        };
        let (op, next) = match t.tok(k)? {
            Tok::Sym('⋆') | Tok::Star | Tok::Ast => {
                let (name, next) = self.star_head(t, k, b)?;
                (Operator::Star(name), next)
            }
            Tok::Var(v) if v.starts_with("iota") && unset(v) => match v.strip_prefix("iota_") {
                Some(name) => (Operator::Insert(name_vector(name)?), k + 1),
                None if v == "iota" && t.tok(k + 1) == Some(&Tok::Sub) && t.tok(k + 2) == Some(&Tok::LParen) => {
                    let close = t.close(k + 2)?;
                    (Operator::Insert(self.arrow(t, k + 3, close, 0)?), close + 1)
                }
                None => return None,
            },
            // i_X α（右が形式のとき。虚数単位・番号の i と分ける）
            Tok::Var(v) if v.starts_with("i_") && unset(v) => (Operator::Insert(name_vector(&v[2..])?), k + 1),
            Tok::Var(v) if v == "cal_L" => {
                let (x, next) = self.lie_head(t, k)?;
                // 𝓛_X Y はベクトル場
                if !self.follows(t, next, b) || !self.formal_product(t, next, b) && self.arrow(t, next, b, 0).is_some() {
                    return None;
                }
                (Operator::Lie(x), next)
            }
            Tok::Var(v) if v == "delta" && unset(v) && (self.formal_product(t, k + 1, b) || k > 0 && t.var(k - 1) == Some("d") && self.function(t, k + 1)) => (Operator::Codifferential, k + 1),
            // δ(…) は、括弧の中が形式のとき（ディラックの δ(x) と分ける）
            Tok::Func(Func::Dirac) if t.tok(k + 1) == Some(&Tok::LParen) && t.close(k + 1).is_some_and(|e| e < b && self.formal_in(t, k + 2, e, 0)) => (Operator::Codifferential, k + 1),
            // Δ_H α・Δ_H f（H を幅でなく、名前と読む。差分 Δ_x f は、x が座標）
            Tok::Op(o) if o == "fdiff" && t.var(k + 2) == Some("H") && t.tok(k + 3) == Some(&Tok::RParen) && unset("H") => {
                let next = k + 4;
                let over = t.var(next).and_then(|f| self.sides(f)).is_some_and(|(a, _)| a.contains(&"H")) || (next..b).any(|j| t.var(j) == Some("H"));
                if over {
                    return None;
                }
                (Operator::Laplace, next)
            }
            // X⌟α
            _ if self.hook(t, k, b).is_some() => {
                let end = self.hook(t, k, b)?;
                (Operator::Insert(self.arrow(t, k, end, 0)?), end + 1)
            }
            Tok::Var(_) => {
                let next = starred(t, k + 1)?;
                (Operator::Pull(self.map_in(t, k, k + 1, 0)?), next)
            }
            Tok::LParen => {
                let end = t.close(k)? + 1;
                let next = starred(t, end)?;
                (Operator::Pull(self.map_in(t, k, end, 0)?), next)
            }
            _ => return None,
        };
        self.follows(t, next, b).then_some((op, next))
    }

    /// 字句 k からのベクトル 1 つのすぐ後ろが ⌟ なら、その字句
    fn hook(&self, t: &Text, k: usize, b: usize) -> Option<usize> {
        let end = match t.tok(k)? {
            Tok::LParen | Tok::LMat => t.close(k)? + 1,
            Tok::Var(_) if t.tok(k + 1) == Some(&Tok::LParen) => t.close(k + 1)? + 1,
            Tok::Var(_) => k + 1,
            _ => return None,
        };
        (end < b && t.tok(end) == Some(&Tok::Sym('⌟'))).then_some(end)
    }

    /// 演算の頭か、形式 1 つ（X^♭・⟨α,β⟩・vol）が字句 k から始まるなら、その次の字句と、それだけで形式の式と決まるか
    pub(super) fn head(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<(usize, bool)> {
        if let Some(end) = self.unit(t, k, b, depth) {
            // 数のベクトルの ⟨X,Y⟩ だけなら、今までの内積。計量の名前つきの ⟨X,Y⟩_h は、いつもここで計算する
            let close = if matches!(t.tok(k), Some(Tok::Op(_))) { t.close(k + 1).unwrap_or(end - 1) } else { end - 1 };
            let form = !matches!(t.tok(k), Some(Tok::Op(_))) || close + 1 < end || self.formal_in(t, k + 2, t.outside(k + 2, close, |j| t.toks[j].tok == Tok::Comma).first().copied().unwrap_or(close), depth);
            return Some((end, form));
        }
        let (op, next) = self.operator(t, k, b)?;
        let sure = match op {
            Operator::Insert(_) => false,
            // F^*f: 引数を書かない関数。成分が 2 つ以上なら、式 F^*(x²y) も（1 つなら、共役の f^*(p) かもしれない）
            Operator::Pull(m) => {
                self.function(t, next) || m.comps.len() > 1 && t.tok(next) == Some(&Tok::LParen) && t.close(next).is_some_and(|e| t.outside(next + 1, e, |j| t.toks[j].tok == Tok::Comma).is_empty())
            }
            _ => true,
        };
        Some((next, sure))
    }

    /// 字句 k から始まる、形式 1 つの新しい書き方 X^♭・⟨α,β⟩・‖α‖・vol の終わり
    pub(super) fn unit(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<usize> {
        match t.tok(k)? {
            Tok::Op(o) if matches!(o.as_str(), "dot" | "norm") => {
                let end = t.close(k + 1).filter(|e| *e < b)?;
                let parts = t.split(k + 2, end, &Tok::Comma);
                let name = subscript(t, end + 1).filter(|s| s.1 <= b);
                let vectors = || parts.len() == 2 && parts.iter().all(|(p, q)| self.arrow(t, *p, *q, depth + 1).is_some_and(|v| v.args.is_some() || name.is_some()));
                (parts.iter().all(|(p, q)| self.formal_in(t, *p, *q, depth)) || vectors()).then_some(name.as_ref().map_or(end + 1, |s| s.1))
            }
            // ‖α‖_h: 添字が計量の行の名前で、中が形式のとき（ほかは p ノルム）
            Tok::Op(o) if o == "lpnorm" => {
                let end = t.close(k + 1).filter(|e| *e < b)?;
                self.normed(t, k, end, depth).map(|_| end + 1)
            }
            Tok::Var(v) if v == "vol" && !self.params.contains_key(v) && self.sides(v).is_none() && t.tok(k + 1) != Some(&Tok::LParen) => Some(match t.tok(k + 1) {
                Some(Tok::Sub) => t.close(k + 2).filter(|e| *e < b)? + 1,
                _ => k + 1,
            }),
            Tok::Var(_) | Tok::LParen | Tok::LMat => {
                let close = match t.tok(k)? {
                    Tok::Var(_) if t.tok(k + 1) != Some(&Tok::LParen) => k + 1,
                    Tok::Var(_) => t.close(k + 1)? + 1,
                    _ => t.close(k)? + 1,
                };
                let end = raised(t, close, '♭').filter(|e| *e <= b)?;
                self.arrow(t, k, close, depth + 1).map(|_| end)
            }
            _ => None,
        }
    }

    /// `@lpnorm(α,h)` の、α の範囲と計量の名前 h
    fn normed(&self, t: &Text, k: usize, end: usize, depth: usize) -> Option<((usize, usize), String)> {
        let [a, h] = t.split(k + 2, end, &Tok::Comma)[..] else { return None };
        let name = t.var(h.0).filter(|v| h.1 == h.0 + 1 && !self.params.contains_key(*v) && self.is_metric(v))?;
        self.formal_in(t, a.0, a.1, depth).then(|| (a, name.to_string()))
    }

    /// 字句 k が、引数を書かない関数の名前か
    fn function(&self, t: &Text, k: usize) -> bool {
        t.var(k).filter(|_| t.tok(k + 1) != Some(&Tok::LParen)).and_then(|f| self.sides(f)).is_some_and(|s| !s.0.is_empty())
    }

    /// 極座標の関数 f(r,θ) の `@lap f` が文にあるか（今ある Δ は x, y, z の演算なので、計量から計算する）
    pub(super) fn polar_laplacian(&self, t: &Text) -> bool {
        (0..t.toks.len()).any(|k| self.polar_at(t, k).is_some() && self.function(t, k + 1))
    }

    /// 字句 k が、極座標の関数 f(r,θ) の `@lap f`・`@lap f(1,0)` なら、f の引数の文字
    fn polar_at(&self, t: &Text, k: usize) -> Option<Vec<String>> {
        matches!(t.tok(k), Some(Tok::Op(o)) if o == "lap").then_some(())?;
        let (args, _) = self.sides(t.var(k + 1)?)?;
        let round = |a: &&&str| matches!(Coord::named(&crate::views::unwritten(a)).name().as_str(), "r" | "theta" | "phi");
        (args.len() > 1 && args.contains(&"r") && args.iter().filter(round).count() > 1).then(|| args.iter().map(|a| a.to_string()).collect())
    }

    /// 等式の道に載らない $\Delta f(1,0)$（点での値）・$\Delta f$ だけの行を、計量から計算した式に。x, y, z の演算のまま読むと、
    /// $\partial_r^2+\partial_\theta^2$ の値になる
    pub(super) fn laplacians(&self, source: &str) -> Result<Option<String>, String> {
        let Some(t) = Text::read(source).filter(|_| source.contains("@lap")) else { return Ok(None) };
        let n = t.toks.iter().filter(|x| x.tok != Tok::Eof).count();
        let relation = !t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_) | Tok::Comma)).is_empty();
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..n {
            let Some(args) = self.polar_at(&t, k) else { continue };
            let call = (t.tok(k + 2) == Some(&Tok::LParen)).then(|| t.close(k + 2)).flatten();
            let given: Vec<String> = match call {
                Some(e) => t.split(k + 3, e, &Tok::Comma).into_iter().map(|(p, q)| t.slice(p, q).trim().to_string()).collect(),
                // f のグラフと同じく、引数を画面の座標に
                None if !relation && args.len() <= 3 => ["x", "y", "z"][..args.len()].iter().map(|s| s.to_string()).collect(),
                None => return Ok(None),
            };
            if given.len() != args.len() {
                return Ok(None);
            }
            let same = given.iter().zip(&args).all(|(a, b)| crate::views::unwritten(a) == crate::views::unwritten(b));
            let text = if same {
                // Δf(r,θ) は、引数を書かない Δf と同じ
                format!("@lap {}", t.slice(k + 1, k + 2))
            } else {
                let mut value = self.laplacian(&format!("{}({})", t.slice(k + 1, k + 2).trim(), args.join(",")))?;
                for (i, a) in args.iter().enumerate() {
                    value = crate::exact::diff::subst(&value, &crate::views::unwritten(a), &crate::exact::term::Term::Sym(format!("#{i}")));
                }
                for (i, g) in given.iter().enumerate() {
                    value = crate::exact::diff::subst(&value, &format!("#{i}"), &self.term(g)?.0);
                }
                format!("({})", self.written_term(&value)?)
            };
            glue(&mut out, &t.slice(from, k));
            glue(&mut out, &text);
            from = call.map_or(k + 2, |e| e + 1);
        }
        if from == 0 {
            return Ok(None);
        }
        glue(&mut out, &t.slice(from, n));
        Ok(Some(out.trim().to_string()))
    }

    /// 字句 a〜b の中に、計量の要る $\Delta f$ があるか（括弧でくくった `(Δf)/8` を、係数の文のまま渡さない）
    pub(super) fn curved_laplacian(&self, t: &Text, a: usize, b: usize) -> bool {
        (a..b).any(|k| matches!(t.tok(k), Some(Tok::Op(o)) if o == "lap") && self.operand(t, k + 1, b).is_some_and(|e| self.drifting(t, k + 1, e).iter().any(|c| c.axis().is_none())))
    }

    /// [`Book::unit`] の形式
    pub(super) fn unit_form(&self, t: &Text, k: usize, end: usize, depth: usize) -> Result<Form, String> {
        match t.tok(k) {
            Some(Tok::Op(o)) => {
                let close = t.close(k + 1).ok_or("内積の括弧が閉じていません")?;
                let named = self.normed(t, k, close, depth).filter(|_| o == "lpnorm");
                let name = named.as_ref().map(|n| n.1.clone()).or_else(|| subscript(t, close + 1).filter(|s| s.1 <= end).map(|s| s.0));
                let name = name.as_deref();
                let parts = named.map_or_else(|| t.split(k + 2, close, &Tok::Comma), |n| vec![n.0]);
                let one = |(p, q): (usize, usize)| self.sum(t, p, q, depth);
                let value = match parts[..] {
                    [a] if o == "norm" || o == "lpnorm" => {
                        let f = one(a)?;
                        // 長さ √⟨α,α⟩
                        let square = self.inner(&f, &f, name)?;
                        let real = self.used(&f).iter().map(Coord::name).chain(self.params.keys().cloned()).fold(crate::exact::assume::Assumptions::new(), |a, c| a.with(&c, crate::exact::assume::Props::REAL));
                        crate::exact::assume::refine(&crate::exact::term::pow(square, crate::exact::term::Term::rat(1, 2)), &real)
                    }
                    [a, c] if self.formal_in(t, a.0, a.1, depth) => self.inner(&one(a)?, &one(c)?, name)?,
                    [a, c] => match (self.arrow(t, a.0, a.1, depth + 1), self.arrow(t, c.0, c.1, depth + 1)) {
                        (Some(x), Some(y)) => self.dotted(&x, &y, name)?,
                        _ => return Err("内積の中のベクトルを読めません".into()),
                    },
                    _ => return Err("内積は ⟨α, β⟩ のように、2 つ書いてください".into()),
                };
                Ok(Form::scalar(&self.written_term(&value)?))
            }
            Some(Tok::Var(v)) if v == "vol" => {
                let name = (t.tok(k + 1) == Some(&Tok::Sub)).then(|| t.slice(k + 3, end - 1));
                self.volume(name.as_deref().map(crate::views::unwritten).as_deref())
            }
            _ => {
                let close = (k..end).rev().find(|j| t.tok(*j) == Some(&Tok::Caret)).ok_or("♭ を読めません")?;
                let x = self.arrow(t, k, close, depth + 1).ok_or("♭ の相手のベクトルを読めません")?;
                self.flat(&x, raised_name(t, close).as_deref())
            }
        }
    }

    /// ベクトル場を関数に掛ける $Xf$・$X(f)$・$[X,Y]f$: ベクトル場、関数の式の範囲、その次の字句
    pub(super) fn acting(&self, t: &Text, k: usize, b: usize) -> Option<(Vector, usize, usize, usize)> {
        let (x, next) = match t.tok(k)? {
            Tok::Var(v) if !self.params.contains_key(v) => {
                let m = self.map(v, 0).filter(|m| m.comps.len() > 1 && m.args.len() == m.comps.len())?;
                (Vector { comps: m.comps, args: Some(m.args), basis: false }, k + 1)
            }
            Tok::LBracket => self.made(t, k, b, 0).map(|(e, v)| (v, e)).filter(|(v, _)| v.args.is_some())?,
            _ => return None,
        };
        if next >= b {
            return None;
        }
        // 相手がベクトルなら、内積か点での値
        if t.tok(next) == Some(&Tok::LParen) {
            let end = t.close(next).filter(|e| *e < b && next + 1 < *e)?;
            let one = t.outside(next + 1, end, |j| t.toks[j].tok == Tok::Comma).is_empty() && self.arrow(t, next + 1, end, 0).is_none();
            return one.then_some((x, next + 1, end, end + 1));
        }
        let single = self.function(t, next) && t.tok(next + 1) != Some(&Tok::Prime) && t.var(next).and_then(|f| self.map(f, 0)).is_some_and(|m| m.comps.len() == 1);
        single.then_some((x, next, next + 1, next + 1))
    }

    /// 0 次の因子のうち、係数の文のままでは計算できないもの: 極座標の `@lap f` と、合成だけの `f∘F`。∇ の相手が x, y, z の式でなければ誤り
    pub(super) fn scalar_unit(&self, t: &Text, k: usize, b: usize) -> Result<Option<(usize, String)>, String> {
        if let Some((x, a, c, end)) = self.acting(t, k, b) {
            let f = self.sum(t, a, c, 0)?;
            if f.degree == 0 && !f.mixed {
                let v = self.lie(&x, &f)?;
                return Ok(Some((end, format!("({})", v.terms.values().next().map_or("0", String::as_str)))));
            }
        }
        match t.tok(k) {
            Some(Tok::Op(o)) if matches!(o.as_str(), "lap" | "div" | "rot" | "curl" | "grad") => {
                let Some(end) = self.operand(t, k + 1, b) else { return Ok(None) };
                if o == "lap" && self.drifting(t, k + 1, end).iter().any(|c| c.axis().is_none()) {
                    let value = self.laplacian(&self.coefficient(t, k + 1, end))?;
                    return Ok(Some((end, format!("({})", self.written_term(&value)?))));
                }
                self.square(t, k + 1, end)?;
                Ok(None)
            }
            Some(Tok::Var(f)) if t.tok(k + 1) == Some(&Tok::Compose) => {
                let end = (k + 1..b).step_by(2).take_while(|j| t.tok(*j) == Some(&Tok::Compose) && *j + 1 < b).last().map_or(k + 1, |j| if t.tok(j + 1) == Some(&Tok::LParen) { t.close(j + 1).unwrap_or(j + 1) + 1 } else { j + 2 });
                let single = self.sides(f).is_some_and(|s| !s.0.is_empty());
                // f∘F(1,2) のような点での値は、今までの読み
                if !single || end < b && t.tok(end) == Some(&Tok::LParen) {
                    return Ok(None);
                }
                let Some(m) = self.map_in(t, k, end, 0).filter(|m| m.comps.len() == 1) else { return Ok(None) };
                m.args.iter().for_each(|a| self.declare(&crate::views::unwritten(a)));
                Ok(Some((end, format!("({})", m.comps[0]))))
            }
            _ => Ok(None),
        }
    }

    /// WF4 の演算のある文か（0 次・ベクトルの答えになってもよい）
    pub(super) fn worked(&self, text: &str) -> bool {
        self.hinted(text) && Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| self.head(&t, k, t.toks.len(), 0).is_some_and(|h| h.1 || self.operator_end(&t, k, t.toks.len()).is_some()) || t.tok(k) == Some(&Tok::Sym('♯'))))
    }

    /// 記号か、`F^*`・ι_X のある文か
    pub(super) fn hinted(&self, text: &str) -> bool {
        hinted(text)
    }

    /// 等式の片側が、0 次の式（組・関係・論理でない）か
    pub(super) fn scalar(&self, text: &str) -> bool {
        let Some(t) = Text::read(text) else { return false };
        let n = t.toks.len();
        n > 0 && t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Comma | Tok::Rel(_) | Tok::Sym(_) | Tok::LMat)).is_empty() && self.arrow(&t, 0, n, 0).is_none()
    }

    /// 形式の行の道が、そのまま読む行か（中のベクトルの値だけを先に書き直さない）
    pub(super) fn settled_row(&self, source: &str) -> bool {
        self.metric_row(source).is_some() || self.fields(source).is_some() || self.field(source).is_some() || self.worked(source) && (self.is_form(source) || self.equation(source).is_some() || super::read::definition(source, self).is_some())
    }

    /// 字句 k から始まる演算を、右の積（字句 b まで）に働かせる
    pub(super) fn operate(&self, t: &Text, k: usize, b: usize, depth: usize) -> Result<Form, String> {
        let (op, next) = self.operator(t, k, b).ok_or("微分形式の演算を読めません")?;
        let f = self.product(t, next, b, depth)?;
        // 決めていない名前 1 つ（⋆β）を、定数の関数と読まない
        if let Some(v) = t.var(next).filter(|v| f.degree == 0 && next + 1 == b && self.constants(&crate::views::written(v)).iter().any(|c| c == v)) {
            return Err(format!("{0} が決まっていません（{0} = x dy のような微分形式の行か、関数の行を足してください）", crate::expand::screen_name(v)));
        }
        self.worked_on(&op, &f)
    }

    /// 演算 `op` を、形式 1 つに働かせる
    pub(super) fn worked_on(&self, op: &Operator, f: &Form) -> Result<Form, String> {
        match op {
            Operator::Insert(x) => f.contracted(&self.along(x, f)?),
            Operator::Pull(m) => self.pulled(f, m),
            Operator::Lie(x) => self.lie(x, f),
            Operator::Star(name) => self.star(f, name.as_deref()),
            Operator::Codifferential => self.codifferential(f, None),
            Operator::Laplace => self.hodge_laplace(f, None),
        }
    }

    /// 引き戻し $F^*\alpha$。写像の成分と、α の座標の対応は [`Book::ambient`]
    pub(super) fn pulled(&self, f: &Form, m: &Map) -> Result<Form, String> {
        let target = self.ambient(f, m.comps.len()).map_err(|e| format!("引き戻しの相手の座標が決まりません（{e}）"))?;
        self.pulled_to(f, m, &target)
    }

    /// 写像の成分が、α の座標 `target` に順に当たる引き戻し
    pub(super) fn pulled_to(&self, f: &Form, m: &Map, target: &[Coord]) -> Result<Form, String> {
        if let Some(a) = m.args.iter().find(|a| self.params.contains_key(*a)) {
            return Err(format!("写像の引数 {a} と同じ名前のスライダーがあります。どちらかの名前を変えてください"));
        }
        m.args.iter().for_each(|a| self.declare(a));
        let put: BTreeMap<String, String> = target.iter().map(Coord::name).zip(m.comps.iter().cloned()).collect_tree();
        let args: BTreeSet<Coord> = m.args.iter().map(|a| Coord::named(a)).collect();
        // dF_i。成分に出る文字のうち、写像の引数だけが動く
        let slopes: BTreeMap<Coord, Form> = target
            .iter()
            .zip(&m.comps)
            .map(|(k, c)| {
                let mut d = self.derivative(&Form::scalar(c))?;
                d.terms.retain(|key, _| args.contains(&key[0]));
                Ok((k.clone(), d))
            })
            .collect::<Result<_, String>>()?;
        let mut moved = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in &f.terms {
            moved.terms.insert(key.clone(), self.substitute(c, &put)?);
        }
        if !f.tensor {
            let rows = slopes.into_iter().map(|(k, d)| (k, d.terms.into_iter().map(|(key, c)| (key[0].clone(), c)).collect_tree())).collect_tree();
            return Ok(self.tidy(moved.pulled(&rows, &args.into_iter().collect::<Vec<_>>())?));
        }
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in &moved.terms {
            let part = key.iter().try_fold(Form::scalar(c), |part, k| part.tensored(&slopes[k]))?;
            part.terms.into_iter().for_each(|(k, c)| out.put(k, c));
        }
        Ok(self.tidy(out))
    }
}

/// 字句 `at` から `^(∗)`・`^∗`・`^(⋆)` が続くなら、その終わり
fn starred(t: &Text, at: usize) -> Option<usize> {
    let star = |k: usize| matches!(t.tok(k), Some(Tok::Sym('⋆') | Tok::Ast)) || t.var(k) == Some("∗");
    // `^(⋆)` は、代数の演算の無い式では、読む前に `^(*)` に替わる
    let star = |k: usize| star(k) || t.tok(at + 1) == Some(&Tok::LParen) && t.tok(k) == Some(&Tok::Star);
    match (t.tok(at)?, t.tok(at + 1)?) {
        (Tok::Caret, Tok::LParen) if star(at + 2) && t.tok(at + 3) == Some(&Tok::RParen) => Some(at + 4),
        (Tok::Caret, _) if star(at + 1) => Some(at + 2),
        _ => None,
    }
}

/// 式を、読み戻せる計算エンジンの文に（文字は `x_1`・`{alpha}` の書き方で）。書けない関数があれば None
pub(crate) fn engine_text(t: &crate::exact::term::Term) -> Option<String> {
    use crate::exact::term::Term;
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    let mut t = t.clone();
    for v in vars {
        let w = crate::views::written(&v);
        if w != v {
            t = crate::exact::diff::subst_checked(&t, &v, &Term::Sym(w)).ok()?;
        }
    }
    Some(crate::exact::latex::to_engine(&t)).filter(|s| !s.contains('?'))
}
