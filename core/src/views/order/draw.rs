//! ハッセ図の絵（文書 32 の BA5）。点の並べ方は、関係のハッセ図と同じ `diagram.rs`（文書 13 の FN2）
//!
//! - 点の場所は、台と順序だけで決まる（表示範囲・選んだ元・⚙ では動かない）。段の間が 1
//! - 色だけで分けない: 選んだ集まりの元は ●、ほかは ○。答えの元は、名前の後ろに何の答えかを書く

use std::cell::RefCell;
use std::collections::BTreeMap;

use fieldnum::finite_algebra::Finite;
use fieldnum::poset::{atoms, below, complements, not_distributive, not_modular, Order, Triples};

use crate::algebra::Algebra;
use crate::scene::{Act, Action, Arrow, Label, Layer, Role, Scene, BREAK, P3};
use crate::views::Row;

/// 名前を全部書く元の数（これより多ければ、光らせた元だけ）
const NAMED: usize = 90;
/// 文に並べる元の数
const LISTED: usize = 12;

type Places = Vec<[f64; 2]>;

thread_local! {
    /// 並べた点（鍵は、段と線）
    static PLACED: RefCell<Vec<(String, Places)>> = const { RefCell::new(Vec::new()) };
}

/// 点の場所: 下がいちばん小さい元。段の間が 1、段の中の間は名前の長さで決める
fn places(order: &Order, covers: &[(usize, usize)], widest_name: usize) -> Places {
    let key = crate::timing::digest(&[&order.n, &covers, &widest_name]);
    if let Some(p) = PLACED.with(|p| p.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return p;
    }
    let levels = order.levels();
    let tiers = levels.iter().max().map_or(1, |l| l + 1);
    let widest = (0..tiers).map(|l| levels.iter().filter(|x| **x == l).count()).max().unwrap_or(1);
    let gap = 1.0 + 0.07 * widest_name.saturating_sub(3).min(16) as f64;
    // `hasse_room` は枠の 0.72 倍・0.6 倍を使う
    let (w, h) = ((widest.max(2) - 1) as f64 * gap / 0.72, (tiers.max(2) - 1) as f64 / 0.6);
    let frame = [-w / 2.0, w / 2.0, -h / 2.0, h / 2.0];
    let mut at = crate::diagram::hasse_places_by(order.n, covers, &levels, frame, if order.n > 200 { 0 } else { 4 });
    let low = at.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
    at.iter_mut().for_each(|p| p[1] -= low);
    PLACED.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() >= 16 {
            p.remove(0);
        }
        p.push((key, at.clone()));
    });
    at
}

struct Picture<'a> {
    row: &'a Row<'a>,
    a: &'a Algebra,
    order: &'a Order,
    covers: Vec<(usize, usize)>,
    at: Vec<P3>,
    s: Scene,
    /// 光らせる元（None なら全部が ●）
    lit: Option<Vec<usize>>,
    /// 目立つ色の元
    top: Vec<usize>,
    /// 元の名前の後ろに書く字
    marks: BTreeMap<usize, Vec<String>>,
}

/// ハッセ図。`set` は光らせる元の集まり（`hasse(K,S)`）
pub(super) fn figure(row: &Row, a: &Algebra, order: &Order, set: Option<&[usize]>) -> Result<Scene, String> {
    let n = order.n;
    if n == 0 {
        return Err(format!("{} の台に元がありません", a.name));
    }
    let covers = order.covers();
    let name = (0..n as u32).map(|k| a.text(k).chars().count()).max().unwrap_or(1);
    let at = places(order, &covers, name).into_iter().map(|p| if row.flat { row.place(&[p[0], p[1], 0.0]) } else { row.place(&[p[0], 0.0, p[1]]) }).collect();
    let mut p = Picture { row, a, order, covers, at, s: Scene::default(), lit: None, top: Vec::new(), marks: BTreeMap::new() };
    let mut picks = false;
    match (set, &a.finite, row.settings.text("ordershow").unwrap_or("")) {
        (Some(set), ..) => p.set(set),
        (None, Some(f), "path") => {
            picks = true;
            p.paths(f);
        }
        (None, Some(f), "imp") => {
            picks = true;
            p.implication(f);
        }
        (None, Some(f), "comp") => {
            picks = true;
            p.complement(f);
        }
        (None, Some(f), "neg") => p.double_negation(f),
        (None, Some(f), "dist") => p.triple(f, true),
        (None, Some(f), "mod") => p.triple(f, false),
        (None, Some(f), _) => p.summary(f),
        _ => p.s.note("下から上へ、大きい元。間に元の無い組だけを線で結びます"),
    }
    Ok(p.finish(picks))
}

