//! 途中の次数（文書 40 の EA3）: $\Lambda^kA$ を行列の値として使うこと、微分としての作用 $A^{[k]}$、パフィアン、1 枚の平面に戻せるか。
//!
//! 計算は `fieldnum::exterior`（`compound`・`additive_compound`・`pfaffian`・`relations`・`factors`）。ここは式の文とのつなぎだけ。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | `B={Lambda}^(2)A` | 成分が数とスライダーなら、ほかの行には行列 `B=⟦…⟧` として渡す（[`engine`]。階数・固有値・積・転置は、今までの行列の道） |
//! | `@tr`・`@rank`・`@det`・`tI-A` | 成分に決めていない文字があっても、ここで計算する |
//! | `A^(@gauss(2))` | $A^{[2]}$: $u\wedge v\mapsto Au\wedge v+u\wedge Av$。外積の行がある一覧でだけ（無ければ、今までどおりガウス記号） |
//! | `@exists(u∈V)@exists(v∈V){xi}=u∧v` | 関係式がすべて 0 か（[`exists`]）。$\xi\wedge\xi=0$ では決めない |
//! | `@rank A>=2⇔{Lambda}^(2)A≠0` | 両側を別々に計算する。成分が文字のままなら、階数と小行列式の定理で比べる（[`equivalence`]） |

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use fieldnum::canonical::{self, Field as _, Mat, Ring};
use fieldnum::exterior::{self as core, Ext, Matrix, Plane};

use super::answer::{self, Claim, Gap};
use super::read::{Def, Env, Reader};
use super::say::{below, Style};
use super::scalar::{Letter, C};
use super::value::{say, Elem, Got, Grade, Halt, How, Kind, Map, Value, MANY};
use super::Shown;
use crate::exact::num::{Int, Rat};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 今までの数の行列の道が受ける大きさ
const WRITTEN: usize = 20;

/// 指数の字句 a..b が `[k]` なら、k の字句の範囲
pub(super) fn bracketed(t: &Scan, a: usize, b: usize) -> Option<(usize, usize)> {
    (t.tok(a) == Some(&Tok::Op("gauss".into())) && t.close(a + 1) == Some(b - 1)).then_some((a + 2, b - 1))
}

/// 外積の行のある一覧か（$A^{[2]}$ の読みを決める）。条件の「かつ」の ∧ は数えない
fn beside_wedges(r: &Reader) -> bool {
    let basis = |l: &str| l.contains("e_") || l.contains("{vec_e}");
    r.sheet.lines.iter().any(|l| {
        l.contains("{Lambda}") || l.contains('∧') && !l.contains(['⦃', '<', '>', '≤', '≥', '¬', '⇒', '⇔']) && !l.starts_with("@arrow")
            && (basis(l) || l.contains("@gauss(") || matches!(super::read::definition(l), Some((_, Def::Induced(..)))))
    })
}

/// 決めていない文字の名前
fn unknown(r: &Reader, m: &Matrix<C>) -> Vec<String> {
    r.s.named(&m.rows.iter().flatten().collect::<Vec<_>>()).into_iter().filter(|n| !r.sheet.params.contains_key(n)).collect()
}

/// 今までの行列の道に渡せる文 `⟦…⟧`（成分が数とスライダーだけのとき）
pub(super) fn engine(r: &Reader, m: &Map) -> Option<String> {
    let t = m.table(&r.s).ok()??;
    let moving = t.rows.iter().flatten().any(|c| c.letters().iter().any(|v| r.s.moves(*v)));
    let fits = (1..=WRITTEN).contains(&t.rows.len()) && (1..=WRITTEN).contains(&t.cols);
    // 成分 1 つの行列は、今までの道では数になる（階数などを求められない）
    (fits && t.rows.len() * t.cols > 1 && !moving && r.field.p().is_none() && unknown(r, &t).is_empty()).then(|| Style::Engine.matrix(&r.s, &t))
}

/// $\Lambda^kA$・$A^{[k]}$ を、行列の文に替えた行。`ops` なら、行列の値だけを受ける命令（階数・固有値など）のある、値の行だけ
pub(super) fn written(r: &Reader, original: &str, ops: bool) -> Got<Option<(String, Vec<String>)>> {
    if ops && !["@tr", "@rank", "@eig", "@inv", "@diagonalize", "@jordan", "@ker", "@norm"].iter().any(|o| original.contains(o)) {
        return Ok(None);
    }
    let Some(t) = Scan::new(original) else { return Ok(None) };
    if ops && t.outside(|x| matches!(x, Tok::Rel(_) | Tok::Sym('≠' | '⇔' | '⇒' | '∈' | '∉'))) && super::read::definition(original).is_none() {
        return Ok(None);
    }
    let n = t.len_tokens();
    let (mut out, mut from, mut k, mut notes) = (String::new(), 0, 0, Vec::new());
    while k < n {
        let raised = match t.tok(k) {
            Some(Tok::Var(v)) if v == super::read::LAMBDA => true,
            Some(Tok::Op(o)) if o == "wedgepow" => true,
            Some(Tok::Var(_)) => t.tok(k + 1) == Some(&Tok::Caret) && t.close(k + 2).is_some_and(|e| bracketed(&t, k + 3, e).is_some()),
            _ => false,
        };
        let mut at = k;
        if raised {
            if let Ok(Value::Map(m)) = r.factor(&t, &mut at, n, &Env::new()) {
                if let Some(text) = engine(r, &m).filter(|_| m.grade != Grade::All) {
                    out.push_str(&t.chars(from, t.start(k)));
                    out.push_str(&text);
                    from = t.end(at - 1);
                    k = at;
                    notes.extend(r.said.take());
                    continue;
                }
            }
        }
        k += 1;
    }
    out.push_str(&t.chars(from, t.len()));
    notes.dedup();
    Ok((from > 0).then_some((out, notes)))
}

fn empty(t: &Matrix<C>) -> bool {
    t.rows.is_empty() || t.cols == 0
}

