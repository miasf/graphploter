//! 代数: 台と演算をまとめて名前を付けたもの $K=(B,\land,\lor,\lnot,0,1;E)$（文書 32 の BA2）。2 値・約数・部分集合・$[0,1]$・多値を、
//! 全部この 1 種類で書く。$E$ は指定値（真とみなす値。省けば $\{1\}$）。
//!
//! # 道
//!
//! 1. [`declare`]: 式の一覧から代数の行・演算の行・演算表の行を読み（[`read`]）、演算を**隠れたふつうの定義** `{Kǀand}(x,y)=gcd(x,y)` にして
//!    定義の行に足す。文書 29 の一般の定義（`generic`）より先に呼ぶ
//! 2. [`rewrite`]: 一般の定義を具体化した後の文の中の `x∧_(K)y`・`K⊨φ`・`[φ]_K` を、その関数で書き直す（[`rewrite`](mod@rewrite)）。
//!    だから曲面・スライダー・GPU・厳密値・∀ の判定は、今の道のまま動く
//! 3. [`verify`]: 定義の表ができた後、行の使う代数の演算が台に閉じているか・書いた数が台の元かを確かめる。順序だけの代数 `K=(D,≼)` の演算・
//!    決めていない含意・原子・代数の順序での最大の元は、ここで番号の表から値を決めて、仮の字と置き換える（[`Verified`]）
//! 4. 妥当・帰結の行、元が札・組の代数の行、代数の行そのものは、印 `@algebrarow(番号)` に替えて `views/algebra.rs` が答える（[`query`]）
//!
//! 演算 1 つの組（群）・和と積（環）・距離・関係・集合の族・作用の組も、同じ行の読み手が読み（[`Shape`]）、法則と図は `crate::structure`（文書 31 の LF6）。
//!
//! 代数の種類は 3 つ（[`Flavor`]）: 数の代数（隠れた関数）・部分集合の代数（集合の式）・番号の表だけの代数（札・組・演算表）。
//! どれも有限なら番号の表（[`table`]。`fieldnum::finite_algebra`）を持ち、法則は表で調べる（[`laws`]）。
//!
//! # ほかのステップの使う口
//!
//! - [`find`]（名前から代数）・[`from_order`]（順序だけから。BA5・BA10）・[`from_tables`]（商・直積。BA6）・[`models`]（妥当・帰結）
//! - 決めていない含意は `views/order.rs` の `implication`、$K/I$ は `views/set_algebra.rs` の `derived`、2 変数の関数 T の $\Rightarrow_T$ は
//!   `views/fuzzy.rs` の `implications`、図は `views/order.rs` の `picture`

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::eval::Params;
use crate::generic::MARK;
use crate::parser::Tok;

pub(crate) mod eval;
pub(crate) mod laws;
pub(crate) mod ordered;
mod opens;
pub(crate) mod read;
mod rewrite;
mod things;

pub use eval::{Algebra, Elem};
// find・from_order・from_tables・models は、BA5〜BA10 の担当が使う口
#[allow(unused_imports)]
pub(crate) use eval::{find, from_order, from_tables, models, Verdict};
pub(crate) use read::{plane, Carrier, Form, OpDef, OpTable, Role, Shape, Source};
use read::Lines;
pub(crate) use read::residues;
pub(crate) use rewrite::substitute;
use eval::Reading;
use rewrite::{Ast, Reader, Sign};

/// 代数の演算を、式の中でどう計算するか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flavor {
    /// 数: 隠れた関数
    Rule,
    /// 部分集合: 集合の式
    Sets,
    /// 札・組・演算表: 番号の表だけ
    Table,
}

/// 構造の名前を添字に付ける短い書き方（文書 31 の LF6）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Short {
    /// 単位元 $e_G$
    Unit,
    /// 逆元 $\operatorname{inv}_G(a)$
    Inverse,
    /// 位数 $\operatorname{ord}_G(a)$
    Order,
    /// くり返しの冪 $a^{\star n}$（文書 43）
    Power,
    /// 1 つの元の作る部分群 $\langle a\rangle_G$
    Span,
    /// 剰余類 $a\star_GH$（真なら $H\star_Ga$）
    Coset(bool),
    /// 距離 $d_X(p,q)$
    Distance,
    /// 球 $B_X(c,r)$（真なら閉じた球）
    Ball(bool),
}

/// 式の一覧から読んだ代数の全部
#[derive(Debug, Default)]
pub struct World {
    sources: BTreeMap<String, Result<Rc<Source>, String>>,
    flavors: BTreeMap<String, Flavor>,
    /// 決めた記号 ⋆ など: 隠れた関数の名前
    stars: BTreeMap<char, String>,
    /// 組の行の文 → 代数の名前。同じ名前の 2 つ目からの行は、使われないので、自分だけの名前（`Kǀ1`）を付けて読む
    rows: BTreeMap<String, String>,
    /// 式の一覧が決めている名前（代数を除く）
    names: BTreeSet<String>,
    sliders: BTreeSet<String>,
    /// ∀ の文の中に並べて書いた集合 ⦃1,2⦄ に付けた、隠れた名前の定義の行（等式の中に直に書くと読めないため）
    listed: RefCell<BTreeSet<String>>,
    /// 行に出てきた短い書き方の、値の表が要る構造（[`crate::structure::short`] が隠れた定義を足す）
    asked: RefCell<BTreeSet<(String, Short, String)>>,
    /// 構造の間の矢印の写像
    arrows: BTreeMap<String, crate::structure::maps::Sides>,
    /// 引数の無い定義の右辺（点の名前 P の成分・集合の名前かどうか）
    values: BTreeMap<String, String>,
    /// 集合と読める名前
    sets: BTreeSet<String>,
    /// 演算表の行の名前
    tables: BTreeSet<String>,
    /// 表ができてから中身の決まる切れ端（[`Later`]。仮の字の番号の順）
    later: RefCell<Vec<Later>>,
}

/// 番号の表ができてから中身の決まる切れ端
#[derive(Debug, Clone, PartialEq)]
enum Later {
    /// 原子の集合
    Atoms(String),
    /// 順序だけの代数の 0・1（`true` なら 1）
    Bound(String, bool),
    /// 代数の順序で最大（`true`）・最小の元: 動く文字・条件・その計算エンジンの文・決まっていない文字
    Best(String, bool, String, Box<Ast>, String, Vec<String>),
    /// 文字の無い演算の式の値
    Value(String, Ast),
}

impl Later {
    fn algebra(&self) -> &String {
        match self {
            Later::Atoms(k) | Later::Bound(k, _) | Later::Best(k, ..) | Later::Value(k, _) => k,
        }
    }
}

/// [`verify`] の答え: 定義の行の直し
#[derive(Debug, Default)]
pub(crate) struct Verified {
    /// 隠れた定義の頭と、替わりの行（決まらなければ None。定義から外す）
    heads: Vec<(String, Option<String>)>,
    /// 仮の字と、その中身（決まらなければ None。使う行を外す）
    texts: Vec<(String, Option<String>)>,
}

impl Verified {
    pub fn is_empty(&self) -> bool {
        self.heads.is_empty() && self.texts.is_empty()
    }

    /// 定義の行の全部を直す。どの行も使わない演算の表は入れない（元が 60 個なら 3600 の場合分けで、読むのに時間がかかる）
    pub fn apply(&self, src: &str, rows: &[String]) -> String {
        let used = |head: &str| rows.iter().any(|r| r.contains(head)) || src.lines().any(|l| l.contains(head) && !l.starts_with(head));
        let one = |l: &str| -> Option<String> {
            if let Some((_, new)) = self.heads.iter().find(|h| l.starts_with(h.0.as_str())) {
                return new.clone().filter(|_| used(l.split('(').next().unwrap_or(l)));
            }
            let mut out = l.to_string();
            for (from, to) in &self.texts {
                if out.contains(from) {
                    out = out.replace(from, to.as_ref()?);
                }
            }
            Some(out)
        };
        src.lines().filter_map(one).collect::<Vec<_>>().join("\n")
    }
}

/// `views/algebra.rs` が答える行
#[derive(Debug, Clone)]
pub(crate) enum Query {
    /// 代数の行
    Algebra(String),
    /// 演算の行（名前と、種類の文）
    Operation(String, String),
    /// 演算表の行
    Table(OpTable),
    /// 妥当・帰結
    Models(Asked),
    /// 剰余類の全体 G/H（H の文と、その見せ方）
    Cosets(String, Asked, String),
    /// 番号の表で調べる文か値
    Statement(String, Asked),
    /// 文字の無い文（計算エンジンの文と、使った代数）
    Truth(String, Vec<String>),
    /// 含意の 2 つの定義が違う代数の、含意を使った行
    Choice(String, String),
    /// 表を作っている途中の代数を使った行
    Waiting(String),
    /// 代数から代数への写像・同型の行（`views/set_algebra/maps.rs`）
    Map(crate::views::set_algebra::maps::Asked),
}

/// 読んだ文（`rewrite::Ast` を外に見せない）
#[derive(Debug, Clone)]
pub(crate) struct Asked(Rc<Ast>);

#[derive(Default)]
struct Memory {
    world: Rc<World>,
    queries: Vec<Query>,
    /// これから読む行が使う代数
    used: Vec<String>,
    /// 行に書いた、代数の元のはずの数（代数の名前と文）
    literals: Vec<(String, String)>,
    /// 決めていない含意を使った代数
    implied: Vec<String>,
    /// 定義の行の中で使った、演算が表から決まる代数・決めていない含意の代数
    inner: Vec<String>,
    /// 番号の表で調べてよい文の行: 行の番号・代数・計算エンジンの文
    trials: Vec<(usize, String, Asked)>,
    /// 含意の読み方の知らせ（代数と文）
    readings: Vec<(String, String)>,
    /// 値に置き換えた式のスライダー
    sliders: Vec<String>,
}

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::new(Memory::default());
}

