// 群「積分の見せ方」のサンプル（文書 12 の IV9）: 式が積分の図として描けること・開いたときの設定が範囲に収まっていること
import { OLD_SAMPLE_GROUPS } from './samples.ts'
import { integralDisplay, integralTargets, hasIntegral } from './latex.ts'

let failed = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failed++
    console.error(`NG ${name} ${detail}`)
  }
}

const group = OLD_SAMPLE_GROUPS.find((g) => g.title === '積分の見せ方')
check('群がある', group !== undefined)
const samples = group?.samples ?? []
// 文書 23 の ST14 で 2 つ足した（∫₀^π sin x dx と円板の上の ∬）
check('サンプルの数', samples.length === 13, `${samples.length}`)

const unit = (v: number | undefined) => v === undefined || (v >= 0 && v <= 1)
for (const s of samples) {
  const iv = s.integralView
  const item = s.items[0]
  if (s.playLift) continue // z = f の行（積分の図ではない）
  check(`${s.label}: 積分がある`, hasIntegral(item.latex))
  if (iv) {
    check(`${s.label}: 0〜1`, unit(iv.unroll) && unit(iv.surface) && unit(iv.lift) && unit(iv.flatten))
    check(`${s.label}: 段の数`, iv.bands === undefined || (Number.isInteger(iv.bands) && iv.bands >= 4 && iv.bands <= 16))
    check(`${s.label}: 対象の番号`, (iv.target ?? 0) < Math.max(1, integralTargets(item.latex).length))
  }
  check(`${s.label}: 次元と範囲を決める`, s.view !== undefined && s.view.dims === 3)
  const flat = s.flat === true
  const r = integralDisplay(item.latex, s.integral ?? 1, 1, flat, false, undefined, iv?.target ?? 0, iv?.accumAt ?? 3, s.view?.xy ? [s.view.xy[0], s.view.xy[1]] : [-s.view!.half, s.view!.half], iv?.valueKind ?? 'f')
  check(`${s.label}: 図が描ける`, r !== null && !('error' in r), JSON.stringify(r && 'error' in r ? r.error : ''))
}

// 見どころごとの形
const by = (re: RegExp) => samples.find((s) => re.test(s.label))!
const view = (s: (typeof samples)[number]) => integralDisplay(s.items[0].latex, s.integral ?? 1, 1, s.flat === true, false, undefined, s.integralView?.target ?? 0, s.integralView?.accumAt ?? 3, [-5, 5], s.integralView?.valueKind ?? 'f')
{
  const v = view(by(/半円/))
  check('半円は幕と曲面と通して再生', !!v && !('error' in v) && !!v.curtain && v.surface !== undefined && v.story === 'scalarLine', JSON.stringify(v && !('error' in v) ? v.story : v))
  check('半円は曲面の濃さ 0.6・帯', by(/半円/).integralView?.surface === 0.6 && by(/半円/).integralView?.bands === 8)
}
{
  const t = by(/2 つの定積分の和/)
  check('対象は 2 つ目', integralTargets(t.items[0].latex).length === 2 && t.integralView?.target === 1)
}
{
  const v = view(by(/累次積分と断面積/))
  check('薄切りは断面を出す', !!v && !('error' in v) && v.section !== undefined && by(/累次積分と断面積/).integral === 0.5)
}
{
  const v = view(by(/角度の平面に広げる/))
  check('球は平らに広げられる・色は f · J', !!v && !('error' in v) && v.flatten?.kind === 'both')
}
for (const re of [/単位円と回転する場/, /単位円と一様な場/, /折れ線/]) {
  const v = view(by(re))
  check(`${re} は幕を広げられる`, !!v && !('error' in v) && !!v.curtain)
}
for (const re of [/sin t dt/, /1\/t dt/, /cos\(t²\)/]) {
  const v = view(by(re))
  check(`${re} は累積関数`, !!v && !('error' in v) && v.accum !== undefined)
}
check('持ち上げは z = f を再生', by(/sin x cos y の色分け/).playLift === true && by(/sin x cos y の色分け/).items[0].options?.heightColor === 'viridis')

if (failed > 0) throw new Error(`integralSamples.test.ts: ${failed} 件 NG`)
console.log('integralSamples.test.ts: ok')