impl Reader<'_> {
    fn tell(&self, text: String) {
        let mut said = self.said.borrow_mut();
        if !said.contains(&text) {
            said.push(text);
        }
    }

    /// 行列の値（縦 1 列のベクトルも）。大きさ 0 なら、そのことを書き足す
    pub fn cells(&self, v: &Value) -> Got<Matrix<C>> {
        let t = match v {
            Value::Map(m) => match m.table(&self.s)? {
                Some(t) => t,
                None => return Err(Halt::Not),
            },
            Value::Elem(Elem { dim: Some(n), x, dual: false }) if x.degree().is_some_and(|d| d.is_none_or(|d| d == 1)) => {
                Matrix::new((0..*n).map(|i| vec![x.at(&self.s.ring, &[i])]).collect(), 1)
            }
            _ => return Err(Halt::Not),
        };
        if empty(&t) {
            self.tell("次数が次元より大きいので、大きさ 0 の行列です（階数 0・トレース 0・行列式 1）".into());
        }
        Ok(t)
    }

    /// 命令の相手: 括弧があればその中だけ（`@tr(A)^(2)` は $(\operatorname{tr}A)^2$）、無ければ次の因子
    fn operand(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        if t.tok(*at) != Some(&Tok::LParen) {
            return self.factor(t, at, end, env);
        }
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let v = self.range(t, *at + 1, close, env)?;
        *at = close + 1;
        Ok(v)
    }

    /// `@tr`・`@rank`
    pub fn measure(&self, op: &str, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let m = self.cells(&self.operand(t, at, end, env)?)?;
        if op == "tr" {
            if m.rows.len() != m.cols {
                return say(format!("トレースは正方行列で使えます（{}×{} の行列です）", m.rows.len(), m.cols));
            }
            return Ok(Value::Num((0..m.cols).fold(self.s.ring.zero(), |s, i| self.s.ring.add(&s, &m.rows[i][i]))));
        }
        match self.rank(&m) {
            Some(k) => Ok(Value::Num(super::scalar::plain(k as i64))),
            None if !unknown(self, &m).is_empty() => say(self.wanted("階数", &m)),
            // スライダーの今の値で
            None => {
                let now = m.rows.iter().map(|r| r.iter().map(|c| self.s.at_sliders(c, self.sheet.params)).collect::<Option<Vec<C>>>()).collect::<Option<Vec<_>>>().ok_or(Halt::Not)?;
                let k = self.rank(&Matrix::new(now, m.cols)).ok_or(Halt::Not)?;
                self.tell("階数は、スライダーの今の値でのもの".into());
                Ok(Value::Num(super::scalar::plain(k as i64)))
            }
        }
    }

    fn wanted(&self, what: &str, m: &Matrix<C>) -> String {
        let names = unknown(self, m);
        if names.is_empty() {
            return format!("{what}を、この成分のままでは求められません");
        }
        format!("{what}は、文字の値で変わります。{} の値を決めてください", names.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", "))
    }

    /// 成分が数の行列の階数（掃き出し。小行列式は使わない）
    fn rank(&self, m: &Matrix<C>) -> Option<usize> {
        let cells: Option<Vec<Rat>> = m.rows.iter().flatten().map(|c| self.s.rational(c)).collect();
        Some(canonical::rank(&self.s.ring.base, &Mat { rows: m.rows.len(), cols: m.cols, a: cells? }))
    }

    /// 固有値・逆行列など、ここでは計算しない命令。渡せない理由を言う
    pub fn beyond(&self, op: &str, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let v = self.operand(t, at, end, env)?;
        // 文字の行列の逆行列は、式のまま
        if let (Value::Map(x), "inv") = (&v, op) {
            if x.table(&self.s)?.is_some_and(|m| !unknown(self, &m).is_empty()) {
                return self.letters_inverse(x).map(Value::Map);
            }
        }
        if !matches!(&v, Value::Map(m) if m.grade != Grade::K(1)) {
            return Err(Halt::Not);
        }
        let m = self.cells(&v)?;
        let what = match op {
            "eig" => "固有値",
            "inv" => "逆行列",
            "ker" => "核",
            _ => "標準形",
        };
        if empty(&m) {
            return say(format!("大きさ 0 の行列（次数が次元より大きい）なので、{what}はありません"));
        }
        if op != "ker" && m.rows.len() != m.cols {
            return say(format!("{what}は正方行列で使えます（{}×{} の行列です）", m.rows.len(), m.cols));
        }
        if !unknown(self, &m).is_empty() {
            return say(self.wanted(what, &m));
        }
        if m.rows.len().max(m.cols) > WRITTEN {
            return Err(Halt::Big);
        }
        if m.rows.len() * m.cols == 1 && op == "eig" {
            return say(format!("成分が 1 つの行列なので、固有値はその成分 {} だけです", Style::Plain.coef(&self.s, &m.rows[0][0])));
        }
        Err(Halt::Not)
    }

    /// 微分としての作用 $A^{[k]}$ の行列
    pub fn derived(&self, v: Value, k: Got<usize>) -> Got<Value> {
        let Value::Map(m) = &v else { return Err(Halt::Not) };
        let (Some(a), true) = (m.matrix(), beside_wedges(self)) else { return Err(Halt::Not) };
        let k = k?;
        self.sure.set(true);
        if a.rows.len() != a.cols {
            return say(format!("A^{{[k]}}（A を 1 本ずつに当てた和）は正方行列で使えます（{}×{} の行列です）", a.rows.len(), a.cols));
        }
        if core::binomial(a.cols, k).is_none_or(|n| n * n > MANY as u128) {
            return Err(Halt::Big);
        }
        let table = core::additive_compound(&self.s.ring, a, k, MANY).ok_or(Halt::Big)?;
        self.tell(match k {
            0 => "[0] は、数に働く 0 倍の写像".into(),
            1 => "[1] は、もとの行列と同じ".into(),
            _ => {
                let v: Vec<String> = (1..=k).map(|i| format!("v{}", below(i))).collect();
                let sum: Vec<String> = (0..k).map(|i| (0..k).map(|j| if i == j { format!("A{}", v[j]) } else { v[j].clone() }).collect::<Vec<_>>().join("∧")).collect();
                format!("[{k}] は、{} を {} に移す写像（A を 1 本ずつに当てた和。Λ{}A とは別。ガウス記号ではありません）", v.join("∧"), sum.join(" + "), super::say::raised(k))
            }
        });
        Ok(Value::Map(Map { grade: Grade::K(k), how: How::Table(table) }))
    }

    /// `D(u∧v)=Au∧v+u∧Av` で決めた写像の、基底 $e_I$ についての行列
    pub fn induced_map(&self, name: &str, letters: &[String], body: &str) -> Got<Map> {
        let k = letters.len();
        let mut why = Halt::Not;
        // $d(\alpha\wedge\beta)=d\alpha\wedge d\beta$ の右辺の $d$ は、決めている途中の写像そのもの（次元ごと・現れるごとに開くと、いつまでも終わらない）
        if self.opening.borrow().iter().any(|n| n == name) {
            return say("定義の入れ子が深すぎるか、自分自身を使っています");
        }
        self.opening.borrow_mut().push(name.to_string());
        let _open = Opening(&self.opening);
        for n in self.sizes(None).into_iter().filter(|n| *n >= k || self.dim.is_some()) {
            let f = match self.multilinear(name, letters, body, n) {
                Ok(f) => f,
                Err(e) => {
                    why = e;
                    continue;
                }
            };
            if let Some(flaw) = answer::flaw(self, name, &f) {
                return say(flaw);
            }
            let to = f.parts.keys().map(Vec::len).max().unwrap_or(k);
            if f.scalar || to != k || f.parts.keys().any(|key| key.len() != k) {
                return Err(Halt::Not);
            }
            let rows = core::keys(f.dim.unwrap_or(n), k, MANY).ok_or(Halt::Big)?;
            let cols = core::keys(n, k, MANY).ok_or(Halt::Big)?;
            if rows.len() * cols.len() > MANY {
                return Err(Halt::Big);
            }
            let at = |i: &Vec<usize>, j: &Vec<usize>| f.parts.get(i).and_then(|t| t.terms.get(j)).cloned().unwrap_or_default();
            self.sure.set(true);
            let table = Matrix::new(rows.iter().map(|i| cols.iter().map(|j| at(i, j)).collect()).collect(), cols.len());
            return Ok(Map { grade: Grade::K(k), how: How::Table(table) });
        }
        Err(why)
    }

    /// $\operatorname{Pf}(A)$
    pub fn pfaffian(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let Value::Map(m) = self.operand(t, at, end, env)? else { return Err(Halt::Not) };
        let m = m.table(&self.s)?.ok_or(Halt::Not)?;
        self.sure.set(true);
        if m.rows.len() != m.cols {
            return say(format!("パフィアン Pf は正方の交代行列で使えます（{}×{} の行列です）", m.rows.len(), m.cols));
        }
        if m.cols > 16 {
            return Err(Halt::Big);
        }
        if m.cols % 2 == 1 {
            self.tell(format!("{} 次（奇数次）の交代行列のパフィアンは、いつも 0 です", m.cols));
        }
        match core::pfaffian(&self.s.ring, &m) {
            Ok(Some(c)) if !self.s.stopped() => Ok(Value::Num(c)),
            Ok(_) => Err(Halt::Big),
            Err(e) => say(e),
        }
    }

    /// 階乗
    pub fn factorial(&self, v: &Value) -> Got<Value> {
        let Value::Num(c) = v else { return Err(Halt::Not) };
        let n = self.whole(&Value::Num(c.clone()), "階乗の数")?;
        if !(0..=200).contains(&n) {
            return Err(Halt::Not);
        }
        self.s.number(&Rat::from((1..=n).fold(Int::ONE, |p, k| p * Int::from(k)))).map(Value::Num).ok_or(Halt::Big)
    }

    /// 行列の $i$ 行 $j$ 列の成分
    pub fn cell(&self, x: &Value, i: usize, j: usize, name: &str) -> Got<C> {
        let Value::Map(m) = x else { return Err(Halt::Not) };
        let m = m.table(&self.s)?.ok_or(Halt::Not)?;
        match i.checked_sub(1).and_then(|i| m.rows.get(i)).zip(j.checked_sub(1)).and_then(|(r, j)| r.get(j)) {
            Some(c) => Ok(c.clone()),
            None => say(format!("{} は {}×{} の行列なので、{i} 行 {j} 列の成分はありません", screen_name(name), m.rows.len(), m.cols)),
        }
    }

    /// 番号 2 つの成分 $A_{ij}$・$A_{i,j}$（小文字の $a_{ij}$ は、$a$ を決めていなければ行列 $A$ の成分）
    pub fn entry(&self, v: &str, t: &Scan, (a, b): (usize, usize), env: &Env) -> Got<Option<C>> {
        let single = |k: usize| matches!(t.tok(k), Some(Tok::Var(_) | Tok::Num(_)));
        let (i, j) = match b - a {
            2 if single(a) && single(a + 1) => (a, a + 1),
            3 if single(a) && t.tok(a + 1) == Some(&Tok::Comma) && single(a + 2) => (a, a + 2),
            _ => return Ok(None),
        };
        let taken = |n: &str| self.sheet.defs.contains_key(n) || self.sheet.params.contains_key(n) || env.contains_key(n);
        let upper = v.to_uppercase();
        let name = if taken(v) { v } else if v.chars().count() == 1 && taken(&upper) { upper.as_str() } else { return Ok(None) };
        let x = match env.get(name) {
            Some(x) => x.clone(),
            None if matches!(self.sheet.defs.get(name), Some(Def::Value(_))) => self.name(name, &Env::new())?,
            None => return Ok(None),
        };
        if !matches!(x, Value::Map(_)) {
            return Ok(None);
        }
        let (i, j) = (self.size_at(t, (i, i + 1), env, "行の番号")?, self.size_at(t, (j, j + 1), env, "列の番号")?);
        self.cell(&x, i, j, name).map(Some)
    }

    /// クロネッカーのデルタ $\delta_{ij}$（`latex.ts` は差分の記号 `@cdiff(ij)` で渡す）。番号が決まっているときだけ
    pub fn kronecker(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let marks: Vec<usize> = (*at + 1..close).filter(|k| t.tok(*k) != Some(&Tok::Comma)).collect();
        let [i, j] = marks[..] else { return Err(Halt::Not) };
        let bound = |k: usize| matches!(t.tok(k), Some(Tok::Num(_))) || matches!(t.tok(k), Some(Tok::Var(v)) if matches!(env.get(v), Some(Value::Num(_))));
        if !bound(i) || !bound(j) {
            return Err(Halt::Not);
        }
        let same = self.size_at(t, (i, i + 1), env, "番号")? == self.size_at(t, (j, j + 1), env, "番号")?;
        *at = close + 1;
        Ok(Value::Num(if same { self.s.ring.one() } else { self.s.ring.zero() }))
    }

    /// Σ の中身は、∧ の後ろに添字があれば、そこまで: $\sum_ia_i\,u_i\wedge v_i$
    pub fn skip_wedges(&self, i: &str, t: &Scan, at: &mut usize, end: usize) {
        // 中に重ねた Σ があれば、その添字も
        let body = (0..*at).rev().find(|k| t.tok(*k) == Some(&Tok::Var(i.into())) && matches!(t.tok(k.wrapping_sub(2)), Some(Tok::Op(o)) if o == "sum" || o == "sumset")).unwrap_or(0);
        let mut letters = vec![i.to_string()];
        letters.extend((body..*at).filter_map(|k| match (t.tok(k), t.tok(k + 2)) {
            (Some(Tok::Op(o)), Some(Tok::Var(v))) if o == "sum" || o == "sumset" => Some(v.clone()),
            _ => None,
        }));
        while *at < end && t.tok(*at) == Some(&Tok::Sym('∧')) {
            let mut next = *at + 1;
            self.skip(t, &mut next, end);
            if !(*at + 1..next).any(|k| matches!(t.tok(k), Some(Tok::Var(v)) if letters.contains(v))) {
                return;
            }
            *at = next;
        }
    }

    /// Σ・⋀ の添字として、式の中で束縛されている文字
    pub fn bound_indices(t: &Scan) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for k in 0..t.len_tokens() {
            if !matches!(t.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "sum" | "sumset" | "bigcap" | "bigoplus")) || t.tok(k + 1) != Some(&Tok::LParen) {
                continue;
            }
            let Some(close) = t.close(k + 1) else { continue };
            let single = |k: usize| if let Some(Tok::Var(v)) = t.tok(k) { Some(v.clone()) } else { None };
            out.extend(single(k + 2));
            // 条件 1<=i<j<=n の、大小の印の右の文字 j
            if t.tok(k + 3) == Some(&Tok::Semi) {
                out.extend((k + 4..close).filter(|j| matches!(t.tok(*j), Some(Tok::Rel(Rel::Lt | Rel::Le))) && t.tok(j - 1) == t.tok(k + 2)).filter_map(|j| single(j + 1)));
            }
        }
        out
    }

    /// 番号 2 つの和 $\sum_{1\le i<j\le4}A_{ij}\,e_i\wedge e_j$・$\sum_{i<j}$（範囲は、空間の次元か、中身の行列の大きさ）
    pub fn pairs(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Value> {
        let close = t.close(*at).filter(|e| *e < end).ok_or(Halt::Not)?;
        let semi = (*at + 1..close).find(|k| t.tok(*k) == Some(&Tok::Semi)).ok_or(Halt::Not)?;
        // [下の端 (<|<=)] i (<|<=) j [(<|<=) 上の端]
        let marks: Vec<usize> = (semi + 1..close).filter(|k| matches!(t.tok(*k), Some(Tok::Rel(_)))).collect();
        if marks.iter().any(|k| !matches!(t.tok(*k), Some(Tok::Rel(Rel::Lt | Rel::Le)))) {
            return Err(Halt::Not);
        }
        let mut edges = vec![semi];
        edges.extend(&marks);
        edges.push(close);
        let parts: Vec<(usize, usize)> = edges.windows(2).map(|w| (w[0] + 1, w[1])).collect();
        let letter = |(a, b): (usize, usize)| match t.tok(a) {
            Some(Tok::Var(v)) if b == a + 1 && !env.contains_key(v) && !self.sheet.params.contains_key(v) && !self.sheet.defs.contains_key(v) => Some(v.clone()),
            _ => None,
        };
        let letters: Vec<Option<String>> = parts.iter().map(|p| letter(*p)).collect();
        let first = letters.windows(2).position(|w| w[0].is_some() && w[1].is_some()).ok_or(Halt::Not)?;
        let (Some(i), Some(j)) = (letters[first].clone(), letters[first + 1].clone()) else { return Err(Halt::Not) };
        if i == j || first > 1 || parts.len() > first + 3 {
            return Err(Halt::Not);
        }
        let strict = |k: usize| i64::from(t.tok(marks[k]) == Some(&Tok::Rel(Rel::Lt)));
        let body = close + 1;
        *at = body;
        self.skip(t, at, end);
        self.skip_wedges(&i, t, at, end);
        self.skip_wedges(&j, t, at, end);
        let low = if first == 1 { self.whole_at(t, parts[0], env, "番号の範囲")? + strict(0) } else { 1 };
        let high = match parts.get(first + 2) {
            Some(p) => {
                let top = match self.upper(t, *p, body, *at, env) {
                    Some(n) => n,
                    None => self.whole_at(t, *p, env, "番号の範囲")?,
                };
                top - strict(first + 1)
            }
            None => {
                let size = (body..*at).find_map(|k| match t.tok(k) {
                    Some(Tok::Var(v)) if t.tok(k + 1) == Some(&Tok::Sub) => [v.clone(), v.to_uppercase()].iter().find(|n| matches!(self.sheet.defs.get(*n), Some(Def::Value(_)))).and_then(|n| self.name(n, &Env::new()).ok()).and_then(|x| if let Value::Map(m) = x { m.matrix().map(|m| m.cols) } else { None }),
                    _ => None,
                });
                match self.dim.or(size) {
                    Some(n) => n as i64,
                    None => return Err(Halt::Not),
                }
            }
        };
        if high - low > 200 {
            return Err(Halt::Big);
        }
        let mut out = Value::Num(self.s.ring.zero());
        for a in low..=high {
            for b in a + strict(first)..=high {
                let mut inner = env.clone();
                inner.insert(i.clone(), Value::Num(super::scalar::plain(a)));
                inner.insert(j.clone(), Value::Num(super::scalar::plain(b)));
                out = out.plus(&self.s, &self.range(t, body, *at, &inner)?, false)?;
                if self.s.stopped() {
                    return Err(Halt::Big);
                }
            }
        }
        Ok(out)
    }

    /// 双対の側の元に、ベクトルを入れた値
    pub fn measured(&self, form: &Value, args: &[String], env: &Env) -> Got<Value> {
        let Value::Elem(f) = form else { return Err(Halt::Not) };
        self.sure.set(true);
        let vectors: Vec<Elem> = args.iter().map(|a| match self.text(a, env)? {
            Value::Elem(e) if e.is_degree(1) && !e.dual => Ok(e),
            v => say(format!("双対の側の元に入れるのは、V のベクトルです（{}が入っています）", v.what())),
        }).collect::<Got<_>>()?;
        let dims: BTreeSet<usize> = f.dim.into_iter().chain(vectors.iter().filter_map(|e| e.dim)).collect();
        if dims.len() > 1 {
            return say("次元の違う空間のベクトルは、入れられません");
        }
        let top = f.top().into_iter().chain(vectors.iter().filter_map(Elem::top)).max().map_or(1, |k| k + 1);
        let n = dims.first().copied().unwrap_or(top);
        if top > n {
            return say(format!("e{} は、{n} 次元の空間にありません", super::say::raised(top)));
        }
        let vectors: Vec<Vec<C>> = vectors.iter().map(|e| e.components(&self.s, n)).collect();
        match core::evaluate(&self.s.ring, &f.x, &vectors) {
            Ok(Some(c)) => Ok(Value::Num(c)),
            Ok(None) => Err(Halt::Big),
            Err(e) => say(e),
        }
    }

    /// ∀ の範囲が行列の全体 $M_n(\mathbb R)$・$M_{m,n}(\mathbb R)$・$\mathbb R^{m\times n}$ なら、成分が全部動く行列。字句 `k` は ∈
    pub fn any_matrix(&self, name: &str, t: &Scan, k: usize, close: usize) -> Got<Option<Map>> {
        if t.tok(k) != Some(&Tok::Sym('∈')) || self.sheet.defs.contains_key("M") {
            return Ok(None);
        }
        let text: String = t.chars(t.end(k), t.start(close)).chars().filter(|c| !c.is_whitespace()).collect();
        let sizes = if let Some(rest) = text.strip_prefix("M_") {
            let (n, field) = rest.rsplit_once('(').unwrap_or((rest, ""));
            if !matches!(field, "ℝ)" | "ℚ)" | "ℂ)") {
                return Ok(None);
            }
            n.trim_start_matches('(').trim_end_matches(')').to_string()
        } else if let Some(n) = text.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')).filter(|r| r.contains('×')) {
            n.to_string()
        } else {
            return Ok(None);
        };
        let parts: Vec<usize> = sizes.split([',', '×']).map(|p| {
            let s = Scan::new(p).ok_or(Halt::Not)?;
            self.size_at(&s, (0, s.len_tokens()), &Env::new(), "行列の大きさ")
        }).collect::<Got<_>>()?;
        let (m, n) = match parts[..] {
            [n] => (n, n),
            [m, n] => (m, n),
            _ => return Ok(None),
        };
        if m == 0 || n == 0 || m * n > 64 {
            return Err(Halt::Big);
        }
        let cell = |i: usize, j: usize| self.s.letter(Letter::Moving(format!("{name}_{}{}", i + 1, j + 1)));
        Ok(Some(Map::plain(Matrix::new((0..m).map(|i| (0..n).map(|j| cell(i, j)).collect()).collect(), n))))
    }
}

