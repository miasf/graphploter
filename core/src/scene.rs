//! 機能が返す絵の共通の形（文書 25 の 2.1・FV0）。
//!
//! `views/` の機能は、線・点・三角形・矢印・マス目・札・コマ・小さなグラフ・つかめる点を [`Scene`] に入れて返すだけで、
//! `lib.rs`・Worker・画面には触らない。`lib.rs` は [`Scene::pack`] で「見出し（JSON）」と「数の列（`Float32Array` 1 本）」にして渡す
//! （読む側は `web/src/lib/views/scene.ts`。**ここの鍵の名前を変えたら、そちらも直す**）。
//!
//! - 座標は全部 `f64` で入れる。渡すときに、ほかの図形と同じ基準点を引いて `f32` にする（文書 3 の K0。拡大しても線が崩れない）
//! - 点は 3 つずつ $(x, y, z)$。2D 表示では $z = 0$ にする（[`crate::views::Row::place`] が画面の軸に合わせる）
//! - 線は点の列で、`NaN` を 3 つ入れた所で切れる。三角形は頂点 3 つずつ
//! - 色と太さは画面が決める。機能は役目（[`Role`]）と色の番号（`tone`）だけを書く

use crate::raster::{Raster, RasterKind};

/// 点 $(x, y, z)$
pub type P3 = [f64; 3];

/// 線の切れ目
pub const BREAK: P3 = [f64::NAN; 3];

/// 役目（色・太さ・丸の塗りは画面が決める）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    /// 本体（行の色）
    #[default]
    Main,
    /// 補助（細い・うすい色。残差の線・等高線・窓）
    Aux,
    /// 前の段・初めの形（とてもうすい色）
    Faint,
    /// 結果（目立つ色。面積・行き着いた点）
    Result,
    /// 注意（発散した所・まだ正しくない所）
    Warn,
    /// 含む端の点 ●（点の層だけ）
    Closed,
    /// 含まない端の点 ○（点の層だけ）
    Open,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Role::Main => "main",
            Role::Aux => "aux",
            Role::Faint => "faint",
            Role::Result => "result",
            Role::Warn => "warn",
            Role::Closed => "closed",
            Role::Open => "open",
        }
    }
}

/// 頂点ごとの値の塗り方
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Palette {
    /// 値の小さい順の色の帯
    #[default]
    Value,
    /// 0 を中心にした 2 色（正と負）
    Diverging,
    /// 番号ごとの色（値は 0, 1, 2, …。写しの語の長さ・曲線の番号）
    Class,
    /// 偏角の色の輪（値は 0〜1 で 1 周。1 は 0 と同じ色）。値の目盛りとは混ぜない
    Phase,
}

impl Palette {
    fn name(self) -> &'static str {
        match self {
            Palette::Value => "value",
            Palette::Diverging => "diverging",
            Palette::Class => "class",
            Palette::Phase => "phase",
        }
    }
}

/// 線・点・三角形の 1 層
#[derive(Debug, Clone, Default)]
pub struct Layer {
    pub role: Role,
    /// 色の番号。0 なら行の色、1, 2, … は行の色と違う色（方法ごと・名前ごとの色分け。小さなグラフの系列の番号と同じ色）
    pub tone: u8,
    /// 層の名前（「慣性つき」など。凡例に出す。空なら出さない）
    pub name: String,
    /// 3 つずつの座標。線は [`BREAK`] で切る
    pub points: Vec<f64>,
    /// 頂点ごとの値（空なら 1 色）
    pub values: Vec<f32>,
    /// 値の色の範囲（`None` なら、画面が値の最小〜最大にする）
    pub range: Option<(f64, f64)>,
    pub palette: Palette,
    /// かたまりの始まりの頂点の番号（小さい順。写し 1 枚ごと・三角形 1 つごと）。空なら分けない
    pub pieces: Vec<u32>,
    /// かたまりごとの札（押すと出る。「f g f」）。空か、`pieces` と同じ数
    pub tags: Vec<String>,
    /// たたいたかたまりの番号を書き込む設定（`view`）の鍵（選んだ三角形の外接円など）。空なら書き込まない
    pub pick: String,
    /// 格子の面 [横の数, 縦の数]（三角形の層だけ）: `points`・`values` は三角形の頂点でなく格子の点（横 × 縦。下の行から）で、
    /// 三角形は画面が張る（全部のコマの点を渡すとき、数が 1/6 になる）
    pub grid: Option<[usize; 2]>,
    /// 重なって見える面の枚数（平行な面の列。3D の塗りだけ。0・1 なら 1 枚）。画面は、重なった所が濃くなりすぎないよう 1 枚を薄くする
    pub sheets: usize,
    /// 点の集まりを濃さの図で描く（点の層だけ。画面が 2D で、1 画素に重なった点の数を明るさと色にする。3D は小さな点のまま）
    pub density: Option<Density>,
}

/// 点の集まりの並び（[`Layer::density`]）: 点は、横か縦に等間隔の列の上にある
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density {
    /// 列の間隔（横・縦。列の並ばない向きは 0）
    pub gap: [f64; 2],
    /// 列の数
    pub columns: usize,
}

