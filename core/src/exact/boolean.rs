//! 命題論理の式の簡約と真理値表（計画 `docs/plan-exact-areas.md` の DM3）。
//!
//! 1. 行が命題論理の式か見分ける（[`crate::logic::propositional`]: 原子が全部、定義されていない名前か ⊤・⊥）
//! 2. 変数（8 個まで）の全部の組で値を求め、真理値表を作る
//! 3. Quine–McCluskey で主項を全部作り、真になる組を全部覆う主項の組のうち「項の数 → 文字の数」が最小のものを、
//!    分枝限定法で探す（必須の主項は、覆う主項が 1 つしかない組として最初に決まる）
//! 4. 照らし合わせ: 答えの選言標準形の真理値表が、元の式の真理値表と全部の行で同じこと
//!
//! 答えの形: 項は文字の少ない順、同じ数なら変数の名前の順に「肯定 → 否定 → 無し」で並べる。項が 2 つ以上なら、文字が 2 つ以上の項は括弧で囲む。
//! 恒真は ⊤、恒偽は ⊥

use super::{Outcome, Report};
use crate::eval::Params;
use crate::parser::{Formula, SetE};
use std::collections::HashSet;

/// 扱う変数の数の上限（計画の「変数 8 個まで」）
pub const MAX_VARS: usize = 8;

/// 真理値表。`values[r]` は行 r の式の値。
/// 論理記号の行（`circuit` が false）: 行 r で変数 k（`vars` の順）が真なのは、r の上から k 番目のビット（2^(n−1−k) の位）が 0 のとき
/// （1 行目が全部真、最後の行が全部偽。教科書の T を先に書く表）。
/// 回路の記法の行（`circuit` が true。文書 9 の D3）: 行 r は最小項の番号 r（000 の行から。変数 k はビット 2^(n−1−k)）、0・1 で書く
#[derive(Debug, Clone, PartialEq)]
pub struct Truth {
    /// 変数の LaTeX
    pub vars: Vec<String>,
    pub values: Vec<bool>,
    /// 回路の記法の表（0・1、000 の行から）
    pub circuit: bool,
    /// ドントケアの行（空なら無し）
    pub dc: Vec<bool>,
}

impl Truth {
    /// 行 r で変数 k が真か
    pub fn var_value(&self, r: usize, k: usize) -> bool {
        let n = self.vars.len();
        let b = (r >> (n - 1 - k)) & 1;
        if self.circuit {
            b == 1
        } else {
            b == 0
        }
    }

    /// 画面に渡す文字列: 1 行目は変数の LaTeX をタブで区切ったもの（回路の記法なら先頭に `!`）、
    /// 2 行目から行ごとに「変数の値 … 式の値」を T・F（回路の記法は 0・1、ドントケアは X）で
    pub fn encode(&self) -> String {
        let n = self.vars.len();
        let (t, f) = if self.circuit { ('1', '0') } else { ('T', 'F') };
        let mut s = if self.circuit { "!".to_string() } else { String::new() };
        s.push_str(&self.vars.join("\t"));
        for (r, v) in self.values.iter().enumerate() {
            s.push('\n');
            for k in 0..n {
                s.push(if self.var_value(r, k) { t } else { f });
            }
            s.push(if self.dc.get(r).copied().unwrap_or(false) {
                'X'
            } else if *v {
                t
            } else {
                f
            });
        }
        s
    }
}

/// 項（文字の「かつ」）。`mask` の立ったビットの変数は項に無い。ほかのビットの変数は、`bits` のビットが 1 なら肯定、0 なら否定。
/// ビット k（2^(n−1−k) の位）が変数 k
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Implicant {
    pub bits: u16,
    pub mask: u16,
}

impl Implicant {
    fn covers(&self, m: u16) -> bool {
        m & !self.mask == self.bits
    }

    fn literals(&self, n: usize) -> u32 {
        n as u32 - self.mask.count_ones()
    }
}

/// 最小の選言標準形
#[derive(Debug, Clone, PartialEq)]
pub struct Dnf {
    pub n: usize,
    /// 項（並べた後）。空なら恒偽、`mask` が全部立った項 1 つなら恒真
    pub terms: Vec<Implicant>,
}

impl Dnf {
    /// 組 m（ビット k が変数 k の真偽）での値
    pub fn value(&self, m: u16) -> bool {
        self.terms.iter().any(|t| t.covers(m))
    }

    pub fn literal_count(&self) -> u32 {
        self.terms.iter().map(|t| t.literals(self.n)).sum()
    }
}