/// 全体を包む括弧を外した範囲
pub(super) fn unwrapped(t: &Scan, mut a: usize, mut b: usize) -> (usize, usize) {
    while a < b && t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
        (a, b) = (a + 1, b - 1);
    }
    (a, b)
}

/// 字句 a..b の、括弧の外の印
fn marks(t: &Scan, a: usize, b: usize, f: impl Fn(&Tok) -> bool) -> Vec<usize> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for k in a..b {
        match t.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
            Some(x) if depth == 0 && f(x) => out.push(k),
            _ => {}
        }
    }
    out
}

/// ∃ の文・⇔ の文なら、その答え
pub(super) fn statement(r: &Reader, t: &Scan) -> Got<Option<Shown>> {
    let n = t.len_tokens();
    if (0..n).any(|k| t.tok(k) == Some(&Tok::Op("exists".into()))) {
        return exists(r, t);
    }
    if !marks(t, 0, n, |x| matches!(x, Tok::Sym('⇔' | '⇒'))).is_empty() {
        // 外積の印がどこにも無い、階数・行列式だけの文: ここで決められなければ、行列の文の道（judge/matrices.rs）に任せる
        let wedge = |l: &str| l.contains(['∧', 'Λ', '⋀']) || l.contains("{Lambda}") || l.contains("wedge");
        let own = (0..n).any(|k| matches!(t.tok(k), Some(Tok::Sym('∧' | 'Λ' | '⋀'))) || matches!(t.tok(k), Some(Tok::Var(v)) if v == "Lambda")) || r.sheet.lines.iter().any(|l| wedge(l));
        let sure = r.sure.get();
        return match equivalence(r, t) {
            Err(Halt::Say(_) | Halt::Big) if !own => {
                r.sure.set(sure);
                Err(Halt::Not)
            }
            out => out,
        };
    }
    Ok(None)
}

