/** 番号の付く文字: 1 字か、ギリシャ文字（`\log_2 8`・`\int_0 1` の下付きは、番号ではない） */
const LETTER = String.raw`((?<![A-Za-z\\])[A-Za-z]|\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|kappa|lambda|mu|nu|xi|rho|sigma|tau|phi|varphi|chi|psi|omega)(?![A-Za-z]))`
const BRACED = new RegExp(String.raw`${LETTER}\s*_\s*\{\s*(\d+)\s*\}(?:\s|\\[,;: ])*(?=\d)`, 'g')
const SINGLE = new RegExp(String.raw`${LETTER}\s*_\s*(\d)(?:(?:\s|\\[,;: ])+(?=\d)|(?=\d+\s*\^))`, 'g')

/**
 * 番号の直後の数は、番号の続きでなく掛ける数: `a_0 2^n`・`a_{0}2^n`・`a_02^n`（LaTeX の下付きは 1 字だけ）→ `a_{0}\cdot 2^n`。
 * 前は `a_02^(n)` とつないで、番号 02 の文字の累乗と読んでいた。
 * 空きも肩も無い `x_12` は、2 けたの番号のつもりの行があるので、そのまま
 */
export function digitAfterIndex(latex: string): string {
  if (!/_\s*(?:\d|\{\s*\d+\s*\})/.test(latex)) return latex
  return latex.replace(BRACED, String.raw`$1_{$2}\cdot `).replace(SINGLE, String.raw`$1_{$2}\cdot `)
}
