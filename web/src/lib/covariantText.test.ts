// 共変微分・リー微分・形式の内積の書き方が、計算エンジンの文になるか（読むのは core/src/derivatives/covariant.rs・notations.rs）
import { describe, expect, it } from 'vitest'
import { latexToText } from './latex'

const text = (latex: string) => latexToText(latex).replace(/\s+/g, ' ').trim()

describe('共変微分の書き方', () => {
  it('上下の添字の間の空の { } は、並びをずらすだけ', () => {
    expect(text('\\Gamma^{r}{}_{\\theta\\theta}=-r')).toBe('{Gamma} ^(r)_(theta theta)=-r')
    expect(text('R^{k}{}_{lij}=0')).toBe('R^(k)_(lij)=0')
    // 空の { } の無い下付きは、今までどおり断る
    expect(() => latexToText('g(r,\\theta)_{22}')).toThrow()
  })

  it('曲線の速度に沿った ∇', () => {
    expect(text("\\nabla_{\\dot\\gamma}\\dot\\gamma=0")).toBe("@bdiff({gamma}') {gamma}'=0")
    expect(text("\\nabla_{c'}c'=0")).toBe("@bdiff(c') c'=0")
    // ほかの下付きは、今までどおり
    expect(text('\\nabla_{x,h}f')).toBe('@bdiff(x,h) f')
    expect(() => latexToText('\\nabla_{2x}f')).toThrow()
  })

  it('\\pounds は 𝓛 の別の書体', () => {
    expect(text('\\pounds_Xh=-y')).toBe('{scr_L}_(X)h=-y')
  })

  it('積分の中の ⟨da, β⟩ の d a は、積分の dx ではない', () => {
    expect(text('\\int_{-1}^1\\int_{-1}^1\\langle da,\\beta\\rangle\\,dx\\,dy')).toBe('@int(y,-1,1)(@int(x,-1,1)(@dot(da,{beta})))')
  })
})
