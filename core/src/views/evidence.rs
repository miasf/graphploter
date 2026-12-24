//! 文の証拠と反例の絵（文書 33 の TS2・文書 31 の LF5）。∀・∃ の文の行の ⚙「証拠・反例」で、答えの文はそのままに、図を重ねる。
//!
//! 1. 文は、答えを出す道と同じ読み（[`judge::written`]）。名前を付けた文 $\mathrm{Cont}(f,2)$ は、ここへ来る前に開かれている
//! 2. 形の見分け（[`shape`]）: 近づく・番号・2 点なら、極限の行の ⚙「ε と δ」と同じ部品（[`super::neighborhood`]）で描く。
//!    ε と δ は、量化した文字なら ⚙ の値、スライダーならその値、数ならその数
//! 3. ほかの形は、証拠の値（[`judge::explain`]）を絵に: 不等式の両辺の曲線（[`curves`]）・数直線の集合（[`line`]）・平面の点（[`plane`]）
//!
//! ⚙（画面は `EvidenceSettings.svelte`）: `evon`（入り切り）・`eveps`（ε・K）・`evown`（δ・N・M を自分で選ぶ）・`evdel`（その値）・
//! `evat`（外側の文字の値・試す点）・`evaty`（試す点の縦）

mod curves;
mod line;
mod plane;
mod shape;

use super::neighborhood::{continuity, draw_terms, Aim, Asked, AskedIndex, Domain, One, Terms};
use crate::judge::{self, Evidence, Given};
use crate::limit::number_text;
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{InputPoint, Knob, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::{Row, Shaped};
use shape::{Amount, Goal, Head, Index, Near, Pair, Place, Shape};

/// ε・K の既定（画面の EvidenceSettings.svelte と同じ数に）
const EPS: f64 = 0.5;
const BIG: f64 = 5.0;

/// ⚙「証拠・反例」が入っている文の行の絵。ほかの行は今までどおり
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("evon", false) {
        return Ok(Shaped::No);
    }
    let stated = crate::generic::stated();
    if !stated && !["@exists", "@forall", "@unique"].iter().any(|q| row.source.contains(q)) {
        return Ok(Shaped::No);
    }
    let Some(f) = judge::written(row.source, row.params, stated) else { return Ok(Shaped::No) };
    if !row.draw {
        return Ok(Shaped::Over(Scene::default()));
    }
    // 答えの文に付く注は、答えの道が付ける
    let scene = crate::expand::isolated(|| scene(row, &f));
    Ok(Shaped::Over(scene.unwrap_or_else(|why| {
        // 描けない理由は注に書いて、答えの文は残す
        let mut s = Scene::default();
        s.note(format!("証拠の図: {why}"));
        s
    })))
}

fn scene(row: &Row, f: &Formula) -> Result<Scene, String> {
    let known = judge::explain(f, row.params, &[]);
    let look = Look { row, f, known: known.as_ref(), heads: shape::heads(f).0 };
    match shape::read(f, row.params) {
        Shape::Near(n) => look.near(n),
        Shape::Index(n) => look.index(n),
        Shape::Pair(p) => look.pair(p),
        Shape::Unlike(why) => Err(why.into()),
        Shape::Other => look.other(),
    }
}

/// 外側の文字 1 つの値
struct Fixed {
    name: String,
    v: f64,
    /// 答えの側が選んだ値でなく、⚙ の値（図の点をつかんで動かせる）か
    loose: bool,
}

struct Look<'a> {
    row: &'a Row<'a>,
    f: &'a Formula,
    known: Option<&'a Evidence>,
    heads: Vec<Head>,
}

/// 数とスライダーだけの式の値
fn worth(row: &Row, e: &Expr) -> Result<f64, String> {
    let v = row.expanded(e)?;
    let [e] = v.as_slice() else { return Err("値が 1 つの数になりません".into()) };
    let p = row.compile(e, &[]).map_err(|_| "近づく先・行き先が、数とスライダーだけで決まりません".to_string())?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    if v.is_finite() { Ok(v) } else { Err("値が数になりません".into()) }
}

/// 証拠の値を数に
fn number(row: &Row, g: &Given) -> Option<f64> {
    match g {
        Given::Exact(e) => worth(row, e).ok(),
        Given::Near(v) => Some(*v),
        Given::Set(_) => None,
    }
    .filter(|v| v.is_finite())
}

