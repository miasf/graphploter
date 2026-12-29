//! 0・1 の関数の 4 つの展開を、同じ順の係数の表で並べて見る（1 つの変数で割る・⊕ の多項式・実数の多項式・±1 の波）。
//!
//! 自分の行は持たない。0・1 の関数の行（$f(x,y,z)=\dots$・$\operatorname{cube}(f)$・$\operatorname{anf}(f)$・$\operatorname{walsh}(f)$・$\operatorname{mle}(f)$・
//! $x\lor y$）の「4 つの展開」（`tf`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! ```text
//!  立方体（座標の本当の所）   組 │ f │ 図     項 │ 割る │ ⊕ │ 実数 │ 波
//! ```
//!
//! - 行の番号は、頂点 x の番号と変数の組 S の番号の両方（先頭の変数が最上位）。だから真理値表と 4 つの係数の表が同じ順に並ぶ
//! - 係数の計算は [`fieldnum::truth_forms`]（中身は `cube::anf`・`walsh::multilinear`・`walsh::coefficients`）
//! - **決めていない行**（場合分けの、どの条件にも入らない組）は ×。0 と見ない。その値が要る係数は ?
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `tf` | 入り切り |
//! | `tfpick` | 選んだ係数のマス: 4 × 行 + 列（列は 0 割る・1 ⊕・2 実数・3 波）。表のマスを押すと入る |
//! | `tfshow` | 図の値: `whole` 元の関数・`term` 選んだ項だけ・`without` 選んだ項を除く・`rest` 元との差（無ければ、選んだ項まで足した値） |
//! | `tfvar` | 割る・微分する・止める変数の番号（0 から） |
//! | `tfside` | `diff` 微分を重ねる・`0`・`1` 変数をその値に止めた表にする |
//! | `tfwave` | `01` なら、波の展開で値を 0・1 のまま見る（無ければ $(-1)^f$） |
//!
//! テストは `core/tests/truth_forms.rs`

mod draw;

use fieldnum::cube::{bit, members};
use fieldnum::truth_forms::{fixed, middle, slope, Form};

use super::{cube, Row, Shaped};
use crate::expand::{screen_name, Expander};
use crate::parser::{Expr, Rel};
use crate::scene::{Knob, Scene};
use crate::value_logic::table;

/// 変数の数の上限（係数の表が 4 × 1024 マス。これより多いと、マスが画素より細かい）
const MOST: usize = 10;
/// 式に書く項の数
const TERMS: usize = 16;
/// 変数を引数に取る命令
const HEADS: &[&str] = &["cube", "anf", "walsh", "mle"];

pub(super) fn wanted(row: &Row) -> bool {
    row.settings.on("tf", false)
}

/// ⚙ を入れた行の絵を、4 つの展開の絵に替える。読めない行は、今までの絵のまま、わけを注に書く
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    match scene(row) {
        Ok(s) => ("truth_forms", Shaped::Scene(s)),
        Err(why) => {
            let why = format!("4 つの展開で見られません: {why}");
            match shaped {
                Shaped::Scene(mut s) => {
                    s.note(why);
                    (feature, Shaped::Scene(s))
                }
                Shaped::Over(mut s) => {
                    s.note(why);
                    (feature, Shaped::Over(s))
                }
                Shaped::Recast(t, mut s) => {
                    s.note(why);
                    (feature, Shaped::Recast(t, s))
                }
                Shaped::No => {
                    let mut s = Scene::default();
                    s.note(why);
                    ("truth_forms", Shaped::Over(s))
                }
                other => (feature, other),
            }
        }
    }
}

/// 図に出す値
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Show {
    Whole,
    Term,
    /// 選んだ項まで
    Sum,
    /// 選んだ項を除く
    Without,
    Rest,
}

/// 選んだ変数でほかに見るもの
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    None,
    Slope,
    Fixed(bool),
}

/// 1 つの展開の係数の表
struct Column {
    form: Form,
    c: Vec<Option<f64>>,
}