/// 変数の真偽の組 m（ビット 2^(n−1−k) が変数 k）
pub fn bit(n: usize, k: usize) -> u16 {
    1 << (n - 1 - k)
}

/// 真になる組（ビット k が変数 k の真偽）の一覧。命題論理の式でなければ Err
pub fn minterms(f: &Formula, vars: &[String]) -> Result<Vec<u16>, String> {
    let n = vars.len();
    if n > MAX_VARS {
        return Err(format!("変数が {MAX_VARS} 個を超える論理式は扱いません（{n} 個）"));
    }
    let mut out = Vec::new();
    for m in 0..(1u32 << n) as u16 {
        let value = |name: &str| vars.iter().position(|v| v == name).map(|k| m & bit(n, k) != 0);
        match crate::logic::truth_value(f, &value) {
            Some(true) => out.push(m),
            Some(false) => {}
            None => return Err("命題論理の式ではありません".into()),
        }
    }
    Ok(out)
}

/// 主項を全部作る（Quine–McCluskey: 1 つの変数だけ違う項を組にして、その変数を消す）
pub fn prime_implicants(n: usize, on: &[u16]) -> Vec<Implicant> {
    let mut level: HashSet<Implicant> = on.iter().map(|&m| Implicant { bits: m, mask: 0 }).collect();
    let mut primes = Vec::new();
    while !level.is_empty() {
        let mut next = HashSet::new();
        let mut used = HashSet::new();
        for t in &level {
            for k in 0..n {
                let b = bit(n, k);
                if t.mask & b != 0 || t.bits & b != 0 {
                    continue;
                }
                let partner = Implicant { bits: t.bits | b, mask: t.mask };
                if level.contains(&partner) {
                    used.insert(*t);
                    used.insert(partner);
                    next.insert(Implicant { bits: t.bits, mask: t.mask | b });
                }
            }
        }
        primes.extend(level.iter().filter(|t| !used.contains(t)).copied());
        level = next;
    }
    primes.sort_by_key(|t| (t.mask, t.bits));
    primes
}

/// 小さな集合（ビットの並び）
#[derive(Clone, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(len: usize) -> Bits {
        Bits(vec![0; len.div_ceil(64).max(1)])
    }
    fn set(&mut self, k: usize) {
        self.0[k / 64] |= 1 << (k % 64);
    }
    fn clear(&mut self, k: usize) {
        self.0[k / 64] &= !(1 << (k % 64));
    }
    fn has(&self, k: usize) -> bool {
        self.0[k / 64] >> (k % 64) & 1 == 1
    }
    fn is_empty(&self) -> bool {
        self.0.iter().all(|w| *w == 0)
    }
    /// self ∩ mask ⊆ other ∩ mask
    fn subset_within(&self, other: &Bits, mask: &Bits) -> bool {
        self.0.iter().zip(&other.0).zip(&mask.0).all(|((a, b), m)| a & m & !b == 0)
    }
    fn eq_within(&self, other: &Bits, mask: &Bits) -> bool {
        self.0.iter().zip(&other.0).zip(&mask.0).all(|((a, b), m)| (a ^ b) & m == 0)
    }
    fn meets_within(&self, other: &Bits, mask: &Bits) -> bool {
        self.0.iter().zip(&other.0).zip(&mask.0).any(|((a, b), m)| a & b & m != 0)
    }
    fn count_within(&self, mask: &Bits) -> u32 {
        self.0.iter().zip(&mask.0).map(|(a, m)| (a & m).count_ones()).sum()
    }
    fn minus(&mut self, other: &Bits) {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a &= !b);
    }
    fn union(&mut self, other: &Bits) {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a |= b);
    }
    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().enumerate().flat_map(|(i, &w)| (0..64).filter(move |b| w >> b & 1 == 1).map(move |b| i * 64 + b))
    }
}

/// 探索の途中の状態: まだ覆っていない組・まだ使える主項・選んだ主項
#[derive(Clone)]
struct Node {
    left: Bits,
    active: Bits,
    chosen: Vec<usize>,
    lits: u32,
}

/// 分枝限定法で探す最小の被覆（項の数 → 文字の数）。各節で、必須の主項を選び、支配される組・主項を除いてから分ける。
/// 下限は、覆う主項を共有しない組の集まり（どれも別の項が要る）の大きさ
struct Search {
    /// 主項ごとに覆う組（`on` の番号）
    covers: Vec<Bits>,
    /// 組ごとに、それを覆う主項
    covering: Vec<Bits>,
    lits: Vec<u32>,
    best: Option<(usize, u32, Vec<usize>)>,
    work: u64,
    limit: u64,
}

