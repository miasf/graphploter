//! 判定を画面に渡す形（`docs/plan-relations.md` の RL7。文書 13）: 判定を出す行か（D3）、前の判定の覚え、反例の印（D6）。
//!
//! - 判定を出す行（D3）: ⇔ の定義・矢印の書き方・台 `(x, y) ∈ A × B` を書いた定義・記号の名前（`∼ = ⦃…⦄`。記号は関係にしか使えない）は自動。
//!   ほかの行で `x R y` として使われた名前は、画面が見つけて「いつも」（[`Spec::mode`] の 2）で頼む。それ以外（積分の領域の名前 D など）は
//!   ⚙「関係の判定: する」のときだけ
//! - 印の番号だけが変わったときは判定をし直さない: 行の文字列・定義・パラメータ・範囲の鍵で、前の [`Report`] を覚えておく
//! - 反例の印（D6）: 塗った丸（前提の点）・白丸（入らない結論の点）・添えの線。2D 表示の、座標系を使わない行だけ

use std::cell::RefCell;

use crate::eval::Params;
use crate::relation::{Declared, Relation};

use super::{Grade, Report, ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SYMMETRIC, TRANSITIVE};

/// 画面からの頼み（`relation_style`）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// 0 判定しない（判定できる行かだけ返す。動かしている間も）・1 自動（D3）・2 いつも
    pub mode: u32,
    /// 印を出す性質の番号（0〜9。それ以外は出さない）
    pub witness: i32,
    /// 表示範囲 [横の最小, 最大, 縦の最小, 最大]（調べる範囲を決める。D5）
    pub view: [f64; 4],
}

/// 画面に渡すもの
#[derive(Debug, Clone, Default)]
pub struct Shown {
    /// 関係の定義の行か（⚙「関係の判定」を出すか）
    pub available: bool,
    /// [`Report::flatten`] の 90 個 ＋ [左右の台が同じか（0・1）, 判定にかかった時間 ms, 前の判定を使ったか（0・1）]。判定しなければ空
    pub info: Vec<f64>,
    /// 照らし合わせで取り消した ✓（[`Report::rejected`]。改行区切り。画面は console に出す）
    pub rejected: String,
    /// 塗った丸・白丸（点ごとに 3 つ。基準点を引いた座標）
    pub marks: Vec<f32>,
    pub holes: Vec<f32>,
    /// 添えの線（折れ線を NaN で区切る。基準点を引いた座標）
    pub lines: Vec<f32>,
    /// 有向グラフ（文書 13 の FN1）にできる行か（⚙「見せ方」を出すか。[`crate::diagram`]）
    pub diagram_available: bool,
    /// 図の中の札（FN1。2D 表示だけ）: 札ごとに [横, 縦, 外向きの横, 外向きの縦]（座標は基準点を引かない値。向きは単位の長さ）
    pub labels: Vec<f64>,
    /// 札の文字（改行区切り。`labels` の 4 つずつと同じ順）
    pub label_texts: String,
    /// 矢印図（文書 13 の FN3）にできる行か: 0 できない・1 関係・2 合成（3 列）・3 像・逆像（[`crate::diagram::Drawn::arrows`]）
    pub diagram_arrows: u8,
    /// 図の点の色分け（FN3。2D 表示だけ）: 色の付いた点ごとに [横, 縦, 色分け]（1 灰色・2 赤・3 塗った丸。座標は基準点を引かない値）
    pub diagram_nodes: Vec<f64>,
    /// 「写像か」の色分け（RL8。[`super::fibres::show`]）
    pub counts: super::fibres::Counted,
    /// 凸性（文書 13 の PO1。[`crate::relation::order::convex::show`]）
    pub convex: crate::relation::order::convex::Shown,
}

thread_local! {
    /// 前の判定（鍵, 結果, かかった時間 ms）
    static LAST: RefCell<Option<(String, Report, f64)>> = const { RefCell::new(None) };
}

