/**
 * 画素ごとの描き方（2D の平面・3D の光線）を、画面に出す前に測る（docs/plan-performance.md の O2）。
 * 自動の判定（renderMode.ts の decideAuto）に渡す 1 画素の時間と、3D の打ち切りの割合を出す。
 *
 * 描く先は画面そのもの（左下の小さな範囲）、シーンもふだんと同じ（測る層のほかは隠す。光源は隠さない）にする。
 * three.js は、描く先（画面 / 描画先のテクスチャ）で色空間が、シーンの光源で光の数が変わると、別のシェーダーとして
 * 組み立て直す。光線のシェーダーは重く、画面のスレッドを止めて組み立てると Windows の Chrome で 2〜4 秒固まる。
 * 同じ設定で描けば、裏で組み立て終えた画面向けのシェーダーをそのまま使える（uProbe などの uniform は変えてよい）
 */
import * as THREE from 'three'
import type { RaycastUniforms } from './raycastMaterial'

/**
 * 時間を測る描画の横の画素数（小・大。2 つの差で、描画の呼び出し・描き終わりを待つなどの決まった時間を消す）。
 * 計画の 96・192 では、速い GPU（RTX 2060）で 2 つの差が測りの揺れ（0.1〜1 ms）に埋もれ、差が 0 以下のときの上から抑えた値で
 * 球が見積もり 1 コマ 97 ms（メッシュ）になった。192・384 にすると、差がはっきり出る（光線の大きな式でも 1 回 10 ms 以下）
 */
export const PROBE_SMALL_W = 192
export const PROBE_LARGE_W = 384
/** 打ち切りを数える描画の横の画素数（O2 の前の abortRatio と同じ） */
export const PROBE_ABORT_W = 192

/** 大きさ px の描画を何回か測った時間（ms） */
export type Timing = { px: number; ms: number[] }
/** 測る層。2D は ray が無い。still は止まっているときの光線の回数の上限（RAY_STILL） */
export type ProbeTarget = { mesh: THREE.Mesh; ray?: RaycastUniforms; still?: { maxIter: number; work: number } }
export type ProbeResult = { small: Timing; large: Timing; abortRatio: number | null; totalMs: number }
/** 画面の大きさ（CSS の画素）・今の画素密度・止まっているときの画素の縦の数（光線の 1 画素の大きさ） */
export type ProbeView = { cssW: number; cssH: number; ratio: number; pixelH: number }

/** 何回かに分けて測った時間を合わせる（小・大の時間を並べる。打ち切りの割合は先に数えたもの） */
export function mergeProbe(a: ProbeResult | null, b: ProbeResult): ProbeResult {
  if (!a) return b
  return {
    small: { px: b.small.px, ms: [...a.small.ms, ...b.small.ms] },
    large: { px: b.large.px, ms: [...a.large.ms, ...b.large.ms] },
    abortRatio: a.abortRatio ?? b.abortRatio,
    totalMs: a.totalMs + b.totalMs,
  }
}

/** 横 width 画素で、画面の縦横比のまま描く範囲（画面のほうが小さければ画面の横の画素数） */
export function probeSize(width: number, view: ProbeView): { w: number; h: number } {
  const cw = Math.max(1, view.cssW)
  const ch = Math.max(1, view.cssH)
  const w = Math.max(1, Math.min(width, Math.floor(cw * view.ratio)))
  const h = Math.max(1, Math.round((w * ch) / cw))
  return { w, h }
}

/**
 * 打ち切りの割合: uProbe = 1 の描画は、画素ごとに (赤 = 打ち切ったか, 緑 = 描いたか) を出す。描いた画素の中の打ち切りの割合。
 * 描いた画素が 20 未満なら 0（少なすぎて決めない）
 */
export function countAborts(px: Uint8Array): number {
  let drawn = 0
  let aborted = 0
  for (let i = 0; i + 3 < px.length; i += 4) {
    if (px[i + 1] > 127) {
      drawn++
      if (px[i] > 127) aborted++
    }
  }
  return drawn >= 20 ? aborted / drawn : 0
}