impl Layer {
    pub fn new(role: Role, points: &[P3]) -> Layer {
        Layer { role, points: points.iter().flatten().copied().collect(), ..Default::default() }
    }

    /// 頂点の数（切れ目も 1 つに数える）
    pub fn len(&self) -> usize {
        self.points.len() / 3
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// 色の番号を付ける
    pub fn tone(mut self, tone: u8) -> Layer {
        self.tone = tone;
        self
    }

    /// 層の名前を付ける
    pub fn named(mut self, name: &str) -> Layer {
        self.name = name.into();
        self
    }

    /// 重なって見える面の枚数を付ける
    pub fn sheets(mut self, sheets: usize) -> Layer {
        self.sheets = sheets;
        self
    }

    /// 頂点ごとの値を付ける
    pub fn colored(mut self, values: Vec<f32>, palette: Palette) -> Layer {
        self.values = values;
        self.palette = palette;
        self
    }
}

/// 矢印 1 本（矢じりの大きさは画面が決める）
#[derive(Debug, Clone, Default)]
pub struct Arrow {
    pub role: Role,
    pub tone: u8,
    pub from: P3,
    pub to: P3,
    /// 矢印のそばに出す短い字（「T」「N」）。空なら出さない
    pub tag: String,
}

/// マス目・塗り。色は `raster.kind`（[`RasterKind::Value`] は値の帯、[`RasterKind::Class`]・[`RasterKind::Count`] は番号ごと）
#[derive(Debug, Clone)]
pub struct Cells {
    pub raster: Raster,
    /// マスが大きく見えるとき、値を数で書くか
    pub numbers: bool,
    /// マスの短い字（数の代わりに書く。空か、マスの数。並びは `raster.data` と同じ、下の行から）
    pub texts: Vec<String>,
    /// 左下のマスの番号 $(i, j)$ と、横・縦に 1 マス進んだときの番号の増え（カーソルの札「(3, 5): 1」）。使わなければ `None`
    pub index: Option<CellIndex>,
}

/// マス目の、値の色の付け方と、たたいたときの書き込み（[`Scene::cell_style`]。使わなければ既定のまま）。
/// [`RasterKind::Value`] でチャンネルが 2 つあるマス目は、2 つ目が確かさ（1 はそのまま、0 は地の色へ薄く。端の影響のある所など）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CellStyle {
    /// 値の色の範囲（`None` なら、画面が値の最小〜最大にする）
    pub range: Option<(f64, f64)>,
    /// たたいた所の横・縦の座標を書き込む設定（`view`）の鍵
    pub pick: Option<[String; 2]>,
    /// マスの札の、値の後ろに付ける字（「 dB」。空なら付けない）
    pub unit: &'static str,
    /// この行のふつうの塗り（値の色・領域）の代わりに出すか（2D）。`false` なら、ふつうの塗りも出す
    pub over: bool,
}

/// 小窓の色の図 1 枚（[`Scene::images`]）。座標は小窓だけのもの（図の基準点は引かない）
#[derive(Debug, Clone, Default)]
pub struct Image {
    /// 機能の中の名前（「size」「phase」）
    pub name: &'static str,
    pub w: usize,
    pub h: usize,
    /// [x0, x1, y0, y1]
    pub rect: [f64; 4],
    /// 色の範囲
    pub range: (f64, f64),
    /// w × h 個（下の行から）
    pub data: Vec<f32>,
}

/// マスの番号の付け方（[`Cells::index`]）
#[derive(Debug, Clone, PartialEq)]
pub struct CellIndex {
    /// 左下のマスの番号
    pub first: [i64; 2],
    /// 横に 1 マス進んだときの増え
    pub right: [i64; 2],
    /// 縦に 1 マス上がったときの増え
    pub up: [i64; 2],
}

/// 図の中の札
#[derive(Debug, Clone, Default)]
pub struct Label {
    pub at: P3,
    pub text: String,
    pub role: Role,
}

/// 層の番号
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Lines(usize),
    Points(usize),
    Fills(usize),
    /// 矢印の全部（1 本 = 始点と終点の 6 個）
    Arrows,
    Cells,
}

/// コマごとに変わるもの
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// 座標の全部（層の頂点の数 × 3。矢印は本数 × 6）
    All,
    /// 1 つの座標だけ（0: x、1: y、2: z。層の頂点の数）。曲線の高さだけが動くとき。残りの座標は層のまま
    Axis(u8),
    /// 頂点ごとの値（層の頂点の数。マス目はマスの数）
    Values,
    /// 高さ z と、頂点ごとの値の両方（層の頂点の数。同じ数を 2 回渡さない。面 z = u を u の色で塗るとき）
    Raised,
    /// 見せる頂点の範囲 [始まり, 数]（2 個）。1 歩ずつ・1 本ずつ増やす、尾を引く、標本を増やす
    Shown,
}

/// 1 つの層の、全部のコマの数
#[derive(Debug, Clone)]
pub struct Track {
    pub target: Target,
    pub part: Part,
    /// コマの数 × 1 コマの数（[`Part`] の説明の数）。初めのコマから順に
    pub data: Vec<f64>,
}

