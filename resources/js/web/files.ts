/**
 * Attached files in the browser build. They never enter the WebAssembly backend, which only knows their names
 * and sizes: the page keeps them in IndexedDB, and adds them to a backup on its way out and in.
 */

/** Files travelling with a request, to be stored once the backend has accepted it. */
export interface Sent {
    /** The one file being attached. */
    attached?: File;
    /** The files of a backup, by attachment id. */
    restored?: Map<number, Blob>;
}

/** What the backend is told about a request, and the files it is not shown. */
export async function separate(method: string, url: string, data: unknown): Promise<{ data: unknown; sent: Sent }> {
    const fields = (data ?? {}) as { file?: unknown };

    if (method === 'POST' && url.endsWith('/attachments') && fields.file instanceof File) {
        const { file } = fields;

        return { data: { ...fields, file: { name: file.name, size: file.size } }, sent: { attached: file } };
    }

    if (method === 'POST' && url === '/backup' && fields.file instanceof File) {
        const { content, files } = unpack(await fields.file.text());

        return { data: { file: { name: fields.file.name, content } }, sent: { restored: files } };
    }

    return { data, sent: {} };
}

/** Add the attached files to the backend's backup, which is a JSON object. */
export async function pack(backup: string, files: Map<number, Blob>): Promise<Blob> {
    if (files.size === 0) {
        return new Blob([backup]);
    }

    // Built in pieces: together the files may be longer than a string can be...
    const parts = [backup.slice(0, backup.lastIndexOf('}')).trimEnd(), ',\n  "files": {'];
    let separator = '\n';

    for (const [id, file] of files) {
        parts.push(`${separator}    "${id}": "`, await toBase64(file), '"');
        separator = ',\n';
    }

    parts.push('\n  }\n}');

    return new Blob(parts);
}

/** Take the files out of a backup. Anything that is not a backup is left for the backend to refuse. */
function unpack(text: string): { content: string; files: Map<number, Blob> } {
    const files = new Map<number, Blob>();

    try {
        const { files: encoded = {}, ...backup } = JSON.parse(text) as {
            files?: Record<string, string>;
            attachments?: Array<{ id: number }>;
        };

        for (const [id, content] of Object.entries(encoded)) {
            files.set(Number(id), fromBase64(content));
        }

        // A record without its file would be a link to nothing...
        backup.attachments = (backup.attachments ?? []).filter(({ id }) => files.has(id));

        return { content: JSON.stringify(backup), files };
    } catch {
        return { content: text, files: new Map() };
    }
}

function toBase64(file: Blob): Promise<string> {
    return new Promise((resolve, reject) => {
        const reader = new FileReader();

        reader.onload = () => {
            const url = reader.result as string;

            resolve(url.slice(url.indexOf(',') + 1));
        };
        reader.onerror = () => reject(reader.error ?? new Error('An attached file could not be read.'));
        reader.readAsDataURL(file);
    });
}

function fromBase64(text: string): Blob {
    const binary = atob(text);
    const bytes = new Uint8Array(binary.length);

    for (let index = 0; index < binary.length; index += 1) {
        bytes[index] = binary.charCodeAt(index);
    }

    return new Blob([bytes]);
}
