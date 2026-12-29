// 構造定数の積・対称性での分け方の行が、計算エンジンの読む文（core/tests/structure_constants.rs と同じ文）になること
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import assert from 'node:assert/strict'
import { latexToText } from './latex.ts'

const R = String.raw
const text = (l: string) => latexToText(l).replace(/\s+/g, '')
const same = (l: string, want: string) => assert.equal(text(l), want.replace(/\s+/g, ''), l)

same(R`e_ie_j=\sum_kC^k_{ij}e_k`, 'e_(i)e_(j)=@sumset(k; ⊤) C_(ij)^(k)e_(k)')
same(R`e_ie_j=\sum_kC_{ij}^ke_k`, 'e_(i)e_(j)=@sumset(k; ⊤) C_(ij)^(k)e_(k)')
same(R`C^1_{11}=1,\ C^2_{12}=1,\ \text{ほかは }0`, 'C_11^(1)=1,C_12^(2)=1,ほかは 0')
same(R`e_1^2=e_1`, 'e_1^(2)=e_1')
same(R`\sum_lC^l_{ij}C^m_{lk}=\sum_lC^m_{il}C^l_{jk}`, '@sumset(l; ⊤) C_(ij)^(l)C_(lk)^(m)=@sumset(l; ⊤) C_(il)^(m)C_(jk)^(l)')
same(R`E_{ij}E_{kl}=\delta_{jk}E_{il},\ 1\le i,j,k,l\le2`, 'E_(ij)E_(kl)=@cdiff(jk) E_(il),1<=i<=2,1<=j<=2,1<=k<=2,1<=l<=2')
same(R`\delta_{ijk}=[i=j=k]`, '@cdiff(ijk)=@iverson(@cases(1,i=j=k;0))')
same(R`\operatorname{parts}\left(T\right)`, '{parts}(T)')
same(R`\operatorname{powersum}\left(6x^2y\right)`, '{powersum}(6x^(2)y)')
same(R`A=\sum_Pc_PP,\ c_P=2^{-1}\operatorname{tr}(P^{*}A)`, 'A=@sumset(P; ⊤) {c_P} P,{c_P}=2^(-1)@tr(P^(∗)A)')
console.log('latexProducts: ok')
