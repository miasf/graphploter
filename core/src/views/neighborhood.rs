//! ε と δ（文書 30 の DF3）。ふつうの極限の行・関数の行の ⚙「ε と δ」で、今までの絵に重ねる。
//!
//! - $\lim_{x\to a}f(x)$（片側・$x\to\pm\infty$・値が $\pm\infty$ も）と、$y=f(x)$ の点 $a$ での連続: 横の帯 $|y-L|<\varepsilon$、そこへ入る
//!   $x$ の全部、使える最大の δ の縦の帯（`neighborhood/delta.rs`。区間演算で確かめる）。どんな δ でも外れるなら、外れる点
//! - 数列の極限・番号の列の点: 使える最小の $N$（`neighborhood/sequence.rs`）
//! - 2 変数の極限・関数: 円板（`neighborhood/plane.rs`）
//! - $x$ によらない δ（一様連続）・$x$ によらない $N$（一様収束）: 点ごとの δ・N のグラフ（`neighborhood/uniform.rs`）
//!
//! ⚙（画面は `NeighborhoodSettings.svelte`）: `nbhd`（入り切り）・`nbeps`（ε）・`nbat`・`nbaty`（点 a。2 変数は (a, b)）・`nbval`（L。無ければ極限の値か f(a)）・
//! `nbdel`（2 変数で、自分で選ぶ δ）・`nbbig`（値が ∞ の極限の K）・`nbuni`（一様）・`nblo`・`nbhi`・`nbends`（一様を見る区間）

mod delta;
mod plane;
mod range;
mod sequence;
mod uniform;

use crate::eval::Program;
use crate::expand::{LimitLine, MultiLine};
use crate::limit::number_text;
use crate::parser::{parse_system_with, Expr, Rel, MLIM};
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::{Row, Shaped};
use delta::{covered, Band, Reach, Search, Side};
use range::{Range, Way};
pub(in crate::views) use sequence::{draw as draw_terms, Asked as AskedIndex, Terms};
pub(in crate::views) use uniform::{continuity, Domain};

/// ε の既定（画面の NeighborhoodSettings.svelte と同じ数に）
const EPS: f64 = 0.5;
/// 値が ∞ の極限の K の既定（同じく）
const BIG: f64 = 5.0;

/// 色の番号: 横の帯・入る x・使える δ
const BAND: u8 = 1;
const INSIDE: u8 = 2;
const REACH: u8 = 3;

/// ⚙「ε と δ」が入っている行の絵。ほかの行は今までどおり
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("nbhd", false) {
        return Ok(Shaped::No);
    }
    let Some(kind) = read(row) else { return Ok(Shaped::No) };
    if !row.draw {
        return Ok(Shaped::Over(Scene::default()));
    }
    let own = kind.own_scene(row);
    let scene = kind.scene(row).unwrap_or_else(|e| {
        // 描けない理由は注に書いて、もとの図は残す
        let mut s = Scene::default();
        s.note(format!("ε と δ: {e}"));
        s
    });
    Ok(match own {
        Some(kind) => Shaped::Scene(Scene { kind, ..scene }),
        None => Shaped::Over(scene),
    })
}

/// 相手の行
enum Kind {
    /// 1 変数の極限（書いた値があれば、その式も）
    Limit { op: String, var: String, args: Vec<Expr>, body: Expr, claimed: Option<Expr> },
    /// 多変数の極限
    Many { var: String, args: Vec<Expr>, body: Expr },
    /// 関数のグラフ y = f(x)（変数の名前と、展開した式）
    Curve { var: String, body: Expr },
    /// 2 変数の関数
    Surface { vars: [String; 2], body: Expr },
    /// 番号の列の点 a_n = …
    Terms { head: crate::expand::SequenceHead },
    /// f_n ⇉ f・f_n → f・a_n → a
    Family,
}

/// 変数の無い式の値を囲む区間（文を調べる `judge` が使う）。2 進で書き切れない数（0.2 など）は、その数を含む幅で数える
pub(crate) fn enclose(e: &Expr, params: &crate::eval::Params) -> Option<(f64, f64)> {
    let spans = std::cell::RefCell::new(Vec::new());
    let hole = |v: f64| {
        let mut s = spans.borrow_mut();
        s.push(range::Span::new(v.next_down(), v.next_up()));
        Expr::Var(format!("#judge{}", s.len() - 1))
    };
    let e = e.rewrite(&|e| match e {
        Expr::Num(v) if v.fract() != 0.0 || v.abs() > 9e15 => Some(hole(*v)),
        Expr::Var(v) => params.get(v).filter(|c| c.im == 0.0).map(|c| if c.re.fract() == 0.0 { Expr::Num(c.re) } else { hole(c.re) }),
        _ => None,
    });
    let spans = spans.into_inner();
    let names: Vec<String> = (0..spans.len()).map(|k| format!("#judge{k}")).collect();
    let r = Range::plain(&e, &names.iter().map(String::as_str).collect::<Vec<_>>(), &crate::eval::Params::default()).ok()?;
    let s = r.over(&spans);
    (!r.blind && s.full && !s.is_empty() && s.lo.is_finite() && s.hi.is_finite()).then_some((s.lo, s.hi))
}

