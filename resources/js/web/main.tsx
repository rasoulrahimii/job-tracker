import '../../css/app.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { expose } from './assistant';
import { boot } from './backend';
import { App, router, start } from './inertia';

const root = document.getElementById('app');

async function main(): Promise<void> {
    if (!root) {
        return;
    }

    try {
        await boot(() => router.reload());

        createRoot(root).render(
            <StrictMode>
                <App />
            </StrictMode>,
        );

        await start();

        expose(() => router.reload());
    } catch (error) {
        root.innerHTML = '';

        const notice = document.createElement('p');

        notice.className = 'mx-auto max-w-md px-6 py-24 text-center text-sm text-muted';
        notice.textContent =
            `The tracker could not start: ${error instanceof Error ? error.message : 'unknown error'} ` +
            'It needs a current browser with WebAssembly and IndexedDB, and it does not work in private windows of some browsers.';

        root.append(notice);
    }
}

void main();
