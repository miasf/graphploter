// 図が空のときの、説明の大きさの欄の文。前はどれも「0 個の三角形」で、集合が空なのか・表示範囲の外にあるのか・まだ見つからないだけなのかが分からなかった。
// 理由は計算エンジンが区間の計算で確かめて、種類の文の終わりに付ける（core/src/section_point.rs）。ここではその印を大きさの欄の文に替える
import type { CapData, MeshData } from './types'

/** 計算エンジンの印 → 大きさの欄の文 */
const REASONS: [RegExp, (m: RegExpExecArray) => string][] = [
  [/（集合が空です。どの点でも成り立ちません）/, () => '空（成り立つ点が 1 つもありません）'],
  [/（表示範囲の外にあります。(\([^()]*\)) の近く）/, (m) => `表示範囲の外にあります（${m[1]} の近く）`],
  [/（表示範囲の中にはありません）/, () => '表示範囲の中にはありません'],
  [/（1 点 (\([^()]*\)) だけ）/, (m) => `1 点 ${m[1]} だけ`],
  [/（表示範囲のすべての点が含まれます。塗っていません）/, () => '表示範囲のすべての点が含まれます（塗っていません）'],
  [/（表示範囲では、調べた点はすべて入ります。境界の面が見つからないので、塗っていません）/, () => '調べた点はすべて含まれます（境の面が無いので、塗っていません）'],
  [/（描ける所が見つかりません。空とは言い切れません）/, () => '描ける所が見つかりません（空とは限りません）'],
]

/** 4 次元以上の断面の印。式の下の「断面 w = 1」の行に続けて出るので、大きさの欄には書かない（hiddenView.ts） */
const SECTION = /（この断面(?:は|の点は)[^）]*(?:\([^()]*\)[^）]*)?）/

/** 媒介変数の図形の断面のわけ（core/src/apparent.rs の project_closed）。種類の文に残るので、大きさの欄には書かない */
const CUT = /の断面は(?:空です|、表示範囲の外です)/

/** 種類の文から、図が空のわけを外す（大きさの欄に書くので） */
export function withoutEmptyNote(kind: string): string {
  return REASONS.reduce((k, [r]) => k.replace(r, ''), kind)
}

/** 種類の文にある、図が空のわけ（大きさの欄の文に直したもの）。無ければ空文字 */
export function emptyReason(kind: string): string {
  for (const [r, say] of REASONS) {
    const m = r.exec(kind)
    if (m) return say(m)
  }
  return ''
}

/** 点の集まりを面で描く種類（陰関数・不等式・関数の曲面・連立・立体・範囲で重ねた図）。図が無いことに、わけが要るのはこれだけ。
 *  数列・ベクトルの定義や、描かない関係の行は、初めから図が無い */
const FIGURE = /陰関数|不等式|領域|[a-zA-Zθφρw₂-₉]\s*=\s*[a-zA-Z]\(|曲面|曲線|連立|立体|集合の図|切り口|断面/

type Drawn = Pick<MeshData, 'positions' | 'indices'> & Partial<MeshData>

/** 三角形のほかに、描いているものがあるか（線・点・画素ごとに描く式） */
function drawsOther(m: Drawn): boolean {
  const some = (a: { length: number } | undefined | null) => !!a && a.length > 0
  return !!(m.gpu2d || m.gpu3d || m.raster || m.fractal || m.de || m.volume || m.scene) || some(m.positions) || some(m.outline) || some(m.extra)
}

/** 式で決めた表示範囲（球・トーラスなど）で切ったら、何も残らなかった */
export const REGION_EMPTY = '表示範囲の形の中に、図形がありません'

/** 面の図の大きさ。三角形が無ければ、そのわけ。shaped は、表示範囲の形（regionShape.ts）で切った図 */
export function surfaceSizeText(kind: string, mesh: Drawn, shaped = false, cap: CapData | null = null): string {
  const n = mesh.indices.length / 3
  if (n > 0) return `${n.toLocaleString()} 個の三角形`
  // 面は、切った後も元の頂点を残して届く（三角形だけが無くなる）
  if (shaped && cap && cap.indices.length > 0) return `${(cap.indices.length / 3).toLocaleString()} 個の三角形（切り口のふただけ）`
  if (shaped && FIGURE.test(kind) && !drawsOther({ ...mesh, positions: new Float32Array(0) })) return REGION_EMPTY
  const reason = emptyReason(kind)
  if (reason) return reason
  // 範囲で重ねた立体で、境目の面が無いのに箱の端のふただけがある: 箱いっぱいに広がっている
  if (/^範囲で重ねた/.test(kind) && cap && cap.indices.length > 0) return '表示範囲の全体に広がっています（中に境の面は見つかりません）'
  if (SECTION.test(kind) || CUT.test(kind) || /空集合/.test(kind) || drawsOther(mesh)) return ''
  if (/恒等式/.test(kind)) return '空間の全体なので、塗りません'
  // 関数を決めただけの行（y を t で決めた関数）は、初めから図が無い
  if (/描きません|の定義$|で決めた(?:関数|式)（/.test(kind) || !FIGURE.test(kind)) return ''
  // 条件で切った面 x = w, 1 ≤ |w| の w = 0 の断面など
  if (/不等式で切り取り/.test(kind)) return '条件を満たす所が、今の表示範囲（と断面の値）に見つかりません（空とは限りません）'
  return 'この表示範囲では、描ける所が見つかりません（空とは限りません）'
}