fn read(row: &Row) -> Option<Kind> {
    let text = row.source;
    if text.starts_with("@unif(") || text.starts_with("@tends(") {
        return (!text.contains('⇔')).then_some(Kind::Family);
    }
    let chains = parse_system_with(text, &crate::expand::names()).ok()?;
    if let Some(r) = crate::expand::sequence_row(&chains) {
        let head = crate::expand::sequence_head(&r.lhs)?;
        return crate::expand::seq_def(&head.name).is_some().then_some(Kind::Terms { head });
    }
    let [chain] = chains.as_slice() else { return None };
    let (first, right) = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => (e, None),
        ([e, r], [Rel::Eq]) => (e, Some(r)),
        _ => return None,
    };
    if let Expr::Binder { op, var, args, body } = first {
        return match op.as_str() {
            "lim" | "seqlim" => Some(Kind::Limit { op: op.clone(), var: var.clone(), args: args.clone(), body: (**body).clone(), claimed: right.cloned() }),
            MLIM if right.is_none() => Some(Kind::Many { var: var.clone(), args: args.clone(), body: (**body).clone() }),
            _ => None,
        };
    }
    let right = right?;
    let own = |a: &Expr| if let Expr::Var(v) = a { Some(v.clone()) } else { None };
    let (vars, height) = match first {
        Expr::Var(v) if v == "y" => (vec!["x".to_string()], false),
        Expr::Var(v) if v == "z" => (vec!["x".to_string(), "y".to_string()], true),
        Expr::Apply { primes: 0, args, .. } => (args.iter().map(own).collect::<Option<Vec<_>>>()?, args.len() == 2),
        _ => return None,
    };
    let body = crate::expand::isolated(|| row.expanded(right)).ok()?;
    let [body] = body.as_slice() else { return None };
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    if free.iter().any(|v| !vars.contains(v) && !row.params.contains_key(v)) {
        return None;
    }
    match (vars.as_slice(), height) {
        ([v], false) => Some(Kind::Curve { var: v.clone(), body: body.clone() }),
        ([v, w], true) => Some(Kind::Surface { vars: [v.clone(), w.clone()], body: body.clone() }),
        _ => None,
    }
}

impl Kind {
    /// 今までの道に描かせず、この機能だけで描く行の種類の文（番号つきの関数の名前で書いた主張は、今までの道が読めない）
    fn own_scene(&self, row: &Row) -> Option<String> {
        let named = matches!(self, Kind::Family) && row.source.split(',').next().is_some_and(|l| l.contains("_("));
        (named && uniform::is_family(row)).then(|| "関数の列の収束（ε と N）".into())
    }

    fn scene(self, row: &Row) -> Result<Scene, String> {
        match self {
            Kind::Limit { op, var, args, body, claimed } => crate::expand::without_param(&var, || limit(row, &op, &var, &args, &body, claimed.as_ref())),
            Kind::Many { var, args, body } => {
                let line = crate::expand::isolated(|| crate::expand::multi_limit_line(&var, &args, &body, row.params))?;
                let MultiLine::Panel(p) = line else { return Err("近づく先と中身が、数とスライダーだけの極限で使えます".into()) };
                let (names, [a, b]) = (p.locals.as_slice(), p.report.point.as_slice()) else { return Err("2 変数の極限で使えます".into()) };
                let [x, y] = names else { return Err("2 変数の極限で使えます".into()) };
                plane::scene(row, &p.expr, [x.clone(), y.clone()], [*a, *b], p.report.value().ok().or_else(|| p.report.common()), p.report.value().is_ok())
            }
            Kind::Curve { var, body } => crate::expand::without_param(&var, || curve(row, &var, &body)),
            Kind::Surface { vars, body } => {
                let at = [row.settings.number("nbat", middle(row.view[0], row.view[1])), row.settings.number("nbaty", middle(row.view[2], row.view[3]))];
                row.compile(&body, &[&vars[0], &vars[1]])?;
                let f = Range::plain(&body, &[&vars[0], &vars[1]], row.params)?;
                let value = f.direct(&at);
                if !value.is_finite() && row.settings.text("nbval").is_none() {
                    return Err(format!("f は ({}, {}) で定義されていません（点を選び直すか、L を書いてください）", number_text(at[0]), number_text(at[1])));
                }
                let mut s = plane::scene(row, &body, vars, at, Some(value), true)?;
                let p = row.place(&[at[0], at[1], if row.flat { 0.0 } else { value }]);
                s.handles.push(InputPoint { at: p, write: [Write::Setting("nbat".into()), Write::Setting("nbaty".into()), Write::None], within: None });
                Ok(s)
            }
            Kind::Terms { head } => sequence::terms(row, &head),
            Kind::Family if uniform::is_family(row) => uniform::family(row),
            Kind::Family => sequence::claim(row),
        }
    }
}

