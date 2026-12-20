/**
 * The browser's copy of the tracker: one IndexedDB database with a store per kind of record.
 * The WebAssembly backend holds the working copy in memory and reports what to write here.
 */

const DATABASE = 'job-tracker';
const RECORD_STORES = ['applications', 'events', 'categories'] as const;
const META = 'meta';

type RecordStore = (typeof RECORD_STORES)[number];
type Stored = { id: number } & Record<string, unknown>;

export interface Snapshot {
    data: Record<RecordStore, Stored[]>;
    counters: Record<string, number>;
}

export interface Changes {
    reset: boolean;
    put: Record<RecordStore, Stored[]>;
    delete: Record<RecordStore, number[]>;
    counters: Record<string, number> | null;
}

function open(): Promise<IDBDatabase> {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open(DATABASE, 1);

        request.onupgradeneeded = () => {
            for (const store of RECORD_STORES) {
                request.result.createObjectStore(store, { keyPath: 'id' });
            }

            request.result.createObjectStore(META);
        };
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('The browser refused to open its storage.'));
    });
}

function finished(transaction: IDBTransaction): Promise<void> {
    return new Promise((resolve, reject) => {
        transaction.oncomplete = () => resolve();
        transaction.onabort = () => reject(transaction.error ?? new Error('Saving to the browser failed.'));
        transaction.onerror = () => reject(transaction.error ?? new Error('Saving to the browser failed.'));
    });
}

function result<T>(request: IDBRequest<T>): Promise<T> {
    return new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('Reading from the browser failed.'));
    });
}

let database: Promise<IDBDatabase> | null = null;

function connection(): Promise<IDBDatabase> {
    database ??= open();

    return database;
}

export async function read(): Promise<Snapshot> {
    const transaction = (await connection()).transaction([...RECORD_STORES, META], 'readonly');

    const [applications, events, categories, counters] = await Promise.all([
        result(transaction.objectStore('applications').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore('events').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore('categories').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore(META).get('counters') as IDBRequest<Record<string, number> | undefined>),
    ]);

    return { data: { applications, events, categories }, counters: counters ?? {} };
}

/** Whether a response from the backend changed anything that needs saving. */
export function hasChanges(changes: Changes): boolean {
    return (
        changes.reset ||
        changes.counters !== null ||
        RECORD_STORES.some((store) => changes.put[store].length > 0 || changes.delete[store].length > 0)
    );
}

export async function write(changes: Changes): Promise<void> {
    const transaction = (await connection()).transaction([...RECORD_STORES, META], 'readwrite');
    const done = finished(transaction);

    for (const name of RECORD_STORES) {
        const store = transaction.objectStore(name);

        if (changes.reset) {
            store.clear();
        }

        for (const record of changes.put[name]) {
            store.put(record);
        }

        for (const id of changes.delete[name]) {
            store.delete(id);
        }
    }

    if (changes.counters) {
        transaction.objectStore(META).put(changes.counters, 'counters');
    }

    await done;
}

/** Ask the browser not to evict this site's data when it runs low on space. Best effort. */
export async function keep(): Promise<boolean> {
    try {
        return (await navigator.storage?.persist?.()) ?? false;
    } catch {
        return false;
    }
}