/// 時間か段の ▶（最初に全部のコマを渡し、動かすのは画面だけ）。▶ を押す前の絵は、層に入れておいたもの
#[derive(Debug, Clone, Default)]
pub struct Frames {
    /// 何が動くか（「t」「歩」「N」。▶ の棒のそばに出す）
    pub name: String,
    /// コマごとの、時刻か段の番号
    pub times: Vec<f64>,
    /// 層に入れておいた絵が何番目のコマか（▶ の棒の初めの位置）
    pub at: usize,
    pub tracks: Vec<Track>,
    /// コマごとの文（「中 2.98 ≤ 面積 ≤ 3.31」）。空か、コマの数
    pub texts: Vec<String>,
}

/// 小さなグラフの今の位置の線
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Follow {
    /// 線を引かない
    #[default]
    None,
    /// ▶ のコマの時刻（[`Frames::times`]）
    Frames,
    /// 決まった位置（スライダー $a$ の今の値）
    At(f64),
}

/// 小さなグラフの折れ線 1 本（値の無い所は `NaN`）
#[derive(Debug, Clone, Default)]
pub struct Series {
    pub name: String,
    pub ys: Vec<f64>,
}

/// 式の下の小さなグラフ
#[derive(Debug, Clone, Default)]
pub struct MiniSeries {
    pub title: String,
    pub xs: Vec<f64>,
    /// 色は順に、層の `tone` の 0, 1, 2, … と同じ
    pub series: Vec<Series>,
    /// 横・縦を対数の目盛りで始めるか
    pub log: [bool; 2],
    pub follow: Follow,
}

/// つかんだ点の座標 1 つの、書き込む先
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Write {
    /// 書き込まない（その向きには動かない）
    #[default]
    None,
    /// 行の中の $k$ 番目の数（0 から。計算エンジンの式の文に出る順。[`crate::views::Row::numbers_in`]）
    Number(usize),
    /// 行の設定（`view`）の鍵
    Setting(String),
    /// 行の設定（`view`）の鍵。書き込むのは座標でなく、下端と上端の間の割合（0〜1。範囲が後で変わっても、割合を保つ）
    Share(String, f64, f64),
    /// ほかの行（行が決める名前）の設定の鍵。書き込むのは [`Write::Share`] と同じ割合（リーマン和の短冊の上の代表点。文書 28）
    ShareOf(String, String, f64, f64),
    /// スライダーの名前
    Param(String),
    /// スライダーの名前。点は商の貼った形（円・円柱・トーラス）の上にあり、つまんだ所を機能に聞いて元の値に戻す（`views/quotient/moves.rs`）
    Turn(String),
    /// 曲がった面の上の点（曲面の媒介変数。`views/surface_geometry.rs`）: 設定の鍵 `key` に、今の値 `value` + 点の動いた分と `slope` の内積を書く。
    /// 値は `range` の中に収める（`around` なら両端がつながっているので、回り込む）。鍵が `param:名前` ならスライダーに、`number:番号` なら
    /// 行の中の数（[`Write::Number`] と同じ番号）に書く（点の座標でなく、矢印の成分のとき）
    Slide { key: String, value: f64, slope: P3, range: (f64, f64), around: bool },
}

/// つかめる点（式の中の数・設定・スライダーに書き戻す）
#[derive(Debug, Clone, Default)]
pub struct InputPoint {
    pub at: P3,
    /// $x, y, z$ のそれぞれの書き込む先
    pub write: [Write; 3],
    /// 書き込む値の下端・上端（無限なら限らない。分割の点が隣の点を越えないように）。`None` ならどこへでも
    pub within: Option<[f64; 2]>,
}

/// 式の下のボタン 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    /// ボタンの文（「決まった値をスライダーにする」）
    pub label: String,
    pub what: Act,
}

/// ボタンを押したときにすること（式は LaTeX で書く）
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// 行の後ろに足す（`,u(x,0)=e^{-x^2}`）
    Append(String),
    /// この行を書き換える
    Replace(String),
    /// 下に行を足す（`a=2`・`b=1`）
    AddRows(Vec<String>),
    /// 行の並び `[…]`・`partition(…)` の $k$ 番目（0 から）の前に、数を入れる（「点を足す」）
    PutItem(usize, String),
    /// 並びの $k$ 番目を消す
    DropItem(usize),
    /// 行の中の $k$ 番目の数を書き換える（[`Write::Number`] と同じ数え方）
    Number(usize, f64),
    /// 設定（`view`）を書き換える（「引き直す」の種）
    Set(String, String),
    /// 表示範囲を、中心 $(x, y, z)$・半分の幅 $h$ にする $[x, y, z, h]$（「図に合わせて拡大」）
    Zoom([f64; 4]),
    /// 式の文（LaTeX）を写す
    Copy(String),
    /// 名前（空ならこの行）の行の、波括弧に並べた最後の集まりに、元（LaTeX）を書き足す（開集合の族に足りない集合。文書 42 の ST6）
    PutMember(String, String),
}