// ---- 1 枚の平面に戻せるか・動く文字を 1 つ見つける ----

/// 答えの元: 見つけた元の文か、無い理由
enum Found {
    Yes(Vec<String>),
    No(String),
}

/// $\exists u,v\in V,\ \xi=u\wedge v$ と、動く文字について 1 次の等式 $\exists u,\ e_1\wedge u=\eta$
fn exists(r: &Reader, t: &Scan) -> Got<Option<Shown>> {
    let (mut a, mut b) = unwrapped(t, 0, t.len_tokens());
    let mut env = Env::new();
    let mut every = Vec::new();
    a = answer::quantified(r, t, a, b, &mut env, &mut every)?;
    (a, b) = unwrapped(t, a, b);
    let mut denied = false;
    while t.tok(a) == Some(&Tok::Sym('¬')) {
        denied = !denied;
        (a, b) = unwrapped(t, a + 1, b);
    }
    let mut found: Vec<(String, Value)> = Vec::new();
    // 範囲を書いていない ∃u は、等式のもう片側の元の空間のベクトル
    let mut assumed = None;
    while t.tok(a) == Some(&Tok::Op("exists".into())) {
        let close = t.close(a + 1).filter(|e| *e < b).ok_or(Halt::Not)?;
        let Some(Tok::Var(v)) = t.tok(a + 2).cloned() else { return Err(Halt::Not) };
        if close == a + 3 {
            let n = around_dimension(r, t, a, b, &env).ok_or(Halt::Not)?;
            assumed = Some(n);
            let x = Value::Elem(r.moving(&format!("·{v}"), n));
            env.insert(v.clone(), x.clone());
            found.push((v, x));
            a = close + 1;
            a += usize::from(t.tok(a) == Some(&Tok::Comma));
            continue;
        }
        if t.tok(a + 3) != Some(&Tok::Sym('∈')) {
            return Err(Halt::Not);
        }
        let Value::Space(s) = r.range(t, a + 4, close, &env)? else { return Err(Halt::Not) };
        if matches!(s.kind, Kind::Whole | Kind::Graded(..) | Kind::Tensors(_) | Kind::Free | Kind::Divided) {
            return Err(Halt::Not);
        }
        // 同じ名前の ∀ の文字と、成分の字を分ける
        let x = answer::generic(r, &format!("·{v}"), &s)?;
        env.insert(v.clone(), x.clone());
        found.push((v, x));
        a = close + 1;
        if t.tok(a) == Some(&Tok::Comma) {
            a += 1;
        }
    }
    if found.is_empty() {
        return Err(Halt::Not);
    }
    // 外積の等式 1 つと、条件
    let mut parts = super::exists::pieces(r, t, a, b, &env)?;
    let main = parts.iter().position(|(a, b)| parts_wedge(t, *a, *b)).unwrap_or(0);
    (a, b) = unwrapped(t, parts[main].0, parts[main].1);
    parts.remove(main);
    let eq = marks(t, a, b, |x| matches!(x, Tok::Rel(_) | Tok::Sym('≠' | '∈' | '∉' | '⇒' | '⇔' | '∨' | '¬')));
    let [eq] = eq[..] else { return Err(Halt::Not) };
    if t.tok(eq) != Some(&Tok::Rel(Rel::Eq)) {
        return Err(Halt::Not);
    }
    let (left, right) = (r.range(t, a, eq, &env)?, r.range(t, eq + 1, b, &env)?);
    let (Some(p), Some(q)) = (left.element(&r.s), right.element(&r.s)) else { return Err(Halt::Not) };
    if !r.sure.get() && !r.basis.get() {
        return Err(Halt::Not);
    }
    r.sure.set(true);
    p.join(&q)?;
    let dual = p.side(&q)?;
    let gap = p.x.sub(&r.s.ring, &q.x);
    // 見せる名前: 片側が名前 1 つなら、その名前の成分として
    let name = [(a, eq), (eq + 1, b)].iter().find_map(|(a, b)| match t.tok(*a) {
        Some(Tok::Var(v)) if *b == a + 1 && !found.iter().any(|f| f.0 == *v) => Some(screen_name(v)),
        _ => None,
    });
    let ids: BTreeSet<u32> = found.iter().flat_map(|(_, x)| letters_of(x)).collect();
    let mut rows: BTreeMap<Vec<usize>, BTreeMap<_, C>> = BTreeMap::new();
    for (key, c) in &gap.terms {
        rows.insert(key.clone(), c.split(|v| ids.contains(&v)));
    }
    let linear = rows.values().flat_map(|m| m.keys()).all(|m| m.iter().map(|x| x.1).sum::<u32>() <= 1);
    let mut conditions = Vec::new();
    for p in parts {
        conditions.extend(super::exists::condition(r, t, unwrapped(t, p.0, p.1), &found, &env)?);
    }
    let asked = if linear {
        // 1 次の条件は、連立方程式の行に
        for (k, c) in conditions.iter().enumerate() {
            let super::exists::Condition::Along(i, w, c) = c else { return say("この等式に足せる条件は、u·w=c（w は決めたベクトル）・u_3=0 のような 1 次の式です") };
            let Value::Elem(x) = &found[*i].1 else { return Err(Halt::Not) };
            let own = x.components(&r.s, w.len()).iter().zip(w).fold(r.s.ring.neg(c), |s, (x, w)| r.s.ring.add(&s, &r.s.ring.mul(x, w)));
            rows.insert(vec![usize::MAX, k], own.split(|v| ids.contains(&v)));
        }
        solved(r, &found, &ids, rows, dual)?
    } else {
        let (fixed, moving) = sides(r, rows);
        match super::exists::several(r, &found, &fixed, &moving, &conditions, name.as_deref())? {
            Some(x) => x,
            None => {
                let (asked, target) = split(r, &found, &fixed, &moving, name.as_deref())?;
                if conditions.is_empty() { asked } else { super::exists::conditioned(r, &found, asked, &target, &conditions)? }
            }
        }
    };
    let gaps = answer::spread(r, asked.gaps.clone());
    let scope = every.iter().map(|n| format!("どの {n} でも")).collect::<Vec<_>>().join("・");
    let uses = |g: &[Gap]| r.s.named(&g.iter().map(|x| &x.1).collect::<Vec<_>>());
    let plain = gaps.is_empty() || gaps.iter().any(|g| r.s.rational(&g.1).is_some());
    let answer = if gaps.is_empty() {
        Found::Yes(asked.example)
    } else if let Some((at, (place, value))) = asked.gaps.iter().filter(|g| !every.is_empty() && r.s.rational(&g.1).is_none()).find_map(|g| Some((&g.0, counterexample(r, &g.1)?))) {
        Found::No(format!("例えば {place} のとき、{}の値が {value} で、0 になりません", at.trim_end()))
    } else if let Some((_, c)) = gaps.iter().find(|g| r.s.rational(&g.1).is_some()) {
        Found::No(asked.reason.clone().unwrap_or_else(|| format!("{} が {} で、0 になりません", gaps[0].0, Style::Plain.coef(&r.s, c))))
    } else {
        Found::No(String::new())
    };
    if !plain {
        // 文字の条件・式のままの塊の判定は、ふつうの等式と同じ
        if denied {
            return say("「存在しない」の文は、文字の無い式で使えます（∃ の文にすると、成り立つ条件を答えます）");
        }
        let mut out = answer::verdict(r, vec![Claim::Gaps(asked.gaps)], &scope);
        // スライダーを動かしても行の高さが変わらないように、例は文字のまま（今の値の例は出さない）
        out.notes.push(asked.letters.unwrap_or(asked.about));
        out.notes.extend(assumed.map(vectors_of));
        return Ok(Some(out));
    }
    let truth = matches!(answer, Found::Yes(_)) != denied;
    let head = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    let scope = if scope.is_empty() || !truth { String::new() } else { format!("{scope}、") };
    let mut out = Shown { uses: uses(&asked.gaps), ..Shown::default() };
    match answer {
        Found::Yes(example) if example.is_empty() => {
            out.kind = format!("{head}。{scope}{}", asked.fine);
        }
        Found::Yes(example) => out.kind = format!("{head}。例えば {}", example.join("、")),
        Found::No(why) => out.kind = format!("{head}。{why}"),
    }
    if matches!(asked.now, Some(true)) {
        out.notes.push("この例は、スライダーの今の値でのもの".into());
    }
    out.notes.extend(asked.notes);
    out.notes.extend(assumed.map(vectors_of));
    Ok(Some(out))
}

