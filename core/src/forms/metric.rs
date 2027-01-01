//! 計量と、計量を使う演算（文書 39 の WF4）: 星 $\star$・内積 $\langle\alpha,\beta\rangle$・体積の形式 $\mathrm{vol}_g$・$X^\flat$・$\alpha^\sharp$・余微分 $\delta$・
//! ラプラス $\Delta_H$。
//!
//! - 計量は、行 `g=…`（行列・$dx\otimes dx$ の和・$dx^2$ の和）か `ds^2=…`（[`Book::metric`]）。名前を添えた $\star_h$・$\mathrm{vol}_h$ なら、行 `h=…`。
//!   どちらも無ければ、座標の文字から決まる標準の計量（[`Book::plain`]。極座標なら $dr^2+r^2d\theta^2$）
//! - 向きは座標の順。体積の係数は $\sqrt{|\det g|}$ で、$r$ と、極の角の $\sin$ は正とする（使ったら行の下に書く）。符号の分からない式は絶対値のまま
//! - 符号と小行列式は、外積代数の芯 [`fieldnum::exterior`] を呼ぶ。約束は $\alpha\wedge\star\beta=\langle\alpha,\beta\rangle\,\mathrm{vol}$・
//!   $\delta=(-1)^{n(k+1)+1}\star d\star$・$\Delta_H=d\delta+\delta d$（文書 39 の D6）

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use fieldnum::canonical::Ring;
use fieldnum::exterior::{self, Ext, Matrix};

use super::algebra::{ordered, Coord, Form};
use super::operate::Vector;
use super::read::{glue, Book, Text, DEEP};
use crate::exact::assume::{self, Assumptions, Props, Sign};
use crate::exact::term::{add, call, mul, neg, pow, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::parser::Tok;

/// 計量の行の名前（画面の `viewNames.ts` と同じ）
pub(crate) const LINE: &str = "ds²";

/// 式の環。掛ける回数に限りを付ける（大きい次元の、斜めの計量）
struct Terms {
    left: Cell<usize>,
}

impl Terms {
    fn new() -> Terms {
        Terms { left: Cell::new(200_000) }
    }
}

impl Ring for Terms {
    type E = Term;

    fn zero(&self) -> Term {
        Term::zero()
    }

    fn one(&self) -> Term {
        Term::one()
    }

    fn add(&self, a: &Term, b: &Term) -> Term {
        add(vec![a.clone(), b.clone()])
    }

    fn neg(&self, a: &Term) -> Term {
        neg(a.clone())
    }

    fn mul(&self, a: &Term, b: &Term) -> Term {
        self.left.set(self.left.get().saturating_sub(1 + a.size() * b.size() / 16));
        mul(vec![a.clone(), b.clone()])
    }

    fn is_zero(&self, a: &Term) -> bool {
        a.is_zero()
    }

    fn stopped(&self) -> bool {
        self.left.get() == 0
    }
}

thread_local! {
    /// 整理した式（文字のままの計算なので、スライダーの値では変わらない）
    static TIDY: RefCell<HashMap<(Term, String), Term>> = RefCell::default();
}

/// [`vanish::simple`] と同じ。定義の行は、ほかの行を読むたびに計算するので、答えを覚えておく
pub(super) fn simple(t: &Term, a: &Assumptions) -> Term {
    let key = (t.clone(), if a.is_empty() { String::new() } else { format!("{a:?}") });
    if let Some(known) = TIDY.with(|m| m.borrow().get(&key).cloned()) {
        return known;
    }
    let out = vanish::simple(t, a);
    TIDY.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4000 {
            m.clear();
        }
        m.insert(key, out.clone());
    });
    out
}

const LARGE: &str = "計算が大きすぎます（座標の少ない計量か、斜めの項の無い計量にしてください）";

/// 計量
#[derive(Debug)]
pub(crate) struct Metric {
    /// 座標（向きの順）
    pub names: Vec<Coord>,
    /// $g_{ij}$・$g^{ij}$
    pub rows: Vec<Vec<Term>>,
    inverse: Vec<Vec<Term>>,
    det: Term,
    /// $\sqrt{|\det g|}$ と、決めた符号（「r > 0」「sin θ > 0」と、スライダーの今の値の符号）。使うときに計算する（[`Book::root_of`]）
    root: OnceCell<(Term, Vec<String>)>,
    /// 行の下に書く文（どの計量か）
    label: String,
    source: Option<String>,
}

impl Metric {
    /// 「dr² + r² dθ²」
    pub fn text(&self) -> String {
        quadratic_text(&self.names, &self.rows)
    }

    pub fn order(&self) -> String {
        listed(&self.names)
    }

    /// $g^{ij}$
    pub fn inverse(&self) -> &[Vec<Term>] {
        &self.inverse
    }

    /// 「 g = dr² + r² dθ²」（どの計量か）
    pub fn label(&self) -> &str {
        &self.label
    }
}

fn shown(c: &Coord) -> String {
    crate::expand::screen_name(&c.name())
}

fn listed(names: &[Coord]) -> String {
    format!("({})", names.iter().map(shown).collect::<Vec<_>>().join(", "))
}

/// 計量の表の、地の文
fn quadratic_text(names: &[Coord], rows: &[Vec<Term>]) -> String {
    let mut items: Vec<(Vec<Coord>, Term)> = Vec::new();
    for (i, a) in names.iter().enumerate() {
        for (j, b) in names.iter().enumerate().skip(i) {
            let c = if i == j { rows[i][i].clone() } else { mul(vec![Term::int(2), rows[i][j].clone()]) };
            if !c.is_zero() {
                items.push((vec![a.clone(), b.clone()], simple(&Book::readable(&c), &Assumptions::new())));
            }
        }
    }
    crate::views::forms::written(&items, |k| if k[0] == k[1] { format!("d{}²", shown(&k[0])) } else { format!("d{} d{}", shown(&k[0]), shown(&k[1])) })
}

