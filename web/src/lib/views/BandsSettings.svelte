<script lang="ts">
  // ばらつく曲線 y = f(x, X) の ⚙「分位の帯」（文書 30 の DF2）: x ごとの分位の帯と中央値、ほかの標本の曲線。
  // 鍵と既定の値は core/src/views/bands.rs と同じ。スイッチを入れると増える欄は、スイッチの下に置く
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.bands === true)
  const number = (key: string, fallback: number) => Number(item.view?.[key] ?? fallback)
  const set = (key: string, fallback: number) => (v: number) => onView({ [key]: v === fallback ? undefined : v })
  const paths = (v: number) => set('bandsPaths', 4)(Math.max(0, Math.floor(v)))
</script>

<div class="bands" role="group" aria-label="分位の帯">
  <label class="check">
    <input type="checkbox" checked={on} onchange={(e) => onView({ bands: e.currentTarget.checked || undefined })} />
    分位の帯（x ごとの値の範囲と中央値）
  </label>
  {#if on}
    <div class="ends">
      <span class="label">割合（%）</span>
      <NumberInput label="帯の下の割合" value={number('bandsFrom', 5)} onChange={set('bandsFrom', 5)} {...field('view.bandsFrom')} />
      <span>〜</span>
      <NumberInput label="帯の上の割合" value={number('bandsTo', 95)} onChange={set('bandsTo', 95)} {...field('view.bandsTo')} />
    </div>
    <div class="ends">
      <span class="label">ほかの標本の曲線（本）</span>
      <NumberInput label="ほかの標本の曲線の本数" value={number('bandsPaths', 4)} onChange={paths} />
    </div>
    <p class="hint">帯は 1 点ごとの範囲です。1 本の曲線が丸ごと帯に入る確率ではありません。</p>
  {/if}
</div>

<style>
  .bands {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .ends {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    font-size: 13px;
  }
</style>