/// 曲面の行に重ねる絵（`views/surface_geometry.rs`）の、⚙ と小窓に渡すもの
#[derive(Debug, Clone, Default)]
pub struct SurfaceView {
    /// 選んだ点の数の名前（媒介変数の 2 つか、座標の 3 つ）と範囲・今の値
    pub names: Vec<String>,
    pub ranges: Vec<(f64, f64)>,
    pub at: Vec<f64>,
    /// 法線を写した範囲の大きさ（面の広がりとの割合。写していなければ 0）
    pub patch: f64,
    /// 小窓の単位球に描くもの（原点が中心の座標。空なら小窓を出さない）
    pub lines: Vec<Layer>,
    pub points: Vec<Layer>,
    pub fills: Vec<Layer>,
}

/// 誤差の図（`views/convergence.rs`。文書 30 の DF5）の 1 本
#[derive(Debug, Clone, Default)]
pub struct ErrorCurve {
    /// 名前（1 本だけなら空）
    pub name: String,
    /// 番号か刻み（粗い側から）
    pub xs: Vec<f64>,
    /// 誤差の絶対値の、10 を底にした対数（0・値なしは `NaN`）
    pub logs: Vec<f64>,
    /// 点の見分け: 0 数えられるが使わない・1 当てはめに使った・2 丸めの底・3 細かくしすぎて増える所・4 描けない（0 か値なし）
    pub levels: Vec<u8>,
    /// 当てはめに使った範囲（横の値）
    pub range: Option<(f64, f64)>,
    /// 直線（傾き, 切片）: 縦は誤差の対数、横は両対数なら横の対数、縦だけの対数なら横の値
    pub fit: Option<(f64, f64)>,
    /// 次数（両対数だけ）
    pub order: Option<f64>,
}

/// 誤差の図
#[derive(Debug, Clone, Default)]
pub struct ErrorPlot {
    /// 横の量の名前（`h`・`n`・`|Δ|`・`k`）
    pub across: String,
    /// 横が刻み（小さいほど細かい）か
    pub step: bool,
    /// 縦だけ対数か
    pub semi: bool,
    /// 範囲を ⚙ で選んでいるか
    pub own: bool,
    /// つまみの位置（横の値）
    pub range: Option<(f64, f64)>,
    /// 今の番号・刻み
    pub now: Option<f64>,
    /// 本当の値（成分ごと）
    pub truth: Vec<f64>,
    /// 基準の傾き（次数）
    pub guides: Vec<f64>,
    pub curves: Vec<ErrorCurve>,
}

/// 機能が返す絵。空のままの欄は、画面に何も出さない
#[derive(Debug, Clone, Default)]
pub struct Scene {
    /// 描いた機能の名前（`views/` のファイルの名前。画面が ⚙ の項目を選ぶ）。[`crate::views`] の入口が入れるので、機能は書かない
    pub feature: &'static str,
    /// 種類の文（「写像の反復（20 歩）」）
    pub kind: String,
    /// 式の下の 1〜2 行（読み方・分かったこと・近似か）
    pub notes: Vec<String>,
    /// 誤りの文。ボタン（[`Scene::actions`]）の付いた誤りを出すとき（「u(x,0) = … を足してください」）。ふつうの誤りは `Err` で返す
    pub problem: Option<String>,
    pub lines: Vec<Layer>,
    pub points: Vec<Layer>,
    pub fills: Vec<Layer>,
    pub arrows: Vec<Arrow>,
    pub cells: Option<Cells>,
    pub cell_style: CellStyle,
    /// 式の下の小窓に出す、別の平面の色の図（文書 30 の DF9。機能の欄 `XxxPanel.svelte` が描く）
    pub images: Vec<Image>,
    pub labels: Vec<Label>,
    pub frames: Option<Frames>,
    /// ▶ と棒に出さない、前のほうのコマの数（商の曲線の行: 商の行の「貼る」▶ に付いていくためのコマ）
    pub lead: usize,
    pub graphs: Vec<MiniSeries>,
    /// 小さなグラフの 1 本目と 2 本目の間を塗るか（値の範囲の帯。文書 28 の RL3）
    pub band: bool,
    /// 重ねる絵で、今までの道の「高さが値の平面 z = 定数」を描かないか（柱・小片を隠すため。値は行に出す。文書 28 の RL9）
    pub value_only: bool,
    pub handles: Vec<InputPoint>,
    pub actions: Vec<Action>,
    /// 曲面の見方の、選んだ点の範囲と、小窓の単位球の絵
    pub surface: Option<SurfaceView>,
    /// 式の下の誤差の図
    pub errors: Option<ErrorPlot>,
    /// 行の設定（`view`）に覚えさせる値（鍵, 値）。まだ無い鍵だけに入る（行を作った時の表示範囲・乱数の種）
    pub keep: Vec<(String, String)>,
    /// ⚙ の項目に出す、計算エンジンが読み取った名前と今の値（∀・∃ の文の ε・δ。文書 33 の TS2）
    pub knobs: Vec<Knob>,
}

/// ⚙ の項目 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Knob {
    /// 設定（`view`）の鍵
    pub key: &'static str,
    /// 式に書いてある名前
    pub name: String,
    pub value: f64,
    /// 値を決めているスライダー（あれば、⚙ では見せるだけ）
    pub slider: Option<String>,
}

