// 複素の時間と経路の図のボタンを出す行（views/motionRow.ts）のテスト。実行: npm test -- motionRow
import { hasFeature } from './views/features.ts'
import { MOTION_NAMES, motionOf, motionOn, motionToggled } from './views/motionRow.ts'
import { patchView } from './views/settings.ts'
import { latexToSetText, latexToText } from './latex.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const kind = (latex: string, more: Partial<PlotItem> = {}) => motionOf(row(latex, more))
const R = String.raw

// 1. 複素の時間の微分方程式
for (const l of [
  R`\frac{dw}{dt}=w^2,\ w(0)=1`, R`w'=1+w^2,\ w(0)=0`, R`w''\left(t\right)=-w\left(t\right),\ w\left(0\right)=1,\ w'\left(0\right)=0`, R`W'(s)=C'(s)W(s)^2,\ W(0)=1`,
  R`y'(t)=y(t),\ y(0)=1,\ t\in\mathbb{C}`, R`\frac{d^2w}{dt^2}=-w`,
]) check(l, kind(l), 'time')
for (const l of [R`y'=y^2,\ y(0)=1`, R`\frac{dy}{dt}=y`, R`\frac{\partial w}{\partial t}=w`, R`w=z^2`, R`f'(x)=2x`, R`\forall t\ w'(t)=w(t)`]) check(l, kind(l), null)

// 2. 経路の上の積分
for (const l of [R`\int_{\gamma_s}\frac{dz}{z}`, R`\int_\gamma\bar{z}\,dz`, R`\int_{C}z^2\,dz`, R`\int_{\left(1-s\right)\gamma_0+s\gamma_1}\frac{dz}{z}`, R`\oint_{\Gamma}e^z\,dz`]) check(l, kind(l), 'path')
for (const l of [R`\int_0^1x\,dx`, R`\oint_{\left|z\right|=1}\frac{dz}{z}`, R`\int_{\gamma_0}\frac{dz}{z}=\pi i`, R`\int_Cx\,ds`, R`\int_{\gamma_0}\frac{dz}{z}-\int_{\gamma_1}\frac{dz}{z}`]) check(l, kind(l), null)

// 3. 姉妹の曲面と、複素ベクトルの回転
for (const l of [R`S\left(u,v\right)=\operatorname{Re}\left(e^{-i\theta}\Phi\left(u+iv\right)\right)`, R`S(\zeta)=\operatorname{Re}(e^{-i\theta}\Phi(\zeta))`, R`\operatorname{Re}\left(e^{i\theta}\left(\cosh\left(u+iv\right),\sinh\left(u+iv\right),1\right)\right)`]) check(l, kind(l), 'family')
for (const l of [R`\operatorname{Re}\left(e^{i\theta}\mathbf{v}\right)`, R`P=\operatorname{Re}(e^{i\theta}\mathbf v)`, R`P(t)=\operatorname{Re}(e^{it}(1,i,0)),\ 0\le t\le2\pi`, R`\left(\operatorname{Re}\left(e^{it}\right),\operatorname{Re}\left(ie^{it}\right),0\right)`]) check(l, kind(l), 'turn')
for (const l of [R`\operatorname{Re}\left(z^2\right)`, R`\lVert\operatorname{Re}(e^{i\theta}\mathbf v)\rVert=1`, R`\operatorname{Re}\mathbf{v}`, R`y=\operatorname{Re}(x)`, R`e^{i\theta}`]) check(l, kind(l), null)

// 4. スライダー・補助の行には出さない。⚙ は、その行だけに
check('スライダー', kind('w=2', { param: 'w' } as unknown as Partial<PlotItem>), null)
check('補助の行', kind(R`\int_\gamma\frac{dz}{z}`, { integralOf: 3 } as Partial<PlotItem>), null)
check('⚙', [hasFeature(row(R`w'=w^2,\ w(0)=1`), 'motion'), hasFeature(row('y=x'), 'motion')], [true, false])

// 5. 押すと入り、もう一度で元の設定に戻る（つまんだ点は残る）。t ∈ ℂ の行は、初めから入っていて、押すと外れる
const w = R`w'=w^2,\ w(0)=1`
const on = patchView({ timex: 2 }, motionToggled(row(w)))
check('入れる', on, { timex: 2, motion: true })
check('戻す', patchView(on, motionToggled(row(w, { view: on }))), { timex: 2 })
const c = R`w'=w^2,\ w(0)=1,\ t\in\mathbb{C}`
check('初めから', [motionOn(row(w)), motionOn(row(c))], [false, true])
const off = patchView(undefined, motionToggled(row(c)))
check('外す', [off, motionOn(row(c, { view: off }))], [{ motion: false }, false])
check('外してから入れる', patchView(off, motionToggled(row(c, { view: off }))) ?? {}, {})
check('名前の長さ', Object.values(MOTION_NAMES).every((n) => n.on.length <= 10), true)

// 6. 時間の道の行 C: t = γ(s) は、s の経路の定義
for (const text of [latexToText, latexToSetText]) {
  const one = (l: string) => text(l).replace(/\s+/g, '')
  check('道', one(R`C\colon t=1-e^{-is},\ 0\le s\le\pi`), 'C(s)=@cases(1-e^(-is),0<=s<=pi)')
  check('道（:）', one(R`C_1:t=2s,\ 0\le s\le1`), 'C_1(s)=@cases(2s,0<=s<=1)')
  check('道（t(s)）', one(R`C\colon t(s)=is,\ 0\le s\le1`), 'C(s)=@cases(is,0<=s<=1)')
check('道（τ と θ）', one(R`C\colon\tau=e^{i\theta},\ 0\le\theta\le\pi`), 'C(theta)=@cases(e^(itheta),0<=theta<=pi)')
  // 今までの道と図形は、そのまま
  check('z の道', one(R`C\colon z=(1+i)t,\ 0\le t\le1`), 'C=⦃(x,y,z)∣z=(1+i)t,0<=t<=1⦄')
  check('円', one(R`C\colon x^2+y^2=1`), 'C=⦃(x,y)∣x^(2)+y^(2)=1⦄')
}