/// 計量の種類（標準の計量）
enum Plain {
    Flat,
    /// 角の番号: 極座標・円柱座標
    Polar(usize),
    /// 球座標 (r, θ, φ)。θ は z 軸からの角
    Sphere,
}

impl Book<'_> {
    /// 行の下に書く約束（同じ文は 1 度だけ）
    pub(super) fn say(&self, text: String) {
        let mut said = self.said.borrow_mut();
        if !said.contains(&text) {
            said.push(text);
        }
    }

    pub(crate) fn said(&self) -> Vec<String> {
        self.said.borrow().clone()
    }

    /// 行と、行が使う名前の右辺に出る座標を集める（標準の計量の次元を決める）。座標の名前のままの引数 f(x,y,z) も
    pub(super) fn gather(&self, text: &str) {
        let mut seen: Vec<String> = Vec::new();
        let mut todo = vec![text.to_string()];
        while let Some(s) = todo.pop() {
            let Some(t) = Text::read(&s).filter(|_| seen.len() < 8 * DEEP) else { continue };
            for k in 0..t.toks.len() {
                let Some(v) = t.var(k) else { continue };
                match self.sides(v) {
                    Some((args, right)) if !seen.iter().any(|n| n == v) => {
                        seen.push(v.to_string());
                        let args: Vec<Option<Coord>> = args.iter().map(|a| self.coord(&crate::views::unwritten(a))).collect();
                        self.world.borrow_mut().extend(args.into_iter().flatten());
                        todo.push(right.to_string());
                    }
                    Some(_) => {}
                    None if self.params.contains_key(v) => {}
                    None => self.world.borrow_mut().extend(self.coord(v)),
                }
            }
        }
    }

    // ---- 計量を決める ----

    /// 計量の名前 `g`・`h`（$\star_h$）の行か、`ds^2=` の行の右辺。行が無い・計量の形でなければ None
    fn metric_source(&self, name: Option<&str>) -> Option<(String, Vec<Coord>, String)> {
        let row = |n: &str| {
            let (args, right) = self.sides(n)?;
            let args: Option<Vec<Coord>> = args.iter().map(|a| self.coord(&crate::views::unwritten(a))).collect();
            self.metrical(right).then_some((n.to_string(), args?, right.to_string()))
        };
        match name {
            Some(n) => row(n),
            None => row("g").or_else(|| self.lines.iter().find_map(|l| Some((LINE.to_string(), Vec::new(), interval(l)?.to_string())))),
        }
    }

    /// 右辺が計量の形か: 正方行列か、dx の 2 次式
    fn metrical(&self, right: &str) -> bool {
        let Some(t) = Text::read(right) else { return false };
        t.tok(0) == Some(&Tok::LMat) && t.close(0) == Some(t.toks.len() - 1) || self.is_form(right) && self.read_metric(right).is_ok_and(|f| f.tensor && f.degree == 2 && !f.mixed)
    }

    fn read_metric(&self, right: &str) -> Result<Form, String> {
        let t = Text::read(right).ok_or("計量の式を読めません")?;
        match self.quadratic(&t, true) {
            Some(q) => q,
            None => self.read_at(right, 1),
        }
    }

    /// 計量の行の答え（`g=…` の行列に座標が入るとき・`ds^2=…`）。ほかの行は None
    pub(crate) fn metric_row(&self, line: &str) -> Option<Result<Rc<Metric>, String>> {
        let name = match interval(line) {
            Some(_) => LINE,
            None => {
                let (left, right) = line.split_once('=')?;
                let left = left.trim();
                if left != "g" && !left.starts_with("g(") || !right.contains('⟦') || self.params.contains_key("g") {
                    return None;
                }
                let moves = !self.letters(right, 0).is_empty() || left.len() > 1;
                if !moves || self.metric_source(Some("g")).is_none() {
                    return None;
                }
                "g"
            }
        };
        let source = match name {
            LINE => (LINE.to_string(), Vec::new(), interval(line)?.to_string()),
            _ => self.metric_source(Some("g"))?,
        };
        self.gather(&source.2);
        Some(self.built(source, &BTreeSet::new()))
    }

    /// 名前 `name` の行が、計量の形か
    pub(super) fn is_metric(&self, name: &str) -> bool {
        self.metric_source(Some(name)).is_some()
    }

    /// 計量の形の定義の行 `name = dx²+…` の計量（図のため。計量として読めなければ None）
    pub(crate) fn named_metric(&self, name: &str) -> Option<Rc<Metric>> {
        let source = self.metric_source(Some(name))?;
        self.gather(&source.2);
        self.built(source, &BTreeSet::new()).ok()
    }

    /// 形式・ベクトルの文字 `used` のある所の計量
    pub(super) fn metric(&self, name: Option<&str>, used: &BTreeSet<Coord>) -> Result<Rc<Metric>, String> {
        let shown_name = name.map(crate::expand::screen_name);
        for n in name.map_or(vec!["g", LINE], |n| vec![n]) {
            crate::expand::note_used(n);
        }
        let m = match self.metric_source(name) {
            Some(s) => {
                let (n, right) = (s.0.clone(), s.2.clone());
                crate::views::note_sliders(&right, self.params);
                let m = self.built(s, used)?;
                if let Some(c) = used.iter().find(|c| !m.names.contains(c)) {
                    let of = if n == LINE { n } else { format!("計量 {}", crate::expand::screen_name(&n)) };
                    return Err(format!("{of} の座標は {} なので、座標 {} の入った式には使えません", m.order(), shown(c)));
                }
                m
            }
            None if name.is_some() && (name != Some("g") || self.sides("g").is_some()) => {
                let n = shown_name.unwrap_or_default();
                return Err(format!("{n} を計量として読めません（{n} = dx² + dy² か、対称な行列の行を足してください）"));
            }
            None => self.plain(used)?,
        };
        self.say(format!("計量は{}", m.label));
        Ok(m)
    }

    /// 共変微分の座標と計量（[`crate::derivatives::covariant`]）: 計量の行 `g=…`・`ds^2=…`
    pub(crate) fn chart(&self, line: &str) -> Result<Rc<Metric>, String> {
        self.gather(line);
        for n in ["g", LINE] {
            crate::expand::note_used(n);
        }
        let s = self.metric_source(None).ok_or("計量の行を読めません（g = dx² + dy² か、対称な行列の行にしてください）")?;
        crate::views::note_sliders(&s.2, self.params);
        self.built(s, &BTreeSet::new())
    }

    /// 計量の行が無いときの、座標 `names` の標準の計量
    pub(crate) fn chart_on(&self, names: &[String]) -> Result<Rc<Metric>, String> {
        self.plain(&names.iter().map(|n| Coord::named(n)).collect())
    }

    /// 行の中の形式に出る座標の、ふつうの並び（2 つ以上に広げる）
    pub(crate) fn coordinates(&self, line: &str) -> Option<Vec<String>> {
        self.gather(line);
        let used = self.world.borrow().clone();
        let names = self.ambient_of(&used, used.len().max(2)).ok().or_else(|| self.ambient_of(&used, 3).ok()).filter(|_| !used.is_empty())?;
        Some(names.iter().map(Coord::name).collect())
    }

    /// 行の下に書く約束を足す
    pub(crate) fn say_line(&self, text: &str) {
        self.say(text.into());
    }

    /// 行の右辺から
    fn built(&self, (name, args, right): (String, Vec<Coord>, String), used: &BTreeSet<Coord>) -> Result<Rc<Metric>, String> {
        if let Some(m) = self.metrics.borrow().iter().find(|m| m.source.as_deref() == Some(name.as_str()) && used.iter().all(|c| m.names.contains(c))) {
            return Ok(m.clone());
        }
        self.survey(&right);
        let t = Text::read(&right).ok_or("計量の式を読めません")?;
        let what = if name == LINE { name.clone() } else { format!("計量 {}", crate::expand::screen_name(&name)) };
        let (names, rows) = if t.tok(0) == Some(&Tok::LMat) {
            let cells: Vec<Vec<String>> = t.split(1, t.toks.len() - 1, &Tok::Semi).into_iter().map(|(a, b)| t.split(a, b, &Tok::Comma).into_iter().map(|(p, q)| self.coefficient(&t, p, q)).collect()).collect();
            let n = cells.len();
            if cells.iter().any(|r| r.len() != n) {
                return Err(format!("{what} は正方行列にしてください"));
            }
            let rows = cells.iter().map(|r| r.iter().map(|c| self.coefficient_term(c)).collect()).collect::<Result<Vec<Vec<Term>>, String>>()?;
            let names = if args.len() == n {
                args
            } else {
                let own: BTreeSet<Coord> = cells.iter().flatten().flat_map(|c| self.letters(c, 0)).chain(used.iter().cloned()).collect();
                let wide: BTreeSet<Coord> = own.union(&self.world.borrow()).cloned().collect();
                // sin²θ のように θ だけの 2 次元の計量は、球面の (θ, φ)
                let angles = [Coord::named("theta"), Coord::named("phi")];
                if n == 2 && own.iter().eq(angles[..1].iter()) && wide.iter().all(|c| angles.contains(c)) {
                    return self.arranged(name, angles.to_vec(), &cells, &what);
                }
                time_first(self.ambient_of(&wide, n).or_else(|_| self.ambient_of(&own, n)).map_err(|e| format!("{what} の行・列と座標の対応が決まりません（{e}）"))?)
            };
            (names, rows)
        } else {
            let f = self.read_metric(&right)?;
            let names = time_first(f.coords().into_iter().collect());
            let at = |i: &Coord, j: &Coord| f.terms.get(&vec![i.clone(), j.clone()]).map_or(Ok(Term::zero()), |c| self.coefficient_term(c));
            let rows = names.iter().map(|i| names.iter().map(|j| at(i, j)).collect()).collect::<Result<Vec<Vec<Term>>, String>>()?;
            (names, rows)
        };
        let uneven = (0..names.len()).flat_map(|i| (0..i).map(move |j| (i, j))).find(|(i, j)| !simple(&crate::exact::term::sub(rows[*i][*j].clone(), rows[*j][*i].clone()), &Assumptions::new()).is_zero());
        if let Some((i, j)) = uneven {
            return Err(format!("{what} は対称ではないので、計量になりません（{} と {} の成分を入れ替えると値が違います）", shown(&names[j]), shown(&names[i])));
        }
        let label = format!("{} {}", if name == LINE { String::new() } else { format!(" {} =", crate::expand::screen_name(&name)) }, quadratic_text(&names, &rows));
        let m = Rc::new(self.finished(names, rows, label, Some(name), &what)?);
        self.metrics.borrow_mut().push(m.clone());
        Ok(m)
    }

    /// 座標の並びの決まった行列の計量
    fn arranged(&self, name: String, names: Vec<Coord>, cells: &[Vec<String>], what: &str) -> Result<Rc<Metric>, String> {
        let rows = cells.iter().map(|r| r.iter().map(|c| self.coefficient_term(c)).collect()).collect::<Result<Vec<Vec<Term>>, String>>()?;
        if !simple(&crate::exact::term::sub(rows[0][1].clone(), rows[1][0].clone()), &Assumptions::new()).is_zero() {
            return Err(format!("{what} は対称ではないので、計量になりません"));
        }
        let label = format!(" {} = {}", crate::expand::screen_name(&name), quadratic_text(&names, &rows));
        let m = Rc::new(self.finished(names, rows, label, Some(name), what)?);
        self.metrics.borrow_mut().push(m.clone());
        Ok(m)
    }

    /// 逆の表と体積
    fn finished(&self, names: Vec<Coord>, rows: Vec<Vec<Term>>, label: String, source: Option<String>, what: &str) -> Result<Metric, String> {
        let r = Terms::new();
        let n = names.len();
        let table = Matrix::new(rows.clone(), n);
        let det = exterior::determinant(&r, &table)?.ok_or(LARGE)?;
        let (det, none) = (simple(&det, &Assumptions::new()), Assumptions::new());
        let decided = vanish::decide(&det, &none, &[], self.params);
        if !matches!(decided, vanish::Zero::Never(..)) {
            return Err(if matches!(decided, vanish::Zero::Always(_)) { format!("{what} は退化しています（行列式が 0）。逆が無いので、⋆・♯・体積は計算できません") } else { format!("{what} の行列式が 0 でないことを確かめられません") });
        }
        let under = pow(det.clone(), Term::int(-1));
        // クラメルの公式: g^{ij} は、i 列目を e_j に替えた行列式を det で割ったもの
        let cell = |i: usize, j: usize| -> Option<Term> {
            let put = (0..n).map(|row| (0..n).map(|c| if c == i { if row == j { Term::one() } else { Term::zero() } } else { rows[row][c].clone() }).collect()).collect();
            let top = exterior::determinant(&r, &Matrix::new(put, n)).ok()??;
            Some(simple(&mul(vec![top, under.clone()]), &none))
        };
        let inverse = (0..n).map(|i| (0..n).map(|j| cell(i, j)).collect()).collect::<Option<Vec<Vec<Term>>>>().ok_or(LARGE)?;
        Ok(Metric { names, rows, inverse, det, root: OnceCell::new(), label, source })
    }

    /// $\sqrt{|\det g|}$ と、決めた符号
    pub(crate) fn root_of<'m>(&self, m: &'m Metric) -> &'m (Term, Vec<String>) {
        m.root.get_or_init(|| self.root(&m.det, &m.names))
    }

    /// 体積の係数。決めた符号を、行の下に書く
    fn volume_of(&self, m: &Metric) -> Term {
        let (root, assumed) = self.root_of(m);
        if !assumed.is_empty() {
            self.say(format!("{} の所で", assumed.join("・")));
        }
        root.clone()
    }

    /// $\sqrt{|\det g|}$ と、正とした式
    fn root(&self, det: &Term, names: &[Coord]) -> (Term, Vec<String>) {
        // sin θ を 1 つの文字に置く
        let mut angles: Vec<(Term, String)> = Vec::new();
        let hidden = hide(det, names, &mut angles);
        let mut base = Assumptions::new();
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(&hidden, &mut vars);
        for v in &vars {
            let sign = match self.params.get(v) {
                Some(c) if c.im == 0.0 && c.re > 0.0 => Props::POSITIVE,
                Some(c) if c.im == 0.0 && c.re < 0.0 => Props::NEGATIVE,
                _ => Props::REAL,
            };
            base.set(v, sign);
        }
        let marks: Vec<(String, String)> = vars
            .iter()
            .filter_map(|v| match angles.iter().find(|a| a.1 == *v) {
                Some((Term::Fn(_, inner), _)) => match inner.as_slice() {
                    [Term::Sym(s)] => Some((v.clone(), format!("sin {}", crate::expand::screen_name(s)))),
                    _ => None,
                },
                _ => (v == "r" && names.iter().any(|c| c.name() == "r")).then(|| (v.clone(), "r".to_string())),
            })
            .collect();
        let root = |a: &Assumptions| {
            let size = match assume::sign(&hidden, a) {
                Sign::Pos | Sign::NonNeg => hidden.clone(),
                Sign::Neg | Sign::NonPos => neg(hidden.clone()),
                _ => call(Func::Abs, vec![hidden.clone()]),
            };
            simple(&assume::refine(&pow(size, Term::rat(1, 2)), a), a)
        };
        let all = marks.iter().fold(base.clone(), |a, (v, _)| a.with(v, Props::POSITIVE));
        let best = root(&all);
        // 正とした文字のうち、答えが変わるものだけを書く
        let mut assumed: Vec<String> = marks.iter().filter(|(v, _)| root(&marks.iter().filter(|m| m.0 != *v).fold(base.clone(), |a, (v, _)| a.with(v, Props::POSITIVE))) != best).map(|m| format!("{} > 0", m.1)).collect();
        // スライダーの符号を使ったら、その文字も
        for v in vars.iter().filter(|v| self.params.contains_key(*v)) {
            let mut free = all.clone();
            free.set(v, Props::REAL);
            if root(&free) != best {
                assumed.push(format!("{} {} 0", crate::expand::screen_name(v), if self.params[v].re < 0.0 { "<" } else { ">" }));
            }
        }
        let back = angles.iter().fold(best, |t, (sin, v)| crate::exact::diff::subst_checked(&t, v, sin).unwrap_or(t));
        (back, assumed)
    }

    /// 座標の文字から決まる標準の計量
    fn plain(&self, used: &BTreeSet<Coord>) -> Result<Rc<Metric>, String> {
        let (names, kind) = self.plain_names(used)?;
        if let Some(m) = self.metrics.borrow().iter().find(|m| m.source.is_none() && m.names == names) {
            return Ok(m.clone());
        }
        let r2 = pow(Term::Sym("r".into()), Term::int(2));
        let on = |k: usize| match kind {
            Plain::Flat => Term::one(),
            Plain::Polar(angle) => if k == angle { r2.clone() } else { Term::one() },
            Plain::Sphere => match k {
                0 => Term::one(),
                1 => r2.clone(),
                _ => mul(vec![r2.clone(), pow(call(Func::Sin, vec![Term::Sym("theta".into())]), Term::int(2))]),
            },
        };
        let rows: Vec<Vec<Term>> = (0..names.len()).map(|i| (0..names.len()).map(|j| if i == j { on(i) } else { Term::zero() }).collect()).collect();
        let what = match kind {
            Plain::Flat => "標準の",
            Plain::Polar(_) if names.len() == 2 => "極座標の標準の",
            Plain::Polar(_) => "円柱座標の標準の",
            Plain::Sphere => "球座標（θ は z 軸からの角）の標準の",
        };
        let label = format!("{what} {}", quadratic_text(&names, &rows));
        let m = Rc::new(self.finished(names, rows, label, None, "計量")?);
        self.metrics.borrow_mut().push(m.clone());
        Ok(m)
    }

    /// 標準の計量の座標: 形式の文字と、同じ仲間の、行に出る文字
    fn plain_names(&self, used: &BTreeSet<Coord>) -> Result<(Vec<Coord>, Plain), String> {
        let world = self.world.borrow().clone();
        let used = if used.is_empty() { &world } else { used };
        let list = |names: &[&str]| names.iter().map(|n| Coord::named(n)).collect::<Vec<_>>();
        let ask = |c: &str| format!("座標が {c} だけでは、何次元の図形かが決まりません（計量の行 g = dx² + dy² か、ds² = dx² + dy² を足してください）");
        if used.is_empty() {
            return Err("座標が決まりません（計量の行 g = dx² + dy² か、ds² = dx² + dy² を足してください）".into());
        }
        let all = |family: &[Coord]| family.iter().filter(|c| used.contains(c) || world.contains(c)).cloned().collect::<Vec<_>>();
        let text = |v: &[Coord]| v.iter().map(shown).collect::<Vec<_>>().join(", ");
        let inside = |family: &[Coord]| used.iter().all(|c| family.contains(c));
        let square = list(&["x", "y", "z", "w"]);
        if inside(&square) {
            let last = square.iter().rposition(|c| used.contains(c) || world.contains(c)).unwrap_or(0);
            return if last == 0 { Err(ask("x")) } else { Ok((square[..=last].to_vec(), Plain::Flat)) };
        }
        let timed = [list(&["t"]), square].concat();
        if inside(&timed) && used.len() > 1 {
            let last = timed.iter().rposition(|c| used.contains(c) || world.contains(c)).unwrap_or(1);
            return Ok((timed[..=last].to_vec(), Plain::Flat));
        }
        if let Some((stem, _)) = used.first().and_then(Coord::numbered).filter(|(s, _)| used.iter().all(|c| c.numbered().is_some_and(|d| d.0 == *s))) {
            let last = used.iter().chain(&world).filter_map(Coord::numbered).filter(|c| c.0 == stem).map(|c| c.1).max().unwrap_or(1);
            return if last < 2 { Err(ask(&text(&all(&used.iter().cloned().collect::<Vec<_>>())))) } else { Ok(((1..=last).map(|k| Coord::named(&format!("{stem}{k}"))).collect(), Plain::Flat)) };
        }
        let round = list(&["r", "theta", "phi", "z"]);
        if inside(&round) {
            let has = all(&round);
            let flags = round.iter().map(|c| has.contains(c)).collect::<Vec<_>>();
            return match flags[..] {
                [true, true, false, false] => Ok((list(&["r", "theta"]), Plain::Polar(1))),
                [true, false, true, false] => Ok((list(&["r", "phi"]), Plain::Polar(1))),
                [true, true, false, true] => Ok((list(&["r", "theta", "z"]), Plain::Polar(1))),
                [true, false, true, true] => Ok((list(&["r", "phi", "z"]), Plain::Polar(1))),
                [true, true, true, false] => Ok((round[..3].to_vec(), Plain::Sphere)),
                _ => Err(format!("座標 {} の標準の計量が決まりません（計量の行 g = dr² + r² dθ² のように書いてください）", text(&has))),
            };
        }
        let own: Vec<Coord> = used.iter().cloned().collect();
        // u と v・q と p のような組は、もう片方が行にあれば足す
        let pairs = [&["u", "v", "w"][..], &["q", "p"], &["s", "t"]];
        let names = pairs.iter().map(|p| list(p)).find(|p| inside(p)).map(|p| all(&p)).unwrap_or(own);
        if names.len() < 2 {
            return Err(ask(&text(&names)));
        }
        if names.iter().any(|c| matches!(c.name().as_str(), "r" | "theta" | "phi")) {
            return Err(format!("座標 {} の標準の計量が決まりません（計量の行 g = … を足してください）", text(&names)));
        }
        Ok((names, Plain::Flat))
    }

    // ---- 計量を使う演算 ----

    /// 式が割っている式を覚える
    pub(crate) fn note_poles(&self, t: &Term) {
        match t {
            Term::Pow(b, e) => {
                if e.as_rat().is_some_and(|q| crate::exact::num::sign(q) < 0) && !self.poles.borrow().contains(b) {
                    self.poles.borrow_mut().push((**b).clone());
                }
                self.note_poles(b);
                self.note_poles(e);
            }
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|t| self.note_poles(t)),
            _ => {}
        }
    }

    pub(crate) fn divisors(&self) -> Vec<Term> {
        self.poles.borrow().clone()
    }

    /// $g^{ij}$ の表
    fn inverse_of(&self, m: &Metric) -> Matrix<Term> {
        m.inverse.iter().flatten().for_each(|t| self.note_poles(t));
        Matrix::new(m.inverse.clone(), m.names.len())
    }

    fn coefficient_term(&self, c: &str) -> Result<Term, String> {
        self.term(c).map(|t| {
            self.note_poles(&t.0);
            t.0
        }).map_err(|e| format!("係数 {c} を式のまま計算できません（{e}）"))
    }

    /// 芯の元に。番号は、計量の座標（向きの順）
    fn ext(&self, f: &Form, m: &Metric, what: &str) -> Result<Ext<Term>, String> {
        if f.tensor {
            return Err(format!("{what}は、∧ で書いた微分形式に使ってください（⊗ の式には使えません）"));
        }
        let r = Terms::new();
        let mut out = Ext::zero();
        for (key, c) in &f.terms {
            let written: Vec<usize> = key.iter().map(|k| m.names.iter().position(|n| n == k).ok_or("座標が計量にありません")).collect::<Result<_, _>>()?;
            let Some((key, odd)) = exterior::sorted(&written) else { continue };
            let c = self.coefficient_term(c)?;
            out.put(&r, key, if odd { neg(c) } else { c });
        }
        Ok(out)
    }

    /// 芯の元から（係数は整理する）
    fn unext(&self, x: Ext<Term>, m: &Metric, degree: usize, mixed: bool) -> Result<Form, String> {
        let mut out = Form { degree, mixed, ..Default::default() };
        for (key, c) in x.terms {
            let names: Vec<Coord> = key.iter().map(|k| m.names[*k].clone()).collect();
            let Some((key, odd)) = ordered(&names, &[]) else { continue };
            let c = self.written_term(&if odd { neg(c) } else { c })?;
            if c != "0" {
                out.terms.insert(key, c);
            }
        }
        Ok(out)
    }

    pub(super) fn written_term(&self, t: &Term) -> Result<String, String> {
        super::engine_text(&simple(t, &Assumptions::new())).ok_or_else(|| "答えの式を書けません".into())
    }

    /// 星 $\star\alpha$
    pub(super) fn star(&self, f: &Form, name: Option<&str>) -> Result<Form, String> {
        let m = self.metric(name, &self.used(f))?;
        self.say(format!("向きは {} の順", m.order()));
        let n = m.names.len();
        if f.degree > n {
            // d⋆f のように、次元を超えた次数の形式は 0
            if f.terms.is_empty() {
                return Ok(Form::default());
            }
            return Err(format!("{n} 次元には、{} 次の形式はありません", f.degree));
        }
        let x = exterior::star(&Terms::new(), &self.inverse_of(&m), &self.volume_of(&m), &self.ext(f, &m, "星 ⋆ ")?).ok_or(LARGE)?;
        let degree = if f.mixed { x.terms.keys().map(Vec::len).max().unwrap_or(0) } else { n - f.degree };
        self.unext(x, &m, degree, f.mixed)
    }

    /// 体積の形式 $\mathrm{vol}_g=\sqrt{|\det g|}\,dx_1\wedge\dots\wedge dx_n$（`used` は、同じ行の形式の文字）
    pub(super) fn volume(&self, name: Option<&str>) -> Result<Form, String> {
        self.star(&Form::scalar("1"), name)
    }

    /// 内積 $\langle\alpha,\beta\rangle$
    pub(super) fn inner(&self, a: &Form, b: &Form, name: Option<&str>) -> Result<Term, String> {
        if a.degree != b.degree || a.mixed || b.mixed {
            return Err(format!("内積 ⟨α, β⟩ は、同じ次数の形式どうしで計算します（{} 次と {} 次）", a.degree, b.degree));
        }
        let used = self.used(a).union(&self.used(b)).cloned().collect();
        let m = self.metric(name, &used)?;
        let r = Terms::new();
        let raised = exterior::induced(&r, &self.inverse_of(&m), &self.ext(b, &m, "内積")?).ok_or(LARGE)?;
        Ok(simple(&exterior::pair(&r, &self.ext(a, &m, "内積")?, &raised), &Assumptions::new()))
    }

    /// 余微分 $\delta=(-1)^{n(k+1)+1}\star d\star$
    pub(super) fn codifferential(&self, f: &Form, name: Option<&str>) -> Result<Form, String> {
        self.say("δ = (−1)^(n(k+1)+1) ⋆d⋆".into());
        let mut out: Option<Form> = None;
        let grades = if f.mixed { f.degrees() } else { vec![f.degree] };
        for k in grades {
            let part = Form { degree: k, mixed: false, tensor: f.tensor, terms: f.terms.iter().filter(|(key, _)| key.len() == k).map(|(a, b)| (a.clone(), b.clone())).collect_tree() };
            let next = if k == 0 {
                // 0 次の δ は 0（−1 次の形式は無い）
                Form { degree: 0, ..Default::default() }
            } else if let (1, Some(next)) = (k, self.one_letter(&part, name)?) {
                next
            } else {
                let once = self.star(&part, name)?;
                let n = k + once.degree;
                let f = self.star(&self.derivative(&once)?, name)?;
                // 係数の全部が定数でも、次数は k − 1
                let f = Form { degree: k - 1, ..f };
                if (n * (k + 1) + 1) % 2 == 1 { f.scaled("-1") } else { f }
            };
            out = Some(match out {
                None => next,
                Some(o) => o.plus(next)?,
            });
        }
        Ok(out.unwrap_or_default())
    }

    /// 計量の行の無い、文字 1 つの 1 次の形式 $P(x)\,dx$ の余微分 $-P'(x)$（平らな空間なら、何次元でも同じ）。ほかは None
    fn one_letter(&self, f: &Form, name: Option<&str>) -> Result<Option<Form>, String> {
        let used = self.used(f);
        let [c] = &used.iter().collect::<Vec<_>>()[..] else { return Ok(None) };
        if name.is_some() || self.metric_source(None).is_some() || !matches!(c.name().as_str(), "x" | "y" | "z" | "u" | "v" | "s" | "t") || self.plain(&used).is_ok() {
            return Ok(None);
        }
        let Some(p) = f.terms.get(&vec![(*c).clone()]) else { return Ok(None) };
        let d = self.derivative(&Form::scalar(p))?;
        let slope = d.terms.values().next().cloned().unwrap_or_else(|| "0".into());
        Ok(Some(self.tidy(Form::scalar(&format!("-({slope})")))))
    }

    /// $\Delta_H=d\delta+\delta d$
    pub(super) fn hodge_laplace(&self, f: &Form, name: Option<&str>) -> Result<Form, String> {
        self.say("Δ_H = dδ + δd（関数では −∇²）".into());
        let second = self.codifferential(&self.derivative(f)?, name)?;
        if f.degree == 0 && !f.mixed {
            return Ok(second);
        }
        let first = self.derivative(&self.codifferential(f, name)?)?;
        let out = first.plus(second)?;
        Ok(Form { degree: f.degree, mixed: f.mixed, ..out })
    }

    /// $X^\flat=\sum g_{ij}X^j\,dx_i$
    pub(super) fn flat(&self, x: &Vector, name: Option<&str>) -> Result<Form, String> {
        let (m, comps) = self.components_on(x, name)?;
        let r = Terms::new();
        let mut out = Form { degree: 1, ..Default::default() };
        for (i, c) in m.names.iter().enumerate() {
            let sum = m.rows[i].iter().zip(&comps).fold(r.zero(), |s, (g, x)| r.add(&s, &r.mul(g, x)));
            let text = self.written_term(&sum)?;
            if text != "0" {
                out.terms.insert(vec![c.clone()], text);
            }
        }
        Ok(out)
    }

    /// 計量と、その座標の順のベクトルの成分
    fn components_on(&self, x: &Vector, name: Option<&str>) -> Result<(Rc<Metric>, Vec<Term>), String> {
        let n = x.comps.len();
        // 引数が座標なら、その座標。数だけのベクトルは、計量か行の座標から
        let letters: BTreeSet<Coord> = match &x.args {
            Some(args) if args.iter().all(|a| self.coord(&crate::views::unwritten(a)).is_some()) => args.iter().map(|a| Coord::named(&crate::views::unwritten(a))).collect(),
            _ => {
                let fits = |c: &BTreeSet<Coord>| c.len() == n;
                let world = self.world.borrow().clone();
                if name.is_some() || self.metric_source(None).is_some() { BTreeSet::new() } else if fits(&world) { world } else { self.ambient_of(&BTreeSet::new(), n)?.into_iter().collect() }
            }
        };
        let m = self.metric(name, &letters)?;
        if m.names.len() != n {
            return Err(format!("ベクトルの成分は {n} 個、計量の座標は {} です。成分の数を合わせてください", m.order()));
        }
        let comps = self.along_names(x, &if x.args.is_some() && letters.len() == n { x.names(self) } else { m.names.clone() })?;
        let comps = m.names.iter().map(|c| comps.get(c).map_or(Ok(Term::zero()), |c| self.coefficient_term(c))).collect::<Result<_, _>>()?;
        Ok((m, comps))
    }

    /// $\alpha^\sharp=\sum g^{ij}\alpha_j\,\partial_i$
    pub(super) fn sharp(&self, f: &Form, name: Option<&str>) -> Result<Vector, String> {
        if f.degree != 1 || f.mixed || f.tensor {
            return Err(format!("♯ は 1 次の形式に使ってください（{} 次の形式です）", f.degree));
        }
        let m = self.metric(name, &self.used(f))?;
        let r = Terms::new();
        let x = self.ext(f, &m, "♯ ")?;
        let comps = self.inverse_of(&m).rows.iter().map(|row| self.written_term(&row.iter().enumerate().fold(r.zero(), |s, (j, g)| r.add(&s, &r.mul(g, &x.at(&r, &[j])))))).collect::<Result<_, _>>()?;
        Ok(Vector { comps, args: Some(m.names.iter().map(Coord::name).collect()), basis: false })
    }

    /// $\langle X,Y\rangle=\sum g_{ij}X^iY^j$
    pub(super) fn dotted(&self, x: &Vector, y: &Vector, name: Option<&str>) -> Result<Term, String> {
        let ((m, a), (_, b)) = (self.components_on(x, name)?, self.components_on(y, name)?);
        if a.len() != b.len() {
            return Err("内積の 2 つのベクトルは、成分の数をそろえてください".into());
        }
        let r = Terms::new();
        let mut out = Term::zero();
        for (row, p) in m.rows.iter().zip(&a) {
            for (g, q) in row.iter().zip(&b) {
                out = r.add(&out, &r.mul(&r.mul(p, g), q));
            }
        }
        Ok(simple(&out, &Assumptions::new()))
    }

    /// 関数のラプラシアン $\frac1{\sqrt{|g|}}\sum_i\partial_i\bigl(\sqrt{|g|}\,g^{ij}\partial_jf\bigr)$（極座標の $\Delta f$。星を使わない式）
    pub(super) fn laplacian(&self, f: &str) -> Result<Term, String> {
        let m = self.metric(None, &self.letters(f, 0))?;
        let f = self.coefficient_term(f)?;
        let (volume, inverse) = (self.volume_of(&m), self.inverse_of(&m).rows);
        let stop = |_| "ラプラシアンの偏微分を計算できません".to_string();
        let diff = |t: &Term, c: &Coord| crate::exact::diff::diff(t, &c.name()).map_err(stop);
        let mut out = Vec::new();
        for (i, a) in m.names.iter().enumerate() {
            let flow = m.names.iter().enumerate().map(|(j, b)| Ok(mul(vec![volume.clone(), inverse[i][j].clone(), diff(&f, b)?]))).collect::<Result<Vec<_>, String>>()?;
            out.push(mul(vec![pow(volume.clone(), Term::int(-1)), diff(&add(flow), a)?]));
        }
        Ok(simple(&add(out), &Assumptions::new()))
    }

    // ---- dx² の式 ----

    /// $dx$ の 2 次式 $dr^2+r^2d\theta^2$・$\frac{dx^2+dy^2}{y^2}$・$2\,dx\,dy$ を、対称な 2 階のテンソルに。∧・⊗ のある式と、2 次でない式は None。
    /// `sure` でなければ、$dx^2$ の形があるときだけ
    pub(super) fn quadratic(&self, t: &Text, sure: bool) -> Option<Result<Form, String>> {
        if t.toks.iter().any(|t| matches!(t.tok, Tok::Sym(_) | Tok::Rel(_) | Tok::LMat)) || !t.outside(0, t.toks.len(), |k| t.toks[k].tok == Tok::Comma).is_empty() || !t.toks.iter().any(|t| t.tok == Tok::Caret) && !sure {
            return None;
        }
        let squared = Cell::new(false);
        let out = self.quadratic_sum(t, 0, t.toks.len(), 0, &squared)?;
        match out {
            Ok(f) if f.degree == 2 && f.tensor && (sure || squared.get()) => Some(Ok(f)),
            Ok(_) => None,
            Err(e) => squared.get().then_some(Err(e)),
        }
    }

    fn quadratic_sum(&self, t: &Text, a: usize, b: usize, depth: usize, squared: &Cell<bool>) -> Option<Result<Form, String>> {
        let mut out: Option<Form> = None;
        for (minus, p, q) in t.terms(a, b) {
            let f = match self.quadratic_term(t, p, q, depth, squared)? {
                Ok(f) => if minus { f.scaled("-1") } else { f },
                e => return Some(e),
            };
            out = Some(match out {
                None => f,
                Some(o) if o.degree == f.degree => match o.plus(f) {
                    Ok(f) => f,
                    Err(e) => return Some(Err(e)),
                },
                Some(_) => return None,
            });
        }
        out.map(Ok)
    }

    /// 項 1 つ。形式の因子を (1) に替えた残りが係数
    fn quadratic_term(&self, t: &Text, a: usize, b: usize, depth: usize, squared: &Cell<bool>) -> Option<Result<Form, String>> {
        if depth > DEEP {
            return None;
        }
        let mut found: Vec<Form> = Vec::new();
        let mut coef = String::new();
        // 直前に形式の因子 (1) を書いたか
        let mut after = false;
        let mut k = a;
        while k < b {
            let one = if let Some(end) = self.differential(t, k, b, depth) {
                Some((self.exterior(t, k + 1, end, depth), end))
            } else if t.tok(k) == Some(&Tok::LParen) && (k == a || !self.calls(t, k - 1)) {
                let end = t.close(k).filter(|e| *e < b)?;
                match self.formal_in(t, k + 1, end, depth) {
                    true => Some((self.quadratic_sum(t, k + 1, end, depth + 1, squared)?, end + 1)),
                    false => None,
                }
            } else {
                match t.var(k).and_then(|v| self.named(v, depth)) {
                    Some(right) => Some((self.read_at(right, depth + 1), k + 1)),
                    None => None,
                }
            };
            let Some((f, mut end)) = one else {
                // 係数の括弧は、中を見ずに写す
                // f(r)^2 の f(r) は、ひと続きで（f だけを写すと、引数を書かない名前と見て f(r)·(r)^2 になる）
                let end = if t.tok(k) == Some(&Tok::LParen) {
                    t.close(k).filter(|e| *e < b)? + 1
                } else if t.tok(k + 1) == Some(&Tok::LParen) && k + 1 < b && t.var(k).is_some() && self.calls(t, k) {
                    t.close(k + 1).filter(|e| *e < b)? + 1
                } else {
                    k + 1
                };
                if after && !matches!(t.tok(k), Some(Tok::Star | Tok::Slash)) {
                    coef.push('*');
                }
                after = false;
                glue(&mut coef, &self.coefficient(t, k, end));
                k = end;
                continue;
            };
            let f = match f {
                Ok(f) => f,
                e => return Some(e),
            };
            if k > a && t.tok(k - 1) == Some(&Tok::Slash) {
                return None;
            }
            let two = |j: usize| matches!(t.tok(j), Some(Tok::Num(v)) if *v == 2.0);
            let power = match (t.tok(end), t.tok(end + 1)) {
                (Some(Tok::Caret), Some(Tok::LParen)) if end < b => {
                    if !two(end + 2) || t.tok(end + 3) != Some(&Tok::RParen) {
                        return None;
                    }
                    end += 4;
                    true
                }
                (Some(Tok::Caret), _) if end < b => {
                    if !two(end + 1) {
                        return None;
                    }
                    end += 2;
                    true
                }
                _ => false,
            };
            if power {
                squared.set(true);
                found.push(f.clone());
            }
            found.push(f);
            if !coef.is_empty() && !coef.trim_end().ends_with('*') {
                coef.push('*');
            }
            coef.push_str("(1)");
            after = true;
            k = end;
        }
        let coef = if coef.trim().is_empty() { "1".to_string() } else { coef.trim().to_string() };
        let f = match found.as_slice() {
            [f] if f.degree <= 2 => f.clone(),
            [f, g] if f.degree == 1 && g.degree == 1 => {
                // 対称な積 ½(α⊗β + β⊗α)
                let both = f.tensored(g).and_then(|p| g.tensored(f).and_then(|q| p.plus(q)));
                match both {
                    Ok(s) => s.scaled("1/2"),
                    e => return Some(e),
                }
            }
            _ => return None,
        };
        Some(Ok(self.tidy(f.scaled(&format!("({coef})")))))
    }
}