/**
 * 層 t を画面の左下に描いて測る。光ありのふつうの描画（uProbe = 0）で、横 192 画素と 384 画素を 2 回ずつ（小・大・小・大）描き、
 * 1 画素の readPixels で描き終わりを待って時間を取る。3D で abort なら先に、打ち切りの数え（uProbe = 1、横 192 画素）を 1 回描く
 * （描画は 5 回。これが温めにもなる）。光線の回数は止まっているときの上限で、1 画素の大きさは画面の大きさのもの（同じ深さまで詰める）。
 * 測る間だけ層をシーンに足し、ほかを隠す。終わったら全部元に戻す（呼んだ側が、ふつうの絵で描き直すこと）
 */
export function probeLayer(
  renderer: THREE.WebGLRenderer,
  scene: THREE.Scene,
  camera: THREE.Camera,
  t: ProbeTarget,
  view: ProbeView,
  abort = true,
): ProbeResult {
  const start = performance.now()
  const ratio = view.ratio
  const small = probeSize(PROBE_SMALL_W, view)
  const large = probeSize(PROBE_LARGE_W, view)
  const counted = probeSize(PROBE_ABORT_W, view)
  const added = t.mesh.parent !== scene
  if (added) scene.add(t.mesh)
  const meshVisible = t.mesh.visible
  t.mesh.visible = true
  const hidden: THREE.Object3D[] = []
  // 光源（カメラに付けた光源も）を含むものは隠さない（光の数が変わると、別のシェーダーになる）
  const hasLight = (o: THREE.Object3D) => {
    let found = false
    o.traverse((c) => {
      if ((c as THREE.Light).isLight) found = true
    })
    return found
  }
  for (const o of scene.children) {
    if (o !== t.mesh && o.visible && !hasLight(o)) {
      o.visible = false
      hidden.push(o)
    }
  }
  const background = scene.background
  scene.background = null
  const ray = t.ray
  const budget = ray ? { maxIter: ray.uMaxIter.value, work: ray.uWork.value } : null
  if (ray && t.still) {
    ray.uMaxIter.value = t.still.maxIter
    ray.uWork.value = t.still.work
  }
  if (ray) t.mesh.userData.pixelH = view.pixelH
  const prevColor = renderer.getClearColor(new THREE.Color())
  const prevAlpha = renderer.getClearAlpha()
  const prevViewport = renderer.getViewport(new THREE.Vector4())
  const prevScissor = renderer.getScissor(new THREE.Vector4())
  const prevScissorTest = renderer.getScissorTest()
  const gl = renderer.getContext()
  const one = new Uint8Array(4)
  const draw = (s: { w: number; h: number }) => {
    renderer.setViewport(0, 0, s.w / ratio, s.h / ratio)
    renderer.setScissor(0, 0, s.w / ratio, s.h / ratio)
    renderer.clear()
    renderer.render(scene, camera)
  }
  const wait = () => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, one)
  const res: ProbeResult = { small: { px: small.w * small.h, ms: [] }, large: { px: large.w * large.h, ms: [] }, abortRatio: null, totalMs: 0 }
  try {
    renderer.setRenderTarget(null)
    renderer.setScissorTest(true)
    renderer.setClearColor(0x000000, 0)
    // 前に頼んだ描画が終わるのを待つ（その時間を測りに入れない）
    wait()
    if (ray && abort) {
      ray.uProbe.value = 1
      draw(counted)
      const px = new Uint8Array(counted.w * counted.h * 4)
      gl.readPixels(0, 0, counted.w, counted.h, gl.RGBA, gl.UNSIGNED_BYTE, px)
      ray.uProbe.value = 0
      res.abortRatio = countAborts(px)
    }
    for (let k = 0; k < 2; k++) {
      for (const [s, out] of [
        [small, res.small],
        [large, res.large],
      ] as const) {
        const t0 = performance.now()
        draw(s)
        wait()
        out.ms.push(performance.now() - t0)
      }
    }
  } finally {
    renderer.setScissorTest(prevScissorTest)
    renderer.setScissor(prevScissor)
    renderer.setViewport(prevViewport)
    renderer.setClearColor(prevColor, prevAlpha)
    scene.background = background
    for (const o of hidden) o.visible = true
    if (ray) {
      ray.uProbe.value = 0
      if (budget) {
        ray.uMaxIter.value = budget.maxIter
        ray.uWork.value = budget.work
      }
      delete t.mesh.userData.pixelH
    }
    t.mesh.visible = meshVisible
    if (added) scene.remove(t.mesh)
  }
  res.totalMs = performance.now() - start
  return res
}