/// 点 a の既定: 1 が見えていれば 1、無ければ図の真ん中
fn middle(lo: f64, hi: f64) -> f64 {
    if lo < 1.0 && 1.0 < hi { 1.0 } else { 0.5 * (lo + hi) }
}

/// 帯の幅と、絵の札・注に書く名前。極限・関数の行では ⚙ の値（[`Aim::of`]）、∀・∃ の文の行では文から読んだもの（`views/evidence.rs`）
#[derive(Debug, Clone)]
pub(in crate::views) struct Aim {
    /// 帯の幅の半分 ε
    pub eps: f64,
    /// 値が ∞ の極限で超える高さ K
    pub big: f64,
    /// 帯が端を含むか（$\le\varepsilon$）
    pub closed: bool,
    /// ε・δ・N・K の名前。$<\frac12$ のように数で書いた ε は空
    pub eps_name: String,
    pub delta_name: String,
    pub index_name: String,
    pub big_name: String,
}

impl Aim {
    fn of(row: &Row) -> Aim {
        let e = row.settings.number("nbeps", EPS);
        let big = row.settings.number("nbbig", BIG);
        let name = |s: &str| s.to_string();
        Aim { eps: if e > 0.0 { e } else { EPS }, big, closed: false, eps_name: name("ε"), delta_name: name("δ"), index_name: name("N"), big_name: name("K") }
    }

    /// 値 `l` のまわりの帯（±∞ なら K の先）
    fn band(&self, l: f64) -> Band {
        let (lo, hi) = match l {
            l if l.is_finite() => (l - self.eps, l + self.eps),
            l if l > 0.0 => (self.big, f64::INFINITY),
            _ => (f64::NEG_INFINITY, -self.big),
        };
        Band { lo, hi, closed: self.closed }
    }

    /// 帯を選んだ数の文（「ε = 0.5」「K = 5」）
    fn chosen(&self, l: f64) -> String {
        let (name, v) = if l.is_finite() { (&self.eps_name, self.eps) } else { (&self.big_name, self.big) };
        if name.is_empty() { format!("帯の幅の半分が {}", number_text(v)) } else { format!("{name} = {}", number_text(v)) }
    }
}

fn eps(row: &Row) -> f64 {
    Aim::of(row).eps
}

/// 値 `l` のまわりの帯（±∞ なら K の先）
fn band(row: &Row, l: f64) -> Band {
    Aim::of(row).band(l)
}

/// 帯を選んだ数の文（「ε = 0.5」「K = 5」）
fn chosen(row: &Row, l: f64) -> String {
    Aim::of(row).chosen(l)
}

/// 確かめ方の文
fn how(proven: bool) -> &'static str {
    if proven { "区間演算で確かめました" } else { "数値で見つけた値で、証明ではありません" }
}

/// 極限の値が無いときに試す L と、値があるか
fn candidate(report: &crate::limit::Report) -> (f64, bool) {
    if let Ok(v) = report.value() {
        return (v, true);
    }
    let known = [report.right.value(), report.left.value(), report.defined].into_iter().flatten().find(|v| v.is_finite());
    let far: Vec<f64> = report.lesson.iter().map(|p| p[1]).filter(|v| v.is_finite()).collect();
    let (lo, hi) = far.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    (known.unwrap_or(if lo <= hi && hi - lo < 1e6 { ((lo + hi) * 5.0).round() / 10.0 } else { 0.0 }), false)
}

fn limit(row: &Row, op: &str, var: &str, args: &[Expr], body: &Expr, claimed: Option<&Expr>) -> Result<Scene, String> {
    let line = crate::expand::isolated(|| crate::expand::limit_line(op, var, args, body, row.params))?;
    let LimitLine::Panel(_, report) = line else { return Err("近づく先と中身が、数とスライダーだけの極限で使えます".into()) };
    let (mut l, mut exists) = candidate(&report);
    let mut s = Scene::default();
    if let Some(e) = claimed {
        l = row.compile(&row.expanded(e)?.swap_remove(0), &[]).map(|p| value_of(&p))?;
        exists = true;
    }
    let own = row.settings.text("nbval").and_then(|t| t.trim().parse::<f64>().ok());
    if let Some(v) = own {
        l = v;
    }
    if l.is_nan() {
        return Err("L が数になりません".into());
    }
    if report.sequence {
        let start = 1.0;
        let terms = sequence::Terms::of_body(row, var, body)?;
        sequence::draw(row, &mut s, &terms, start, l, exists || own.is_some(), &Aim::of(row), sequence::Asked::default())?;
    } else {
        let body = crate::expand::isolated(|| row.expanded(body))?;
        let [body] = body.as_slice() else { return Err("中身がベクトルの極限には、まだ使えません".into()) };
        row.compile(body, &[var]).map_err(|_| "中身に極限の変数を使う積分・数列の項がある極限には、まだ使えません".to_string())?;
        let aim = Aim::of(row);
        let one = One { row, var, body, a: report.target, side: report.side, l, function: false, aim: &aim, asked: None };
        if claimed.is_some() {
            one.graph(&mut s)?;
        }
        one.scene(&mut s)?;
        // L を変えて試しているとき: 本当の極限の値
        if let (Some(v), Ok(true_l)) = (own.or(claimed.map(|_| l)), report.value()) {
            if (v - true_l).abs() > 1e-9 * (1.0 + v.abs()) && v.is_finite() && true_l.is_finite() {
                s.note(format!("極限の値は {}。L = {} では、ε を {} 以下にすると、どんな δ でも外れます", number_text(true_l), number_text(v), number_text((v - true_l).abs())));
            }
        }
    }
    if !exists && own.is_none() {
        s.note(format!("極限が無いので、L = {} で試しています（⚙ で変えられます）", number_text(l)));
    }
    Ok(s)
}

