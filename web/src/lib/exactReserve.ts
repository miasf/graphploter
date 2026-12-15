// 常微分方程式の行の厳密解の式（右下の ExactValue。文書 8 の OD2）の高さを先に取る（文書 18 の区切りの組 B の見つけたこと (2)。docs/ui-layout.md）。
// スライダーを使う常微分方程式の行では、パラメータで解の形（固有値が実数・複素数・重解）が変わり、式が 1 行 ⇄ 2 行（横に流す長い式）に、
// 「厳密解 … で描いています」の式の高さ（指数の中の分数）も変わる。そのうえ、スライダーを動かしている間は厳密値を消し、止まってから 300 ms で頼み直す
// （App.svelte の scheduleExact）ので、ブロックごと出たり消えたりする。kindReserve.ts と同じく、一番高くなる形の「見えない写し」を同じ升に重ね、
// 高さを写し以上にする。一度出た式は、式を書き換えるまで高さを保つ（厳密値が消えている間・見つからない値でも）。
// スライダーを使わない行（式が変わらない）・常微分方程式でない行には写しを置かない（ふつうの行は間延びさせない）
import type { ExactState } from './types'

/**
 * 写しの元（例 A の x′ = y, y′ = −qx + py で一番高くなった形。1400 × 860 と 390 × 844 で測った）: 実数の固有値（指数の中に根号の分数・係数に分数）と、
 * 複素数の固有値（e^{αt}(cos, sin)。分数の中に括弧）。どちらも横に流す長さ（描いた式は、実数の固有値は最初の 6 本・複素数の固有値は全部。どちらも 25 本の初期値の厳密解）。一般解と「厳密解 … で描いています」の式の組
 */