impl Look<'_> {
    fn truth(&self) -> Option<bool> {
        self.known.map(|k| k.truth)
    }

    /// 答えの側が選んだ値
    fn step(&self, name: &str) -> Option<f64> {
        let s = self.known?.steps.iter().find(|s| s.var == name)?;
        number(self.row, s.value.as_ref()?)
    }

    fn value(&self, e: &Expr, outer: &[Fixed]) -> Result<f64, String> {
        worth(self.row, &placed(e, outer))
    }

    /// ε・K: ⚙ の値 → 反例の値 → 既定
    fn width(&self, a: &Amount, usual: f64) -> Result<f64, String> {
        let v = match a {
            Amount::Free(n) => self.row.settings.text("eveps").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| *v > 0.0 && v.is_finite()).or_else(|| self.step(n)).unwrap_or(usual),
            Amount::Slider(n) => self.row.params.get(n).map_or(f64::NAN, |c| c.re),
            Amount::Value(e) => self.value(e, &[])?,
        };
        if v.is_finite() { Ok(v) } else { Err("幅が数になりません".into()) }
    }

    /// 自分で選んだ δ・N（スライダーと数は、いつもその値）
    fn own(&self, a: &Amount, usual: impl FnOnce() -> f64) -> Result<Option<f64>, String> {
        Ok(match a {
            Amount::Free(_) if !self.row.settings.on("evown", false) => None,
            Amount::Free(_) => Some(self.row.settings.text("evdel").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or_else(usual)),
            a => Some(self.width(a, 0.0)?),
        })
    }

    /// 形の外側の文字 (∀a・∃L) の値。答えの側が選べない文字は、⚙ の値で 1 つ見せる
    fn outer(&self, inside: &[&str], s: &mut Scene) -> Result<Vec<Fixed>, String> {
        let mut out: Vec<Fixed> = Vec::new();
        for h in self.heads.iter().filter(|h| !inside.contains(&h.var.as_str())) {
            let name = h.var.clone();
            if let Some(v) = self.step(&h.var) {
                out.push(Fixed { name, v, loose: false });
                continue;
            }
            if out.iter().any(|f| f.loose) {
                return Err("外側で決める文字が 2 つ以上あるので、1 つの図にできません".into());
            }
            let within = match &h.range {
                None => Domain::LINE,
                Some(r) => domain(self.row, &[r.clone()])?,
            };
            let v = self.row.settings.number("evat", within.near(1.0, self.row.view));
            if !within.has(v) {
                return Err(format!("{} = {} は、文の範囲に入りません", crate::expand::screen_name(&h.var), number_text(v)));
            }
            out.push(Fixed { name, v, loose: true });
        }
        for f in &out {
            let name = crate::expand::screen_name(&f.name);
            if f.loose {
                s.knobs.push(Knob { key: "evat", name: name.clone(), value: f.v, slider: None });
            }
            s.note(if f.loose { format!("{name} = {} のとき（図の点か ⚙ で変えられます）", number_text(f.v)) } else { format!("{name} = {} のとき", number_text(f.v)) });
        }
        Ok(out)
    }

    /// 決めた値を入れて、残りの変数 `x` の値を答えの側に選ばせる（外れる x）
    fn missed(&self, x: &str, fixed: &[(&Amount, f64)], outer: &[Fixed]) -> Option<f64> {
        if self.row.coarse {
            return None;
        }
        let mut given: Vec<(String, f64)> = fixed.iter().filter_map(|(a, v)| a.free().map(|n| (n.to_string(), *v))).collect();
        given.extend(outer.iter().map(|f| (f.name.clone(), f.v)));
        let e = judge::explain(self.f, self.row.params, &given).filter(|e| !e.truth)?;
        number(self.row, e.steps.iter().find(|s| s.var == x)?.value.as_ref()?)
    }

    /// 近づく形。極限の行の ⚙「ε と δ」と同じ絵
    fn near(&self, n: Near) -> Result<Scene, String> {
        let row = self.row;
        let mut s = Scene::default();
        let inside: Vec<&str> = [n.eps.free(), n.delta.free(), Some(n.x.as_str())].into_iter().flatten().collect();
        let outer = self.outer(&inside, &mut s)?;
        let body = row.expanded(&placed(&n.body, &outer))?;
        let [body] = body.as_slice() else { return Err("値がベクトルの関数には、まだ使えません".into()) };
        row.compile(body, &[&n.x])?;
        let l = match &n.goal {
            Goal::Near(e) => self.value(e, &outer)?,
            Goal::Beyond(s) => s * f64::INFINITY,
        };
        let e = self.width(&n.eps, if l.is_finite() { EPS } else { BIG })?;
        if l.is_finite() && !(e > 0.0) {
            return Err(format!("帯の幅 {} が正の数でないので、帯が描けません", n.eps.name()));
        }
        let (a, sign) = match &n.place {
            Place::At(e) => (self.value(e, &outer)?, 1.0),
            Place::Far(s, minus) => (s * f64::INFINITY, if *minus { -1.0 } else { 1.0 }),
        };
        let mut dom = domain(row, &n.ranges)?;
        for (end, lower, open) in &n.bounds {
            let v = self.value(end, &outer)?;
            dom = dom.and(if *lower { Domain { lo: v, lo_open: *open, ..Domain::LINE } } else { Domain { hi: v, hi_open: *open, ..Domain::LINE } });
        }
        if dom.lo > dom.hi {
            return Err("x の範囲が空なので、どんな δ でも成り立ちます".into());
        }
        let side = if !a.is_finite() || !(dom.lo >= a || dom.hi <= a) { 0 } else if dom.lo >= a { 1 } else { -1 };
        let aim = Aim { eps: e, big: e, closed: n.closed, eps_name: n.eps.name(), delta_name: n.delta.name(), index_name: String::new(), big_name: n.eps.name() };
        // 自分で選ぶ δ の初めの値は、見える大きさに
        let size = row.view[1] - row.view[0];
        let first = if a.is_finite() { nice(0.05 * size) } else { nice(0.25 * size) };
        let own = self.own(&n.delta, || first)?;
        if let Some(d) = own.filter(|d| a.is_finite() && !(*d > 0.0)) {
            s.note(format!("{} = {} は正の数でないので、|x − a| < δ に入る x はありません", n.delta.name(), number_text(d)));
        }
        let own = own.filter(|d| !a.is_finite() || *d > 0.0);
        let miss = own.and_then(|d| self.missed(&n.x, &[(&n.eps, e), (&n.delta, d)], &outer));
        let asked = Asked { domain: dom, closed: n.upto, whole: n.whole && dom.has(a), delta: own.map(|d| sign * d), miss, minus: sign < 0.0 };
        let aim = if aim.delta_name.is_empty() { Aim { delta_name: "δ".into(), ..aim } } else { aim };
        let one = One { row, var: &n.x, body, a, side, l, function: n.whole, aim: &aim, asked: Some(asked) };
        one.graph(&mut s)?;
        one.scene(&mut s)?;
        // この ε では使えても、ほかの ε で崩れる文
        if let (Some(false), Some(n0), Amount::Free(name)) = (self.truth(), n.eps.free().and_then(|n| self.step(n)), &n.eps) {
            if s.notes.iter().any(|t| t.contains("使える最大") || t.contains("使えます") || t.contains("使えるいちばん")) {
                s.note(format!("この {0} では使えます。{0} = {1} では、どう選んでも外れるので、文は成り立ちません", crate::expand::screen_name(name), number_text(n0)));
            }
        }
        self.knob(&mut s, &n.eps, "eveps", e);
        self.knob(&mut s, &n.delta, "evdel", own.unwrap_or(first));
        // つかめる点: 帯の端・選んだ δ・点 a
        let v = row.view;
        let base = 0f64.clamp(v[2], v[3]);
        let shown = if a.is_finite() { a.clamp(v[0], v[1]) } else { 0.5 * (v[0] + v[1]) };
        if let Some(a0) = outer.iter().find(|f| f.loose) {
            let y = self.value(&n.body, &[Fixed { name: n.x.clone(), v: a, loose: false }, Fixed { name: a0.name.clone(), v: a0.v, loose: false }]).unwrap_or(0.0);
            // 近づく先がその文字なら、点をつかんで動かす
            if n.place == Place::At(Expr::Var(a0.name.clone())) {
                s.handles.push(InputPoint { at: row.place(&[a, y, 0.0]), write: [Write::Setting("evat".into()), Write::None, Write::None], within: None });
            }
        }
        let top = if l.is_finite() { l + e } else { l.signum() * e };
        let up = if l == f64::NEG_INFINITY { -1.0 } else { 1.0 };
        self.slide(&mut s, &n.eps, "eveps", e, [shown, top], [0.0, up, 0.0], v[3] - v[2]);
        if let Some(d) = own {
            let (x, way) = if a.is_finite() { (if side < 0 { a - d } else { a + d }, if side < 0 { -1.0 } else { 1.0 }) } else { (sign * d, sign) };
            self.slide(&mut s, &n.delta, "evdel", d, [x, base], [way, 0.0, 0.0], size);
        }
        Ok(s)
    }

    /// ⚙ に出す、幅の名前と今の値（数で書いた幅は出さない）
    fn knob(&self, s: &mut Scene, a: &Amount, key: &'static str, value: f64) {
        let slider = match a {
            Amount::Free(_) => None,
            Amount::Slider(n) => Some(n.clone()),
            Amount::Value(_) => return,
        };
        s.knobs.push(Knob { key, name: a.name(), value, slider });
    }

    /// つかむと、⚙ の値かスライダーが動く点
    fn slide(&self, s: &mut Scene, a: &Amount, key: &str, value: f64, at: [f64; 2], slope: P3, size: f64) {
        let v = self.row.view;
        if !(v[0]..=v[1]).contains(&at[0]) || !(v[2]..=v[3]).contains(&at[1]) {
            return;
        }
        let key = match a {
            Amount::Free(_) => key.to_string(),
            // スライダーで決めた幅は、そのスライダーへ
            Amount::Slider(n) => format!("param:{n}"),
            Amount::Value(_) => return,
        };
        let range = if slope[0] != 0.0 && value <= 0.0 { (-size, size) } else { (1e-3 * size, size) };
        let turn = Write::Slide { key, value, slope, range, around: false };
        let write = if slope[0] != 0.0 { [turn, Write::None, Write::None] } else { [Write::None, turn, Write::None] };
        s.handles.push(InputPoint { at: self.row.place(&[at[0], at[1], 0.0]), write, within: None });
    }

    /// 番号の形
    fn index(&self, n: Index) -> Result<Scene, String> {
        let row = self.row;
        let mut s = Scene::default();
        let inside: Vec<&str> = [n.eps.free(), n.from.free(), Some(n.n.as_str())].into_iter().flatten().collect();
        let outer = self.outer(&inside, &mut s)?;
        let l = self.value(&n.limit, &outer)?;
        let e = self.width(&n.eps, EPS)?;
        if !(e > 0.0) {
            return Err(format!("帯の幅 {} が正の数でないので、帯が描けません", n.eps.name()));
        }
        let name = Some(n.from.name()).filter(|n| !n.is_empty()).unwrap_or("N".into());
        let aim = Aim { eps: e, big: e, closed: n.closed, eps_name: n.eps.name(), delta_name: name.clone(), index_name: name, big_name: String::new() };
        let own = self.own(&n.from, || 5.0)?.map(|v| if n.after { v.floor() } else { v.ceil() });
        let body = placed(&n.body, &outer);
        crate::expand::without_param(&n.n, || {
            let terms = Terms::of_body(row, &n.n, &body)?;
            let v = row.view;
            let ns: Vec<f64> = (0..2000).map(|k| v[0].ceil().max(1.0) + f64::from(k)).take_while(|n| *n <= v[1]).collect();
            let all: Vec<P3> = ns.iter().zip(terms.values(&ns)?).filter(|p| !p.1.is_nan()).map(|(n, y)| row.place(&[*n, y, 0.0])).collect();
            if !all.is_empty() {
                s.point(Layer::new(Role::Main, &all));
            }
            draw_terms(row, &mut s, &terms, 1.0, l, true, &aim, AskedIndex { after: n.after, from: own })
        })?;
        self.knob(&mut s, &n.eps, "eveps", e);
        self.knob(&mut s, &n.from, "evdel", own.unwrap_or(5.0));
        let v = row.view;
        let mid = 0.5 * (v[0] + v[1]);
        self.slide(&mut s, &n.eps, "eveps", e, [mid, l + e], [0.0, 1.0, 0.0], v[3] - v[2]);
        if let Some(d) = own {
            self.slide(&mut s, &n.from, "evdel", d, [d, 0f64.clamp(v[2], v[3])], [1.0, 0.0, 0.0], v[1] - v[0]);
        }
        Ok(s)
    }

    /// 2 点の形（一様連続）: 点ごとの δ の小さなグラフと、幅 δ・高さ ±ε の窓
    fn pair(&self, p: Pair) -> Result<Scene, String> {
        let row = self.row;
        let v = row.view;
        let mut s = Scene::default();
        let inside: Vec<&str> = [p.eps.free(), p.delta.free(), Some(p.x.as_str()), Some(p.y.as_str())].into_iter().flatten().collect();
        let outer = self.outer(&inside, &mut s)?;
        let body = row.expanded(&placed(&p.body, &outer))?;
        let [body] = body.as_slice() else { return Err("値がベクトルの関数には、まだ使えません".into()) };
        row.compile(body, &[&p.x])?;
        let e = self.width(&p.eps, EPS)?;
        if !(e > 0.0) {
            return Err(format!("値の差 {} が正の数でないので、窓が描けません", p.eps.name()));
        }
        let dom = domain(row, &p.ranges)?;
        let delta_name = Some(p.delta.name()).filter(|n| !n.is_empty()).unwrap_or("δ".into());
        let aim = Aim { eps: e, big: e, closed: p.closed, eps_name: p.eps.name(), delta_name: delta_name.clone(), index_name: String::new(), big_name: String::new() };
        let own = self.own(&p.delta, || nice(0.05 * (v[1] - v[0])))?.filter(|d| *d > 0.0);
        let one = One { row, var: &p.x, body, a: 0.0, side: 0, l: 0.0, function: true, aim: &aim, asked: Some(Asked { domain: dom, closed: false, whole: false, delta: None, miss: None, minus: false }) };
        one.graph(&mut s)?;
        let tight = continuity(row, &mut s, &p.x, body, &dom, &aim, true)?;
        let f = row.compile(body, &[&p.x])?;
        let at = |x: f64| {
            let mut out = [0.0];
            f.eval_batch_real(&[&[x]], &mut out);
            out[0]
        };
        // 窓を置く所: いちばん狭い所。図の外なら、図に見えるいちばん近い所
        let seen = |x: f64| (v[0]..=v[1]).contains(&x) && (v[2]..=v[3]).contains(&at(x)) && dom.has(x);
        let inside = seen(tight.at);
        let usual = if inside {
            tight.at
        } else {
            let grid = (1..40).map(|k| v[0] + (v[1] - v[0]) * f64::from(k) / 40.0).filter(|x| seen(*x));
            grid.min_by(|a, b| (a - tight.at).abs().total_cmp(&(b - tight.at).abs())).unwrap_or_else(|| dom.near(0.5 * (v[0] + v[1]), v))
        };
        let x = row.settings.number("evat", usual).clamp(dom.lo.max(-1e12), dom.hi.min(1e12));
        // 窓の幅: 選んだ δ か、使える最大の δ。x によらない δ が無いときは、見える大きさの δ で外れる所を見せる
        let first = nice(0.05 * (v[1] - v[0]));
        let d = own.unwrap_or(if tight.none && !inside { first } else { tight.delta }).min(2.0 * (v[1] - v[0]));
        let y = at(x);
        if y.is_finite() && d > 0.0 && d.is_finite() {
            let (a, b) = ((x - d).max(dom.lo), (x + d).min(dom.hi));
            let mut quad = Vec::new();
            super::neighborhood::rectangle(row, &mut quad, [a, b, y - e, y + e]);
            s.fill(Layer::new(Role::Aux, &quad).tone(3).named(&format!("幅 {delta_name}・高さ ±{} の窓", if aim.eps_name.is_empty() { number_text(e) } else { aim.eps_name.clone() })));
            let p4 = |x: f64, y: f64| row.place(&[x, y, 0.0]);
            s.line(Layer::new(Role::Aux, &[p4(a, y - e), p4(b, y - e), BREAK, p4(a, y + e), p4(b, y + e)]).tone(1));
            // 窓の中の曲線が、上下の辺から出る所
            let n = if row.coarse { 60 } else { 400 };
            let mut bad: Vec<P3> = Vec::new();
            for k in 0..=n {
                let t = a + (b - a) * f64::from(k) / f64::from(n);
                let u = at(t);
                let out = (u - y).abs() > e * (1.0 + 1e-9) && (t - x).abs() < d;
                bad.push(if out { p4(t, u) } else { BREAK });
            }
            if bad.iter().any(|p| p[0].is_finite()) {
                s.line(Layer::new(Role::Warn, &bad).named("窓の上下から出る所"));
            }
            s.point(Layer::new(Role::Closed, &[p4(x, y)]));
        }
        if let Some(d) = own {
            let head = format!("{}、{delta_name} = {} のとき", if aim.eps_name.is_empty() { format!("値の差 {}", number_text(e)) } else { format!("{} = {}", aim.eps_name, number_text(e)) }, number_text(d));
            let good = !tight.none && d <= tight.delta;
            // 答えの側が選んだ 2 点
            let found = (!good && !row.coarse).then(|| self.two(&p, e, d, &outer)).flatten().or_else(|| {
                (!good).then(|| two_points(&at, &dom, v, d, e)).flatten()
            });
            match found {
                Some((x, y)) => {
                    s.point(Layer::new(Role::Warn, &[row.place(&[x, at(x), 0.0]), row.place(&[y, at(y), 0.0])]).named("近いのに、値が離れた 2 点"));
                    s.note(format!("{head}、外れる 2 点があります: {} と {} は {} しか離れていないのに、値は {} 離れます", number_text(x), number_text(y), number_text((x - y).abs()), number_text((at(x) - at(y)).abs())));
                }
                None if good => s.note(format!("{head}、どの 2 点でも値の差は収まります")),
                None => s.note(format!("{head}、外れる 2 点があります")),
            }
        }
        self.knob(&mut s, &p.eps, "eveps", e);
        self.knob(&mut s, &p.delta, "evdel", own.unwrap_or_else(|| nice(0.05 * (v[1] - v[0]))));
        s.knobs.push(Knob { key: "evat", name: crate::expand::screen_name(&p.x), value: x, slider: None });
        s.handles.push(InputPoint { at: row.place(&[x, if y.is_finite() { y } else { 0.0 }, 0.0]), write: [Write::Setting("evat".into()), Write::None, Write::None], within: Some([dom.lo, dom.hi]) });
        if y.is_finite() {
            self.slide(&mut s, &p.eps, "eveps", e, [x, y + e], [0.0, 1.0, 0.0], v[3] - v[2]);
        }
        Ok(s)
    }

    /// ε と δ を決めたときの、外れる 2 点
    fn two(&self, p: &Pair, e: f64, d: f64, outer: &[Fixed]) -> Option<(f64, f64)> {
        let mut given: Vec<(String, f64)> = [(&p.eps, e), (&p.delta, d)].iter().filter_map(|(a, v)| a.free().map(|n| (n.to_string(), *v))).collect();
        given.extend(outer.iter().map(|f| (f.name.clone(), f.v)));
        let k = judge::explain(self.f, self.row.params, &given).filter(|e| !e.truth)?;
        let of = |n: &str| number(self.row, k.steps.iter().find(|s| s.var == n)?.value.as_ref()?);
        Some((of(&p.x)?, of(&p.y)?))
    }
}