fn vectors_of(n: usize) -> String {
    format!("∃ の文字は、{n} 次元のベクトルとして読みました")
}

/// 字句 a..b に、外積の ∧（か、名前 1 つでない元）があるか
fn parts_wedge(t: &Scan, a: usize, b: usize) -> bool {
    (a..b).any(|k| t.tok(k) == Some(&Tok::Sym('∧')))
}

/// ∃ の後ろの等式の、動く文字の無い側の元の空間の次元
fn around_dimension(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env) -> Option<usize> {
    let mut from = a;
    while t.tok(from) == Some(&Tok::Op("exists".into())) {
        from = t.close(from + 1)? + 1;
        from += usize::from(t.tok(from) == Some(&Tok::Comma));
    }
    let (from, b) = unwrapped(t, from, b);
    let edges: Vec<usize> = (from..b).filter(|k| matches!(t.tok(*k), Some(Tok::Rel(Rel::Eq) | Tok::Comma | Tok::Sym('∧')))).chain([b]).collect();
    let mut start = vec![from];
    start.extend(edges.iter().map(|k| k + 1));
    let element = |a: usize, b: usize| if let Ok(Value::Elem(e)) = r.range(t, a, b, env) { e.dim.or_else(|| e.top().map(|k| k + 1)) } else { None };
    // 左の側（始めから初めの = まで）と、= の後ろ
    let sides = start.iter().filter(|s| **s == from || t.tok(**s - 1) == Some(&Tok::Rel(Rel::Eq)));
    let found = sides.flat_map(|s| edges.iter().filter(move |e| *e > s).filter_map(|e| element(*s, *e)).max()).max();
    r.dim.or(found)
}

/// 動く文字の無い項と、ある項に
fn sides(r: &Reader, rows: Rows) -> (Ext<C>, Ext<C>) {
    let ring = &r.s.ring;
    let (mut fixed, mut moving) = (Ext::zero(), Ext::zero());
    for (key, parts) in rows {
        for (m, c) in parts {
            if m.is_empty() {
                fixed.put(ring, key.clone(), c);
            } else {
                moving.put(ring, key.clone(), ring.mul(&c, &C { terms: BTreeMap::from([(m, Rat::ONE)]) }));
            }
        }
    }
    (fixed, moving)
}

fn letters_of(x: &Value) -> Vec<u32> {
    match x {
        Value::Num(c) => c.letters().into_iter().collect(),
        Value::Elem(e) => e.x.terms.values().flat_map(|c| c.letters()).collect(),
        _ => Vec::new(),
    }
}

/// ∃ の文を、0 になるはずの係数に直したもの
pub(super) struct Asked {
    pub gaps: Vec<Gap>,
    /// 見つけた元（`u = (1, 0, 0)`）
    pub example: Vec<String>,
    /// 係数が文字のときの、条件が成り立つときの例（`u = (1, 0, 0, −q)`）
    pub letters: Option<String>,
    /// 見つけた元が、スライダーの今の値でのものか
    pub now: Option<bool>,
    /// 無い理由
    pub reason: Option<String>,
    /// 何を調べたか
    pub about: String,
    /// 例を書けないときの、成り立つ理由
    pub fine: String,
    /// 行の下の説明
    pub notes: Vec<String>,
}

type Rows = BTreeMap<Vec<usize>, BTreeMap<fieldnum::exterior::letters::Mono, C>>;

/// $\xi=\lambda\,u_1\wedge\cdots\wedge u_k$ の形: 関係式がすべて 0 か
fn split(r: &Reader, found: &[(String, Value)], fixed: &Ext<C>, moving: &Ext<C>, name: Option<&str>) -> Got<(Asked, Ext<C>)> {
    let ring = &r.s.ring;
    let shape = || Halt::Say("∃ の文は、外積 1 つに分ける形 ξ=u∧v・2 本ずつの外積の和 ξ=u∧v+w∧z・動く文字について 1 次の等式で調べられます".into());
    let unknown: Vec<&Elem> = found.iter().map(|(_, x)| match x {
        Value::Elem(e) if e.is_degree(1) => Ok(e),
        _ => Err(shape()),
    }).collect::<Got<_>>()?;
    let k = unknown.len();
    let n = unknown[0].dim.ok_or_else(shape)?;
    let whole = unknown.iter().try_fold(Ext::scalar(ring, ring.one()), |w, e| w.wedge(ring, &e.x)).ok_or(Halt::Big)?;
    // 動く所が、u_1∧…∧u_k の λ 倍か
    let by = whole.terms.iter().next().and_then(|(key, w)| {
        let (m, one) = w.terms.iter().next()?;
        let c = moving.terms.get(key)?.terms.get(m)?;
        Some(ring.base.mul(c, &ring.base.inv(one)))
    }).ok_or_else(shape)?;
    if !moving.sub(ring, &whole.scale(ring, &ring.number(by.clone()))).is_zero() {
        return Err(shape());
    }
    // λ u_1∧…∧u_k + (残り) = 0
    let target = fixed.scale(ring, &ring.number(ring.base.neg(&ring.base.inv(&by))));
    let label = |key: &[usize]| if key.is_empty() { "数の部分".to_string() } else { format!("{} の係数", Style::Plain.basis(key, false)) };
    let mut gaps: Vec<Gap> = target.terms.iter().filter(|(i, _)| i.len() != k).map(|(i, c)| (label(i), c.clone())).collect();
    let mut reason = gaps.first().map(|g| format!("{k} 本の外積は {k} 次の元なのに、{}が 0 でありません", g.0));
    let xi = target.grade(k);
    let pivots: Vec<&Vec<usize>> = match xi.terms.iter().find(|(_, c)| r.s.rational(c).is_some()) {
        Some((i, _)) => vec![i],
        None => xi.terms.keys().collect(),
    };
    for i in pivots {
        let rest = core::relations(ring, &xi, i, n).ok_or(Halt::Big)?;
        if r.s.stopped() {
            return Err(Halt::Big);
        }
        for (j, c) in rest.terms {
            let relation = relation(r, &xi, i, &j, name.unwrap_or("p"));
            if reason.is_none() && r.s.rational(&c).is_some() {
                reason = Some(match &relation {
                    Some((text, value)) => format!("1 枚の平面には戻せません: 関係式 {text} の値が {value}（戻せる元では 0）"),
                    None => format!("1 枚の平面には戻せません: {} のまわりから組み立てると、{}が合いません（関係式の値が {}。戻せる元では 0）", Style::Plain.basis(i, false), label(&j), Style::Plain.coef(&r.s, &c)),
                });
            }
            gaps.push((relation.map_or_else(|| format!("{}と {} の関係式", label(i), Style::Plain.basis(&j, false)), |x| format!("関係式 {} ", x.0)), c));
        }
    }
    // 1 組を作り、掛け直して確かめる
    let mut example = Vec::new();
    let now = number_terms(r, &xi);
    let changed = now.as_ref().is_some_and(|x| x.len() != xi.terms.len() || xi.terms.iter().any(|(i, c)| r.s.rational(c).as_ref() != x.get(i)));
    if let (true, Some(terms)) = (answer::spread(r, gaps.clone()).is_empty(), now) {
        let base = &ring.base;
        let x = Ext { terms };
        let vectors = if x.is_zero() {
            Some(vec![vec![Rat::ZERO; n]; k])
        } else {
            match core::factors(base, &x, n).map_err(Halt::Say)? {
                Some(Plane::Simple { by, along }) => Some(along.into_iter().enumerate().map(|(s, v)| if s == 0 { v.iter().map(|c| base.mul(c, &by)).collect() } else { v }).collect::<Vec<Vec<Rat>>>()),
                _ => None,
            }
        };
        if let Some(v) = vectors.filter(|v| core::product(base, v).is_some_and(|w| w == x)) {
            example = found.iter().zip(&v).map(|((n, _), v)| format!("{} = ({})", screen_name(n), v.iter().map(|q| Style::Plain.rat(q)).collect::<Vec<_>>().join(", "))).collect();
        }
    }
    // 数の係数 c のまわりの組 w₁, w₂/c, … は、関係式が 0 なら、いつも掛けて ξ になる
    let letters = xi.terms.iter().find_map(|(i, c)| Some((i, r.s.rational(c)?))).filter(|_| !xi.terms.values().any(|c| c.letters().iter().any(|v| r.s.moves(*v)))).map(|(i, c)| {
        let by = ring.number(ring.base.inv(&c));
        let one = |(s, w): (usize, Vec<C>)| w.iter().map(|x| Style::Plain.coef(&r.s, &if s == 0 { x.clone() } else { ring.mul(&by, x) })).collect::<Vec<_>>().join(", ");
        let text: Vec<String> = core::around(ring, &xi, i, n).into_iter().enumerate().zip(found).map(|(w, (n, _))| format!("{} = ({})", screen_name(n), one(w))).collect();
        format!("成り立つときの例: {}", text.join("、"))
    }).filter(|t| t.chars().count() <= 160);
    Ok((Asked { gaps, example, letters, now: Some(changed), reason, about: format!("{k} 本の外積に分けられるのは、係数の関係式がすべて 0 のときだけ"), fine: format!("係数の関係式がすべて 0 になるので、{k} 本の外積に分けられます"), notes: Vec::new() }, xi))
}

/// 係数を、スライダーの今の値の数に（決めていない文字があれば None）
pub(super) fn number_terms(r: &Reader, x: &Ext<C>) -> Option<BTreeMap<Vec<usize>, Rat>> {
    let all: Option<BTreeMap<_, _>> = x.terms.iter().map(|(i, c)| Some((i.clone(), r.s.rational(&r.s.at_sliders(c, r.sheet.params)?)?))).collect();
    all.map(|m| m.into_iter().filter(|x| !x.1.is_zero()).collect_tree())
}

