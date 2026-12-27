// 視点を動かしている間の描画の質（画素密度・粗い版）を、1コマの時間から段階的に決める。
// Three.js に依存しない（テストできるように）。Viewer が1コマごとに時間を渡し、今の段階を受け取る。
//
// 60 コマ/秒を保てる間は、止まっているときと同じ絵を出す（段階 0）。遅いときだけ1段ずつ下げ、
// 余裕が続けば1段ずつ戻す。操作が終わったときの段階を覚えておき、次の操作はそこから始める。
// 下げても速くならなかったら（三角形の数で重い式は、画素密度を下げても速くならない）、元に戻して、その操作の間はもう下げない。
//
// 既定（keep。2026-12-08 に利用者が決めた）は、動かしても画面の解像度も図形の細かさも下げない（軸・方眼・文字までぼやけ、形が粗くなるため）。
// 下げてよいのは、光線で描く面（光線の回数の上限）と 2D の脱出時間の図（画素の中の点 4 → 1）だけで、それも測ったコマが遅いときに限る
// （脱出時間の図は 2026-12-11 に利用者が決めた。前は設定に関係なく動かしている間ずっと 1 点）。前の下げ方は「軽さ優先」（light）で選べる。

/** 1つの段階の描き方 */
export type Stage = {
  /** 粗い版（三角形の少ない版）を描くか */
  lod: boolean
  /** 画素密度 */
  ratio: number
  /** 光線で描く面の光線の回数を減らすか（動かしている間・形が変わっている間だけ。止まったら元に戻す） */
  ray: boolean
  /** 光線で描く面を、動かしている間だけ同じ式のメッシュの面で見せるか（メッシュは止まっているときと同じ細かさ。止まったら光線に戻す） */
  mesh?: boolean
}

/**
 * 動かしている間の画質の設定。keep（既定）: 画素密度も粗い版も使わない。遅いときだけ光線で描く面の光線の回数を減らす /
 * light（軽さ優先）: 遅ければ重い面の粗い版 → 画素密度の順に下げる（効かなければ戻す。光線の面は動かしている間いつも軽く） /
 * full: 何も下げない
 */
export type MotionMode = 'keep' | 'light' | 'full'
/** 保存した設定の値を読む（前の名前の auto・sharp や、分からない値は keep） */
export function motionModeOf(v: unknown): MotionMode {
  return v === 'light' || v === 'full' || v === 'keep' ? v : 'keep'
}
/**
 * 粗い版にする段階でも、細かいままの三角形の合計がこれ以下になるまでしか粗くしない（重い面から順に粗くする）。
 * 1 つだけ重い式（mod(x y, z) = 0 の 150 万個など）があるとき、ほかの軽い式まで粗くしない
 */
export const KEEP_FULL_TRIANGLES = 150_000
/** 粗い版にした後、画素密度をさらに何倍にするか（段階 4〜7） */
const LOW_SCALES = [0.75, 0.55, 0.4, 0.3]
/** 1コマの時間の目安の上限（60 コマ/秒） */
const FRAME_60 = 16.7
/** これより遅ければ1段下げる（目安の何倍か） */
const SLOW = 1.3
/** これより速いコマが RAISE_FRAMES 続けば1段戻してみる（目安の何倍か） */
const FAST = 1.1
const RAISE_FRAMES = 45
/** 段階を変えた後、ならした時間が落ち着くまで判定しないコマの数 */
const SETTLE_FRAMES = 4
/** 下げた後、ならした時間がこの割合より縮まなければ、下げても効かなかったとみなす */
const MUST_GAIN = 0.85
/** 下げた後、効いたかを確かめるまでのコマの数 */
const PROBE_FRAMES = 2 * SETTLE_FRAMES
/**
 * 操作を始めてから、数えないコマの数。最初のコマの時間には、止まっている間の描画（光線で描く式は、止まっているときは
 * 回数の上限を上げて丁寧に描く）の時間が入るので、それで「とても遅い」とみなして画素密度を 2 段下げていた
 */
