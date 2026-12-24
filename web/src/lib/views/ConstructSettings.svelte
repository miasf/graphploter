<script lang="ts">
  // 点の計算の作図の ⚙ の項目（文書 33 の TS5）。計算エンジンの側は core/src/views/construct.rs
  // 使わない項目も薄く出しておく（入れても切っても、項目の位置が動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(item.view?.build === true)
</script>

{#snippet check(key: string, text: string, fallback: boolean, enabled: boolean)}
  <label class="check">
    <input
      type="checkbox"
      checked={item.view?.[key] === undefined ? fallback : item.view[key] === true}
      disabled={!enabled}
      onchange={(e) => onView({ [key]: e.currentTarget.checked === fallback ? undefined : !fallback })}
    />
    {text}
  </label>
{/snippet}

{@render check('build', '作図の途中（途中の点と補助線）', false, true)}
{@render check('buildtags', '点の札（M(A, B) など）', true, on)}
{@render check('buildfaint', 'うすい補助線（中線・延長・円）', true, on)}