impl Picture<'_> {
    fn text(&self, k: usize) -> String {
        self.a.text(k as u32)
    }

    fn list(&self, v: &[usize]) -> String {
        let shown = v.iter().take(LISTED).map(|k| self.text(*k)).collect::<Vec<_>>().join(", ");
        if v.len() > LISTED { format!("{shown}, …（{} 個）", v.len()) } else { shown }
    }

    fn mark(&mut self, k: usize, text: impl Into<String>) {
        self.marks.entry(k).or_default().push(text.into());
    }

    /// 選んだ 2 つの元。選んでいなければ、比べられない組か、`prefer` の組
    fn chosen(&self, prefer: Option<(usize, usize)>) -> (usize, usize) {
        let n = self.order.n;
        let first = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).find(|(a, b)| !self.order.le(*a, *b) && !self.order.le(*b, *a));
        let (a, b) = prefer.or(first).unwrap_or((0, n - 1));
        let read = |key: &str, other: usize| self.row.settings.text(key).and_then(|v| v.trim().parse::<usize>().ok()).filter(|k| *k < n).unwrap_or(other);
        (read("ordera", a), read("orderb", b))
    }

    /// 全体: 原子と、補元の無い元・法則の反例の数
    fn summary(&mut self, f: &Finite) {
        let atoms: Vec<usize> = atoms(f).into_iter().map(|k| k as usize).collect();
        if !atoms.is_empty() {
            self.s.note(format!("原子（いちばん下のすぐ上の元）: {}", self.list(&atoms)));
        }
        let none: Vec<usize> = (0..f.n as u32).filter(|a| complements(f, *a).is_empty()).map(|a| a as usize).collect();
        self.s.note(if none.is_empty() { "どの元にも補元があります".to_string() } else { format!("補元の無い元: {}", self.list(&none)) });
        for (name, t) in [("分配の法則", self.counter(f, true)), ("モジュラーの法則", self.counter(f, false))] {
            self.s.note(count_text(name, &t));
        }
    }

    fn counter(&self, f: &Finite, distributive: bool) -> Triples {
        let job = crate::timing::job();
        let more = &mut || !job.out_of_time();
        if distributive { not_distributive(f, more) } else { not_modular(f, more) }
    }

    /// 元の集まりと、その最大・最小の元
    fn set(&mut self, set: &[usize]) {
        let mut set = set.to_vec();
        set.sort_unstable();
        set.dedup();
        self.s.note(if set.is_empty() { "光らせる元は 1 つもありません".to_string() } else { format!("● が選んだ {} 個: {}", set.len(), self.list(&set)) });
        for up in [true, false] {
            let (best, ends) = if up { ("最大", "極大") } else { ("最小", "極小") };
            if let Some(k) = self.order.best(&set, up) {
                self.mark(k, best);
                if up {
                    self.top.push(k);
                }
                self.s.note(format!("この集まりの{best}の元は {}", self.text(k)));
            } else if !set.is_empty() {
                let list = self.order.extremal(&set, up);
                list.iter().for_each(|k| self.mark(*k, ends));
                self.s.note(format!("この集まりに{best}の元は無く、{ends}の元は {}", self.list(&list)));
            }
        }
        self.lit = Some(set);
    }

    /// 2 つの元から ∧・∨ への道
    fn paths(&mut self, f: &Finite) {
        let (a, b) = self.chosen(None);
        let (low, high) = (f.meet(a as u32, b as u32) as usize, f.join(a as u32, b as u32) as usize);
        let mut on = Vec::new();
        for (role, tone, name, pairs) in [(Role::Main, 1, "∧ への道", [(low, a), (low, b)]), (Role::Main, 2, "∨ への道", [(a, high), (b, high)])] {
            let mut points = Vec::new();
            for (x, y) in pairs {
                let path = self.order.climb(x, y, &self.covers);
                if path.len() > 1 {
                    points.extend(path.iter().map(|k| self.at[*k]));
                    points.push(BREAK);
                }
                on.extend(path);
            }
            if !points.is_empty() {
                self.s.line(Layer::new(role, &points).tone(tone).named(name));
            }
        }
        self.mark(a, "a");
        self.mark(b, "b");
        self.mark(low, "a∧b");
        self.mark(high, "a∨b");
        self.top = vec![low, high];
        self.lit = Some(on);
        let (x, y) = (self.text(a), self.text(b));
        self.s.note(format!("{x} ∧ {y} = {}（両方の下にある元の、いちばん上）、{x} ∨ {y} = {}（両方の上にある元の、いちばん下）", self.text(low), self.text(high)));
    }

    /// 含意の候補 {z ∣ a∧z ≤ b} と、その最大の元
    fn implication(&mut self, f: &Finite) {
        let n = f.n as u32;
        let by_not = |a: u32, b: u32| f.not.as_ref().filter(|_| !self.a.ordered).map(|not| f.join(not[a as usize], b));
        // 初めは、2 つの定義が違う組
        let differs = if n <= 64 { (0..n).flat_map(|a| (0..n).map(move |b| (a, b))).find(|(a, b)| by_not(*a, *b).is_some_and(|v| f.residual(*a, *b) != Some(v))) } else { None };
        let (a, b) = self.chosen(differs.map(|(a, b)| (a as usize, b as usize)));
        let other = by_not(a as u32, b as u32).map(|k| k as usize);
        let set = below(f, a as u32, b as u32);
        let (x, y) = (self.text(a), self.text(b));
        self.mark(a, "a");
        self.mark(b, "b");
        let head = format!("{{z | {x} ∧ z ≤ {y}}} = {{{}}}", self.list(&set));
        let most = f.residual(a as u32, b as u32).map(|k| k as usize);
        match most {
            Some(k) => {
                self.mark(k, "a⇒b");
                self.top.push(k);
                self.s.note(format!("{head}（●）の最大の元が {x} ⇒ {y} = {}", self.text(k)));
            }
            None => {
                let ends = self.order.extremal(&set, true);
                ends.iter().for_each(|k| self.mark(*k, "極大"));
                self.s.note(format!("{head}（●）に最大の元が無いので、{x} ⇒ {y} は決まりません。極大の元は {}", self.list(&ends)));
            }
        }
        if let Some(k) = other {
            self.mark(k, "¬a∨b");
            let same = Some(k) == most;
            self.s.note(format!("¬a ∨ b で読むと {}（{}）", self.text(k), if same { "同じ" } else { "違う" }));
        }
        self.lit = Some(set);
    }

    /// 補元と擬補元
    fn complement(&mut self, f: &Finite) {
        let first = (0..f.n).find(|a| Some(*a as u32) != f.zero && Some(*a as u32) != f.one);
        let (a, _) = self.chosen(first.map(|a| (a, a)));
        let x = self.text(a);
        let list: Vec<usize> = complements(f, a as u32).into_iter().map(|k| k as usize).collect();
        self.mark(a, "a");
        list.iter().for_each(|k| self.mark(*k, "補元"));
        self.s.note(match list.len() {
            0 => format!("{x} に補元はありません（a ∧ b がいちばん下、a ∨ b がいちばん上になる b が無い）"),
            1 => format!("{x} の補元は {}（a ∧ b がいちばん下、a ∨ b がいちばん上）", self.list(&list)),
            m => format!("{x} の補元は {m} つ: {}", self.list(&list)),
        });
        if let Some(k) = f.zero.and_then(|z| f.residual(a as u32, z)) {
            let k = k as usize;
            self.mark(k, "a⇒0");
            self.top.push(k);
            self.s.note(format!("擬補元 {x} ⇒ 0（a ∧ z がいちばん下になる最大の z）は {}", self.text(k)));
        } else {
            self.s.note(format!("{x} ∧ z がいちばん下になる z に、最大の元はありません"));
        }
        let mut on = list;
        on.push(a);
        self.lit = Some(on);
    }

    /// a → ¬¬a の矢印（¬a は a ⇒ 0）
    fn double_negation(&mut self, f: &Finite) {
        let not = match fieldnum::poset::pseudo(f) {
            Ok(v) => v,
            Err(a) => {
                let set = below(f, a, f.zero.unwrap_or(0));
                let ends = self.order.extremal(&set, true);
                self.s.note(format!("¬{0} が決まりません: {0} ∧ z がいちばん下になる z {{{1}}} に最大の元が無く、極大の元は {2}", self.text(a as usize), self.list(&set), self.list(&ends)));
                self.mark(a as usize, "a");
                self.lit = Some(set);
                return;
            }
        };
        let twice = |a: usize| not[not[a] as usize] as usize;
        let same: Vec<usize> = (0..f.n).filter(|a| twice(*a) == *a).collect();
        for a in (0..f.n).filter(|a| twice(*a) != *a) {
            let (p, q) = (self.at[a], self.at[twice(a)]);
            let step = |t: f64| [0, 1, 2].map(|i| p[i] + t * (q[i] - p[i]));
            let len = [0, 1, 2].iter().map(|i| (q[*i] - p[*i]).powi(2)).sum::<f64>().sqrt();
            let cut = (0.12 / len).min(0.3);
            self.s.arrows.push(Arrow { role: Role::Result, tone: 0, from: step(cut), to: step(1.0 - cut), tag: String::new() });
        }
        self.s.note(if same.len() == f.n {
            "¬a を a ∧ z がいちばん下になる最大の z とすると、どの元も ¬¬a = a".to_string()
        } else {
            format!("矢印は a から ¬¬a へ（¬a は a ∧ z がいちばん下になる最大の z）。¬¬a = a の元（●）は {}", self.list(&same))
        });
        self.lit = Some(same);
    }

    /// 分配・モジュラーの法則の反例の 3 つ組
    fn triple(&mut self, f: &Finite, distributive: bool) {
        let name = if distributive { "分配の法則" } else { "モジュラーの法則" };
        let t = self.counter(f, distributive);
        self.s.note(count_text(name, &t));
        if t.found.is_empty() {
            return;
        }
        let no = (self.row.settings.number("orderno", 1.0).max(1.0) as usize).min(t.found.len());
        let [x, y, z] = t.found[no - 1];
        let (l, r, left, right) = if distributive {
            (f.meet(x, f.join(y, z)), f.join(f.meet(x, y), f.meet(x, z)), "x∧(y∨z)", "(x∧y)∨(x∧z)")
        } else {
            (f.join(x, f.meet(y, z)), f.meet(f.join(x, y), z), "x∨(y∧z)", "(x∨y)∧z")
        };
        for (k, m) in [(x, "x"), (y, "y"), (z, "z"), (l, "左"), (r, "右")] {
            self.mark(k as usize, m);
        }
        let s = |k: u32| self.text(k as usize);
        let extra = if distributive { String::new() } else { format!("（{} ≤ {}）", s(x), s(z)) };
        let text = format!("反例 {no}: x = {}、y = {}、z = {}{extra} で、左 {left} = {}、右 {right} = {}", s(x), s(y), s(z), s(l), s(r));
        self.s.note(text);
        self.top = vec![l as usize, r as usize];
        self.lit = Some([x, y, z, l, r].map(|k| k as usize).to_vec());
    }

    fn finish(mut self, picks: bool) -> Scene {
        let n = self.order.n;
        let lines: Vec<P3> = self.covers.iter().flat_map(|(a, b)| [self.at[*a], self.at[*b], BREAK]).collect();
        if !lines.is_empty() {
            // 道の線より先に（下に）描く
            self.s.lines.insert(0, Layer::new(Role::Aux, &lines));
        }
        let tap = if self.row.settings.text("ordertap") == Some("b") { "b" } else { "a" };
        let mut base = Layer::new(Role::Faint, &self.at);
        base.pieces = (0..n as u32).collect();
        base.tags = (0..n).map(|k| self.tag(k)).collect();
        if picks {
            base.pick = format!("order{tap}");
            let (now, next) = if tap == "a" { ("a", "b") } else { ("b", "a") };
            self.s.actions.push(Action { label: format!("たたいて選ぶ元: {now}（押すと {next}）"), what: Act::Set("ordertap".into(), next.into()) });
        }
        self.s.point(base);
        let on = |k: &usize| self.lit.as_ref().is_none_or(|l| l.contains(k));
        for (role, want) in [(Role::Open, false), (Role::Closed, true)] {
            let v: Vec<P3> = (0..n).filter(|k| on(k) == want && !self.top.contains(k)).map(|k| self.at[k]).collect();
            if !v.is_empty() {
                self.s.points.push(Layer::new(role, &v));
            }
        }
        let top: Vec<P3> = (0..n).filter(|k| self.top.contains(k)).map(|k| self.at[k]).collect();
        if !top.is_empty() {
            self.s.points.push(Layer::new(Role::Result, &top));
        }
        // 名前は点の真横（画面が、右へ 8・上へ 11 画素ずらすので、その分だけ下げる）。上下へ伸びる線の間に入る
        for k in 0..n {
            let marks = self.marks.get(&k);
            if n > NAMED && marks.is_none() {
                continue;
            }
            let mut at = self.at[k];
            at[if self.row.flat { 1 } else { 2 }] -= 0.07;
            let text = marks.map_or(self.text(k), |m| format!("{}（{}）", self.text(k), m.join("・")));
            self.s.labels.push(Label { at, text, role: if self.top.contains(&k) { Role::Result } else { Role::Main } });
        }
        self.zoom();
        self.s
    }

    /// たたいたときの札
    fn tag(&self, k: usize) -> String {
        let near = |up: bool| self.covers.iter().filter(|c| if up { c.0 == k } else { c.1 == k }).map(|c| if up { c.1 } else { c.0 }).collect::<Vec<_>>();
        let part = |what: &str, v: Vec<usize>| if v.is_empty() { String::new() } else { format!("。{what} {}", self.list(&v)) };
        format!("{}{}{}", self.text(k), part("すぐ下は", near(false)), part("すぐ上は", near(true)))
    }

    /// 図が表示範囲からはみ出すか、小さすぎるときの「図に合わせて拡大」
    fn zoom(&mut self) {
        let up = if self.row.flat { 1 } else { 2 };
        let side = |k: usize| self.at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let (x, y) = (side(0), side(up));
        let half = (0.5 * (x.1 - x.0) + 0.6).max(0.6 * (y.1 - y.0) + 0.4);
        let v = &self.row.view;
        let inside = v[0] <= x.0 && v[1] >= x.1 && v[2 * up] <= y.0 && v[2 * up + 1] >= y.1;
        if !inside || v[1] - v[0] > 6.0 * half {
            let (cx, cy) = (0.5 * (x.0 + x.1) + 0.15, 0.5 * (y.0 + y.1));
            self.s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if self.row.flat { [cx, cy, 0.0, half] } else { [cx, 0.0, cy, half] }) });
        }
    }
}