/// 2 次の元の、番号 4 つの関係式 $p_{ab}p_{cd}-p_{ac}p_{bd}+p_{ad}p_{bc}$ の文と、値
pub(super) fn relation(r: &Reader, x: &Ext<C>, i: &[usize], j: &[usize], name: &str) -> Option<(String, String)> {
    let mut all: Vec<usize> = i.iter().chain(j).copied().collect();
    all.sort_unstable();
    all.dedup();
    let (&[a, b, c, d], 2) = (all.as_slice(), i.len()) else { return None };
    let at = |p: usize, q: usize| x.at(&r.s.ring, &[p, q]);
    let ring = &r.s.ring;
    let value = ring.add(&ring.sub(&ring.mul(&at(a, b), &at(c, d)), &ring.mul(&at(a, c), &at(b, d))), &ring.mul(&at(a, d), &at(b, c)));
    let p = |p: usize, q: usize| if q < 9 { format!("{name}{}{}", below(p + 1), below(q + 1)) } else { format!("{name}({}, {})", p + 1, q + 1) };
    Some((format!("{}{} − {}{} + {}{}", p(a, b), p(c, d), p(a, c), p(b, d), p(a, d), p(b, c)), Style::Plain.coef(&r.s, &value)))
}

/// 動く文字について 1 次の等式: 文字を消した後に残る式が、すべて 0 か
fn solved(r: &Reader, found: &[(String, Value)], ids: &BTreeSet<u32>, rows: Rows, dual: bool) -> Got<Asked> {
    let ring = &r.s.ring;
    let base = &ring.base;
    let ids: Vec<u32> = ids.iter().copied().collect();
    if ids.len() * rows.len() > MANY {
        return Err(Halt::Big);
    }
    let mut table: Vec<(Vec<Rat>, C)> = Vec::new();
    let mut slid = false;
    for parts in rows.values() {
        let mut row = vec![Rat::ZERO; ids.len()];
        let mut rest = C::default();
        for (m, c) in parts {
            let Some((id, _)) = m.first() else {
                rest = ring.neg(c);
                continue;
            };
            let q = match r.s.rational(c) {
                Some(q) => q,
                None => {
                    slid = true;
                    r.s.at_sliders(c, r.sheet.params).and_then(|c| r.s.rational(&c)).ok_or_else(|| Halt::Say("動く文字の係数に、決めていない文字があると調べられません。値を決めてください".into()))?
                }
            };
            row[ids.iter().position(|x| x == id).unwrap_or(0)] = q;
        }
        table.push((row, rest));
    }
    if slid {
        // 係数にスライダーがあるので、右も今の値で
        for (_, c) in &mut table {
            *c = r.s.at_sliders(c, r.sheet.params).ok_or(Halt::Big)?;
        }
    }
    let mut pivots: Vec<usize> = Vec::new();
    for col in 0..ids.len() {
        let top = pivots.len();
        let Some(at) = (top..table.len()).find(|i| !table[*i].0[col].is_zero()) else { continue };
        table.swap(top, at);
        let by = base.inv(&table[top].0[col]);
        let (row, rest) = (table[top].0.iter().map(|x| base.mul(x, &by)).collect::<Vec<_>>(), ring.mul(&ring.number(by), &table[top].1));
        for (i, (other, value)) in table.iter_mut().enumerate() {
            let f = other[col].clone();
            if i == top || f.is_zero() {
                continue;
            }
            let f = base.neg(&f);
            other.iter_mut().zip(&row).for_each(|(x, y)| *x = base.add(x, &base.mul(y, &f)));
            *value = ring.add(value, &ring.mul(&ring.number(f), &rest));
        }
        table[top] = (row, rest);
        pivots.push(col);
    }
    if r.s.stopped() {
        return Err(Halt::Big);
    }
    let gaps: Vec<Gap> = table[pivots.len()..].iter().map(|(_, c)| ("動く文字を消した後に残る式".to_string(), c.clone())).collect();
    let mut example = Vec::new();
    let mut now = Some(slid);
    if answer::spread(r, gaps.clone()).is_empty() {
        let mut value: BTreeMap<u32, C> = ids.iter().map(|v| (*v, C::default())).collect_tree();
        pivots.iter().zip(&table).for_each(|(col, (_, c))| {
            value.insert(ids[*col], c.clone());
        });
        let put = |c: &C| ids.iter().fold(c.clone(), |c, v| ring.replace(&c, *v, &value[v]));
        for (n, x) in found {
            let text = match x {
                Value::Num(c) => Style::Plain.coef(&r.s, &put(c)),
                Value::Elem(e) if e.is_degree(1) && !dual && !e.dual => format!("({})", e.components(&r.s, e.dim.unwrap_or(0)).iter().map(|c| Style::Plain.coef(&r.s, &put(c))).collect::<Vec<_>>().join(", ")),
                Value::Elem(e) => {
                    let mut y = Ext::zero();
                    e.x.terms.iter().for_each(|(k, c)| y.put(ring, k.clone(), put(c)));
                    Style::Plain.elem(&r.s, &Elem { x: y, ..e.clone() })
                }
                _ => return Err(Halt::Not),
            };
            example.push(format!("{} = {text}", screen_name(n)));
        }
        if !slid {
            now = None;
        }
    }
    Ok(Asked { gaps, example, letters: None, now, reason: Some("動く文字の 1 次の連立方程式に、解がありません".into()), about: "動く文字の 1 次の連立方程式に解があるか".into(), fine: "動く文字の 1 次の連立方程式に解があります".into(), notes: Vec::new() })
}

// ---- 階数と小行列式 ----

/// ⇔ の片側
enum Side {
    Known(bool),
    /// `rank M ≥ k`（`turned` なら、その否定）。`by_minors` は、$\Lambda^kM\ne0$ の形で書いた側か
    Rank { m: Matrix<C>, k: usize, turned: bool, by_minors: bool },
}

/// $\operatorname{rank}A\ge k\iff\Lambda^kA\ne0$ の形の文
fn equivalence(r: &Reader, t: &Scan) -> Got<Option<Shown>> {
    let (mut a, b) = unwrapped(t, 0, t.len_tokens());
    // ∀k∈ℕ は、階数が変わりうる所まで調べる
    let mut env = Env::new();
    let mut names = Vec::new();
    let mut counter: Option<String> = None;
    while t.tok(a) == Some(&Tok::Op("forall".into())) {
        let close = t.close(a + 1).filter(|e| *e < b).ok_or(Halt::Not)?;
        if let (Some(Tok::Var(k)), Some(Tok::Sym('∈')), Some(Tok::Sym('ℕ')), true) = (t.tok(a + 2), t.tok(a + 3), t.tok(a + 4), close == a + 5) {
            counter = Some(k.clone());
            names.push(screen_name(k));
            a = close + 1;
            if t.tok(a) == Some(&Tok::Comma) {
                a += 1;
            }
            continue;
        }
        let next = answer::quantified(r, t, a, b, &mut env, &mut names)?;
        if next == a {
            return Err(Halt::Not);
        }
        a = next;
    }
    let (a, b) = unwrapped(t, a, b);
    let [mid] = marks(t, a, b, |x| matches!(x, Tok::Sym('⇔' | '⇒')))[..] else { return Err(Halt::Not) };
    let both = t.tok(mid) == Some(&Tok::Sym('⇔'));
    let mut top = 0;
    let mut at = 0;
    let mut used = Used::default();
    loop {
        let mut env = env.clone();
        if let Some(k) = &counter {
            env.insert(k.clone(), Value::Num(super::scalar::plain(at)));
        }
        let (p, q) = (side(r, t, unwrapped(t, a, mid), &env)?, side(r, t, unwrapped(t, mid + 1, b), &env)?);
        r.sure.set(true);
        for s in [&p, &q] {
            if let Side::Rank { m, .. } = s {
                top = top.max(m.rows.len().min(m.cols));
            }
        }
        let place = counter.as_ref().map_or(String::new(), |k| format!("{} = {at} のとき、", screen_name(k)));
        if let Some(why) = compared(r, p, q, both, &mut used)? {
            return Ok(Some(Shown { kind: format!("成り立たない（偽）。{place}{why}"), ..Shown::default() }));
        }
        // 小さいほうの大きさ + 1 から先は、どの k でも両側とも偽のまま
        if counter.is_none() || at > top as i64 {
            break;
        }
        at += 1;
    }
    let mut notes = Vec::new();
    if used.theorem {
        notes.push("成分が文字のままなので、定理で: 階数が k 以上 ⇔ k 次の小行列式（Λᵏ の成分）のどれかが 0 でない".into());
    }
    if used.numbers {
        notes.push("左右を別々に計算（階数は掃き出し、Λᵏ は小行列式）".into());
    }
    if used.now {
        notes.push("スライダーの今の値で調べた答えです".into());
    }
    let scope = if names.is_empty() { String::new() } else { format!("。どの {} でも", names.join(", ")) };
    Ok(Some(Shown { kind: format!("成り立つ（真）{scope}"), notes, ..Shown::default() }))
}

#[derive(Default)]
struct Used {
    theorem: bool,
    numbers: bool,
    now: bool,
}