impl Scene {
    /// 真偽の文だけで、描くものの無い行か
    pub fn only_says_truth(&self) -> bool {
        ["成り立つ（真）", "成り立たない（偽）", "真か偽か"].iter().any(|h| self.kind.starts_with(h)) && self.lines.is_empty() && self.points.is_empty() && self.fills.is_empty() && self.arrows.is_empty() && self.cells.is_none() && self.images.is_empty() && self.graphs.is_empty() && self.frames.is_none()
    }

    /// 種類の文だけの絵（計算しない頼み [`crate::views::Row::draw`] の答えにも使う）
    pub fn new(kind: impl Into<String>) -> Scene {
        Scene { kind: kind.into(), ..Default::default() }
    }

    /// 注を足す（同じ文は 1 回だけ）
    pub fn note(&mut self, text: impl Into<String>) {
        let text = text.into();
        if !self.notes.contains(&text) {
            self.notes.push(text);
        }
    }

    /// 線の層を足す（番号を返す。[`Target::Lines`] に使う）
    pub fn line(&mut self, layer: Layer) -> usize {
        self.lines.push(layer);
        self.lines.len() - 1
    }

    /// 点の層を足す
    pub fn point(&mut self, layer: Layer) -> usize {
        self.points.push(layer);
        self.points.len() - 1
    }

    /// 三角形の層を足す
    pub fn fill(&mut self, layer: Layer) -> usize {
        self.fills.push(layer);
        self.fills.len() - 1
    }

    /// 1 コマの数（層が無ければ `None`）
    fn unit(&self, target: Target, part: Part) -> Option<usize> {
        let layer = match target {
            Target::Lines(k) => self.lines.get(k)?.len(),
            Target::Points(k) => self.points.get(k)?.len(),
            Target::Fills(k) => self.fills.get(k)?.len(),
            Target::Arrows => {
                return match part {
                    Part::All => Some(6 * self.arrows.len()),
                    Part::Shown => Some(2),
                    _ => None,
                }
            }
            Target::Cells => {
                return match part {
                    Part::Values => Some(self.cells.as_ref()?.raster.data.len()),
                    _ => None,
                }
            }
        };
        match part {
            Part::All => Some(3 * layer),
            Part::Axis(a) if a < 3 => Some(layer),
            Part::Axis(_) => None,
            Part::Values | Part::Raised => Some(layer),
            Part::Shown => Some(2),
        }
    }

    /// 長さの食い違いを調べる（機能の作り間違いを、画面でなくテストで見つけるため。[`crate::views`] が必ず通す）
    pub fn check(&self) -> Result<(), String> {
        let bad = |what: &str| Err(format!("内部エラー: 絵の{what}"));
        let layers = [("線", &self.lines), ("点", &self.points), ("三角形", &self.fills)];
        for (what, list) in layers {
            for l in list {
                if let Some([w, h]) = l.grid {
                    if what != "三角形" || l.len() != w * h || w < 2 || h < 2 {
                        return bad(&format!("格子の面の点の数が合いません（{w} × {h} と {} 個）", l.len()));
                    }
                } else if l.points.len() % 3 != 0 || (what == "三角形" && l.points.len() % 9 != 0) {
                    return bad(&format!("{what}の座標の数が合いません（{} 個）", l.points.len()));
                }
                if !l.values.is_empty() && l.values.len() != l.len() {
                    return bad(&format!("{what}の値の数が、頂点の数と違います（{} と {}）", l.values.len(), l.len()));
                }
                if !l.tags.is_empty() && l.tags.len() != l.pieces.len() {
                    return bad(&format!("{what}の札の数が、かたまりの数と違います（{} と {}）", l.tags.len(), l.pieces.len()));
                }
                if l.pieces.windows(2).any(|w| w[0] > w[1]) || l.pieces.last().is_some_and(|&k| k as usize > l.len()) {
                    return bad(&format!("{what}のかたまりの番号が、順になっていません"));
                }
            }
        }
        if let Some(c) = &self.cells {
            if c.raster.data.len() != c.raster.w * c.raster.h * c.raster.channels {
                return bad("マス目の数が合いません");
            }
            if !c.texts.is_empty() && c.texts.len() != c.raster.w * c.raster.h {
                return bad("マス目の字の数が、マスの数と違います");
            }
        }
        if let Some(f) = &self.frames {
            let n = f.times.len();
            if n == 0 || f.at >= n || self.lead >= n {
                return bad("コマの数か、初めのコマの番号が合いません");
            }
            if !f.texts.is_empty() && f.texts.len() != n {
                return bad("コマごとの文の数が、コマの数と違います");
            }
            for t in &f.tracks {
                match self.unit(t.target, t.part) {
                    None => return bad(&format!("コマの相手 {:?}・{:?} がありません", t.target, t.part)),
                    Some(u) if u * n != t.data.len() => {
                        return bad(&format!("コマの数が合いません（{:?}・{:?}: {} 個 × {n} コマのはずが {} 個）", t.target, t.part, u, t.data.len()));
                    }
                    _ => {}
                }
            }
        }
        if self.images.iter().any(|m| m.data.len() != m.w * m.h) {
            return bad("小窓の図の数が合いません");
        }
        for g in &self.graphs {
            if g.series.iter().any(|s| s.ys.len() != g.xs.len()) {
                return bad(&format!("小さなグラフ「{}」の横と縦の数が違います", g.title));
            }
            if g.follow == Follow::Frames && self.frames.is_none() {
                return bad(&format!("小さなグラフ「{}」が追うコマがありません", g.title));
            }
        }
        Ok(())
    }