struct Sheet<'a> {
    row: &'a Row<'a>,
    /// 画面に出す名前と、式の中の名前
    name: String,
    tex: String,
    vars: Vec<String>,
    n: usize,
    /// 行の関数の値と、変数を止めた後の値（止めなければ同じ）
    before: Vec<Option<bool>>,
    values: Vec<Option<bool>>,
    /// 割る・⊕・実数・波
    columns: [Column; 4],
    /// 選んだ列と行
    column: usize,
    pick: usize,
    show: Show,
    /// 割る・微分する・止める変数
    var: usize,
    side: Side,
}

/// 行の関数: 定義の行なら関数の名前も
struct Subject {
    defined: Option<String>,
    name: String,
    tex: String,
    vars: Vec<String>,
    values: Vec<Option<bool>>,
}

fn subject(row: &Row) -> Result<Subject, String> {
    const USABLE: &str = "0・1 の関数の行（f(x, y) = x ∨ y・cube(f)・walsh(f) など）で使えます";
    let read = |text: &str| crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string());
    let (defined, e) = match super::head(row.source).filter(|h| HEADS.contains(&h.name.as_str())) {
        Some(h) => match h.args.as_deref() {
            Some([f]) => (None, read(&f.text)?),
            _ => return Err(USABLE.into()),
        },
        None => {
            let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).map_err(|e| e.to_string())?;
            let [chain] = chains.as_slice() else { return Err(USABLE.into()) };
            match (chain.rels.as_slice(), chain.exprs.as_slice()) {
                ([], [e]) => (None, e.clone()),
                ([Rel::Eq], [Expr::Apply { name, primes: 0, .. }, _]) => (Some(name.clone()), Expr::Var(name.clone())),
                // W = walsh(f)・z = f(x, y)
                ([Rel::Eq], [Expr::Var(_), e]) => (None, e.clone()),
                _ => return Err(USABLE.into()),
            }
        }
    };
    let e = match e {
        Expr::Op { op, args } if HEADS.contains(&op.as_str()) && args.len() == 1 => args.into_iter().next().unwrap_or(Expr::Num(0.0)),
        e => e,
    };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (name, vars, body) = cube::function_body(&mut x, &e)?;
    if vars.is_empty() || vars.len() > MOST {
        return Err(format!("変数が 1 個から {MOST} 個までの関数で使えます（{} 個あります）", vars.len()));
    }
    let values = table::tabulate_open(&name, vars.len(), &body, row.params)?;
    if values.iter().all(Option::is_none) {
        return Err("0 と 1 の組での値が、1 つも決まっていません".into());
    }
    let tex = if let Expr::Var(_) = e { crate::ellipsis::tex_of(&e) } else { "F".into() };
    let name = if let Expr::Var(_) = e { name } else { "F".into() };
    Ok(Subject { defined, name, tex, vars, values })
}

fn scene(row: &Row) -> Result<Scene, String> {
    let subject = subject(row)?;
    let sheet = Sheet::new(row, &subject);
    let mut s = Scene::new(sheet.title());
    if row.draw {
        sheet.notes(&mut s);
        sheet.draw(&mut s);
        sheet.knobs(&mut s);
    }
    if let Some(name) = &subject.defined {
        crate::expand::mark_def_line(name, Some(s.kind.clone()));
        crate::expand::note_used(name);
    }
    super::note_sliders(row.source, row.params);
    Ok(s)
}