/// 隠れた定義の名前 `{Kǀand}`
pub(crate) fn hidden(k: &str, tail: &str) -> String {
    let clean: String = k.chars().filter(|c| c.is_alphanumeric()).collect();
    format!("{{{clean}{MARK}{tail}}}")
}

/// 記号の隠れた関数の名前
pub(crate) fn star_name(c: char) -> String {
    if crate::operations::is_own(c) {
        return format!("{{own{}{MARK}op}}", c as u32 - 0xE200);
    }
    let word = match c {
        '⋆' => "star",
        '⊗' => "otimes",
        '⊞' => "boxplus",
        '⊠' => "boxtimes",
        '⊓' => "sqcap",
        _ => "sqcup",
    };
    format!("{{{word}{MARK}op}}")
}

/// 添字を付けて使う演算の記号の終わり
const INDEXED: [&str; 12] = ["∧_(", "∨_(", "¬_(", "⇒_(", "⇐_(", "⇔_(", "⊕_(", "=_(", "<_(", ">_(", "⊓_(", "⊔_("];

/// 代数の書き方があるかもしれない行か（文字を見るだけ）
fn maybe(line: &str) -> bool {
    line.starts_with("@arrow") && line.contains("ℤ/") || line.contains(['⊨', '⊭', '⊓', '⊔', '⋆', '⊞', '⊠']) || line.contains(crate::operations::is_own) || crate::operations::declared(line).is_some() || line.contains("{free}") || line.contains("@optable") || nameless(line) || INDEXED.iter().any(|s| line.contains(s)) || tupled(line) || line.contains('⊗') && line.contains('=')
}

/// 名前の無い構造の行 `(ℝ,⋆)` の、隠れた名前
pub(crate) const NAMELESS: &str = "nameless";

/// `(G,m)`・`(X,d)` の形で、2 つ目が 2 変数の関数の行 `m(a,b)=…` の名前か（1 つ目が集合かは、読んでから見る）
fn by_function(line: &str, src: &str) -> bool {
    let Some(parts) = read::parens(line.trim()).and_then(crate::views::split_args) else { return false };
    let [set, f] = parts.as_slice() else { return false };
    let Some(f) = crate::views::set_of_sets::name_of(&f.text) else { return false };
    set.text.trim().starts_with(|c: char| c.is_uppercase() || "ℝℤℕℚ".contains(c)) && src.lines().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == f && h.1.len() == 2))
}

/// `(集合,演算の記号)`・`(集合,記号,記号)` の形か
fn nameless(line: &str) -> bool {
    let parts = read::parens(line.trim()).and_then(crate::views::split_args);
    let sign = |t: &str| {
        let mut cs = t.trim().chars();
        cs.next().is_some_and(|c| matches!(c, '+' | '*' | '×' | '∘' | '⊓' | '⊔' | '≤' | '⊆' | '∣' | '∩' | '∪' | '∧' | '∨') || crate::operations::is_star(c) || crate::operations::is_own(c)) && cs.next().is_none()
    };
    parts.is_some_and(|p| (2..=3).contains(&p.len()) && p[1..].iter().all(|a| sign(&a.text)))
}

/// `K=(集合, …)` の形か
fn tupled(line: &str) -> bool {
    line.split_once('=').is_some_and(|(l, r)| {
        let r = r.trim();
        let first = r.strip_prefix('(').map(str::trim_start).and_then(|t| t.chars().next());
        l.chars().count() < 24 && !l.contains('(') && r.ends_with(')') && r.contains(',') && first.is_some_and(|c| "⦃[({ℝℤℕℚ".contains(c) || c.is_uppercase())
    })
}

/// 代数から作る代数の行かもしれないか（字を見るだけ）
fn derivable(line: &str) -> bool {
    line.contains("{free}") || line.contains(['/', '×']) && line.chars().count() < 400 && !line.contains(['∈', '∣', '⇔', '↦', '@'])
}

impl World {
    fn read(lines: &[String], params: &Params) -> World {
        let table = Lines::read(lines, params);
        let mut out = World { sliders: params.keys().cloned().collect(), ..World::default() };
        for l in lines {
            if !tupled(l) {
                continue;
            }
            let Some((name, source)) = table.algebra(l) else { continue };
            if params.contains_key(&name) {
                continue;
            }
            if out.rows.contains_key(l) {
                continue;
            }
            let key = if out.sources.contains_key(&name) { format!("{name}{MARK}{}", out.rows.len()) } else { name };
            out.rows.insert(l.clone(), key.clone());
            out.sources.insert(key.clone(), source.map(|s| Rc::new(Source { name: key, sliders: table.mentions(l), ..s })));
        }
        // 代数から作る代数 L=K/I・K×L。作った代数から、また作れる
        loop {
            let before = out.rows.len();
            for l in lines.iter().filter(|l| derivable(l)) {
                let (name, right) = l.split_once('=').map_or((None, l.as_str()), |(h, r)| (crate::views::set_of_sets::name_of(h), r));
                if out.rows.contains_key(l) || l.contains('=') && name.is_none() || name.as_ref().is_some_and(|n| params.contains_key(n)) {
                    continue;
                }
                let Some(d) = crate::views::set_algebra::derived::read(right, &|n| out.sources.contains_key(n)) else { continue };
                // 群の剰余類 G/H は、構造の側が読む
                if matches!(&d, crate::views::set_algebra::derived::Derived::Quotient(k, _) if out.sources[k].as_ref().is_ok_and(|s| s.shape != Shape::Algebra)) {
                    continue;
                }
                let key = match name {
                    Some(n) if !out.sources.contains_key(&n) => n,
                    n => format!("{}{MARK}{}", n.unwrap_or_default(), out.rows.len()),
                };
                out.rows.insert(l.clone(), key.clone());
                let from = d.uses().iter().flat_map(|n| [n.clone()].into_iter().chain(out.sources.get(n).and_then(|s| s.as_ref().ok()).into_iter().flat_map(|s| s.from.clone()))).collect();
                let single = d.uses().first().and_then(|n| out.sources.get(n)).is_some_and(|s| s.as_ref().is_ok_and(|s| s.single));
                out.sources.insert(key.clone(), Ok(Rc::new(Source { name: key, sliders: table.mentions(l), derived: Some(d), from, single, shape: if single { Shape::One } else { Shape::default() }, ..Source::default() })));
            }
            if out.rows.len() == before {
                break;
            }
        }
        let mut starred: BTreeMap<char, OpDef> = BTreeMap::new();
        for l in lines {
            let Some((c, of, op)) = table.operation(l) else { continue };
            let Some(k) = of else {
                starred.entry(c).or_insert(op);
                out.stars.entry(c).or_insert(star_name(c));
                continue;
            };
            let Some(role) = Role::of(c) else { continue };
            let entry = out.sources.entry(k.clone()).or_insert_with(|| {
                // x∧_(D)y=… の D が集合なら、それが台
                let carrier = table.carrier(&crate::views::written(&k));
                Ok(Rc::new(Source { name: k.clone(), carrier, sliders: table.mentions(&crate::views::written(&k)), from: vec![k.clone()], ..Source::default() }))
            });
            if let Ok(s) = entry {
                let s = Rc::make_mut(s);
                // 台が区間なら、数の最大のままの式
                let op = match op {
                    OpDef::Best(args, up, z, cond) if s.carrier.as_ref().is_none_or(|c| c.form == Form::Infinite) => {
                        OpDef::Rule(args.into_iter().map(|a| vec![a]).collect(), format!("{} ⦃{}∣{cond}⦄", if up { "max" } else { "min" }, crate::views::written(&z)))
                    }
                    op => op,
                };
                s.ops.entry(role).or_insert(op);
                let more: Vec<String> = table.mentions(l).into_iter().filter(|n| !s.sliders.contains(n)).collect();
                s.sliders.extend(more);
                let row = format!("{k}{}", role.sign());
                if !s.from.contains(&row) {
                    s.from.push(row);
                }
            }
        }
        // 2 変数の関数 T の含意 a ⇒_T b（文書 32 の BA7）。別の行で決めていれば、それ
        for (k, body) in crate::views::fuzzy::implications(lines, params) {
            let new = || Ok(Rc::new(Source { name: k.clone(), sliders: table.mentions(&crate::views::written(&k)), from: vec![k.clone()], ..Source::default() }));
            if let Ok(s) = out.sources.entry(k.clone()).or_insert_with(new) {
                Rc::make_mut(s).ops.entry(Role::Imp).or_insert(OpDef::Rule(vec![vec!["x".into()], vec!["y".into()]], body));
            }
        }
        for l in lines {
            let Some((left, _)) = l.strip_prefix("@arrow").unwrap_or(l).split_once('=') else { continue };
            let name = crate::expand::set_def_name(left.split('(').next().unwrap_or(left));
            if table.defines(&name) {
                out.names.insert(name);
            }
        }
        out.tables = table.tables.keys().cloned().collect();
        out.values = table.values();
        out.sets = out.values.keys().filter(|n| table.carrier(&crate::views::written(n)).is_some()).cloned().collect();
        for (k, s) in out.sources.iter_mut() {
            let Ok(source) = s else { continue };
            // 集合・行列・関数を受ける演算は、有限の台の表で、決まりの式のまま計算する（文書 43 の OP3）
            if source.carrier.as_ref().is_some_and(|c| !matches!(c.form, Form::Infinite | Form::Opens)) {
                let general: Vec<(Role, char, (Vec<Vec<String>>, String))> = source.ops.iter().filter_map(|(r, o)| if let OpDef::Sign(c) = o { crate::operations::rule(*c).map(|x| (*r, *c, x)) } else { None }).collect();
                for (role, c, (ps, body)) in general {
                    let s = Rc::make_mut(source);
                    s.sign = s.sign.or(Some(c));
                    s.ops.insert(role, OpDef::Rule(ps, body));
                }
            }
            let flavor = flavor(source, &table);
            // 元が組のとき、決めた記号 ⋆ は成分の文字の付いた右辺で計算する（隠れた関数は、組を受け取れない）
            if flavor == Ok(Flavor::Table) {
                let s = Rc::make_mut(source);
                for op in s.ops.values_mut() {
                    if let OpDef::Sign(c) = op {
                        if let Some(rule) = starred.get(c) {
                            (s.sign, *op) = (Some(*c), rule.clone());
                        }
                    }
                }
            }
            match flavor.and_then(|f| definitions(k, source, f, &out.stars).map(|_| f)) {
                Ok(f) => {
                    out.flavors.insert(k.clone(), f);
                }
                Err(e) => *s = Err(e),
            }
        }
        out
    }

