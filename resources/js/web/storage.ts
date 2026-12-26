/**
 * The browser's copy of the tracker: one IndexedDB database with a store per kind of record.
 * The WebAssembly backend holds the working copy in memory and reports what to write here.
 */

const DATABASE = 'job-tracker';
const VERSION = 2;
const RECORD_STORES = ['applications', 'events', 'categories', 'attachments'] as const;
const META = 'meta';
/** The attached files themselves, by attachment id. */
const FILES = 'files';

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
    /** The attachment to keep the file sent with the request under. */
    attached: number | null;
    counters: Record<string, number> | null;
}

function open(): Promise<IDBDatabase> {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open(DATABASE, VERSION);

        request.onupgradeneeded = () => {
            const existing = request.result.objectStoreNames;

            for (const store of RECORD_STORES) {
                if (!existing.contains(store)) {
                    request.result.createObjectStore(store, { keyPath: 'id' });
                }
            }

            for (const store of [META, FILES]) {
                if (!existing.contains(store)) {
                    request.result.createObjectStore(store);
                }
            }
        };
        request.onsuccess = () => {
            // Make way when a newer release in another tab needs to change the database...
            request.result.onversionchange = () => {
                request.result.close();
                database = null;
            };

            resolve(request.result);
        };
        request.onblocked = () =>
            reject(new Error('It was updated, and another tab still has the old version open. Close it and reload.'));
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

    const [applications, events, categories, attachments, counters] = await Promise.all([
        result(transaction.objectStore('applications').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore('events').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore('categories').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore('attachments').getAll() as IDBRequest<Stored[]>),
        result(transaction.objectStore(META).get('counters') as IDBRequest<Record<string, number> | undefined>),
    ]);

    return { data: { applications, events, categories, attachments }, counters: counters ?? {} };
}

/** Whether a response from the backend changed anything that needs saving. */
export function hasChanges(changes: Changes): boolean {
    return (
        changes.reset ||
        changes.counters !== null ||
        RECORD_STORES.some((store) => changes.put[store].length > 0 || changes.delete[store].length > 0)
    );
}

/** Save what changed, together with the files that belong to it: either all of it is kept or none. */
export async function write(changes: Changes, files: Map<number, Blob> = new Map()): Promise<void> {
    const transaction = (await connection()).transaction([...RECORD_STORES, META, FILES], 'readwrite');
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

    const contents = transaction.objectStore(FILES);

    if (changes.reset) {
        contents.clear();
    }

    for (const id of changes.delete.attachments) {
        contents.delete(id);
    }

    for (const [id, file] of files) {
        contents.put(file, id);
    }

    if (changes.counters) {
        transaction.objectStore(META).put(changes.counters, 'counters');
    }

    await done;
}

/** The file kept for an attachment, if there is one. */
export async function readFile(id: number): Promise<Blob | undefined> {
    const transaction = (await connection()).transaction(FILES, 'readonly');

    return result(transaction.objectStore(FILES).get(id) as IDBRequest<Blob | undefined>);
}

export async function readFiles(): Promise<Map<number, Blob>> {
    const store = (await connection()).transaction(FILES, 'readonly').objectStore(FILES);
    const [ids, files] = await Promise.all([
        result(store.getAllKeys() as IDBRequest<number[]>),
        result(store.getAll() as IDBRequest<Blob[]>),
    ]);

    return new Map(ids.map((id, index) => [id, files[index]]));
}

/** Ask the browser not to evict this site's data when it runs low on space. Best effort. */
export async function keep(): Promise<boolean> {
    try {
        return (await navigator.storage?.persist?.()) ?? false;
    } catch {
        return false;
    }
}