/// 量化 1 つと、見せる値
struct Sampled {
    head: Head,
    value: Option<Given>,
    /// 答えの側が選んだ値でなく、どれでもよいうちの 1 つか
    demo: bool,
}

/// 値を入れた文
struct Sample {
    truth: Option<bool>,
    steps: Vec<Sampled>,
    /// 量化を外した中身（値を入れる前と、入れた後）
    raw: Formula,
    core: Formula,
    /// 平面の点の変数の、範囲の条件
    within: Vec<Formula>,
}

impl Sample {
    /// 平面の点の値
    fn point(&self, look: &Look, names: &[String; 2]) -> Option<[f64; 2]> {
        let last = self.steps.last()?;
        if let Some(Given::Exact(Expr::Tuple(v))) = &last.value {
            let v: Vec<f64> = v.iter().filter_map(|e| number(look.row, &Given::Exact(e.clone()))).collect();
            return v.try_into().ok();
        }
        let of = |n: &String| number(look.row, self.steps.iter().find(|s| s.head.var == *n)?.value.as_ref()?);
        Some([of(&names[0])?, of(&names[1])?])
    }

    /// どれでもよい値を 1 つ選んで見せたことを、注に
    fn explain(&self, s: &mut Scene) {
        let list = |demo: bool| -> Vec<String> {
            self.steps.iter().filter(|s| s.demo == demo).filter_map(|s| Some(format!("{} {}", crate::expand::screen_name(&s.head.var), told(s.value.as_ref()?)))).collect()
        };
        let Some(first) = self.steps.iter().position(|s| s.demo) else { return };
        let free = crate::expand::screen_name(&self.steps[first].head.var);
        let after: Vec<String> = self.steps[first + 1..].iter().filter(|s| !s.demo).filter_map(|s| Some(format!("{} {}", crate::expand::screen_name(&s.head.var), told(s.value.as_ref()?)))).collect();
        if after.is_empty() {
            return;
        }
        let (chosen, after) = (list(true).join("、"), after.join("、"));
        s.note(match self.truth {
            Some(false) => format!("{free} をどう選んでも外れます。例えば {chosen} なら、{after}"),
            _ => format!("どの {free} でも見つかります。例えば {chosen} なら、{after}"),
        });
    }
}