    /// 剰余類の全体の行 `G/H`（G が演算 1 つの構造）
    fn quotient<'t>(&self, line: &'t str) -> Option<(String, &'t str)> {
        let (g, h) = line.trim().split_once('/')?;
        let k = crate::views::unwritten(g);
        let one = self.sources.get(&k)?.as_ref().is_ok_and(|s| s.shape == Shape::One);
        (one && !h.contains('/') && !h.contains('=')).then_some((k, h.trim()))
    }

    /// 引数の無い定義の行の右辺
    pub(crate) fn value(&self, name: &str) -> Option<&String> {
        self.values.get(&crate::views::unwritten(name))
    }

    /// 構造の間の矢印の写像の両側
    pub(crate) fn arrow(&self, f: &str) -> Option<&crate::structure::maps::Sides> {
        self.arrows.get(f)
    }

    /// 代数の名前か
    fn is_name(&self, n: &str) -> bool {
        // 演算の行だけで決めた代数 D の名前は、集合 D のまま
        self.sources.get(n).is_some_and(|s| s.as_ref().map_or(true, |s| s.derived.is_some() || !s.carrier.as_ref().is_none_or(|c| c.named && c.text == crate::views::written(n))))
    }

    /// 式の一覧のどこにも無い、大文字の名前か（K ⊨ φ の、行の無い K）
    fn missing(&self, n: &str) -> bool {
        self.sources.contains_key(n) || n.starts_with(char::is_uppercase)
    }

    pub(crate) fn source(&self, k: &str) -> Result<Rc<Source>, String> {
        match self.sources.get(k) {
            Some(Ok(s)) => Ok(s.clone()),
            Some(Err(e)) => Err(e.clone()),
            None if self.sliders.contains(k) => Err(format!("{k} は数のスライダーなので、代数として使えません（スライダーか代数の、どちらかの名前を変えてください）")),
            None if self.sets.contains(k) => Err(format!("代数 {k} の行がありません。{k} は集合だけの行なので、演算を付けるには、{k} = (集合, 演算) の形の行にしてください（例: G = ({k}, (x, y) ↦ …) と x ⋆_G y）")),
            None => Err(format!("代数 {k} の行がありません（{k} = (台, ∧, ∨, ¬, 0, 1) の行を書いてください。⇒ だけなら、2 変数の関数 {k}(x, y) = … の行でも使えます）")),
        }
    }

    fn flavor(&self, s: &Source) -> Flavor {
        self.flavors.get(&s.name).copied().unwrap_or(Flavor::Rule)
    }

    /// 書いていない 0・1（表ができていれば、順序から）
    fn found_bounds(&self, k: &str, one: bool) -> Option<String> {
        let a = eval::built(k)?;
        let f = a.finite.as_ref()?;
        (if one { f.one } else { f.zero }).map(|e| a.text(e))
    }

    /// 決めた含意の無い代数か
    fn no_implication(&self, k: &str) -> bool {
        self.source(k).is_ok_and(|s| !s.ops.contains_key(&Role::Imp))
    }

    /// 演算を番号の表から決める代数か（順序だけの代数か、束の順序での最大で決めた演算がある）
    fn from_table(&self, k: &str) -> bool {
        self.flavors.get(k) == Some(&Flavor::Rule) && self.source(k).is_ok_and(|s| s.order.is_some() || s.ops.values().any(|o| matches!(o, OpDef::Best(..))))
    }
}

/// 部分集合の代数で、演算が集合の式で書いてあるもの（もとの集合の元が札でも、集合の式にできる）
fn set_like(s: &Source) -> bool {
    let plain = s.ops.values().all(|o| matches!(o, OpDef::Sign(_) | OpDef::Rule(..) | OpDef::Complement));
    plain && matches!(s.carrier.as_ref().map(|c| &c.form), Some(Form::Power(_)))
}

/// 元の種類と演算から、計算のしかたを決める
fn flavor(s: &Source, lines: &Lines) -> Result<Flavor, String> {
    if s.derived.is_some() {
        return Ok(Flavor::Table);
    }
    if !s.shape.operates() {
        return Ok(Flavor::Rule);
    }
    let tables = s.ops.values().any(|o| matches!(o, OpDef::Table(_)));
    let Some(c) = &s.carrier else {
        return if tables { Err(format!("{} の台（元の集合）が決まっていません", s.name)) } else { Ok(Flavor::Rule) };
    };
    Ok(match &c.form {
        Form::Infinite if tables => return Err(format!("{} の台には元が無限個あるので、演算を表では決められません", s.name)),
        Form::Infinite => Flavor::Rule,
        Form::Opens if s.ops.values().any(|o| *o == OpDef::Complement) => return Err(format!("開集合の補集合は開集合とは限らないので、{} の ¬ は U ↦ int(ℝ ∖ U) と書いてください", s.name)),
        Form::Opens if s.ops.values().any(|o| !matches!(o, OpDef::Sign(_) | OpDef::Rule(..))) => return Err(format!("{} の演算は、∩・∪ か U ↦ int(ℝ ∖ U) のような集合の式で書いてください", s.name)),
        Form::Opens => Flavor::Sets,
        Form::Family => Flavor::Table,
        // 順序だけの代数の値は、番号の表で
        Form::Power(_) if s.order.is_some() => Flavor::Table,
        Form::Power(items) => {
            if set_like(s) && items.iter().all(|e| lines.numeric(e)) { Flavor::Sets } else { Flavor::Table }
        }
        Form::Listed(items) => {
            for (k, e) in items.iter().enumerate() {
                if !lines.numeric(e) && items[..k].contains(e) {
                    return Err(format!("{} の台に、同じ元 {e} が 2 つあります", s.name));
                }
            }
            if !tables && items.iter().all(|e| lines.numeric(e)) { Flavor::Rule } else { Flavor::Table }
        }
        // {0,1}^2 は組、条件で書いた集合は数
        Form::Set { tuples } => if tables || *tuples { Flavor::Table } else { Flavor::Rule },
    })
}

/// 代数の隠れた定義の行
fn definitions(k: &str, s: &Source, flavor: Flavor, stars: &BTreeMap<char, String>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    match flavor {
        Flavor::Table if !set_like(s) => return Ok(out),
        Flavor::Table | Flavor::Sets => {
            if let Some(Form::Power(items)) = s.carrier.as_ref().map(|c| &c.form) {
                out.push(format!("{}=(⦃{}⦄)", hidden(k, "top"), items.join(",")));
            }
            return Ok(out);
        }
        Flavor::Rule => {}
    }
    // 行列の全体は、成分の式で調べる（`structure/matrices.rs`）
    if s.carrier.as_ref().is_some_and(|c| crate::structure::matrices::size(&c.text).is_some()) {
        return Ok(out);
    }
    // 順序だけの代数の演算は、表ができてから（verify）。それまでは値の無い関数
    let unknown = |role: Role| format!("{}{}=((0)/(0))", hidden(k, role.tail()), if role == Role::Not { "(x)" } else { "(x,y)" });
    if s.order.is_some() {
        out.extend([Role::And, Role::Or, Role::Not, Role::Imp].map(unknown));
    }
    if let Some(c) = s.carrier.as_ref().filter(|c| !c.named) {
        let text = match c.form {
            Form::Infinite if plane(&c.text).is_some() || c.text.contains('×') => c.text.clone(),
            Form::Infinite => format!("⦃q∣q∈({})⦄", c.text),
            // 名前だけの行 G が、数の並びでなく集合の点になるように
            Form::Listed(_) if s.shape != Shape::Algebra => format!("⦃q∣q∈{}⦄", c.text),
            Form::Listed(_) => format!("({})", c.text),
            _ => c.text.clone(),
        };
        out.push(format!("{}={text}", hidden(k, "set")));
    }
    if !s.shape.operates() {
        out.extend(crate::structure::definitions(k, s, stars)?);
        return Ok(out);
    }
    // 元が組の台 ℝ²・(ℝ∖{0})×ℝ の、成分の数（文書 43 の OP4）
    let size = s.carrier.as_ref().filter(|c| c.form == Form::Infinite).and_then(|c| crate::structure::solved::factors(&c.text)).map_or(1, |f| f.len());
    for (role, op) in &s.ops {
        if let OpDef::Best(..) = op {
            out.push(unknown(*role));
            continue;
        }
        // 関数の合成。値は `things` が決める
        if matches!((op, s.carrier.as_ref().map(|c| &c.form)), (OpDef::Sign('∘'), Some(Form::Listed(_)))) {
            continue;
        }
        let (params, body) = match op {
            OpDef::Rule(params, body) => (params.iter().flatten().map(|p| crate::views::written(p)).collect::<Vec<_>>().join(","), body.clone()),
            op => {
                let args = if *role == Role::Not { "x" } else { ["x,y", "x,y,z,w", "x,y,z,u,v,w", "x,y,z,w,p,q,u,v"][size - 1] };
                let body = match op {
                    OpDef::Sign('¬') => "¬x".to_string(),
                    OpDef::Sign('×') => "x*y".to_string(),
                    OpDef::Sign(c @ ('∧' | '∨' | '⊕' | '⇒' | '+' | '-' | '*')) => format!("x{c}y"),
                    OpDef::Sign(c) if crate::operations::is_star(*c) || matches!(c, '⊓' | '⊔') => match stars.get(c) {
                        Some(f) => format!("{f}({args})"),
                        None => return Err(format!("{k} の演算 {c} が決まっていません（x {c} y = … の行を書いてください）")),
                    },
                    OpDef::Sign(c) => return Err(format!("{k} の台は数の集合なので、集合の演算 {c} は使えません")),
                    OpDef::Complement => return Err(format!("{k} の台は数の集合なので、補集合は使えません（x ↦ 1 − x のように、式で書いてください）")),
                    OpDef::Func(f) => format!("{f}({args})"),
                    OpDef::Name(f) => format!("{}({args})", crate::views::written(f)),
                    OpDef::Rule(..) | OpDef::Table(_) | OpDef::Best(..) => return Err(format!("{k} の演算 {} を読めません", role.sign())),
                };
                (args.to_string(), body)
            }
        };
        // ℤ/nℤ の演算は、n で割った余り
        let body = s.divisor.as_ref().map_or(body.clone(), |n| format!("mod({body},{n})"));
        out.push(format!("{}({params})={body}", hidden(k, role.tail())));
    }
    // 決めていない含意は、a∧z ≤ b となる最大の z。まず ¬a∨b としておき、違う代数では verify が表の値に替える（D4）
    if s.order.is_none() && !s.ops.contains_key(&Role::Imp) && s.ops.contains_key(&Role::Not) && s.ops.contains_key(&Role::Or) {
        out.push(format!("{}(x,y)={}({}(x),y)", hidden(k, "imp"), hidden(k, "or"), hidden(k, "not")));
    }
    Ok(out)
}

