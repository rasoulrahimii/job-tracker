/**
 * A stand-in for `@inertiajs/react` in the browser-only build.
 *
 * The pages are written against Inertia: they navigate with `router` and `<Link>`, submit with `useForm`, and
 * read shared data with `usePage`. On the server those calls become HTTP requests. Here they become calls to
 * the WebAssembly backend running in this tab, so the same pages work with no server at all.
 */

import type { AnchorHTMLAttributes, ComponentType, MouseEvent, ReactNode } from 'react';
import { useCallback, useRef, useState, useSyncExternalStore } from 'react';

import ErrorPage from '../pages/Error';
import type { Message, Response } from './backend';
import { request } from './backend';
import { pack, separate } from './files';
import { readFile, readFiles } from './storage';

type Method = Message['method'];
type Errors = Record<string, string>;

interface VisitOptions {
    replace?: boolean;
    preserveState?: boolean;
    preserveScroll?: boolean;
    forceFormData?: boolean;
    onSuccess?: () => void;
    onError?: (errors: Errors) => void;
    onFinish?: () => void;
}

type PageComponent = ComponentType<Record<string, unknown>> & { layout?: (page: ReactNode) => ReactNode };

interface PageState {
    component: PageComponent;
    props: Record<string, unknown>;
    url: string;
    flash: Record<string, unknown>;
    /** Changes whenever the page should start from scratch rather than keep its local state. */
    mount: number;
}

const modules = import.meta.glob<{ default: PageComponent }>(['../pages/**/*.tsx', '!../pages/Error.tsx']);
/** Set while reloading for a page file that would not load, so that a second failure is reported instead. */
const RELOADED = 'job-tracker:reloaded';
const listeners = new Set<() => void>();
let state: PageState | null = null;

function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

function publish(next: PageState): void {
    state = next;
    listeners.forEach((listener) => listener());
}

/**
 * A release replaces every page file, so a tab holding the previous `index.html` asks for files that are gone.
 * Loading the site again at the same address gets the new ones.
 */
async function resolve(name: string, url: string): Promise<PageComponent> {
    // Part of the main bundle, so that a failure can still be shown when no other file loads.
    if (name === 'Error') {
        return ErrorPage as unknown as PageComponent;
    }

    const load = modules[`../pages/${name}.tsx`];

    if (!load) {
        throw new Error(`There is no page called ${name}.`);
    }

    try {
        const page = await load();

        window.sessionStorage.removeItem(RELOADED);

        return page.default;
    } catch (error) {
        if (window.sessionStorage.getItem(RELOADED)) {
            throw error;
        }

        window.sessionStorage.setItem(RELOADED, 'yes');
        window.history.replaceState(null, '', `#${url}`);
        window.location.reload();

        return new Promise<never>(() => {});
    }
}

/** Where the address bar says we are. The app lives behind the `#` so it works from any static host. */
function location(): string {
    const hash = window.location.hash.replace(/^#/, '');

    return hash.startsWith('/') ? hash : '/';
}

function withQuery(url: string, data: unknown): string {
    if (!data || typeof data !== 'object') {
        return url;
    }

    const query = new URLSearchParams();

    for (const [key, value] of Object.entries(data as Record<string, unknown>)) {
        if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
            if (value !== '') {
                query.set(key, String(value));
            }
        }
    }

    const text = query.toString();

    return text ? `${url}${url.includes('?') ? '&' : '?'}${text}` : url;
}

/** Files can't cross into WebAssembly as objects, so they travel as their name and text. */
async function serialize(data: unknown): Promise<unknown> {
    if (data instanceof File) {
        try {
            const content = new TextDecoder('utf-8', { fatal: true }).decode(await data.arrayBuffer());

            return { name: data.name, content };
        } catch {
            return { name: data.name, unreadable: true };
        }
    }

    if (Array.isArray(data)) {
        return Promise.all(data.map(serialize));
    }

    if (data && typeof data === 'object') {
        const entries = await Promise.all(
            Object.entries(data as Record<string, unknown>).map(async ([key, value]) => [key, await serialize(value)]),
        );

        return Object.fromEntries(entries) as Record<string, unknown>;
    }

    return data;
}