/// 証拠の値の文「= 1/2」「≈ 1.414214」
fn told(g: &Given) -> String {
    judge::told(g)
}

impl Look<'_> {
    /// 残りの形: 集合の所属 → 平面の点 → 1 変数の不等式 → 集合の上の量化
    fn other(&self) -> Result<Scene, String> {
        let sample = self.sample();
        // 集合を動く変数の文は、数直線にも平面にも置けない
        let family = |r: &SetE| matches!(r, SetE::Image(n, _) if n == judge::POWER_SET);
        if sample.steps.iter().any(|s| matches!(s.value, Some(Given::Set(_))) || s.head.range.as_ref().is_some_and(family)) {
            return Err("集合を動く変数の文は、図にできません".into());
        }
        let real = |h: &Head| h.range.as_ref().is_none_or(|r| domain(self.row, std::slice::from_ref(r)).is_ok() && !whole(r));
        if let Some(set) = line::target(&sample, true) {
            return line::draw(self, &sample, &set);
        }
        let last = sample.steps.last().ok_or("この形の文は、図にできません")?;
        let two = |h: &Head| h.range.as_ref().is_some_and(|r| crate::logic::arity(r, &crate::expand::set_def) == Ok(2));
        let open: Vec<&Sampled> = sample.steps.iter().filter(|s| s.value.is_none()).collect();
        if two(&last.head) && open.len() <= 1 {
            let names = ["p′1".to_string(), "p′2".to_string()];
            let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
            let put = |f: &Formula| judge::fill(f, &last.head.var, &point);
            // 変数には値を入れずに、組のまま
            let core = put(&self.filled(&sample, 1));
            let within = last.head.range.iter().map(|r| Formula::In(point.clone(), r.clone())).collect();
            return plane::draw(self, &Sample { core, within, ..sample }, names);
        }
        if let [.., a, b] = sample.steps.as_slice() {
            let both = {
                let mut names = Vec::new();
                sample.raw.collect_vars(&mut names);
                names.contains(&a.head.var) && names.contains(&b.head.var)
            };
            if a.head.exists == b.head.exists && real(&a.head) && real(&b.head) && both && !sample.steps.iter().rev().skip(2).any(|s| s.value.is_none()) {
                let names = [a.head.var.clone(), b.head.var.clone()];
                let core = self.filled(&sample, 2);
                let within = [a, b].iter().filter_map(|s| Some(Formula::In(Expr::Var(s.head.var.clone()), s.head.range.clone()?))).collect();
                return plane::draw(self, &Sample { core, within, ..sample }, names);
            }
        }
        if real(&last.head) && !sample.steps.iter().rev().skip(1).any(|s| s.value.is_none()) {
            let core = self.filled(&sample, 1);
            let sample = Sample { core, ..sample };
            let mut s = curves::draw(self, &sample)?;
            self.others(&sample, &mut s);
            return Ok(s);
        }
        if let Some(set) = line::target(&sample, false) {
            return line::draw(self, &sample, &set);
        }
        Err("この形の文は、図にできません（答えの文に、例・反例の値が出ます）".into())
    }

    /// 横軸の変数のほかの、決めた値
    fn others(&self, sample: &Sample, s: &mut Scene) {
        let (_, rest) = match sample.steps.split_last() {
            Some(v) if !v.1.is_empty() => v,
            _ => return,
        };
        let list: Vec<String> = rest.iter().filter_map(|s| Some(format!("{} {}", crate::expand::screen_name(&s.head.var), told(s.value.as_ref()?)))).collect();
        s.notes.insert(0, format!("{} のときの図", list.join("、")));
        sample.explain(s);
    }

    /// 後ろの `open` 個のほかの変数に、値を入れた中身
    fn filled(&self, sample: &Sample, open: usize) -> Formula {
        let n = sample.steps.len() - open;
        sample.steps[..n].iter().fold(sample.raw.clone(), |f, s| match &s.value {
            Some(Given::Exact(e)) => judge::fill(&f, &s.head.var, e),
            Some(Given::Near(v)) => judge::fill(&f, &s.head.var, &Expr::Num(*v)),
            _ => f,
        })
    }

    /// 式に、決めた値を入れた数
    fn placed_value(&self, e: &Expr, sample: &Sample) -> Option<f64> {
        let e = e.substitute(&|v| {
            Some(match sample.steps.iter().find(|s| s.head.var == v)?.value.as_ref()? {
                Given::Exact(e) => e.clone(),
                Given::Near(v) => Expr::Num(*v),
                Given::Set(_) => return None,
            })
        });
        number(self.row, &Given::Exact(e))
    }

    /// 証拠の値。向きが答えと逆の量化（偽の文の ∃r）は、値を 1 つ選んで、その内側の値まで見せる
    fn sample(&self) -> Sample {
        let (heads, core) = shape::heads(self.f);
        let raw = core.clone();
        let mut demos: Vec<String> = Vec::new();
        let mut known = self.known.cloned();
        while let Some(e) = &known {
            let Some(k) = e.steps.iter().position(|s| s.value.is_none()) else { break };
            // 内側に、選べる向きの量化が無ければ、選んでも何も分からない
            if demos.len() >= 3 || !e.steps[k + 1..].iter().any(|s| s.exists != e.steps[k].exists) {
                break;
            }
            let step = &e.steps[k];
            // 先に決まった値は、選び直させない（r を決めてから別の p を選ぶと、反例の p の話でなくなる）
            let before: Option<Vec<(String, Expr)>> = e.steps[..k].iter().map(|s| if let Some(Given::Exact(v)) = &s.value { Some((s.var.clone(), v.clone())) } else { None }).collect();
            let Some(before) = before else { break };
            let pool: &[f64] = if step.range.as_ref().is_some_and(whole) { &[1.0, 2.0, 3.0, 5.0, 0.0] } else { &[0.5, 1.0, 0.25, 2.0, 0.1, 0.0, -1.0, 3.0] };
            let better = pool.iter().find_map(|v| {
                let mut with = before.clone();
                with.push((step.var.clone(), Expr::Num(*v)));
                let next = judge::explain_at(self.f, self.row.params, &with)?;
                (next.truth == e.truth && next.steps[..=k + 1].iter().all(|s| s.value.is_some() || s.exists == e.steps[k].exists)).then_some(next)
            });
            let Some(next) = better else { break };
            demos.push(step.var.clone());
            known = Some(next);
        }
        let steps = heads
            .into_iter()
            .enumerate()
            .map(|(k, head)| {
                let value = known.as_ref().and_then(|e| e.steps.get(k)?.value.clone());
                Sampled { demo: demos.contains(&head.var), head, value }
            })
            .collect();
        Sample { truth: self.truth(), steps, core: raw.clone(), raw, within: Vec::new() }
    }
}