/// 式 `body` の文字 `names` に、括弧で囲った文を入れる
pub(crate) fn put(body: &str, names: &[&String], args: &[String]) -> Option<String> {
    rewrite::substitute(body, names, args)
}

/// 式の一覧の代数の行 `name=(台,…)` の、台の文（代数の行でなければ None）
pub(crate) fn carrier_text(name: &str, sheet: &crate::textbook::Sheet) -> Option<String> {
    if !sheet.lines.iter().any(|l| tupled(l)) {
        return None;
    }
    let table = Lines::read(&sheet.lines, sheet.params);
    sheet.lines.iter().filter(|l| tupled(l)).find_map(|l| table.algebra(l).filter(|a| a.0 == name)).and_then(|a| Some(a.1.ok()?.carrier?.text))
}

/// 代数の行 `k` の環の和 $a\oplus b=(a\land\lnot b)\lor(\lnot a\land b)$ の、計算エンジンの文。元が札・組の代数は、式にできないので None
pub(crate) fn difference_text(k: &str, sheet: &crate::textbook::Sheet, [a, b]: &[String; 2]) -> Option<String> {
    let table = Lines::read(&sheet.lines, sheet.params);
    let source = sheet.lines.iter().filter(|l| tupled(l)).find_map(|l| table.algebra(l).filter(|x| crate::views::unwritten(&x.0) == crate::views::unwritten(k)))?.1.ok()?;
    match flavor(&source, &table).ok()? {
        Flavor::Table if !set_like(&source) => None,
        Flavor::Rule => {
            let (and, or, not) = (hidden(&source.name, "and"), hidden(&source.name, "or"), hidden(&source.name, "not"));
            source.ops.contains_key(&Role::Not).then(|| format!("{or}({and}({a},{not}({b})),{and}({not}({a}),{b}))"))
        }
        // ∩・∪・補集合の代数だけ
        Flavor::Table | Flavor::Sets => {
            let plain = |r: Role, c: char| source.ops.get(&r) == Some(&OpDef::Sign(c));
            (plain(Role::And, '∩') && plain(Role::Or, '∪') && source.ops.get(&Role::Not) == Some(&OpDef::Complement)).then(|| format!("({a}△{b})"))
        }
    }
}

/// `K/I`・分数の形 `((K)/(I))` の、割られる名前と割る側の文
pub(crate) fn quotient_sides(text: &str) -> Option<(String, String)> {
    use crate::views::set_of_sets::{bare, name_of, split};
    let sides = split(bare(text), |c| c == '/');
    let [l, r] = sides[..] else { return None };
    Some((name_of(bare(l))?, bare(r).to_string())).filter(|s| !s.1.is_empty())
}

/// 式の一覧 `src` とこれから読む行 `rows` の、代数・演算・演算表の行を読む。返すのは、それらの行を隠れた定義に替えた `src`
/// （代数の書き方がどこにも無ければ None）。読む行が代数の行なら、印の行に替える
pub(crate) fn declare(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    MEMORY.with(|m| *m.borrow_mut() = Memory::default());
    eval::forget();
    // 様相 ◇P・区間の名前（BA10）・双対 T^*・関係の合成（文書 32 の BA7）は、先に定義の文へ
    let modal = crate::views::modal::open(src, rows, params);
    let src = modal.as_deref().unwrap_or(src);
    let opened = crate::views::fuzzy::open(src, rows, params).or_else(|| modal.clone());
    let src = opened.as_deref().unwrap_or(src);
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) && !rows.iter().any(|r| by_function(r, src)) {
        return opened;
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let listed = lines.len();
    // 名前の無い行 (ℝ,⋆)。2 つ目が演算の記号だけなので、点ではない（文書 43 の OP4）
    let unnamed = |r: &str| nameless(r) || by_function(r, src);
    if rows.iter().any(|r| unnamed(r)) {
        let table = Lines::read(&lines, params);
        for r in rows.iter_mut().filter(|r| unnamed(r)) {
            let named = format!("{NAMELESS}={}", r.trim());
            if table.algebra(&named).is_some() {
                *r = named;
            }
        }
    }
    lines.extend(rows.iter().map(|r| r.trim().to_string()).filter(|r| !r.is_empty() && !src.lines().any(|l| l.trim() == *r)));
    let mut world = World::read(&lines, params);
    let table = Lines::read(&lines, params);
    let mut memory = Memory::default();
    let map = |l: &str| {
        let maybe = l.contains(['≅', '→']) || l.starts_with("@arrow");
        let one = |h: &str| table.tables.get(h).filter(|t| t.rows.is_empty()).cloned();
        // 矢印の書き方で、両側が群・環などの構造なら、`structure::maps` が読む
        let ours = |n: &str| world.sources.get(n).is_some_and(|s| !l.starts_with("@arrow") || s.as_ref().is_ok_and(|s| s.shape == Shape::Algebra));
        maybe.then(|| crate::views::set_algebra::maps::read(l, &ours, &one)).flatten()
    };
    // 行が、代数を決める行か
    let query = |l: &str| -> Option<Query> {
        if tupled(l) {
            if let Some((name, _)) = table.algebra(l) {
                return (!params.contains_key(&name)).then(|| Query::Algebra(world.rows.get(l).cloned().unwrap_or(name)));
            }
        }
        if let (true, Some(k)) = (derivable(l), world.rows.get(l)) {
            return Some(Query::Algebra(k.clone()));
        }
        if let Some(asked) = map(l) {
            return Some(Query::Map(asked));
        }
        if let Some((page, what)) = crate::operations::declared(l) {
            return Some(Query::Operation(page, what));
        }
        if let Some((c, of, op)) = table.operation(l) {
            let left = l.split('=').next().unwrap_or("").trim().replace("_(", "_").replace(')', if l.starts_with('(') { ")" } else { "" });
            let what = match &of {
                Some(k) => format!("代数 {k} の演算 {c} の定義"),
                None => format!("演算 {c} の定義（{left} の形で使います）"),
            };
            let _ = op;
            return Some(Query::Operation(format!("{}{c}", of.unwrap_or_default()), what));
        }
        let (left, right) = l.split_once('=')?;
        right.trim().starts_with("@optable").then(|| table.tables.get(&crate::expand::set_def_name(left)).cloned().map(Query::Table)).flatten()
    };
    // 構造の間の矢印の写像 f: G → H と、ker f・im f
    let side = |t: &str| crate::structure::maps::side(&world, t, &|n| table.modulus(n).ok());
    let mut arrows = BTreeMap::new();
    for l in &lines {
        if let Some((name, _, sides)) = crate::structure::maps::arrow(l, &side) {
            arrows.entry(name).or_insert(sides);
        }
    }
    let opened_line = |l: &str| crate::structure::maps::arrow(l, &side).map(|a| a.1).or_else(|| crate::structure::maps::kernels(l, &arrows)).unwrap_or_else(|| l.to_string());
    let mut out: Vec<String> = arrows.values().flat_map(|s| [&s.from, &s.to]).filter_map(|s| s.definition()).collect::<BTreeSet<_>>().into_iter().collect();
    for l in &lines[..listed] {
        match query(l) {
            Some(Query::Operation(..)) => {
                // 記号だけの演算の行は、隠れた関数の定義に
                if let Some((c, None, OpDef::Rule(ps, body))) = table.operation(l) {
                    out.push(format!("{}({})={body}", star_name(c), ps.iter().flatten().map(|p| crate::views::written(p)).collect::<Vec<_>>().join(",")));
                } else {
                    // 点・集合・関数の演算は、もう一般の定義の行になっている（文書 43）
                    out.push(l.clone());
                }
            }
            Some(Query::Map(asked)) => out.extend(asked.definition()),
            Some(_) => {}
            None => out.push(opened_line(l)),
        }
    }
    for (k, s) in &world.sources {
        if let (Ok(s), Some(f)) = (s, world.flavors.get(k)) {
            out.extend(definitions(k, s, *f, &world.stars).unwrap_or_default());
        }
    }
    for r in rows.iter_mut() {
        if let Some(q) = query(r.trim()) {
            *r = marker(memory.queries.len());
            memory.queries.push(q);
        } else {
            *r = opened_line(r.trim());
        }
    }
    world.arrows = arrows;
    memory.world = Rc::new(world);
    MEMORY.with(|m| *m.borrow_mut() = memory);
    Some(out.join("\n"))
}

