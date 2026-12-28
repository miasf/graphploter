// 分野ごとの見方の絵（文書 25 の 2.1）: 計算エンジンの `scene_head`（JSON）と数の列（Float32Array 1 本）を読む形。
// 作る側は core/src/scene.rs の `Scene::pack`（鍵の名前は同じにする）。絵の部品（FV0b の sceneLayer.ts・ViewPanel.svelte）と機能の部品が使う。

/** 数の列の中の場所: [始まり, 数] */
export type Span = [number, number]

/** 役目（色・太さ・丸の塗りは画面が決める）。closed は含む端の点 ●、open は含まない端の点 ○ */
export type SceneRole = 'main' | 'aux' | 'faint' | 'result' | 'warn' | 'closed' | 'open'

/** 頂点ごとの値の塗り方。phase は偏角の色の輪（値は 0〜1 で 1 周） */
export type ScenePalette = 'value' | 'diverging' | 'class' | 'phase'

/** 線・点・三角形の 1 層。座標は数の列の at から n 個（3 つずつ x, y, z。ほかの図形と同じ基準点からの差。線は NaN で切る） */
export interface SceneLayer {
  role: SceneRole
  /** 色の番号。0 なら行の色、1, 2, … はほかの色（小さなグラフの系列の番号と同じ色） */
  tone: number
  /** 凡例の名前（空なら出さない） */
  name: string
  at: number
  n: number
  /** 頂点ごとの値（無ければ 1 色） */
  values: Span | null
  /** 値の色の範囲（無ければ最小〜最大） */
  range: [number, number] | null
  palette: ScenePalette
  /** かたまりの始まりの頂点の番号（写し 1 枚ごと）と、かたまりごとの札（たたくと出る） */
  pieces: number[]
  tags: string[]
  /** たたいたかたまりの番号を書き込む設定（item.view）の鍵（空なら書き込まない） */
  pick: string
  /** 重なって見える面の枚数（平行な面の列。3D の塗りの 1 枚の濃さを決める。sceneColors.ts の sheetAlpha） */
  sheets?: number
  /** 格子の面 [横の数, 縦の数]（塗りの層だけ）: 座標と値は三角形の頂点でなく格子の点。三角形は画面が張る */
  grid?: [number, number] | null
  /** 点の集まりを濃さの図で描く（2D の点の層だけ）: [横の列の間隔, 縦の列の間隔, 列の数]（列の並ばない向きは 0）。
   *  線の層にあれば、濃さの図に足す線（values は頂点ごとの明るさ） */
  density?: [number, number, number] | null
}

export interface SceneCells {
  kind: 'value' | 'class' | 'count'
  w: number
  h: number
  /** [x0, x1, y0, y1] */
  rect: [number, number, number, number]
  channels: number
  at: number
  n: number
  /** 番号ごとの名前（凡例） */
  labels: string[]
  /** 値の色の範囲（無ければ最小〜最大）。kind が value でチャンネルが 2 つなら、2 つ目は確かさ（0 は地の色へ薄く） */
  range?: [number, number] | null
  /** たたいた所の横・縦の座標を書き込む設定（item.view）の鍵 */
  pick?: [string, string] | null
  /** マスの札の、値の後ろに付ける字（「 dB」） */
  unit?: string
  /** この行のふつうの塗り（値の色・領域）の代わりに出すか（2D。Viewer がふつうの塗りを隠す） */
  over?: boolean
  /** マスが大きく見えるとき、値を数で書くか */
  numbers: boolean
  /** 数の代わりに書く短い字（空か、マスの数。下の行から） */
  texts: string[]
  /** 左下のマスの番号 (i, j) と、右・上に 1 マス進んだときの増え */
  index: { first: [number, number]; right: [number, number]; up: [number, number] } | null
}

/** コマごとに変わる数: コマ k の分は at + k × (n ÷ コマの数) から */
export interface SceneTrack {
  layer: 'lines' | 'points' | 'fills' | 'arrows' | 'cells'
  index: number
  /** all: 座標の全部、axis: 座標 1 つ（axis の番号）だけ、values: 頂点（マス）ごとの値、raised: 高さ z（元の座標）と値の両方、shown: 見せる頂点の [始まり, 数] */
  part: 'all' | 'axis' | 'values' | 'raised' | 'shown'
  axis: number
  at: number
  n: number
}

