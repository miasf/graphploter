// アプリ全体で使うデータの形

import type { Cost } from './budget'
import type { Bound } from './declarations'
import type { SpanBound } from './spanRows'
import type { RangeSlider } from './abbrevRows'
import type { SceneData } from './views/scene'

/** 表示範囲（直方体） */
export interface Domain {
  xmin: number
  xmax: number
  ymin: number
  ymax: number
  zmin: number
  zmax: number
}

/** 曲面に描く格子線の設定 */
export interface GridStyle {
  enabled: boolean
  /** 各方向の線の間隔（0 なら描かない）。z 方向の線は z = f(x, y) では等高線になる */
  x: number
  y: number
  z: number
  /** 媒介変数表示の曲面で、u, v の範囲をそれぞれ何等分する線を引くか（0 なら描かない） */
  u: number
  v: number
  /** 媒介変数表示の立体で、3つ目の媒介変数の範囲を何等分するか（古い保存データには無い） */
  w?: number
  /** 線の太さ（画素） */
  width: number
}

/**
 * 複素数の値をとる陽関数の表し方（色は偏角 arg f）。
 * off: 色分けしない（実数にならない点は描かない）/ abs: 高さ |f| / re: 高さ Re f / im: 高さ Im f / arg: 高さ arg f。
 * 複素平面の図形（e^{it} など。横 Re f・奥 Im f）では、縦の軸に描くもの（off: 0 / param: 媒介変数 / abs: |f| / arg: arg f …）
 */
/**
 * 表示していない座標（w 以降）を使う式の見せ方。slice: 断面（スライダーの値 1 つ）、layers: 等値面を何枚も（範囲を等分した値ごとの図形を重ね、値で色を付ける）、
 * planes: 断面の塗り分け（表示範囲の中の平面を w = f の値で塗る）、volume: 伝達関数（値に色と不透明度を割り当てて重ね塗りする）、
 * stack: 範囲で重ねる（範囲で動かしたとき通る領域を立体で描く。次元の設定の「範囲で重ねる」を、この式だけの範囲で使う）、
 * field: 陰関数の F の値の伝達関数（F(x, y, z) = 0 の F の値を、volume と同じ描き方で塗る。表示していない座標は断面の値）、
 * fog: 霧（不等式の領域の中身を、境目の面とふたではなく霧で塗る。表示していない座標は断面の値）。
 * slice 以外では、次元の設定の「範囲で重ねる」より、式の設定を優先する
 */
export type HiddenMode = 'slice' | 'layers' | 'planes' | 'volume' | 'stack' | 'field' | 'fog'
/** 計算エンジンに渡す HiddenMode の番号の順 */
export const HIDDEN_MODE_ORDER: HiddenMode[] = ['slice', 'layers', 'planes', 'volume', 'stack', 'field', 'fog']
/** 値の色の対応表。shade は式の色の明暗 */
export type ColorMap = 'viridis' | 'turbo' | 'shade'
/**
 * 伝達関数の不透明度の形。flat: 一様、high: 値が大きいほど濃い、low: 小さいほど濃い、bands: 何枚かの値の所だけ濃い（等値面風）、
 * zero: 値 0 の近くだけ濃い（ぼやけた面。幅は 0 の面からの距離 |v| / |∇v| で決めるので、式の大きさによらず一定の厚み）、
 * abs: |値| が大きいほど濃い（正も負も。積分の図で、積分に効いている所が濃く見える）
 */
export type OpacityShape = 'flat' | 'high' | 'low' | 'bands' | 'zero' | 'abs'
/**
 * 伝達関数の重ね方。over: 手前から重ね塗り、max: 視線上の最大値（最大値投影）、min: 最小値、mean: 平均値、lift: 奥に強い値があれば手前を薄めて見せる重ね塗り。
 * max・min・mean では、視線ごとに 1 つの値の色を出し、不透明度はその値で決める
 */
export type VolumeBlend = 'over' | 'max' | 'min' | 'mean' | 'lift'
export interface HiddenStyle {
  mode: HiddenMode
  /** 断面の図に、隠れた座標を動かしたとき通る範囲の全体を薄く重ねるか（mode が slice のとき。rangeShell.ts） */
  shell?: boolean
  /** 隠れた座標を範囲で動かす見せ方の図に、今の値の切り口を重ねるか（式の下のスライダーを動かしたとき。見せ方は変えない） */
  now?: boolean
  /** 等値面の枚数（layers）・各軸の平面の枚数（planes）・濃い所の数（volume の bands）・ぼやけた面の幅（zero。格子の 0.5 マス単位） */
  count: number
  colormap: ColorMap
  opacity: OpacityShape
  /** 伝達関数の濃さ（0〜1） */
  density: number
  /** 伝達関数の重ね方（古い保存データには無い。無ければ blendOf の既定） */
  blend?: VolumeBlend
  /** 伝達関数で、値の勾配を面の法線とみなして光を当てるか（重ね塗りのとき。無ければ当てる） */
  lit?: boolean
  /**
   * 色の目盛りを対数にするか（断面の塗り分け・等値面を重ねた図形の色。無ければ等間隔）。
   * 0 の近くと大きな値の差が何桁もある式（w = 1/(x² + y² + z²) など）で、小さな値の違いも色で見分けられる
   */
  log?: boolean
}
/** 値の格子（3 変数の関数・w = f・陰関数の F の値・体積分）の描き方: shells は目盛りの値ごとの面を透けた殻で重ねる（切らずに中が見える。shellMaterial.ts）、cut は手前の角を切り開いた不透明な立体（色がそのまま値）、grains は色の粒（grains.ts）、slices は十字の点を通る 3 枚の面、fog は霧（伝達関数） */
export type VolumeLook = 'shells' | 'cut' | 'grains' | 'slices' | 'fog'
export const VOLUME_LOOKS: readonly VolumeLook[] = ['shells', 'cut', 'grains', 'slices', 'fog']
/** 切り口の深さの初めの値（0〜1） */
export const CUT_DEPTH = 0.5
/** 決めていなければ透かし（自動で切り抜かない。12-27 に利用者が決めた）。前の版で霧の設定（hidden）を変えて保存した行は、霧のまま */
export const volumeLookOf = (s: { volumeLook?: VolumeLook; hidden?: HiddenStyle }): VolumeLook => s.volumeLook ?? (s.hidden ? 'fog' : 'shells')
export const DEFAULT_HIDDEN: HiddenStyle = { mode: 'slice', count: 5, colormap: 'viridis', opacity: 'flat', density: 0.5 }

/**
 * 霧の重ね方。選んでいなければ、奥の強い値を隠さない重ね塗り（2026-12-27 から。前は手前からの重ね塗り）。次の 2 つでは手前からの重ね塗りにする:
 * 決まった値の所だけを濃くする形（値 0 の近く・何枚かの値。強さに差が無い）と、色の範囲の外を描かない w = f の霧
 * （`complex` でない mode が volume。視線がどれも範囲の端を横切るので、いちばん強い値が歩く位置だけで決まり、ざらつく）
 */
export const liftable = (h: HiddenStyle | undefined, complex = false) => h?.opacity !== 'zero' && h?.opacity !== 'bands' && (h?.mode !== 'volume' || complex)
export function blendOf(h: HiddenStyle | undefined, complex = false): VolumeBlend {
  const blend = h?.blend ?? 'lift'
  return blend === 'lift' && !liftable(h, complex) ? 'over' : blend
}

/**
 * 式の見せ方: ⚙ で選んだもの・保存したもの（`hidden`）があればそれ、無ければ既定。3 変数の関数の伝達関数で値の符号がどこでも同じ
 * （`valueSign` が 0 でない。計算エンジンが色の範囲を決めた格子の 99 % 以上）なら、不透明度の既定は「|値| が大きいほど濃い」
 * （文書 22 の RC9・D9。一様だと、範囲の外の塊が端の色の霧と同じ濃さになり、いちばん大事な所が見えない）
 */
export function hiddenOf(hidden: HiddenStyle | undefined, valueSign: number | undefined): HiddenStyle {
  return hidden ?? (valueSign ? { ...DEFAULT_HIDDEN, opacity: 'abs' } : DEFAULT_HIDDEN)
}

export type ComplexMode = 'off' | 'abs' | 're' | 'im' | 'arg' | 'param'
/** 計算エンジンに渡す ComplexMode の番号の順 */
export const COMPLEX_MODE_ORDER: ComplexMode[] = ['off', 'abs', 're', 'im', 'arg', 'param']

/** 曲面の見た目 */
/** 描画の方法（計画 12 章の G7）: 自動・メッシュ・画素ごと（GPU） */
export type RenderMode = 'auto' | 'mesh' | 'gpu'

/** 拡大の再生の中心とスライダー（文書 3 の K4。FractalOptions.zoom） */
export type FractalZoom = { re: string; im: string; param: string }

/**
 * 脱出時間の図の設定（文書 3 の F2・D3。式の ⚙）。脱出半径は計算エンジンに渡す（GPU の描き方では uniform だけが変わる）。
 * 色の周期・ずれ・内側の色は画面だけの値（計算し直さない）。無い項目は既定（256・32・0・黒）。
 * ニュートン法の図（F3）は、ずれ（根の色相を回す）・内側の色（収束しない点）と fade（明るさが半分になる回数。既定 8）を使う
 */
export type FractalOptions = {
  radius?: number
  period?: number
  shift?: number
  inside?: string
  fade?: number
  /** 深い拡大で回数を深さに合わせて増やすか（文書 3 の K4・D9。既定オン。切ったときだけ false を持つ。計算エンジンに渡す） */
  deepIter?: boolean
  /**
   * 拡大の再生（文書 3 の K4）: スライダー param の値 d で、中心 (re, im)（10 進の文字列。何百桁でもよい）に幅 10^{−d} まで拡大する。
   * スライダーを動かす・▶ で再生すると画面が付いてくる（画面だけの値）
   */
  zoom?: FractalZoom
  /** ジュリア集合の小窓を出すか（文書 3 の F4。マンデルブロ集合の形の行だけ。既定は出さない） */
  julia?: boolean
  /** 小窓の固定した点 c（Re, Im）。無ければカーソルに追従 */
  juliaC?: [number, number]
  /**
   * 見せ方（文書 3 の F5）: 始めの点の群を並べて、反復のたびに動かすか（脱出時間・ニュートン法の行。既定は固定の塗り。
   * 反復の写像の行 iterate はいつも動き）
   */
  motion?: boolean
  /** 動きの回数 t（0〜N。小数なら z_k と z_{k+1} の間を直線でつなぐ。無ければ 0） */
  t?: number
  /** 点の色: 'root' なら行き着く根の色（ニュートン法の行だけ）。無ければ始めの位置の偏角（始めの点の範囲の中心から見た向き） */
  color?: 'root'
  /** 始めの点の範囲 [x₀, x₁, y₀, y₁]（長方形・表示範囲の外も）。無ければ表示範囲に入る最大の正方形（表示範囲に付いて動く） */
  box?: [number, number, number, number]
  /** 始めの点の横・縦の数（上限なし。決めたこと 3）。無ければ 256 × 256 */
  grid?: [number, number]
  /** 2 変数のニュートン法（文書 3 の F6 の 2）の X = 0・Y = 0 の曲線と根を重ねるか（false なら重ねない。無ければ重ねる） */
  curves?: false
  // ---- 色の付け方（文書 3 の F8。fractalColor.ts。どれも画面だけの値で、計算し直さない） ----
  /** 脱出時間の外側の塗り方（無ければ回数）: RGB の周期・軌道の罠・縞の平均・偏角で 2 色 */
  outer?: 'rgb' | 'trap' | 'stripe' | 'binary'
  /** 脱出時間の内側の塗り方（無ければ単色 inside）: 最後の |z_N|・偏角 arg z_N・周期 */
  inner?: 'modulus' | 'arg' | 'period'
  /** ニュートン法・収束の図を、収束の回数だけで塗る（収束先を分けない。Nova の図の塗り方） */
  speed?: true
  /** ニュートン法・収束の図で、発散・ほかの吸引的な軌道・決まらない点を見分けて塗る */
  regions?: true
  /** 主の配色（脱出時間は外側、ニュートン法・収束は根・収束先）。用意した配色の名前か、自分で作った配色の中身。無ければ 2D の脱出時間の図は紺と橙（ESCAPE_PALETTE）・ほかは色相の環 */
  palette?: PaletteSpec
  /** 内側の配色（脱出時間の内側を値で塗るとき。無ければ主の配色）。ニュートン法・収束では、ほかの軌道（無ければ白黒） */
  insidePalette?: PaletteSpec
  /** ニュートン法・収束の発散した点の配色（無ければ虹） */
  divergePalette?: PaletteSpec
  /** 写し方: 向きを逆に・端で止める（無ければ繰り返し）・対数の目盛り（ln(1 + ν)）・段の数（無ければなめらか。上限なし）・段の輪郭の濃さ（0〜1） */
  reverse?: true
  clamp?: true
  log?: true
  steps?: number
  outline?: number
  /** RGB の周期の塗りの、3 つの成分の周期の倍率（無ければ 1, 2, 3） */
  rgb?: [number, number, number]
  /** 軌道の罠の形（無ければ点）・罠の点（無ければ計算エンジンの既定）・帯の数（距離 1 あたり。無ければ 4） */
  trap?: 'real' | 'imag' | 'cross'
  trapPoint?: [number, number]
  bands?: number
  /** 縞の平均の密度 s（無ければ 5） */
  stripe?: number
  /** IFS の点を、写像の番号の並びの色の位置で主の配色に塗る（無ければ式の色 1 色） */
  ifsPaint?: true
  // ---- 敷き詰め {p, q}（文書 3 の Y1。tilingMaterial.ts。どれも画面だけの値。配色・ずれ・逆は上の palette・shift・reverse） ----
  /** 塗り方: 'palette' なら多角形の中心と原点の多角形の中心の距離で配色（無ければ式の色の 2 色で三角形の偶奇の市松模様） */
  tileFill?: 'palette'
  /** 辺の太さ（画面の px。無ければ 1.5。0 で描かない。上限なし） */
  edge?: number
  /** 配色の周期（多角形の何層で 1 周か。無ければ 6。上限なし） */
  tilePeriod?: number
  /**
   * 3D のフラクタル（メンガーのスポンジ・マンデルバルブ）の面の塗り方（文書 3 の I2。deMaterial.ts）: 光線の歩数か、当たった点の軌道の罠の値を主の配色に写す。
   * 無ければ式の色を歩数で暗くする（I3 の既定）。周期（歩数の何歩で 1 周。無ければ 128）・ずれ・帯の数・写し方は F8 と同じ項目
   */
  paint3d?: 'steps' | 'trap'
}

/** 配色の色の止まり（位置 0〜1・#rrggbb。文書 3 の F8 の 7） */
export type PaletteStop = [number, string]
/** 配色: 用意した配色の名前（fractalColor.ts の PALETTE_PRESETS）か、自分で作った配色の中身（共有リンクで相手の手元に無くても同じ色で開く） */
export type PaletteSpec = string | { name?: string; stops: PaletteStop[] }

/** ベクトル場の見た目（計画 M8・文書 4 の B3）。古い保存データには無い項目がある */
export type FieldOptions = {
  /** 各軸の矢印の数（無ければ 3D で 9、2D で 18） */
  count?: number
  /** 矢印の長さをそろえるか */
  unit?: boolean
  /** 流線の始点の各軸の数（0 なら描かない） */
  stream?: number
  /** 描き方（D8）: 矢印（無ければこれ）・LIC・LIC と矢印。LIC は 2D 表示だけ */
  draw?: 'arrows' | 'lic' | 'both'
  /** LIC のたどる歩数（片側。5〜60、無ければ 20） */
  licLength?: number
  /** LIC を白黒だけで塗る（無ければ大きさ |F| の色を重ねる） */
  licMono?: boolean
  /** 2D で、面に垂直な成分を色にしない（無ければ色にする: 手前が赤・奥が青。文書 10 の SL8。成分が 3 つの場だけ効く） */
  normalOff?: boolean
}

/**
 * 像集合の重なりの回数の色分け（文書 13 の MP0・D9）。mode: 自動（無ければ。2 重以上が見つかったときだけ塗る）・いつも・しない。
 * signed: 向きを付けて数える（写像度。裏返った所は灰色の段）。保存する
 */
export type MultiplicityOptions = { mode?: 'on' | 'off'; signed?: boolean }
/**
 * 関係の判定（文書 13 の RL7・D3・D6）。judge: 無ければ自動（⇔・矢印・台つき・記号の名前と、ほかの行で x R y として使われた名前）、
 * 'on' はいつも、'off' は出さない。witness: 反例の印を出す性質の番号（0〜9。情報の行の ✗ の語を押した。保存しない）
 */
/**
 * 関係の ⚙（文書 13 の RL7・RL8・FN1）。judge: 判定（無ければ自動）、witness: 反例の印の性質、counts: 「写像か」の色分け、
 * view: 有限集合の見せ方（無ければ格子の点）
 */
export type RelationOptions = { judge?: 'on' | 'off'; witness?: number; counts?: RelationCounts; view?: RelationView }
/**
 * 有限集合の関係の見せ方（文書 13 の FN1〜FN3）。無ければ格子の点（像・逆像の行は数直線の点）。'digraph' 有向グラフ、'closure' 有向グラフに推移閉包を破線で足す、
 * 'hasse' ハッセ図（半順序だけ）、'arrows' 矢印図（台 A × B の左右を列に並べる。FN3）。保存する
 */
export type RelationView = 'digraph' | 'closure' | 'hasse' | 'arrows'
/**
 * 「写像か」の色分け（文書 13 の RL8・D7）。無ければ自動（矢印・台つきの定義で、y が 0 個か 2 個以上の x があるときだけ）、
 * 'x' は x ごと（縦線）、'y' は y ごと（横線。単射・全射）、'off' は出さない。保存する
 */
export type RelationCounts = 'x' | 'y' | 'off'