fn value_of(p: &Program) -> f64 {
    let mut out = [num_complex::Complex64::new(f64::NAN, 0.0)];
    p.eval_batch(&[], &mut out);
    if out[0].im == 0.0 { out[0].re } else { f64::NAN }
}

fn curve(row: &Row, var: &str, body: &Expr) -> Result<Scene, String> {
    row.compile(body, &[var])?;
    let a = row.settings.number("nbat", middle(row.view[0], row.view[1]));
    let mut s = Scene::default();
    if row.settings.on("nbuni", false) {
        let usual = (row.view[0], row.view[1]);
        let dom = Domain::read(row, usual)?;
        dom.keep(&mut s, usual);
        uniform::continuity(row, &mut s, var, body, &dom, &Aim::of(row), false)?;
    }
    let f = Range::plain(body, &[var], row.params)?;
    let value = f.direct(&[a]);
    let l = row.settings.text("nbval").and_then(|t| t.trim().parse::<f64>().ok()).unwrap_or(value);
    // 点 a は、値が無くても横につかんで動かせる
    let y = if value.is_finite() { value } else { 0.0 };
    s.handles.push(InputPoint { at: row.place(&[a, y, 0.0]), write: [Write::Setting("nbat".into()), Write::None, Write::None], within: None });
    if !l.is_finite() {
        s.note(format!("f は a = {} で定義されていないので、連続かどうかを問えません（点を選び直すか、L を書いてください）", number_text(a)));
        return Ok(s);
    }
    One { row, var, body, a, side: 0, l, function: true, aim: &Aim::of(row), asked: None }.scene(&mut s)?;
    Ok(s)
}

/// 1 変数の、ある点へ近づくときの絵
pub(in crate::views) struct One<'a> {
    pub row: &'a Row<'a>,
    pub var: &'a str,
    pub body: &'a Expr,
    pub a: f64,
    /// 片側なら ±1
    pub side: i8,
    pub l: f64,
    /// 関数の行（連続かどうか。L は f(a)）か
    pub function: bool,
    pub aim: &'a Aim,
    /// ∀・∃ の文の行なら、文から読んだこと
    pub asked: Option<Asked>,
}

/// ∀・∃ の文から読んだ、x の条件と、選んだ δ（`views/evidence.rs`）
#[derive(Debug, Clone)]
pub(in crate::views) struct Asked {
    /// x の動く範囲
    pub domain: Domain,
    /// $\lvert x-a\rvert\le\delta$ と、端も入るか
    pub closed: bool,
    /// $x=a$ も入るか（$0<$ が無い）
    pub whole: bool,
    /// 自分で選んだ δ（無ければ、使える最大）
    pub delta: Option<f64>,
    /// その δ で外れる x（文の判定が見つけた、書きやすい数）
    pub miss: Option<f64>,
    /// $x<-M$ と書いた文か（M は、端の符号を替えた数）
    pub minus: bool,
}