/// 代数の行の印
const ROW: &str = "@algebrarow";

fn marker(k: usize) -> String {
    format!("{ROW}({k})")
}

/// 印の行の中身
pub(crate) fn query(line: &str) -> Option<Query> {
    let k: usize = line.trim().strip_prefix(ROW)?.strip_prefix('(')?.strip_suffix(')')?.parse().ok()?;
    MEMORY.with(|m| m.borrow().queries.get(k).cloned())
}

pub(crate) fn world() -> Rc<World> {
    MEMORY.with(|m| m.borrow().world.clone())
}

/// 式の一覧に、代数の行があるか
pub(crate) fn listed() -> bool {
    MEMORY.with(|m| !m.borrow().world.sources.is_empty())
}

/// 台が数直線の開集合の全部の代数か（文書 32 の BA10）
pub(crate) fn is_open_sets(k: &str) -> bool {
    world().sources.get(k).is_some_and(|s| s.as_ref().is_ok_and(|s| opens::is(s)))
}

/// 代数の台の文の全部
pub(crate) fn carriers() -> Vec<String> {
    MEMORY.with(|m| m.borrow().world.sources.values().flatten().filter_map(|s| s.carrier.as_ref()).map(|c| c.text.clone()).collect())
}

/// どれかの代数の台が、名前 `name` の集合の部分集合か
pub(crate) fn powers(name: &str) -> bool {
    MEMORY.with(|m| m.borrow().world.sources.values().flatten().filter_map(|s| s.carrier.as_ref()).any(|c| c.text.starts_with("{cal_P}") && crate::generic::uses(&c.text, name)))
}

/// 文書 29 の引数の種類「代数」: 名前が代数か
pub(crate) fn is_name(n: &str) -> bool {
    MEMORY.with(|m| m.borrow().world.is_name(n))
}

/// 2 変数の関数 T の含意の隠れた名前 `Tǀimp` か（文書 32 の BA7）。有限の範囲の文は、全部の組を調べるほうが判定より速い
pub(crate) fn residuum(n: &str) -> bool {
    n.strip_suffix("imp").and_then(|n| n.strip_suffix(MARK)).is_some_and(|k| world().sources.get(k).is_some_and(|s| s.as_ref().is_ok_and(|s| s.carrier.is_none())))
}

/// [`declare`] で読んだ代数の書き方を、定義の行と読む行の中で書き直す（一般の定義を具体化した後に呼ぶ）
pub(crate) fn rewrite(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let world = world();
    let star = !world.stars.contains_key(&'⋆');
    // 定義の無い ⋆ は積。G ⊨ の中では、G の演算（読み手が見分ける）
    // 微分形式の星 ⋆α（文書 39 の WF4）は、そのまま残す
    let all: Vec<&str> = src.lines().collect();
    let hodge = |l: &str| star && crate::forms::hodge(l, &all, params);
    let plain = |l: &str| if star && l.contains('⋆') && !l.contains(['⊨', '⊭']) && !hodge(l) { l.replace('⋆', "*") } else { l.to_string() };
    let mut out = Vec::new();
    let mut touched: Vec<(String, Vec<String>)> = Vec::new();
    let mut inner: Vec<String> = Vec::new();
    for l in src.lines() {
        if hodge(l) {
            out.push(l.to_string());
            continue;
        }
        let l = plain(l);
        let new = Reader::new(&l, &world).and_then(|r| {
            let a = r.whole().ok()?;
            let mut used: Vec<String> = r.used.borrow().iter().cloned().collect();
            if has_implication(&a) {
                let open: Vec<String> = used.iter().filter(|k| world.no_implication(k)).map(|k| format!("{k}⇒")).collect();
                used.extend(open);
            }
            let text = r.hit.get().then(|| world.render(&a).ok()).flatten()?;
            // これから読む行と同じ文は、rows の側で見る
            if !rows.iter().any(|r| r.trim() == l) {
                a.walk(&mut |x| {
                    let k = match x {
                        Ast::Op(k, Role::Imp, _) if world.no_implication(k) => k,
                        Ast::Op(k, ..) if world.from_table(k) => k,
                        Ast::Rel(_, s) => match s.iter().find_map(|s| s.1.as_ref().filter(|k| world.from_table(k))) {
                            Some(k) => k,
                            None => return,
                        },
                        Ast::Atoms(k) | Ast::Best(k, ..) => k,
                        Ast::Const(k, _) if world.from_table(k) => k,
                        _ => return,
                    };
                    if !inner.contains(k) {
                        inner.push(k.clone());
                    }
                });
            }
            if let Some((left, _)) = l.split_once('=') {
                touched.push((crate::expand::set_def_name(left.split('(').next().unwrap_or(left)), used));
            }
            Some(text)
        });
        out.push(new.unwrap_or(l));
    }
    MEMORY.with(|m| m.borrow_mut().inner = inner);
    // ほかの行の短い書き方（その行の誤りは、この行の誤りにしない）
    let others = std::mem::take(&mut *world.asked.borrow_mut());
    let sets = |used: &BTreeSet<String>| used.iter().any(|k| world.flavors.get(k) == Some(&Flavor::Sets));
    let mut own: Vec<String> = Vec::new();
    let mut trials: Vec<(usize, String, Asked)> = Vec::new();
    for (at, r) in rows.iter_mut().enumerate() {
        if r.starts_with(ROW) || hodge(r) {
            continue;
        }
        *r = plain(r);
        // 演算表 T を関数のように T(a,b) と使った行
        let called = |t: &str| r.match_indices(&format!("{}(", crate::views::written(t))).any(|(at, _)| !r[..at].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '{' | '@')));
        if let Some(t) = world.tables.iter().find(|t| called(t)) {
            let t = crate::expand::screen_name(t);
            return Err(format!("{t} は演算表なので、{t}(a, b) とは書けません。K = (台の集合, {t}) の行を足して、a ⋆_K b か K ⊨ … と書いてください"));
        }
        if let Some((k, h)) = world.quotient(r) {
            // 保存した行では、波括弧が丸括弧で届く
            let h = &read::set_text(h);
            if let Some(a) = Reader::new(h, &world).and_then(|x| x.whole().ok()) {
                own.push(k.clone());
                let text = match h.split_once("gen").map(|x| x.1).and_then(|t| t.rsplit_once('(')) {
                    Some((_, x)) => format!("⟨{}⟩", x.trim_end_matches(')')),
                    None => h.trim().replace('⦃', "{").replace('⦄', "}"),
                };
                *r = MEMORY.with(|m| {
                    let mut m = m.borrow_mut();
                    m.queries.push(Query::Cosets(k, Asked(Rc::new(a)), text));
                    marker(m.queries.len() - 1)
                });
                continue;
            }
        }
        let Some(reader) = Reader::new(r, &world) else { continue };
        let a = match reader.whole() {
            Ok(a) => a,
            Err(e) if reader.hit.get() || r.contains(['⊨', '⊭', '⊓', '⊔', '⊞', '⊠']) => return Err(e),
            Err(_) => continue,
        };
        if !reader.hit.get() {
            continue;
        }
        let used: Vec<String> = reader.used.borrow().iter().cloned().collect();
        own.extend(used.iter().cloned());
        // 決めていない含意: 後から a⇒_(K)b=… の行を足したら、計算し直す
        if has_implication(&a) {
            own.extend(used.iter().filter(|k| world.no_implication(k)).map(|k| format!("{k}⇒")));
        }
        if a_star(&a) {
            own.extend(world.stars.keys().map(|c| c.to_string()));
        }
        let tables = used.iter().find(|k| world.flavors.get(*k) == Some(&Flavor::Table));
        let asked = Asked(Rc::new(a));
        let a = asked.0.clone();
        // ハッセ図の行は、元の文のまま（views/order.rs が読む）
        if r.starts_with("{hasse}") && tables.is_some() {
            continue;
        }
        // 元が札の部分集合の代数は、{I ⊆ K ∣ …} のような集合の行なら、集合の式で
        let relation = r.contains('⇔') && crate::parser::relation_head(r).is_some();
        let family = tables.is_some_and(|k| world.source(k).is_ok_and(|s| set_like(&s))) && a.gathers();
        let query = match (&*a, tables) {
            (Ast::Models(..), _) => Some(Query::Models(asked)),
            // 部分集合の代数の順序での最大の元だけの行は、その元（集合を並べた値は、行に直すと数の並びと読まれる）
            (a, _) if matches!(eval::bare(a), Ast::Best(k, ..) if world.flavors.get(k) == Some(&Flavor::Sets)) => Some(Query::Statement(used[0].clone(), asked)),
            // 関係の定義 x∼y⇔x⊕_K y∈I は、真偽を調べる文ではない
            (_, Some(k)) if used.len() == 1 && !family && !relation && !reader.counted => Some(Query::Statement(k.clone(), asked)),
            _ => None,
        };
        note(&a, &world);
        // 演算が表から決まる代数だけの ∀・∃ の文は、番号の表で調べる（場合分けの関数を何重にも展開しないように）
        if let ([k], true) = (&used[..], query.is_none() && matches!(&*a, Ast::Quant(..) | Ast::Rel(..) | Ast::Logic(..) | Ast::Not(_))) {
            let implied = world.no_implication(k) && has_implication(&a);
            if (world.from_table(k) || implied) && world.flavors.get(k) == Some(&Flavor::Rule) {
                trials.push((at, k.clone(), Asked(a.clone())));
            }
        }
        let a = Rc::new(world.settled(&a));
        let a = if sets(&reader.used.borrow()) { Rc::new(a.named_sets(&world, false)) } else { a };
        *r = match query {
            Some(q) => MEMORY.with(|m| {
                let mut m = m.borrow_mut();
                m.queries.push(q);
                marker(m.queries.len() - 1)
            }),
            None => {
                let text = world.render(&a)?;
                // 6 <_K 6・a ≤_K b ≤_K c・(…) ∧ (…): 文字が無ければ、分数で調べて真偽を答える
                let several = match &*a {
                    Ast::Rel(_, s) => s.len() > 1 || matches!(s[0].0, Sign::Lt | Sign::Gt | Sign::Ne),
                    Ast::Logic(..) => true,
                    _ => false,
                };
                let settled = a.letters(&world).iter().all(|n| world.sliders.contains(n));
                let tried = trials.last().is_some_and(|t| t.0 == at);
                if several && settled && !tried && used.iter().all(|k| world.flavors.get(k) == Some(&Flavor::Rule)) && !text.contains('@') {
                    MEMORY.with(|m| m.borrow_mut().queries.push(Query::Truth(text, used.clone())));
                    *r = MEMORY.with(|m| marker(m.borrow().queries.len() - 1));
                    continue;
                }
                // `{Kǀand}(x,y)=1` が、定義の行に見えないように
                let bare = text.trim_start_matches('(');
                let call = bare.starts_with('{') && bare.split_once('(').is_some_and(|(h, _)| h.contains(MARK));
                if call && matches!(&*a, Ast::Rel(_, s) if matches!(s[0].0, Sign::Eq | Sign::Le | Sign::Ge)) { format!("1*{text}") } else { text }
            }
        };
    }
    out.extend(world.listed.borrow().iter().cloned());
    // e_G・ord_G(a) など: 構造の表から作る隠れた定義
    let asked = world.asked.borrow().clone();
    if !asked.is_empty() || !others.is_empty() {
        out.extend(crate::structure::short::definitions(&out.join("\n"), &asked, &others, params)?);
    }
    // 使った代数の名前（その行が変わったら、計算し直す）
    let from = |k: &String| -> Vec<String> { [k.clone()].into_iter().chain(world.sources.get(k).and_then(|s| s.as_ref().ok()).into_iter().flat_map(|s| s.from.clone())).collect() };
    let mut origins: Vec<(String, Vec<String>)> = Vec::new();
    for k in world.sources.keys() {
        for tail in ["and", "or", "not", "imp", "set", "top", "dist", "act", "unit", "inv", "ord"] {
            origins.push((hidden(k, tail).trim_matches(['{', '}']).to_string(), from(k)));
        }
    }
    for (c, f) in &world.stars {
        origins.push((f.trim_matches(['{', '}']).to_string(), vec![crate::operations::page(*c)]));
    }
    origins.extend(touched.into_iter().map(|(n, used)| (n, used.iter().flat_map(&from).collect())));
    let mut row: Vec<String> = own.iter().flat_map(|k| if world.sources.contains_key(k) { from(k) } else { vec![k.clone()] }).collect();
    // 決めた記号の演算の構造なら、その記号の行も
    for s in own.iter().filter_map(|k| world.sources.get(k)?.as_ref().ok()) {
        for c in s.sign.into_iter().chain(s.ops.values().filter_map(|o| if let OpDef::Sign(c) = o { Some(*c) } else { None })) {
            if world.stars.contains_key(&c) {
                row.push(crate::operations::page(c));
            }
        }
    }
    crate::generic::also(origins, row);
    crate::views::modal::origins();
    MEMORY.with(|m| {
        let mut m = m.borrow_mut();
        m.used = own;
        m.trials = trials;
    });
    Ok(Some(out.join("\n")))
}

