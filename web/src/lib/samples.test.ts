// サンプルの群「注目する点」（文書 15 の PI7）のテスト
import { SAMPLE_GROUPS } from './samples.ts'
import { latexToText } from './latex.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

const group = SAMPLE_GROUPS.find((g) => g.title === '注目する点')
if (!group) throw new Error('群「注目する点」が無い')
check(group.samples.length, 8, '数')
// タイトルの重複なし・全部 2D
check(new Set(SAMPLE_GROUPS.map((g) => g.title)).size, SAMPLE_GROUPS.length, '群の名前')
check(group.samples.every((s) => s.flat === true), true, '2D')
// 1 本目（選ぶ行）の式が計算エンジンへ渡る形になる
const first = group.samples.map((s) => latexToText(s.items[0].latex))
check(first[0], 'y=x^(3)-3x')
check(first[1], 'x^(2)+y^(2)=4')
check(first[4], 'y=x^(2), 0<x<=1', '波括弧の範囲')
check(first[5], 'y<=x,y>=x^(2)')
check(first[6], 'y<x,y>x^(2)')
// 相手の行を持つのは円と直線・重なりの 2 つだけ
check(group.samples.map((s) => s.items.length), [1, 2, 1, 1, 1, 1, 1, 2])
check(latexToText(group.samples[7].items[1].latex), 'y=x')
// 媒介変数の範囲が 0〜2π
check(group.samples[2].items[0].options?.ranges?.t, ['0', String.raw`2\pi`])
console.log('samples.test.ts ok')