    /// 見出し（JSON）と数の列にする。`over` はふつうの図形の上に重ねる絵か（[`crate::views::Shaped::Over`]）。
    /// 座標は今の基準点（[`crate::origin`]）を引いて `f32` にする
    pub fn pack(&self, over: bool) -> Packed {
        let mut p = Packer::default();
        let lines = self.lines.iter().map(|l| p.layer(l)).collect::<Vec<_>>();
        let points = self.points.iter().map(|l| p.layer(l)).collect::<Vec<_>>();
        let fills = self.fills.iter().map(|l| p.layer(l)).collect::<Vec<_>>();
        let arrows = {
            let (at, n) = p.coords(self.arrows.iter().flat_map(|a| [a.from, a.to]).flatten());
            let items = self.arrows.iter().map(|a| obj(&[("role", text(a.role.name())), ("tone", a.tone.to_string()), ("tag", text(&a.tag))]));
            obj(&[("at", at.to_string()), ("n", n.to_string()), ("items", arr(items))])
        };
        let cells = self.cells.as_ref().map_or("null".into(), |c| p.cells(c, &self.cell_style));
        let images = self.images.iter().map(|m| p.image(m)).collect::<Vec<_>>();
        let frames = self.frames.as_ref().map_or("null".into(), |f| p.frames(f));
        let graphs = self.graphs.iter().map(|g| p.graph(g)).collect::<Vec<_>>();
        let surface = self.surface.as_ref().map_or("null".into(), |s| p.surface(s));
        let labels = self.labels.iter().map(|l| obj(&[("at", nums(&l.at)), ("text", text(&l.text)), ("role", text(l.role.name()))]));
        let handles = self.handles.iter().map(|h| obj(&[("at", nums(&h.at)), ("write", arr(h.write.iter().map(write_json))), ("within", h.within.map_or("null".into(), |w| nums(&w)))]));
        let head = obj(&[
            ("feature", text(self.feature)),
            ("over", over.to_string()),
            ("notes", arr(self.notes.iter().map(|s| text(s)))),
            ("problem", self.problem.as_deref().map_or("null".into(), text)),
            ("lines", arr(lines)),
            ("points", arr(points)),
            ("fills", arr(fills)),
            ("arrows", arrows),
            ("cells", cells),
            ("images", arr(images)),
            ("labels", arr(labels)),
            ("frames", frames),
            ("lead", self.lead.to_string()),
            ("graphs", arr(graphs)),
            ("band", self.band.to_string()),
            ("handles", arr(handles)),
            ("surface", surface),
            ("errors", self.errors.as_ref().map_or("null".into(), errors_json)),
            ("actions", arr(self.actions.iter().map(action_json))),
            ("knobs", arr(self.knobs.iter().map(|k| obj(&[("key", text(k.key)), ("name", text(&k.name)), ("value", num(k.value)), ("slider", k.slider.as_deref().map_or("null".into(), text))])))),
            ("keep", obj(&self.keep.iter().map(|(k, v)| (k.as_str(), text(v))).collect::<Vec<_>>())),
        ]);
        Packed { head, data: p.data }
    }
}

/// 画面へ渡す形（[`Scene::pack`]）: 見出しの JSON と、全部の数を並べた 1 本の列（見出しの `at`・`n` が、その中の始まりと数）
#[derive(Debug, Clone, Default)]
pub struct Packed {
    pub head: String,
    pub data: Vec<f32>,
}

#[derive(Default)]
struct Packer {
    data: Vec<f32>,
}

impl Packer {
    /// 座標（基準点を引く）。始まりと数
    #[inline]
    fn coords(&mut self, v: impl Iterator<Item = f64>) -> (usize, usize) {
        let at = self.data.len();
        self.data.extend(v.enumerate().map(|(k, x)| crate::origin::pos32(x, k % 3)));
        (at, self.data.len() - at)
    }

    /// 座標でない数
    fn plain(&mut self, v: impl Iterator<Item = f64>) -> (usize, usize) {
        let at = self.data.len();
        self.data.extend(v.map(|x| x as f32));
        (at, self.data.len() - at)
    }

    /// 曲面の見方。単位球の座標は、図の基準点を引かずにそのまま渡す
    fn surface(&mut self, s: &SurfaceView) -> String {
        let mut list = |layers: &[Layer]| {
            arr(layers.iter().map(|l| {
                let span = self.plain(l.points.iter().copied());
                self.layer_at(l, span)
            }).collect::<Vec<_>>())
        };
        let (lines, points, fills) = (list(&s.lines), list(&s.points), list(&s.fills));
        obj(&[
            ("names", arr(s.names.iter().map(|n| text(n)))),
            ("ranges", arr(s.ranges.iter().map(|(a, b)| nums(&[*a, *b])))),
            ("at", nums(&s.at)),
            ("patch", num(s.patch)),
            ("lines", lines),
            ("points", points),
            ("fills", fills),
        ])
    }

