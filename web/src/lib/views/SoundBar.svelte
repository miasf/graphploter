<script lang="ts">
  // 音で聞く（文書 25 の FV9）: 1 変数の関数の行・数列の行の、式の下の欄。標本は ask('samples', '0,2,88201') でもらい、鳴らすのは ../sound.ts
  //
  // 位置を保つ（docs/ui-layout.md）: 欄は高さの決まった 1 行だけで、押しても・鳴っても・理由の文が出ても、高さも中のボタンの位置も変わらない。
  // 設定（聞き方・始まり・長さ・速さ・音量）と長い文は、ブラウザの一番上の層に重ねる札（popover）に出すので、下の行は動かない。
  // 札は PC では欄の右（グラフの上）、スマホでは画面の上の端（シート・数式キーボードと重ならない所）に置く
  import { onDestroy, tick, untrack } from 'svelte'
  import NumberInput from '../NumberInput.svelte'
  import {
    defaultSpeed, fingerprint, getVolume, type Playing, playSound, setVolume, SLOW, type SoundMode, soundSettings, type SoundState, speedKey,
  } from '../sound'
  import { isSequenceRow } from './features'
  import type { ViewPanelProps } from './panels'

  let { item, onView, ask, onCursor }: ViewPanelProps = $props()

  const kind = $derived(isSequenceRow(item) ? 'sequence' : 'function')
  const settings = $derived(soundSettings(item.view, kind))
  const sequence = $derived(kind === 'sequence')

  let sound = $state<SoundState>({ phase: 'stopped' })
  /** 止めた後も残しておく、最後の波の形と知らせ（式か設定を変えると消える） */
  let heard = $state<Extract<SoundState, { phase: 'playing' }> | null>(null)
  /** 今の所（秒） */
  let at = $state(0)
  let playing: Playing | null = null
  /** 鳴らし始めの値（式・スライダーが変わったかを見る） */
  let print: Promise<string> | null = null
  /** 自分で止めたときの理由 */
  let why = $state('')
  let frame = 0

  const active = $derived(sound.phase === 'computing' || sound.phase === 'playing')

  function follow() {
    at = playing?.position() ?? 0
    // 時間と周波数の図の上の縦線（文書 30 の DF8）。数列は、鳴っている項の番号
    const on = sound.phase === 'playing' && at < sound.seconds
    const steps = settings.speed * at
    onCursor?.(on ? (playing?.begin ?? 0) + (sequence ? Math.floor(steps) : steps) : null)
    frame = sound.phase === 'playing' ? requestAnimationFrame(follow) : 0
  }

  function toggle() {
    if (active) {
      playing?.stop()
      return
    }
    why = ''
    heard = null
    at = 0
    playing = playSound(ask, settings, (s) => {
      sound = s
      if (s.phase === 'playing') {
        heard = s
        cancelAnimationFrame(frame)
        frame = requestAnimationFrame(follow)
      } else if (s.phase !== 'computing') onCursor?.(null)
    })
    print = fingerprint(ask, settings)
  }

  function stop(reason: string) {
    if (playing && !playing.stopped) {
      playing.stop()
      why = reason
    }
  }

  // 式か音の設定を書き換えたら止めて、前の波の形も消す
  const shape = $derived(JSON.stringify([item.latex, settings]))
  let before = untrack(() => shape)
  $effect(() => {
    if (shape === before) return
    before = shape
    untrack(() => {
      why = ''
      stop('式か設定が変わったので止めました')
      heard = null
      if (sound.phase === 'failed') sound = { phase: 'stopped' }
    })
  })

  // 計算し直されたら（スライダー・ほかの行の定義・表示範囲）、値が変わったときだけ止める。拡大・移動では止めない
  let used = untrack(() => item.usedParams)
  $effect(() => {
    void item.info
    const now = item.usedParams
    if (now === used) return
    used = now
    untrack(() => {
      const [p, old, s] = [playing, print, settings]
      if (!p || p.stopped || !old) return
      void Promise.all([old, fingerprint(ask, s)]).then(([a, b]) => {
        if (a !== b && playing === p) stop('値が変わったので止めました')
      })
    })
  })

  onDestroy(() => {
    cancelAnimationFrame(frame)
    playing?.stop()
    onCursor?.(null)
  })

  const num = (v: number) => String(Number(v.toPrecision(6))).replace('-', '−')
  const sec = (v: number) => (v >= 60 ? `${Math.floor(v / 60)}:${String(Math.floor(v % 60)).padStart(2, '0')}` : v.toFixed(1))

  /** 欄の文: 理由 → 進み具合 → 時刻 → これから鳴らす範囲 */
  const idle = $derived.by(() => {
    const { from, seconds, speed } = settings
    const name = settings.mode === 'wave' ? '波として' : '高さとして'
    if (sequence) return `${name} ${num(seconds)} 秒（1 秒に ${num(speed)} 項）`
    return `${name} ${num(seconds)} 秒（x = ${num(from ?? 0)}〜${num((from ?? 0) + speed * seconds)}）`
  })
  const text = $derived(
    sound.phase === 'failed'
      ? sound.message
      : sound.phase === 'computing'
        ? `計算中 ${Math.floor(sound.done * 100)} %`
        : sound.phase === 'playing'
          ? `${sec(Math.min(at, sound.seconds))} / ${sec(sound.seconds)} 秒`
          : why || idle,
  )
  const failed = $derived(sound.phase === 'failed')
  const notes = $derived(sound.phase === 'failed' ? [sound.message] : (heard?.notes ?? []))
  /** 聞こえないかもしれないときは、欄にも出す */
  const hint = $derived(!failed && !why && sound.phase !== 'computing' ? (heard?.notes.find((n) => n.startsWith(SLOW)) ?? '') : '')

  const outline = $derived.by(() => {
    const cols = heard?.outline ?? []
    return cols.map((c, k) => (c ? `M${k + 0.5} ${(16 - 13 * c[1] - 0.4).toFixed(1)}V${(16 - 13 * c[0] + 0.4).toFixed(1)}` : '')).join('')
  })

  // ---- 設定の札 ----
  let bar: HTMLElement
  let more: HTMLButtonElement
  let card: HTMLElement
  let open = $state(false)
  let volume = $state(getVolume())

  function place() {
    const row = bar.getBoundingClientRect()
    const { offsetWidth: w, offsetHeight: h } = card
    const narrow = row.right + 8 + w > window.innerWidth
    card.style.left = `${narrow ? Math.max(8, (window.innerWidth - w) / 2) : row.right + 8}px`
    card.style.top = `${narrow ? 8 : Math.max(8, Math.min(row.top, window.innerHeight - h - 8))}px`
  }
  async function toggleCard() {
    if (open) {
      card.hidePopover()
      return
    }
    volume = getVolume()
    // 中身を作って大きさが決まってから、置く所を決めて出す
    open = true
    await tick()
    card.showPopover()
    place()
  }
  function closeCard() {
    card.hidePopover()
    more.focus()
  }
  /** 札の外（数式キーボードは除く）を押したら閉じる */
  function outside(e: PointerEvent) {
    const t = e.target as Node
    if (open && !card.contains(t) && !bar.contains(t) && !document.getElementById('math-keyboard')?.contains(t)) card.hidePopover()
  }

  const setMode = (mode: SoundMode) => onView({ soundMode: mode === (sequence ? 'pitch' : 'wave') ? undefined : mode })
  const key = $derived(speedKey(kind, settings.mode))
  const put = (k: string, v: number, initial: number | undefined) => onView({ [k]: v === initial ? undefined : v })