/// 等号・不等号の片側 1 つ
fn side(r: &Reader, t: &Scan, (a, b): (usize, usize), env: &Env) -> Got<Side> {
    let [k] = marks(t, a, b, |x| matches!(x, Tok::Rel(_) | Tok::Sym('≠')))[..] else { return Err(Halt::Not) };
    let rel = t.tok(k).cloned().ok_or(Halt::Not)?;
    // 0≠Λ²A・2≤rank A は、左右を入れ替えた形で読む
    let headed = |k: usize, w: &str| t.tok(k) == Some(&Tok::Op(w.into()));
    let (l, m) = ((a, k), (k + 1, b));
    let turn = headed(m.0, "rank") || headed(m.0, "det") || matches!(r.range(t, m.0, m.1, env), Ok(Value::Map(_)));
    let (l, m, rel) = if turn {
        let rel = match rel {
            Tok::Rel(Rel::Lt) => Tok::Rel(Rel::Gt),
            Tok::Rel(Rel::Le) => Tok::Rel(Rel::Ge),
            Tok::Rel(Rel::Gt) => Tok::Rel(Rel::Lt),
            Tok::Rel(Rel::Ge) => Tok::Rel(Rel::Le),
            x => x,
        };
        (m, l, rel)
    } else {
        (l, m, rel)
    };
    let Value::Num(right) = r.range(t, m.0, m.1, env)? else { return Err(Halt::Not) };
    // 命令の相手が、l の全部か
    let inside = || -> Option<Value> {
        let mut at = l.0 + 1;
        let v = r.operand(t, &mut at, l.1, env).ok()?;
        (at == l.1).then_some(v)
    };
    if headed(l.0, "rank") {
        let Some(v) = inside() else { return Err(Halt::Not) };
        let m = r.cells(&v)?;
        let j = r.whole(&Value::Num(right), "階数と比べる数")?;
        let least = |k: i64, turned: bool| Side::Rank { m: m.clone(), k: k.max(0) as usize, turned, by_minors: false };
        return Ok(match rel {
            Tok::Rel(Rel::Ge) => least(j, false),
            Tok::Rel(Rel::Gt) => least(j + 1, false),
            Tok::Rel(Rel::Lt) => least(j, true),
            Tok::Rel(Rel::Le) => least(j + 1, true),
            Tok::Rel(Rel::Eq) if j == m.rows.len().min(m.cols) as i64 => least(j, false),
            Tok::Rel(Rel::Eq) if j == 0 => least(1, true),
            Tok::Rel(Rel::Eq) => match r.rank(&m) {
                Some(k) => Side::Known(k as i64 == j),
                None => return say("成分が文字のままの階数は、≥ か < で書いてください"),
            },
            _ => return Err(Halt::Not),
        });
    }
    let turned = match rel {
        Tok::Sym('≠') => false,
        Tok::Rel(Rel::Eq) => true,
        _ => return Err(Halt::Not),
    };
    if headed(l.0, "det") && r.s.ring.is_zero(&right) {
        if let Some(Value::Map(m)) = inside() {
            if let Some(m) = m.table(&r.s)?.filter(|m| m.rows.len() == m.cols) {
                return Ok(Side::Rank { k: m.cols, m, turned, by_minors: true });
            }
        }
    }
    match r.range(t, l.0, l.1, env)? {
        Value::Map(m) if r.s.ring.is_zero(&right) => match (&m.how, m.grade) {
            (How::Induced(x), Grade::K(k)) => Ok(Side::Rank { m: x.clone(), k, turned, by_minors: true }),
            (How::Table(x), Grade::K(_)) => Ok(Side::Rank { m: x.clone(), k: 1, turned, by_minors: true }),
            _ => Err(Halt::Not),
        },
        Value::Num(c) => match r.s.rational(&r.s.ring.sub(&c, &right)) {
            Some(q) => Ok(Side::Known(q.is_zero() == turned)),
            None => Err(Halt::Not),
        },
        _ => Err(Halt::Not),
    }
}

/// 片側の真偽（成分が数のとき）と、その説明
fn truth(r: &Reader, s: &Side) -> Got<Option<(bool, String)>> {
    Ok(match s {
        Side::Known(v) => Some((*v, String::new())),
        Side::Rank { m, k, turned, by_minors: false } => r.rank(m).map(|n| ((n >= *k) != *turned, format!("階数は {n}"))),
        Side::Rank { m, k, turned, by_minors: true } => {
            if m.rows.iter().flatten().any(|c| r.s.rational(c).is_none()) {
                return Ok(None);
            }
            let Some(t) = Map { grade: Grade::K(*k), how: How::Induced(m.clone()) }.table(&r.s)? else { return Ok(None) };
            let some = t.rows.iter().flatten().any(|c| !r.s.ring.is_zero(c));
            let word = if t.rows.is_empty() || t.cols == 0 { "は無い（大きさ 0）" } else if some { "に 0 でないものがある" } else { "はすべて 0" };
            Some((some != *turned, format!("{k} 次の小行列式{word}")))
        }
    })
}

/// 2 つの側が合うか。合わなければ、その理由
fn compared(r: &Reader, p: Side, q: Side, both: bool, used: &mut Used) -> Got<Option<String>> {
    let agree = |a: bool, b: bool| if both { a == b } else { !a || b };
    let judge = |p: &Side, q: &Side| -> Got<Option<Option<String>>> {
        let (Some((a, x)), Some((b, y))) = (truth(r, p)?, truth(r, q)?) else { return Ok(None) };
        let word = |v: bool| if v { "真" } else { "偽" };
        let part = |w: &str, v: bool, why: String| if why.is_empty() { format!("{w}は{}", word(v)) } else { format!("{w}は{}（{}）", word(v), why) };
        Ok(Some((!agree(a, b)).then(|| format!("{}、{}", part("左", a, x), part("右", b, y)))))
    };
    if let Some(done) = judge(&p, &q)? {
        used.numbers = true;
        return Ok(done);
    }
    // 成分が文字のまま: どちらも同じ行列の「階数が k 以上」（かその否定）なら、定理で
    if let (Side::Rank { m, k, turned, .. }, Side::Rank { m: n, k: j, turned: other, .. }) = (&p, &q) {
        if m == n {
            let full = m.rows.len().min(m.cols);
            let (k, j) = (*k.min(&(full + 1)), *j.min(&(full + 1)));
            // rank ≥ k は、k が大きいほど狭い
            let always = match (both, turned, other) {
                (true, a, b) => a == b && k == j,
                (false, false, false) => k >= j,
                (false, true, true) => k <= j,
                (false, false, true) => j > full || k > full,
                (false, true, false) => k == 0 || j == 0,
            };
            if always {
                used.theorem = true;
                return Ok(None);
            }
        }
    }
    // スライダーの今の値で
    let at = |s: &Side| -> Side {
        match s {
            Side::Known(v) => Side::Known(*v),
            Side::Rank { m, k, turned, by_minors } => {
                let rows = m.rows.iter().map(|row| row.iter().map(|c| r.s.at_sliders(c, r.sheet.params).unwrap_or_else(|| c.clone())).collect()).collect();
                Side::Rank { m: Matrix::new(rows, m.cols), k: *k, turned: *turned, by_minors: *by_minors }
            }
        }
    };
    let (p, q) = (at(&p), at(&q));
    if let Some(done) = judge(&p, &q)? {
        used.now = true;
        [&p, &q].iter().for_each(|s| if let Side::Rank { .. } = s { r.sheet.params.keys().for_each(|n| r.note(n)) });
        return Ok(done);
    }
    // 文字に小さい整数を入れて、合わない所を探す
    let ids: BTreeSet<u32> = [&p, &q].iter().flat_map(|s| match s {
        Side::Rank { m, .. } => m.rows.iter().flatten().flat_map(|c| c.letters()).collect::<Vec<_>>(),
        _ => Vec::new(),
    }).collect();
    let ids: Vec<u32> = ids.into_iter().collect();
    let tries = if ids.len() <= 6 { 3usize.pow(ids.len() as u32) } else { 729 };
    let mut seed = 1usize;
    for code in 0..tries {
        // 文字が多いときは、決まった並びの組だけ
        let digits: Vec<i64> = if ids.len() <= 6 {
            (0..ids.len()).map(|i| (code / 3usize.pow(i as u32) % 3) as i64).collect()
        } else {
            (0..ids.len()).map(|_| { seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % 2_147_483_648; ((seed >> 16) % 3) as i64 }).collect()
        };
        let put = |s: &Side| match s {
            Side::Known(v) => Side::Known(*v),
            Side::Rank { m, k, turned, by_minors } => {
                let rows = m.rows.iter().map(|row| row.iter().map(|c| ids.iter().zip(&digits).fold(c.clone(), |c, (v, x)| r.s.ring.replace(&c, *v, &r.s.int(*x)))).collect()).collect();
                Side::Rank { m: Matrix::new(rows, m.cols), k: *k, turned: *turned, by_minors: *by_minors }
            }
        };
        if let Some(Some(why)) = judge(&put(&p), &put(&q))? {
            // 文字が多いときは、0 でないものだけ
            let many = ids.len() > 6;
            let rest = if many { "（ほかの文字は 0）" } else { "" };
            let place: Vec<String> = ids.iter().zip(&digits).filter(|x| !many || *x.1 != 0).map(|(v, x)| format!("{} = {x}", Style::Plain.coef(&r.s, &letter(*v)))).collect();
            return Ok(Some(format!("{}{rest} のとき、{why}", place.join(", "))));
        }
        if r.s.stopped() {
            break;
        }
    }
    say("真か偽か、この方法では決められません（小さい整数を入れて調べた所では合っていますが、どの値でもとは示せません）")
}

fn letter(v: u32) -> C {
    C { terms: BTreeMap::from([(vec![(v, 1)], Rat::ONE)]) }
}

