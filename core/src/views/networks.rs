//! テンソルネットワークの行の、文と絵。読みと計算は [`crate::tensors::networks`]。
//!
//! - 頂点（丸）がテンソル、線が番号。外に出る番号は、片方だけつながる線。3 つ以上が共有する番号は、1 つの小さな点に集まる
//! - ▶ で、選んだ順のとおりに 1 手ずつまとめる: その手で足す番号の線が目立つ色になり、まとまったテンソルが帯で囲まれる。
//!   コマの文に、できるテンソルの形と、そこまでの掛け算の数を書く
//! - どの順を見せるかは設定 [`ORDER`]（行の下のボタンが書き換える）。ボタンと説明の数は、式の形だけで決まり、大きさのスライダーを動かしても変わらない

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use fieldnum::networks::{self as core, Plan, Step, Tree};

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::matrix::EMat;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::scene::{Act, Action, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::tensors::networks::{self as net, grouped, shown_name, size_words, Axis, Big, Facts, Pick, Proof, Reading, Shown, Size, Value, What};

/// 見せる順の設定の鍵
const ORDER: &str = "order";
/// 順ごとの費用の行の数（これより多い順は、掛け算の少ない方から）
const LISTED: usize = 5;

/// 自分で答える行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = net::shown(row.source).filter(|s| s.what != What::Button) else { return Ok(Shaped::No) };
    crate::exterior::mark(&s.uses);
    if s.what == What::Declared {
        return Ok(Shaped::Scene(declared(&s, row.params)));
    }
    let facts = s.facts(row.params)?;
    Story::new(&s, &facts, row).scene(row).map(Shaped::Scene)
}

/// 今までの答えのままの行に、図へ進むボタンを足す
pub fn button(row: &Row) -> Result<Shaped, String> {
    let Some(s) = net::shown(row.source).filter(|s| s.what == What::Button) else { return Ok(Shaped::No) };
    let mut scene = Scene::new("");
    scene.actions.push(Action { label: "縮約の順と図を見る".into(), what: Act::AddRows(vec![format!(r"\operatorname{{network}}\left({}\right)", latex(&s.reading))]) });
    Ok(Shaped::Over(scene))
}

/// 厳密値の欄: 外に出る番号が 2 つまでの、式だけの行は値を出す
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let s = net::shown(source).filter(|s| s.what != What::Button)?;
    let none = || Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into())));
    if s.what != What::Alone {
        return none();
    }
    let Some(v) = s.facts(params).ok().and_then(|f| f.value(&s.reading, params)) else { return none() };
    let Some(t) = as_term(&v) else { return none() };
    let mut rep = Report::new(Outcome::Found(t.clone()));
    rep.latex = to_latex(&t, &Style { decimal: v.decimal, input: false });
    rep.input_latex = to_latex(&t, &Style { decimal: v.decimal, input: true });
    rep.decimal = v.decimal;
    rep.rules = vec!["縮約: 足す番号について、成分の積を足す"];
    Some(rep)
}

/// 番号 2 つまでの値の式
fn as_term(v: &Value) -> Option<Term> {
    match v.shape.as_slice() {
        [] => v.items.first().cloned(),
        [_] => Some(Term::Tuple(v.items.clone())),
        [r, c] => Some(EMat { rows: *r, cols: *c, a: v.items.clone() }).map(|m| Term::Matrix(m.rows, m.cols, m.a)),
        _ => None,
    }
}

/// 形だけの宣言
fn declared(s: &Shown, params: &Params) -> Scene {
    let words: Vec<String> = s
        .declares
        .iter()
        .map(|(n, shape)| {
            crate::views::note_sliders(&shape.join(","), params);
            let what = if shape.len() == 2 { "行列" } else { "テンソル" };
            let sizes: Vec<String> = shape.iter().map(|t| net::size_text(t, params)).collect();
            // 軸の数と成分の数（大きさが文字なら、軸の数だけ）
            let count = sizes.iter().map(|t| t.replace(',', "").parse::<u128>().ok()).try_fold(1u128, |a, b| a.checked_mul(b?));
            let count = count.map_or(String::new(), |c| format!("、成分 {c} 個"));
            let about = if shape.len() > 2 { format!("（軸 {} 本{count}）", shape.len()) } else { String::new() };
            format!("{} は {} の{what}{about}", shown_name(n), sizes.join("×"))
        })
        .collect();
    let mut out = Scene::new(format!("{}（形だけ）", words.join("、")));
    out.note("成分は決めていません。形だけで分かること（縮約の順の費用など）に使います");
    out
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

/// 同じ名前が 2 つ以上あるときに付ける番号
fn circled(k: usize) -> String {
    char::from_u32(0x2460 + k as u32).filter(|_| k < 20).map_or_else(|| format!("[{}]", k + 1), String::from)
}

/// 上に書いた番号 $A^{(12)}$ の字
fn raised(label: &str) -> String {
    label.chars().map(|c| c.to_digit(10).map_or(c, |d| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][d as usize])).collect()
}