fn has_implication(a: &Ast) -> bool {
    let mut found = false;
    a.walk(&mut |x| found |= matches!(x, Ast::Op(_, Role::Imp, _)));
    found
}

fn a_star(a: &Ast) -> bool {
    let mut found = false;
    a.walk(&mut |x| found |= matches!(x, Ast::Star(..)));
    found
}

/// 行に書いた数と、決めていない含意を覚える（[`verify`] が確かめる）
fn note(a: &Ast, world: &World) {
    let mut literals = Vec::new();
    let mut implied = Vec::new();
    a.walk(&mut |x| {
        if let Ast::Op(k, role, args) = x {
            if *role == Role::Imp && world.no_implication(k) && !implied.contains(k) {
                implied.push(k.clone());
            }
            literals.extend(args.iter().filter_map(|a| Some((k.clone(), constant(a)?))));
        }
        if let Ast::Rel(sides, signs) = x {
            for (j, s) in signs.iter().enumerate() {
                if let (Some(k), true) = (&s.1, !matches!(s.0, Sign::In | Sign::NotIn | Sign::Other)) {
                    literals.extend(sides[j..j + 2].iter().filter_map(|a| Some((k.clone(), constant(a)?))));
                }
            }
        }
    });
    MEMORY.with(|m| {
        let mut m = m.borrow_mut();
        m.literals.extend(literals);
        m.implied.extend(implied);
    });
}

/// 文字の無い数の式なら、その文
fn constant(a: &Ast) -> Option<String> {
    let mut plain = true;
    let mut number = false;
    a.walk(&mut |x| match x {
        Ast::Text(t) => number |= t.contains(|c: char| c.is_ascii_digit()),
        Ast::Seq(_) | Ast::Group(..) => {}
        _ => plain = false,
    });
    (plain && number).then(|| world().render(a).ok()).flatten().filter(|t| !t.contains(['⦃', ',']))
}

/// 行の使う代数を、定義の表ができた後に確かめる: 演算が台に閉じている・書いた数が台の元・決めていない含意が 1 通りに決まる。
/// 含意が決まらない行は、2 つの定義を足すボタンの行に替える。ほかの行（関数の定義）が決まらない含意を使っていれば、その隠れた定義の頭を返す
/// （定義から外して、黙って片方の値を使わないようにする）
pub(crate) fn verify(rows: &mut [String], params: &Params) -> Result<Verified, String> {
    let (world, used, literals, implied, inner, trials) = MEMORY.with(|m| {
        let m = m.borrow();
        (m.world.clone(), m.used.clone(), m.literals.clone(), m.implied.clone(), m.inner.clone(), m.trials.clone())
    });
    if used.is_empty() && inner.is_empty() {
        return Ok(Verified::default());
    }
    // 途中の表を使う行は、値を決めずに待つ
    let wait = |k: &str, rows: &mut [String]| {
        for r in rows.iter_mut().filter(|r| !r.starts_with(ROW)) {
            *r = push(Query::Waiting(k.to_string()));
        }
    };
    crate::expand::isolated(|| {
        let mut out = Verified::default();
        for k in used.iter().filter(|k| world.sources.contains_key(*k)) {
            let s = world.source(k)?;
            if s.shape.operates() && (s.carrier.is_some() || s.derived.is_some()) && eval::table(k, params)?.is_none() && (world.from_table(k) || implied.contains(k)) {
                wait(k, rows);
                return Ok(out);
            }
        }
        for (k, text) in &literals {
            eval::check_element(k, text, params)?;
        }
        for k in &implied {
            let flavor = world.flavors.get(k).copied();
            let missing = match eval::implication_reading(k, params)? {
                Reading::Settled => continue,
                // 集合の式には直せない
                Reading::Largest(note) if flavor == Some(Flavor::Sets) => note,
                Reading::Largest(note) => {
                    MEMORY.with(|m| m.borrow_mut().readings.push((k.clone(), note)));
                    continue;
                }
                Reading::Waiting => {
                    wait(k, rows);
                    return Ok(out);
                }
                Reading::Missing(reason) if world.source(k)?.order.is_some() => return Err(reason),
                Reading::Missing(reason) => reason,
            };
            for r in rows.iter_mut() {
                *r = push(Query::Choice(k.clone(), missing.clone()));
            }
            break;
        }
        // 表から決まる演算の、隠れた関数の中身
        let mut done: Vec<&String> = Vec::new();
        for k in used.iter().chain(&inner).filter(|k| world.sources.contains_key(*k)) {
            if done.contains(&k) || world.flavors.get(k) != Some(&Flavor::Rule) {
                continue;
            }
            done.push(k);
            let late = world.from_table(k);
            let differs = world.no_implication(k) && (implied.contains(k) || inner.contains(k)) && !matches!(eval::implication_reading(k, params), Ok(Reading::Settled));
            if !late && !differs {
                continue;
            }
            let made = eval::table(k, params).ok().flatten();
            for role in [Role::And, Role::Or, Role::Not, Role::Imp] {
                if !late && role != Role::Imp {
                    continue;
                }
                let head = hidden(k, role.tail());
                let table = made.as_ref().and_then(|a| Some((a, a.finite.as_ref()?))).and_then(|(a, f)| {
                    let t = match role {
                        Role::And => &f.meet,
                        Role::Or => &f.join,
                        Role::Not => f.not.as_ref()?,
                        Role::Imp => f.imp.as_ref()?,
                    };
                    ordered::listed_operation(&head, role, a, t)
                });
                out.heads.push((head, table));
            }
        }
        // 仮の字の中身
        for (n, l) in world.later.borrow().iter().enumerate() {
            let token = format!("({{late{MARK}{n}}})");
            let own = rows.iter().any(|r| r.contains(&token));
            let text = match world.known(l, params) {
                Ok(Some(t)) => Some(t),
                Ok(None) if own => {
                    wait(l.algebra(), rows);
                    return Ok(out);
                }
                Err(e) if own => return Err(e),
                _ => None,
            };
            if let Some(t) = &text {
                rows.iter_mut().for_each(|r| *r = r.replace(&token, t));
            }
            out.texts.push((token, text));
        }
        for (at, k, asked) in &trials {
            if let (Some(r), Ok(_)) = (rows.get_mut(*at).filter(|r| !r.starts_with(ROW)), eval::statement(k, asked, params)) {
                *r = push(Query::Statement(k.clone(), asked.clone()));
            }
        }
        Ok(out)
    })
}