function download(filename: string, content: Blob): void {
    const link = document.createElement('a');

    link.href = URL.createObjectURL(content);
    link.download = filename;
    document.body.append(link);
    link.click();
    link.remove();
    window.setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

/** Show an attached file in a new tab, or save it. */
async function handOver(id: number, filename: string, mime: string, open: boolean): Promise<void> {
    const stored = await readFile(id);

    if (!stored) {
        throw new Error('This file is no longer in the browser’s storage.');
    }

    // The type comes from the backend, which only names ones that cannot run scripts here...
    const file = new Blob([stored], { type: mime });

    // The address stays valid until this tab closes, so that the other one can be reloaded...
    if (!open || !window.open(URL.createObjectURL(file))) {
        download(filename, file);
    }
}

async function show(
    component: string,
    props: Record<string, unknown>,
    url: string,
    toast: string | null,
    fresh: boolean,
): Promise<void> {
    publish({
        component: await resolve(component, url),
        props,
        url,
        flash: toast ? { toast } : {},
        mount: (state?.mount ?? 0) + (fresh ? 1 : 0),
    });
}

interface Visit extends VisitOptions {
    /** The address bar already shows this URL (back, forward, or the first load). */
    fromHistory?: boolean;
}

async function visit(method: Method, target: string, data: unknown, options: Visit = {}): Promise<void> {
    const [path, fragment] = target.split('#');
    const url = method === 'GET' ? withQuery(path, data) : path;
    const preserveState = options.preserveState ?? method !== 'GET';

    try {
        const { data: described, sent } = await separate(method, url, method === 'GET' ? null : data);
        let response: Response = await request({ method, url, data: await serialize(described) }, sent);
        let toast = response.toast;

        if (response.kind === 'invalid') {
            options.onError?.(response.errors);

            return;
        }

        if (response.kind === 'download') {
            const content = path === '/backup' ? await pack(response.content, await readFiles()) : response.content;

            download(response.filename, new Blob([content], { type: `${response.mime};charset=utf-8` }));
            options.onSuccess?.();

            return;
        }

        if (response.kind === 'file') {
            await handOver(response.id, response.filename, response.mime, response.open);
            options.onSuccess?.();

            return;
        }

        for (let hops = 0; response.kind === 'redirect' && hops < 5; hops += 1) {
            response = await request({ method: 'GET', url: response.to ?? state?.url ?? '/' });
            toast ??= response.toast;
        }

        if (response.kind === 'page') {
            const samePage = response.url === state?.url;

            await show(response.component, response.props, response.url, toast, !preserveState);

            document.title = `${response.title} · ${typeof response.props.name === 'string' ? response.props.name : 'Job Tracker'}`;

            if (!options.fromHistory && window.location.hash !== `#${response.url}`) {
                window.history[options.replace || samePage ? 'replaceState' : 'pushState'](
                    null,
                    '',
                    `#${response.url}`,
                );
            }

            if (fragment) {
                window.requestAnimationFrame(() => document.getElementById(fragment)?.scrollIntoView());
            } else if (!options.preserveScroll && !options.fromHistory) {
                window.scrollTo(0, 0);
            }
        } else {
            await show('Error', { error: { status: 404, message: 'This page does not exist.' } }, url, null, true);

            document.title = 'Page not found · Job Tracker';
        }

        options.onSuccess?.();
    } catch (error) {
        const message = error instanceof Error ? error.message : 'Something went wrong.';

        await show(
            'Error',
            { error: { status: 500, message: `${message} Reload the page to continue.` } },
            url,
            null,
            true,
        );
    } finally {
        options.onFinish?.();
    }
}

export const router = {
    visit: (url: string, options?: VisitOptions) => void visit('GET', url, null, options),
    get: (url: string, data?: unknown, options?: VisitOptions) => void visit('GET', url, data, options),
    post: (url: string, data?: unknown, options?: VisitOptions) => void visit('POST', url, data, options),
    put: (url: string, data?: unknown, options?: VisitOptions) => void visit('PUT', url, data, options),
    patch: (url: string, data?: unknown, options?: VisitOptions) => void visit('PATCH', url, data, options),
    delete: (url: string, options?: VisitOptions) => void visit('DELETE', url, null, options),
    reload: (options?: VisitOptions) =>
        void visit('GET', state?.url ?? location(), null, { preserveState: true, preserveScroll: true, ...options }),
};

export function usePage<Shared = Record<string, unknown>>(): {
    props: Shared;
    url: string;
    flash: Record<string, unknown>;
} {
    const page = useSyncExternalStore(subscribe, () => state);

    return { props: (page?.props ?? {}) as Shared, url: page?.url ?? '/', flash: page?.flash ?? {} };
}

interface LinkProps extends Omit<AnchorHTMLAttributes<HTMLAnchorElement>, 'href'> {
    href: string;
    replace?: boolean;
    preserveState?: boolean;
    preserveScroll?: boolean;
}

export function Link({ href, onClick, replace, preserveState, preserveScroll, children, ...rest }: LinkProps) {
    function follow(event: MouseEvent<HTMLAnchorElement>) {
        onClick?.(event);

        // Leave new-tab and new-window clicks to the browser: the `#` address opens on its own...
        if (
            event.defaultPrevented ||
            event.button !== 0 ||
            event.metaKey ||
            event.ctrlKey ||
            event.shiftKey ||
            event.altKey
        ) {
            return;
        }

        event.preventDefault();
        router.visit(href, { replace, preserveState, preserveScroll });
    }

    return (
        <a href={`#${href}`} onClick={follow} {...rest}>
            {children}
        </a>
    );
}

type FormErrors<T> = Partial<Record<keyof T, string>>;

export function useForm<T extends Record<string, unknown>>(initial: T) {
    const defaults = useRef(initial);
    const transformer = useRef<(data: T) => unknown>((data) => data);
    const [data, setValues] = useState<T>(initial);
    const [errors, setErrors] = useState<FormErrors<T>>({});
    const [processing, setProcessing] = useState(false);
    const latest = useRef(data);

    latest.current = data;

    const setData = useCallback((key: keyof T | Partial<T> | ((current: T) => T), value?: unknown) => {
        setValues((current) => {
            if (typeof key === 'function') {
                return key(current);
            }

            if (typeof key === 'object') {
                return { ...current, ...key };
            }

            return { ...current, [key]: value };
        });
    }, []);

    function submit(method: Method, url: string, options: VisitOptions = {}) {
        setProcessing(true);

        void visit(method, url, transformer.current(latest.current), {
            ...options,
            onSuccess: () => {
                setErrors({});
                options.onSuccess?.();
            },
            onError: (found) => {
                setErrors(found as FormErrors<T>);
                options.onError?.(found);
            },
            onFinish: () => {
                setProcessing(false);
                options.onFinish?.();
            },
        });
    }

    return {
        data,
        setData,
        errors,
        processing,
        transform: (callback: (data: T) => unknown) => {
            transformer.current = callback;
        },
        reset: (...fields: Array<keyof T>) => {
            setValues((current) => {
                if (fields.length === 0) {
                    return defaults.current;
                }

                const next = { ...current };

                for (const field of fields) {
                    next[field] = defaults.current[field];
                }

                return next;
            });
        },
        clearErrors: () => setErrors({}),
        post: (url: string, options?: VisitOptions) => submit('POST', url, options),
        put: (url: string, options?: VisitOptions) => submit('PUT', url, options),
        patch: (url: string, options?: VisitOptions) => submit('PATCH', url, options),
        delete: (url: string, options?: VisitOptions) => submit('DELETE', url, options),
    };
}

/** The current page, wrapped in its layout. Render this once at the root. */
export function App() {
    const page = useSyncExternalStore(subscribe, () => state);

    if (!page) {
        return null;
    }

    const Component = page.component;
    const content = <Component key={page.mount} {...page.props} />;

    return Component.layout ? Component.layout(content) : content;
}

/** Show the page the address bar points at, and keep following it as the visitor goes back and forward. */
export async function start(): Promise<void> {
    const follow = () => {
        if (location() !== state?.url) {
            void visit('GET', location(), null, { fromHistory: true });
        }
    };

    window.addEventListener('popstate', follow);
    window.addEventListener('hashchange', follow);

    await visit('GET', location(), null, { fromHistory: true });
}