export interface SceneFrames {
  /** 何が動くか（「t」「歩」） */
  name: string
  times: Span
  /** 層に入っている絵が何番目のコマか */
  start: number
  tracks: SceneTrack[]
  /** コマごとの文（空か、コマの数） */
  texts: string[]
}

export interface SceneGraph {
  title: string
  xs: Span
  /** 値の無い所は NaN */
  series: { name: string; ys: Span }[]
  /** 横・縦を対数の目盛りで始めるか */
  log: [boolean, boolean]
  /** 今の位置の線: ▶ のコマの時刻・決まった位置・無し */
  follow: 'frames' | number | null
}

/**
 * つかんだ点の座標 1 つの書き込む先: 行の中の k 番目の数・item.view の鍵・スライダーの名前・商の貼った形の上の点のスライダーの名前
 * （つまんだ所を計算エンジンが元の値に戻す。文書 27 の NQ4）・無し。share は、鍵と下端・上端（座標でなく、その間の割合 0〜1 を書く。文書 28 の代表点）。
 * of があれば、この行でなく、その名前を決める行の設定に書く（リーマン和の短冊の上の代表点）
 */
export type SceneWrite = { number: number } | { setting: string } | { share: [string, number, number]; of?: string } | { param: string } | { turn: string } | SceneSlide | null

/** 曲面の上の点（views/sphere.ts の slideValue）: ⚙ の鍵 slide に、今の値 + 点の動いた分と slope の内積を書く。around は両端がつながる向き */
export interface SceneSlide {
  slide: string
  value: number
  slope: [number, number, number]
  range: [number, number]
  around: boolean
}

/** 曲面の行に重ねる絵の、選んだ点（名前・範囲・今の値）と、小窓の単位球に描くもの（座標は球の中心が原点。文書 30 の DF6） */
export interface SceneSurface {
  names: string[]
  ranges: [number, number][]
  at: number[]
  /** 法線を写した範囲の大きさ（面の広がりとの割合。写していなければ 0） */
  patch: number
  lines: SceneLayer[]
  points: SceneLayer[]
  fills: SceneLayer[]
}

/** 誤差の図の 1 本（文書 30 の DF5。core/src/scene.rs の ErrorCurve） */
export interface SceneErrorCurve {
  /** 名前（1 本だけなら空） */
  name: string
  /** 番号か刻み（粗い側から） */
  xs: number[]
  /** 誤差の絶対値の、10 を底にした対数（0・値なしは null） */
  logs: (number | null)[]
  /** 0 数えられるが使わない・1 当てはめに使った・2 丸めの底・3 細かくしすぎて増える所・4 描けない */
  levels: number[]
  range: [number, number] | null
  /** 直線（傾き, 切片）。横は、両対数なら横の対数、縦だけの対数なら横の値 */
  fit: [number, number] | null
  order: number | null
}

/** 誤差の図 */
export interface SceneErrors {
  /** 横の量の名前 */
  across: string
  /** 横が刻み（小さいほど細かい）か */
  step: boolean
  /** 縦だけ対数か */
  semi: boolean
  /** 範囲を ⚙ で選んでいるか */
  own: boolean
  range: [number, number] | null
  now: number | null
  truth: number[]
  guides: number[]
  curves: SceneErrorCurve[]
}

/** 式の下のボタン（どれか 1 つの鍵だけがある。式は LaTeX） */
export type SceneAction = { label: string } & (
  | { append: string }
  | { replace: string }
  | { rows: string[] }
  | { set: [string, string] }
  /** 行の点の並び `[…]` の k 番目（0 から）の前に数を入れる・k 番目を消す（views/partitionText.ts） */
  | { put: [number, string] }
  | { drop: number }
  /** 行の中の k 番目の数（計算エンジンの数え方）を書き換える */
  | { number: [number, number] }
  /** 表示範囲を、中心 (x, y, z)・半分の幅 h にする [x, y, z, h]（ViewNotes が、押した後の「元の範囲に戻す」も同じ場所に出す） */
  | { zoom: [number, number, number, number] }
  /** 式の文（LaTeX）を写す */
  | { copy: string }
  /** 名前（空ならこの行）の行の、最後の波括弧の並びに元を書き足す（開集合の族に足りない集合。views/putMember.ts） */
  | { member: [string, string] }
)