/// 整数だけの範囲か
fn whole(r: &SetE) -> bool {
    match r {
        SetE::Numbers(c) => matches!(c, 'Z' | 'N' | 'ℤ' | 'ℕ'),
        SetE::Inter(a, b) => whole(a) || whole(b),
        SetE::Diff(a, _) => whole(a),
        SetE::Named(n) => crate::expand::set_def(n).is_some_and(|s| whole(&s)),
        _ => false,
    }
}

/// 範囲の中の、見える 1 点（1 が入れば 1）
fn usual(dom: &Domain, v: [f64; 6]) -> f64 {
    dom.near(1.0, v)
}

/// 離れが δ より小さいのに、値の差が ε 以上の 2 点（並べた点から）
fn two_points(at: &dyn Fn(f64) -> f64, dom: &Domain, v: [f64; 6], d: f64, e: f64) -> Option<(f64, f64)> {
    let (lo, hi) = (dom.lo.max(v[0]), dom.hi.min(v[1]));
    let far = d * (1.0 - 1e-9);
    (0..=2000).map(|k| lo + (hi - lo) * f64::from(k) / 2000.0).map(|x| (x, x + far)).find(|(x, y)| dom.has(*x) && dom.has(*y) && (at(*x) - at(*y)).abs() >= e)
}