fn push(q: Query) -> String {
    MEMORY.with(|m| {
        let mut m = m.borrow_mut();
        m.queries.push(q);
        marker(m.queries.len() - 1)
    })
}

impl World {
    /// 演算が表から決まる代数の、文字の無い演算の式を、値の仮の字にする
    fn settled(&self, a: &Ast) -> Ast {
        let go = |x: &Ast| self.settled(x);
        let each = |v: &[Ast]| v.iter().map(go).collect::<Vec<_>>();
        match a {
            Ast::Op(k, ..) => {
                let mut own = true;
                let mut implied = false;
                a.walk(&mut |x| {
                    own &= !matches!(x, Ast::Op(o, ..) if o != k) && !matches!(x, Ast::Star(..) | Ast::Best(..));
                    implied |= matches!(x, Ast::Op(_, Role::Imp, _));
                });
                let late = self.from_table(k) || implied && self.no_implication(k) && self.flavors.get(k) == Some(&Flavor::Rule) && self.source(k).is_ok_and(|s| s.carrier.as_ref().is_some_and(|c| c.form != Form::Infinite));
                let letters = a.letters(self);
                if late && own && letters.iter().all(|n| self.sliders.contains(n)) {
                    MEMORY.with(|m| m.borrow_mut().sliders.extend(letters));
                    return Ast::Text(self.later(Later::Value(k.clone(), a.clone())));
                }
                let Ast::Op(k, role, v) = a else { return a.clone() };
                Ast::Op(k.clone(), *role, each(v))
            }
            Ast::Seq(v) => Ast::Seq(each(v)),
            Ast::Group(o, v, c) => Ast::Group(o.clone(), v.iter().map(|x| (go(&x.0), x.1.clone())).collect(), c.clone()),
            Ast::Rel(v, s) => Ast::Rel(each(v), s.clone()),
            Ast::Star(c, l, r) => Ast::Star(*c, Box::new(go(l)), Box::new(go(r))),
            Ast::Logic(c, l, r) => Ast::Logic(*c, Box::new(go(l)), Box::new(go(r))),
            Ast::Not(x) => Ast::Not(Box::new(go(x))),
            Ast::Quant(q, h, b) => Ast::Quant(q.clone(), h.clone(), Box::new(go(b))),
            a => a.clone(),
        }
    }

    /// 仮の字の中身の文（表が途中なら Ok(None)）
    fn known(&self, l: &Later, params: &Params) -> Result<Option<String>, String> {
        let shown = |a: &Algebra, k: u32| match &a.elems[k as usize] {
            Elem::Num(v) => ordered::number_text(v),
            Elem::Set(v) if v.is_empty() => "∅".into(),
            Elem::Set(v) => format!("⦃{}⦄", v.iter().map(|k| a.atoms[*k as usize].clone()).collect::<Vec<_>>().join(",")),
            _ => a.text(k),
        };
        Ok(match l {
            Later::Atoms(k) => {
                let Some(a) = eval::table(k, params)? else { return Ok(None) };
                let f = a.finite.as_ref().ok_or_else(|| format!("{k} の台の元を並べられないので、原子を探せません"))?;
                let atoms: Vec<String> = fieldnum::poset::atoms(f).into_iter().map(|e| shown(&a, e)).collect();
                Some(if atoms.is_empty() { "(∅)".into() } else { format!("(⦃{}⦄)", atoms.join(",")) })
            }
            Later::Bound(k, one) => {
                let Some(a) = eval::table(k, params)? else { return Ok(None) };
                let end = a.finite.as_ref().and_then(|f| if *one { f.one } else { f.zero });
                Some(shown(&a, end.ok_or_else(|| format!("{k} の {} が決まっていません", u8::from(*one)))?))
            }
            Later::Best(k, up, z, cond, text, open) if !open.is_empty() => {
                let Some(a) = eval::table(k, params)? else { return Ok(None) };
                eval::best_cases(&a, *up, z, cond, text, open, &|e| shown(&a, e), params)?
            }
            Later::Best(k, up, z, cond, text, _) => eval::best(k, *up, z, cond, text, params)?.map(|(a, set, top)| {
                let list = set.iter().map(|e| a.text(*e as u32)).collect::<Vec<_>>().join(", ");
                let note = format!("{{{list}}} の、{k} の順序で{}の元は {}", if *up { "最大" } else { "最小" }, a.text(top));
                MEMORY.with(|m| m.borrow_mut().readings.push((k.clone(), note)));
                format!("({})", shown(&a, top))
            }),
            Later::Value(k, x) => eval::value(k, x, params)?.map(|(a, v)| format!("({})", shown(&a, v))),
        })
    }
}

/// 行が使った、含意の読み方などの知らせ。値に置き換えた式のスライダーも、使ったと数える
pub(crate) fn readings() -> Vec<(String, String)> {
    let (notes, sliders) = MEMORY.with(|m| {
        let m = m.borrow();
        let mut sliders = m.sliders.clone();
        // 値に置き換えた行には、代数の台・演算のスライダーの字が残らない
        if !m.world.later.borrow().is_empty() {
            m.used.iter().filter_map(|k| m.world.source(k).ok()).for_each(|s| sliders.extend(s.sliders.iter().cloned()));
        }
        (m.readings.clone(), sliders)
    });
    crate::expand::note_params(&sliders);
    let mut out: Vec<(String, String)> = Vec::new();
    notes.into_iter().for_each(|n| if !out.contains(&n) { out.push(n) });
    out
}

/// 行の読み方の注を足す
pub(crate) fn tell(k: &str, note: String) {
    MEMORY.with(|m| m.borrow_mut().readings.push((k.to_string(), note)));
}

/// 式を値に置き換えた文 `text` の、スライダーを使ったと数える
pub(crate) fn use_sliders(text: &str, params: &Params) {
    let found = crate::parser::tokenize(text).unwrap_or_default().into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).filter(|v| params.contains_key(v));
    MEMORY.with(|m| m.borrow_mut().sliders.extend(found));
}

/// 順序だけの代数の、順序の見せ方
pub(crate) fn order_sign(k: &str) -> String {
    world().source(k).ok().and_then(|s| s.order.as_deref().map(ordered::shown)).unwrap_or_default()
}

/// 代数の行があるか・その代数（行に直に書いた台と順序も）
pub(crate) fn is_source(k: &str) -> bool {
    MEMORY.with(|m| m.borrow().world.sources.contains_key(k))
}

/// 有限の関係 `R`（組の集合の名前・`x R y⇔…` の行）を、出てくる元の上の順序と見たもの。関係の名前でなければ None
pub(crate) fn relation(name: &str, params: &Params) -> Option<Result<ordered::Poset, String>> {
    let defs = crate::expand::current_defs();
    let lines: Vec<String> = defs.views.lines().into_iter().map(String::from).collect();
    let mut elems: Vec<Elem> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let mut at = |e: Elem| {
        elems.iter().position(|x| *x == e).unwrap_or_else(|| {
            elems.push(e);
            elems.len() - 1
        })
    };
    let points = crate::expand::is_set_name(name).then(|| crate::value_logic::finite::points(&crate::views::written(name), params)).flatten();
    if let Some(points) = points {
        let mut points = points;
        points.sort();
        for p in points {
            let half = p.len() / 2;
            if p.is_empty() || p.len() % 2 == 1 {
                return None;
            }
            let side = |v: &[crate::exact::num::Rat]| if let [x] = v { Elem::Num(x.clone()) } else { Elem::Tuple(v.to_vec()) };
            pairs.push((at(side(&p[..half])), at(side(&p[half..]))));
        }
    } else {
        for (x, y) in Lines::read(&lines, params).pairs(name)? {
            let tag = |t: &str| eval::number(t, params).map_or_else(|| Elem::Tag(crate::views::unwritten(t.trim())), Elem::Num);
            pairs.push((at(tag(&x)), at(tag(&y))));
        }
    }
    let n = elems.len();
    let order = fieldnum::poset::Order::new(n, &mut |a, b| pairs.contains(&(a, b)));
    let a = from_tables(name, elems, fieldnum::finite_algebra::Finite::default());
    Some(crate::views::order::from_pairs(name, Algebra { finite: None, ordered: true, ..a }, order))
}

/// 行に直に書いた台と順序 `D`・`≼` の代数
pub(crate) fn direct(set: &str, sign: &str, params: &Params) -> Option<Source> {
    let defs = crate::expand::current_defs();
    let lines: Vec<String> = defs.views.lines().into_iter().map(String::from).collect();
    let table = Lines::read(&lines, params);
    let s = table.ordered(set, sign)?;
    // 書き並べた台は、短く
    let shown = match s.carrier.as_ref() {
        Some(c) if c.named => crate::expand::screen_name(&crate::views::unwritten(&c.text)),
        Some(c) if c.text.chars().count() <= 24 => c.text.replace('⦃', "{").replace('⦄', "}").replace(',', ", "),
        _ => "{…}".into(),
    };
    Some(Source { name: format!("({shown}, {})", ordered::shown(sign)), ..s })
}