/// 行 1 つの、文と絵の材料
struct Story<'a> {
    s: &'a Shown,
    r: &'a Reading,
    f: &'a Facts,
    names: Vec<String>,
    picked: Pick,
    tree: Tree,
    proof: Proof,
}

impl<'a> Story<'a> {
    fn new(s: &'a Shown, f: &'a Facts, row: &Row) -> Story<'a> {
        let r = &s.reading;
        let plain: Vec<String> = r
            .tensors
            .iter()
            .map(|t| {
                let up = if t.label.is_empty() { String::new() } else { format!("⁽{}⁾", raised(&t.label)) };
                let name = format!("{}{up}", shown_name(&t.name));
                let name = match (t.inverse, t.turned || t.conj) {
                    (true, true) => format!("({name}⁻¹)"),
                    (true, false) => format!("{name}⁻¹"),
                    _ => name,
                };
                match (t.turned, t.conj) {
                    (true, true) => format!("{name}*"),
                    (true, false) => format!("{name}ᵀ"),
                    (false, true) => format!("conj({name})"),
                    _ => name,
                }
            })
            .collect();
        let names = plain
            .iter()
            .enumerate()
            .map(|(k, n)| if plain.iter().filter(|m| *m == n).count() > 1 { format!("{n}{}", circled(plain[..k].iter().filter(|m| *m == n).count())) } else { n.clone() })
            .collect();
        let usual = if r.written.is_some() { Pick::Written } else { Pick::Products };
        let wanted = [Pick::Products, Pick::Middle, Pick::Left, Pick::Written].into_iter().find(|p| row.settings.text(ORDER) == Some(p.key())).unwrap_or(usual);
        // 大きさが決まらず最小を選べないときは、左から
        let found = [wanted, usual, Pick::Left].into_iter().find_map(|p| f.order(p, r).map(|(t, proof)| (p, t, proof)));
        let (picked, tree, proof) = found.unwrap_or((Pick::Left, Tree::Leaf(0), Proof::Whole));
        Story { s, r, f, names, picked, tree, proof }
    }

    fn letter(&self, k: usize) -> String {
        shown_name(&self.r.letters[k].name)
    }

    fn letters(&self, list: &[usize]) -> String {
        list.iter().map(|k| self.letter(*k)).collect::<Vec<_>>().join(", ")
    }

    /// 積の文の中の、番号の大きさ（決まっていなければ $d_i$）
    fn size(&self, k: usize) -> String {
        match &self.f.sizes[k] {
            Size::Unknown => format!("d_{}", self.letter(k)),
            s => size_words(s),
        }
    }

    fn product(&self, list: &[usize]) -> String {
        if list.is_empty() { "1".into() } else { list.iter().map(|k| self.size(*k)).collect::<Vec<_>>().join("·") }
    }

    /// まとめる順の文 `(AB)C`（どちらを先に計算するかは書かず、番号の若いテンソルを左に）
    fn order_text(&self, t: &Tree) -> String {
        match &t.sorted() {
            Tree::Leaf(k) => self.names[*k].clone(),
            Tree::Join(a, b) => [a, b].map(|x| if matches!(**x, Tree::Leaf(_)) { self.order_text(x) } else { format!("({})", self.order_text(x)) }).concat(),
        }
    }

    fn group(&self, set: &[usize]) -> String {
        set.iter().map(|k| self.names[*k].as_str()).collect()
    }

    /// できるテンソルの形
    fn result(&self, list: &[usize]) -> String {
        if list.is_empty() {
            return "数 1 つ".into();
        }
        let sizes = list.iter().map(|k| self.size(*k)).collect::<Vec<_>>().join("×");
        if self.r.matrix { sizes } else { format!("{sizes}（番号 {}）", self.letters(list)) }
    }

    /// 順の費用の文
    fn cost(&self, t: &Tree) -> String {
        if let Some(p) = self.f.plan(t) {
            let middle = p.largest.as_ref().map_or(String::new(), |m| format!("、途中の最大 {} 個", grouped(&m.0)));
            return format!("掛け算 {} 回{middle}、同時に持つ数 {} 個", grouped(&p.products.0), grouped(&p.held.0));
        }
        let steps = self.f.shape.plan(t).steps;
        let each: Vec<String> = steps.iter().map(|s| self.product(&union(s))).collect();
        let middle: Vec<String> = steps[..steps.len().saturating_sub(1)].iter().map(|s| self.product(&s.result)).collect();
        format!("掛け算 {} 回{}", each.join(" + "), if middle.is_empty() { String::new() } else { format!("、途中の成分 {} 個", middle.join("、")) })
    }

    fn kind(&self) -> String {
        let summed: Vec<usize> = (0..self.r.letters.len()).filter(|k| self.r.letters[*k].summed).collect();
        let n = self.r.tensors.len();
        let head = if self.s.what == What::Orders { "縮約の順" } else { "テンソルネットワーク" };
        if self.r.matrix {
            let end = if self.r.open.is_empty() { "値は数 1 つ".into() } else { format!("答えは {}", self.answer_shape()) };
            return format!("{head}: 行列 {n} 個の積、{end}");
        }
        let sum = if summed.is_empty() { "足す番号なし".into() } else { format!("足す番号 {}", self.letters(&summed)) };
        let open = if self.r.open.is_empty() { "外に出る番号なし（値は数 1 つ）".into() } else { format!("外に出る番号 {}", self.letters(&self.r.open)) };
        format!("{head}: テンソル {n} 個、{sum}、{open}")
    }

    fn answer_shape(&self) -> String {
        match self.r.open.as_slice() {
            [k] => format!("成分 {} 個のベクトル", self.size(*k)),
            list => format!("{} の行列", list.iter().map(|k| self.size(*k)).collect::<Vec<_>>().join("×")),
        }
    }

    /// 大きさの文
    fn sizes(&self) -> String {
        let list: Vec<String> = (0..self.r.letters.len()).filter(|k| self.f.sizes[*k] != Size::Unknown).map(|k| format!("{} = {}", self.letter(k), size_words(&self.f.sizes[k]))).collect();
        let lost: Vec<usize> = (0..self.r.letters.len()).filter(|k| self.f.sizes[*k] == Size::Unknown).collect();
        let mut out = if list.is_empty() { String::new() } else { format!("番号の大きさ: {}", list.join("、")) };
        if !lost.is_empty() {
            let who = self.r.tensors.iter().position(|t| t.axes.iter().any(|a| matches!(a, Axis::Letter(k) if lost.contains(k)))).unwrap_or(0);
            let t = &self.r.tensors[who];
            let form = vec!["3"; t.axes.len()].join("×");
            let gap = if out.is_empty() { "" } else { "。" };
            out += &format!("{gap}番号 {} の大きさが決まっていません。{} ∈ ℝ^({form}) のような形の行か、Σ の範囲を足すと、回数を数で出します", self.letters(&lost), shown_name(&t.name));
        } else if self.f.net.is_none() {
            out += "。文字の値を決めると、回数を数で出します";
        }
        if self.r.matrix {
            out += "（番号は、左から順に付けました）";
        }
        out
    }

    /// いちばん少ない順の文
    fn least(&self) -> String {
        let (Some((a, proof)), Some((b, _))) = (self.f.order(Pick::Products, self.r), self.f.order(Pick::Middle, self.r)) else {
            return "大きさが数で決まらないので、どの順が最小かは決められません".into();
        };
        let (Some(p), Some(q)) = (self.f.plan(&a), self.f.plan(&b)) else { return String::new() };
        let (times, middle) = (|p: &Plan<Big>| grouped(&p.products.0), |p: &Plan<Big>| p.largest.as_ref().map_or("0".into(), |m| grouped(&m.0)));
        match proof {
            Proof::Whole if p.largest == q.largest => format!("掛け算が最小の順は {}（{} 回）。途中の最大 {} 個も、いちばん小さい（全部の順を調べた）", self.order_text(&a), times(&p), middle(&p)),
            Proof::Whole => format!(
                "掛け算が最小の順は {}（{} 回、途中 {} 個）、途中が最小の順は {}（{} 回、途中 {} 個）で、2 つは違います（全部の順を調べた）",
                self.order_text(&a), times(&p), middle(&p), self.order_text(&b), times(&q), middle(&q)
            ),
            Proof::Brackets => format!("括弧の付け方の中で掛け算が最小の順: {} 回（途中の最大 {} 個）。並びを変える順は調べていません", times(&p), middle(&p)),
            Proof::Guess => format!("掛け算の少ない順の候補: {} 回（途中の最大 {} 個）。テンソルが {} 個を超えるので、最小とは言えません", times(&p), middle(&p), core::EXACT),
        }
    }

    /// 順ごとの費用
    fn table(&self, out: &mut Scene) {
        let n = self.f.count();
        if !(3..=core::LISTED).contains(&n) {
            return;
        }
        let mut all: Vec<(Tree, Option<Plan<Big>>)> = core::trees(n, false)
            .into_iter()
            .map(|t| {
                let t = self.f.eased(&t);
                let p = self.f.plan(&t);
                (t, p)
            })
            .collect();
        // 並びを変えない括弧の付け方を先に
        let brackets = core::trees(n, true);
        all.sort_by_key(|(t, p)| (p.as_ref().map(|p| p.products.clone()), !brackets.contains(&t.sorted())));
        let more = all.len() > LISTED;
        if more {
            out.note(format!("順は全部で {} 通り。掛け算の少ない方から {LISTED} 通り:", all.len()));
        }
        for (k, (t, _)) in all.iter().take(LISTED).enumerate() {
            out.note(format!("{} {}: {}", circled(k), self.order_text(t), self.cost(t)));
        }
    }

    fn value(&self, v: &Value) -> String {
        let style = Style { decimal: v.decimal, input: false };
        let word = |t: &Term| match crate::exact::plain::text(t).filter(|_| !v.decimal) {
            Some(w) => w,
            None => super::forms::words(&to_latex(t, &style)).replace('-', "−"),
        };
        let list = |v: &[Term]| v.iter().map(word).collect::<Vec<_>>().join(", ");
        let text = match v.shape.as_slice() {
            [] => word(&v.items[0]),
            [_] if v.items.len() <= 12 => format!("({})", list(&v.items)),
            [_, c] if v.items.len() <= 16 => format!("({})", v.items.chunks(*c).map(list).collect::<Vec<_>>().join("; ")),
            s if v.items.len() <= 16 => format!("成分（番号 {} の、後ろから速く動く順）{}", self.letters(&self.r.open[..s.len()]), list(&v.items)),
            s => format!("{} の成分 {} 個", s.iter().map(ToString::to_string).collect::<Vec<_>>().join("×"), v.items.len()),
        };
        match v.checked {
            Some(n) => format!("値: {text}。まとめる順 {n} 通りの全部で計算して、同じ値でした"),
            None => format!("値: {text}"),
        }
    }

    fn scene(&self, row: &Row) -> Result<Scene, String> {
        let mut out = Scene::new(self.kind());
        let n = self.f.count();
        out.note(self.sizes());
        if n > 1 {
            let how = match (self.picked, self.proof) {
                (Pick::Products, Proof::Whole) => "掛け算が最小の順",
                (Pick::Products | Pick::Middle, Proof::Brackets) => "括弧の付け方の中で最小の順",
                (Pick::Products | Pick::Middle, Proof::Guess) => "候補の順",
                (Pick::Middle, _) => "途中が最小の順",
                (Pick::Left, _) => "左から順に",
                (Pick::Written, _) => "式の括弧のとおり",
            };
            // 長い順は、▶ の文で 1 手ずつ読む
            let order = if n <= 8 { format!(" {}", self.order_text(&self.tree)) } else { String::new() };
            out.note(format!("▶ で 1 手ずつまとめます（{how}{order}）: {}", self.cost(&self.tree)));
        }
        if n > 2 {
            out.note(self.least());
        }
        if self.s.what == What::Orders {
            self.table(&mut out);
        }
        if !self.r.merged.is_empty() {
            let list: Vec<String> = self.r.merged.iter().map(|m| m.iter().map(|n| shown_name(n)).collect::<Vec<_>>().join(", ")).collect();
            out.note(format!("δ は、番号 {} を 1 つの点にまとめたもの。掛け算の数には入れません", list.join("、番号 ")));
        }
        if self.r.implied {
            out.note("Σ が無いので、2 度出る番号を足します（縮約の約束）");
        }
        let hubs: Vec<usize> = (0..self.r.letters.len()).filter(|k| self.ends(*k) > 2).collect();
        if !hubs.is_empty() && !self.r.matrix {
            out.note(format!("番号 {} は 3 つ以上の所で使うので、1 つの点に集まる線で描きます", self.letters(&hubs)));
        }
        if !self.r.coefficients.is_empty() {
            out.note("前に掛けた数は、掛け算の数に入れません");
        }
        match self.f.value(self.r, row.params) {
            Some(v) => out.note(self.value(&v)),
            None if self.f.missing.is_empty() => out.note("値は、成分が多いか式のまま計算できないので、ここでは出しません"),
            None => out.note(format!("値は出せません（{} の成分が決まっていません）", self.f.missing.join("、"))),
        }
        if n > 2 {
            let mut buttons = vec![(Pick::Products, "掛け算が最小の順"), (Pick::Middle, "途中が最小の順"), (Pick::Left, "左から順")];
            if self.r.written.is_some() {
                buttons.push((Pick::Written, "式の括弧の順"));
            }
            out.actions.extend(buttons.into_iter().map(|(p, label)| Action { label: label.into(), what: Act::Set(ORDER.into(), p.key().into()) }));
        }
        if row.draw {
            Figure::new(self).draw(self, row, &mut out);
        }
        Ok(out)
    }

    /// 番号の端の数（テンソルの軸の数と、外に出る線）
    fn ends(&self, k: usize) -> usize {
        self.f.shape.axes.iter().flatten().filter(|i| **i == k).count() + usize::from(self.r.open.contains(&k))
    }

    /// 1 手の文
    fn step_text(&self, k: usize, step: &Step<u128>, plan: Option<&Plan<Big>>) -> String {
        let (a, b) = (self.group(&step.left), self.group(&step.right));
        let (x, y) = (self.f.shape.kept(&step.left), self.f.shape.kept(&step.right));
        let common: Vec<usize> = x.iter().filter(|i| y.contains(i)).copied().collect();
        let how = if !step.closed.is_empty() {
            format!("番号 {} について足す", self.letters(&step.closed))
        } else if common.is_empty() {
            "共通の番号が無いので、成分どうしを全部掛ける".into()
        } else {
            format!("番号 {} はほかでも使うので、そろえて掛けるだけでまだ足さない", self.letters(&common))
        };
        let cost = match plan {
            Some(p) => format!("掛け算 {} 回、ここまで {} 回", grouped(&p.steps[k].products.0), grouped(&p.steps[k].total.0)),
            None => format!("掛け算 {} 回", self.product(&union(step))),
        };
        format!("{} 手目: {a} と {b} をまとめる。{how} → {}。{cost}", k + 1, self.result(&step.result))
    }
}