    fn image(&mut self, m: &Image) -> String {
        let (at, n) = self.plain(m.data.iter().map(|&v| f64::from(v)));
        obj(&[
            ("name", text(m.name)),
            ("w", m.w.to_string()),
            ("h", m.h.to_string()),
            ("rect", nums(&m.rect)),
            ("range", nums(&[m.range.0, m.range.1])),
            ("at", at.to_string()),
            ("n", n.to_string()),
        ])
    }

    fn layer(&mut self, l: &Layer) -> String {
        let span = self.coords(l.points.iter().copied());
        self.layer_at(l, span)
    }

    /// 座標を置いた場所 (始まり, 数) の層
    fn layer_at(&mut self, l: &Layer, (at, n): (usize, usize)) -> String {
        let (vat, vn) = self.plain(l.values.iter().map(|&v| f64::from(v)));
        obj(&[
            ("role", text(l.role.name())),
            ("tone", l.tone.to_string()),
            ("name", text(&l.name)),
            ("at", at.to_string()),
            ("n", n.to_string()),
            ("values", if vn == 0 { "null".into() } else { span(vat, vn) }),
            ("range", l.range.map_or("null".into(), |(a, b)| nums(&[a, b]))),
            ("palette", text(l.palette.name())),
            ("pieces", arr(l.pieces.iter().map(u32::to_string))),
            ("tags", arr(l.tags.iter().map(|s| text(s)))),
            ("pick", text(&l.pick)),
            ("sheets", l.sheets.max(1).to_string()),
            ("grid", l.grid.map_or("null".into(), |g| arr(g.map(|n| n.to_string())))),
            ("density", l.density.map_or("null".into(), |d| nums(&[d.gap[0], d.gap[1], d.columns as f64]))),
        ])
    }

    fn cells(&mut self, c: &Cells, style: &CellStyle) -> String {
        let r = &c.raster;
        let (at, n) = self.plain(r.data.iter().map(|&v| f64::from(v)));
        let kind = match r.kind {
            RasterKind::Value | RasterKind::Streak => "value",
            RasterKind::Class | RasterKind::Quotient => "class",
            RasterKind::Count => "count",
        };
        obj(&[
            ("kind", text(kind)),
            ("w", r.w.to_string()),
            ("h", r.h.to_string()),
            ("rect", nums(&r.rect)),
            ("channels", r.channels.to_string()),
            ("at", at.to_string()),
            ("n", n.to_string()),
            ("labels", arr(r.labels.iter().map(|s| text(s)))),
            ("range", style.range.map_or("null".into(), |(a, b)| nums(&[a, b]))),
            ("pick", style.pick.as_ref().map_or("null".into(), |p| arr(p.iter().map(|k| text(k))))),
            ("unit", text(style.unit)),
            ("over", style.over.to_string()),
            ("numbers", c.numbers.to_string()),
            ("texts", arr(c.texts.iter().map(|s| text(s)))),
            (
                "index",
                c.index.as_ref().map_or("null".into(), |i| {
                    let pair = |p: &[i64; 2]| arr(p.iter().map(i64::to_string));
                    obj(&[("first", pair(&i.first)), ("right", pair(&i.right)), ("up", pair(&i.up))])
                }),
            ),
        ])
    }

    fn frames(&mut self, f: &Frames) -> String {
        let (at, n) = self.plain(f.times.iter().copied());
        let tracks = f
            .tracks
            .iter()
            .map(|t| {
                let (layer, index) = match t.target {
                    Target::Lines(k) => ("lines", k),
                    Target::Points(k) => ("points", k),
                    Target::Fills(k) => ("fills", k),
                    Target::Arrows => ("arrows", 0),
                    Target::Cells => ("cells", 0),
                };
                let (part, axis) = match t.part {
                    Part::All => ("all", 0),
                    Part::Axis(a) => ("axis", a),
                    Part::Values => ("values", 0),
                    Part::Raised => ("raised", 0),
                    Part::Shown => ("shown", 0),
                };
                // 動く座標も基準点を引く
                let (at, n) = match t.part {
                    Part::All => self.coords(t.data.iter().copied()),
                    Part::Axis(a) => {
                        let at = self.data.len();
                        self.data.extend(t.data.iter().map(|&x| crate::origin::pos32(x, a as usize)));
                        (at, t.data.len())
                    }
                    Part::Values | Part::Raised | Part::Shown => self.plain(t.data.iter().copied()),
                };
                obj(&[
                    ("layer", text(layer)),
                    ("index", index.to_string()),
                    ("part", text(part)),
                    ("axis", axis.to_string()),
                    ("at", at.to_string()),
                    ("n", n.to_string()),
                ])
            })
            .collect::<Vec<_>>();
        obj(&[
            ("name", text(&f.name)),
            ("times", span(at, n)),
            ("start", f.at.to_string()),
            ("tracks", arr(tracks)),
            ("texts", arr(f.texts.iter().map(|s| text(s)))),
        ])
    }

