import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  // Relative base so the build works from any subpath (GitHub Pages, a folder, a file://).
  base: './',
  build: { target: 'es2022' },
});
