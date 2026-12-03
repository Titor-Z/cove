import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';

// 构建配置。
// 产物文件名固定为 app.js / app.css，因为 Rust 端用 rust-embed 内嵌，
// 文件名带 hash 会迫使每次前端改动都同步修改后端源码。
export default defineConfig({
  plugins: [svelte(), tailwindcss()],
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
    assetsInlineLimit: 0,
    rollupOptions: {
      output: {
        entryFileNames: 'assets/app.js',
        chunkFileNames: 'assets/[name].js',
        assetFileNames: 'assets/[name][extname]',
      },
    },
  },
  server: {
    port: 5173,
    proxy: {
      // 开发时把接口与 Git 请求转发到 Rust 服务。
      '/api': 'http://127.0.0.1:3000',
    },
  },
});