impl One<'_> {
    fn ways(&self) -> Vec<Way> {
        if self.a.is_infinite() {
            return vec![Way::Far(self.a.signum())];
        }
        [-1.0, 1.0].into_iter().filter(|s| self.side == 0 || f64::from(self.side) == *s).map(|s| Way::At(self.a, s)).collect()
    }

    /// 曲線そのもの（書いた値のある行 `\lim … = 4`・∀・∃ の文の行は、今までの道が曲線を描かないため）
    pub fn graph(&self, s: &mut Scene) -> Result<(), String> {
        let v = self.row.view;
        let (lo, hi) = self.asked.as_ref().map_or((v[0], v[1]), |a| (a.domain.lo.max(v[0]), a.domain.hi.min(v[1])));
        let line = trace(self.row, &Range::plain(self.body, &[self.var], self.row.params)?, lo, hi);
        if !line.is_empty() {
            s.line(Layer::new(Role::Main, &line));
        }
        Ok(())
    }

    pub fn scene(&self, s: &mut Scene) -> Result<(), String> {
        let row = self.row;
        let v = row.view;
        let far = self.a.is_infinite();
        let (delta, eps_head) = (self.aim.delta_name.as_str(), self.aim.chosen(self.l));
        let band = self.aim.band(self.l);
        let size = (v[1] - v[0]).max(1e-300);
        let search = Search::new(if far { 0.0 } else { self.a }, size, row.coarse);
        let mut sides: Vec<(Way, Side)> = Vec::new();
        let mut forms: Vec<Range> = Vec::new();
        for way in self.ways() {
            let mut f = Range::toward(self.body, self.var, way, row.params)?;
            f.window = self.asked.as_ref().and_then(|a| a.domain.away(way));
            sides.push((way, search.side(&f, &band, far)));
            forms.push(f);
        }
        let mut plain = Range::plain(self.body, &[self.var], row.params)?;
        plain.window = self.asked.as_ref().and_then(|a| a.domain.window());
        // 札は近づく先のそばに（計算の範囲は見えている範囲より広いので、範囲の端には置かない）
        draw_band(row, s, &band, self.l, if far { 0.5 * (v[0] + v[1]) } else { self.a }, self.aim);
        let complete = self.inside(s, &band);
        if let Some(asked) = &self.asked {
            // x = a そのものが外れる文（0 < の無い |x − a| < δ）
            let here = (asked.whole && !far).then(|| plain.number(self.a)).flatten().filter(|y| !band.has(*y));
            if let Some(y) = here {
                s.point(Layer::new(Role::Warn, &[row.place(&[self.a, y, 0.0])]).named("どんな δ でも残る、外れる点"));
                s.note(format!("{eps_head} のとき、どんな {delta} でも外れます: {} = {} そのもので {}", crate::expand::screen_name(self.var), number_text(self.a), number_text(y)));
                self.target(s);
                return Ok(());
            }
            if let Some(d) = asked.delta {
                self.chosen_delta(s, asked, d, &sides, &forms, &band, &plain);
                self.target(s);
                return Ok(());
            }
        }
        // 定義域の点が近くに無い側は、δ を決めない（∀・∃ の文では、遠くで外れる点も δ を決める）
        let live: Vec<&(Way, Side)> = sides.iter().filter(|(_, d)| d.near || self.asked.is_some()).collect();
        if live.is_empty() {
            s.note(if far { "x の大きい所に、f の定義される点がありません" } else { "a の近くに、f の定義される点がありません" }.to_string());
            return Ok(());
        }
        let shortest = live.iter().map(|(_, d)| d.length()).fold(f64::INFINITY, f64::min);
        let head = eps_head;
        let failed: Vec<&&(Way, Side)> = live.iter().filter(|(_, d)| matches!(d.reach, Reach::Nothing { .. })).collect();
        if failed.is_empty() {
            // 長いほうの側は、短いほうの δ まで確かめられればよい
            let proven = sides.iter().zip(&forms).filter(|((_, d), _)| d.near || self.asked.is_some()).all(|((_, d), f)| {
                d.proven() || shortest.is_finite() && d.length() > shortest && covered(f, &band, shortest * (1.0 - 1e-9))
            });
            let (lo, hi) = match self.a {
                a if far && a > 0.0 => (if shortest.is_finite() { 1.0 / shortest } else { 0.0 }, f64::INFINITY),
                a if far && a < 0.0 => (f64::NEG_INFINITY, if shortest.is_finite() { -1.0 / shortest } else { 0.0 }),
                a => (if self.side > 0 { a } else { a - shortest }, if self.side < 0 { a } else { a + shortest }),
            };
            draw_reach(row, s, lo, hi, &if far { "使えるいちばん広い範囲".to_string() } else { format!("使える最大の {delta}") });
            // 使える範囲の中の曲線
            let inner = trace(row, &plain, lo.max(v[0]), hi.min(v[1]));
            if !inner.is_empty() {
                s.line(Layer::new(Role::Result, &inner));
            }
            if far {
                let m = if self.a > 0.0 { format!("{} > {}", self.var, number_text(lo)) } else { format!("{} < {}", self.var, number_text(hi)) };
                s.note(format!("{head} のとき、{m} なら全部、帯の中（{}）", how(proven)));
            } else if shortest.is_infinite() {
                s.note(format!("{head} のとき、どんな {delta} でも使えます（{}）", how(proven)));
            } else {
                s.note(format!("{head} のとき、{} = {}（{}）", self.largest(), number_text(shortest), how(proven)));
                if let [(_, l), (_, r)] = live.as_slice() {
                    let text = |d: &Side| if d.length().is_finite() { number_text(d.length()) } else { "∞".into() };
                    if (l.length() - r.length()).abs() > 1e-6 * shortest {
                        s.note(format!("左へは {}、右へは {} まで。{delta} は短いほう", text(l), text(r)));
                    }
                }
            }
            // δ を決めている点
            for (way, d) in &live {
                if let (Reach::Upto { t, .. }, true) = (&d.reach, d.length() <= shortest * (1.0 + 1e-6)) {
                    let x = way.x(*t);
                    if let Some(y) = plain.number(x).filter(|y| y.is_finite()) {
                        s.point(Layer::new(Role::Result, &[row.place(&[x, y, 0.0])]).named(&if far { "範囲を決める点".to_string() } else { format!("{delta} を決める点") }));
                    }
                }
            }
        } else {
            let Reach::Nothing { seen, proven } = failed[0].1.reach else { return Ok(()) };
            let sure = |looked: String| if proven { how(true).to_string() } else { looked };
            // 見える大きさの外れる点を、近づく先へ半分ずつ近い所から選ぶ
            let mut marks: Vec<P3> = Vec::new();
            let mut nearest: Option<(f64, f64)> = None;
            for (way, d) in &failed {
                for k in 0..12 {
                    let want = if far { 1.0 / (v[0].abs().max(v[1].abs()) * 0.5f64.powi(k)) } else { 0.4 * size * 0.5f64.powi(k) };
                    let Some(t) = d.bad.iter().copied().min_by(|p, q| (p / want).ln().abs().total_cmp(&(q / want).ln().abs())) else { continue };
                    let x = way.x(t);
                    let Some(y) = plain.number(x) else { continue };
                    if (t / want).ln().abs() < 0.7 && v[0] <= x && x <= v[1] {
                        marks.push(row.place(&[x, y, 0.0]));
                        if !far || nearest.is_none() {
                            nearest = Some((x, y));
                        }
                    }
                }
            }
            if !marks.is_empty() {
                s.point(Layer::new(Role::Warn, &marks).named(&if far { "どこまで行っても外れる点".to_string() } else { format!("どんな {delta} でも残る、外れる点") }));
            }
            let example = nearest.map_or(String::new(), |(x, y)| format!("。例: {} = {} で {}", self.var, number_text(x), number_text(y)));
            if far {
                s.note(format!("{head} のとき、どこから先を取っても外れます{example}（{}）", sure(format!("|{}| = {} まで調べました", self.var, crate::sci2(1.0 / seen)))));
            } else {
                s.note(format!("{head} のとき、どんな {delta} でも外れます{example}（{}）", sure(format!("a からの距離 {} まで調べました", crate::sci2(seen)))));
            }
            if let ([(_, l), (_, r)], [(way, _)]) = (live.as_slice(), failed.as_slice()) {
                if l.length() > 0.0 || r.length() > 0.0 {
                    s.note(format!("外れるのは{}側だけ", if matches!(way, Way::At(_, d) if *d < 0.0) { "左" } else { "右" }));
                }
            }
        }
        self.target(s);
        if !complete {
            s.note("帯に入る x の範囲は、全部を見つけたとは言えません");
        }
        Ok(())
    }

    /// 近づく先の縦の線と、(a, L)
    fn target(&self, s: &mut Scene) {
        let (row, v) = (self.row, self.row.view);
        if self.a.is_infinite() {
            return;
        }
        s.line(Layer::new(Role::Faint, &[row.place(&[self.a, v[2], 0.0]), row.place(&[self.a, v[3], 0.0])]));
        if self.l.is_finite() {
            s.point(Layer::new(if self.function { Role::Closed } else { Role::Open }, &[row.place(&[self.a, self.l, 0.0])]));
        }
        s.labels.push(Label { at: row.place(&[self.a, 0f64.clamp(v[2], v[3]), 0.0]), text: "a".into(), role: Role::Aux });
    }

    /// 「使える最大の δ」。$\lvert x-a\rvert\le\delta$ では、その値そのものは使えないことがある
    fn largest(&self) -> String {
        let delta = &self.aim.delta_name;
        if self.asked.as_ref().is_some_and(|a| a.closed) { format!("使える {delta} の上限") } else { format!("使える最大の {delta}") }
    }

    /// 自分で選んだ δ（近づく先が ±∞ なら M）の絵: 使えるか、外れる x が 1 つあるか
    #[allow(clippy::too_many_arguments)]
    fn chosen_delta(&self, s: &mut Scene, asked: &Asked, d: f64, sides: &[(Way, Side)], forms: &[Range], band: &Band, plain: &Range) {
        let (row, v) = (self.row, self.row.view);
        let far = self.a.is_infinite();
        let (delta, var) = (self.aim.delta_name.as_str(), crate::expand::screen_name(self.var));
        let turned = |m: f64| if asked.minus { -m } else { m };
        let head = format!("{}、{delta} = {} のとき", self.aim.chosen(self.l), number_text(turned(d)));
        let (lo, hi) = match self.a {
            a if far && a > 0.0 => (d, f64::INFINITY),
            _ if far => (f64::NEG_INFINITY, d),
            a => (if self.side > 0 { a } else { a - d }, if self.side < 0 { a } else { a + d }),
        };
        draw_reach(row, s, lo, hi, &format!("選んだ {delta}"));
        // 選んだ範囲の曲線: 帯に入る所は濃く、外れる所は注意の色
        let (mut good, mut bad): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
        let (from, to) = (lo.max(v[0]).max(asked.domain.lo), hi.min(v[1]).min(asked.domain.hi));
        if from < to {
            let n = if row.coarse { 300 } else { 1200 };
            let mut last: Option<(bool, f64)> = None;
            for k in 0..=n {
                let x = from + (to - from) * (f64::from(k) + 0.5) / (f64::from(n) + 1.0);
                let y = plain.direct(&[x]);
                let seen = (y.is_finite() && y > 2.0 * v[2] - v[3] && y < 2.0 * v[3] - v[2]).then_some((band.has(y), y));
                let jumped = matches!((last, seen), (Some((_, a)), Some((_, b))) if (a - b).abs() > 0.2 * (v[3] - v[2]));
                let list = if seen.is_some_and(|p| !p.0) { &mut bad } else { &mut good };
                if last.map(|p| p.0) != seen.map(|p| p.0) || jumped {
                    list.push(BREAK);
                }
                if let Some((_, y)) = seen {
                    list.push(row.place(&[x, y, 0.0]));
                }
                last = seen;
            }
        }
        for (list, role, name) in [(good, Role::Result, ""), (bad, Role::Warn, "帯から外れる所")] {
            if list.iter().any(|p| p[0].is_finite()) {
                s.line(Layer::new(role, &list).named(name));
            }
        }
        // 離れ t の長さで比べる（±∞ なら t = 1/|x|。M ≤ 0 では全部の t）
        let top = if !far { d } else if d * self.a.signum() > 0.0 { 1.0 / d.abs() } else { f64::INFINITY };
        let shortest = sides.iter().map(|(_, d)| d.length()).fold(f64::INFINITY, f64::min);
        let nearest = sides.iter().flat_map(|(way, side)| side.bad.iter().filter(|t| **t < top).map(|t| (way.x(*t), *t))).min_by(|a, b| (a.1 / top.min(1e9) - 0.7).abs().total_cmp(&(b.1 / top.min(1e9) - 0.7).abs()));
        let miss = asked.miss.or(nearest.map(|p| p.0));
        let most = if shortest.is_infinite() {
            format!("どんな {delta} でも使えます")
        } else if shortest <= 0.0 {
            format!("どんな {delta} でも外れます")
        } else if far {
            format!("使える最{}の {delta} = {}", if turned(self.a) > 0.0 { "小" } else { "大" }, number_text(turned(self.a.signum() / shortest)))
        } else {
            format!("{} = {}", self.largest(), number_text(shortest))
        };
        match miss.and_then(|x| Some((x, plain.number(x)?))) {
            Some((x, y)) => {
                let base = 0f64.clamp(v[2], v[3]);
                s.line(Layer::new(Role::Warn, &[row.place(&[x, base, 0.0]), row.place(&[x, y, 0.0])]));
                s.point(Layer::new(Role::Warn, &[row.place(&[x, y, 0.0])]).named("帯から外れる点"));
                let apart = if self.l.is_finite() { format!("{} から {} 離れます", number_text(self.l), number_text((y - self.l).abs())) } else { format!("{} を超えません", number_text(self.aim.big)) };
                s.note(format!("{head}、外れる点があります: {var} = {} で値は {}、{apart}", number_text(x), number_text(y)));
            }
            None if shortest < top => s.note(format!("{head}、外れる点があります")),
            None => {
                let proven = !far && forms.iter().all(|f| covered(f, band, d * (1.0 - 1e-9)));
                s.note(format!("{head}、全部、帯の中（{}）", how(proven || sides.iter().all(|(_, d)| d.proven()))));
            }
        }
        s.note(most);
    }

    /// 帯に入る x の全部（逆像）: 図の中の範囲を、条件として解く。全部を見つけたと言えるかを返す
    fn inside(&self, s: &mut Scene, band: &Band) -> bool {
        use crate::logic::{Lit, Op};
        let row = self.row;
        let v = row.view;
        let mut lits = Vec::new();
        if band.lo.is_finite() {
            lits.push(Lit { l: Expr::Num(band.lo), op: Op::Lt, r: self.body.clone() });
        }
        if band.hi.is_finite() {
            lits.push(Lit { l: self.body.clone(), op: Op::Lt, r: Expr::Num(band.hi) });
        }
        let (from, to) = self.asked.as_ref().map_or((v[0], v[1]), |a| (a.domain.lo.max(v[0]), a.domain.hi.min(v[1])));
        if from >= to {
            return true;
        }
        let Ok(set) = crate::line_set::solve(&[lits], self.var, row.params, (from, to)) else { return false };
        let (y0, y1) = (band.lo.max(v[2]), band.hi.min(v[3]));
        let mut quads = Vec::new();
        let mut axis: Vec<P3> = Vec::new();
        let base = 0f64.clamp(v[2], v[3]);
        for p in set.spans.iter().filter(|p| p.hi > p.lo) {
            if y0 < y1 {
                rectangle(row, &mut quads, [p.lo, p.hi, y0, y1]);
            }
            axis.extend([row.place(&[p.lo, base, 0.0]), row.place(&[p.hi, base, 0.0]), BREAK]);
        }
        if !quads.is_empty() {
            s.fill(Layer::new(Role::Aux, &quads).tone(INSIDE));
        }
        if !axis.is_empty() {
            s.line(Layer::new(Role::Main, &axis).tone(INSIDE).named("帯に入る x の全部"));
        }
        set.complete
    }
}

