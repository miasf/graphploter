// 高い次元の平行体の大きさ（core/src/areas.rs）の書き方: 大きさの中の ∧ は、積分の中でも微分形式の ∧ と読まない
import { latexToText } from './latex.ts'
import { areaKeys } from './views/surfaceArea.ts'
import { exteriorShadows, showPatch } from './views/exteriorPictures.ts'
import type { SceneData } from './views/scene'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const text = (l: string) => latexToText(l).replace(/\s+/g, ' ').trim()

check('面積分（区間の直積）', text(R`\iint_{[0,2\pi]\times[0,2\pi]}\left\|\sigma_s\wedge\sigma_t\right\|\,ds\,dt`), '@intset((s,t),0<=s<=2 pi,0<=t<=2 pi; {d_s},{d_t})(@norm({sigma}_(s)∧ {sigma}_(t)))')
check('棒の絶対値', text(R`\iint_{[0,1]^2}|\sigma_s\wedge\sigma_t|\,ds\,dt`), '@intset((s,t),0<=s<=1,0<=t<=1; {d_s},{d_t})(abs( {sigma}_(s)∧ {sigma}_(t)))')
check('lVert', text(R`\iint_{[0,1]^2}\lVert\sigma_s\wedge\sigma_t\rVert\,ds\,dt`), '@intset((s,t),0<=s<=1,0<=t<=1; {d_s},{d_t})(@norm({sigma}_(s)∧ {sigma}_(t)))')
// 大きさの外の ∧ は、今までどおり形式
check('形式の積分', /\{form\}/.test(text(R`\iint_{D}x\,dy\wedge dz`)), true)
check('絶対値を掛けた形式', /\{form\}/.test(text(R`\int_D|x|\,dx\wedge dy`)), true)
check('3 次元のハウスドルフ測度', text(R`\mathcal H^3(K)`), '{volume}(K)')
check('k 次元の体積', text(R`\operatorname{Vol}_2(P)+\mathrm{vol}_{3}(Q)+\mathrm{Vol}_4(W)`), '{area}(P) + {volume}(Q) + {Vol_4}(W)')
check('多様体の体積の形式', text(R`\mathrm{vol}_g`), '{vol}_(g)')

const scene = (feature: string, key: string, name: string) => ({ feature, knobs: [{ key, name, value: 0, slider: null }] }) as unknown as SceneData
check('影の名前', exteriorShadows({ scene: scene('exterior', 'extkeys', 'e₁∧e₂,e₁∧e₃'), view: undefined }), ['e₁∧e₂', 'e₁∧e₃'])
check('座標面の名前', areaKeys({ scene: scene('surface_area', 'areakeys', 'xy,xz') }), ['xy', 'xz'])
check('ほかの機能の行では空', areaKeys({ scene: scene('exterior', 'areakeys', 'xy,xz') }), [])
check('見せ方を替えると、棒の目盛りも決め直す', 'extb' in showPatch('world', 'cards'), true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexAreas: OK')
