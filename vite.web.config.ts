import path from 'node:path';

import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite-plus';

/**
 * The browser-only build, for static hosts such as GitHub Pages. It serves the same pages as the server
 * build, but swaps Inertia for a layer that talks to the WebAssembly backend in the tab.
 * Build the backend first with `npm run build:wasm`.
 */
export default defineConfig({
    root: 'resources/web',
    // Relative, so the site works from any path, such as https://<user>.github.io/<repository>/.
    base: './',
    publicDir: false,
    resolve: {
        alias: {
            '@inertiajs/react': path.resolve(import.meta.dirname, 'resources/js/web/inertia.tsx'),
            '@': path.resolve(import.meta.dirname, 'resources/js'),
        },
    },
    plugins: [react(), tailwindcss()],
    build: {
        outDir: path.resolve(import.meta.dirname, 'dist'),
        emptyOutDir: true,
    },
    server: {
        fs: { allow: [import.meta.dirname] },
    },
});