const GHOST_FORMS: { general: string; drawn: string[] }[] = [
  {
    general: String.raw`x=\left(\sqrt{209}-37\right)C_1e^{-\frac{37+\sqrt{209}}{20}t}+\left(-37-\sqrt{209}\right)C_2e^{\frac{\sqrt{209}-37}{20}t},\ y=58C_1e^{-\frac{37+\sqrt{209}}{20}t}+58C_2e^{\frac{\sqrt{209}-37}{20}t}`,
    drawn: [
      String.raw`x=\frac{134\sqrt{33689}-67378}{33689}e^{\frac{83-\sqrt{33689}}{200}t}-\frac{67378+134\sqrt{33689}}{33689}e^{\frac{83+\sqrt{33689}}{200}t},\ y=\frac{785\sqrt{33689}-101067}{67378}e^{\frac{83-\sqrt{33689}}{200}t}-\frac{101067+785\sqrt{33689}}{67378}e^{\frac{83+\sqrt{33689}}{200}t}`,
      String.raw`x=\frac{16\sqrt{33689}-67378}{33689}e^{\frac{83+\sqrt{33689}}{200}t}-\frac{67378+16\sqrt{33689}}{33689}e^{\frac{83-\sqrt{33689}}{200}t},\ y=\frac{1321\sqrt{33689}-101067}{134756}e^{\frac{83-\sqrt{33689}}{200}t}-\frac{101067+1321\sqrt{33689}}{134756}e^{\frac{83+\sqrt{33689}}{200}t}`,
      String.raw`x=\frac{166\sqrt{33689}-67378}{33689}e^{\frac{83+\sqrt{33689}}{200}t}-\frac{67378+166\sqrt{33689}}{33689}e^{\frac{83-\sqrt{33689}}{200}t},\ y=\frac{268\sqrt{33689}e^{\frac{83-\sqrt{33689}}{200}t}-268\sqrt{33689}e^{\frac{83+\sqrt{33689}}{200}t}}{33689}`,
      String.raw`x=\frac{316\sqrt{33689}-67378}{33689}e^{\frac{83+\sqrt{33689}}{200}t}-\frac{67378+316\sqrt{33689}}{33689}e^{\frac{83-\sqrt{33689}}{200}t},\ y=\frac{101067-823\sqrt{33689}}{134756}e^{\frac{83+\sqrt{33689}}{200}t}+\frac{101067+823\sqrt{33689}}{134756}e^{\frac{83-\sqrt{33689}}{200}t}`,
      String.raw`x=\frac{466\sqrt{33689}-67378}{33689}e^{\frac{83+\sqrt{33689}}{200}t}-\frac{67378+466\sqrt{33689}}{33689}e^{\frac{83-\sqrt{33689}}{200}t},\ y=\frac{101067-287\sqrt{33689}}{67378}e^{\frac{83+\sqrt{33689}}{200}t}+\frac{101067+287\sqrt{33689}}{67378}e^{\frac{83-\sqrt{33689}}{200}t}`,
      String.raw`x=\frac{217\sqrt{33689}-33689}{33689}e^{\frac{83-\sqrt{33689}}{200}t}-\frac{33689+217\sqrt{33689}}{33689}e^{\frac{83+\sqrt{33689}}{200}t},\ y=\frac{517\sqrt{33689}-101067}{67378}e^{\frac{83-\sqrt{33689}}{200}t}-\frac{101067+517\sqrt{33689}}{67378}e^{\frac{83+\sqrt{33689}}{200}t}`,
    ],
  },
  {
    general: String.raw`x=e^{-1.25t}\left(C_1\cos\left(0.25\sqrt{15}t\right)+C_2\sin\left(0.25\sqrt{15}t\right)\right),\ y=e^{-1.25t}\left(0.25\left(\sqrt{15}C_2-5C_1\right)\cos\left(0.25\sqrt{15}t\right)-0.25\left(5C_2+\sqrt{15}C_1\right)\sin\left(0.25\sqrt{15}t\right)\right)`,
    drawn: [
      String.raw`x=-\frac{4e^{-1.25t}\left(8\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(11\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-9\cos\left(0.25\sqrt{15}t\right)\right)}{3}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(13\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+30\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(19\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-9\cos\left(0.25\sqrt{15}t\right)\right)}{6}`,
      String.raw`x=-\frac{4e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+3\cos\left(0.25\sqrt{15}t\right)\right)}{3},\ y=\frac{8\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right)}{3}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(7\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+30\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(13\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+9\cos\left(0.25\sqrt{15}t\right)\right)}{6}`,
      String.raw`x=-\frac{4e^{-1.25t}\left(2\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(5\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+9\cos\left(0.25\sqrt{15}t\right)\right)}{3}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(11\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(7\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-9\cos\left(0.25\sqrt{15}t\right)\right)}{3}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(8\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(11\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-9\cos\left(0.25\sqrt{15}t\right)\right)}{6}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+3\cos\left(0.25\sqrt{15}t\right)\right)}{3},\ y=\frac{4\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right)}{3}`,
      String.raw`x=-\frac{2e^{-1.25t}\left(2\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(5\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+9\cos\left(0.25\sqrt{15}t\right)\right)}{6}`,
      String.raw`x=\frac{2e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-15\cos\left(0.25\sqrt{15}t\right)\right)}{15},\ y=\frac{e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+9\cos\left(0.25\sqrt{15}t\right)\right)}{3}`,
      String.raw`x=-0.8\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right),\ y=e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-3\cos\left(0.25\sqrt{15}t\right)\right)`,
      String.raw`x=-0.4\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right),\ y=0.5e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)-3\cos\left(0.25\sqrt{15}t\right)\right)`,
      String.raw`x=0,\ y=0`,
      String.raw`x=0.4\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right),\ y=0.5e^{-1.25t}\left(3\cos\left(0.25\sqrt{15}t\right)-\sqrt{15}\sin\left(0.25\sqrt{15}t\right)\right)`,
      String.raw`x=0.8\sqrt{15}e^{-1.25t}\sin\left(0.25\sqrt{15}t\right),\ y=e^{-1.25t}\left(3\cos\left(0.25\sqrt{15}t\right)-\sqrt{15}\sin\left(0.25\sqrt{15}t\right)\right)`,
      String.raw`x=\frac{2e^{-1.25t}\left(15\cos\left(0.25\sqrt{15}t\right)-\sqrt{15}\sin\left(0.25\sqrt{15}t\right)\right)}{15},\ y=-\frac{e^{-1.25t}\left(\sqrt{15}\sin\left(0.25\sqrt{15}t\right)+9\cos\left(0.25\sqrt{15}t\right)\right)}{3}`,
    ],
  },
]

/** 写し（ExactValue に渡す厳密値と「厳密解 … で描いています」の式）。drawn が偽なら描いた式の行は無し */
export function exactGhosts(drawn: boolean): { exact: ExactState; drawn: string[] }[] {
  return GHOST_FORMS.map((f) => ({
    exact: { kind: 'found', latex: f.general, inputLatex: f.general, engine: '', approx: [Number.NaN, Number.NaN], digits: '', addable: false, equation: true },
    drawn: drawn ? f.drawn : [],
  }))
}

/** 高さを取っている行の覚え（式の文字・「厳密解 … で描いています」も取るか） */
export interface ExactReserve {
  latex: string
  drawn: boolean
}

/**
 * 次の覚え: スライダーを使う常微分方程式の行で一般解（found）が出たら、その式の文字で覚える（描いた厳密解の行が出たらそれも）。
 * 式を書き換えたら、出るまで覚えない（null）。それ以外は前のまま（厳密値が消えている間も高さを保つ）
 */
export function nextExactReserve(
  prev: ExactReserve | null,
  row: { latex: string; kind: string | undefined; usedParams: readonly string[]; exact: ExactState | undefined; drawn: boolean },
): ExactReserve | null {
  const same = prev !== null && prev.latex === row.latex
  const ode = /常微分方程式/.test(row.kind ?? '') && row.usedParams.length > 0 && row.exact?.kind === 'found'
  if (!ode) return same ? prev : null
  const drawn = row.drawn || (same && prev.drawn)
  return same && prev.drawn === drawn ? prev : { latex: row.latex, drawn }
}
