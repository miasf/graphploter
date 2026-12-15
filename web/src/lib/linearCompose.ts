// 線形写像の行の合成と逆行列（文書 14 `docs/plan-linear-maps.md` の LX7）: 段のある移行 s ∈ [0, k] の再生と、目盛りの名前。
// three.js を使わない純粋な関数（テストは linearCompose.test.ts）。
//
// 計算エンジンは積・べきの因子を右から 1 段ずつに分け（`\vec{x}\mapsto AB\vec{x}` は B、次に A）、鍵 K_1 … K_k を返す。
// 段の中の補間は linearKeys.ts の keyAt（段ごとに stageKey。回転として動かす道は LX9 がそこに足す）。
// 再生（▶）は段ごとに PARAM_PLAY_SECONDS と同じ速さで進み、段の境（整数の s）で少し止まる（LX7 の 3）。
// 文書 12 の「通して再生」（integralStory.ts）は積分の図の 6 段に決め打ちの作りなので、ここは段の数 k の小さな関数にした

import { det3, type Keys } from './linearKeys.ts'

/** 段の数の上限（計算エンジンの linear_map::MAX_STAGES と同じ。超えると 1 段にまとめる） */
export const MAX_STAGES = 6

/** ▶ が段の境で止まる時間（秒） */
export const STAGE_PAUSE_SECONDS = 0.4

/** 1 段の時間（秒）が正でなければ 1 */
const valid = (v: number) => (Number.isFinite(v) && v > 0 ? v : 1)

/**
 * 再生を始めてから t 秒の移行 s（0〜k）。段 j（0 から）は [j (D + P), j (D + P) + D) で s = j → j + 1 と進み、
 * 段の境では P 秒 s = j + 1 のまま（最後の段の後は止まらない）。D は 1 段の時間、P は境で止まる時間
 */
export function stagePlayAt(t: number, k: number, stageSeconds: number, pause = STAGE_PAUSE_SECONDS): number {
  const n = Math.max(1, Math.floor(k))
  const d = valid(stageSeconds)
  const p = Math.max(0, pause)
  const u = Math.max(0, Number.isFinite(t) ? t : 0)
  const j = Math.floor(u / (d + p))
  if (j >= n) return n
  const r = u - j * (d + p)
  return Math.min(n, r < d ? j + r / d : j + 1)
}

/** 移行 s から再生を続けるときの経過時間（stagePlayAt の逆。境ちょうどなら止まる時間の後から） */
export function stagePlayTime(s: number, k: number, stageSeconds: number, pause = STAGE_PAUSE_SECONDS): number {
  const n = Math.max(1, Math.floor(k))
  const d = valid(stageSeconds)
  const p = Math.max(0, pause)
  const v = Math.min(n, Math.max(0, Number.isFinite(s) ? s : 0))
  const j = Math.floor(v)
  if (j >= n) return n * d + (n - 1) * p
  return j * (d + p) + (v - j) * d
}

/** 再生の全体の時間（秒） */
export function stagePlayLength(k: number, stageSeconds: number, pause = STAGE_PAUSE_SECONDS): number {
  return stagePlayTime(k, k, stageSeconds, pause)
}

/** 段の名前の札: 段 j（1 から）の名前を、その段の真ん中（スライダーの左端からの割合）に置く */
export interface StageLabel {
  name: string
  /** スライダーの左端 0〜右端 1 の位置 */
  at: number
}

/**
 * スライダーの下に出す段の名前（写す順。names は計算エンジンの linear_stages）。段が k 個なら各段の真ん中に 1 つずつ。
 * 段に分けていない（k = 1）ときは、全体を 1 つの札（書いた順の名前を空白でつないだもの）にする（「順に写す」を切り替えても行の高さが変わらないように）
 */
export function stageLabels(names: readonly string[], k: number): StageLabel[] {
  if (names.length < 2) return []
  if (k === names.length) return names.map((name, j) => ({ name, at: (j + 0.5) / k }))
  return [{ name: [...names].reverse().join(' '), at: 0.5 }]
}

/** 段の境（整数の s。端を除く）のスライダーの上の位置（0〜1） */
export function stageTicks(k: number): number[] {
  const n = Math.max(1, Math.floor(k))
  return Array.from({ length: n - 1 }, (_, j) => (j + 1) / n)
}

/** ⚙「順に写す」を出すか: 積・べきの因子が 2〜MAX_STAGES 個に分けられる式 */
export function canStage(names: readonly string[] | undefined): boolean {
  return !!names && names.length >= 2 && names.length <= MAX_STAGES
}

/** 「順に写す」がオンか（無ければオン。保存は外したときだけ false） */
export function stagedOn(l: { staged?: boolean } | undefined): boolean {
  return l?.staged !== false
}

/**
 * 段に分けた式（k ≥ 2）で、全部掛けた行列の階数が落ちているか（最後の鍵 K_k の |det| が 10⁻⁹ max(1, 成分の最大)ⁿ 以下）。
 * 段に分けている間は計算エンジンが核と像の部品を出さないので、⚙ の「核と像」のチェック（LX4）を出したまま押せなくするのに使う
 * （「順に写す」を切り替えてもチェックが出入りせず、隣の位置がずれないように）。1 段なら部品の有無で決まるので false
 */
export function stagedRankDrop(keys: Keys): boolean {
  if (keys.k < 2) return false
  const K = keys.m.subarray(9 * (keys.k - 1), 9 * keys.k)
  let big = 0
  for (const v of K) big = Math.max(big, Math.abs(v))
  return Math.abs(det3(K)) <= 1e-9 * Math.max(1, big) ** keys.n
}