export interface PlotStyle {
  color: string
  visible: boolean
  /**
   * 線形写像の行 x ↦ A x の設定（文書 14 の LX1）。morph: 移行 s（0〜段の数。無ければ段の数 = 最後まで写した絵）、
   * hide: 出さない役のビット（1 << 役の番号。linearLayer.ts の ROLE）、show: 既定で出さない役のうち出すもの（LX2〜LX4）、
   * path: 動かし方（LX9。無ければ自動）、staged: 順に写す（LX7）。保存する。Viewer は hide を読む
   */
  linear?: { morph?: number; hide?: number; show?: number; path?: 'auto' | 'straight' | 'turn'; staged?: boolean }
  /** 脱出時間の図の設定（文書 3 の F2・D3。⚙。無い項目は既定）。保存する。Viewer は色の 3 つを読む */
  fractal?: FractalOptions
  /** ベクトル場の見た目（Viewer は LIC の白黒だけを読む） */
  field?: FieldOptions
  /** FTLE（Viewer は塗り方だけを読む） */
  ftle?: FtleOptions
  /** 像集合の重なりの回数の色分け（文書 13 の MP0。Viewer は signed だけを読む） */
  multiplicity?: MultiplicityOptions
  /** FTLE のなめらかな色の両端の値と、塗っている向き（計算の結果。⚙ の色の帯に出す。保存しない） */
  ftleRange?: { lo: number; hi: number; backward: boolean }
  limitSourceHidden?: boolean
  /** 等角写像と分かって、既定の線の太さを細く（3 → 2）した（2 回目からは変えない。利用者が 3 に戻せるように） */
  conformalThin?: boolean
  limitValueHidden?: boolean
  /** 面の不透明度（0〜1）。0 にすると格子線だけの曲面になる */
  opacity: number
  /** 曲面の裏側の色（#rrggbb）。無ければ、表の色を暗くした色。3D 表示の曲面だけ。保存する */
  backColor?: string
  grid: GridStyle
  /** 曲線の太さ（画素） */
  lineWidth: number
  /** 表示していない座標の見せ方（値の色の対応表・伝達関数の不透明度は、計算し直さずに変える） */
  hidden?: HiddenStyle
  /**
   * 値の塗り（3 変数の関数・2D の断面の値の塗り。文書 10 の SL3・2.6）の色の範囲を手で書いたもの [最小, 最大]（⚙ の欄）。
   * 無ければ計算エンジンが設定の箱の全体の値の 1 %〜99 % で決めた範囲。計算し直さずに変わる。保存する
   */
  paintRange?: [number, number]
  /** 残りの引数のスライダーを動かしても色の基準が変わらないように、画面で決めた範囲（multiRow.ts。保存しない。paintRange が先） */
  paintShared?: [number, number]
  /**
   * 3 変数の関数の伝達関数の値の符号（文書 22 の RC9。計算エンジンの value_sign）: 色の範囲を決めた格子の 99 % 以上が正なら 1、負なら −1。
   * 無ければ（符号が混じる・伝達関数でない）省略。不透明度の形の既定を決める（`hiddenOf`）。保存しない
   */
  valueSign?: number
  /**
   * 断面の積分のグラフ A(c)（文書 10 の SL6・D6。⚙ の入・切）。無ければ既定（3 重積分の行で入、不等式の領域・3 変数の関数で切）。保存する
   */
  sliceGraph?: boolean
  /** 描画の方法（無ければ自動） */
  render?: RenderMode
  /** 積分の図の値の色（0 を中心にした符号付きの色 signed・等値線で塗る） */
  valueColor?: boolean
  /**
   * 色の段（文書 12 の IV2）: およその段の数（4〜16）。値の色・2D の塗り分け・曲率の色を、きりの良い値で区切った段で塗り、
   * 境に細い線を引く。0・無しはなめらか。計算し直さずに変わる。保存する
   */
  bands?: number
  /**
   * 高さの色（文書 12 の IV3）: z = f(x, y) の曲面（3D）・2D の塗り分けを、高さ（値）で色の対応表で塗る。虹色は選べない（D6）。
   * 色の範囲は図形の高さのうち縦の表示範囲に入るものの最小〜最大（発散型は ±最大。D7）。無ければ今まで（3D は式の色 1 色、2D は式の色の明暗）。保存する
   */
  heightColor?: HeightColor
  /** 値で塗る図の配色（どの図でも同じ選び方。valueRamp.ts）。無ければ、その図の今までの配色 */
  valueColors?: { palette: PaletteSpec; reverse?: boolean; zero?: boolean }
  /** 値の格子の描き方（volumeLookOf）と、切り口の深さ */
  volumeLook?: VolumeLook
  cutDepth?: number
  /** ⚙ の値（Viewer は、3 枚の断面の十字の点だけを読む。tripleSlices.ts の crossOf） */
  view?: Record<string, number | string | boolean>
  /** 高さの色の範囲を借りる行の id（幕と曲面で色をそろえる。IV6）。無ければ自分の高さの範囲 */
  heightRangeOf?: number
  /**
   * 面を、ほぼ同じ所にある線・幕より奥に描く（深さをずらす。IV6 の被積分関数の曲面: 持ち上げ 0 で平らになった曲面が、その上に引く経路・幕の縁を隠さないように）
   */
  behind?: boolean
  /**
   * 面を、ちょうど重なる面より奥に描く（深さをずらすだけ。behind と違い、縁の線の濃さは変えない）。積分の図の経路・領域（半透明の V など）:
   * 境界を値の色で塗った面や、ほかの行の積分の図と同じ所に重なり、描く順が揺れて斑点になっていた（ガウスの発散定理の殻。2026-12-09）
   */
  under?: boolean
  /** 面を、ちょうど重なる面より手前に描く（深さをずらす。IV7 の 2 重積分の断面: 立体の x = x₀ の面に負けないように） */
  front?: boolean
  /** 軌跡の行（文書 6 の L2）の作図の線（名前付きの点と線分）を描くか（⚙。無ければ描く）。計算し直さずに変わる。保存する */
  locusConstruction?: boolean
  /**
   * 持ち上げ λ（0〜1。IV3）: 3D 表示で z = f(x, y) の曲面を、基準の高さ z₀ から縦に λ 倍して描く（0 で色の付いた平面、1 で曲面）。
   * 無ければ 1（今と同じ）。一度でも動かした行は、高さを広く作る（integral_view_style の tall）。z = f の行は保存する
   */
  lift?: number
  /**
   * 線積分の幕（文書 12 の IV4）: 値の色の曲線（節の位置と節ごとの値）を、高さが値の帯の形の幕として描く（Viewer が節の列から組み立てる。
   * curtain.ts）。e は幕を立てる向き（単位ベクトル）。inPlane は曲線が座標の平面の上にあるか（IV5 の D10。座標軸の上に広げる。偽なら始点の接線の向きに広げる）。
   * 積分を描くための行だけ（保存しない）
   */
  curtain?: { e: [number, number, number]; inPlane?: boolean }
}

/** 高さの色の対応表（D6: viridis・式の色の明暗・発散型（0 が白）。虹色は入れない） */
export type HeightColor = 'viridis' | 'shade' | 'signed'

/** 媒介変数の範囲。媒介変数の名前（t, u, v, t1, …）→ [最小, 最大]（入力欄の LaTeX のまま。2π などの式も書ける） */
export type ParamRanges = Record<string, [string, string]>

/** 媒介変数の範囲の長さ。u, v は1つ目・2つ目、w は3つ目（立体のときだけ）。
 *  媒介変数が4つ以上の図形では、面ごとに 0〜1 にそろえてあるので u = v = 1、w = 0（3つ目の線は引かない） */
export interface ParamSpan {
  u: number
  v: number
  w?: number
}

/** 座標空間の設定（4次元以上のとき、どの座標を表示し、残りをどの値で固定するか） */
export interface Space {
  /** 次元（3 以上） */
  dims: number
  /** 画面の横・奥・縦の軸に表示する座標の番号（0: x, 1: y, 2: z, 3: w, 4: w₂, …） */
  axes: [number, number, number]
  /** 各座標の断面の値（表示していない座標だけが使われる） */
  slice: number[]
  /** 断面のスライダーの範囲 */
  sliceMin: number
  sliceMax: number
  /** 各座標を「範囲で重ねる」なら [最小, 最大]（LaTeX の式。パラメータも使える）、断面なら null
   *  （表示していない座標だけが使われる） */
  ranges: ([string, string] | null)[]
  /** 範囲を何等分して重ねるか */
  samples: number
  /** 回転角（度）。座標の組 (0,1), (0,2), …, (0,n−1), (1,2), … の順に nC2 個 */
  rotation: number[]
  /** 回転の中心 */
  center: number[]
  /** 4次元の遠近法の強さ（0〜100。0 なら平行な射影）。射影で描く図形（媒介変数表示・回した陽関数）だけに効く */
  perspective: number
  /**
   * 2D の断面の平面（文書 10 の SL2。画面のどの軸に垂直な平面か。2 = 縦（xy 平面）、0 = 横（yz）、1 = 奥（zx））。
   * 3D の切り口とは別（D5）。無ければ 2（lib/flatSlice.ts の planeOf）
   */
  flatPlane?: 0 | 1 | 2
  /** 2D の切り口の、平面ごとの位置（縦の座標の値。無ければ 0。flatSlice.ts の positionsOf） */
  flatPos?: [number, number, number]
  /**
   * 2D の切り口の面の傾き [θ, φ]（度。文書 10 の SL10）: 今の平面の縦の軸を、φ の向きに θ だけ倒した向きが面の法線。
   * 無ければ [0, 0]（今の平面のまま。flatTilt.ts の tiltOf）。平面ごとには持たない（今の平面の縦から測る）
   */
  flatTilt?: [number, number]
  /** 面の式の欄に書いた文字（表示だけ。D17）。スライダーを動かしたら消す（無ければ今の面の式を灰色で出す） */
  flatPlaneText?: string
  /**
   * 2D の切り口を、座標系の座標面で切る（文書 10 の SL12）: 座標系の番号（CoordSystem の id）。
   * 無い・その座標系が無ければ平面で切る（直交座標。flatCoord.ts の surfaceSystem）
   */
  flatCoord?: number
  /**
   * 座標面の状態（固定する座標・座標ごとの位置・横と奥の入れ替え）を座標系ごとに（鍵は座標系の番号）。
   * 座標系を切り替えて戻ると、前の状態に戻る。無い座標系は flatCoord.ts の coordStateOf の既定
   */
  flatCoordState?: Record<string, FlatCoordState>
  /**
   * ⚙「座標を複素数にする」で 6 次元にする前の次元と表示する軸（外したら戻す。文書 14 の区切りの直し 組 A。
   * lib/complexCoords.ts）。入れていない・入れる前から 6 次元以上なら無し
   */
  complexFrom?: { dims: number; axes: [number, number, number]; flat?: true }
}

/** 座標面の断面の、1 つの座標系の状態（文書 10 の SL12。flatCoord.ts） */
export interface FlatCoordState {
  /** 固定する座標の番号（0〜2。座標系の座標の順）。位置 c はこの座標の値 */
  plane: 0 | 1 | 2
  /** 座標ごとの位置（固定する座標を切り替えても、それぞれの位置を覚える） */
  pos: [number, number, number]
  /** 座標ごとに、残りの 2 つの横と奥を入れ替えるか（⇄） */
  swap: [boolean, boolean, boolean]
  /** 長さで開く（文書 10 の SL13・D24。長さを保って開ける面のとき。無ければ入） */
  unroll?: boolean
}

/**
 * 回転のグループ。同じグループの式は、同じ回転（角度・中心）で描く（同期する）。
 * グループに入っていない式は、全体の回転（Space の rotation, center）を使う
 */
export interface RotationGroup {
  id: number
  name: string
  /** 回転角（度）。Space の rotation と同じ並び */
  rotation: number[]
  /** 回転の中心 */
  center: number[]
  /** 再生の速さの比（座標の組 '0.3' → 比。1 の組は書かない。rotationPlay.ts） */
  rates?: Record<string, number>
}

/** 自動で使う座標系の種類（極座標・円柱座標・球座標） */
export type AutoCoordKind = 'polar' | 'cylinder' | 'sphere'

/** 用意した座標系の種類（coords.ts の COORD_PRESETS。式・範囲・名前の初期値を決めるだけ） */
export type CoordPreset = 'cylinder' | 'sphere' | 'ellipticCylinder' | 'parabolicCylinder' | 'bipolar' | 'logPolar' | 'parabolic' | 'prolate' | 'oblate' | 'toroidal' | 'twist' | 'custom'

/**
 * 座標系（計画 9 章）。座標の値 q（式の x, y, z）を、空間の点 T(q) へ移す。式ごとに選ぶ（選ばなければ直交座標）。
 * 移行のスライダー morph = s で、(1 − s) q + s T(q) を描く（s = 0 は今の絵、s = 1 は座標系で移した絵）
 */
export interface CoordSystem {
  id: number
  name: string
  /** 用意した座標系か、自作か（式・範囲の初期値を決めるだけ。描くときは map と ranges を使う） */
  preset: CoordPreset
  /** T の 3 つの成分（LaTeX。変数は x, y, z。パラメータも使える） */
  map: [string, string, string]
  /**
   * 座標の名前（計画 S38。計算エンジンの名前: r, theta, phi など。無い古い保存データは x, y, z）。
   * 座標系を選んだ式と、この座標系の式・範囲では、この名前で 3 つの座標を書ける
   */
  names?: [string, string, string]
  /** 作る範囲（座標の値の範囲。LaTeX。2\pi なども書ける）。x, y, z の順 */
  ranges: [[string, string], [string, string], [string, string]]
  /**
   * 座標ごとに、作る範囲を表示範囲に合わせるか（無い古い保存データは合わせない）。合わせる座標は、表示範囲を変えると追従する
   * （coords.ts の effectiveRanges）。ranges は、合わせるのをやめたときに戻る値
   */
  follow?: [boolean, boolean, boolean]
  /** 移行のスライダー（0〜1） */
  morph: number
  /**
   * 座標系の格子（座標曲線。計画 S39）。on なら、この座標系を使う式があるときに描く（無い古い保存データは on）。
   * faces は線を引く面（ビット a: 座標 a が範囲の最小の面。既定は 4 = 3 つ目の座標の面）
   */
  grid?: { on: boolean; faces: number }
}

/** フォルダ: 式をまとめて、一覧で折りたためるようにする（Desmos のフォルダと同じ） */
export interface Folder {
  id: number
  name: string
  /** 折りたたんでいるか（中の式は一覧に出さないが、グラフには描く） */
  collapsed: boolean
}

/** 全体の回転を表すグループの番号 */
export const GLOBAL_GROUP = 0

/** 「この式だけの回転」を選ぶときの番号（式の rotGroup は無しになる。式を新しく作ったときはこれ） */
export const OWN_GROUP = -1

/** パラメータ（スライダーで値を決める文字）の値。複素数も扱えるよう実部と虚部を持つ */
export interface ParamValue {
  re: number
  im: number
  /** 複素数のスライダー（複素平面）にしたパラメータか。これを使った定数の式は複素平面の点になる */
  complex?: boolean
}

/** パラメータのスライダーの設定 */
export interface SliderStyle {
  min: number
  max: number
  /** 複素数モード（複素平面の上で点を動かして値を決める） */
  complex: boolean
  /** 範囲で重ねる（min〜max で動かしたときに図形が通る領域を描く） */
  stack: boolean
  /** 重ねたまま値を動かした: 今の値の図形を描き、通る領域は薄い層で重ねる（古い保存データには無い） */
  stackAt?: boolean
  /** 範囲を式（LaTeX）で決めるときの [最小, 最大]。ほかのパラメータも使える（a ≤ c ≤ 2b など）。
   *  あれば min, max はこの式の値（古い保存データや、数値だけのときは無い） */
  bounds?: [string, string]
  /** 刻み（Desmos の Step）の式（LaTeX）。空または無ければ自動（範囲のおよそ 1/200 のきりの良い値） */
  stepExpr?: string
  /** stepExpr の値。値はこの刻みで最小値からそろえる */
  step?: number
  /** 「スライダーを追加」で足した行。座標の名前の行（r = 1）でも、座標系の自動の判定に使わずパラメータにする（文書 21 の D14。古い保存データには無い） */
  added?: boolean
}

/** 点の行の小窓（文書 18 の PP1。lib/paramPane.ts）。古い保存データには無い。無ければ出さない */
export interface PaneOptions {
  on?: boolean
  /** 小窓の表示範囲 [xmin, xmax, ymin, ymax]（式の文字。無ければ設定の表示範囲の x・y）。PP3 */
  range?: [string, string, string, string]
  /** 大きさ（無ければ 's'）。PP3 */
  size?: 's' | 'm' | 'l'
}

/** 小さすぎて見えない・表示範囲から遠い図形（core/src/near.rs）: 式の下の文と、寄る先 [x, y, z, 半分の幅] */
export type NearFigure = { text: string; at: [number, number, number, number] }

