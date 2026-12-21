/**
 * The tracker's backend: Rust compiled to WebAssembly, running in this tab.
 * Messages go in and out as JSON text written into the module's memory.
 */

import type { Changes } from './storage';
import { hasChanges, keep, read, write } from './storage';
import wasmUrl from './tracker.wasm?url';

interface Exports {
    memory: WebAssembly.Memory;
    jt_alloc(length: number): number;
    jt_free(pointer: number, length: number): void;
    jt_call(pointer: number, length: number): bigint;
}

export type Answer =
    | { kind: 'page'; component: string; title: string; url: string; props: Record<string, unknown> }
    | { kind: 'redirect'; to: string | null }
    | { kind: 'invalid'; errors: Record<string, string> }
    | { kind: 'download'; filename: string; mime: string; content: string }
    | { kind: 'not_found' };

export type Response = Answer & { toast: string | null; changes: Changes };

export interface Message {
    method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
    url: string;
    data?: unknown;
}

let exports: Exports | null = null;
const channel = typeof BroadcastChannel === 'undefined' ? null : new BroadcastChannel('job-tracker');
const encoder = new TextEncoder();
const decoder = new TextDecoder();

function call(message: unknown): Record<string, unknown> {
    if (!exports) {
        throw new Error('The tracker has not finished loading.');
    }

    const input = encoder.encode(JSON.stringify(message));
    const pointer = exports.jt_alloc(input.length);

    new Uint8Array(exports.memory.buffer, pointer, input.length).set(input);

    const packed = exports.jt_call(pointer, input.length);

    exports.jt_free(pointer, input.length);

    const answerPointer = Number(packed >> 32n);
    const answerLength = Number(packed & 0xffffffffn);
    const text = decoder.decode(new Uint8Array(exports.memory.buffer, answerPointer, answerLength));

    exports.jt_free(answerPointer, answerLength);

    return JSON.parse(text) as Record<string, unknown>;
}

async function instantiate(): Promise<WebAssembly.Instance> {
    try {
        return (await WebAssembly.instantiateStreaming(fetch(wasmUrl), {})).instance;
    } catch {
        // Some static hosts don't label .wasm files as WebAssembly, which streaming insists on...
        const bytes = await (await fetch(wasmUrl)).arrayBuffer();

        return (await WebAssembly.instantiate(bytes, {})).instance;
    }
}

async function load(): Promise<void> {
    const snapshot = await read();
    const answer = call({ op: 'load', data: snapshot.data, counters: snapshot.counters });

    if (answer.kind !== 'loaded') {
        throw new Error(
            `The saved data could not be read: ${typeof answer.message === 'string' ? answer.message : 'unknown error'}`,
        );
    }
}

/** Start the backend and hand it whatever this browser has stored. */
export async function boot(onChangedElsewhere: () => void): Promise<void> {
    exports = (await instantiate()).exports as unknown as Exports;

    await load();
    void keep();

    // Another tab changed the data: take its version rather than overwrite it with ours...
    channel?.addEventListener('message', () => {
        void load().then(onChangedElsewhere);
    });
}

function today(): string {
    const now = new Date();
    const pad = (value: number) => String(value).padStart(2, '0');

    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

export interface ToolDefinition {
    name: string;
    title?: string;
    description: string;
    inputSchema: Record<string, unknown>;
}

export interface ToolAnswer {
    ok: boolean;
    /** What the tool found or did, or a message saying why it could not. */
    result: unknown;
    /** Whether anything was saved, so the page on screen may be out of date. */
    changed: boolean;
}

/** The tools an assistant can use, described the way the server's MCP server describes them. */
export function describeTools(): { instructions: string; tools: ToolDefinition[] } {
    const answer = call({ op: 'tools' });

    return {
        instructions: typeof answer.instructions === 'string' ? answer.instructions : '',
        tools: (answer.tools ?? []) as ToolDefinition[],
    };
}

export async function tool(name: string, args: unknown): Promise<ToolAnswer> {
    const answer = call({
        op: 'tool',
        name,
        arguments: args ?? {},
        base: `${window.location.origin}${window.location.pathname}#`,
        today: today(),
        now: new Date().toISOString(),
    });

    if (answer.kind === 'error') {
        return { ok: false, result: String(answer.message), changed: false };
    }

    let changed = false;

    for (const changes of (answer.changes ?? []) as Changes[]) {
        if (hasChanges(changes)) {
            await write(changes);
            changed = true;
        }
    }

    if (changed) {
        channel?.postMessage('changed');
    }

    return { ok: answer.ok === true, result: answer.result, changed };
}

export async function request(message: Message): Promise<Response> {
    const answer = call({ op: 'request', ...message, today: today(), now: new Date().toISOString() });

    if (answer.kind === 'error') {
        throw new Error(String(answer.message));
    }

    const response = answer as unknown as Response;

    if (hasChanges(response.changes)) {
        await write(response.changes);
        channel?.postMessage('changed');
    }

    return response;
}
