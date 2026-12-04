// 通して再生（文書 12 の IV6）: 線積分・2 重積分の説明を、1 つの ▶ で順に動かす。時間 → 状態の関数だけを置く
// （画面の部品は App.svelte。ここは表でテストできる純粋な計算）。
//
// 段（D13。各 1.5 秒）:
// ① 平面を塗る（被積分関数の曲面の濃さ 0 → 1。持ち上げ 0 なので平面）→ ② 経路を引く（幕を曲線に沿って伸ばす割合 upTo 0 → 1）→
// ③ 持ち上げる（λ 0 → 1）→ ④ 曲面を薄くする（濃さ 1 → 0.08。幕だけ残る）→ ⑤ 広げる（μ 0 → 1）→ ⑥ 止まる（広げた図で止める）
//
// 図の種類で飛ばす段: 曲面の無い幕（F · dr・平面の曲線でない幕）は ①④、2 重積分は ⑤（② は領域と立体を出す）。
// 持ち上げを使えない図（2D 表示・空間の曲線の幕）は ③ も飛ばす。

export type StoryKind = 'scalarLine' | 'vectorLine' | 'double'
export type StoryStage = 1 | 2 | 3 | 4 | 5 | 6

export interface StoryState {
  /** 今の段（終わった後は 6） */
  stage: StoryStage
  /** 持ち上げ λ（0〜1） */
  lift: number
  /** 幕を広げる割合 μ（0〜1） */
  unroll: number
  /** 被積分関数の曲面の濃さ（0〜1） */
  surface: number
  /** 幕を曲線に沿って伸ばす割合（2 重積分は、領域と立体の濃さ。0〜1） */
  upTo: number
  /** 最後まで進んだ（⑥ の終わり） */
  done: boolean
}

/** 1 段の長さ（秒。速さ 1） */
export const STORY_STAGE_SECONDS = 1.5
/** 選べる速さ */
export const STORY_SPEEDS = [0.5, 1, 2] as const
/** ④ の終わりの曲面の濃さ（薄く残す） */
export const STORY_SURFACE_FADED = 0.08
/** 段の名前（再生中に式の下に出す） */
export const STORY_STAGE_NAMES: Record<StoryStage, string> = {
  1: '① 平面を塗る',
  2: '② 経路を引く',
  3: '③ 持ち上げる',
  4: '④ 曲面を薄くする',
  5: '⑤ 広げる',
  6: '⑥ 広げた図',
}

/** 図の種類の段の並び。lift が偽（持ち上げを使えない図）なら ③ を飛ばす */
export function storyStages(kind: StoryKind, lift = true): StoryStage[] {
  const all: StoryStage[] = kind === 'scalarLine' ? [1, 2, 3, 4, 5, 6] : kind === 'vectorLine' ? [2, 3, 5, 6] : [1, 2, 3, 4, 6]
  return lift ? all : all.filter((s) => s !== 3)
}

/** 再生の長さ（秒）: scalarLine 9 秒、vectorLine 6 秒、double 7.5 秒（速さ 1。持ち上げを使えなければ 1.5 秒短い） */
export function storyLength(kind: StoryKind, speed = 1, lift = true): number {
  return (storyStages(kind, lift).length * STORY_STAGE_SECONDS) / validSpeed(speed)
}

const validSpeed = (speed: number) => (Number.isFinite(speed) && speed > 0 ? speed : 1)

/** 始めと終わりをゆっくり（3u² − 2u³） */
const ease = (u: number) => u * u * (3 - 2 * u)

/**
 * 再生を始めてから seconds 秒の状態（速さ speed）。各値は、その値を動かす段より前は始めの値、段の中は ease した割合、後は終わりの値。
 * 図の種類に無い段の値は動かさない（曲面の無い幕は濃さ 0、2 重積分は広げる 0、持ち上げを使えなければ持ち上げ 1）
 */
export function storyState(kind: StoryKind, seconds: number, speed = 1, lift = true): StoryState {
  const stages = storyStages(kind, lift)
  const t = (Math.max(0, Number.isFinite(seconds) ? seconds : 0) * validSpeed(speed)) / STORY_STAGE_SECONDS
  const done = t >= stages.length
  const k = Math.min(stages.length - 1, Math.floor(t))
  const u = done ? 1 : ease(t - k)
  /** 段 s の進み具合（0〜1）。その段が無ければ null */
  const at = (s: StoryStage): number | null => {
    const j = stages.indexOf(s)
    if (j < 0) return null
    return j < k ? 1 : j > k ? 0 : u
  }
  const paint = at(1)
  const fade = at(4)
  const surface = paint === null ? 0 : fade !== null && fade > 0 ? (fade >= 1 ? STORY_SURFACE_FADED : 1 - (1 - STORY_SURFACE_FADED) * fade) : paint
  return {
    stage: stages[k],
    lift: at(3) ?? 1,
    unroll: at(5) ?? 0,
    surface,
    upTo: at(2) ?? 1,
    done,
  }
}