/** 式の一覧の1行 */
export interface PlotItem extends PlotStyle {
  id: number
  /** 入力された式（LaTeX）。計算エンジンに渡す前に latexToText で変換する */
  latex: string
  /** 文章だけの行（メモ。NoteItem.svelte）の文。空の文でもメモの行。無ければ式の行。メモの行は latex が空・visible が偽で、何も計算しない */
  note?: string
  /** 設定欄を開いているか */
  showSettings: boolean
  /** 媒介変数表示 (a, b, c) を、成分ごとに縦に並べた入力欄で編集するか */
  vertical: boolean
  /** 式の誤りの説明（無ければ undefined） */
  error?: string
  /** 誤りの式で決めていない名前が 2 つ以上なら、その全部（「a, b のスライダーを追加」。保存しない。BF23） */
  missing?: string[]
  /** 計算にかかった時間などの情報 */
  info?: string
  /** 時間で区切って途中で返した仕事の知らせ（計算エンジンの `MeshResult::unfinished`。docs/plan-bugfix.md の 2.3）。保存しない */
  unfinished?: string
  /** 媒介変数の範囲 */
  ranges: ParamRanges
  /** 行の後ろの括弧の範囲 `(\cos t,\sin t)\ (0\le t\le\pi)` を、最後に範囲の欄へ写したときの範囲（JSON。保存しない。AB3）。
   *  行の括弧が変わったときだけ欄へ写す（欄を打っている途中の値を消さない） */
  rangeRowSynced?: string
  /** 最後に描けたときの媒介変数の名前（範囲の入力欄を出すのに使う）。例: ['t'], ['u', 'v'] */
  params: string[]
  /** 媒介変数 u, v（立体なら3つ目の w も）の範囲の長さ（格子線の分割に使う） */
  paramSpan: ParamSpan
  /** この行がパラメータの定義（a = 1 など）なら、その名前と値 */
  param?: { name: string } & ParamValue
  /** 数列の項の行 a_5 = 31 の、ほかの行の式で決まる値と合うかの文（スライダーの下に出す） */
  paramNote?: string
  slider: SliderStyle
  /** スライダーの範囲の式の誤りの説明（無ければ undefined） */
  sliderError?: string
  /** この式で使われているパラメータの名前（値が変わったら計算し直す） */
  usedParams: string[]
  /** 非表示の間に計算し直す必要が生じた（表示したときに計算する） */
  stale?: boolean
  /** 積分の範囲（∬_D の D）を描くための行なら、その範囲の名前。式の一覧には出さず、保存もしない（一覧の最後に置く） */
  regionName?: string
  /** 積分を描くための行（被積分関数を、積分する範囲の上に描く）なら、元の式の id。式の一覧には出さず、保存もしない */
  integralOf?: number
  /**
   * 積分を描くための行のうち、添えて描くもの（ベクトル場の矢印・今の点・接線・法線・場の向きと成分）なら、その役。
   * 積分の図そのものの行は undefined
   */
  integralRole?: import('./latex').IntegralRole
  /** 添えて描く行の見分け（同じ役の行が 2 つ以上あるとき。境界の部分 piece:1 など。文書 11 の BD7）。無ければ役の名前 */
  integralKey?: string
  /** 積分を描くための行: 消せる矢印（ベクトル場・接線・境界の向きなど）があるか */
  auxArrows?: boolean
  /** 積分を描くための行: 消している矢印の、凡例の色と説明（凡例は薄く残して、下の文の位置を動かさない） */
  auxMuted?: { color: string; label: string }[]
  /** 元の式: 積分の図に、矢印（ベクトル場・接線・法線・境界の向き・経路の矢じり）を添えるか（既定は添える。消したときだけ保存する） */
  integralArrows?: boolean
  /** 積分を描くための行: 進み具合のスライダーで動かす積分の変数（無ければスライダーを出さない） */
  auxSweep?: string
  /** 積分を描くための行: 複素積分の図（文書 6 の Z4。行は被積分関数の偏角の色の下敷き。経路・途中までの値は元の式の contour から描く） */
  auxComplex?: boolean
  /** 積分を描くための行: 端に x のある積分（累積関数）を、今の x₀ で描いた図の値の式など（#167） */
  auxAccum?: import('./latex').IntegralAccum
  /** 積分を描くための行: 1 変数の定積分の、正の部分・負の部分の値の式（D4） */
  auxParts?: { positive: string; negative: string }
  /** 積分を描くための行: 描いている積分（式の中の何番目か・積分の数・その積分だけの LaTeX。#198） */
  auxTarget?: { index: number; count: number; label: string }
  /** 積分を描くための行: 曲面・曲線を被積分関数の値の色で塗る（式 {(x, y, z, 値) | 条件} の最後の成分は色。PLOT_VALUE_COLOR で描く） */
  valueColor?: boolean
  /** 積分を描くための行: 線積分で、図形（幕）と値の色を選べる */
  auxColorChoice?: boolean
  /** 積分を描くための行: 値の色の範囲 ±q の q（計算エンジンが返した色の範囲。式の下の色の帯の目盛り） */
  auxColorScale?: number
  /** 積分を描くための行: 領域の中を値の色で塗る図（体積分） */
  auxField?: boolean
  /** 積分の式（元の式）: 線積分を、図形（幕）の代わりに値の色で塗った曲線で描く（無ければ図形） */
  integralColor?: boolean
  /** 積分の式（元の式）: 値の色で塗った積分の図を、色の段（帯。IV2）で塗る（およその段の数。無ければなめらか）。保存する */
  integralBands?: number
  /** 積分の式（元の式）: 積分の図の持ち上げ λ（0〜1。IV3。無ければ 1）。保存する（rowLook.ts） */
  integralLift?: number
  /** 積分の式（元の式）: 線積分の幕を広げる割合 μ（0〜1。0 が元の幕、1 がまっすぐ。無ければ 0。IV5）。保存する（rowLook.ts） */
  integralUnroll?: number
  /**
   * 積分の式（元の式）: 被積分関数の曲面の濃さ（0〜1。IV6。無ければ曲面の行を作らない = 今までの図。0 は行を非表示）。保存する（rowLook.ts）
   */
  integralSurface?: number
  /** 積分の式（元の式）: 通して再生の速さ（½・1・2。無ければ 1。IV6）。保存する（rowLook.ts） */
  integralStorySpeed?: number
  /**
   * 積分の式（元の式）: 面積分の曲面を (u, v) の長方形へ平らに広げる割合（0〜1。IV8。無ければ入力側の位置を頼まない = 今までの図）。
   * 保存する（rowLook.ts）
   */
  integralFlatten?: number
  /**
   * 積分の式（元の式）: 面積分の曲面の色の種類（被積分関数 f・面積の伸び J・f · J。IV8 の D15）。保存する。
   * 無ければ f（平らに広げるを一度でも動かした後は f · J）
   */
  integralValueKind?: import('./latex').IntegralValueKind
  /** 積分を描くための行: 面積分の曲面を平らに広げられる（IV8。面積の伸び J の LaTeX と、今の色の種類） */
  auxFlatten?: { stretch: string; kind: import('./latex').IntegralValueKind }
  /** 積分を描くための行: 2 重積分の薄切り（IV7。断面の位置・断面積 A(x) の式。出せない範囲なら error。保存しない） */
  auxSection?: import('./latex').IntegralSection
  /** 積分を描くための行: 被積分関数の曲面 z = f(x, y) の LaTeX（出せる図のときだけ。IV6） */
  auxSurface?: string
  /** 積分を描くための行: 通して再生の段の組（幕・2 重積分の図のとき。IV6） */
  auxStory?: import('./integralStory').StoryKind
  /** 添えて描く行: 被積分関数の曲面の行（IV6。濃さ 0 で非表示の間も計算しておく。3D 表示では高さを箱の 16 倍まで作る） */
  auxSurfaceRow?: boolean
  /** 積分を描くための行: 図の高さが縦（z）の向きで、持ち上げられる（3D 表示の幕・立体。IV3） */
  auxLift?: boolean
  /** 積分を描くための行: 線積分の幕の、曲線の長さの式と、座標軸の上に広げられるか（IV4。広げるのは IV5） */
  auxCurtain?: { length: string; inPlane: boolean }
  /** 積分を描くための行: 今の図の、途中までの積分の式（幕の面積と積分の値を比べるとき、値がこの式のものかを確かめる。IV4） */
  auxPartial?: string
  /** 積分を描くための行: 節の列から組み立てた幕の面積（符号付き）と、そのときの図の式（IV4。積分の値と 10⁻³ 以上ずれたら「幕は近似です」） */
  auxCurtainArea?: { latex: string; area: number }
  /** 積分の式（元の式）: 図・途中の値・近似を当てる積分の番号（0 から。数え方は integralKinds と同じ。無ければ 0。保存する。#198） */
  integralTarget?: number
  /** 積分の式（元の式）の、図の進み具合（0〜1。積分の範囲を下の端から途中までにする。無ければ 1）。保存しない */
  integralProgress?: number
  /** 積分の式（元の式）: 端に x のある積分（累積関数）の図の x₀（無ければ横の表示範囲の 3/4 の所）。保存する（rowLook.ts。#167） */
  accumAt?: number
  /** 積分の式（元の式）の、定積分の近似の図（リーマン和・台形則・シンプソン則と分割数 n）。無ければ描かない。保存しない */
  riemann?: { method: import('./latex').RiemannMethod; n: number }
  /** 積分を描くための行: 何を描いているかの説明（描けない形なら、その理由を auxError に入れる） */
  auxNote?: string
  auxError?: string
  /** 表示されたらすぐ入力を始める（エンターで新しく足した式） */
  autofocus?: boolean
  /** 範囲で重ねた立体として描いたことがあるか（最初の1回だけ半透明にするため） */
  solidSeen?: boolean
  /** 複素数の色分け（陽関数だけ。古い保存データには無い） */
  complexMode?: ComplexMode
  /**
   * 値の塗り（文書 10 の SL3）の、計算エンジンが設定の箱の全体で決めた色の範囲（式の下の色の帯の目盛り。手で書いた範囲 paintRange が
   * あればそちら）。値の塗りでなければ無し。保存しない
   */
  valuePaint?: [number, number]
  /** 図が今使っている値の色の範囲と色（Viewer が知らせる。式の下の色の帯）。保存しない */
  shownScale?: import('./valueScale').DrawnScale
  /** 表示していない座標（w 以降）の見せ方（無ければ断面）。範囲は ranges に座標の名前（w, w2, …）で入れる */
  hidden?: HiddenStyle
  /** 座標を複素数にする（x, y, z を x + i w, y + i w₂, z + i w₃ に置き換える。6 次元以上） */
  complexCoords?: boolean
  /** 複素数まで広げた解の影（lib/complexShadow.ts）。無ければ出さない */
  complexShadow?: import('./complexShadow').ComplexShadow
  /** 使っている変数の宣言 (z,w)∈ℂ²（文字 → 宣言の行。消えたときに、ほかのまとまりの宣言へ黙って移さないため。lib/declarations.ts） */
  declared?: Bound
  /** 使った範囲の行（lib/spanRows.ts） */
  spanned?: SpanBound
  /** 実数の座標の行 x = cos t ; y = sin t を、案内のボタンで 1 つの曲線に合わせたか（lib/jointRows.ts） */
  joined?: boolean
  /** ⚙「複素数として評価」（#135）: 式に +0i を足して計算する（√−1・ln(−1) を複素平面の点に。complexEval.ts） */
  complexEval?: boolean
  /**
   * ⚙「z を複素数 x + iy として読む」（文書 6 の Z6）: `=` の無い f(z) の行を、計算エンジンには z = f(x + iy) として渡す
   * （式の欄の文字は変えない。latex.ts の complexZLatex）。無ければ読まない。保存する
   */
  complexZ?: boolean
  /** ⚙「z を複素数として読む」を入れる前の複素数の色分け（外したときに戻す。保存しない。無ければ「しない」に戻す） */
  complexZFrom?: ComplexMode
  /** 行の「ℂ」（complexRow.ts）: 見方（色・高さ・写像・断面）・押した点・元の見た目。⚙ だけで複素数として読んだ古い行には無い。保存する */
  complexRow?: import('./complexRow').ComplexRow
  /** 多変数関数の定義の行の見方（multiRow.ts: 等値面・霧・曲面・交線・成分）。保存する */
  multiRow?: import('./multiRow').MultiRow
  /** 射影と断面の札（ShadowCard.svelte）の、開いているか・選んだ点・切る向き（shadowState.ts）。保存する */
  shadow?: import('./shadowState').ShadowState
  /** 定義域に描いた線（lineImage.ts。写像の行の ⚙「定義域に線を描く」）と、札を開いているか。保存する */
  lines?: import('./lineImage').Lines
  /** この式だけの断面の値（座標の名前 → 値）。無い座標は次元の設定の断面の値を使う */
  slice?: Record<string, number>
  /** 陽関数の値が飛ぶ所（floor の段差など）に縦の壁を描くか（古い保存データには無い） */
  walls?: boolean
  /** ブール代数（論理回路の記法）として読む: + は OR、並べると AND、上線は NOT（文書 9 の BL1。古い保存データには無い） */
  boolean?: boolean
  /** 常微分方程式の初期値（計画 M9）: 状態の成分ごとの式（LaTeX。空なら既定: 状態は 1、導関数は 0）。古い保存データには無い */
  ode?: { init: string[]; t0?: string }
  /** 常微分方程式のポアンカレ断面（文書 4 の B6・D7）。無ければ描かない */
  section?: OdeSection
  /** 常微分方程式の吸引域（文書 4 の B5・D5。2D 表示だけ）。無ければ描かない */
  basin?: OdeBasin
  /** 常微分方程式の状態の成分の名前（計算の結果。保存しない） */
  odeStates?: string[]
  /** 常微分方程式の独立変数の名前（計算の結果。初期時刻の欄の見出し。保存しない） */
  odeVar?: string
  /**
   * 初期時刻の欄が無かった前の保存データから開いた式（#131。保存しない）。初期時刻の欄が空なら前の規則（範囲に 0 があれば 0、
   * 無ければ範囲の始まり）で解き、解いた初期時刻を欄に入れて、それからは表示範囲を動かしても変わらないようにする
   */
  odeLegacy?: boolean
  /** 回転のグループの番号（無ければこの式だけの回転 rotation, center、0 なら全体の回転を使う） */
  rotGroup?: number
  /** この式だけの回転角（rotGroup が無いとき使う。無ければすべて 0） */
  rotation?: number[]
  /** この式だけの回転の中心（rotGroup が無いとき使う。無ければ原点） */
  center?: number[]
  /** この式だけの回転の、再生の速さの比（座標の組 '0.3' → 比。rotationPlay.ts） */
  rotRates?: Record<string, number>
  /** 媒介変数が4つ以上の図形で、固定する媒介変数の範囲を何等分した所に面を描くか（無い・1 なら両端だけ） */
  layers?: number
  /** 媒介変数が3つ以上の図形を、面ではなく辺だけで描くか（無ければ面） */
  edges?: boolean
  /**
   * 媒介変数が 4 つの図形・3 つの立体（AC6）の描き方（文書 16。⚙ の「描き方」）: 外側の境界（像の縁だけ）・断面（AC4。4 つのときだけ）。
   * 無ければ標本の面・直方体の面（今までどおり）。edges が立っていれば辺だけが勝つ
   */
  apparent?: ApparentMode
  /** 曲面を曲率で色分けするか（計画 N2。無ければしない） */
  curvature?: CurvatureMode
  /** 最後の結果で、曲率の色分けを使える図形だったか（計算エンジンが返したもの。保存しない） */
  curvatureAvailable?: boolean
  /** 極小曲面 weierstrass(f, g) の格子を極 z = u e^{iv} にするか（文書 4 の J0・D10。無ければ長方形 z = u + iv） */
  weierstrassPolar?: boolean
  /** 周転円 epicycles(γ, N, τ) を k = 1, −1, 2, −2, … の順に並べるか（文書 4 の E1・D14。無ければ半径の大きい順） */
  epicyclesByK?: boolean
  /** 分野ごとの見方の ⚙ の値（文書 25。鍵は機能が決める。views/settings.ts）。保存する */
  view?: Record<string, number | string | boolean>
  /** 式の下の欄の見た目（学習表示・一覧の開閉・表の頁・値の桁。鍵は rowLook.ts の表）。保存する */
  looks?: import('./rowLook').RowLooks
  /** 最後の結果の、分野ごとの見方の絵（文書 25。views/scene.ts。保存しない） */
  scene?: SceneData
  /** 写した先の小窓の文とグラフ（文書 25 の FV14b。imagePane.ts。保存しない） */
  image?: import('./imagePane').ImageInfo
  /** 式の下の ▶ で選んだコマの番号（無ければ絵の初めのコマ。保存する（rowLook.ts）。計算し直しても、コマの数が同じ間は残す） */
  viewFrame?: number
  /** 「図に合わせて拡大」のボタンを押した行（保存しない）。back は、戻す前の表示範囲（戻した後は無し）。押した後もボタンの場所を取っておく */
  /** info・note は、押したときの種類の文と、小さい・遠い図形の文（押した後も同じ高さを取っておく） */
  zoomed?: { back?: { xmin: number; xmax: number; ymin: number; ymax: number; zmin: number; zmax: number }; info?: string; note?: string }
  /** 最後の結果の図が、表示範囲に比べて小さすぎるか、外の遠くにある（core/src/near.rs。保存しない）: 文と、寄る先 [x, y, z, 半分の幅] */
  near?: NearFigure
  /**
   * 「定義を開く」を押した行（文書 33 の TS7。足した行は式で保存する: rowLook.ts）: 押す前の式・開いた式・足した行（id とその式）と注。
   * 開けなかったときは、理由の note だけ。式を書き換えたら忘れる
   */
  definition?: { before: string; after: string; rows: { id: number; latex: string }[]; note: string } | { note: string }
  /** 絵が届いたら ▶ を始める（サンプルの playFrames。始めたら消す。保存しない） */
  playFrames?: boolean
  /** IFS ifs(f, g, h) のカオス・ゲームの点の数（文書 3 の I1。⚙。1 以上で上限なし。無ければ既定の 100,000）。保存する */
  ifsPoints?: number
  /** IFS の点の数を前の値に戻したときの理由（入れる場所が取れない・WebGL の文脈が失われた。保存しない） */
  ifsNote?: string
  /** 双曲平面の模型（文書 3 の Y0・D10。⚙。'upper' なら上半平面、無ければポアンカレ円板）。保存する */
  hyperbolicModel?: 'upper'
  /** 軌跡の行（文書 6 の L2）で、スライダーを動かしたときの今の点の残像を残すか（⚙。無ければ残す）。保存する */
  locusTrail?: boolean
  /** 軌跡の行（文書 6 の L4）の方程式を求めるか（⚙ の「方程式を求める」。無ければ求める）。保存する */
  locusEquation?: boolean
  /** 最後に求めた軌跡の方程式（式の下に出す。保存しない）。stale は、動かしている間で前の答えのまま */
  locusEquationResult?: LocusEquation & { stale?: boolean }
  /**
   * 写像の行 z ↦ f(z) の設定（文書 4 の C0・D2・D3）。polar: 極の格子 z = r e^{iθ}（無ければ長方形）、
   * lines: 範囲を何等分するか（無ければ 16）、morph: 移行 s（0〜1。無ければ 1）
   */
  conformal?: { polar?: boolean; lines?: number; morph?: number }
  /** 曲面の位相（χ・縁・向き付け）を調べるか（文書 1 の U0。無ければ調べない） */
  topology?: boolean
  /** 辺の貼り合わせの行（\operatorname{surface}）で、分類した曲面の標準の形を描くか（false なら説明だけ。無ければ描く） */
  surfaceModel?: boolean
  /** 最後の結果で、位相を調べられる図形だったか（保存しない） */
  topologyAvailable?: boolean
  /** 2D 表示で、空間の曲線（管・絡み数の行を含む）を結び目の図（下を通る所を切った線）で描くか（文書 1 の U4。無ければ描かない） */
  knotDiagram?: boolean
  /** 最後の結果で、結び目の図にできる行だったか（2D 表示のときだけ分かる。保存しない） */
  knotAvailable?: boolean
  /** 複素数の色分けの陽関数を、全部の枝をつなげて描くか（リーマン面。文書 1 の R2・D1。無ければ描かない）。保存する */
  riemannSurface?: boolean
  /** リーマン面で、log のように枚数が無限の関数を何枚で打ち切るか（D2。1〜9。無ければ 3）。保存する */
  riemannSheets?: number
  /** 最後の結果で、リーマン面にできる行だったか（複素数の色分けの、多価の陽関数。保存しない） */
  riemannSurfaceAvailable?: boolean
  /** 最後の結果で、log のように枚数を打ち切る関数だったか（枚数の欄を出す。保存しない） */
  riemannSurfaceTruncated?: boolean
  /** 最後の結果で、方程式 {(z, w) | P(z, w) = 0} の行だったか（文書 1 の R4。色分けの選択の外に ⚙ のチェックを出す。保存しない） */
  riemannSurfaceEquation?: boolean
  /** 最後にリーマン面で描いた結果の数（MeshData.riemannSurface。式の下の分岐点・種数の表にする。文書 1 の R3。保存しない） */
  riemannResult?: number[]
  /** 最後に調べた位相（連結成分ごとの数。[[`topologyText`]] で文にする。保存しない） */
  topologyResult?: TopologyComponent[]
  /** 次元を測るか（文書 3 の I4・D12。ボックス計数と相似次元。無ければ測らない） */
  dimension?: boolean
  /** 最後の結果で、次元を測れる図形だったか（点・線・2D の曲線・2D の脱出時間の図。保存しない） */
  dimensionAvailable?: boolean
  /** 最後に測った次元（MeshData.dimension の 7 個。[[`dimensionText`]] で文にする。保存しない） */
  dimensionResult?: number[]
  /** 最後に次元を測れなかった理由（保存しない） */
  dimensionNote?: string
  /** 最後の結果の「…」の略記の読み方の文（LaTeX。MeshData.reading。説明の行に「読み方: …」。文書 19 の D7。保存しない） */
  ellipsisReading?: string
  /** 読み方の明示の書き方（MeshData.rewritten。「明示の形に書き直す」ボタン。保存しない） */
  ellipsisRewritten?: string
  /** 「規則が 1 つに決まりません」のときの読み方の候補（ボタンの文, 明示の書き方の組。文書 19 の D6。保存しない） */
  ellipsisCandidates?: [string, string][]
  /** 座標を使う入れ子の … の行を、極限でなく m 段で打ち切った値で描く（⚙ の「段 m」。文書 19 の D13。無ければ極限）。保存する */
  nestStage?: number
  /** 最後の結果が座標を使う入れ子の … の行だったか（⚙ に段 m を出す。保存しない） */
  nestStageAvailable?: boolean
  /** 最後の結果の段 m が、座標を含む ∞ の Σ・Π の m 項の部分和・部分積だったか（⚙ の段 m の説明を変える。文書 19 の D28。保存しない） */
  stageSeries?: boolean
  /** 2D の領域の行で、内部・境界・外部を塗り分けるか（文書 11 の PT0・D11。無ければしない） */
  setPaint?: boolean
  /** 最後の結果の、集合の境界の数（MeshData.setInfo。[[`setText`]] で文にする。2D の領域でなければ無し。保存しない） */
  setInfo?: number[]
  /**
   * ⚙「点を調べる」（文書 11 の PT1・D12。無ければ調べない）。point は点の欄（`(a,b)`・定義した点の名前。3D は 3 成分。空欄は原点）、
   * eps は半径 ε の欄（空欄は 0.5）、metric は距離の種類（2: d₂ の円・球、1: d₁ のひし形、0: d∞ の正方形）。欄は LaTeX
   */
  setProbe?: { point: string; eps: string; metric: 2 | 1 | 0 }
  /** 最後の結果の、点を調べた結果（MeshData.setProbe。[[`probeText`]] で文にする。保存しない） */
  setProbeResult?: number[]
  /** 最後の結果で「点を調べる」を使えたか（2D・3D の不等式の領域。保存しない） */
  setProbeAvailable?: boolean
  /** 2D の領域の行で、連結成分を数えて成分ごとに色を変えるか（文書 11 の PT2・D13。無ければしない） */
  setComponents?: boolean
  /** 最後の結果の、連結成分を数えた結果（MeshData.setComponents。[[`componentsText`]] で文にする。保存しない） */
  setComponentsResult?: number[]
  /** 最後の結果で「連結成分を数える」を使えたか（2D の不等式の領域。保存しない） */
  setComponentsAvailable?: boolean
  /** 最後の結果の、重なりの回数（文書 13 の MP0。MeshData.multiplicity。[[`multiplicityText`]] で文にする。保存しない） */
  multiplicityResult?: number[]
  /** 最後の結果で、重なりの回数を数えられたか（2D の、入力 2 つ・出力 2 つの像集合。⚙ を出す。保存しない） */
  multiplicityAvailable?: boolean
  /** ⚙「逆関数の枝」（文書 13 の MP1。1 変数の関数の定義の行と y = f⁻¹(x) の行。単調な区間ごとに塗り分け、鏡映を描く）。保存する */
  inverseBranches?: boolean
  /** ⚙「関係の判定」と反例の印（文書 13 の RL7）。judge は保存する（witness は保存しない） */
  relation?: RelationOptions
  /** 最後の判定（MeshData.relation。[[`relationText`]] で文にする。保存しない） */
  relationResult?: number[]
  /** 関係の定義の行か（⚙「関係の判定」を出す。保存しない） */
  relationAvailable?: boolean
  /** 前の判定のまま（動かしている間は判定を飛ばす。文を薄く出す。保存しない） */
  relationStale?: boolean
  /** 最後に判定した表示範囲 [x0, x1, y0, y1]（止まったときに範囲が変わっていれば調べ直す。保存しない） */
  relationView?: number[]
  /** 有向グラフ（文書 13 の FN1）にできる行か（⚙「見せ方」を出す。保存しない） */
  diagramAvailable?: boolean
  /** 矢印図（文書 13 の FN3）にできる行か: 0 できない・1 関係・2 合成（3 列）・3 像・逆像（⚙「見せ方」を出す。保存しない） */
  diagramArrows?: number
  /**
   * 有向グラフの円・矢印図の列を並べる枠 [x0, x1, y0, y1, 画面の横の画素, 縦の画素]（見せ方を選んだときの表示範囲。拡大・移動で並べ直さない。保存しない）
   */
  relationFrame?: number[]
  /** 最後の「写像か」の色分け（文書 13 の RL8。MeshData.relationCounts。[[`fibreText`]] で文にする。保存しない） */
  relationCountsResult?: number[]
  /** 「写像か」を数えられる行か（2 つ組の関係の定義の行。⚙ を出す。保存しない） */
  relationCountsAvailable?: boolean
  /** 「写像か」の文が前のまま（動かしている間は数えない。文を薄く出す。保存しない） */
  relationCountsStale?: boolean
  /** 最後の結果の、単調な区間（MeshData.inverseBranches。[[`branchText`]] で文にする。保存しない） */
  branchResult?: number[]
  /** 最後の結果で、逆関数の枝を使えたか（2D の、1 変数の関数の定義の行と y = f⁻¹(x) の行。⚙ を出す。保存しない） */
  branchAvailable?: boolean
  /** ⚙「凸か調べる」（文書 13 の PO1・D16。1 変数の関数の定義の行と 2D の集合の定義の行。弦の判定）。保存する */
  convex?: boolean
  /** 情報の行の「凸でない ✗」を押して、反例の弦の印を出しているか（保存する。rowLook.ts） */
  convexWitness?: boolean
  /** 最後の凸性の判定（MeshData.convex。[[`convexText`]] で文にする。保存しない） */
  convexResult?: number[]
  /** 凸か調べられる行か（⚙ を出す。保存しない） */
  convexAvailable?: boolean
  /** 前の判定のまま（動かしている間は調べない。文を薄く出す。保存しない） */
  convexStale?: boolean
  /** 最後に調べた画面 V [x0, x1, y0, y1]（止まったときに範囲が変わっていれば調べ直す。保存しない） */
  convexView?: number[]
  /** ⚙「類ごとに塗る」（文書 13 の QT0。同値類の行 [a]_R で、関係が核の形のとき）。保存する */
  classPaint?: boolean
  /** 最後の結果の、同値類の行の数（MeshData.classInfo。[[`classText`]] で文にする。保存しない） */
  classResult?: number[]
  /** ⚙「項の数」（文書 11 の PT3。点の列の像集合 ⦃a_n∣n∈ℕ⦄ で、範囲に上の端が無いときの項の数。10〜100,000。無ければ既定の 2,000） */
  setTerms?: number
  /** 最後の結果の、集積点・孤立点と曲線の閉包（MeshData.setAccumulation。[[`accumulationText`]] で文にする。保存しない） */
  setAccumulationResult?: number[]
  /**
   * 曲面の上の測地線（計画 N3。無ければ描かない）。start は始点の座標の欄（geodesicVars の順）、theta は向き、length は弧長（どれも LaTeX。
   * 空欄は既定の値。リスト [a, b] なら何本も描く）
   */
  geodesic?: { start: string[]; theta: string; length: string }
  /** 最後の結果の、測地線の始点の欄の名前（u, v・x, y・x, y, z。使えない図形なら空。保存しない） */
  geodesicVars?: string[]
  /** 最後の 2D の結果で、ジュリア集合の小窓（文書 3 の F4）に使える行だったか（保存しない） */
  juliaAvailable?: boolean
  /** この行を 2D として頼んだ最後の結果の種類と、そのときの式（3D 表示で小窓に出せるかを決める。文書 25 の FV14a。保存しない） */
  kind2d?: { latex: string; kind: string }
  /** 点の行の小窓（文書 18 の PP1。点の行の ⚙「この点で小窓を動かす」）。点の行が無い小窓（文書 25 の FV14a）では、小窓の行が範囲・大きさだけを持つ */
  pane?: PaneOptions
  /** この行の出す場所（無ければ自動: 小窓を出す点があれば、束ねた文字を使う行は小窓。文書 18 の D2）。'pane' の行があれば、点が無くても小窓を出す（文書 25 の FV14a） */
  place?: 'pane' | 'main'
  /**
   * この式の数の欄に書いた式（文書 20 の PF2。鍵 → LaTeX。'opacity' → '10a' など。fieldExprs.ts の FIELD_RULES の item の鍵）。
   * 値は今の所（opacity など）に入れるので、計算エンジンには今までどおり数を送る。保存する
   */
  fieldExprs?: Record<string, string>
  /** fieldExprs を今のパラメータと定義で計算した結果（値と使った名前・誤り。保存しない） */
  fieldState?: Record<string, import('./fieldExprs').FieldState>
  /** 最後の 2D の結果の、臨界点の案内（文書 3 の F7 の 3。初項がどの臨界点とも違うマンデルブロ集合の形の行だけ。保存しない） */
  criticalHint?: CriticalHint
  /**
   * 最後の 2D の結果の、点の群を動かす見せ方（文書 3 の F5）の様子（保存しない）: max は回数 t の上限 N、cpu は GLSL に移せない式
   * （軌道を Worker で前もって計算する）、busy はその計算を待っているか、note は点の数を戻したときなどの知らせ
   */
  iterateState?: { max: number; cpu: boolean; busy?: boolean; note?: string; raster?: boolean }
  /** 最後の結果で、GPU の描き方を使えたか・使えない理由（計算エンジンが返したもの。保存しない） */
  gpuAvailable?: boolean
  gpuReason?: string
  /** 線形写像の行（文書 14 の LX9）の最後の結果の鍵と行列の名前（⚙「動かし方」で回転として選べるか・選べない理由と、式の下の動かし方の文に使う。names は積・べきの因子の名前（写す順。LX7）。保存しない） */
  linearTurn?: { keys: import('./linearKeys').Keys; label: string; names?: string[] }
  /** 入っているフォルダの番号（無ければフォルダの外）。同じフォルダの式は、一覧で続けて並ぶ */
  folder?: number
  /** 最後に描けたときのグラフの種類（例: "z = f(x, y)", "陰関数"） */
  kind?: string
  /** [`kind`] を計算したときの断面の値（座標の番号順。4 次元以上の「断面 w = 1 — 1 点だけ」の文に使う。保存しない） */
  kindSlice?: number[]
  limit?: LimitResult
  /** 多変数の極限だけの行の結果（文書 2 の X0。保存しない） */
  multiLimit?: MultiLimitResult
  /** 中身がベクトルの極限だけの行の結果（文書 2 の X6。保存しない） */
  vectorLimit?: VectorLimitResult
  /** → の左が式の極限だけの行の結果（文書 2 の X5。保存しない） */
  preimageLimit?: PreimageLimitResult
  /** 定数の式の値（計算エンジンが f64 で返したもの。文書 2 の V1。保存しない） */
  value?: ShownValue
  /** 点での方向微分を定義の極限でも確かめた結果（文書 2 の W1。値の下に説明を出す。保存しない） */
  directional?: DirectionalReport
  /** 複素積分の図と留数定理の表（文書 6 の Z4。値の下に表を出し、積分の図の行が経路と途中までの値を描く。保存しない） */
  contour?: import('./contourView').ContourData
  /**
   * 方向微分の学習表示（文書 2 の W2。⚙ で入れる。無ければ出さない）。theta は今の向き û = (cos θ, sin θ) の θ（ラジアン。
   * 無ければ式に書いた向き）。入れている間だけ計算エンジンに PLOT_DIRECTIONAL で標本を頼む
   */
  directionalLesson?: { theta?: number }
  /** 最後の結果の、学習表示の標本（保存しない） */
  directionalLessonData?: DirectionalLessonData
  /** スライダーの値の条件の行（ab > 1 のような、パラメータだけの不等式）なら true。図形は描かない。保存しない */
  condition?: boolean
  /**
   * 条件の行（`a \in [0, 2]`・`0 \le a \le 2`・`n \in \mathbb{N}`）で、名前のスライダーがまだ無いとき、範囲つきで足すスライダー
   * （「＋ a のスライダーを追加（0 〜 2）」のボタン。2026-12-08 の Q2）。保存しない
   */
  rangeSliders?: RangeSlider[]
  /** 座標系の番号（CoordSystem.id。無ければ直交座標） */
  coordSys?: number
  /** 座標系に使う写像の行 z ↦ f(z) の式の番号（PlotItem.id。文書 4 の C2。coordSys とどちらか一方。保存は並びの位置） */
  mapCoord?: number
  /**
   * 線形写像の行 x ↦ A x（文書 14 の LX5）の、座標系の一覧の名前「線形写像: x ↦ A x」。結果に鍵が来た行だけ（誤り・描けない表示では無し）。
   * 行の種類は説明の文字列ではなくこれで決める。保存しない
   */
  linearLabel?: string
  /**
   * 線形写像の行の段（文書 14 の LX7）: k は今の段の数（移行のスライダーの右端）、names は積・べきの因子の名前（写す順。
   * 「順に写す」を外していても入る。分けられない式なら空）。結果が来るたびに入れる。保存しない
   */
  linearStages?: { k: number; names: string[] }
  /**
   * 線形写像の行（文書 14 の LX2）の最後の結果の、まっすぐの道で潰れる s（計算エンジンの linear_collapse）と、止まった文の行列式の値
   * （「= 3」「≈ 0」。s が最後のときの動く 1 行に使う）。式の下の行列式の動く 1 行と、潰れる所の印・文に使う。保存しない
   */
  linearDet?: { collapse: number[]; final: string }
  /**
   * 線形写像の行の鍵だけを画面で作り直した後で、計算エンジンの返事がまだ（文書 18 の PP8。小窓の点を動かしている間）。
   * 説明の止まった文（行列式・階数・種類）は前の行列のままなので薄く出す。保存しない
   */
  linearLoose?: boolean
  /**
   * 線形写像の行（文書 14 の LX4）の結果の部品にある役のビット（1 << 役。linearKeys.ts の linearRoleBits）。
   * ⚙ の「核と像」のチェックを、階数が落ちて部品があるときだけ出すのに使う。保存しない
   */
  linearRoles?: number
  /**
   * 座標系を選んでいない式が θ・φ・ρ を使うとき、自動で使う座標系（coords.ts の autoCoord。式から毎回決める。保存しない）。
   * 2D 表示では極座標、3D では円柱座標（r, θ, z）か球座標（r または ρ, θ, φ）
   */
  autoCoord?: AutoCoordKind
  /** 最後の結果が、図の無い答え（真偽・条件）か。座標系の案内を出さない（views/premiseWords.ts。保存しない） */
  figureless?: boolean
  /** 自動の座標系の角度のうち、行に両端を書いたもの（範囲の欄を出さない。式から毎回決める。保存しない） */
  writtenAngles?: string[]
  /** 自動の座標系の角度の範囲（θ・φ。書き換えたものだけ。無い角度は式から決めた初期値） */
  angleRanges?: Record<string, [string, string]>
  /** この行が定義の行（f(x) = … など）なら、その名前（計算エンジンの結果から決める。保存しなくてよい） */
  def?: string
  /** この式が使った定義の名前（定義の行が変わったら計算し直す。保存しなくてよい） */
  usedDefs?: string[]
  /** 数列の項の表。開いている間だけ計算担当から受け取る。 */
  showSequenceTable?: boolean
  sequenceTable?: Float64Array
  /** 厳密値（厳密値の Worker の結果。計画 docs/plan-exact-core.md の EX5。保存しない） */
  exact?: ExactState
  /** 最後に厳密値を頼んだ式・定義・スライダーの値（同じなら頼み直さない。保存しない） */
  exactKey?: string
  /**
   * 常微分方程式の行の、厳密値の道が出した陽の形の特殊解の一覧（ExactResult.ode_plot。描く頼みの odeExact にする。文書 8 の OD2。保存しない）。
   * 計算エンジンは初期値で突き合わせ、数値解と合う解曲線だけを厳密解で描くので、古い一覧のままでも偽の線は描かない
   */
  odePlot?: string
  /** 次に厳密解で描けたら、数値解から 300 ms で重ねて切り替える（D8。保存しない） */
  odeFade?: boolean
}