impl Search {
    fn charge(&mut self, n: u64) -> Result<(), ()> {
        self.work += n;
        if self.work > self.limit {
            Err(())
        } else {
            Ok(())
        }
    }

    /// 必須の主項・支配で縮める。覆えない組が残れば false
    fn reduce(&mut self, s: &mut Node) -> Result<bool, ()> {
        loop {
            let mut changed = false;
            // 必須: 覆う主項が 1 つしか無い組
            let lefts: Vec<usize> = s.left.iter().collect();
            self.charge(lefts.len() as u64)?;
            for m in lefts {
                if !s.left.has(m) {
                    continue;
                }
                match self.covering[m].count_within(&s.active) {
                    0 => return Ok(false),
                    1 => {
                        let p = self.covering[m].iter().find(|&p| s.active.has(p)).unwrap_or(0);
                        s.chosen.push(p);
                        s.lits += self.lits[p];
                        s.left.minus(&self.covers[p]);
                        s.active.clear(p);
                        changed = true;
                    }
                    _ => {}
                }
            }
            if changed {
                continue;
            }
            // 主項の支配: 覆う組が別の主項に含まれ、文字が多いか同じなら除く（同じ組なら番号の大きいほう）
            let act: Vec<usize> = s.active.iter().collect();
            self.charge((act.len() * act.len()) as u64)?;
            for &p in &act {
                if self.covers[p].count_within(&s.left) == 0 {
                    s.active.clear(p);
                    changed = true;
                    continue;
                }
                let dominated = act.iter().any(|&q| {
                    q != p
                        && s.active.has(q)
                        && self.lits[q] <= self.lits[p]
                        && self.covers[p].subset_within(&self.covers[q], &s.left)
                        && (self.lits[q] < self.lits[p] || !self.covers[q].subset_within(&self.covers[p], &s.left) || q < p)
                });
                if dominated {
                    s.active.clear(p);
                    changed = true;
                }
            }
            // 組の支配: 組 a を覆う主項が全部 b も覆うなら、b は a を覆えば覆われる（b を除く。同じなら番号の大きいほう）
            let lefts: Vec<usize> = s.left.iter().collect();
            self.charge((lefts.len() * lefts.len()) as u64)?;
            for &b in &lefts {
                let dominated = lefts.iter().any(|&a| {
                    a != b
                        && s.left.has(a)
                        && self.covering[a].subset_within(&self.covering[b], &s.active)
                        && (!self.covering[a].eq_within(&self.covering[b], &s.active) || a < b)
                });
                if dominated {
                    s.left.clear(b);
                    changed = true;
                }
            }
            if !changed {
                return Ok(true);
            }
        }
    }

    fn run(&mut self, mut s: Node) -> Result<(), ()> {
        self.charge(1)?;
        if !self.reduce(&mut s)? {
            return Ok(());
        }
        if s.left.is_empty() {
            let better = self.best.as_ref().is_none_or(|(c, l, _)| (s.chosen.len(), s.lits) < (*c, *l));
            if better {
                self.best = Some((s.chosen.len(), s.lits, s.chosen.clone()));
            }
            return Ok(());
        }
        // 下限: 覆う主項の少ない組から、主項を共有しない組を集める
        let mut lefts: Vec<usize> = s.left.iter().collect();
        lefts.sort_by_key(|&m| self.covering[m].count_within(&s.active));
        let mut used = Bits::new(self.covers.len());
        let (mut lb, mut lb_lits) = (0usize, 0u32);
        for &m in &lefts {
            if !self.covering[m].meets_within(&used, &s.active) {
                lb += 1;
                lb_lits += self.covering[m].iter().filter(|&p| s.active.has(p)).map(|p| self.lits[p]).min().unwrap_or(0);
                used.union(&self.covering[m]);
            }
        }
        self.charge(lefts.len() as u64)?;
        if let Some((c, l, _)) = &self.best {
            if (s.chosen.len() + lb, s.lits + lb_lits) >= (*c, *l) {
                return Ok(());
            }
        }
        // 覆う主項がいちばん少ない組で分ける。多く覆う主項から試し、試した主項は後の枝では使わない
        let m = lefts[0];
        let mut options: Vec<usize> = self.covering[m].iter().filter(|&p| s.active.has(p)).collect();
        options.sort_by_key(|&p| (std::cmp::Reverse(self.covers[p].count_within(&s.left)), self.lits[p]));
        for p in options {
            let mut t = s.clone();
            t.chosen.push(p);
            t.lits += self.lits[p];
            t.left.minus(&self.covers[p]);
            t.active.clear(p);
            self.run(t)?;
            s.active.clear(p);
        }
        Ok(())
    }
}

