// 略して書いた極限・級数（sequenceArrows.ts）: 読み替える行と、そのままの行
import { sequenceArrows } from './sequenceArrows.ts'

const R = String.raw
const tight = (s: string) => s.replace(/\\left|\\right(?!arrow)|[\s{}()]/g, '')
for (const [from, want] of [
  [R`a_n\to\alpha\Rightarrow|a_n|\to|\alpha|`, R`\lim_{n\to\infty}a_n=\alpha\Rightarrow\lim_{n\to\infty}|a_n|=|\alpha|`],
  [R`\sum\frac1{n^2}<\infty`, R`\sum_{n=1}^{\infty}\frac1{n^2}<\infty`],
] as const) {
  const got = sequenceArrows(from)
  if (tight(got) !== tight(want)) throw new Error(`${from}: ${got}`)
}
// 矢印 1 つの行・写像・極限の添字・読める形の和は、そのまま
for (const same of [R`a_n\to\alpha`, R`f:A\to B`, R`\lim_{x\to0}\frac{\sin x}x=1`, R`\sum_{n=1}^\infty\frac1{n^2}`, R`P\Rightarrow Q`]) {
  if (sequenceArrows(same) !== same) throw new Error(`${same}: ${sequenceArrows(same)}`)
}
console.log('sequenceArrows: ok')