/** 厳密値の依頼（計画 docs/plan-exact-core.md の EX5） */
export interface ExactJob {
  /** 行の式（計算エンジンの文字列） */
  source: string
  /** ほかの行の定義（計算エンジンの文字列。改行で区切る） */
  defs: string
  /** スライダーの名前と値（実部, 虚部 の順に並べたもの） */
  names: string[]
  values: number[]
  /** 式で書いたままのスライダーの行 `a=pi/3`（改行で区切る。文書 33 の TI6） */
  written: string
}

/** 厳密値の Worker の返事 */
export interface ExactReply {
  id: number
  /** 計算エンジンが途中で止まった（窓口が Worker を作り直す） */
  engineStopped?: boolean
  /** 0: 見つからない、1: 見つかった、2: 推定、3: 存在しない、4: 照らし合わせで捨てた */
  status: number
  latex: string
  inputLatex: string
  engine: string
  approx: number[]
  digits: string
  reason: string
  work: number
  /** 方程式の行の解（latex は「x = …」の形） */
  equation?: boolean
  /** 方程式の行の答えでも「行に追加」を出す（inputLatex を行にする。常微分方程式の解。文書 8 の OD0） */
  addRow?: boolean
  /** 常微分方程式の行の、描き替えに使う陽の形の特殊解の一覧（無ければ空。文書 8 の OD2） */
  odePlot?: string
  /** 論理式の行の「詳しく」の欄（真理値表と形の一覧の JSON。core/src/exact/logic_json.rs。無ければ空。文書 9 の BL2） */
  logic?: string
  /** 答えの極形式（LaTeX。値が実数でなく偏角が π の有理数倍のときだけ。無ければ空。文書 8 の区切りで利用者が決めた 8） */
  polar?: string
  /** 示した理由の文（`$…$` の中は LaTeX。改行区切り。極限のはさみうち。文書 8 の LM4・区切りで利用者が決めた 12） */
  notes?: string
}

/** 論理式の行の「詳しく」の欄（文書 9 の BL2） */
export interface LogicReport {
  /** 行が回路の記法か */
  circuit: boolean
  /** 左辺の関数の名前（F） */
  name: string | null
  table: TruthTable
  /** 形の一覧。logic・circuit は [LaTeX, エンジンの文字列]（項が多い標準形は LaTeX が空で、note の番号だけ） */
  forms: { name: string; note: string; logic: [string, string]; circuit: [string, string] }[]
  /** 最小積和形の項 [bits, mask]（カルノー図の 1 の囲み。BL4） */
  groups: [number, number][]
  /** ¬F の最小積和形の項（最小和積形の節。0 の囲み） */
  zeros: [number, number][]
  /** 判定とポストの 5 性質（性質, 成り立つか, 説明・反例）。BL3 */
  props: [string, boolean, string][]
  /** 変数ごとのブール微分の最小積和形（変数の LaTeX, 論理記号, 回路の記法） */
  derivs: [string, string, string][]
  /** 変数ごとのシャノン展開（同じ形） */
  shannon: [string, string, string][]
  /** 静的 1 ハザード（積和形）・静的 0 ハザード（和積形）の組の対（最小項の番号）。BL5 */
  hazards1: [number, number][]
  hazards0: [number, number][]
  /** ハザードの無い積和形（論理記号, 回路の記法, 項）。1 ハザードが無ければ null */
  hazardFree: [string, string, [number, number][]] | null
}

/** 状態遷移表（文書 9 の SQ0）。入力の無い機械は inputs が [''] */
export interface FsmTable {
  states: string[]
  /** 状態の名前の LaTeX */
  latex: string[]
  inputs: string[]
  moore: boolean
  /** next[s][i]: 状態 s・入力 i の次の状態 */
  next: number[][]
  /** ミーリは out[s][i]、ムーアは out[s][0] */
  out: string[][]
}

/** 順序回路の行の「詳しく」の欄（SQ0・SQ1） */
export interface FsmReport {
  original: FsmTable
  minimized: FsmTable
  /** 最小化した状態ごとの、元の状態の番号 */
  classes: number[][]
  /** 割り当て（2 進・グレイ）× フリップフロップ（D・T・JK・SR）の設計。eqs・outs は [名前の LaTeX, 最小積和形の LaTeX, 項] */
  designs: { ff: string; gray: boolean; bits: number; codes: number[]; vars: string[]; eqs: [string, string, [number, number][]][]; outs: [string, string, [number, number][]][] }[]
}

/** 多出力の行 `(S, C)` の「詳しく」の欄（文書 9 の BL6） */
export interface MultiReport {
  /** 変数の LaTeX（先頭がいちばん上の桁） */
  vars: string[]
  /** 出力ごとの最小積和形（name は LaTeX、raw はエンジンの名前、groups は項 [bits, mask]） */
  outputs: { name: string; raw: string; groups: [number, number][]; logic: string; circuit: string }[]
}

/** 命題論理の式の真理値表（文書 8 の DM3） */
export interface TruthTable {
  /** 変数の LaTeX */
  vars: string[]
  /** 行ごとの「変数の値 … 式の値」（最後が式の値）。T・F、回路の記法は 0・1、ドントケアは X */
  rows: string[][]
  /** 回路の記法の表（0・1、000 の行から。左に最小項の番号の列を付ける。文書 9 の D3） */
  circuit: boolean
}