/// 四角 [x0, x1, y0, y1] を三角形 2 つで
pub(in crate::views) fn rectangle(row: &Row, out: &mut Vec<P3>, [x0, x1, y0, y1]: [f64; 4]) {
    let p = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    out.extend([p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y0), p(x1, y1), p(x0, y1)]);
}

/// 横の帯。札は横の座標 `side` の所に
fn draw_band(row: &Row, s: &mut Scene, band: &Band, l: f64, side: f64, aim: &Aim) {
    let v = row.view;
    let (y0, y1) = (band.lo.max(v[2]), band.hi.min(v[3]));
    if y0 < y1 {
        let mut quad = Vec::new();
        rectangle(row, &mut quad, [v[0], v[1], y0, y1]);
        let (e, k) = (if aim.eps_name.is_empty() { number_text(aim.eps) } else { aim.eps_name.clone() }, &aim.big_name);
        let less = if aim.closed { "≤" } else { "<" };
        s.fill(Layer::new(Role::Aux, &quad).tone(BAND).named(&if l.is_finite() { format!("|y − L| {less} {e}") } else if l > 0.0 { format!("y > {k}") } else { format!("y < −{k}") }));
    }
    let mut edges: Vec<P3> = Vec::new();
    let e = if aim.eps_name.is_empty() { number_text(aim.eps) } else { aim.eps_name.clone() };
    let names = if l.is_finite() { [format!("L − {e}"), format!("L + {e}")] } else { [aim.big_name.clone(), format!("−{}", aim.big_name)] };
    let side = side.clamp(v[0], v[1]);
    for (y, name) in [band.lo, band.hi].into_iter().zip(names) {
        if v[2] <= y && y <= v[3] {
            edges.extend([row.place(&[v[0], y, 0.0]), row.place(&[v[1], y, 0.0]), BREAK]);
            s.labels.push(Label { at: row.place(&[side, y, 0.0]), text: name, role: Role::Aux });
        }
    }
    if !edges.is_empty() {
        s.line(Layer::new(Role::Aux, &edges).tone(BAND));
    }
    if l.is_finite() {
        s.line(Layer::new(Role::Faint, &[row.place(&[v[0], l, 0.0]), row.place(&[v[1], l, 0.0])]).tone(BAND));
    }
}