const SKIP_FIRST = 2
/**
 * keep で、止まっているときの光線の描き方の 1 コマ（画面に出す前に測ったもの）がこれより長ければ、動かし始めのコマから光線を軽くする（ms）。
 * 遅いコマを何枚か出してから軽くすると、回し始めるたびに 0.1 秒ほどのコマが続いて、カクッと止まって見える
 */
const RAY_START_MS = 8
/**
 * 光線を軽くしても遅い式を、動かしている間メッシュの面に替える条件（描画の監査 P2）: 今の段階で MESH_FRAMES コマ以上測り、
 * その遅い側（8 割の所）が、目安のこの倍を超える（およそ 30 コマ/秒に届かない）。平均や最小では、ときどき止まる式を見落とす
 */
const MESH_SLOW = 2
const MESH_FRAMES = 12
/** 画面の更新間隔を見積もるのに使う、直近のコマの数 */
const RECENT = 120

/**
 * 段階の一覧（上ほど質が高い）。
 * keep: 0: そのまま / 1: 光線で描く面だけ光線の回数を減らす（光線の面がある場面だけ）/
 * 2: それでも 30 コマ/秒に届かなければ、光線の面をメッシュの面で見せる（メッシュに面のある式だけ）。full: 段階 0 だけ。
 * light（前の自動）: 基準の画素密度を r として
 * 0: そのままの版・r / 1: 重い面の粗い版・r / 2: 粗い版・max(1, 0.75r) / 3: 粗い版・min(r, 1) /
 * 4〜7: 粗い版・min(r, 1) × (0.75, 0.55, 0.4, 0.3)。光線の面は、どの段階でも動かしている間は軽くする（前の動き）。
 * 粗い版（重い面だけを粗くする。Viewer が選ぶ）を画素密度より先にする: 粗くなるのは重い面だけで、画素密度は画面全体（軸・文字も）がぼやける。
 * 粗くする面が無い場面では粗い版の段階は意味がないので、同じ描き方になる段階はまとめる
 * （r ≤ 1 の端末では画素密度の 3 段が同じなど。そうしないと、下げても何も変わらない段階で時間を使う）
 */
export function stageList(base: number, hasLod: boolean, mode: MotionMode = 'light', hasRay = false, hasMesh = false): Stage[] {
  if (mode === 'full') return [{ lod: false, ratio: base, ray: false }]
  if (mode === 'keep') {
    const ray = { lod: false, ratio: base, ray: true }
    return [{ lod: false, ratio: base, ray: false }, ...(hasRay ? [ray] : []), ...(hasRay && hasMesh ? [{ ...ray, mesh: true }] : [])]
  }
  const low = Math.min(base, 1)
  const all: Stage[] = [
    { lod: false, ratio: base, ray: true },
    { lod: hasLod, ratio: base, ray: true },
    ...[Math.max(1, 0.75 * base), low, ...LOW_SCALES.map((s) => low * s)].map((r) => ({ lod: hasLod, ratio: Math.min(r, base), ray: true })),
  ]
  const list: Stage[] = []
  for (const s of all) {
    const prev = list[list.length - 1]
    if (!prev || prev.lod !== s.lod || prev.ratio !== s.ratio || prev.ray !== s.ray) list.push(s)
  }
  return list
}

/**
 * 粗い版の段階で、どの面を粗い版にするか。sizes は面ごとの三角形の数、hasLod は粗い版があるか。
 * 粗い版のある面を三角形の多い順に粗くし、細かいままの三角形の合計が KEEP_FULL_TRIANGLES 以下になったら止める
 */
export function pickLod(sizes: number[], hasLod: boolean[]): boolean[] {
  const pick = sizes.map(() => false)
  let full = sizes.reduce((a, b) => a + b, 0)
  const order = sizes.map((_, k) => k).filter((k) => hasLod[k]).sort((a, b) => sizes[b] - sizes[a])
  for (const k of order) {
    if (full <= KEEP_FULL_TRIANGLES) break
    pick[k] = true
    full -= sizes[k]
  }
  return pick
}

/**
 * 2D の脱出時間の図の、画素の中の点の数（F2）。止まっているときは 2 × 2 の 4 点の平均。動かしている間（視点・スライダー）は、
 * 今の段階が光線を軽くする段階（ray）のときだけ中心の 1 点（keep では遅いときだけ、light ではいつも、full では下げない）
 */
