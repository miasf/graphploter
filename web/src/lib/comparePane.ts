// 2 つの見方を並べて比べるときの、窓の分け方と右の窓の持ち物（Viewer.ts から使う）。
//   1 つの WebGL の画面を 2 つの窓に分け、同じ図形を 2 度描く。窓ごとに違うのは、カメラ・遠近感・枠・目盛りの文字だけ。
//   4 次元以上の見方が窓で違うとき（隠れた座標の遠近感・世界の向き）だけ、右の窓の図形は「写し」（TWIN + 行の番号）として別に置く。
//   そのときも式は計算し直さない（計算エンジンが覚えている n 次元の点・断面の図を、右の窓の変換で写すだけ）
// 長さは CSS の画素、原点は画面の左上

import * as THREE from 'three'
import type { NdFrame } from './ndFrame.ts'

export interface PaneRect { x: number; y: number; w: number; h: number }
/** 右の窓の視点の向き。無ければ左と同じ */
export type CompareFrom = 'top' | 'front' | 'side'
export interface CompareSpec {
  /** true: 1 枚の図を仕切りで分ける。false: 2 枚に並べる */
  wipe: boolean
  /** 仕切りの場所（0〜1。並べるときは真ん中） */
  at: number
  /** 右の窓の、画面の遠近感の強さ（0〜1） */
  perspective: number
  from?: CompareFrom
  /** 右の窓の枠（4 次元以上の見方のとき）。3 次元なら null */
  frame: NdFrame | null
  /** 右の窓の図形を、写しで描く */
  twins: boolean
  /** 上下に並べるとき、上の欄・下の帯に隠れるので空ける高さ（画素） */
  spare: [number, number]
}
/** 右の窓の図形の番号 = TWIN + 行の番号（Viewer の CUT_ID の倍数で、それより大きい） */
export const TWIN = 2 ** 42
/** 並べた 2 枚の間（画素） */
export const PANE_GAP = 2

export interface PaneLayout {
  /** 上下に分ける（縦長の画面） */
  stacked: boolean
  /** 窓ごとの、図の写る長方形と、実際に描く所 */
  view: [PaneRect, PaneRect]
  clip: [PaneRect, PaneRect]
  /** 図の全体が窓に収まるように、視野を広げる・狭める割合（カメラの位置は動かさない） */
  widen: number
}

/** 見えている所 W × H の分け方 */
export function paneLayout(W: number, H: number, wipe: boolean, at: number, spare: readonly [number, number] = [0, 0]): PaneLayout {
  const stacked = H > W
  if (wipe) {
    const all = { x: 0, y: 0, w: W, h: H }
    const cut = Math.round(Math.min(1, Math.max(0, at)) * (stacked ? H : W))
    const clip: [PaneRect, PaneRect] = stacked
      ? [{ ...all, h: cut }, { ...all, y: cut, h: H - cut }]
      : [{ ...all, w: cut }, { ...all, x: cut, w: W - cut }]
    return { stacked, view: [all, all], clip, widen: 1 }
  }
  // 上下に並べるときは、上の欄と下の帯の分を空ける（低い画面では空けない: 半分ずつの高さが 100 画素より小さくなるなら）
  const [top, bottom] = stacked && H - spare[0] - spare[1] >= 200 ? spare : [0, 0]
  const [w, h] = stacked ? [W, Math.floor((H - top - bottom - PANE_GAP) / 2)] : [Math.floor((W - PANE_GAP) / 2), H]
  const both: [PaneRect, PaneRect] = [{ x: 0, y: top, w, h }, { x: W - w, y: H - bottom - h, w, h }]
  // 「図の全体が収まる距離」は、縦横比の 1 より小さい分だけ遠い（Viewer.resetCamera）。窓でも同じだけ収まるように、同じ割合だけ視野を変える
  const widen = w > 0 && h > 0 ? Math.min(1, W / H) / Math.min(1, w / h) : 1
  return { stacked, view: both, clip: both, widen }
}

/** 点（画面の左上から）のある窓 */
export const paneAt = (l: PaneLayout, x: number, y: number): 0 | 1 => ((l.stacked ? y >= l.clip[1].y : x >= l.clip[1].x) ? 1 : 0)
/** 仕切りの線の場所（0〜1。W × H の中で） */
export const edgeAt = (l: PaneLayout, W: number, H: number): number => (l.stacked ? (l.clip[0].y + l.clip[0].h + l.clip[1].y) / 2 / H : (l.clip[0].x + l.clip[0].w + l.clip[1].x) / 2 / W)