</script>

<svelte:document onpointerdowncapture={outside} />
<svelte:window onresize={() => open && place()} />

<div class="sound-bar" bind:this={bar} role="group" aria-label="音で聞く">
  <button type="button" class="play" class:active aria-label={active ? '音を止める' : '音で聞く'} title={active ? '音を止める' : '音で聞く'} onclick={toggle}>
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      {#if active}<rect x="3" y="3" width="10" height="10" />{:else}<path d="M4 2.5v11l9-5.5z" />{/if}
    </svg>
    <span>{active ? '止める' : '聞く'}</span>
  </button>
  <div class="strip" title={hint || text}>
    <svg class="wave" viewBox="0 0 120 32" preserveAspectRatio="none" aria-hidden="true">
      <path d={outline} />
      {#if sound.phase === 'playing'}
        {@const x = 120 * Math.min(1, at / sound.seconds)}
        <line x1={x} x2={x} y1="0" y2="32" />
      {/if}
    </svg>
    <span class="text" class:failed class:over={outline !== '' && !hint && !failed}>{hint || text}</span>
    <span class="live" aria-live="polite">{failed ? text : hint || why}</span>
  </div>
  <button type="button" class="more" bind:this={more} aria-label="音の設定" title="音の設定（聞き方・長さ・音量）" aria-expanded={open} onclick={toggleCard}>…</button>
</div>

<!-- 開く・閉じるは自分で決める（manual）: 数式キーボードを押したときに閉じないように -->
<div
  class="sound-card"
  popover="manual"
  bind:this={card}
  role="dialog"
  aria-label="音の設定"
  tabindex="-1"
  ontoggle={(e) => (open = e.newState === 'open')}
  onkeydown={(e) => {
    if (e.key === 'Escape') closeCard()
  }}
>
  {#if open}
    <div class="head">
      <strong>音で聞く</strong>
      <button type="button" class="close" aria-label="音の設定を閉じる" onclick={closeCard}>✕</button>
    </div>
    <div class="modes" role="group" aria-label="聞き方">
      <button type="button" aria-pressed={settings.mode === 'wave'} title="値をそのまま波の形にする" onclick={() => setMode('wave')}>波として</button>
      <button type="button" aria-pressed={settings.mode === 'pitch'} title="値が大きいほど高い音にする" onclick={() => setMode('pitch')}>高さとして</button>
    </div>
    <div class="line">
      <span>{sequence ? '始まりの番号' : '始まりの x'}</span>
      <NumberInput value={settings.from ?? 0} label={sequence ? '始まりの番号' : '始まりの x'} onChange={(v) => put('soundFrom', v, 0)} />
    </div>
    <div class="line">
      <span>長さ（秒）</span>
      <NumberInput value={settings.seconds} label="音の長さ（秒）" onChange={(v) => put('soundSeconds', v, 2)} />
    </div>
    <div class="line">
      <span>1 秒に進む{sequence ? '項の数' : ' x'}</span>
      {#key key}
        <NumberInput value={settings.speed} label={sequence ? '1 秒に進む項の数' : '1 秒に進む x'} onChange={(v) => put(key, v, defaultSpeed(kind, settings.mode))} />
      {/key}
    </div>
    <label class="line">
      <span>音量</span>
      <input
        type="range"
        min="0"
        max="1"
        step="0.01"
        value={volume}
        oninput={(e) => {
          volume = Number(e.currentTarget.value)
          setVolume(volume)
        }}
      />
    </label>
    <!-- 文が出ても札の大きさが変わらないように、いつも同じ高さ -->
    <div class="notes" class:failed>
      {#each notes as n (n)}<p>{n}</p>{:else}<p class="muted">{settings.mode === 'wave' ? '値の揺れがそのまま空気の揺れになります。1 秒に 20〜20,000 回の揺れが聞こえます' : '値の小さい所を低い音、大きい所を高い音にします'}</p>{/each}
    </div>
  {/if}
</div>

<style>
  .sound-bar {
    display: flex;
    align-items: stretch;
    gap: 6px;
    min-height: 32px;
    margin: 2px 0;
  }
  button {
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font: 12px/1 var(--sans);
    cursor: pointer;
  }
  button:hover {
    background: var(--hover);
  }
  .play {
    flex: 0 0 72px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 0;
  }
  .play svg {
    fill: currentColor;
  }
  .play.active,
  .modes button[aria-pressed='true'],
  .more[aria-expanded='true'] {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .more {
    flex: 0 0 32px;
    padding: 0;
  }
  .strip {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
    border-radius: 6px;
    background: var(--gutter);
  }
  .wave {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .wave path {
    stroke: var(--accent);
    stroke-opacity: 0.35;
    stroke-width: 1;
  }
  .wave line {
    stroke: var(--error);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
  }
  .text {
    position: absolute;
    inset: 0 6px;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    align-content: center;
    overflow: hidden;
    font: 11px/15px var(--sans);
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .text.over {
    inset: auto 4px 1px auto;
    padding: 0 3px;
    border-radius: 4px;
    background: var(--gutter);
  }
  .failed {
    color: var(--error);
  }
  .live {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .sound-card {
    position: fixed;
    inset: auto;
    margin: 0;
    width: min(300px, calc(100vw - 16px));
    max-height: calc(100dvh - 16px);
    overflow: auto;
    padding: 10px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 6px 24px rgb(0 0 0 / 0.22);
    font: 13px/1.5 var(--sans);
  }
  .head,
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 34px;
  }
  .close {
    width: 32px;
    height: 32px;
    border: none;
  }
  .modes {
    display: flex;
    gap: 6px;
    margin: 4px 0;
  }
  .modes button {
    flex: 1;
    height: 34px;
  }
  .line > :global(:last-child) {
    flex: 0 0 140px;
    min-width: 0;
  }
  .line input {
    width: 140px;
    accent-color: var(--accent);
  }
  .notes {
    height: 86px;
    margin-top: 6px;
    overflow: auto;
    font-size: 12px;
  }
  .notes p {
    margin: 0 0 4px;
  }
  .muted {
    color: var(--muted);
  }
</style>