/** 行の右下に出す厳密値の状態 */
export type ExactState =
  | { kind: 'computing' }
  /** polar: 極形式の LaTeX（近似値の横に出す）、notes: 示した理由の文（厳密値の下に 1 行。`$…$` の中は LaTeX） */
  | { kind: 'found'; latex: string; inputLatex: string; engine: string; approx: [number, number]; digits: string; addable: boolean; equation?: boolean; logic?: LogicReport; multi?: MultiReport; fsm?: FsmReport; odePlot?: string; polar?: string; notes?: string[] }
  | { kind: 'guess'; latex: string; inputLatex: string; engine: string; approx: [number, number]; digits: string }
  /** 見つからない。digits は元の問題の高い精度の数値の 10 進（50 桁まで。D9。無ければ空。値を押したときの 3 段目） */
  | { kind: 'notFound'; reason: string; digits?: string; approx?: [number, number] }
  | { kind: 'notExist'; reason: string }

/** 式の下に出す、積分の図の様子（App が作り、ExpressionItem が出す） */
export interface IntegralViewInfo {
  color: string
  /** 境界・縁の向きの矢印を出しているか（出せる図でなければ無い。文書 11 の BD7） */
  arrows?: boolean
  note?: string
  error?: string
  /** 進み具合のスライダーで動かす変数（無ければスライダーを出さない） */
  sweep?: string
  /**
   * 複素積分の図（文書 6 の Z4）: 今の進み具合までの積分の値・積分の値・留数定理の和（表を出せるときだけ）の文字、閉じた経路か、
   * 途中までの値の列が無い（終点が積分の値と合わない・求められない）か。計算の結果がまだなら値は無い
   */
  contour?: { partial?: string; value?: string; theorem?: string; closed: boolean; missing: boolean }
  /** 線積分: 図形と値の色を選べるなら、今どちらか（true なら値の色）。選べなければ無い */
  valueColor?: boolean
  /** 値の色で塗っているなら、色の範囲 ±q の q（色の帯を出す） */
  colorScale?: number
  /** 体積分の図（領域の中の値の色）: 描き方と、図が使っている色の範囲 */
  field?: { look: VolumeLook; scale?: import('./valueScale').DrawnScale }
  /** 値の色の段（IV2）: およその段の数（無ければなめらか） */
  bands?: number
  /** 持ち上げ λ（IV3。3D 表示で、図の高さが縦の向きのときだけ。無ければスライダーを出さない） */
  lift?: number
  /** 持ち上げを再生しているか */
  liftPlaying?: boolean
  /**
   * 線積分の幕を広げる（IV5）: 割合 μ（幕の図のときだけ。無ければスライダーを出さない）・再生しているか・座標軸の上に広げるか
   * （偽なら始点の接線の向き）・2D 表示か・曲線の長さ L（計算中・計算できなければ無い）
   */
  unroll?: { mu: number; playing: boolean; inPlane: boolean; flat: boolean; length?: number; lengthError?: string }
  /** 被積分関数の曲面の濃さ（IV6。曲面を出せる図のときだけ。0〜1） */
  surface?: number
  /**
   * 面積分の曲面を (u, v) の長方形へ平らに広げる（IV8）: 割合 s・再生しているか・色の種類。色が J のときの色の範囲の最大
   * （J は 0 以上なので viridis で 0〜最大。無ければ ±q の色の帯）
   */
  flatten?: { s: number; playing: boolean; kind: import('./latex').IntegralValueKind; stretchMax?: number }
  /**
   * 通して再生（IV6。幕・2 重積分の図のとき）: 再生しているか・速さ・今の段の名前（再生中だけ）・図が描けるのを待っているか
   */
  story?: { playing: boolean; speed: number; stage?: string; waiting?: boolean }
  /**
   * 2 重積分の薄切り（IV7）: 進み具合の変数・今の位置 x₀・x の範囲、断面積の式（値の行）、65 点の A(x)（求めていない・値の無い点は null）、
   * A(x₀) の値。error は断面積を出せない範囲（グラフを出さず、説明だけ）
   */
  section?: {
    variable: string
    at: number
    formula?: string
    xs: number[]
    ys: (number | null)[]
    value?: number
    valueError?: string
    error?: string
  }
  /** 進み具合（0〜1） */
  progress: number
  playing: boolean
  /** 進み具合までの積分の値（進み具合が 1 なら無い） */
  value?: number
  valueError?: string
  /** 添えて描いているもの（色と説明） */
  legend: { color: string; label: string; error?: string; off?: boolean }[]
  /** 描いている積分（式の中の何番目か・積分の数・その積分だけの LaTeX。#198） */
  target?: { index: number; count: number; label: string }
  /** 式全体の値（積分が 2 つ以上で、進み具合が 1 のとき。式が値でなければ無い） */
  whole?: number
  /** 1 変数の定積分: 正の部分・負の部分の値（寄与の符号。D4）。計算中・計算できなければ無い */
  parts?: { positive: number; negative: number }
  /** 端に x のある積分（累積関数）の図（#167）: x₀ のスライダーの範囲と今の値、F′(x₀) など */
  accum?: {
    at: number
    min: number
    max: number
    reversed: boolean
    defined: boolean
    /** F(x₀) = ∫_a^{x₀} … の LaTeX（値の行に出す） */
    formula: string
    slope?: number
    /** F′ = f と言えるときの f(x₀) */
    integrandAt?: number
  }
  /** 定積分の近似（1 変数の定積分だけ。描けない形なら error） */
  riemann?: {
    method: import('./latex').RiemannMethod | null
    n: number
    /** 近似の値・正確な積分の値 */
    approx?: number
    exact?: number
    error?: string
  }
}

/** 立体の切り口: 画面の軸 axis（0: 横, 1: 奥, 2: 縦）に垂直な平面で切り、片側だけを表示する */
export interface CutStyle {
  enabled: boolean
  axis: 0 | 1 | 2
  /** 切る位置（その軸の座標） */
  pos: number
  /** false なら座標が pos 以下の側を残す。true なら pos 以上の側を残す */
  flip: boolean
}

/** 計算担当に渡す切り口の指定（切らないなら null） */
export type CutRequest = { axis: number; pos: number; keepBelow: boolean } | null

/** 切り口のふた（陰関数・範囲で重ねた立体の中身を、切り口の平面で切った部分） */
export interface CapData {
  positions: Float32Array
  normals: Float32Array
  indices: Uint32Array
  /** 頂点ごとの色分けの値（粗い版で、本体が値で色を付けるとき。無ければ省略） */
  complexValues?: Float32Array
  /** 座標系で移した先 T(q)（頂点ごとに 3 つ。粗い版で、座標系を使うとき。無ければ省略） */
  target?: Float32Array
  /** 頂点を送る基準点（文書 3 の K0）。positions はこの点からの差。0 なら省略（切り口のふたの返事だけ。粗い版は本体と同じ点） */
  origin?: [number, number, number]
  /** 表示範囲の形で切ったふたの縁の線（切れ目は NaN。regionCap.ts） */
  edges?: Float32Array
}

/** Rust 側で作ったメッシュ */
/** 3D の陰関数を光線で描くための GLSL と uniform の値（計算エンジンの Gpu3d） */
export interface Gpu3dInfo {
  /** gR・gRd・gRi と下請けの関数。スライダーのパラメータは uniform の配列 uParam */
  glsl: string
  /** uParam の順のパラメータの名前と、今の値 */
  params: string[]
  values: number[]
  /** 表示中の座標 q から式の座標（元の座標 x, y, z, w, …）P への 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]） */
  affine: number[]
  /** 表示中の 3 つの座標の番号（回転だけが変わった結果で、その行を書き換える） */
  axes: number[]
  /** 表示していない座標の速い道（文書 10 の SL5 の 5。sliceVolume.ts の hiddenOffsets）。無ければ省略 */
  hidden?: number[]
}

export interface MeshData {
  /** 規則格子の再射影。Worker からは indices の代わりに一辺の頂点数を送り、plotClient が補う */
  gridSide?: number
  /**
   * 頂点を送る基準点（文書 3 の K0）: 中心が大きく幅が小さい表示範囲では、座標の Float32Array（positions・線・点・印・粗い版・
   * 移した先など）は全部この点からの差。描くときは図形の position をこの点にする（three.js は位置を f64 で合成する）。
   * ふつうの表示範囲では 0 で、省略する。注目する点（poi）・画像の範囲などの Float64Array は元の座標のまま
   */
  origin?: [number, number, number]
  positions: Float32Array
  normals: Float32Array
  indices: Uint32Array
  /** 粗い版の三角形の頂点番号（視点を動かしている間に描く。空なら indices をそのまま描く） */
  lodIndices: Uint32Array
  /** 自分の頂点を持つ粗い版（陰関数。F の格子を間引いて作り直したもの）。無ければ null */
  lod: CapData | null
  /** 格子線用の座標（空なら positions を使う） */
  gridCoords: Float32Array
  /** 複素数の色分け: 頂点ごとの (Re w / |w|, Im w / |w|, log₂|w|)。空なら単色 */
  complexValues: Float32Array
  /** 曲線なら true（positions は点の列で、途切れる所に NaN） */
  curve: boolean
  /** 媒介変数表示の立体（閉じた面で外向き）なら true。切り口のふたは描画側で作る */
  solid: boolean
  /** 2D 表示の z = f(x, y) の塗り分け（格子線用の座標の3つ目が値。値で色の濃さを変える） */
  heat: boolean
  /** 媒介変数の名前 */
  params: string[]
  /** 媒介変数の範囲の長さ */
  paramSpan: ParamSpan
  /**
   * 頂点に掛ける 1 次式 q = M p + t（[M の 1 行目, t₀, 2 行目, t₁, 3 行目, t₂] の 12 個）。回す前の形で作った陰関数だけ。
   * 描画側は 3D オブジェクトにこれを掛ける（回転だけが変わったときは、メッシュを作り直さず、これだけが届く）。無ければ null
   */
  transform: Float64Array | null
  /** true なら形は前と同じで、transform だけが新しい（メッシュの配列は空） */
  transformOnly: boolean
  /** 表示していない座標の値で色を付けるなら [最小, 最大]（値は complexValues の 1 つ目）。付けないなら null */
  valueRange: [number, number] | null
  /**
   * 値の塗り（文書 10 の SL3）: 3 変数の関数（3D は伝達関数、2D は断面の値の塗り）・2D の断面の値の塗り（w = f の値・陰関数の F の値・
   * 3 重積分の図）。valueRange は設定の箱の全体で決めた色の範囲（断面の位置・画面の範囲によらない）。2D では格子用の座標の 3 つ目も値（等値線）
   */
  valuePaint?: boolean
  /** 3 変数の関数の伝達関数の値の符号（文書 22 の RC9）: 99 % 以上が正なら 1、負なら −1。混じるなら省略 */
  valueSign?: number
  /**
   * 伝達関数で描くなら、格子（1 辺 n 点。x が最も速く変わる）での値。無ければ省略。
   * Uint16Array は実数の伝達関数の (値, x差分, y差分, z差分) の半精度テクスチャ。
   * box は格子の箱 [x の下・上, y, z]（表示範囲と違うときだけ）。edge は値のある所の縁までの距離（負なら値がある側。どこでも値があれば無し）。normals は不等式の領域の霧（valueRange が null）だけ: 点ごとの境目の向き（regionNormals。霧の陰影の法線を 1 回の読みで取る。Q7）
   */
  /** unit は GPU に渡すときに値を割る数（volumeGradient.ts の valueUnit。無ければ 1）。Uint16Array の values はもう割ってある */
  volume?: { n: number; values: Float32Array | Uint16Array; unit?: number; normals?: Uint8Array; edge?: Float32Array; box?: number[]; /** 格子の座標 → 画面の座標の射影変換（行の順の 16 個。4 次元以上の見方。ndPlace.ts）。near は視点の手前を切る平面（4 個ずつ。2 段の透視では段ごとにも） */ place?: number[]; near?: number[] }
  /** 2D 表示の曲線・不等式の領域を画素ごとに描くための GLSL（計画 12 章の G4）。GPU に移せない式では省略 */
  gpu2d?: import('./gpu2dMaterial').Gpu2dInfo
  /** 3D の陰関数を光線で描くためのもの（計画 12 章の G5・G7）。GPU に移せない式では省略 */
  gpu3d?: Gpu3dInfo
  /** 画素ごとの値の画像（文書 4 の B0。吸引域・FTLE・LIC。PlotRequest の flow で頼んだときだけ）。2D 表示で平面に貼る */
  raster?: import('./rasterColor').RasterInfo
  /** 2D 表示の脱出時間の図（文書 3 の F2。`escape` の行だけ）。画素ごとに GPU で描く（GPU に移せない式は予備の画像） */
  fractal?: import('./fractalMaterial').FractalInfo
  /** 3D のフラクタル（文書 3 の I3。`menger`・`mandelbulb` の行）。3D 表示で、距離の見積もりの光線で描く（deMaterial.ts） */
  de?: import('./deGlsl').DeInfo
  /** GPU の描き方を使えない理由（式の ⚙ に出す）。使えるなら空 */
  gpuReason?: string
  /** 陽関数の注目する点（[x, y, z, 種類, 塗り, 相手, …] の 1 点 6 個。種類は 0: 極大, 1: 極小, 2: 鞍点, 3: 零点, 4: 縦軸との交点, 5: そのほかの停留点。poiText.ts）。無ければ省略 */
  poi?: Float64Array
  /** 2D 表示で、縦の座標を使う行か（y = x^2 + z など。札の座標を (x, y, 0) にする。文書 15 の D5） */
  usesVertical?: boolean
  /** 脱出時間の行で、規則が多項式でない（深い拡大に入らない。文書 3 の K2）。無ければ省略 */
  noDeep?: boolean
  /** 2D 表示の不等式の領域の境目の線（実線。点の列で、途切れる所に NaN）。無ければ省略 */
  outline?: Float32Array
  /** outline の点ごとの値（ベクトル場の流線の大きさ ‖F‖。valueRange の色の対応表で塗る）。無ければ省略 */
  outlineValues?: Float32Array
  /** 列ベクトル・固有ベクトルの矢印。実線は軸、メッシュは矢じり */
  vectorArrows?: boolean
  /** 白丸を描く位置（点ごとに 3 つ） */
  holes?: Float32Array
  /** 極限の近づく点での定義値（座標 3 つ）。塗りつぶした点で描く。 */
  limitPoint?: Float32Array
  /** 主の描画物が極限値を表す。元の関数・数列は limitSource に入る */
  isLimit?: boolean
  /**
   * 多変数の極限の経路の線（文書 2 の X0。点の列、経路の間は NaN）と、点ごとの値（その経路の極限の値。有限でなければ NaN）。
   * 値で色を付け、面の手前に描く。無ければ省略
   */
  multiPaths?: Float32Array
  multiPathValues?: Float32Array
  /** 主の描画物（元の関数の曲面）を薄く描く（多変数の極限。D9） */
  faint?: boolean
  limitSource?: Float32Array
  limitSourceTarget?: Float32Array
  /** 白丸を座標系で移した先 */
  holesTarget?: Float32Array
  limitPointTarget?: Float32Array
  /** ベクトル場なら true（矢印・流線を、鮮やかな色の対応表 vivid で塗る） */
  vivid?: boolean
  /** 曲率で色分けしたなら true（0 を中心にした発散型の色の対応表 diverge で塗る。計画 N2） */
  diverging?: boolean
  /** 曲率の色分けを使える図形か（式の ⚙ に選ぶ欄を出す） */
  curvatureAvailable?: boolean
  /** 位相を調べられる図形か（式の ⚙ に「位相を調べる」を出す。文書 1 の U0） */
  topologyAvailable?: boolean
  /** 調べた位相（PLOT_TOPOLOGY を付けたときだけ） */
  topology?: TopologyComponent[]
  /** 次元を測れる図形か（式の ⚙ に「次元を測る」を出す。文書 3 の I4） */
  dimensionAvailable?: boolean
  /** 測った次元（PLOT_DIMENSION を付けたときだけ。[D, 段の数, R², 箱の小さい方, 大きい方, 相似次元, 境目の画素数]） */
  dimension?: number[]
  /** 次元を測れなかった理由 */
  dimensionNote?: string
  /** 「…」の略記の読み方の文（LaTeX。計算エンジンの ellipsis_reading。文書 19 の D7）。無ければ省略 */
  reading?: string
  /** 読み方を、行をまるごと置き換える明示の書き方（LaTeX。複数行は改行で区切る。文書 19 の EL9）。無ければ省略 */
  rewritten?: string
  /** 座標を使う入れ子の … の行か、座標を含む ∞ の Σ・Π の行か（式の ⚙ に「段 m」を出す。文書 19 の EL4・D13・D28） */
  nestStageAvailable?: boolean
  /** 段 m が、座標を含む ∞ の Σ・Π の m 項の部分和・部分積か（計算エンジンの stage_series。文書 19 の D28） */
  stageSeries?: boolean
  /** IFS の点ごとの色の位置（0〜1。点の並びと同じ順。文書 3 の F8。計算エンジンの ifs_shades） */
  ifsShade?: Float32Array
  /** 2D 表示で結び目の図にできる行か（式の ⚙ に「結び目の図」を出す。文書 1 の U4） */
  knotAvailable?: boolean
  /**
   * 結び目の図で切る前の、射影した曲線の点（#369。positions と同じ基準点・NaN で切れ目・縦の座標は高さのまま）。
   * 画面が ⚙「結び目の図」の行をまとめて、行をまたぐ交わりも切り直す（knotLinks.ts）。切っていない行では無し
   */
  knotLines?: Float32Array
  /** リーマン面にできる行か（式の ⚙ に「全部の枝をつなげて描く」を出す。文書 1 の R2） */
  riemannSurfaceAvailable?: boolean
  /** リーマン面にできる行で、log のように枚数を打ち切る関数か（⚙ に枚数の欄を出す） */
  riemannSurfaceTruncated?: boolean
  /** リーマン面にできる行で、方程式 {(z, w) | P(z, w) = 0}（P は w の 2 次以上の多項式）の行か（文書 1 の R4・D5） */
  riemannSurfaceEquation?: boolean
  /**
   * リーマン面で描いたなら、計算エンジンの MeshResult.riemann_info（R2: [枚数, 打ち切ったか, つなげなかった三角形, 端の三角形,
   * 発散する所の三角形, 分岐点の数 k, 分岐点の (Re, Im) × k]、続けて R3: [種数, 理由, 閉じた面の成分の数, Σ(e − 1), 行の数 m,
   * 行ごとに Re, Im, 場所, 印, 巡回の数 c, 長さ × c, 描いた面の位相の成分の数 q, 8 × q, 印の点の数, 印の n 次元の点]。読むのは riemannText.ts）
   */
  riemannSurface?: number[]
  /** 測地線の線（点の列、切れ目は NaN。計画 N3）。式の色を暗くした色で描く */
  geodesic?: Float32Array
  /** 分野ごとの見方の絵（文書 25。over でなければ、ほかの配列は空） */
  scene?: SceneData
  /** 測地線の始点の欄の名前（使えない図形なら省略） */
  geodesicVars?: string[]
  /** 同じく、厳密な不等式（`<`・`>`）の境目の線（点線で描く） */
  outlineDashed?: Float32Array
  /**
   * 集合の境界の数（文書 11 の BD2。2D の領域だけ）: [開閉 (0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない), 境界の長さ, そのうち集合に入る分,
   * 薄い部分の長さ, 切れ目の長さ, 白丸の数, 黒丸の数, 表示範囲の端で切れたか 0/1]。文にするのは PT0
   */
  setInfo?: number[]
  /** 外部の塗り（文書 11 の PT0。依頼の boundary.paint のときだけ）: 領域の外（表示範囲の中）の三角形の頂点 (x, y, 0) を 3 つずつ */
  setOutside?: Float32Array
  /** 依頼で内部・境界・外部の塗り分けを頼んだか（境界の線を太く、画素ごとの描き方では外を uOutside で塗る） */
  setPaint?: boolean
  /**
   * 点を調べた結果（文書 11 の PT1。依頼の boundary.probe のときだけ）: [p の x, y, z, 半径 ε, 距離の種類, 位置 (0 内点 / 1 境界点 / 2 外点),
   * 境界までの距離（無ければ Infinity）, 入るか 0/1, 次元 2/3, 距離が近似か 0/1]
   */
  setProbe?: number[]
  /** 球と集合の重なり B(p, ε) ∩ V の三角形（PT1。2D だけ）: 頂点 (x, y, 0) を 3 つずつ */
  setProbeFill?: Float32Array
  /** 「点を調べる」を使える行か（2D・3D の不等式の領域） */
  setProbeAvailable?: boolean
  /**
   * 連結成分を数えた結果（文書 11 の PT2。依頼の boundary.components のときだけ）: [成分の数, 穴の数, 表示範囲の端で切れている成分の数,
   * 小さすぎて数えていない部分の数, 横の升の数, 縦の升の数]。成分ごとの色は raster（分類の画像）で、領域の塗りの代わりに置く
   */
  setComponents?: number[]
  /** 「連結成分を数える」を使える行か（2D の不等式の領域で、境界だけ・曲線の集合でないもの） */
  setComponentsAvailable?: boolean
  /**
   * 像集合の重なりの回数（文書 13 の MP0。依頼の multiplicity のときだけ）: [最大, 像の面積, 重なりを数えた面積, 向きを付けた面積,
   * 1 重, 2 重, 3 重, 4 重以上の面積, 重なりか（0・1）]。個数の画像は raster（種類 3）
   */
  multiplicity?: number[]
  /** 重なりの回数を数えられる行か（2D の、入力 2 つ・出力 2 つの像集合） */
  multiplicityAvailable?: boolean
  /**
   * 逆関数の枝（文書 13 の MP1。依頼の branches のときだけ）: [状態, 範囲の下, 上, 行の種類, 区間の数 n, (下の端, 上の端, 向き, 端の印) × n]。
   * 状態 1 求めた・2 区間が多すぎる・3 求められない。行の種類 0 定義の行・1 y = f⁻¹(x) の行。向き 1 増える・−1 減る・0 一定。
   * 端の印はビット 0 下の端を含まない・1 上の端を含まない・2 下の端が範囲の端・3 上の端が範囲の端
   */
  inverseBranches?: number[]
  /** 逆関数の枝の線（点ごとに 3 つ。NaN で切る）と、線ごとの [最初の点, 点の数, 明暗（0・1）, 破線か（0・1）] */
  branchLines?: Float32Array
  branchParts?: number[]
  /** 逆関数の枝を使える行か（2D の、1 変数の関数の定義の行と y = f⁻¹(x) の行） */
  branchesAvailable?: boolean
  /** 凸性（文書 13 の PO1。依頼の convex で調べたときだけ。並びは relationText.ts の convexText） */
  convex?: number[]
  /** 凸か調べられる行か（2D の、1 変数の関数の定義の行・2D の集合の定義の行） */
  convexAvailable?: boolean
  /** 関係の判定（文書 13 の RL7。依頼の relation で判定したときだけ。並びは relationText.ts） */
  relation?: number[]
  /** 関係の定義の行か（依頼の relation のときだけ） */
  relationAvailable?: boolean
  /** 有向グラフ（文書 13 の FN1）にできる行か（依頼の relation のときだけ） */
  diagramAvailable?: boolean
  /** 矢印図（文書 13 の FN3）にできる行か（0 できない・1 関係・2 合成・3 像・逆像） */
  diagramArrows?: number
  /** 図の点の色分け（FN3。2D の矢印図だけ）: 点ごとに [横, 縦, 色分け]（1 灰色・2 赤・3 塗った丸。基準点を引かない座標） */
  diagramNodes?: number[]
  /** 図の中の札（FN1。2D の有向グラフだけ）: 札ごとに [横, 縦, 外向きの横, 外向きの縦]（基準点を引かない座標）と、その文字 */
  labels?: number[]
  labelTexts?: string[]
  /**
   * 同値類の行（文書 13 の QT0。core の MeshResult.class_info）: [状態, 成分の数 k, a × k, 範囲の下, 上, 点の数 n, 点 × n, 区間の数 m, (下, 上) × m, 塗り分け]。
   * 状態 1 類・2 同値関係でない。塗り分け 0 できない・1 値・2 周期（[[`classText`]]）。塗った画像は raster（種類 4）
   */
  classInfo?: number[]
  /**
   * 「写像か」の色分け（文書 13 の RL8。依頼の relationCounts で数えたときだけ）: [向き（0 x ごと・1 y ごと）, 下, 上, 列の数, 帯を出したか（0・1。
   * 自動で 0 個・2 個以上の列が無ければ 0）, 続きの数 m, (始め, 終わり, 個数, 確か) × m]。個数は 0 以上・−1 無限・−2 画面の外にだけある・−3 台の外。
   * 帯の画像は raster（種類 3・fibres）
   */
  relationCounts?: number[]
  /** 「写像か」を数えられる行か（依頼の relationCounts のときだけ） */
  relationCountsAvailable?: boolean
  /**
   * 点の列の集積点・孤立点と、曲線の閉包（文書 11 の PT3。core の MeshResult.set_accumulation の並び。[[`accumulationText`]]）。
   * 集合の行で集合に入る集積点は、画面が二重の丸（◎）で描く
   */
  setAccumulation?: number[]
  /** 座標系で移した先 T(q)（頂点ごとに 3 つ。座標系を使う式だけ。無ければ省略）。描画側が移行のスライダーで positions と混ぜる */
  target?: Float32Array
  /** outline・outlineDashed を座標系で移した先 */
  outlineTarget?: Float32Array
  outlineDashedTarget?: Float32Array
  /**
   * 添えの線・点（面・領域・曲線と一緒に描く、次元の低い部分。`(x^2+y^2)(z-1)=0` の z 軸、集合の和の点・線、段差の飛ぶ線の上の解）。
   * 式の色で描き、GPU で画素ごとに描くときも重ねる
   */
  extra?: Float32Array
  extraTarget?: Float32Array
  /** 添えの線を、式の色を明るくした色で描く（写像の行の 2 つ目の族 u 一定。文書 4 の C0） */
  extraLight?: boolean
  /** 添えの線を文字の色で描く（関係の反例の印の線。式の色の領域の上でも見えるように。文書 13 の D6） */
  extraInk?: boolean
  /** 塗った丸の印（写像の行の等角でない点 f′ = 0。文書 4 の C1）と、その移した先 f(z₀) */
  marks?: Float32Array
  marksTarget?: Float32Array
  /** marks の初めの何個が、跳びの端の ●（文書 25 の FV20）か。行の色で塗る（ほかの印は文字の色） */
  jumpMarks?: number
  /** 軌跡の行（文書 6 の L2）の今の点・作図の点と線・曲線の頂点ごとの媒介変数の値。軌跡の行でなければ無し */
  locus?: LocusData
  /** 線形写像の行（文書 14 の LX1）の鍵・部品・文。線形写像の行でなければ無し */
  linear?: LinearData
  /**
   * 2 次形式の行（`\vec{x}^{T}A\vec{x}=c`。文書 14 の LX10）の主軸の部品（役は linearKeys.ts の ROLE.axis。動かさない）。
   * 2 次形式の行でない・主軸を描けない（x, y, z をそのまま表示していない・2D 表示の 3×3）なら無し。Viewer が線形写像の層で描く
   */
  quadraticAxes?: Pick<LinearData, 'parts' | 'points'>
}