/// 真になる組 `on` の最小の選言標準形（項の数 → 文字の数の順に最小）。仕事が `limit` を超えたら None
pub fn minimize_minterms(n: usize, on: &[u16], limit: u64) -> Option<Dnf> {
    minimize_with_dc(n, on, &[], limit)
}

/// ドントケア `dc` のある関数の最小積和形。主項は `on ∪ dc` から作り、覆うのは `on` だけ（文書 9 の BL1）
pub fn minimize_with_dc(n: usize, on: &[u16], dc: &[u16], limit: u64) -> Option<Dnf> {
    if on.is_empty() {
        return Some(Dnf { n, terms: Vec::new() });
    }
    let mut all: Vec<u16> = on.iter().chain(dc).copied().collect();
    all.sort_unstable();
    all.dedup();
    let primes = prime_implicants(n, &all);
    let mut covers = vec![Bits::new(on.len()); primes.len()];
    let mut covering = vec![Bits::new(primes.len()); on.len()];
    for (k, &m) in on.iter().enumerate() {
        for (p, t) in primes.iter().enumerate() {
            if t.covers(m) {
                covers[p].set(k);
                covering[k].set(p);
            }
        }
    }
    let lits = primes.iter().map(|p| p.literals(n)).collect();
    let mut s = Search { covers, covering, lits, best: None, work: 0, limit };
    let mut left = Bits::new(on.len());
    (0..on.len()).for_each(|k| left.set(k));
    let mut active = Bits::new(primes.len());
    (0..primes.len()).for_each(|p| active.set(p));
    s.run(Node { left, active, chosen: Vec::new(), lits: 0 }).ok()?;
    let (_, _, chosen) = s.best?;
    let mut terms: Vec<Implicant> = chosen.iter().map(|&p| primes[p]).collect();
    terms.sort_by_key(|t| order_key(n, t));
    Some(Dnf { n, terms })
}

/// [`order_key`] の変数の順の部分（ほかのファイルから並べるとき）
pub fn order_key_vec(n: usize, t: &Implicant) -> Vec<u8> {
    order_key(n, t).1
}

/// 項を並べる鍵: 文字の少ない項が先（$A + C + BD$）。同じ数なら変数の順に、肯定 0・否定 1・無し 2
fn order_key(n: usize, t: &Implicant) -> (u32, Vec<u8>) {
    let key = (0..n)
        .map(|k| {
            let b = bit(n, k);
            if t.mask & b != 0 {
                2
            } else if t.bits & b != 0 {
                0
            } else {
                1
            }
        })
        .collect();
    (t.literals(n), key)
}

/// 命題論理の式を、いちばん簡単な選言標準形の式にする（計画の `minimize`）
pub fn minimize(f: &Formula, vars: &[String]) -> Result<Formula, String> {
    let on = minterms(f, vars)?;
    let dnf = minimize_minterms(vars.len(), &on, u64::MAX).ok_or("時間切れ")?;
    Ok(to_formula(&dnf, vars))
}

/// 選言標準形を論理式の木にする
pub fn to_formula(d: &Dnf, vars: &[String]) -> Formula {
    let n = d.n;
    let term = |t: &Implicant| {
        let mut lits: Vec<Formula> = (0..n)
            .filter(|&k| t.mask & bit(n, k) == 0)
            .map(|k| {
                let a = Formula::Set(SetE::Named(vars[k].clone()));
                if t.bits & bit(n, k) != 0 {
                    a
                } else {
                    Formula::Not(Box::new(a))
                }
            })
            .collect();
        match lits.len() {
            0 => Formula::True,
            1 => lits.pop().unwrap_or(Formula::True),
            _ => Formula::And(lits),
        }
    };
    let mut terms: Vec<Formula> = d.terms.iter().map(term).collect();
    match terms.len() {
        0 => Formula::False,
        1 => terms.pop().unwrap_or(Formula::False),
        _ => Formula::Or(terms),
    }
}