/// 自動で判定を出す行か（D3 の (1)・(2)。(3) ほかの行で使われた名前は画面が決める）
pub fn auto_judged(r: &Relation) -> bool {
    matches!(r.declared, Declared::Iff | Declared::Arrow)
        || r.left.set.is_some()
        || r.right.set.is_some()
        || !r.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// 定義の行 `name` の判定を、頼み `spec` に従って作る。`key` は行の文字列と定義（前の判定を使ってよいかの鍵）、
/// `marks` は印を作るか（2D 表示の、座標系を使わない行）
pub fn show(name: Option<&str>, spec: Option<Spec>, key: &str, params: &Params, marks: bool) -> Shown {
    show_on(name, spec, key, params, marks, None)
}

/// [`show`] の本体。`diagram` は、行を有向グラフで描いたときの図（反例の印を図の上の位置に置く。文書 13 の FN1）
pub fn show_on(name: Option<&str>, spec: Option<Spec>, key: &str, params: &Params, marks: bool, diagram: Option<&crate::diagram::Diagram>) -> Shown {
    let mut out = Shown::default();
    let Some(r) = name.filter(|n| !crate::space::defines(n)).and_then(crate::relation::of) else { return out };
    out.available = true;
    let Some(spec) = spec else { return out };
    let on = match spec.mode {
        2 => true,
        // S = {(x, y, z, w) ∣ …} は 4 次元の図形（性質の表は、⚙ で出せる）
        1 => auto_judged(&r) && !name.and_then(crate::expand::set_def).is_some_and(|s| crate::relation::figure(&s)),
        _ => false,
    };
    if !on {
        return out;
    }
    let view = spec.view;
    let key = format!("{key}\u{1}{params:?}\u{1}{:?}", view.map(f64::to_bits));
    let cached = LAST.with(|l| l.borrow().as_ref().filter(|(k, _, _)| *k == key).map(|(_, rep, ms)| (rep.clone(), *ms)));
    let (report, ms, reused) = match cached {
        Some((rep, ms)) => (rep, ms, true),
        None => {
            let t0 = crate::timing::now_ms();
            // 画面からの判定だけ 200 ms（決めたこと 6。`judge` とテストの 50 ms は今のまま）
            let rep = super::judge_proved_within(&r, params, view, super::SCREEN_BUDGET_MS);
            let ms = crate::timing::now_ms() - t0;
            LAST.with(|l| *l.borrow_mut() = Some((key, rep.clone(), ms)));
            (rep, ms, false)
        }
    };
    out.info = report.flatten();
    out.info.extend([f64::from(u8::from(r.left.set == r.right.set)), ms, f64::from(u8::from(reused))]);
    out.rejected = report.rejected.join("\n");
    if marks && (0..10).contains(&spec.witness) {
        let k = spec.witness as usize;
        let (filled, open, lines) = match diagram {
            Some(d) => crate::diagram::witness_marks(d, &report, k),
            None => witness_marks(&report, k),
        };
        out.marks = filled.iter().flat_map(|p| crate::origin::xy32(p[0], p[1])).collect();
        out.holes = open.iter().flat_map(|p| crate::origin::xy32(p[0], p[1])).collect();
        for line in lines {
            if line.iter().all(|p| p.iter().all(|v| v.is_finite())) {
                out.lines.extend(line.iter().flat_map(|p| crate::origin::xy32(p[0], p[1])));
                out.lines.extend([f32::NAN; 3]);
            }
        }
    }
    out
}

/// 平面の点 [横, 縦]
type P = [f64; 2];

/// 性質 `k` の反例の印（D6）: (塗った丸, 白丸, 折れ線)。✗（反例あり）でなければ空。
///
/// 実数の台（グラフは平面の点 (a, b)）: 推移律は (a, b)・(b, c) を塗った丸、(a, c) を白丸、(a, b) → (b, b) → (b, c) の階段の線。
/// 対称律は (a, b) を塗った丸・(b, a) を白丸と、y = x への垂線（2 点を結ぶ線）。反射律は (a, a) の白丸。
/// 平面の台（4 つ組。グラフは描かない）: 証拠の点 a・b・c そのもの（入らない結論の点は白丸）を、たどった順の線で結ぶ。
/// 要素の次元（[`Report::dims`]）が左右で違う関係（3 つ組）は、印を出さない
pub fn witness_marks(report: &Report, k: usize) -> (Vec<P>, Vec<P>, Vec<Vec<P>>) {
    let v = report.verdicts[k];
    if v.grade != Grade::Refuted || !matches!(report.dims, (1, 1) | (2, 2)) {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let w = v.witness;
    if report.dims == (2, 2) {
        let (a, b, c) = ([w[0], w[1]], [w[2], w[3]], [w[4], w[5]]);
        return match k {
            REFLEXIVE => (vec![], vec![a], vec![]),
            IRREFLEXIVE => (vec![a], vec![], vec![]),
            AT_MOST_ONE => (vec![a, b, c], vec![], vec![vec![b, a, c]]),
            INJECTIVE => (vec![a, b, c], vec![], vec![vec![b, a, c]]),
            SYMMETRIC | ANTISYMMETRIC => (vec![a, b], vec![], vec![vec![a, b]]),
            TRANSITIVE => (vec![a, b], vec![c], vec![vec![a, b, c]]),
            COMPLETE => (vec![], vec![a, b], vec![vec![a, b]]),
            _ => (vec![a], vec![], vec![]),
        };
    }
    let (a, b, c) = (w[0], w[1], w[2]);
    match k {
        REFLEXIVE => (vec![], vec![[a, a]], vec![]),
        IRREFLEXIVE => (vec![[a, a]], vec![], vec![]),
        // y は 1 つまで: x = a の縦の線の上の 2 点
        AT_MOST_ONE => (vec![[a, b], [a, c]], vec![], vec![vec![[a, b], [a, c]]]),
        // 単射: y = b の横の線の上の 2 点（証拠は [b, a₁, a₂]）
        INJECTIVE => (vec![[b, a], [c, a]], vec![], vec![vec![[b, a], [c, a]]]),
        SYMMETRIC => (vec![[a, b]], vec![[b, a]], vec![vec![[a, b], [b, a]]]),
        ANTISYMMETRIC => (vec![[a, b], [b, a]], vec![], vec![vec![[a, b], [b, a]]]),
        TRANSITIVE => (vec![[a, b], [b, c]], vec![[a, c]], vec![vec![[a, b], [b, b], [b, c]]]),
        COMPLETE if a == b => (vec![], vec![[a, a]], vec![]),
        COMPLETE => (vec![], vec![[a, b], [b, a]], vec![vec![[a, b], [b, a]]]),
        _ => (Vec::new(), Vec::new(), Vec::new()),
    }
}
