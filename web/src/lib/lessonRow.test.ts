// 教材の図のボタンを出す行（views/lessonRow.ts）のテスト。実行: npm test -- lessonRow
import { hasFeature } from './views/features.ts'
import { hasBothSides, hasMovingEnd, lessonOf, lessonOn, lessonToggled, sumsOverlaid, sumsToggled } from './views/lessonRow.ts'
import { patchView } from './views/settings.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const R = String.raw

// 1. 端に文字のある積分の値を決める行
for (const l of [R`F\left(x\right)=\int_0^x\sin t\,dt`, R`y=\int_{0}^{x}e^{-t^{2}}\,dt`, R`F(x)=\int_0^x\frac{dt}{t-1}`, R`G(s)=\int_a^{s^2}\cos t\,dt`, R`\int_0^b\sin t\,dt`, R`y=1+2\int_x^{0}t\,dt`, R`A_1=\int_{-c}^{c}t^2\,dt`, R`y=\int^x_0t\,dt`]) check(l, hasMovingEnd(l), true)
for (const l of [R`\int_0^1x\,dx`, R`y=\int_0^1e^{-xt}\,dt`, R`\int_0^1\int_0^xxy\,dy\,dx`, R`\int_0^{\pi}\sin t\,dt`, R`F'(x)=\int_0^xt\,dt`, R`y=\int_{-\infty}^xe^{-t^2}\,dt`, R`\lim_{x\to\infty}\int_0^xe^{-t}\,dt`, R`\frac{d}{dx}\int_0^x\sin t\,dt=\sin x`, R`y=x^2`, R`\int_0^x\sin t\,dt\le1`, R`y=\int_0^{e}t\,dt`]) check(l, hasMovingEnd(l), false)

// 2. 縁と中の積分の行
for (const l of [
  R`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}`, R`\oint_{\partial D}F\cdot dr=\iint_D\nabla\times F\,dA`, R`\oint_{\partial D}P\,dx+Q\,dy`,
  R`\iint_{\partial V}G\cdot d\mathbf{S}`, R`\iint_D\nabla\times F\,dA`, R`\iiint_V\nabla\cdot F\,dV`, R`\iint_{S}\left(\nabla\times\vec{H}\right)\cdot d\mathbf{S}`, R`\oint_{-\partial D}F\cdot d\vec{r}`,
]) check(l, hasBothSides(l), true)
for (const l of [R`\oint_{\partial M}\omega=\int_Md\omega`, R`\oint_{x^2+y^2=1}F\cdot d\mathbf{r}`, R`\iint_Dx\,dA`, R`\oint_{\partial D}f(z)\,dz`, R`\partial D`, R`\nabla\times F`]) check(l, hasBothSides(l), false)

// 3. 行ごとに 1 つ。スライダー・積分の図の補助の行には出さない
const kinds = (l: string, more: Partial<PlotItem> = {}) => lessonOf(row(l, more))
check('べき級数', kinds(R`y=\sum_{n=0}^{\infty}x^n`), 'disc')
check('べき級数（範囲なし）', kinds(R`\sum_n\frac{\left(x-1\right)^n}{3^n}`), 'disc')
check('べき級数でない', kinds(R`y=\sum_{n=1}^{\infty}\frac{\sin nx}{n}`), null)
check('範囲の無い、べきでない和', kinds(R`C_{ij}=\sum_kA_{ik}B_{kj}`), null)
check('スライダー', lessonOf({ latex: 'b=2', param: 'b' } as unknown as PlotItem), null)
check('補助の行', kinds(R`\oint_{\partial D}F\cdot d\mathbf{r}`, { integralOf: 3 } as Partial<PlotItem>), null)
check('入れた行は、誤りでも', kinds('?', { view: { upto: true }, error: '…' }), 'upper_end')

// 4. ⚙ の項目は、その行だけに。押すと入り、もう一度で元の設定に戻る（上端の位置は残る）
const F = R`F(x)=\int_0^x\sin t\,dt`
check('⚙', [hasFeature(row(F), 'upper_end'), hasFeature(row(F), 'both_sides'), hasFeature(row('y=x'), 'upper_end')], [true, false, false])
const on = patchView({ upx: 2 }, lessonToggled(row(F), 'upper_end'))
check('入れる', on, { upx: 2, upto: true })
check('戻す', patchView(on, lessonToggled(row(F, { view: on }), 'upper_end')), { upx: 2 })
const S = R`\sum_{n=1}^{\infty}\frac{x^n}{n}`
const band = patchView(undefined, lessonToggled(row(S), 'disc'))
check('収束する範囲', band, { pscircle: true, psband: true, psdraw: 'sum' })
check('入っているか', lessonOn(row(S, { view: band }), 'disc'), true)
const over = patchView(band, sumsToggled(row(S, { view: band })))
check('部分和を重ねる', [sumsOverlaid(row(S, { view: band })), over, sumsOverlaid(row(S, { view: over }))], [false, { pscircle: true, psband: true, psdraw: 'both' }, true])
check('部分和を外す', patchView(over, sumsToggled(row(S, { view: over }))), band)
check('収束する範囲を戻す', patchView(band, lessonToggled(row(S, { view: band }), 'disc')) ?? {}, {})
const G = R`\oint_{\partial D}F\cdot dr`
check('両辺を戻す', patchView({ sides: true, sideflip: true }, lessonToggled(row(G, { view: { sides: true, sideflip: true } }), 'both_sides')) ?? {}, {})