/// 変数の名前の LaTeX（エンジンの名前 `p1` → `p_{1}`、`alpha` → `\alpha`。画面の `latexName` と同じ決まり）
pub fn name_latex(s: &str) -> String {
    const GREEK: &[&str] = &[
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho", "sigma", "tau",
        "upsilon", "phi", "chi", "psi", "omega", "Gamma", "Delta", "Theta", "Lambda", "Xi", "Pi", "Sigma", "Upsilon", "Phi", "Psi", "Omega",
    ];
    if GREEK.contains(&s) {
        return format!("\\{s}");
    }
    let mut cs = s.chars();
    match cs.next() {
        Some(c) if c.is_ascii_alphabetic() && s.len() > 1 && cs.all(|d| d.is_ascii_digit()) => format!("{c}_{{{}}}", &s[1..]),
        _ => s.to_string(),
    }
}

/// 選言標準形の (LaTeX, エンジンの文字列)
pub fn texts(d: &Dnf, vars: &[String]) -> (String, String) {
    let n = d.n;
    if d.terms.is_empty() {
        return ("\\bot".into(), "⊥".into());
    }
    let many = d.terms.len() > 1;
    let mut tex = Vec::new();
    let mut eng = Vec::new();
    for t in &d.terms {
        let ks: Vec<usize> = (0..n).filter(|&k| t.mask & bit(n, k) == 0).collect();
        if ks.is_empty() {
            return ("\\top".into(), "⊤".into());
        }
        let lt: Vec<String> = ks.iter().map(|&k| if t.bits & bit(n, k) != 0 { name_latex(&vars[k]) } else { format!("\\lnot {}", name_latex(&vars[k])) }).collect();
        let le: Vec<String> = ks.iter().map(|&k| if t.bits & bit(n, k) != 0 { vars[k].clone() } else { format!("¬{}", vars[k]) }).collect();
        if many && ks.len() > 1 {
            tex.push(format!("\\left({}\\right)", lt.join("\\land ")));
            eng.push(format!("({})", le.join("∧")));
        } else {
            tex.push(lt.join("\\land "));
            eng.push(le.join("∧"));
        }
    }
    (tex.join("\\lor "), eng.join("∨"))
}

/// 厳密値の道の入口: 命題論理の式の行なら、最小の選言標準形と真理値表
pub fn report(source: &str, _params: &Params, work: u64) -> Option<Report> {
    let names = crate::expand::names();
    let (f, vars) = crate::logic::propositional(source, &names, &crate::expand::set_def)?;
    let n = vars.len();
    if n > MAX_VARS {
        return Some(Report::new(Outcome::NotFound(format!("変数が {MAX_VARS} 個を超える論理式は簡単にしません（{n} 個）"))));
    }
    let on = match minterms(&f, &vars) {
        Ok(on) => on,
        Err(e) => return Some(Report::new(Outcome::NotFound(e))),
    };
    // 探索の仕事（集合の包含の確かめ 1 回が数 ns）は、正規化の仕事 1 回（約 0.2〜1 µs）の 1/20 と数える
    let Some(dnf) = minimize_minterms(n, &on, work.saturating_mul(20)) else {
        return Some(Report::new(Outcome::NotFound("時間切れ".into())));
    };
    // 照らし合わせ: 答えの真理値表が、元の式の真理値表と全部の行で同じ
    let mut values = Vec::with_capacity(1 << n);
    for r in 0..(1usize << n) {
        let m = ((1usize << n) - 1 - r) as u16;
        let want = on.binary_search(&m).is_ok();
        if dnf.value(m) != want {
            return Some(Report::new(Outcome::Rejected("簡単にした式の真理値表が元の式と合いません".into())));
        }
        values.push(want);
    }
    let (latex, engine) = texts(&dnf, &vars);
    let mut rep = Report::new(Outcome::Found(super::term::Term::Sym(engine.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.engine = engine;
    rep.rules = vec!["Quine–McCluskey"];
    let truth = Truth { vars: vars.iter().map(|v| name_latex(v)).collect(), values, circuit: false, dc: Vec::new() };
    rep.logic = Some(super::logic_json::encode(None, &truth, &vars, &on, &[], work.saturating_mul(20)));
    rep.truth = Some(truth);
    Some(rep)
}

/// 回路の記法で、並べた積の間に $\cdot$ が要るか（2 文字以上の名前があるとき。`Q1`・`x0` のような「英字 1 つ + 数字」は添字の付いた 1 文字なので要らない）
pub fn needs_dot(vars: &[String]) -> bool {
    vars.iter().any(|v| {
        let mut cs = v.chars();
        match cs.next() {
            Some(c) if c.is_alphabetic() => !cs.all(|d| d.is_ascii_digit()),
            _ => true,
        }
    })
}