/// 1 手で動く番号の全部
fn union(s: &Step<u128>) -> Vec<usize> {
    let mut out = s.result.clone();
    out.extend(s.closed.iter().filter(|k| !s.result.contains(k)));
    out.sort_unstable();
    out
}

// ---------------------------------------------------------------------------
// 式の LaTeX
// ---------------------------------------------------------------------------

fn name_latex(name: &str) -> String {
    let (base, primes) = name.split_at(name.find('\'').unwrap_or(name.len()));
    let (head, digits) = crate::expand::split_subscript(base).unwrap_or((base, ""));
    let head = match head.strip_prefix("vec_") {
        Some(b) => format!(r"\mathbf{{{b}}}"),
        None if head.chars().count() > 1 && head.chars().all(|c| c.is_ascii_alphabetic()) => format!(r"\{head} "),
        None => head.to_string(),
    };
    let sub = if digits.is_empty() { String::new() } else { format!("_{{{digits}}}") };
    format!("{}{sub}{primes}", head.trim_end())
}

/// 読んだ式の LaTeX（括弧の順も残す）
fn latex(r: &Reading) -> String {
    fn body(r: &Reading, t: &Tree) -> String {
        match t {
            Tree::Leaf(k) => {
                let t = &r.tensors[*k];
                let mut s = name_latex(&t.name);
                if t.inverse {
                    s += "^{-1}";
                    if !r.matrix || t.turned {
                        s = format!(r"\left({s}\right)");
                    }
                }
                if !t.label.is_empty() {
                    s += &format!("^{{({})}}", t.label);
                }
                if r.matrix {
                    return match (t.turned, t.conj) {
                        (true, true) => s + "^{*}",
                        (true, false) => s + "^{T}",
                        (false, true) => format!(r"\overline{{{s}}}"),
                        _ => s,
                    };
                }
                let wide = t.axes.iter().any(|a| matches!(a, Axis::Fixed(v) if *v > 9));
                let list: Vec<String> = t.axes.iter().map(|a| match a {
                    Axis::Letter(k) => name_latex(&r.letters[*k].name),
                    Axis::Fixed(v) => v.to_string(),
                }).collect();
                let s = format!("{s}_{{{}}}", list.join(if wide { "," } else { " " }));
                if t.conj { format!(r"\overline{{{s}}}") } else { s }
            }
            Tree::Join(a, b) => [a, b].map(|x| if matches!(**x, Tree::Leaf(_)) { body(r, x) } else { format!(r"\left({}\right)", body(r, x)) }).concat(),
        }
    }
    let product = match &r.written {
        Some(t) => body(r, t),
        None => (0..r.tensors.len()).map(|k| body(r, &Tree::Leaf(k))).collect(),
    };
    if r.matrix {
        return if r.open.is_empty() { format!(r"\operatorname{{tr}}\left({product}\right)") } else { product };
    }
    let mut out = String::new();
    let mut plain = Vec::new();
    for l in r.letters.iter().filter(|l| l.summed) {
        match &l.range {
            Some((a, b)) if [a, b].iter().all(|t| t.chars().all(|c| c.is_ascii_alphanumeric())) => out += &format!(r"\sum_{{{}={a}}}^{{{b}}}", name_latex(&l.name)),
            _ => plain.push(name_latex(&l.name)),
        }
    }
    if !plain.is_empty() {
        out += &format!(r"\sum_{{{}}}", plain.join(","));
    }
    out + &product
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

type V = [f64; 2];

/// 図の 1 本の線
struct Line {
    letter: usize,
    path: Vec<V>,
}

/// 置き場所の決まった図
struct Figure {
    /// テンソルの真ん中
    at: Vec<V>,
    lines: Vec<Line>,
    /// 共有の点・片方だけの足す番号の端
    dots: Vec<V>,
    /// 番号の札の場所
    tags: Vec<(usize, V)>,
}

/// 曲線を描く点の数
const CURVE: usize = 12;
/// 丸の半径（線の長さ 1 に対して）
const DISC: f64 = 0.2;
/// 外に出る線の長さ
const LEG: f64 = 0.55;

fn polar(o: V, r: f64, t: f64) -> V {
    [o[0] + r * t.cos(), o[1] + r * t.sin()]
}

/// 点と線分の近さ
fn distance(p: V, a: V, b: V) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0);
    (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
}