    fn graph(&mut self, g: &MiniSeries) -> String {
        let (at, n) = self.plain(g.xs.iter().copied());
        let series = g
            .series
            .iter()
            .map(|s| {
                let (at, n) = self.plain(s.ys.iter().copied());
                obj(&[("name", text(&s.name)), ("ys", span(at, n))])
            })
            .collect::<Vec<_>>();
        obj(&[
            ("title", text(&g.title)),
            ("xs", span(at, n)),
            ("series", arr(series)),
            ("log", arr(g.log.iter().map(bool::to_string))),
            (
                "follow",
                match g.follow {
                    Follow::None => "null".into(),
                    Follow::Frames => text("frames"),
                    Follow::At(x) => num(x),
                },
            ),
        ])
    }
}

/// 誤差の図（点の数が少なく、10⁻³⁰⁰ のような誤差も渡すので、数の列でなく見出しに書く）
fn errors_json(e: &ErrorPlot) -> String {
    let pair = |p: Option<(f64, f64)>| p.map_or("null".into(), |(a, b)| nums(&[a, b]));
    let curves = e.curves.iter().map(|c| {
        obj(&[
            ("name", text(&c.name)),
            ("xs", nums(&c.xs)),
            ("logs", nums(&c.logs)),
            ("levels", arr(c.levels.iter().map(u8::to_string))),
            ("range", pair(c.range)),
            ("fit", pair(c.fit)),
            ("order", num(c.order.unwrap_or(f64::NAN))),
        ])
    });
    obj(&[
        ("across", text(&e.across)),
        ("step", e.step.to_string()),
        ("semi", e.semi.to_string()),
        ("own", e.own.to_string()),
        ("range", pair(e.range)),
        ("now", num(e.now.unwrap_or(f64::NAN))),
        ("truth", nums(&e.truth)),
        ("guides", nums(&e.guides)),
        ("curves", arr(curves.collect::<Vec<_>>())),
    ])
}

fn write_json(w: &Write) -> String {
    match w {
        Write::None => "null".into(),
        Write::Number(k) => obj(&[("number", k.to_string())]),
        Write::Setting(s) => obj(&[("setting", text(s))]),
        Write::Share(s, a, b) => obj(&[("share", arr([text(s), num(*a), num(*b)]))]),
        Write::ShareOf(n, s, a, b) => obj(&[("share", arr([text(s), num(*a), num(*b)])), ("of", text(n))]),
        Write::Param(s) => obj(&[("param", text(s))]),
        Write::Turn(s) => obj(&[("turn", text(s))]),
        Write::Slide { key, value, slope, range, around } => {
            obj(&[("slide", text(key)), ("value", num(*value)), ("slope", nums(slope)), ("range", nums(&[range.0, range.1])), ("around", around.to_string())])
        }
    }
}

fn action_json(a: &Action) -> String {
    let (what, value) = match &a.what {
        Act::Append(s) => ("append", text(s)),
        Act::Replace(s) => ("replace", text(s)),
        Act::AddRows(v) => ("rows", arr(v.iter().map(|s| text(s)))),
        Act::Set(k, v) => ("set", arr([text(k), text(v)])),
        Act::PutItem(k, v) => ("put", arr([k.to_string(), text(v)])),
        Act::DropItem(k) => ("drop", k.to_string()),
        Act::Number(k, v) => ("number", nums(&[*k as f64, *v])),
        Act::Zoom(z) => ("zoom", nums(z)),
        Act::Copy(s) => ("copy", text(s)),
        Act::PutMember(n, v) => ("member", arr([text(n), text(v)])),
    };
    obj(&[("label", text(&a.label)), (what, value)])
}

/// JSON の数（有限でなければ `null`）
fn num(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

fn nums(v: &[f64]) -> String {
    arr(v.iter().map(|&x| num(x)))
}

fn span(at: usize, n: usize) -> String {
    format!("[{at},{n}]")
}

fn arr(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

fn obj(fields: &[(&str, String)]) -> String {
    let inner = fields.iter().map(|(k, v)| format!("{}:{v}", text(k))).collect::<Vec<_>>();
    format!("{{{}}}", inner.join(","))
}

/// JSON の文字列
pub(crate) fn text(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_text_is_escaped() {
        assert_eq!(text("a\"b\\c\nd\u{1}"), "\"a\\\"b\\\\c\\nd\\u0001\"");
        assert_eq!(num(f64::NAN), "null");
        assert_eq!(num(1.5), "1.5");
    }

    #[test]
    fn check_finds_wrong_lengths() {
        let mut s = Scene::new("試し");
        assert!(s.check().is_ok());
        let k = s.line(Layer::new(Role::Main, &[[0.0; 3], [1.0; 3]]));
        assert!(s.check().is_ok());
        s.frames = Some(Frames { times: vec![0.0, 1.0], tracks: vec![Track { target: Target::Lines(k), part: Part::Axis(1), data: vec![0.0; 4] }], ..Default::default() });
        assert!(s.check().is_ok());
        s.frames.as_mut().unwrap().tracks[0].data.pop();
        assert!(s.check().unwrap_err().contains("コマの数"));
        s.frames = None;
        s.lines[0].values = vec![0.0; 3];
        assert!(s.check().is_err());
        s.lines[0].values.clear();
        s.fill(Layer::new(Role::Main, &[[0.0; 3]; 4]));
        assert!(s.check().unwrap_err().contains("三角形"));
    }
}
