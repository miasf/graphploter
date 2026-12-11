// 脱出時間の図（文書 3 の F2）の設定と、材質を作り直す判定のテスト。実行: npm test
import { FRACTAL_DEFAULTS, fractalLook, fractalRadius, fractalZoom, savedFractal, zoomWidth } from './fractalStyle.ts'
import { needsNewFractalMaterial, type FractalInfo } from './fractalMaterial.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

// 既定（D3）
check('既定の色', fractalLook(undefined), { period: 32, shift: 0, inside: '#000000', fade: 8 })
check('既定の脱出半径', fractalRadius(undefined), 256)
// ⚙ の値をそろえる
check('周期は 0 より大きく', fractalLook({ period: 0 }).period, 32)
check('周期 8', fractalLook({ period: 8 }).period, 8)
check('ずれは小数部', fractalLook({ shift: 1.25 }).shift, 0.25)
check('ずれ −0.25 → 0.75', fractalLook({ shift: -0.25 }).shift, 0.75)
check('内側の色は #rrggbb（小文字）', fractalLook({ inside: '#FFAA00' }).inside, '#ffaa00')
check('内側の色が使えない文字なら黒', fractalLook({ inside: 'red' }).inside, '#000000')
check('脱出半径は 2 以上', fractalRadius({ radius: 1 }), 2)
check('脱出半径に上限は置かない（2026-12-11 に利用者が決めた）', fractalRadius({ radius: 1e12 }), 1e12)
check('周期に上限は置かない', fractalLook({ period: 1e7 }).period, 1e7)
check('保存: 大きな脱出半径・周期もそのまま', savedFractal({ radius: 1e12, period: 1e7 }), { radius: 1e12, period: 1e7 })
check('脱出半径 1000', fractalRadius({ radius: 1000 }), 1000)
// 保存データ: 使える項目だけ、既定と違うものだけ残す
check('保存: 無い', savedFractal(undefined), undefined)
check('保存: 既定だけなら残さない', savedFractal({ radius: 256, period: 32, shift: 0, inside: '#000000' }), undefined)
check('保存: 変えた所だけ', savedFractal({ radius: 4, period: 32, shift: 0.5, inside: '#FFFFFF' }), { radius: 4, shift: 0.5, inside: '#ffffff' })
check('保存: おかしい値は落とす', savedFractal({ radius: 'x', period: -1, inside: 'blue' }), undefined)
check('保存: 文字列は読まない', savedFractal('abc'), undefined)
check('既定の値は変わらない', FRACTAL_DEFAULTS, { radius: 256, period: 32, shift: 0, inside: '#000000', fade: 8 })

// c のスライダーを動かす・回数 N や脱出半径を変える: GLSL は同じなので、材質を作るのは最初の 1 回だけ（回数を数える）
const info = (glsl: string, values: number[], maxIter = 200, radius = 256): FractalInfo => ({ glsl, maxIter, radius, degree: 2, params: ['c', 'c.im'], values })
const julia = 'vec2 fStart(vec2 q) { … }\nvec2 fStep(vec2 z, vec2 q) { … }'
const steps = [info(julia, [-0.8, 0.156]), info(julia, [-0.7, 0.2]), info(julia, [0.285, 0.01]), info(julia, [0.285, 0.01], 500), info(julia, [0.285, 0.01], 500, 4)]
let builds = 0
let layer: { glsl: string } | undefined
for (const s of steps) {
  if (needsNewFractalMaterial(layer, s)) {
    builds++
    layer = { glsl: s.glsl }
  }
}
check('スライダー・回数・脱出半径を変えても作り直さない', builds, 1)
// 式を書き換えた（GLSL が変わった）ら作り直す
check('GLSL が変わったら作り直す', needsNewFractalMaterial(layer, info('vec2 fStep… z^3', [0, 0])), true)
// 予備の画像どうしは作り直さない（テクスチャだけ）
const raster = { w: 2, h: 1, rect: [0, 1, 0, 1] as [number, number, number, number], nu: new Float32Array([1, -1]) }
check('予備の画像どうし', needsNewFractalMaterial({ glsl: '' }, { ...info('', []), raster }), false)
// GLSL が同じでも、GPU の材質と予備の画像（GPU では画素が見分けられない表示範囲。文書 3 の K1）の間では作り直す
check('GPU → 画像（GLSL は同じ）', needsNewFractalMaterial({ glsl: 'vec2 fStep…' }, { ...info('vec2 fStep…', []), raster }), true)
check('画像 → GPU（GLSL は同じ）', needsNewFractalMaterial({ glsl: 'vec2 fStep…', tex: true }, info('vec2 fStep…', [])), true)
check('画像どうし（GLSL がある）', needsNewFractalMaterial({ glsl: 'vec2 fStep…', tex: true }, { ...info('vec2 fStep…', []), raster }), false)