/** 決まった向きの、画面の右・上・手前 */
const LOOKS: Record<CompareFrom, [THREE.Vector3, THREE.Vector3, THREE.Vector3]> = {
  top: [new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 1, 0), new THREE.Vector3(0, 0, 1)],
  front: [new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 0, 1), new THREE.Vector3(0, -1, 0)],
  side: [new THREE.Vector3(0, 1, 0), new THREE.Vector3(0, 0, 1), new THREE.Vector3(1, 0, 0)],
}

/** 左の窓のカメラを、右の窓の見方に置く。注視点と、注視点の所で見える大きさ（距離 × tan）は同じ（left・right は半分の視野の tan） */
export function aimRight(camera: THREE.PerspectiveCamera, target: THREE.Vector3, from: CompareFrom | undefined, left: number, right: number) {
  const back = camera.position.clone().sub(target)
  const dist = (back.length() * left) / right
  if (from) {
    const [x, y, z] = LOOKS[from]
    camera.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, z))
    back.copy(z)
  }
  camera.position.copy(target).add(back.setLength(dist))
}

/** 右の窓を描く間だけ、Viewer の同じ名前の項目と入れ替える物 */
export interface PaneState {
  frame: THREE.Group
  root: THREE.Group
  marks: THREE.Group
  labels: unknown[]
  positionedLabels: unknown[]
  lastLabelView: THREE.Matrix4
  labelLayoutWidth: number
  labelLayoutHeight: number
  ndFrame: NdFrame | null
  perspective: number
}
const KEYS = ['frame', 'root', 'marks', 'labels', 'positionedLabels', 'lastLabelView', 'labelLayoutWidth', 'labelLayoutHeight', 'ndFrame', 'perspective'] as const
type Shared = { root: THREE.Group; marks: THREE.Group }

/** 比べている間の持ち物 */
export class ComparePane {
  /** 今 Viewer の項目に入っている窓 */
  now: 0 | 1 = 0
  /** 右の窓の枠を作り直す */
  stale = true
  /** 押している間の、押し始めた窓（仕切りをまたいでも変えない） */
  held: 0 | 1 | null = null
  layout: PaneLayout = paneLayout(1, 1, false, 0.5)
  /** 見えている所の縦横比 */
  aspect = 1
  spec: CompareSpec
  /** 右の窓の持ち物（右を描いている間は、左の持ち物の控えと入れ替わる） */
  readonly state: PaneState
  /** 写しを置く入れ物 */
  readonly root = new THREE.Group()
  readonly marks = new THREE.Group()
  /** 選んだ点の、右の窓での印 */
  readonly picks = new THREE.Group()

  /** 開く前の、左の数字の置き方（前の置き方を引き継いで決めるので、閉じたときに同じ絵に戻すために覚える） */
  readonly labels: Map<{ placement: number | null }, number | null>

  constructor(spec: CompareSpec, shared: Shared, labels: readonly { placement: number | null }[]) {
    this.labels = new Map(labels.map((l) => [l, l.placement]))
    this.root.add(this.picks)
    this.spec = spec
    this.state = { frame: new THREE.Group(), ...shared, labels: [], positionedLabels: [], lastLabelView: new THREE.Matrix4(), labelLayoutWidth: 0, labelLayoutHeight: 0, ndFrame: null, perspective: 1 }
    this.use(spec, shared)
  }

  /** 設定を替える */
  use(spec: CompareSpec, shared: Shared) {
    if (spec.frame !== this.state.ndFrame) this.stale = true
    this.spec = spec
    this.state.ndFrame = spec.frame
    this.state.perspective = Math.max(spec.perspective, 0.001)
    this.state.root = spec.twins ? this.root : shared.root
    this.state.marks = spec.twins ? this.marks : shared.marks
  }

  /** Viewer（host）の項目と、右の窓の持ち物を入れ替える */
  swap(host: object) {
    const mine = host as Record<string, unknown>
    const other = this.state as unknown as Record<string, unknown>
    for (const k of KEYS) [mine[k], other[k]] = [other[k], mine[k]]
  }
}