/// a から b への曲線（`bow` だけ横にふくらむ）
fn arc(a: V, b: V, bow: f64) -> Vec<V> {
    let d = [b[0] - a[0], b[1] - a[1]];
    (0..=CURVE)
        .map(|k| {
            let t = k as f64 / CURVE as f64;
            let h = 4.0 * t * (1.0 - t) * bow;
            [a[0] + t * d[0] - h * d[1], a[1] + t * d[1] + h * d[0]]
        })
        .collect()
}

/// ほかの点 `others` に重ならない、いちばんまっすぐな曲線
fn route(a: V, b: V, first: f64, others: &[V]) -> Vec<V> {
    let clear = |bow: f64| {
        let path = arc(a, b, bow);
        others.iter().map(|p| path.windows(2).map(|w| distance(*p, w[0], w[1])).fold(f64::MAX, f64::min)).fold(f64::MAX, f64::min)
    };
    let bows = [0.0, 0.25, -0.25, 0.45, -0.45, 0.7, -0.7];
    let bow = bows.into_iter().map(|b| b + first).find(|b| clear(*b) > 1.5 * DISC);
    arc(a, b, bow.unwrap_or(first))
}

/// もう出ている向き `used` の、いちばん広いすき間の真ん中（同じ広さなら下に近いほう）
fn free_direction(used: &[f64]) -> f64 {
    if used.is_empty() {
        return -FRAC_PI_2;
    }
    let mut u: Vec<f64> = used.iter().map(|t| t.rem_euclid(TAU)).collect();
    u.sort_by(f64::total_cmp);
    let below = |t: f64| (t.rem_euclid(TAU) - 1.5 * PI).abs();
    let gaps: Vec<(f64, f64)> = (0..u.len())
        .map(|k| {
            let next = if k + 1 < u.len() { u[k + 1] } else { u[0] + TAU };
            (next - u[k], (next + u[k]) / 2.0)
        })
        .collect();
    let widest = gaps.iter().map(|g| g.0).fold(0.0, f64::max);
    gaps.into_iter().filter(|g| g.0 > widest - 1e-3).map(|g| g.1).min_by(|a, b| below(*a).total_cmp(&below(*b))).unwrap_or(-FRAC_PI_2)
}