/// 使える x の縦の帯 [lo, hi]
fn draw_reach(row: &Row, s: &mut Scene, lo: f64, hi: f64, name: &str) {
    let v = row.view;
    let (a, b) = (lo.max(v[0]), hi.min(v[1]));
    if a < b {
        let mut quad = Vec::new();
        rectangle(row, &mut quad, [a, b, v[2], v[3]]);
        s.fill(Layer::new(Role::Aux, &quad).tone(REACH).named(name));
    }
    let edges: Vec<P3> = [lo, hi].into_iter().filter(|x| v[0] <= *x && *x <= v[1]).flat_map(|x| [row.place(&[x, v[2], 0.0]), row.place(&[x, v[3], 0.0]), BREAK]).collect();
    if !edges.is_empty() {
        s.line(Layer::new(Role::Aux, &edges).tone(REACH));
    }
}

/// 曲線 y = f(x) の折れ線（[lo, hi]。値の無い所・跳ぶ所で切る）
fn trace(row: &Row, f: &Range, lo: f64, hi: f64) -> Vec<P3> {
    if !(lo < hi) {
        return Vec::new();
    }
    let v = row.view;
    let n = if row.coarse { 300 } else { 1200 };
    let inset = 1e-9 * (hi - lo);
    let xs: Vec<f64> = (0..=n).map(|k| lo + inset + (hi - lo - 2.0 * inset) * k as f64 / n as f64).collect();
    let mut ys = vec![0.0; xs.len()];
    f.value.eval_batch_real(&[&xs], &mut ys);
    let tall = v[3] - v[2];
    let mut out: Vec<P3> = Vec::new();
    let mut last: Option<f64> = None;
    for (x, y) in xs.iter().zip(&ys) {
        // 図のずっと外・跳びでは切る
        let seen = y.is_finite() && *y > v[2] - tall && *y < v[3] + tall;
        let jumped = last.is_some_and(|l| {
            let m = f.direct(&[x - 0.5 * (hi - lo) / n as f64]);
            (y - l).abs() > 0.05 * tall && ((m - l).abs() < 0.02 * (y - l).abs() || (m - y).abs() < 0.02 * (y - l).abs())
        });
        if (!seen || jumped) && last.is_some() {
            out.push(BREAK);
        }
        if seen {
            out.push(row.place(&[*x, *y, 0.0]));
        }
        last = seen.then_some(*y);
    }
    out
}