/// 行 `ds^2=…` の右辺
pub(crate) fn interval(line: &str) -> Option<&str> {
    let (left, right) = line.split_once('=')?;
    let left: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    (matches!(left.as_str(), "ds^(2)" | "ds^2" | "(ds)^(2)" | "(ds)^2") && !right.trim().is_empty() && !right.contains('=')).then(|| right.trim())
}

/// 時刻 t は、空間の座標の前に置く
fn time_first(mut names: Vec<Coord>) -> Vec<Coord> {
    let space = |c: &Coord| matches!(c.name().as_str(), "x" | "y" | "z" | "r" | "theta" | "phi");
    if let Some(k) = names.iter().position(|c| c.name() == "t").filter(|_| names.iter().any(space)) {
        let t = names.remove(k);
        names.insert(0, t);
    }
    // 角は (r, θ, z) の順
    if names.iter().any(|c| c.name() == "r") {
        if let Some(k) = names.iter().position(|c| c.name() == "z") {
            let z = names.remove(k);
            names.push(z);
        }
    }
    names
}

/// 極の角の $\sin\theta$ を 1 つの文字に置いた式
fn hide(t: &Term, names: &[Coord], out: &mut Vec<(Term, String)>) -> Term {
    let mut all = |v: &[Term]| v.iter().map(|t| hide(t, names, out)).collect::<Vec<_>>();
    match t {
        Term::Fn(Func::Sin, v) if matches!(v.as_slice(), [Term::Sym(s)] if matches!(s.as_str(), "theta" | "phi") && names.iter().any(|c| c.name() == *s)) => {
            if let Some((_, n)) = out.iter().find(|o| o.0 == *t) {
                return Term::Sym(n.clone());
            }
            let name = format!("#sin{}", out.len());
            out.push((t.clone(), name.clone()));
            Term::Sym(name)
        }
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        Term::Pow(b, e) => pow(hide(b, names, out), (**e).clone()),
        Term::Fn(f, v) => call(*f, all(v)),
        _ => t.clone(),
    }
}
