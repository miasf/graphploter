import { statSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, resolve } from 'node:path'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig, normalizePath, searchForWorkspaceRoot, type Plugin } from 'vite'

const require = createRequire(import.meta.url)
const mathliveDir = dirname(require.resolve('mathlive'))
const mathlive = normalizePath(resolve(mathliveDir, 'mathlive.mjs'))

function closedIntegralMetrics(): Plugin {
  return {
    name: 'graphploter-closed-integral-metrics',
    transform(code, id) {
      if (normalizePath(id.split('?')[0]) !== mathlive) return
      // 補った ∯ は ∬ と同じ寸法。MathLive の既定寸法だと行の上下や添字の位置が合わない。
      const lookup = 'const metrics = font_metrics_data_default[fontName][codepoint];'
      if (!code.includes(lookup)) this.error('MathLive の積分記号の寸法補正を見直してください')
      return code.replace(lookup, [
        'const fontMetrics = font_metrics_data_default[fontName];',
        '  const metrics = fontMetrics[codepoint] ?? (codepoint === 0x222f &&',
        '    (fontName === "Size1-Regular" || fontName === "Size2-Regular") ? fontMetrics[0x222c] : undefined);',
      ].join('\n'))
    },
  }
}

/** 計算エンジン（SIMD 版）の大きさ。読み込み中の「何 %」に使う（src/lib/engineLoad.ts）。まだ組み立てていなければ 0（% を出さない） */
const engineBytes = statSync(resolve(import.meta.dirname, 'src/wasm-core/graph_core_bg.wasm'), { throwIfNoEntry: false })?.size ?? 0

// https://vite.dev/config/
export default defineConfig({
  plugins: [closedIntegralMetrics(), svelte()],
  define: { __ENGINE_BYTES__: engineBytes },
  // 開発時と本番ビルドの両方で、同じ MathLive のモジュールに寸法補正を適用する。
  resolve: { alias: [{ find: /^mathlive$/, replacement: mathlive }] },
  optimizeDeps: { exclude: ['mathlive'] },
  // GitHub Pages では https://ユーザー名.github.io/graphploter/ に置かれるので、相対パスにしておく
  base: './',
  // Web Worker の中でも import を使えるようにする（WASM を読み込むため）
  worker: { format: 'es' },
  // git worktree では node_modules が本体へのリンクで、MathLive のフォントがこの外の場所になる。配信を許して 403 にしない
  server: { fs: { allow: [searchForWorkspaceRoot(process.cwd()), mathliveDir] } },
  // Three.js が大きいため、警告の基準を少し上げる
  build: { chunkSizeWarningLimit: 1000 },
})
