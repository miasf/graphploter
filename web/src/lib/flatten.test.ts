// 面積分の曲面を (u, v) の長方形へ平らに広げる（文書 12 の IV8）の、置き場所・色の範囲・色の種類
import { placeFlat, savedValueKind, stretchMax, valueKindOf } from './flatten.ts'
import { integralDisplay } from './latex.ts'

let failed = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failed++
    console.error(`NG ${name} ${detail}`)
  }
}
const near = (a: number, b: number, tol = 1e-6) => Math.abs(a - b) <= tol

// placeFlat: 長方形 [0, π] × [0, 2π] の真ん中 (π/2, π) が表示範囲の真ん中に来る。拡大しない。高さは z0。NaN はそのまま
{
  const src = new Float32Array([0, 0, 0, Math.PI, 0, 0, NaN, NaN, NaN, Math.PI, 2 * Math.PI, 0, 0, 2 * Math.PI, 0])
  const p = placeFlat(src, [1, -2], 0.5)
  check('長さ', p.length === src.length)
  check('左下', near(p[0], 1 - Math.PI / 2, 1e-6) && near(p[1], -2 - Math.PI, 1e-6) && p[2] === 0.5, `${Array.from(p.slice(0, 3))}`)
  check('右上', near(p[9], 1 + Math.PI / 2, 1e-6) && near(p[10], -2 + Math.PI, 1e-6) && p[11] === 0.5, `${Array.from(p.slice(9, 12))}`)
  check('NaN の点は NaN のまま', p.slice(6, 9).every((v) => Number.isNaN(v)))
  check('幅は (u, v) の 1 が表示の 1', near(p[3] - p[0], Math.PI, 1e-6) && near(p[13] - p[1], 2 * Math.PI, 1e-6))
  check('元の配列は書き換えない', src[0] === 0 && src[2] === 0)
  check('空', placeFlat(new Float32Array(0), [0, 0], 0).length === 0)
}

// stretchMax: 有限な値の最大（3 つずつの 1 つ目）。無ければ 1
check('stretchMax', stretchMax(new Float32Array([0.2, 0, 0, 0.9, 0, 0, NaN, 0, 0, 0.5, 7, 7])) === Float32Array.of(0.9)[0])
check('stretchMax 空', stretchMax(new Float32Array(0)) === 1)

// 色の種類: 選んでいなければ f。平らに広げるを一度でも動かしたら f · J。選んであればそれ
check('既定は f', valueKindOf(undefined, undefined) === 'f')
check('広げた後は f · J', valueKindOf(undefined, 0) === 'both' && valueKindOf(undefined, 0.5) === 'both')
check('選んだ種類', valueKindOf('stretch', 0.5) === 'stretch' && valueKindOf('f', 1) === 'f')
check('保存データ', savedValueKind('both') === 'both' && savedValueKind('x') === undefined && savedValueKind(undefined) === undefined)

// latex.ts: 媒介変数で書いた曲面の面積分だけ flatten を付け、色の値の式を作り分ける
{
  const sphere = String.raw`\iint_{\left\{\left(\sin u\cos v,\sin u\sin v,\cos u\right)\mid 0\le u\le\pi,0\le v\le 2\pi\right\}}z^2\,dS`
  const view = (src: string, kind?: 'f' | 'stretch' | 'both') => {
    const d = integralDisplay(src, 1, 1, false, false, undefined, 0, undefined, [-5, 5], kind)
    if (!d || 'error' in d) throw new Error(`描けない: ${src}`)
    return d
  }
  const f = view(sphere)
  check('f: flatten がある', f.flatten?.kind === 'f' && /\\times/.test(f.flatten.stretch) && /^\\left\|/.test(f.flatten.stretch), JSON.stringify(f.flatten))
  check('f: 色の値は今と同じ', f.latex === view(sphere, 'f').latex && !f.latex.includes('\\times'), f.latex)
  const j = view(sphere, 'stretch')
  check('J: 色の値は |r_u × r_v|', j.latex.includes('\\times') && !j.latex.includes('\\cos u\\right )^2') && j.flatten?.kind === 'stretch', j.latex)
  check('J: 説明', /面積の伸び/.test(j.note))
  const both = view(sphere, 'both')
  check('f · J: 色の値は f と J の積', both.latex.includes('\\times') && both.latex.includes('\\cdot') && both.flatten?.kind === 'both', both.latex)
  // F · dS も（f = F · n）
  const flux = String.raw`\iint_{\left\{\left(\sin u\cos v,\sin u\sin v,\cos u\right)\mid 0\le u\le\pi,0\le v\le 2\pi\right\}}\left(x,y,z\right)\cdot d\mathbf{S}`
  const fl = view(flux, 'both')
  check('F · dS にも flatten', fl.flatten !== undefined, JSON.stringify(fl))
  // 等式で書いた曲面（媒介変数が無い）には付けない
  const eq = integralDisplay(String.raw`\iint_{\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1\right\}}z^2\,dS`, 1, 1, false, false, undefined, 0, undefined, [-5, 5], 'both')
  check('等式の曲面には付けない', !!eq && !('error' in eq) && eq.flatten === undefined, JSON.stringify(eq))
  // 線積分・2 重積分にも付けない
  const line = view(String.raw`\int_{\left\{\left(\cos t,\sin t\right)\mid 0\le t\le\pi\right\}}x^2+y\,ds`, 'both')
  check('線積分には付けない', line.flatten === undefined)
  const dbl = view(String.raw`\int_0^1\int_0^1xy\,dy\,dx`, 'both')
  check('2 重積分には付けない', dbl.flatten === undefined)
}

if (failed > 0) throw new Error(`flatten.test.ts: ${failed} 件 NG`)
console.log('flatten.test.ts: ok')
