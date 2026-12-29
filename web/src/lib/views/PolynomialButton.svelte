<script lang="ts">
  // 多項式の項と根を見るボタン 1 つ（項を矢印でつなぐ・重根をもつ所・最大の項の線）。どの行に出すかは polynomialRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import type { PlotItem } from '../types'
  import { POLYNOMIAL_NAMES, polynomialOn, polynomialToggled, type PolynomialPicture } from './polynomialRow'
  import type { ViewValue } from './panels'

  let { item, picture, onView }: { item: PlotItem; picture: PolynomialPicture; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(polynomialOn(item, picture))
  const names = $derived(POLYNOMIAL_NAMES[picture])
</script>

<!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
<button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView(polynomialToggled(item, picture))} title={on ? '重ねた図を消します' : names.title}>{on ? names.off : names.on}</button>

<style>
  button {
    display: block;
    min-width: 12em;
    margin: 6px 0 0;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  .on {
    background: #2d70b3;
    color: #fff;
  }
</style>