export function fractalSampleCount(moving: boolean, stage: Stage): number {
  return moving && stage.ray ? 1 : 4
}

export class MotionQuality {
  /** 今の段階（stages の番号） */
  level = 0
  /** 動かしている間の画質の設定 */
  mode: MotionMode = 'keep'
  private base = 1
  private hasLod = false
  private hasRay = false
  private hasMesh = false
  /** 今の段階になってからのコマの時間（メッシュに替えるかを、遅い側で決める） */
  private here: number[] = []
  private stages: Stage[] = [{ lod: false, ratio: 1, ray: false }]
  /** 光線の面の、止まっているときの描き方での 1 コマの時間（ms。分からなければ 0） */
  private rayMs = 0
  /** 操作の最中か（begin 〜 end） */
  private active = false
  /** 前の操作が終わったときの段階と、そのときの三角形の合計 */
  private saved = 0
  private savedTriangles = 0
  private triangles = 0
  /** ならした1コマの時間（0.8 / 0.2 の指数平均）と、段階を変えてから数えたコマの数 */
  private avg = 0
  private count = 0
  /** 速いコマが続いた数 */
  private fast = 0
  /** 直前に1段戻したところか / 戻したら遅くなったので、この操作の間はもう戻さない */
  private raised = false
  private raiseFailed = false
  /** 下げたところで、効いたかを確かめている間: 下げる前の段階と、そのときのならした時間 */
  private probe: { from: number; before: number } | null = null
  /** 下げても速くならなかったので、この操作の間はもう下げない */
  private lowerFailed = false
  /** 操作を始めてから、まだ数えないコマの数 */
  private skip = 0
  /** 直近のコマの時間（画面の更新間隔の見積もり用） */
  private recent: number[] = []

  /** 今の場面の段階の一覧（上ほど質が高い。?bench=1 の記録用） */
  get allStages(): readonly Stage[] {
    return this.stages
  }

  /** 今の段階の描き方 */
  get stage(): Stage {
    return this.stages[this.level]
  }

  /** 場面（基準の画素密度・三角形の合計・粗い版にする面があるか・光線で描く面があるか・それにメッシュの面もあるか）が変わったとき */
  setScene(base: number, triangles: number, hasLod: boolean, hasRay = false, hasMesh = false) {
    this.base = base
    this.hasLod = hasLod
    this.hasRay = hasRay
    this.hasMesh = hasMesh
    this.stages = stageList(base, hasLod, this.mode, hasRay, hasMesh)
    this.triangles = triangles
    this.level = Math.min(this.level, this.stages.length - 1)
    this.saved = Math.min(this.saved, this.stages.length - 1)
  }

  /** 光線の面の、止まっているときの描き方での 1 コマの時間（ms）を知らせる */
  setRayCost(ms: number) {
    this.rayMs = ms
  }

  /** 動かしている間の画質の設定を変える（前の操作で覚えた段階は捨てる） */
  setMode(mode: MotionMode) {
    this.mode = mode
    this.level = this.saved = 0
    this.setScene(this.base, this.triangles, this.hasLod, this.hasRay, this.hasMesh)
  }

  /**
   * 操作（視点の移動・スライダー・再生）を始める。前の操作が終わった段階から始める。
   * 三角形の合計が2倍以上変わっていたら（図形が差し替わった）、覚えた段階を1つ上げてから始める
   */
  begin() {
    if (this.active) return
    this.active = true
    let level = this.saved
    const [a, b] = [this.triangles, this.savedTriangles]
    if (b > 0 && (a >= 2 * b || 2 * a <= b)) level = Math.max(0, level - 1)
    if (this.mode === 'keep' && this.rayMs > RAY_START_MS) level = Math.max(level, 1)
    this.level = Math.min(level, this.stages.length - 1)
    this.avg = this.count = this.fast = 0
    this.here = []
    this.raised = this.lowerFailed = false
    // keep では、動かしている途中で丁寧な光線に戻さない（戻した所で遅いコマが出る。止まれば必ず丁寧に描き直す）
    this.raiseFailed = this.mode === 'keep'
    this.probe = null
    this.skip = SKIP_FIRST
  }