impl Figure {
    fn new(st: &Story) -> Figure {
        let net = &st.f.shape;
        let n = net.axes.len();
        // 番号ごとの、つながるテンソル（同じテンソルの 2 つの軸なら 2 度）
        let on: Vec<Vec<usize>> = (0..st.r.letters.len()).map(|k| net.axes.iter().enumerate().flat_map(|(t, a)| a.iter().filter(move |i| **i == k).map(move |_| t)).collect()).collect();
        let hubs: Vec<usize> = (0..on.len()).filter(|k| st.ends(*k) > 2).collect();
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for (k, list) in on.iter().enumerate() {
            if let Some(h) = hubs.iter().position(|x| *x == k) {
                edges.extend(list.iter().map(|t| (*t, n + h)));
            } else if let [a, b] = list[..] {
                edges.push((a, b));
            }
        }
        let spots = core::spots(n + hubs.len(), &edges);
        let at = spots[..n].to_vec();
        let mut used: Vec<Vec<f64>> = vec![Vec::new(); spots.len()];
        let mut fig = Figure { at, lines: Vec::new(), dots: spots[n..].to_vec(), tags: Vec::new() };
        // 同じ 2 点をつなぐ線は、間をあけてふくらませる
        let mut join = |fig: &mut Figure, k: usize, a: usize, b: usize, nth: usize, many: usize| {
            let (p, q) = (spots[a], spots[b]);
            let others: Vec<V> = (0..spots.len()).filter(|v| *v != a && *v != b).map(|v| spots[v]).collect();
            let path = route(p, q, (nth as f64 - (many as f64 - 1.0) / 2.0) * 0.35, &others);
            let lean = |v: V, w: V| (w[1] - v[1]).atan2(w[0] - v[0]);
            used[a].push(lean(path[0], path[1]));
            used[b].push(lean(path[CURVE], path[CURVE - 1]));
            let (m, d) = (path[CURVE / 2], [q[0] - p[0], q[1] - p[1]]);
            let l = d[0].hypot(d[1]).max(1e-9);
            // 札は線の上側（たての線なら右）
            let side = if d[0] < -1e-6 || d[0].abs() <= 1e-6 && d[1] > 0.0 { -1.0 } else { 1.0 };
            fig.tags.push((k, [m[0] - side * d[1] / l * 0.14, m[1] + side * d[0] / l * 0.14]));
            fig.lines.push(Line { letter: k, path });
        };
        let same = |a: usize, b: usize| -> Vec<usize> { (0..on.len()).filter(|k| !hubs.contains(k) && (on[*k] == [a, b] || on[*k] == [b, a])).collect() };
        for (k, list) in on.iter().enumerate() {
            if let Some(h) = hubs.iter().position(|x| *x == k) {
                for (j, t) in list.iter().enumerate() {
                    let many = list.iter().filter(|x| *x == t).count();
                    join(&mut fig, k, *t, n + h, list[..j].iter().filter(|x| *x == t).count(), many);
                    fig.tags.pop();
                }
            } else if let [a, b] = list[..] {
                if a != b {
                    let list = same(a, b);
                    join(&mut fig, k, a.min(b), a.max(b), list.iter().position(|x| *x == k).unwrap_or(0), list.len());
                }
            }
        }
        // 同じテンソルの 2 つの軸をつなぐ輪・外に出る線・片方だけの足す番号
        for (k, list) in on.iter().enumerate() {
            let open = st.r.open.contains(&k);
            let hub = hubs.iter().position(|x| *x == k);
            let node = hub.map_or_else(|| list.first().copied(), |h| Some(n + h));
            let Some(v) = node else { continue };
            if hub.is_none() && matches!(list[..], [a, b] if a == b) {
                let t = free_direction(&used[v]);
                used[v].extend([t - 0.6, t + 0.6]);
                let o = polar(spots[v], 0.38, t);
                let path = (0..=CURVE).map(|j| polar(o, 0.38, t + PI + TAU * j as f64 / CURVE as f64)).collect();
                fig.tags.push((k, polar(spots[v], 0.9, t)));
                fig.lines.push(Line { letter: k, path });
            } else if open || hub.is_none() && list.len() == 1 {
                let t = free_direction(&used[v]);
                used[v].push(t);
                let end = polar(spots[v], LEG, t);
                fig.lines.push(Line { letter: k, path: arc(spots[v], end, 0.0) });
                fig.tags.push((k, polar(spots[v], LEG + 0.16, t)));
                if !open {
                    fig.dots.push(end);
                }
            }
            if let Some(h) = hub.filter(|_| !open) {
                let t = free_direction(&used[n + h]);
                fig.tags.push((k, polar(spots[n + h], 0.2, t)));
            }
        }
        // 線は丸の縁から
        for l in &mut fig.lines {
            for t in &on[l.letter] {
                trimmed(&mut l.path, spots[*t], DISC);
                l.path.reverse();
                trimmed(&mut l.path, spots[*t], DISC);
                l.path.reverse();
            }
        }
        fig
    }