// ニュートン法の図（文書 3 の F3）: 明るさの減り方 fade（既定 8・0 より大きく）。保存は既定と違うときだけ
check('ニュートン法の fade 3', fractalLook({ fade: 3 }).fade, 3)
check('ニュートン法の fade は 0 より大きく', fractalLook({ fade: 0 }).fade, 8)
check('保存: fade', savedFractal({ fade: 4, period: 32 }), { fade: 4 })
check('保存: fade が既定なら残さない', savedFractal({ fade: 8 }), undefined)
// 種類が変わったら作り直す（予備の画像どうしでも、脱出時間とニュートン法では塗り方が違う）
const newton = (glsl: string, roots: number[]): FractalInfo => ({ ...info(glsl, []), kind: 'newton', roots })
check('脱出時間 → ニュートン法（予備の画像どうし）', needsNewFractalMaterial({ glsl: '' }, { ...newton('', [1, 0]), raster }), true)
check('ニュートン法どうし（根だけ変わる）', needsNewFractalMaterial({ glsl: julia, kind: 'newton' }, newton(julia, [2, 0, -1, 0])), false)

// 深い拡大（文書 3 の K4）: 回数を深さに合わせて増やす（既定オン。切ったときだけ残す）・拡大の再生
check('深さに合わせて増やすの既定', savedFractal({ deepIter: true }), undefined)
check('深さに合わせて増やすを切る', savedFractal({ deepIter: false }), { deepIter: false })
const seahorse = { re: '-0.743643887037158704752191506114774', im: '0.131825904205311970493132056385139', param: 'd' }
check('拡大の再生を残す', savedFractal({ zoom: seahorse }), { zoom: seahorse })
check('桁数に上限は付けない', fractalZoom({ ...seahorse, re: `0.${'1'.repeat(3000)}` })?.re.length, 3002)
for (const bad of [{ ...seahorse, re: '1e-5' }, { ...seahorse, im: 3 }, { ...seahorse, param: '' }, { ...seahorse, param: 'a b' }, null]) check(`拡大の再生の壊れた値: ${JSON.stringify(bad)}`, fractalZoom(bad), undefined)
check('幅 10⁰', zoomWidth(0), { mant: 1, exp: 0 })
check('幅 10⁻³⁰', zoomWidth(30), { mant: 1, exp: -30 })
check('幅 10⁻²·⁵', Math.abs(zoomWidth(2.5).mant - 10 ** 0.5) < 1e-12 && zoomWidth(2.5).exp === -3, true)
check('幅 10⁻¹⁵⁰⁰（f64 を超える）', zoomWidth(1500), { mant: 1, exp: -1500 })
check('幅 10³（縮小）', zoomWidth(-3), { mant: 1, exp: 3 })

if (failed > 0) throw new Error(`fractalStyle.test.ts: ${failed} 件が失敗`)
console.log('fractalStyle.test.ts: 全部通った')
