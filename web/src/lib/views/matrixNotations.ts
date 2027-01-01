// 行で決めていない行列の記号 [A,B]（交換子）と A'（転置）のある行を、条件の行の受け渡し（matrixPremises.ts）のために開く。
// 読み方は計算エンジン（core/src/textbook/matrix_notations.rs）が決める。ここは、どの文字でつながるかを見るだけ

import { perText } from '../perText.ts'

/** 交換子の中になる、大文字のある式 */
const INSIDE = String.raw`[A-Za-z0-9()+\-*/^{} ]*[A-Z][A-Za-z0-9()+\-*/^{} ]*`
const BRACKET = new RegExp(String.raw`(?<![∈∉⊂⊆∪∩EV}_]\s*)\[(${INSIDE}),(${INSIDE})\]`)

/** [A,B] を (AB-BA) に、行列の A'・(AB)' を A^(T)・(AB)^(T) にした文 */
export const spelledMatrices = perText((source): string => {
  let s = source
  // M=[A,B] は並び
  if (s.includes('[') && !/^\s*[A-Z]\s*=\s*\[[^\]]*\]\s*$/.test(s)) {
    for (let m = BRACKET.exec(s); m !== null; m = BRACKET.exec(s)) s = `${s.slice(0, m.index)}((${m[1].trim()})(${m[2].trim()})-(${m[2].trim()})(${m[1].trim()}))${s.slice(m.index + m[0].length)}`.replace(/\(([A-Z])\)/g, '$1')
  }
  return s.replace(/([A-Z)])\s*'(?!\s*')/g, '$1^(T)').replace(/(?<![A-Za-z])([a-z])\s*'(?=\s*(?:[A-Z]|\1))/g, '$1^(T)')
})

/** ' を転置と読む印（行列式・跡・階数・逆行列・X'X・A'B=E・積の順の入れ替わった B'A'）が、行の並びのどこかにあるか */
export function transposes(rows: readonly string[]): boolean {
  return rows.some((r) => {
    const s = r.replace(/\s+/g, '')
    return (
      // 「A は対称行列」
      /^[A-Z].*は.*行列/.test(s) ||
      /@(?:det|tr|rank)|\^\(-1\)|[≽≻]|\)'\)'|'\)'/.test(s) ||
      /([A-EI-TX-Z])'\1|([A-EI-TX-Z])\2'/.test(s) ||
      (s.includes("'") && s.split(/[=⇒⇔+-]/).some((t) => t === 'E' || t === 'I')) ||
      /\(([A-Z])([A-Z])\)'.*\2'?\1/.test(s) ||
      /(?<![A-Za-z])([a-z])'[A-Z]+\1/.test(s)
    )
  })
}