/// 法則の反例の数の文
fn count_text(name: &str, t: &Triples) -> String {
    let n = |v: u64| crate::timing::count_text(v as f64);
    match (t.whole, t.count) {
        (true, 0) => format!("{name}は成り立ちます（{} 組の全部で確かめた）", n(t.tried)),
        (true, c) => format!("{name}は成り立ちません（{} 組のうち反例 {} 組）", n(t.tried), n(c)),
        (false, 0) => format!("{name}は、調べた {} 組では成り立ちます（途中まで。全部ではない）", n(t.tried)),
        (false, c) => format!("{name}は成り立ちません（調べた {} 組のうち反例 {} 組。途中まで）", n(t.tried), n(c)),
    }
}

/// 含意の 2 つの定義の違いの表: 同じ組は値、違う組は「最大の z ／ ¬a∨b」
pub(super) fn differences(a: &Algebra) -> Option<Scene> {
    let f = a.finite.as_ref()?;
    let not = f.not.as_ref()?;
    let n = f.n;
    let names: Vec<String> = (0..n as u32).map(|k| a.text(k)).collect();
    let mut s = Scene::default();
    let mut count = 0;
    let mut cells = Vec::with_capacity(n * n);
    let mut texts = Vec::with_capacity(n * n);
    for x in 0..n as u32 {
        for y in 0..n as u32 {
            let (most, other) = (f.residual(x, y), f.join(not[x as usize], y));
            let same = most == Some(other);
            count += u32::from(!same);
            cells.push(u32::from(!same));
            texts.push(if same { a.text(other) } else { format!("{}／{}", most.map_or("なし".into(), |k| a.text(k)), a.text(other)) });
        }
    }
    crate::views::algebra::marked(&mut s, &names, &cells, texts, ["同じ", "違う"]);
    s.note(if count == 0 {
        "絵は a ⇒ b の表。a ∧ z ≤ b となる最大の z と ¬a ∨ b は、全部の組で同じ値です".to_string()
    } else {
        format!("絵は a ⇒ b の表（a は左の見出し）。{count} 組の「最大の z ／ ¬a ∨ b」は、2 つの定義で値が違う所")
    });
    Some(s)
}