/// 外側の文字に値を入れた式
fn placed(e: &Expr, outer: &[Fixed]) -> Expr {
    if outer.is_empty() {
        return e.clone();
    }
    e.substitute(&|v| outer.iter().find(|f| f.name == v).map(|f| Expr::Num(f.v)))
}

/// 範囲の重なり。区間 1 つでなければ誤り
fn domain(row: &Row, ranges: &[SetE]) -> Result<Domain, String> {
    let mut out = Domain::LINE;
    for r in ranges {
        let ends = match r {
            SetE::Numbers('ℝ' | 'R') => continue,
            r => super::line_ends(r, row.params),
        };
        match ends.as_deref() {
            Some([(lo, hi)]) => out = out.and(Domain { lo: lo.0, hi: hi.0, lo_open: lo.2, hi_open: hi.2 }),
            _ => return Err("範囲が区間 1 つの文で使えます".into()),
        }
    }
    Ok(out)
}

/// 書きやすい数（1・2・5 の 10 の冪倍）に、下へ丸める
fn nice(v: f64) -> f64 {
    if !(v > 0.0) || !v.is_finite() {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    let k = [5.0, 2.0, 1.0].into_iter().find(|k| k * p <= v * (1.0 + 1e-9)).unwrap_or(1.0);
    if p < 1.0 { k / (1.0 / p).round() } else { k * p }
}