/// 0 でない多項式の、値が 0 にならない小さい整数の組と、その値（長い差の式の代わりに見せる）
pub(super) fn counterexample(r: &Reader, c: &C) -> Option<(String, String)> {
    if r.s.opaque(c) {
        return None;
    }
    let mut left = c.clone();
    let mut at = Vec::new();
    for v in c.letters() {
        // 1 文字ずつ、多項式が 0 にならない値に。文字の次数より多くの値を試せば、必ず見つかる
        let (k, next) = (0..=16).map(|k| (k, r.s.ring.replace(&left, v, &r.s.int(k)))).find(|x| !r.s.ring.is_zero(&x.1))?;
        left = next;
        if k != 0 {
            at.push(format!("{} = {k}", Style::Plain.coef(&r.s, &letter(v))));
        }
    }
    let rest = if at.len() < c.letters().len() { "（ほかの文字は 0）" } else { "" };
    Some((format!("{}{rest}", at.join(", ")), Style::Plain.coef(&r.s, &left)))
}

/// 数だけの等式の、両辺の値（`左辺は 5、右辺は 5`）。階数・トレースの行の、真の答えに書き足す
pub(super) fn both_sides(r: &Reader) -> Option<String> {
    let sides = r.sides.borrow();
    let (a, b) = sides.as_ref()?;
    let number = |v: &Value| match v {
        Value::Num(c) => r.s.rational(c).map(|q| Style::Plain.rat(&q)),
        _ => None,
    };
    let (a, b) = (number(a)?, number(b)?);
    (a.chars().count() + b.chars().count() < 60).then(|| format!(": 左辺は {a}、右辺は {b}"))
}

/// 双対の基底 $e^i$ を使う一覧か（行の順によらない。web の `exteriorRows.ts` の `dualNames` と同じ見分け）
pub(super) struct Dual {
    /// $e^i(e_j)=\delta_{ij}$ の行がある
    rule: bool,
    /// 使い方から分かる双対の元の名前（$\alpha(e_1)$・$\alpha\wedge\beta$・$\alpha\in V^*$ のある、$\alpha=2e^1-e^3$ の α）
    names: Option<BTreeSet<String>>,
}

impl Dual {
    /// この行の $e^i$ を、全部双対の基底と読むか
    pub fn given(&self, line: &str) -> bool {
        self.rule || self.names.is_some() && (covector(line).is_some() || line.contains("^(∗)"))
    }

    /// $\alpha=2e^1-e^3\in V^*$ の、決める所だけの文（双対の元と読むので、所属は書いたとおり）
    pub fn untailed(&self, line: &str) -> Option<String> {
        covector(line).filter(|_| self.given(line))?;
        let s = Scan::new(line)?;
        s.find_outside(|t| *t == Tok::Sym('∈')).map(|k| s.chars(0, s.start(k)))
    }
}

/// 太字・内積の書き方の決まりの行 `{vec_e}^(i)({vec_e}_(j))=…`・`@dot(e^(i),e_(j))=…` を、`e^(i)(e_(j))=…` に
pub(super) fn pairing(line: &str) -> String {
    let l: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(rest) = l.strip_prefix("{vec_e}^(").filter(|r| r.contains(")({vec_e}_")) {
        return format!("e^({rest}");
    }
    if let Some((a, b)) = l.strip_prefix("@dot(").and_then(|r| r.split_once(")=")).and_then(|(x, b)| Some((x.split_once(',')?, b))).filter(|((x, y), _)| x.contains("e^(") && y.contains("e_(") || x.contains("e}^(") && y.contains("e}_(")) {
        return format!("{}({})={b}", a.0.replace("{vec_e}^", "e^"), a.1);
    }
    line.to_string()
}

/// $\alpha=2e^1-e^3$ の形（数の倍の $e^k$ の和と外積だけ。後ろに $\in V^*$ があってもよい）なら、その名前
fn covector(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) else { return None };
    let end = s.find_outside(|t| *t == Tok::Sym('∈')).unwrap_or(s.len_tokens());
    let (mut k, mut found) = (2, false);
    while k < end {
        match s.tok(k)? {
            Tok::Const(crate::parser::Constant::E) if s.tok(k + 1) == Some(&Tok::Caret) && s.close(k + 2) == Some(k + 4) && matches!(s.tok(k + 3), Some(Tok::Num(x)) if x.fract() == 0.0 && *x >= 1.0) => {
                found = true;
                k += 5;
            }
            Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::RParen | Tok::Sym('∧') => k += 1,
            _ => return None,
        }
    }
    (found && !matches!(name.as_str(), "x" | "y" | "z")).then(|| name.clone())
}

pub(super) fn dual_context(lines: &[String]) -> Dual {
    let rows: Vec<String> = lines.iter().map(|l| pairing(l).chars().filter(|c| !c.is_whitespace()).collect()).collect();
    if !rows.iter().any(|l| l.contains("e^(")) {
        return Dual { rule: false, names: None };
    }
    let rule = rows.iter().any(|l| l.starts_with("e^(") && l.contains(")=") && (l.contains(")(e_") || l.contains(")({vec_e}_")));
    let own: BTreeSet<String> = rows.iter().filter_map(|l| covector(l)).collect();
    let evidence = |l: &String| {
        let Some(s) = Scan::new(l) else { return false };
        let name = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if own.contains(v));
        let basis = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if v == "vec_e" || v == "e" || super::read::unit(v).is_some()) || s.tok(k) == Some(&Tok::Const(crate::parser::Constant::E)) && s.tok(k + 1) == Some(&Tok::Sub);
        let member = s.find_outside(|t| matches!(t, Tok::Sym('∈' | '⊂' | '⊆'))).filter(|_| l.ends_with("^(∗)"));
        member.is_some_and(|m| l.split(['∈', '⊂', '⊆']).next().is_some_and(|a| a.contains("e^(")) || m == 1 && name(0))
            || (0..s.len_tokens()).any(|k| name(k) && (s.tok(k + 1) == Some(&Tok::LParen) && basis(k + 2) || s.tok(k + 1) == Some(&Tok::Sym('∧')) && name(k + 2)))
    };
    let names = rows.iter().any(evidence).then_some(own);
    Dual { rule, names }
}

/// 双対の基底 $e^i$ を、名前 `{co_e}_(i)` に書き直した文。自然対数の底のべき $e^2$ と分ける:
///
/// - `e^i(e_j)=δ_ij` の行がある一覧では、番号が正の整数か文字の $e^i$ は全部
/// - その行が無ければ、∧ でつないだ両側が $e^i$ と数だけの所 `(e^1+2e^2)∧e^3` と、基本のベクトルを入れた `e^1(e_2)`
pub(super) fn rewritten(line: &str, given: bool) -> Option<String> {
    if !line.contains("e^(") {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    // e^(i) の位置と、番号の範囲
    let index = |k: usize| -> Option<(usize, usize)> {
        if s.tok(k) != Some(&Tok::Const(crate::parser::Constant::E)) || s.tok(k + 1) != Some(&Tok::Caret) || s.close(k + 2) != Some(k + 4) {
            return None;
        }
        match s.tok(k + 3)? {
            Tok::Num(x) if x.fract() == 0.0 && *x >= 1.0 => Some((k + 3, k + 4)),
            Tok::Var(v) if matches!(v.as_str(), "i" | "j" | "k" | "l" | "m") => Some((k + 3, k + 4)),
            _ => None,
        }
    };
    let basis = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if v == "vec_e" || super::read::unit(v).is_some());
    let mut picked: BTreeSet<usize> = BTreeSet::new();
    if given {
        picked.extend((0..n).filter(|k| index(*k).is_some()));
    } else {
        // 基本のベクトルを入れた形
        if !line.contains('∧') {
            picked.extend((0..n).filter(|k| index(*k).is_some() && s.tok(k + 5) == Some(&Tok::LParen) && basis(k + 6)));
        }
        // ∧ の両側の因子（同じ深さの、+・−・=・括弧の端まで）
        let factor = |from: usize, step: i64| -> Vec<usize> {
            let mut out = Vec::new();
            let mut k = from as i64;
            let mut depth = 0i32;
            while (0..n as i64).contains(&k) {
                let at = k as usize;
                let (up, down) = (matches!(s.tok(at), Some(Tok::LParen)), matches!(s.tok(at), Some(Tok::RParen)));
                let (up, down) = if step > 0 { (up, down) } else { (down, up) };
                if depth == 0 && (down || matches!(s.tok(at), Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Sym(_)))) {
                    break;
                }
                depth += i32::from(up) - i32::from(down);
                out.push(at);
                k += step;
            }
            out
        };
        for w in (0..n).filter(|k| s.tok(*k) == Some(&Tok::Sym('∧'))) {
            let sides = [factor(w.wrapping_sub(1).min(n), -1), factor(w + 1, 1)];
            // 因子は、e^i・数・文字 1 つの係数だけ
            let pure = |f: &Vec<usize>| f.iter().any(|k| index(*k).is_some()) && f.iter().all(|k| !basis(*k) && !matches!(s.tok(*k), Some(Tok::Op(_) | Tok::LMat)));
            if sides.iter().all(pure) {
                picked.extend(sides.iter().flatten().filter(|k| index(**k).is_some()));
            }
        }
    }
    if picked.is_empty() {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in picked {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{{{}}}_(", super::read::DUAL));
        out.push_str(&s.chars(s.start(k + 3), s.end(k + 3)));
        out.push(')');
        from = s.start(k + 4) + 1;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 写像の中身を開いている間の印（捨てると 1 つ戻る）
struct Opening<'a>(&'a std::cell::RefCell<Vec<String>>);

impl Drop for Opening<'_> {
    fn drop(&mut self) {
        self.0.borrow_mut().pop();
    }
}