/// 代数 `k` を使ったと数える（代数・台・演算の行と、そこに出てくるスライダー。変わったら計算し直す）
pub(crate) fn note_algebra(k: &str) {
    crate::expand::note_used(k);
    if let Ok(s) = world().source(k) {
        s.from.iter().for_each(|n| crate::expand::note_used(n));
        if !s.ops.contains_key(&Role::Imp) {
            crate::expand::note_used(&format!("{k}⇒"));
        }
        crate::expand::note_params(&s.sliders);
    }
}

/// ⚙「読む代数」: 添字の無い演算（値の演算に書き直してある `@band(x,y)`）を、代数 `k` で読んだ文。`k` が None なら、
/// 選べる行か（代数の行が一覧にあり、値の演算がある）だけを見る
pub(crate) fn read_as(text: &str, k: Option<&str>) -> Result<Option<String>, String> {
    let world = world();
    let ops = [("@band", Role::And), ("@bor", Role::Or), ("@bnot", Role::Not), ("@bimp", Role::Imp)];
    if world.sources.is_empty() || !ops.iter().any(|o| text.contains(o.0)) {
        return Ok(None);
    }
    let Some(k) = k else { return Ok(Some(text.to_string())) };
    let s = world.source(k)?;
    if world.flavor(&s) != Flavor::Rule {
        return Err(format!("代数 {k} は、元が札・組・集合か、演算が表なので、∧_{k} のように添字を付けて書いてください"));
    }
    if text.contains("@bxor") {
        return Err("⊕ は、代数で読み替えられません（∧・∨・¬ で書いてください）".into());
    }
    let mut out = text.to_string();
    for (op, role) in ops {
        if out.contains(op) {
            if role == Role::Imp && world.no_implication(k) || role != Role::Imp && !s.ops.contains_key(&role) {
                return Err(format!("{k} の {} が決まっていません（代数の行か、演算の行で決めてください）", role.sign()));
            }
            out = out.replace(op, &hidden(k, role.tail()));
        }
    }
    note_algebra(k);
    Ok(Some(out))
}

/// 文字の無い文 [`Query::Truth`] の真偽（決められなければ None）
pub(crate) fn settled_truth(text: &str, params: &Params) -> Option<bool> {
    let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    let mut t = crate::value_logic::finite::Truth::new(params);
    if let Ok(v) = t.at(Vec::new(), &f) {
        crate::expand::note_params(&t.used);
        return Some(v);
    }
    match eval::judged(text, params)? {
        crate::judge::Answer::Known(v, _) => Some(v),
        _ => None,
    }
}

/// 代数 `k` の作り方（組の行の代数なら None）
pub(crate) fn derived(k: &str) -> Option<crate::views::set_algebra::derived::Derived> {
    world().source(k).ok()?.derived.clone()
}

/// 名前の LaTeX（`K1` → `K_{1}`）
pub(crate) fn latex_name(k: &str) -> String {
    match crate::expand::split_subscript(k) {
        Some((h, d)) => format!("{h}_{{{d}}}"),
        None if k.chars().count() > 1 => format!("\\{k}"),
        None => k.to_string(),
    }
}

/// 台の LaTeX（名前が無ければ、代数の名前）
pub(crate) fn latex_set(k: &str) -> String {
    let named = world().source(k).ok().and_then(|s| s.carrier.clone()).filter(|c| c.named).map(|c| crate::views::unwritten(&c.text));
    latex_name(named.as_deref().unwrap_or(k))
}

/// 妥当・帰結の行の答え
pub(crate) struct Validity {
    pub name: String,
    pub letters: Vec<String>,
    /// 番号の表だけの代数の答え（ほかは `text`）
    pub verdict: Option<Verdict>,
    /// 定義の文 $\forall x\in B\ ([\![\varphi]\!]\in E)$ を調べた答えの文
    pub text: String,
    /// 反例での値（等式なら両側の値）
    pub value: Option<String>,
    /// 指定値（結論が値のとき）
    pub designated: Option<String>,
    /// 前提が一度も満たされない
    pub vacuous: bool,
    /// 式で使った 0 と 1
    pub bounds: Option<(String, String)>,
}

/// 妥当・帰結の行を調べる。数の代数は、定義を書いた ∀ の行と同じ計算（有限なら全部の組、区間なら文書 31 の判定）、
/// 札・部分集合の代数は番号の表
pub(crate) fn asked_models(asked: &Asked, params: &Params) -> Result<Validity, String> {
    let Ast::Models(k, given, goal) = &*asked.0 else { return Err("妥当の行を読めません".into()) };
    let world = world();
    let source = world.source(k)?;
    let made = eval::table(k, params)?;
    let mut out = Validity { name: k.clone(), letters: Vec::new(), verdict: None, text: "調べている途中（まだ決まらない）".into(), value: None, designated: None, vacuous: false, bounds: None };
    let Some(mut a) = made else { return Ok(out) };
    // 開集合の全部は並べられない: 切った開集合の組で、反例だけを探す
    let open = opens::is(&source);
    if open {
        a = opens::sample(&source, params)?;
    }
    let key = &crate::timing::digest(&[&"algebra models", &a.stamp, &*asked.0]);
    let mut uses = false;
    for x in given.iter().chain([&**goal]) {
        x.walk(&mut |x| uses |= matches!(x, Ast::Const(..)));
        for n in x.letters(&world) {
            if !out.letters.contains(&n) && a.index(&Elem::Tag(n.clone())).is_none() {
                out.letters.push(n);
            }
        }
    }
    if uses {
        let bound = |one: bool| world.constant(k, one).map(|t| eval::number(&t, params).map_or(t, |v| v.to_string()));
        out.bounds = match &a.finite {
            Some(f) => f.zero.zip(f.one).map(|(z, o)| (a.text(z), a.text(o))),
            None => bound(false).ok().zip(bound(true).ok()),
        };
    }
    out.designated = eval::is_value(goal).then(|| match &a.finite {
        Some(_) => a.designated_text(),
        None => world.designated(k).unwrap_or_default().replace('⦃', "{").replace('⦄', "}"),
    });
    if open {
        let r = eval::valid(&a, given, goal, params, key)?;
        (out.value, out.vacuous) = (r.value, false);
        match r.verdict {
            Verdict::Checked(n) | Verdict::Tried(n) => {
                out.text = format!("真か偽か、この方法では決められません（3 個の点で切った開集合の {} 組では成り立つ。すべてを調べたのではない）", crate::timing::count_text(n as f64));
            }
            v => out.verdict = Some(v),
        }
        return Ok(out);
    }
    if a.finite.is_some() {
        // 決めていない含意は、2 つの定義が同じときだけ
        let mut implied = false;
        goal.walk(&mut |x| implied |= matches!(x, Ast::Op(_, Role::Imp, _)));
        given.iter().for_each(|g| g.walk(&mut |x| implied |= matches!(x, Ast::Op(_, Role::Imp, _))));
        if implied && !a.implied {
            match eval::implication_reading(k, params)? {
                Reading::Missing(reason) => return Err(format!("{reason}。a ⇒_{k} b = … の行を足してください")),
                // ¬a∨b の隠れた関数とは違う値なので、番号の表で
                Reading::Largest(note) => {
                    MEMORY.with(|m| m.borrow_mut().readings.push((k.clone(), note)));
                    let r = eval::valid(&a, given, goal, params, key)?;
                    (out.verdict, out.value, out.vacuous) = (Some(r.verdict), r.value, r.vacuous);
                    return Ok(out);
                }
                _ => {}
            }
        }
    }
    if world.flavor(&source) != Flavor::Rule || world.from_table(k) {
        let r = eval::valid(&a, given, goal, params, key)?;
        out.verdict = Some(r.verdict);
        out.value = r.value;
        out.vacuous = r.vacuous;
        return Ok(out);
    }
    if a.finite.is_none() && !source.ops.contains_key(&Role::Imp) {
        let mut implied = false;
        goal.walk(&mut |x| implied |= matches!(x, Ast::Op(_, Role::Imp, _)));
        if implied {
            if let Reading::Missing(reason) = eval::implication_reading(k, params)? {
                return Err(format!("{reason}。a ⇒_{k} b = … の行を足してください"));
            }
        }
    }
    let text = world.valid(k, given, goal)?;
    let answered = match crate::value_logic::finite::statement(&text, params, true).or_else(|| crate::judge::statement_row(&text, params)) {
        Some(r) => r.map(|_| crate::expand::kind_label())?,
        None => None,
    };
    out.text = answered.unwrap_or_else(|| "真か偽か、この方法では決められません（分数で正確に計算できない式か、終わりの無い台があります）".into());
    if out.letters.is_empty() {
        // 文字の無い文に、組の数や反例は無い
        out.text = out.text.split('。').next().unwrap_or("").to_string();
    }
    let small = a.finite.as_ref().is_some_and(|f| (f.n as u64).checked_pow(out.letters.len() as u32).is_some_and(|n| n <= 1 << 17));
    if small {
        if let Ok(r) = eval::valid(&a, given, goal, params, &format!("{key} table")) {
            out.value = r.value;
            out.vacuous = r.vacuous;
        }
    }
    Ok(out)
}

/// 字句が代数の添字を取る演算か（一般の定義の引数の種類「代数」の見分け）
pub(crate) fn takes_index(t: &Tok) -> bool {
    matches!(t, Tok::Rel(_) | Tok::Plus | Tok::Star | Tok::Cross) || matches!(t, Tok::Sym(c) if crate::operations::is_star(*c)) || matches!(t, Tok::Sym(c) if "∧∨¬⇒⇐⇔⊕⊓⊔⊨⊭".contains(*c))
}