/**
 * 線形写像の行（`\vec{x}\mapsto A\vec{x}`。文書 14 の LX1）の、計算エンジンが返すもの。
 * 部品（格子・単位正方形・単位円・基底）は動かす前の位置で、画面が鍵の行列 K(s) を掛けて動かす（2.2・2.3）
 */
export interface LinearData {
  /** 鍵（linearKeys.ts）。[n, k, K_1 …] を読んだもの */
  keys: import('./linearKeys').Keys
  /** まっすぐの道で途中で潰れる s（LX2 で使う） */
  collapse: number[]
  /** 部品: 役（linearLayer.ts の ROLE）・形（SHAPE）・動かさないか・points の中の始まり（点の番号）・点の数 */
  parts: { role: number; shape: number; fixed: boolean; start: number; count: number }[]
  /** 全部の部品の動かす前の点（3 つずつ） */
  points: Float32Array
  /** 止まった文: [種類, 行列式と階数, 固有値, 特異値]（無い文は空） */
  texts: string[]
  /** 積・べきの因子の名前（写す順。LX7。分けられなければ空。「順に写す」を外していても入る） */
  stages: string[]
}

/** 軌跡の行（`\operatorname{locus}(M, t)`。文書 6 の L2）の、曲線のほかに描くもの。座標は表示中の 3 つの座標（2D は縦 0） */
export interface LocusData {
  /** 今の点 [x, y, z, 媒介変数の値]（媒介変数と同じ名前のスライダーがあるときだけ） */
  now?: number[]
  /** 作図の点（3 つずつ）と名前 */
  named: Float32Array
  names: string[]
  /** 作図の線分の端（線分ごとに 6 個） */
  construction: Float32Array
  /** 曲線の頂点ごとの媒介変数の値（positions の頂点と同じ順。線の切れ目は NaN。N4 のドラッグで使う） */
  ts: Float32Array
  /** 軌跡の方程式（文書 6 の L4。PLOT_LOCUS_EQUATION を付けたときだけ） */
  equation?: LocusEquation
  /** 除く所の部分（文書 6 の L5）の点線（表示中の座標の点を 3 つずつ。NaN で線を切る）。無ければ無し */
  excluded?: Float32Array
}

/**
 * 軌跡の方程式（媒介変数を消した多項式。文書 6 の L4）。state: found は求めた、failed は求められない（note に理由）、
 * pending は動かしている間で、まだ求めていない（止まったら求める）。latex は「… = 0」の式と、あれば読みやすい形（平方完成など）
 */
export interface LocusEquation {
  state: 'found' | 'failed' | 'pending'
  latex: string[]
  note: string
  /**
   * 除く所（文書 6 の L5）の文章（「ただし点 $(-1, 0)$ を除く」。`$…$` の中は LaTeX）。除く所が無ければ空か無し。
   * excludedNote は、除く所を調べられなかった理由
   */
  excluded?: string
  excludedNote?: string
  /** 動かしている間で、除く所をまだ調べていない（止まったら調べる）。excludedStale は、前の範囲の除く所を薄く出したまま */
  excludedPending?: boolean
  excludedStale?: boolean
}

// ---- Web Worker とのやりとり ----

export interface PlotRequest {
  requestId: number
  /** どの式の依頼か（媒介変数表示の計算結果を、式ごとに使い回すため） */
  itemId: number
  source: string
  domain: Domain
  /** 陽関数の細かさ（1辺のマス数） */
  resolution: number
  /** 陰関数の細かさ（立方体の1辺のマス数） */
  implicitResolution: number
  ranges: ParamRanges
  /** ほかの行で定義されているパラメータ */
  params: Record<string, ParamValue>
  space: {
    dims: number
    axes: number[]
    slice: number[]
    /** 各座標の範囲の式 [最小, 最大]（計算エンジン用の式。重ねない座標は null） */
    ranges: ([string, string] | null)[]
    samples: number
    /** 回転角（ラジアン） */
    rotation: number[]
    center: number[]
    /** 4次元の遠近法の視点までの距離（0 なら遠近法なし） */
    perspective: number
    /** 4 次元以上の空間から見るときの、世界の回転（行ごとに並べた正方行列）・透視の奥行きの座標と距離・世界と一緒に回る箱（座標ごと。空なら箱なし）。無ければ今までの射影 */
    nd?: { /** 2 段目の透視（計算エンジンの nd_second） */ second?: { depth: number; distance: number }; /** 軸が多いとき: turn に並べた行の番号（使う行だけ。1 行の長さが次元） */ rows?: number[]; turn: Float64Array; depth: number; distance: number; lo: Float64Array; hi: Float64Array; at: Float64Array }
  }
  /**
   * 式で決めた表示範囲（計算エンジン用の条件の文。`x^2+y^2+z^2<=4`・`∧`・`∨`）。この内側だけを描く。変数は行の回転の後・世界の回転の前の座標
   * （x, y, z, w, …）で、space.nd の箱と同じもの。計算する直方体（domain）は変わらない。無ければ今までどおり。2D と座標系を使う行には効かない
   */
  region?: string
  /** 範囲で重ねるパラメータ → [最小, 最大] */
  stacks: Record<string, [number, number]>
  /** 切り口（陰関数・範囲で重ねた立体のふたを作る） */
  cut: CutRequest
  /** 陽関数の複素数の色分け */
  complexMode: ComplexMode
  /** 表示していない座標の見せ方（番号は HIDDEN_MODE_ORDER。0 か null なら断面） */
  hidden: { mode: number; count: number } | null
  /** 伝達関数の陰影・ぼやけた面を使わないときは、差分の準備を省く。 */
  skipVolumeGradient?: boolean
  /** 座標を複素数にする */
  complexCoords: boolean
  /**
   * ベクトル場の矢印の数（0 なら既定）と、長さをそろえるか。view は 2D の画面の横の幅（文書 10 の VW3。
   * 矢印・流線の始点を、間隔「画面の幅 / 本数」の平面に固定した格子に置く。無ければ表示範囲の横の幅）。
   * normal は 2D で面に垂直な成分を色にするか（文書 10 の SL8。無ければ入）
   */
  arrows?: { count: number; unit: boolean; stream: number; view?: number; normal?: boolean }
  /** 2D の縦の倍率（文書 25 の FV23a。1 なら無し）。矢じり・矢印の間隔・画像の画素の数だけに効く */
  aspect?: number
  /**
   * 2D の対数の軸（文書 25 の FV23b。横・縦。どちらもふつうなら無し）。対数にした軸の domain・画面 V は log₁₀ の値で、
   * 計算エンジンが本当の値に直す（注目する点は本当の値で返る）
   */
  log?: [boolean, boolean]
  /**
   * 設定の箱（文書 10 の VW3。2D で domain が画面に合わせた計算する範囲のときだけ）。常微分方程式の解・流れの絵の
   * 「止める箱」を、この箱と domain を合わせた箱から決める（拡大しても解曲線が途中で切れない）
   */
  home?: Domain
  /**
   * 注目する点だけの頼み（文書 15 の PI2・D11。2D で選んだ行だけ）。計算担当は図形を作らず、注目する点だけを PoiResponse で返す。
   * view は画面 V [横の最小, 最大, 奥の最小, 最大]（PI3 の上限で使う）。partners は交点の相手の行（PI4。同じ平面の、見えている曲線の行。D12）
   */
  poiOnly?: { view: [number, number, number, number]; partners?: PoiPartner[] }
  /**
   * 断面の積分 A(c) だけの頼み（文書 10 の SL6）。計算担当は図形を作らず、縦の座標（axes[2]）を c ∈ [lo, hi] のチェビシェフ・ロバットの点 n 個に
   * 固定した 2 重積分を SliceAreaResponse で返す（設定の箱は home。無ければ domain）
   */
  sliceArea?: { lo: number; hi: number; n: number }
  /**
   * どこの断面かの小さな 3D の図の粗い形の頼み（文書 10 の SL7）。計算担当はふつうに 3D の形を作って返すが、作った形を覚えない
   * （式ごとの覚えた形・回す前の形の予約を、本体の依頼と別の番号でも持ち続けないように）
   */
  inset?: boolean
  /**
   * ためた格子の頼み（文書 10 の SL5。道 3）。計算担当は値の塗りの代わりに、設定の箱（domain）を各軸 n 点に分けた格子の z0 ≤ z < z1 の層の値を
   * SliceVolumeResponse で返す（作った形・覚えた形には触らない）。依頼は sliceVolume.ts の volumeRequest で作る
   */
  volume?: { n: number; z0: number; z1: number }
  /** 常微分方程式の初期値（計算エンジン用の式。成分ごと。空なら既定） */
  odeInit?: string[]
  /** 常微分方程式の初期時刻（計算エンジン用の式。空なら 0）と、前の保存データか（#131） */
  odeStart?: { src: string; legacy: boolean }
  /**
   * 常微分方程式の厳密解の一覧（厳密値の道の ode_plot。文書 8 の OD2）。初期値の合う解曲線を、数値解と照らし合わせてから厳密解の式の値で描く。
   * 計画 2.5 の exactSource の代わり（傾きの場・吸引域・リストの初期値はそのままにするため、式を差し替えずに計算エンジンへ渡す）
   */
  odeExact?: string
  /** ポアンカレ断面（文書 4 の B6。計算エンジン用の式。無ければ描かない） */
  section?: OdeSectionRequest
  /**
   * 流れの絵の画像（文書 4 の B0・2.4。kind: 1 LIC、2 FTLE、3 吸引域。time は T、length は LIC の歩数、targets は吸引域の収束先。無ければ作らない）。
   * ftle.sheet は点の置き方（B9）: 0 ならかたまり、そうでなければ「一面に」の点の数の目安（sheetCount）
   */
  flow?: { kind: number; time: number; length: number; targets: string; px: [number, number]; ftle?: { dir: number; blobs: boolean; centers: string; sheet: number } }
  /** 測地線の欄（計算エンジン用の式を改行でつないだもの。空の文字列なら描かない。計画 N3） */
  geodesic?: string
  /** 極小曲面 weierstrass(f, g) の格子を極 z = u e^{iv} にするか（文書 4 の J0。無ければ長方形 z = u + iv） */
  weierstrassPolar?: boolean
  /** 周転円を k の順に並べるか（文書 4 の E1。無ければ半径の大きい順） */
  epicyclesByK?: boolean
  /** 分野ごとの見方の ⚙ の値（文書 25。「鍵=値」の行。views/settings.ts の viewRequest） */
  view?: string
  /** 脱出時間の図の脱出半径（文書 3 の F2・D3。無ければ既定の 256） */
  fractal?: { radius: number }
  /**
   * 深い拡大の表示（文書 3 の K1。deepView.ts）。あれば表示範囲は「中心 (re, im) からのずれ ÷ 10^k」の座標で、
   * 脱出時間の図は f64 の予備の画像で描く（摂動法は K2・K3）
   */
  deep?: { re: string; im: string; k: number }
  /** 深い拡大を GPU の摂動法で描くか（文書 3 の K3。画面が浮動小数点のテクスチャに描けるとき。無ければ K2 の CPU の予備の画像） */
  deepGpu?: boolean
  /** 深い拡大で、脱出時間の回数を深さに合わせて増やすか（文書 3 の K4・D9。⚙ の「深さに合わせて増やす」。無ければオン） */
  deepIter?: boolean
  /**
   * 点の群を動かす見せ方（文書 3 の F5）。rect は始めの点の範囲 [x₀, x₁, y₀, y₁]（空なら表示範囲に入る最大の正方形）、nx・ny は横・縦の数。
   * 計算エンジンは GLSL に移せない式だけ、点の群の軌道を前もって計算する（無ければ固定の見せ方）
   */
  iterate?: { rect: number[]; nx: number; ny: number }
  /** 2 変数のニュートン法（文書 3 の F6 の 2）に X = 0・Y = 0 の曲線と根を重ねるか（無ければ重ねる） */
  newtonCurves?: boolean
  /** フラクタルの行（脱出時間・ニュートン法・収束・iterate）だけが使う定義の名前（カンマ区切り。文書 3 の F7 の 2）。この定義の行は図を描かない */
  fractalDefs?: string
  /**
   * 集合の見せ方（文書 11 の PT0・PT1。paint: 2D の領域の内部・境界・外部を塗り分ける。
   * probe: 点を調べる欄（点・半径・距離の種類を改行でつないだ計算エンジンの式。空なら調べない）。
   * components: 2D の領域の連結成分を数えて、成分ごとの色の画像を作る（PT2）。無ければどれもしない）
   */
  boundary?: { paint: boolean; probe?: string; components?: boolean; terms?: number }
  /**
   * 像集合の重なりの回数（文書 13 の MP0）。mode: 0 数えない（数えられる行かだけ）・1 自動（重なりがあるときだけ画像）・2 いつも。
   * px は画面の大きさ（画像の画素の数を決める）。2D 表示の像集合の行だけ付ける
   */
  multiplicity?: { mode: number; px: [number, number] }
  /** 逆関数の枝を求める（文書 13 の MP1。⚙ を入れた行だけ）。view は画面 V [x0, x1, y0, y1]（区間を数える範囲。無ければ空） */
  branches?: { view: number[] }
  /** 凸性を調べる（文書 13 の PO1。⚙ を入れた行だけ）。on: 調べるか（動かしている間は false）・witness: 反例の弦の印・view: 画面 V（無ければ空） */
  convex?: { on: boolean; witness: boolean; view: number[] }
  /**
   * 関係の判定（文書 13 の RL7。集合・⇔ の行だけ付ける）。judge: 0 判定しない（関係の行かだけ。動かしている間）・1 自動（D3）・2 いつも。
   * witness: 反例の印の性質の番号（−1 は出さない）。view: 表示範囲 [x0, x1, y0, y1]（台が全体なら調べる範囲）。
   * shape: 有限集合の見せ方（FN1・FN2。0 格子の点・1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す）、frame: 図を並べる枠（無ければ view）
   */
  relation?: { judge: number; witness: number; view: number[]; shape?: number; frame?: number[] }
  /** 同値類の行（文書 13 の QT0。行に @class があるときだけ）。paint: 類ごとに塗る、view: 画面 V [x0, x1, y0, y1]、px: 画面の大きさ */
  classes?: { paint: boolean; view: number[]; px: [number, number] }
  /**
   * 「写像か」の色分け（文書 13 の RL8。relation と一緒に付ける。範囲は relation.view）。mode: 0 出さない（数えられる行かだけ）・1 自動・
   * 2 x ごと・3 y ごと。px は画面の大きさ（列の数を決める）
   */
  relationCounts?: { mode: number; px: [number, number] }
  /** 写像の行 z ↦ f(z) の格子（文書 4 の C0。無ければ長方形・16 等分） */
  conformal?: { polar: boolean; lines: number }
  /** 座標を使う入れ子の … の行を描く段 m（文書 19 の D13。無ければ極限） */
  nestStage?: number
  /** 線形写像の行（文書 14 の LX1）の格子の間隔（2D の方眼の間隔。3D・方眼が無ければ 1）と「順に写す」（LX7）。無ければ間隔 1 */
  linear?: { step: number; staged: boolean }
  /**
   * 積分の見せ方（文書 12）の設定。tall: 持ち上げを使う z = f の行の高さの切り詰めを、箱の高さの何倍まで広げるか（IV3。無ければ今のまま）。
   * keepSource: 像集合の曲面の頂点ごとの入力側の位置 (u, v, 0) を mesh.target に入れる（IV8 の「平らに広げる」）
   */
  integralView?: { tall?: number; keepSource?: boolean }
  /**
   * 座標系（計算エンジン用の式。無ければ直交座標）。map は組 (X, Y, Z) の式、ranges は作る範囲 [最小, 最大] × 3（式）、
   * names は座標の名前 3 つ（カンマ区切り。r,theta,phi など。空なら x, y, z だけ）。
   * 座標系があると、domain の代わりに作る範囲で図形を作る（画面の箱は domain のまま）。
   * linear: 線形写像の行を選んだ式（文書 14 の LX5）。恒等の座標系 (x, y, z) で頼み、行き先（target）は送らない（画面が鍵の行列を掛ける）
   */
  coord: { map: string; ranges: [string, string][]; names: string; linear?: true } | null
  /**
   * ほかの行の定義（関数 f(x) = … など。計算エンジン用の式を改行でつないだもの。計画 docs/plan-math-notation.md の M0・M1）。
   * 計算担当は、これに描く式そのものを足して計算エンジンに渡す
   */
  definitions: string
  /** 式で書いたままのスライダーの行（`a=sqrt(2)`。改行区切り）。無ければ付けない（文書 33 の TI6） */
  written?: string
  /** 2D 表示（縦の座標を 0 にして平面に描く） */
  flat: boolean
  /** 2D 表示の描き方。true なら切り口（縦の座標 = 0 の平面との交わりの線）、false なら投影 */
  flatSlice: boolean
  /**
   * 2D の切り口の平面の位置（縦の座標 = flatPos。文書 10 の SL2。軸は巡回済み）。計算担当は plot・射影し直しの前に flat_position で渡す。
   * 無ければ 0（今までと同じ）
   */
  flatPos?: number
  /**
   * 結び目の図（文書 1 の U4）の切れ目の長さ（表示の座標。線の太さの 3 倍の画素）。2D 表示で ⚙ の「結び目の図」がオンのときだけ。
   * 計算担当は plot の前に knot_diagram で渡す。無ければ切らない
   */
  knotGap?: number
  /** リーマン面（PLOT_RIEMANN）の打ち切りの枚数（D2。1〜9）。計算担当は plot の前に riemann_sheets で渡す。無ければ 3 */
  riemannSheets?: number
  /** IFS のカオス・ゲームの点の数（文書 3 の I1）。計算担当は plot の前に ifs_style で渡す。無ければ既定の 100,000 */
  ifsPoints?: number
  /** 双曲平面の模型（文書 3 の Y0。1 なら上半平面）。計算担当は plot の前に hyperbolic_style で渡す。無ければ円板 */
  hyperbolicModel?: number
  /**
   * 座標系の座標面で切る（文書 10 の SL12）。map は座標系の写像の組（計算エンジンの式）、names は座標の名前（カンマ区切り。空なら x, y, z）、
   * order は画面の横・奥・縦に置く座標の番号（縦が固定した座標で、flatPos はその値）。same は同じ座標系を選んだ式か
   * （計算担当は座標系の式を送らずに、名前だけを coord_system で渡す）。計算担当は plot の前に flat_surface で渡す
   */
  surface?: { map: string; names: string; order: [number, number, number]; same?: boolean }
  /** 陽関数の段差の壁 */
  walls: boolean
  /** 媒介変数が4つ以上の図形の、面を描く所の分割数（1 なら範囲の両端だけ） */
  layers: number
  /**
   * そのほかの設定（ビットごと）。ビット 0（PLOT_NO_REFINE）: 形が急に変わる所を細かくしない（再生・ドラッグ中）。
   * ビット 1（PLOT_THOROUGH）: 陰関数の小さい図形を念入りに探す。ビット 2（PLOT_EDGES）: 辺だけで描く。
   * ビット 3（PLOT_LOCAL）: 回転だけが変わった依頼（plotClient が付ける）。計算担当が、面を返した後で陰関数の回す前の形を作る
   */
  flags: number
  /**
   * 重い陰関数の F の計算を、いくつかの Worker に分けるときの段階（無ければふつうに計算する）。
   * plan: かたまりの数だけ返す / chunks: かたまり from..to の値だけ返す / given: 渡した値でメッシュを作る
   */
  field?: { mode: 'plan' } | { mode: 'chunks'; from: number; to: number } | { mode: 'given'; values: Float32Array }
  /**
   * 流れの絵（吸引域・FTLE・LIC）の画像を横の帯に分けて、いくつかの Worker で計算するときの段階（文書 4 の B8。無ければふつうに計算する）。
   * plan: 計画だけ返す（prev は同じ式の前の計画。動かしている間、吸引域の収束先を使い回す）/
   * rows: 計画 plan の画像の行 from..to の答えだけ返す / given: 全部の帯の答え parts（行の順につないだもの）で画像を仕上げる /
   * slice: 計画 plan（5 つ目の断面の縦の座標を書き換えたもの）の画像を作って、画素の値（1 画素 2 つ）だけを返す（断面の積み重ねの 1 枚。文書 10 の SL9）
   */
  strip?:
    | { mode: 'plan'; prev: Float64Array | null }
    | { mode: 'rows'; from: number; to: number; plan: Float64Array }
    | { mode: 'given'; plan: Float64Array; parts: Float64Array }
    | { mode: 'slice'; plan: Float64Array }
}