  /**
   * 覚えた段階を捨てる（式の表示・非表示、GPU の描き方の箱ができた・消えたとき）。
   * 三角形の数に表れない重さの変化（光線で描く式）では、begin の「三角形の合計が変わったら」の判定が効かないため。
   * 重い式を非表示にしても、下げた画素密度のまま次の操作が始まってぼやけていた
   */
  forget() {
    this.saved = 0
    this.savedTriangles = 0
    if (!this.active) this.level = 0
  }

  /** 操作を終える（今の段階を覚えておく） */
  end() {
    if (!this.active) return
    this.active = false
    this.saved = this.level
    this.savedTriangles = this.triangles
  }

  /**
   * 画面の更新間隔 T の見積もり: 直近のコマの時間の速いほうから 20% の中央値（6.9〜16.7 ms）。
   * 数えたコマが少ないうちは 16.7 ms
   */
  interval(): number {
    if (this.recent.length < 10) return FRAME_60
    const sorted = [...this.recent].sort((x, y) => x - y)
    const fastest = sorted.slice(0, Math.max(1, Math.round(sorted.length * 0.2)))
    return Math.min(FRAME_60, Math.max(6.9, fastest[Math.floor(fastest.length / 2)]))
  }

  /**
   * 操作の最中の1コマの時間 dt（ミリ秒）を数える。段階が変わったら true。
   * カメラが動いていないコマ（計算待ちで描いていないだけ）は、呼び出し側で数えない
   */
  frame(dt: number): boolean {
    if (!this.active) return false
    if (this.skip > 0) {
      this.skip--
      return false
    }
    this.recent.push(dt)
    if (this.recent.length > RECENT) this.recent.shift()
    this.here.push(dt)
    if (this.here.length > 4 * MESH_FRAMES) this.here.shift()
    this.avg = this.count === 0 ? dt : this.avg * 0.8 + dt * 0.2
    if (++this.count < SETTLE_FRAMES) return false
    const budget = Math.max(this.interval(), FRAME_60)
    const last = this.stages.length - 1
    // 下げた後: 速くならなかったら、元に戻して、この操作の間はもう下げない（劣化させても得が無い）
    if (this.probe) {
      if (this.count < PROBE_FRAMES) return false
      const { from, before } = this.probe
      this.probe = null
      if (this.avg > MUST_GAIN * before) {
        this.lowerFailed = true
        this.fast = 0
        return this.set(from)
      }
    }
    if (this.avg > SLOW * budget) {
      this.fast = 0
      if (this.raised) {
        // 戻した直後に遅くなったなら、戻したのが原因。元の段階に下げて、この操作の間はもう戻さない
        this.raised = false
        this.raiseFailed = true
        return this.set(Math.min(this.level + 1, last))
      }
      if (this.lowerFailed) return false
      // とても遅いときは、2段まとめて下げる
      const from = this.level
      let to = Math.min(this.level + (this.avg > 3 * budget ? 2 : 1), last)
      if (this.stages[to].mesh && !this.steadilySlow(budget)) to = Math.min(to - 1, from + 1)
      if (to <= from) return false
      const changed = this.set(to)
      if (changed) this.probe = { from, before: this.avg }
      return changed
    }
    if (this.avg < FAST * budget) {
      if (++this.fast < RAISE_FRAMES) return false
      this.fast = 0
      this.raised = false // 戻した後も速いままなら、戻して正解
      if (this.level > 0 && !this.raiseFailed) {
        this.raised = true
        return this.set(this.level - 1)
      }
      return false
    }
    this.fast = 0
    return false
  }

  /** 光線を軽くした段階で、遅い側のコマが 30 コマ/秒に届かないか */
  private steadilySlow(budget: number): boolean {
    if (!this.stage.ray || this.here.length < MESH_FRAMES) return false
    const sorted = [...this.here].sort((x, y) => x - y)
    return sorted[Math.floor(0.8 * (sorted.length - 1))] > MESH_SLOW * budget
  }

  private set(level: number): boolean {
    if (level === this.level) return false
    this.level = level
    this.count = 0
    this.here = []
    return true
  }
}
