<script lang="ts">
  // 値の色の帯（1 行）。色で値を表す図は、どれもこれを使う（計算は valueScale.ts）。
  // 高さはいつも同じ。値の範囲がまだ無い間も場所を取っておく（後から出ると、下の行がずれる。docs/ui-layout.md）
  import { readText, scaleAt, scaleGradient, scaleLabels, scaleMarks, type ValueScale } from './valueScale'

  interface Props {
    /** 色が表すもの（w・f など。無ければ出さない） */
    name?: string
    /** 目盛り（まだ決まっていなければ null） */
    scale: ValueScale | null
    /** 今読んでいる値（押した点）。帯のその場所に印と数を出す */
    at?: number | null
  }
  let { name, scale, at = null }: Props = $props()
  let width = $state(280)
  const labels = $derived(scale ? scaleLabels(scale, width) : [])
  const marks = $derived(scale ? scaleMarks(scale) : [])
  const spot = $derived(scale && at !== null && Number.isFinite(at) ? scaleAt(scale, at) : null)
  const spotText = $derived(at !== null ? readText(at) : '')
  /** 印の数字が帯からはみ出さない位置（px） */
  const spotX = $derived.by(() => {
    const w = 3.2 * spotText.length + 5
    return spot === null ? 0 : Math.min(width - w, Math.max(w, spot * width))
  })
  const shells = $derived(scale?.shells?.map((v) => ({ v, at: scaleAt(scale, v) })) ?? [])
  const say = $derived(scale ? `${name ? `${name} の` : ''}値の色: ${readText(scale.range[0])} 〜 ${readText(scale.range[1])}${scale.shells?.length ? `。殻の値は ${scale.shells.map(readText).join('・')}` : ''}` : '値の色')
</script>

<div class="value-bar" role="img" aria-label={spot === null ? say : `${say}（押した点は ${spotText}）`} title={say}>
  {#if name}<i class="name">{name}</i>{/if}
  <div class="bar" bind:clientWidth={width} style:background={scale ? scaleGradient(scale) : undefined}>
    {#each marks as m (m.value)}<span class="tick" style:left="{100 * m.at}%"></span>{/each}
    {#each labels as l (l.value)}<span class="num" class:dark={l.dark} style:left="{100 * l.at}%">{l.text}</span>{/each}
    {#each shells as s (s.v)}<span class="shell" style:left="{100 * s.at}%"></span>{/each}
    {#if spot !== null}
      <span class="spot" style:left="{100 * spot}%"></span>
      <span class="read" style:left="{spotX}px">{spotText}</span>
    {/if}
  </div>
</div>

<style>
  .value-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 18px;
    margin: 4px 0 0;
    font-size: 11px;
    line-height: 16px;
    font-variant-numeric: tabular-nums;
  }
  .name {
    flex: 0 0 auto;
    font-size: 13px;
  }
  .bar {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    height: 16px;
    border-radius: 4px;
    background: var(--border);
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .bar span {
    position: absolute;
    transform: translateX(-50%);
    white-space: nowrap;
  }
  /* 目盛りの線は、数字にかからないよう上下の縁だけ */
  .tick {
    top: 0;
    width: 1px;
    height: 100%;
    background: linear-gradient(to bottom, rgb(0 0 0 / 0.55) 3px, transparent 3px, transparent 13px, rgb(0 0 0 / 0.55) 13px);
  }
  /* 透かしの殻の値: 帯の下の縁の三角 */
  .shell {
    bottom: -3px;
    width: 8px;
    height: 6px;
    background: var(--text);
    clip-path: polygon(50% 0, 100% 100%, 0 100%);
  }
  .num {
    color: #fff;
  }
  .num.dark {
    color: #111;
  }
  .spot {
    top: -2px;
    width: 3px;
    height: 20px;
    background: #111;
    border-radius: 2px;
    box-shadow: 0 0 0 1px #fff;
  }
  .read {
    padding: 0 5px;
    border-radius: 4px;
    background: #111;
    color: #fff;
    box-shadow: 0 0 0 1px #fff;
  }
</style>