/** 小窓の色の図 1 枚（文書 30 の DF9。機能の欄が描く）: w × h 個の値（下の行から）。座標は小窓だけのもの */
export interface SceneImage {
  name: string
  w: number
  h: number
  /** [x0, x1, y0, y1] */
  rect: [number, number, number, number]
  /** 色の範囲 */
  range: [number, number]
  at: number
  n: number
}

/** 見出し（`scene_head`） */
export interface SceneHead {
  /** 描いた機能（views/features.ts の名前。⚙ と式の下の欄を選ぶ） */
  feature: string
  /** ふつうの図形の上に重ねる絵か */
  over: boolean
  notes: string[]
  /** ボタンの付いた誤りの文 */
  problem: string | null
  lines: SceneLayer[]
  points: SceneLayer[]
  fills: SceneLayer[]
  /** 矢印。座標は 1 本 6 個（始点・終点） */
  arrows: { at: number; n: number; items: { role: SceneRole; tone: number; tag: string }[] }
  cells: SceneCells | null
  images?: SceneImage[]
  /** 図の中の札（座標は元の座標） */
  labels: { at: [number, number, number]; text: string; role: SceneRole }[]
  frames: SceneFrames | null
  /** ▶ と棒に出さない、前のほうのコマの数（商の行の「貼る」▶ に付いていくためのコマ。文書 27 の NQ4） */
  lead?: number
  graphs: SceneGraph[]
  /** 小さなグラフの 1 本目と 2 本目の間を塗るか（値の広がりの帯） */
  band?: boolean
  /** つかめる点（座標は元の座標）。within は書き込む値の下端・上端（null の端は限らない。分割の点が隣を越えないように） */
  handles: { at: [number, number, number]; write: [SceneWrite, SceneWrite, SceneWrite]; within?: [number | null, number | null] | null }[]
  surface?: SceneSurface | null
  /** 式の下の誤差の図 */
  errors?: SceneErrors | null
  actions: SceneAction[]
  /** item.view にまだ無ければ入れる値（行を作った時の表示範囲・乱数の種） */
  keep: Record<string, string>
  /** ⚙ の項目に出す、計算エンジンが読み取った名前と今の値（∀・∃ の文の ε・δ。文書 33 の TS2） */
  knobs?: SceneKnob[]
}

export interface SceneKnob {
  /** 設定（item.view）の鍵 */
  key: string
  /** 式に書いてある名前 */
  name: string
  value: number
  /** 値を決めているスライダーの名前（あれば、⚙ では見せるだけ） */
  slider: string | null
}

/** 分野ごとの見方の絵 1 つ（MeshData.scene・PlotItem.scene） */
export interface SceneData extends SceneHead {
  /** 全部の数（見出しの at・n が、この中の始まりと数） */
  data: Float32Array
}

/** 計算エンジンの答えを読む（見出しが空なら、機能の行でない） */
export function readScene(head: string, data: () => Float32Array): SceneData | null {
  if (!head) return null
  return { ...(JSON.parse(head) as SceneHead), data: data() }
}

/** 場所の数（コピーしない） */
export function part(scene: SceneData, span: Span | { at: number; n: number }): Float32Array {
  const [at, n] = Array.isArray(span) ? span : [span.at, span.n]
  return scene.data.subarray(at, at + n)
}

/** コマの数（▶ が無ければ 0） */
export function frameCount(scene: SceneData): number {
  return scene.frames ? scene.frames.times[1] : 0
}

/** コマ k の、1 つの層の数（コピーしない） */
export function frameOf(scene: SceneData, track: SceneTrack, k: number): Float32Array {
  const unit = track.n / Math.max(frameCount(scene), 1)
  const at = track.at + k * unit
  return scene.data.subarray(at, at + unit)
}

/** 絵の部品が何も無い（種類の文・注・設定だけの）答えか */
export function isBlank(scene: SceneData): boolean {
  return (
    scene.lines.length + scene.points.length + scene.fills.length + scene.arrows.items.length + scene.labels.length + scene.handles.length === 0 &&
    scene.cells === null
  )
}
