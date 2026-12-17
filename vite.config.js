import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import vue from '@vitejs/plugin-vue';

export default defineConfig({
    plugins: [
        laravel({
            input: ['resources/sass/app.scss', 'resources/js/app.js'],
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        vue(),
    ],
    css: {
        preprocessorOptions: {
            scss: {
                // Bootstrap 5.3 still uses @import and global functions.
                quietDeps: true,
                silenceDeprecations: ['import', 'global-builtin', 'color-functions'],
            },
        },
    },
    resolve: {
        alias: [
            // Server-rendered pages put Vue templates in the DOM, which needs the runtime compiler.
            { find: /^vue$/, replacement: 'vue/dist/vue.esm-bundler.js' },
        ],
    },
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
