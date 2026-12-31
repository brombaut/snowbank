import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFileSync } from 'node:fs';

// Design tokens (docs/design/tokens.json) become CSS variables in <head>.
function tokens(): Plugin {
  const file = new URL('../docs/design/tokens.json', import.meta.url);
  return {
    name: 'snowbank-tokens',
    transformIndexHtml() {
      const t = JSON.parse(readFileSync(file, 'utf8'));
      const vars = [
        ...['color', 'spacing', 'radius', 'shadow'].flatMap((g) =>
          t[g].tokens.map((x: { name: string; value: string }) => `--${x.name}:${x.value}`),
        ),
        ...Object.entries(t.type.families).map(([k, v]) => `--font-${k}:${v}`),
      ];
      return [{ tag: 'style', children: `:root{${vars.join(';')}}`, injectTo: 'head-prepend' }];
    },
  };
}

export default defineConfig({
  plugins: [svelte(), tokens()],
  server: {
    fs: { allow: ['..'] },
    // The server only answers its own page, so requests say they come from it.
    proxy: { '/api': { target: 'http://127.0.0.1:4310', changeOrigin: true, headers: { origin: 'http://127.0.0.1:4310' } } },
  },
});