impl<'a> Sheet<'a> {
    fn new(row: &'a Row<'a>, f: &Subject) -> Sheet<'a> {
        let n = f.vars.len();
        let whole = |key: &str| row.settings.text(key).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| *v >= 0.0).map(|v| v.round() as usize);
        let var = whole("tfvar").filter(|k| *k < n).unwrap_or(0);
        let side = match row.settings.text("tfside") {
            Some("diff") => Side::Slope,
            Some("0") => Side::Fixed(false),
            Some("1") => Side::Fixed(true),
            _ => Side::None,
        };
        let values = if let Side::Fixed(one) = side { fixed(&f.values, var, one) } else { f.values.clone() };
        let signs = row.settings.text("tfwave") != Some("01");
        let columns = [Form::Split(var), Form::Xor, Form::Real, Form::Wave { signs }].map(|form| Column { form, c: form.coefficients(&values) });
        // 何も選ばなければ、⊕ の多項式のいちばん後ろの項
        let last = columns[1].c.iter().rposition(|c| c.is_some_and(|c| c != 0.0)).unwrap_or(0);
        let cell = whole("tfpick").filter(|k| *k < 4 << n).unwrap_or(4 * last + 1);
        let show = match row.settings.text("tfshow") {
            Some("whole") => Show::Whole,
            Some("term") => Show::Term,
            Some("without") => Show::Without,
            Some("rest") => Show::Rest,
            _ => Show::Sum,
        };
        Sheet { row, name: f.name.clone(), tex: f.tex.clone(), vars: f.vars.clone(), n, before: f.values.clone(), values, columns, column: cell % 4, pick: cell / 4, show, var, side }
    }

    fn now(&self) -> &Column {
        &self.columns[self.column]
    }

    /// 選んだ項の番号
    fn term(&self) -> usize {
        self.now().form.term_of(self.n, self.pick)
    }

    /// 図の値に使う項か（差は、ここまでの項）
    fn keeps(&self, t: usize) -> bool {
        match self.show {
            Show::Whole => true,
            Show::Term => t == self.term(),
            Show::Without => t != self.term(),
            Show::Sum | Show::Rest => t <= self.term(),
        }
    }

    /// 選んだ展開が表す関数の、頂点 x での値（波なら ±1 のことも）
    fn target(&self, x: usize) -> Option<f64> {
        self.now().form.target(self.values[x])
    }

    fn part(&self, x: usize) -> Option<f64> {
        self.now().form.sum(self.n, &self.now().c, &|t| self.keeps(t), x)
    }

    /// 図の値
    fn shown(&self, x: usize) -> Option<f64> {
        match self.show {
            Show::Whole => self.target(x),
            Show::Rest => self.now().form.rest(self.target(x), self.part(x)),
            _ => self.part(x),
        }
    }

    /// 選んだ項の、頂点 x での値
    fn effect(&self, x: usize) -> Option<f64> {
        self.now().form.term(self.n, &self.now().c, self.term(), x)
    }

    fn code(&self, x: usize) -> String {
        format!("{x:0n$b}", n = self.n)
    }

    fn var_name(&self, k: usize) -> String {
        screen_name(&self.vars[k])
    }

    fn var_tex(&self, k: usize) -> String {
        crate::ellipsis::tex_of(&Expr::Var(self.vars[k].clone()))
    }

    fn signs(&self) -> bool {
        self.columns[3].form == Form::Wave { signs: true }
    }

    fn title(&self) -> String {
        let wave = if self.signs() { format!("(−1)^{}", self.name) } else { "0・1 のまま".into() };
        let side = match self.side {
            Side::Fixed(one) => format!("、{} = {} に止めた後", self.var_name(self.var), u8::from(one)),
            _ => String::new(),
        };
        format!("{} の 4 つの展開（{} 変数{side}。波の展開は値を {wave} と見る）", self.name, self.n)
    }

    // -----------------------------------------------------------------------
    // 式の文
    // -----------------------------------------------------------------------

    /// 項の名前（割る展開は ¬x∧f₀、ほかは変数の組）。画面の字
    fn term_name(&self, column: usize, s: usize) -> String {
        match self.columns[column].form {
            Form::Split(k) => if s & bit(self.n, k) == 0 { format!("¬{} ∧ {}₀", self.var_name(k), self.name) } else { format!("{} ∧ {}₁", self.var_name(k), self.name) },
            Form::Wave { .. } if s == 0 => "1".into(),
            Form::Wave { .. } => format!("(−1)^({})", members(self.n, s).into_iter().map(|k| self.var_name(k)).collect::<Vec<_>>().join("+")),
            _ => self.product(s),
        }
    }

    /// 選んだ変数の積「xy」。空の組は 1
    fn product(&self, s: usize) -> String {
        let names: Vec<String> = members(self.n, s).into_iter().map(|k| self.var_name(k)).collect();
        if names.is_empty() { "1".into() } else { names.join(if names.iter().any(|v| v.chars().count() > 1) { "·" } else { "" }) }
    }

    /// 項 `t` の、係数を除いた LaTeX（空の組は空）
    fn factor(&self, form: Form, t: usize) -> String {
        let names: Vec<String> = members(self.n, t).into_iter().map(|k| self.var_tex(k)).collect();
        match form {
            _ if names.is_empty() => String::new(),
            Form::Wave { .. } => format!("(-1)^{{{}}}", names.join("+")),
            _ => names.join(if names.iter().any(|v| v.chars().count() > 1) { r"\," } else { "" }),
        }
    }

    /// 選んだ項の和の LaTeX
    fn formula(&self, column: &Column, keep: &dyn Fn(usize) -> bool) -> String {
        if let Form::Split(k) = column.form {
            let (x, f) = (self.var_tex(k), &self.tex);
            let sides = [format!(r"(\lnot {x}\land {f}_0)"), format!(r"({x}\land {f}_1)")];
            let used: Vec<String> = sides.into_iter().enumerate().filter(|(t, _)| keep(*t)).map(|(_, s)| s).collect();
            return if used.is_empty() { "0".into() } else { used.join(r"\lor ") };
        }
        let mut out = String::new();
        // 式の中の並びは次数の順（x ⊕ y ⊕ xy）。どこまで足すかは、表の順の番号で決まる
        let used: Vec<usize> = fieldnum::walsh::by_degree(column.c.len()).into_iter().filter(|t| keep(*t) && column.c[*t] != Some(0.0)).collect();
        for &t in used.iter().take(TERMS) {
            let factor = self.factor(column.form, t);
            let (minus, size) = match column.c[t] {
                None => (false, r"?\,".to_string()),
                Some(v) => (v < 0.0, if v.abs() == 1.0 && !factor.is_empty() { String::new() } else { fraction(v.abs()) }),
            };
            out += match (out.is_empty(), column.form == Form::Xor, minus) {
                (true, _, false) => "",
                (false, true, _) => r"\oplus ",
                (true, _, true) => "-",
                (false, _, true) => "-",
                (false, _, false) => "+",
            };
            out += &size;
            out += &factor;
        }
        if out.is_empty() {
            out.push('0');
        }
        if used.len() > TERMS {
            out += &format!(r"\cdots\ (\text{{全部で {} 項}})", used.len());
        }
        out
    }

    /// 関数の表の、⊕ の多項式の LaTeX（割った後の f₀・f₁・微分に）
    fn xor_of(&self, values: &[Option<bool>]) -> String {
        self.formula(&Column { form: Form::Xor, c: Form::Xor.coefficients(values) }, &|_| true)
    }

    /// 選んだ展開の左辺（元の関数）の LaTeX
    fn whole_tex(&self, column: usize) -> String {
        if self.columns[column].form == (Form::Wave { signs: true }) { format!("(-1)^{{{}}}", self.tex) } else { self.tex.clone() }
    }

    /// 式の下の文。選び方・番号によらず、いつも同じ行の数
    fn notes(&self, s: &mut Scene) {
        let all = |_: usize| true;
        let now = self.now();
        let part = self.formula(now, &|t| self.keeps(t));
        let whole = self.whole_tex(self.column);
        let sign = if now.form.is_bits() { r"\oplus" } else { "-" };
        s.notes.push(match self.show {
            Show::Whole => format!("図の値: 元の ${whole}$"),
            Show::Term => format!("図の値: 選んだ項だけ ${part}$"),
            Show::Sum => format!("図の値: 選んだ項まで足した ${part}$"),
            Show::Without => format!("図の値: 選んだ項を除いた ${part}$"),
            Show::Rest => format!("図の値: 元との差 ${whole}{sign}({part})$"),
        });
        s.notes.push(self.effect_note());
        s.notes.push(self.gap_note());
        let (x, f) = (self.var_tex(self.var), &self.tex);
        let (low, high) = (fixed(&self.values, self.var, false), fixed(&self.values, self.var, true));
        s.notes.push(format!("{} で割る: ${f}={}$、${f}_0={}$、${f}_1={}$", self.var_name(self.var), self.formula(&self.columns[0], &all), self.xor_of(&low), self.xor_of(&high)));
        s.notes.push(format!("⊕ の多項式: ${f}={}$", self.formula(&self.columns[1], &all)));
        s.notes.push(format!("実数の多項式（元と一致するのは 0・1 の頂点）: $p={}$", self.formula(&self.columns[2], &all)));
        s.notes.push(format!("波（{}）: ${}={}$", if self.signs() { "値 0・1 を +1・−1 と見る" } else { "値は 0・1 のまま" }, self.whole_tex(3), self.formula(&self.columns[3], &all)));
        let change: Vec<Option<bool>> = low.iter().zip(&high).map(|(a, b)| Some((*a)? ^ (*b)?)).collect();
        s.notes.push(format!(
            r"{} の微分から: ${f}={f}_0\oplus {x}({f}_0\oplus {f}_1)={f}_1\oplus\bar{{{x}}}({f}_0\oplus {f}_1)$、${f}_0\oplus {f}_1={}$",
            self.var_name(self.var),
            self.xor_of(&change)
        ));
        s.notes.push(self.side_note());
        let open = self.values.iter().filter(|v| v.is_none()).count();
        s.notes.push(if open == 0 {
            "決めていない行（場合分けの、どの条件にも入らない組）は無い。あれば × と書き、0 と区別する".into()
        } else {
            format!("× は決めていない行（{open} 個）。0 とは別のもので、その値が要る係数は ?（決まらない）")
        });
    }

    /// 選んだ項の係数と、効く頂点
    fn effect_note(&self) -> String {
        let name = self.term_name(self.column, self.pick);
        let coefficient = match self.now().form {
            Form::Split(_) => String::new(),
            _ => format!("（係数 {}）", self.now().c[self.pick].map_or("?".into(), |c| text(c))),
        };
        let effects: Vec<Option<f64>> = (0..self.values.len()).map(|x| self.effect(x)).collect();
        let on = |test: &dyn Fn(f64) -> bool| (0..effects.len()).filter(|x| effects[*x].is_some_and(test)).collect::<Vec<_>>();
        let (plus, minus) = (on(&|v| v > 0.0), on(&|v| v < 0.0));
        let open = effects.iter().filter(|v| v.is_none()).count();
        let list = |codes: &[usize]| {
            let more = if codes.len() > 8 { "…" } else { "" };
            format!("{} 個 {}{more}", codes.len(), codes.iter().take(8).map(|x| self.code(*x)).collect::<Vec<_>>().join(" "))
        };
        let where_ = match (plus.is_empty(), minus.is_empty()) {
            (true, true) if open > 0 => "効く頂点は決まらない".into(),
            (true, true) => "効く頂点は無い".into(),
            (false, true) => format!("効く頂点 {}", list(&plus)),
            (true, false) => format!("引く頂点 {}", list(&minus)),
            _ => format!("足す頂点 {}、引く頂点 {}", list(&plus), list(&minus)),
        };
        let open = if open > 0 && !(plus.is_empty() && minus.is_empty()) { format!("、決まらない頂点 {open} 個") } else { String::new() };
        format!("選んだ項 {name}{coefficient}: {where_}{open}")
    }

    /// 足した分と元との違い
    fn gap_note(&self) -> String {
        let form = self.now().form;
        let gaps: Vec<Option<f64>> = (0..self.values.len()).map(|x| form.rest(self.target(x), self.part(x))).collect();
        let open = gaps.iter().filter(|v| v.is_none()).count();
        let off = gaps.iter().flatten().filter(|v| **v != 0.0).count();
        let most = gaps.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        let known = gaps.len() - open;
        let what = match self.show {
            Show::Whole => "すべて足した値",
            Show::Term => "選んだ項だけの値",
            Show::Without => "選んだ項を除いた値",
            _ => "選んだ項まで足した値",
        };
        let rest = if open > 0 { format!("（ほかの {open} 個は決まらない）") } else { String::new() };
        if form.is_bits() {
            format!("{what}と元との ⊕ が 1 の頂点は、{known} 個のうち {off} 個{rest}")
        } else {
            format!("{what}と元との引き算は、頂点 {known} 個の中で大きさ {} まで。違う頂点 {off} 個{rest}", text(most))
        }
    }

    fn side_note(&self) -> String {
        let (v, x) = (self.var_name(self.var), self.var_tex(self.var));
        match self.side {
            Side::None => format!("項は有限個で、全部（{} 個）足すとちょうど元に戻る。項が無限に続く級数の収束とは別のこと", self.values.len()),
            Side::Fixed(one) => format!("{v} = {} に止める前: ${}={}$、止めた後: ${}$", u8::from(one), self.tex, self.xor_of(&self.before), self.xor_of(&self.values)),
            Side::Slope => {
                let b = bit(self.n, self.var);
                let d: Vec<Option<f64>> = slope(&self.values, self.var).into_iter().enumerate().filter(|(c, _)| c & b == 0).map(|(_, d)| d).collect();
                let count = |v: f64| d.iter().filter(|d| **d == Some(v)).count();
                let open = d.iter().filter(|d| d.is_none()).count();
                let lost = if open > 0 { format!("・決まらない {open} 本") } else { String::new() };
                let inside = match middle(&self.values, self.var) {
                    // 1 変数なら、ほかの変数は無い
                    _ if self.n == 1 => "（変数の間の点で一致するとは限らない）".into(),
                    Some((p, h)) => format!("。ほかの変数が 1/2 の点では、$\\partial p/\\partial {x}={}$ で、⊕ の微分を実数の多項式にした値は ${}$（頂点の外では別の量）", signed(p), signed(h)),
                    None => "。中の点の値は、決めていない行があるので決まらない".into(),
                };
                format!("{v} を 0 から 1 にすると、0 → 1 が {} 本・1 → 0 が {} 本・同じ {} 本{lost}。頂点では $|\\partial p/\\partial {x}|={f}_0\\oplus {f}_1${inside}", count(1.0), count(-1.0), count(0.0), f = self.tex)
            }
        }
    }

    /// 式の下の欄が使う名前と今の値: 選んだマス・変数の名前・選んだ列の項の名前
    fn knobs(&self, s: &mut Scene) {
        let knob = |key: &'static str, name: String, value: usize| Knob { key, name, value: value as f64, slider: None };
        s.knobs.push(knob("tfpick", self.name.clone(), 4 * self.pick + self.column));
        s.knobs.extend((0..self.n).map(|k| knob("tfvar", self.var_name(k), k)));
        s.knobs.extend((0..self.values.len()).map(|r| knob("tfterm", self.term_name(self.column, r), r)));
    }
}

/// 2 のべきの分母の数「−3/4」
fn text(v: f64) -> String {
    super::walsh::share(v, 1 << MOST)
}

/// 正の数の LaTeX
fn fraction(v: f64) -> String {
    match text(v).split_once('/') {
        Some((p, q)) => format!(r"\tfrac{{{p}}}{{{q}}}"),
        None => text(v),
    }
}

fn signed(v: f64) -> String {
    format!("{}{}", if v < 0.0 { "-" } else { "" }, fraction(v.abs()))
}
