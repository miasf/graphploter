// 敷き詰め {p, q}（文書 3 の Y1）の画面の値: 計算エンジンの並びの読み方・⚙ の見た目・保存。実行: npm test
import { tilingInfo } from './tilingInfo.ts'
import { TILING_DEFAULTS, tilingLook } from './tilingMaterial.ts'
import { savedFractal } from './fractalStyle.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

// 計算エンジンの TilingScene::info（20 個）
const row = Array.from({ length: 20 }, (_, k) => k + 0.5)
const t = tilingInfo(row)
check('並びの長さが違えば無い', tilingInfo(row.slice(0, 19)), undefined)
check('g・π/p・π/q', [t?.g, t?.wp, t?.wq], [0.5, 1.5, 2.5])
check('頂点・扇', [t?.v, t?.va, t?.vs], [[5.5, 6.5], 7.5, 8.5])
check('動かす点・模型・上限・内接円', [t?.a, t?.model, t?.maxFold, t?.inradius], [[9.5, 10.5], 11.5, 12.5, 13.5])
check('格子・p・q', [t?.l1, t?.l2, t?.p, t?.q], [[14.5, 15.5], [16.5, 17.5], 18.5, 19.5])

// ⚙ の見た目: 既定は式の色の 2 色・辺 1.5 px・6 層で 1 周
const look = tilingLook(undefined, '#2266CC')
check('既定の塗り方', look.palette, false)
check('既定の辺の太さ', look.edge, TILING_DEFAULTS.edge)
check('既定の周期', look.period, TILING_DEFAULTS.period)
check('辺の色は式の色（小文字）', look.edgeColor, '#2266cc')
check('2 色は白と式の色の間（濃い方が A）', [look.colorA, look.colorB], ['#a2bfea', '#e0eaf8'])
check('式の色が使えなければ既定の青', tilingLook(undefined, 'red').edgeColor, '#2266cc')
// 上限は置かない（辺の太さ・周期）。負・0 の周期は既定
check('辺の太さ 40', tilingLook({ edge: 40 }, '#000000').edge, 40)
check('辺の太さ 0 は描かない', tilingLook({ edge: 0 }, '#000000').edge, 0)
check('辺の太さが負なら既定', tilingLook({ edge: -1 }, '#000000').edge, 1.5)
check('周期 1000', tilingLook({ tilePeriod: 1000 }, '#000000').period, 1000)
check('周期 0 は既定', tilingLook({ tilePeriod: 0 }, '#000000').period, 6)
check('配色の塗り方・ずれ・逆', ((l) => [l.palette, l.shift, l.reverse])(tilingLook({ tileFill: 'palette', shift: 1.25, reverse: true }, '#000000')), [true, 0.25, true])

// 保存: 既定と違うものだけ（辺の太さ 0 は残す）
check('保存: 既定だけなら残さない', savedFractal({ edge: 1.5, tilePeriod: 6 }), undefined)
check('保存: 敷き詰めの項目', savedFractal({ tileFill: 'palette', edge: 0, tilePeriod: 12, palette: 'magma' }), { palette: 'magma', tileFill: 'palette', edge: 0, tilePeriod: 12 })
check('保存: 使えない値は落とす', savedFractal({ tileFill: 'x', edge: -2, tilePeriod: -1 }), undefined)

if (failed > 0) throw new Error(`tilingMaterial.test.ts: ${failed} 件が失敗`)
console.log('tilingMaterial.test.ts: 全部通った')