/**
 * 流れの絵を帯に分ける途中の段階（計画・帯の行・断面の 1 枚）の返事。out は計画（最初の 6 つは [種類, 横の画素の数, 縦の画素の数,
 * 1 画素の答えの数の個数, 断面の縦の座標, 状態の数]）か帯の答えか断面の画素の値。流れの絵を作らない式なら空
 */
export type StripStageResponse =
  | { requestId: number; ok: true; out: Float64Array; ms: number }
  | { requestId: number; ok: false; error: string }

/** F の計算を分ける途中の段階（計画・一部の計算）の返事 */
export type FieldStageResponse =
  | { requestId: number; ok: true; chunks: number; values: Float32Array | null; ms: number }
  | { requestId: number; ok: false; error: string }

/** PlotRequest.flags のビット 0: 形が急に変わる所を細かくしない（再生・ドラッグ中。止まったら細かく計算し直す） */
export const PLOT_NO_REFINE = 1
/**
 * PlotRequest.flags のビット 3: 回転だけが変わった、細かく作る依頼（plotClient が付ける）。計算担当は表示する面を返した後で、
 * 回転が表示中の座標どうしだけの陰関数を回す前の形で（表示範囲より広く）作っておき、次に回すときは回すだけで描く。
 * 計算エンジン（plot）に渡すときは「回す前の形だけを作る」の意味になるので、計算担当はふつうの呼び出しではこの印を外す
 */
export const PLOT_LOCAL = 8
/** PlotRequest.flags のビット 1: 陰関数で、格子より小さい図形を念入りに探す（遅くなる。⚙ の設定） */
export const PLOT_THOROUGH = 2
/** PlotRequest.flags のビット 2: 媒介変数が3つ以上の図形を、辺だけで描く */
export const PLOT_EDGES = 4
/** ビット 15: 媒介変数が 4 つの図形・3 つの立体を、外側の境界（図形を 3 次元に写した像の縁）で描く（文書 16。3 つは AC6。PLOT_EDGES が勝つ） */
export const PLOT_OUTLINE = 32768
/** ビット 16: 次元 4・媒介変数 4 つの図形を、隠れた座標（w）のスライダーの値で切った断面で描く（文書 16 の AC4。次元が 4 でなければ外側の境界） */
export const PLOT_SECTION = 65536
/** 媒介変数が 4 つの図形・3 つの立体の描き方（PlotItem.apparent。断面は 4 つのときだけ） */
export type ApparentMode = 'outline' | 'section'
/** 描き方の選択の値（⚙ の「描き方」）: 標本の面・辺だけ・外側の境界・断面 */
export type DrawMode = 'sheets' | 'edges' | ApparentMode
/** 描き方の flags のビット（辺だけが勝つ） */
export function drawModeFlags(item: { edges?: boolean; apparent?: ApparentMode }): number {
  if (item.edges) return PLOT_EDGES
  return item.apparent === 'outline' ? PLOT_OUTLINE : item.apparent === 'section' ? PLOT_SECTION : 0
}
/** ビット 4: 陽関数の注目する点（極値・零点など）も求める（点を押すと値が出る機能。止まっているときだけ） */
export const PLOT_POI = 16
export const PLOT_SEQUENCE_TABLE = 32
/** ビット 6・7: 曲面をガウス曲率 K・平均曲率 H で色分けする（計画 N2） */
export const PLOT_CURVATURE_GAUSS = 64
export const PLOT_CURVATURE_MEAN = 128
/**
 * ビット 8: 2 段階の表示の粗い版（App が付ける。計算エンジンには渡さない）。計算担当は、覚えている回す前の形が
 * この依頼より細かくても捨てない（すぐ後に元の細かさの依頼が来るので、作り直すと無駄になる）
 */
export const PLOT_PREVIEW = 256
/** ビット 9: 像集合 {(x, y, z, f) | 条件} の最後の成分 f を、座標ではなく点の色の値にする（積分の図: 曲面・曲線の上の値の色） */
export const PLOT_VALUE_COLOR = 512
/**
 * ビット 10: 点での方向微分の学習表示の標本（点の周りの切り口の曲線と、72 の向きの方向微分）を作る（文書 2 の W2。
 * ⚙ で学習表示を入れている間だけ。θ を動かしても頼み直さない）
 */
export const PLOT_DIRECTIONAL = 1024
/** ビット 13: 曲面の位相（χ・縁・向き付け）を調べる（文書 1 の U0。計画のビット 8・9 は、計画を書く前から PLOT_PREVIEW・PLOT_VALUE_COLOR が使っていた） */
export const PLOT_TOPOLOGY = 8192
/** ビット 11: 次元を測る（文書 3 の I4。点・線・2D の曲線のボックス計数、2D の脱出時間の図の境目、相似変換だけの IFS の相似次元） */
export const PLOT_DIMENSION = 2048
/** ビット 14: 複素数の色分けの陽関数を、全部の枝をつなげた面（リーマン面）で描く（文書 1 の R2・D1。枚数は PlotRequest.riemannSheets） */
export const PLOT_RIEMANN = 16384
/** リーマン面の打ち切りの枚数の既定と範囲（D2） */
export const RIEMANN_SHEETS_DEFAULT = 3
export const RIEMANN_SHEETS_MAX = 9
/**
 * ビット 12: 軌跡の行の方程式（媒介変数を消した多項式。文書 6 の L4）を求める（⚙ の「方程式を求める」がオンの軌跡の行だけ）。
 * PLOT_NO_REFINE（動かしている間）と一緒なら、計算エンジンは覚えている答えだけを使う（無ければ pending）
 */
export const PLOT_LOCUS_EQUATION = 4096
/** 曲面の連結成分 1 つの位相（計算エンジンの MeshResult.topology の 8 個ずつ） */
export interface TopologyComponent {
  v: number
  e: number
  f: number
  chi: number
  /** 縁の輪の数 */
  boundaries: number
  orientable: boolean
  /** 3 枚以上の三角形が使う辺の数 */
  nonmanifold: number
  /** 縁の一部が表示範囲の箱で切れた所 */
  cutByBox: boolean
}
/** 曲率の色分け: gauss はガウス曲率 K、mean は平均曲率 H */
export type CurvatureMode = 'gauss' | 'mean'
/** 曲率の色分けのビット（無ければ 0） */
export function curvatureFlag(mode: CurvatureMode | undefined): number {
  return mode === 'gauss' ? PLOT_CURVATURE_GAUSS : mode === 'mean' ? PLOT_CURVATURE_MEAN : 0
}

/** 切り口の位置だけが変わったときの依頼: 覚えておいた中身から、ふただけを作り直す */
export interface CapRequest {
  type: 'cap'
  requestId: number
  itemId: number
  cut: CutRequest
  /** ふたの格子の1辺のマス数 */
  resolution: number
}

export type CapResponse = { requestId: number; cap: CapData | null }

/** 座標系の格子（座標曲線。計画 S39）の依頼。map・ranges・names は PlotRequest.coord と同じ（計算エンジン用の式） */
export interface CoordGridRequest {
  type: 'grid'
  requestId: number
  map: string
  ranges: [string, string][]
  names: string
  params: Record<string, ParamValue>
  /** 範囲を何等分した所に線を引くか */
  lines: number
  /** 線を引く面（ビット a: 座標 a が範囲の最小の面） */
  faces: number
  flat: boolean
  /** 定義の行（座標系の式が、定義した行列・関数を使えるように。計画 M7） */
  definitions?: string
}

/** 座標系の格子: 元の位置（座標の値）と移した先（点の列。線の間は NaN）。式に誤りがあれば error */
export type CoordGridResponse =
  | { requestId: number; ok: true; positions: Float32Array; target: Float32Array }
  | { requestId: number; ok: false; error: string }

/**
 * 注目する点だけの頼み（PlotRequest の poiOnly）の返事。poi は [x, y, z, 種類, 塗り, 相手の行の id, …]（1 点 6 個。無ければ空）、
 * info は [自分の点を上限で切った(0/1), 相手の数, …]（計算エンジンの last_poi_info。文書 15 の 2.7）
 */
/**
 * 交点の相手の行（文書 15 の PI4）: その行の最後の描く依頼の式・座標系・媒介変数の範囲。
 * 計算担当が範囲を数にして、計算エンジンの poi_spec の partners の 1 行にする（plot.worker.ts の partnerLine）
 */
export interface PoiPartner {
  id: number
  source: string
  coord: PlotRequest['coord']
  ranges: ParamRanges
}

/**
 * 座標面の形の頼み（文書 10 の SL13。計算担当の 'surface'）: 縦の値 cs ごとのゆがみの種類（surface_info_at）と、
 * 隅の小さな 3D の図の 17 枚 × 33 × 33 点の面（surface_layers_of）。ranges は (横, 奥, 縦) の作る範囲
 */
export interface SurfaceShapeRequest {
  type: 'surface'
  requestId: number
  map: string
  names: string
  order: [number, number, number]
  ranges: [number, number, number, number, number, number]
  params: Record<string, ParamValue>
  definitions?: string
  cs: number[]
}

/** 座標面の形の返事: info は c ごとに 13 個（surfaceShape.ts の readSurfaceInfo）、layers は 17 × 33 × 33 × 3 */
export type SurfaceShapeResponse = { requestId: number; ok: true; info: Float64Array; layers: Float32Array } | { requestId: number; ok: false; error: string }

/**
 * 絵でなく数だけの頼み（文書 25。計算担当の 'view'）: what は頼みの名前（core/src/views/mod.rs の ASKS。'samples' は式の値の標本）、
 * args は頼みの引数の文。式・定義・スライダー・⚙ の値は、行の最後の描く依頼のもの
 */
export interface ViewAskRequest {
  type: 'view'
  requestId: number
  what: string
  args: string
  source: string
  params: Record<string, ParamValue>
  definitions: string
  view: string
}

/** 数だけの頼みの返事: head は見出しの JSON（'samples' なら { kind, from, to, n }）、data は数の列 */
export type ViewAskResponse = { requestId: number; ok: true; head: string; data: Float32Array } | { requestId: number; ok: false; error: string }

/** 断面の積分の返事（data は計算エンジンの列 [範囲の下, 上, 合計, 近似か, 点の数, c…, A…]。sliceArea.ts の readSliceArea で読む） */
export type SliceAreaResponse = { requestId: number; ok: true; data: Float64Array; ms: number } | { requestId: number; ok: false; error: string }

/**
 * ためた格子の返事（文書 10 の SL5）。data は点ごとに channels 個（x が最も速く、次に y、z。z0 の層から）。値の塗りでない式なら n = 0
 */
export type SliceVolumeResponse =
  | { requestId: number; ok: true; n: number; channels: number; z0: number; z1: number; data: Float32Array; ms: number }
  | { requestId: number; ok: false; error: string }

export type PoiResponse = { requestId: number; ok: true; poi: Float64Array; info: Float64Array; ms: number } | { requestId: number; ok: false; error: string }