    fn draw(mut self, st: &Story, row: &Row, out: &mut Scene) {
        // 第 1 象限の 0〜10 に収める
        let points = || self.lines.iter().flat_map(|l| &l.path).chain(&self.at).chain(self.tags.iter().map(|t| &t.1));
        let range = |k: usize| (points().map(|p| p[k]).fold(f64::MAX, f64::min), points().map(|p| p[k]).fold(f64::MIN, f64::max));
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        let scale = (8.4 / (x1 - x0).max(1e-9)).min(8.0 / (y1 - y0).max(1e-9)).min(2.6);
        let low = 5.0 - (y1 - y0) * scale / 2.0;
        let place = |p: V| row.place(&[0.8 + (p[0] - x0) * scale, low + (p[1] - y0) * scale]);
        let steps = st.f.shape.plan(&st.tree).steps;
        let plan = st.f.plan(&st.tree);
        let frames = steps.len() + 1;
        // 番号ごとの、足す手（足さなければ None）。1 つのテンソルの中だけで足す番号は、そのテンソルを使う手
        let closing: Vec<Option<usize>> = (0..st.r.letters.len())
            .map(|k| {
                let by = |s: &Step<u128>| s.closed.contains(&k) || s.left.iter().chain(&s.right).any(|t| st.f.shape.axes[*t].contains(&k));
                st.r.letters[k].summed.then(|| steps.iter().position(|s| s.closed.contains(&k)).or_else(|| steps.iter().position(by)).map(|s| s + 1)).flatten()
            })
            .collect();
        // 帯: まとめる 2 つの、いちばん近いテンソルどうし
        let links: Vec<Vec<V>> = steps
            .iter()
            .map(|s| {
                let far = |a: usize, b: usize| (self.at[a][0] - self.at[b][0]).hypot(self.at[a][1] - self.at[b][1]);
                let pair = s.left.iter().flat_map(|a| s.right.iter().map(move |b| (*a, *b))).min_by(|x, y| far(x.0, x.1).total_cmp(&far(y.0, y.1))).unwrap_or((0, 0));
                let others: Vec<V> = (0..self.at.len()).filter(|v| *v != pair.0 && *v != pair.1).map(|v| self.at[v]).collect();
                route(self.at[pair.0], self.at[pair.1], 0.0, &others)
            })
            .collect();
        let lines = std::mem::take(&mut self.lines);
        let hidden = |points: Vec<P3>| -> Vec<P3> { points.iter().map(|p| if p[0].is_nan() { *p } else { points[0] }).collect() };
        // コマごとの帯: k 手目までの帯は見せ、残りは 1 点につぶす
        let band = |from: usize, to: usize| -> Vec<P3> {
            links
                .iter()
                .enumerate()
                .flat_map(|(k, l)| {
                    let shape: Vec<P3> = capsule(l, 1.55 * DISC).into_iter().map(place).collect();
                    if (from..to).contains(&k) { shape } else { hidden(shape) }
                })
                .collect()
        };
        let wire = |on: &dyn Fn(Option<usize>) -> bool| -> Vec<P3> {
            lines
                .iter()
                .flat_map(|l| {
                    let shape: Vec<P3> = l.path.iter().map(|p| place(*p)).chain([BREAK]).collect();
                    if on(closing[l.letter]) { shape } else { hidden(shape) }
                })
                .collect()
        };
        let flat = |v: Vec<P3>| v.into_iter().flatten().collect::<Vec<f64>>();
        let mut tracks = Vec::new();
        if !steps.is_empty() {
            for (name, role, tone, now) in [("まとまったテンソル", Role::Aux, 1, false), ("この手でまとめる所", Role::Aux, 2, true)] {
                let at = |f: usize| if now { band(f.saturating_sub(1), f) } else { band(0, f.saturating_sub(1)) };
                let layer = out.fill(Layer::new(role, &at(0)).tone(tone).named(name));
                tracks.push(Track { target: Target::Fills(layer), part: Part::All, data: flat((0..frames).flat_map(at).collect()) });
            }
        }
        let discs: Vec<P3> = self.at.iter().flat_map(|p| capsule(&[*p], DISC)).map(place).collect();
        out.fill(Layer::new(Role::Main, &discs));
        type Seen = fn(Option<usize>, usize) -> bool;
        let wires: [(&str, Role, Seen); 3] = [
            ("もう足した番号", Role::Faint, |c, f| c.is_some_and(|c| c < f)),
            ("番号", Role::Main, |c, f| c.is_none_or(|c| c > f)),
            ("この手で足す番号", Role::Result, |c, f| c.is_some_and(|c| c == f)),
        ];
        for (name, role, seen) in wires {
            if steps.is_empty() && role != Role::Main {
                continue;
            }
            let layer = Layer::new(role, &wire(&|c| seen(c, 0)));
            let layer = out.line(if role == Role::Main { layer } else { layer.named(name) });
            if !steps.is_empty() {
                tracks.push(Track { target: Target::Lines(layer), part: Part::All, data: flat((0..frames).flat_map(|f| wire(&|c| seen(c, f))).collect()) });
            }
        }
        if !self.dots.is_empty() {
            let dots: Vec<P3> = self.dots.iter().map(|p| place(*p)).collect();
            out.point(Layer::new(Role::Main, &dots));
        }
        for (p, name) in self.at.iter().zip(&st.names) {
            out.labels.push(Label { at: place(*p), text: name.clone(), role: Role::Main });
        }
        for (k, p) in &self.tags {
            let size = match &st.f.sizes[*k] {
                Size::Unknown => String::new(),
                s => size_words(s),
            };
            let text = if size.is_empty() { st.letter(*k) } else { format!("{} = {size}", st.letter(*k)) };
            out.labels.push(Label { at: place(*p), text, role: Role::Aux });
        }
        if steps.is_empty() {
            return;
        }
        let times: Vec<f64> = (0..frames).map(|k| k as f64).collect();
        let mut texts = vec![format!("まとめる前: テンソル {} 個", self.at.len())];
        texts.extend(steps.iter().enumerate().map(|(k, s)| st.step_text(k, s, plan.as_ref())));
        if let Some(p) = &plan {
            let total = |b: &Big| b.0.to_f64().value();
            let ys = std::iter::once(0.0).chain(p.steps.iter().map(|s| total(&s.total))).collect();
            out.graphs.push(MiniSeries { title: "ここまでの掛け算".into(), xs: times.clone(), series: vec![Series { name: "回".into(), ys }], log: [false; 2], follow: Follow::Frames });
        }
        out.frames = Some(Frames { name: "手".into(), times, at: 0, tracks, texts });
    }
}