export type PlotResponse =
  | {
      requestId: number
      ok: true
      mesh: MeshData
      kind: string
      limit?: LimitResult
      /** 多変数の極限だけの行の結果（文書 2 の X0） */
      multiLimit?: MultiLimitResult
      /** 中身がベクトルの極限だけの行の結果（文書 2 の X6） */
      vectorLimit?: VectorLimitResult
      /** → の左が式の極限だけの行の結果（文書 2 の X5） */
      preimageLimit?: PreimageLimitResult
      /** 定数の式の値（座標・媒介変数を使う式では無い） */
      value?: ShownValue
      /**
       * 時間で区切って途中で返した仕事の知らせ（「k ≤ 3.2×10⁹ まで」。計算エンジンの `MeshResult::unfinished`。docs/plan-bugfix.md の 2.3）。
       * あれば値・図は途中のもの。画面は「· 計算中」を出し、同じ頼みをすぐもう一度出す（エンジンが覚えた所から続ける）
       */
      unfinished?: string
      /** 値の決まらないまま止めた頼み（図も値も無い）。前の図を残して、同じ頼みを続ける */
      paused?: true
      /** 陽関数の値がどこでも定義されないときの理由の文（a = 0 の y = 1/a。#263。「値が実数になりません」の代わりに出す） */
      undefinedNote?: string
      /** 小さすぎて見えない・表示範囲から遠い図形の、文と寄る先 */
      near?: NearFigure
      /** 点での方向微分の確かめ（点での方向微分を使う式だけ。文書 2 の W1） */
      directional?: DirectionalReport
      /** 方向微分の学習表示の標本（PLOT_DIRECTIONAL を立てた 2 変数の点での方向微分だけ。文書 2 の W2） */
      directionalLesson?: DirectionalLessonData
      /** 複素積分の図と留数定理の表（値の出た複素積分を使う式だけ。文書 6 の Z4） */
      contour?: import('./contourView').ContourData
      ms: number
      usedParams: string[]
      /** この式が使った定義（関数）の名前 */
      usedDefs: string[]
      /** 定義の行（f(x) = …）だったときの名前 */
      defName: string | null
      /** 常微分方程式なら、状態の成分の名前（初期値の欄の見出し） */
      odeStates?: string[]
      /** 常微分方程式なら、独立変数の名前と、解いた初期時刻（#131） */
      odeVar?: string
      odeT0?: number
      /** 項ごとの [添字, 実部, 虚部, 規則に代入した添字]。初期値の行では最後が NaN。 */
      sequenceTable?: Float64Array
      /** パラメータの定義だったときの名前と値 */
      param: ({ name: string } & ParamValue) | null
      /** 切り口のふた（陰関数・範囲で重ねた立体を切っているときだけ） */
      cap: CapData | null
      /** 計算担当の中での時間の内訳（ベンチマーク用） */
      timing: PlotTiming
      /** 媒介変数表示の n 次元の点を使い回して、射影だけし直したか（細かさと関係ない時間なので、見積もりに数えない） */
      reprojected: boolean
      /** 世界の見方（依頼の space.nd）で点を写したか。無ければ断面の図で、画面側が写す（ndPlace.ts） */
      ndPlaced?: boolean
      /** 式で決めた表示範囲（依頼の region）が読めない理由（範囲なしで描いてある） */
      regionError?: string
      /** 式で決めた表示範囲が効いていない所がある（像集合・外側の境界・霧・分野ごとの絵。描いてあるが、切っていない） */
      regionMissed?: string
      /** 計算時間が細かさの何乗に比例するか（budget.ts を参照） */
      cost: Cost
    }
  | {
      requestId: number
      ok: false
      error: string
      candidates?: string[]
      /** 決めていない名前が 2 つ以上なら、その全部（計算エンジンの `missing_names`。最初は誤りの文の名前。BF23） */
      missing?: string[]
    }

/** 定数の式の値（計算エンジンの `MeshResult::values()` を読んだもの。書式は valueText.ts） */
export interface ShownValue {
  shape: 'scalar' | 'tuple' | 'list' | 'listOfTuples'
  /** scalar: [[v]]、tuple: [[v1, v2, …]]、list: [[v1], [v2], …]、listOfTuples: [[a1, b1], …]（先頭 64 個まで） */
  items: { re: number; im: number }[][]
  /** リストの全部の個数 */
  total: number
  /** 積分・極限・∞ の和などの数値の手続きを通ったか（「≈」にする） */
  numeric: boolean
  /** 時間で区切った途中の値（「≈」にして「（途中）」を添える。docs/plan-bugfix.md の 2.3） */
  partial?: boolean
  /** 将来の厳密値（LaTeX）。今は使わない */
  exact?: string[][]
}

/**
 * 点での方向微分 $D_{\mathbf u} f(\mathbf a)$ を、記号微分の $\nabla f \cdot \hat{\mathbf u}$ と定義の極限の両方で求めた結果
 * （計算エンジンの `MeshResult::ddir_report()`。文書 2 の W1。文は valueText.ts の `directionalNotes`）
 */
export interface DirectionalReport {
  /** 記号微分の値 ∇f·û（計算できなければ NaN） */
  symbolic: number
  /** 両側の定義の極限: 判定できない・値（±∞ も）・振動・左右が違う・f(a) が定義されない */
  twoSided: 'unknown' | 'value' | 'oscillating' | 'split' | 'undefined'
  /** 両側の極限の値（twoSided が value のとき） */
  limit: number
  /** 右（h → 0⁺）の極限の値（求まったときだけ。±∞ も） */
  right?: number
  /** 方向微分が向きについて 1 次か（2 変数で、8 方向の極限が全部求まったときだけ。分からなければ null） */
  linear: boolean | null
  /** 値の欄に出したもの: 無い・記号の値・定義の極限・記号の値（極限で確かめられない）・判定できない（値を出さない） */
  shown: 'none' | 'symbolic' | 'limit' | 'unchecked' | 'undecided'
  /** 「この点で f は微分可能ではありません」と言える理由（言えなければ none） */
  reason: 'none' | 'infinite' | 'gradient' | 'nonlinear' | 'direction'
  /** 偏微分（定義の極限）から作った ∇f·û（無ければ NaN） */
  gradient: number
  /** reason が direction のときの向き: 2 変数は θ = kπ/4 の k、3 変数は座標の番号 */
  direction: number
  /** 変数の数（2 か 3） */
  dims: number
  /** 中身の関数の名前（説明の文に使う。D_u g(1, 2) なら g、式に掛けたなら f） */
  name: string
}

/**
 * 方向微分の学習表示の標本（計算エンジンの `MeshResult::ddir_lesson()`。文書 2 の W2。読むのは directionalLesson.ts の `lessonData`）
 */
export interface DirectionalLessonData {
  /** 切り口の曲線の半径 R（表示範囲の横の幅の 1/4） */
  radius: number
  /** 点 a と f(a) */
  point: [number, number]
  fa: number
  /** 式に書いた向き û */
  uHat: [number, number]
  /** 傾きが A cos θ + B sin θ の形なら [A, B]（W1 で 1 次と確かめ、微分可能でない理由が無いときだけ） */
  gradient: [number, number] | null
  /** 向きの数（θ_j = 2π j / angles）と、1 本の切り口の点の数（r_k = −R + 2R k / (steps − 1)） */
  angles: number
  steps: number
  /** 切り口の曲線の f の値（angles × steps） */
  values: Float64Array
  /** θ_j の向きの両側の方向微分（無いなら NaN）と、片側 h → 0⁺ の方向微分 */
  slopes: Float64Array
  right: Float64Array
  /**
   * 式に書いた向き û での両側・片側の方向微分（W1 の定義の極限。無ければ NaN）。標本の補間でなく、この値を使う
   * （計算担当が `withReport` で入れる。値の欄と学習表示の値が食い違わないように）
   */
  atU?: { slope: number; right: number }
}

export type LimitBehavior =
  | { kind: 'finite' | 'infinite'; value: number }
  | { kind: 'oscillating' | 'unknown' }

/** 多変数の極限の 1 本の経路（文書 2 の X0。計算エンジンの `multilimit::PathResult`） */
export interface MultiLimitPath {
  /** 経路の式（「y = x（x > 0）」） */
  text: string
  /** traced: 円の上の差の最大の山の頂上を追った経路（文書 2 の X1） */
  kind: 'line' | 'power' | 'traced'
  /** 経路に沿った極限。undefined は標本が取れない経路（定義されない・点の近くを細かく表せない。判定に数えない） */
  state: LimitBehavior | { kind: 'undefined' }
}

/** 多変数の極限だけの行の結果（文書 2 の X0。2.3 の言葉で出す） */
export interface MultiLimitResult {
  /** 極限の変数の名前 */
  vars: string[]
  /** 近づく先 */
  point: number[]
  /**
   * looks: どの経路でも value に近づいて見える、differ: 経路 a と b で違う値（存在しない）、oscillates: 経路 a で振動（存在しない）、
   * infinite: どの経路でも value（±∞）に発散して見える、unknown: 判定できない（value は判定できた経路の共通の値か NaN）
   */
  verdict: 'unknown' | 'looks' | 'differ' | 'oscillates' | 'infinite'
  value: number
  /** 根拠の経路の番号（無ければ −1） */
  a: number
  b: number
  paths: MultiLimitPath[]
  /** 極座標の円の上の差の最大（2 変数で、比べる有限の値があるときだけ。文書 2 の X1） */
  radial?: MultiLimitRadial
  /**
   * 中身の標本の求め方（文書 2 の X4）: program 命令列で全部の経路、sampled 中身に積分・Σ があるので標本ごと（経路を減らし、円の上は調べない）、
   * cut 標本ごとで計算量・時間の上限で打ち切った
   */
  sampling: 'program' | 'sampled' | 'cut'
}

/** 多変数の極限の、極座標の円の上の差の最大 M(r) = max_θ |g(r, θ) − L|（文書 2 の X1。計算エンジンの `multiradial::Radial`） */
export interface MultiLimitRadial {
  /** shrinks: M(r) が縮んで見える、stays: 縮まない（山の頂上を追った経路を経路の一覧に足した）、unclear: どちらとも言えない */
  state: 'shrinks' | 'stays' | 'unclear'
  /** 比べる値 L */
  limit: number
  /** M(r) ≈ C r^p（縮むときだけ。無ければ NaN） */
  p: number
  c: number
  /** 追った経路の、経路の一覧の中の番号（無ければ −1） */
  traced: number
  /** 段ごとの半径 r_j = R 2^(−j)・M(r_j)・いちばん高い山の頂上の θ（使えない段は NaN） */
  radii: number[]
  sup: number[]
  tops: number[]
  /** 初めから続く、使えた段の数（その先は丸めの雑音・精度の下限で使わない） */
  usable: number
  /** θ の格子の数（0〜2π を等分） */
  angles: number
  /** 極座標の図: 段 × angles の g − L（段ごとに θ = 0 から） */
  grid?: Float32Array
}

/** ベクトルの極限の 1 つの成分（文書 2 の X6。計算エンジンの `vectorlimit::Part`） */
export interface VectorLimitPart {
  /** finite: 有限の値（多変数は「どの経路でも近づいて見える」）、diverges: 発散（value は ±∞、左右・経路で符号が違えば NaN）、
   * oscillating: 振動、differ: 左右・経路で違う値、unknown: 判定できない */
  state: 'unknown' | 'finite' | 'diverges' | 'oscillating' | 'differ'
  value: number
  /** 1 変数の左右の極限（多変数は無い） */
  left?: LimitBehavior
  right?: LimitBehavior
  /** 理由の文（多変数で有限でないとき、根拠の経路と値。ほかは空） */
  detail: string
}

/** 中身がベクトルの極限だけの行の結果（文書 2 の X6。D13） */
export interface VectorLimitResult {
  /** 極限の変数の名前（1 変数なら 1 つ） */
  vars: string[]
  /** 近づく先（1 変数は ±∞ も） */
  point: number[]
  side: number
  sequence: boolean
  parts: VectorLimitPart[]
  /** 名指しした成分の番号（全部の成分が有限の値に近づけば −1） */
  failed: number
  /** 結論の文（「2 つ目の成分が発散するので、極限はありません」。全部有限なら空） */
  reason: string
}

/** → の左が式の極限の 1 つの行き先（文書 2 の X5。$g(x) = a$ の解と、そこへ近づく側） */
export interface PreimageLimitBranch {
  /** 0: 点、1: +∞、−1: −∞（1 変数だけ） */
  kind: number
  /** 行き先の点（±∞ なら ±Infinity） */
  point: number[]
  /** 1 変数で使う側（−1 左・0 両側・1 右）。多変数は 0 */
  side: number
  /** 行き先での中身の極限（VectorLimitPart と同じ分類） */
  state: VectorLimitPart['state']
  value: number
  /** 1 変数の左右の極限（多変数は無い） */
  left?: LimitBehavior
  right?: LimitBehavior
  /** 行き先の文（「x → 0.5」「x → 1⁻」「(x, y) → (1, 1)」） */
  text: string
  /** 理由の文（多変数で有限の値に近づいて見えないとき、根拠の経路。ほかは空） */
  detail: string
}

/** → の左が式の極限だけの行の結果（文書 2 の X5。D12） */
export interface PreimageLimitResult {
  /** 近づける変数の名前（左の式の文字のうち、定義・パラメータでないもの） */
  vars: string[]
  /** 近づく先（→ の右の値） */
  target: number[]
  /** 片側（→ a⁺ は 1、a⁻ は −1） */
  side: number
  /** MultiLimitResult と同じ。a・b は根拠の行き先の番号 */
  verdict: MultiLimitResult['verdict']
  value: number
  a: number
  b: number
  branches: PreimageLimitBranch[]
  /** 結論の文（値が出れば空） */
  reason: string
  /** 行き先が多すぎて打ち切った知らせ（打ち切らなければ空） */
  truncated: string
}

export interface LimitResult {
  variable: string
  target: number
  side: number
  left: LimitBehavior
  right: LimitBehavior
  defined?: number
  value?: number
  sequence: boolean
  samples: Float64Array
  /** 1 行に Σ^∞・広義積分だけを書いて値が出なかった行（文書 2 の X3）なら、判定の目安など。ほかの極限では無い */
  convergence?: ConvergenceInfo
  /** 振動する数列が周期 p（2〜4）の値をくり返すなら、その値（添字を p で割った余り 0, 1, … の順。文書 19 の EL3）。ほかは無い */
  cycle?: number[]
}

/**
 * 級数・広義積分の判定の目安 1 つ（文書 2 の X3。計算エンジンの `convergence::Hint`）。
 * term: 項が 0 に近づかない（確かな理由。value は |a_k| の行き先、振動なら NaN）、ratio: 比 ρ、power: |a_k| ≈ C k^{−p}（value・value2 は 2 つの範囲の p）、
 * alternating: 符号が交互で |a_k| が単調に減る（value が 1 なら |a_k| → 0 も確かめた）、end-power: 積分の端 at での |f| のべき、
 * modulus: 複素数の項の積で、部分積の大きさが value に近づき偏角が回り続ける（確かな理由。文書 19 の EL15）。
 * 積（ConvergenceInfo.product）では、term は「項が 1 に近づかない」（value は a_k の行き先）、power は |a_k − 1| のべき
 */
export interface ConvergenceHint {
  kind: 'term' | 'ratio' | 'power' | 'alternating' | 'end-power' | 'modulus'
  value: number
  value2: number
  /** 2 つの範囲の p がそろったか（べきだけ） */
  stable: boolean
  /** 1: 収束の目安、−1: 発散の目安、0: 目安では決まらない */
  toward: number
  /** 積分の端（end-power だけ。±∞ か有限の端） */
  at: number
}

/** 級数・広義積分の行の、判定に添えるもの（文書 2 の X3） */
export interface ConvergenceInfo {
  /** 級数（部分和 S_N）・∞ までの積（部分積 P_N）なら true、広義積分（F(R)）なら false */
  series: boolean
  /** ∞ までの積（文書 19 の EL15。部分積 P_N。0 に近づくのは「0 に発散」） */
  product?: boolean
  /** 積分で R にした端（−1: 下の端、1: 上の端）。級数は 1 */
  moving: number
  /** 両方の端が広義の積分を分けた点（F(R) はこの点と R の間の積分）。分けていなければ無い */
  split?: number
  hints: ConvergenceHint[]
  /** 和の添字・積分の変数の名前（目安の文の aₖ・x → ∞ に使う） */
  index: string
}

/**
 * 計算担当の中での時間の内訳（ミリ秒）。eval + mesh + lod + copy ≈ total
 * （残りは範囲の式の計算や、計算エンジンへの引数の受け渡し）
 */
export type PlotTiming = {
  /** 式の計算（切り口のふたの分を含む） */
  eval: number
  /** 式の計算と粗い版を除いた、メッシュを作る時間（射影し直しだけのときは射影の時間） */
  mesh: number
  /** 粗い版を作る時間 */
  lod: number
  /** 計算エンジンから配列を取り出す時間（WASM → JavaScript のコピー） */
  copy: number
  /** 依頼を受け取ってから返事を作り終えるまで */
  total: number
  /** 返事を送った時刻（performance.timeOrigin + performance.now()。画面側で受け渡しの時間を出すのに使う） */
  sentAt: number
}

/**
 * 常微分方程式のポアンカレ断面の設定（文書 4 の B6・D7）。式の欄は LaTeX。
 * kind: 平面「座標 = 値」か、周期 T ごと（ストロボ）。coord: 状態の成分の名前（x, y, z, x' …。無ければ最後の成分）、value: 平面の値（空なら 0）、
 * both: 両方の向きに横切った所（無ければ増える向きだけ）、period: 周期 T（空なら 2π）、skip: 描かない過渡時間（空なら 0）、
 * curves: 解曲線も一緒に描く（無ければ断面の印だけ）
 */
export type OdeSection = {
  kind: 'plane' | 'period'
  coord?: string
  value?: string
  both?: boolean
  period?: string
  skip?: string
  curves?: boolean
}

/**
 * 常微分方程式の吸引域の設定（文書 4 の B5・D5）。time: 流す時間 T（無ければ 50）、
 * targets: 行き先の点のリスト（LaTeX。「(1, 0), (−1, 0)」。空なら自動で、最後の状態の近いものどうしをまとめる）
 */
export type OdeBasin = { time?: number; targets?: string }

/**
 * FTLE（文書 4 の B4・D9・D17）。ベクトル場の行と、状態が 2 つの常微分方程式の行。2D 表示だけ。
 * time は T（無ければ 10）、dir は向き（無ければ前向き）、ridge は塗り方をリッジ線（赤と青）にするか（無ければなめらかな色）、
 * blobs は点のかたまりを流すか（無ければ流す）、centers はかたまりの中心（LaTeX の点のリスト。空なら自動）、
 * blobLayout は点の置き方（B9・D18。'blobs' かたまり 2 つ・'sheet' 一面に。無い・ほかの値はかたまり 2 つ。「一面に」の間も centers は消さない）
 */
export type FtleOptions = { time?: number; dir?: 'forward' | 'backward' | 'both'; ridge?: boolean; blobs?: boolean; centers?: string; blobLayout?: 'blobs' | 'sheet' }

/** 計算エンジンに渡すポアンカレ断面（式は計算エンジン用の文字列。kind は 1 = 平面、2 = 周期） */
export type OdeSectionRequest = { kind: number; coord: string; value: string; both: boolean; period: string; skip: string; curves: boolean }

/**
 * 脱出時間の行の臨界点の案内（文書 3 の F7 の 3。計算エンジンの fractal_critical）。name・first は初項の数列の名前と添字（z_0 の行を探す）。
 * 候補ごとに、初項の行の右辺に入れる LaTeX・画面に出す文・重なりの度数・表示範囲の中心の c での値か（c の 1 次式で書けなかった）
 */
export interface CriticalHint {
  name: string
  first: number
  points: { latex: string; text: string; mult: number; center: boolean }[]
}