/// 折れ線を太らせた帯の三角形（両端は丸い。三角形どうしは重ならない）。点 1 つなら円
fn capsule(path: &[V], r: f64) -> Vec<V> {
    /// 半円を分ける数
    const ROUND: usize = 16;
    let mut out = Vec::new();
    // 点 p のまわりの、向き from から半周
    let half = |out: &mut Vec<V>, p: V, from: f64| {
        for k in 0..ROUND {
            let t = |k: usize| from + PI * k as f64 / ROUND as f64;
            out.extend([p, polar(p, r, t(k)), polar(p, r, t(k + 1))]);
        }
    };
    let lean = |a: V, b: V| (b[1] - a[1]).atan2(b[0] - a[0]);
    let [first, .., last] = path else {
        if let [p] = path {
            half(&mut out, *p, 0.0);
            half(&mut out, *p, PI);
        }
        return out;
    };
    // 頂点ごとの、両側へのずれ（前後の向きの真ん中）
    let sides: Vec<[V; 2]> = (0..path.len())
        .map(|k| {
            let t = lean(path[k.saturating_sub(1)], path[(k + 1).min(path.len() - 1)]);
            [polar(path[k], r, t + FRAC_PI_2), polar(path[k], r, t - FRAC_PI_2)]
        })
        .collect();
    for w in sides.windows(2) {
        out.extend([w[0][0], w[0][1], w[1][1], w[0][0], w[1][1], w[1][0]]);
    }
    half(&mut out, *first, lean(path[0], path[1]) + FRAC_PI_2);
    half(&mut out, *last, lean(path[path.len() - 2], *last) - FRAC_PI_2);
    out
}

/// 丸 `o`（半径 r）の中に入っている始まりを、縁まで縮めた曲線（点の数は変えない）
fn trimmed(path: &mut [V], o: V, r: f64) {
    let far = |p: V| (p[0] - o[0]).hypot(p[1] - o[1]);
    let Some(k) = path.iter().position(|p| far(*p) > r) else { return };
    if k == 0 {
        return;
    }
    let (a, b) = (path[k - 1], path[k]);
    let t = ((r - far(a)) / (far(b) - far(a)).max(1e-9)).clamp(0.0, 1.0);
    let edge = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    path[..k].fill(edge);
}
