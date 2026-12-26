import { router, usePage } from '@inertiajs/react';
import { Download, FileText, Plus, Trash2 } from 'lucide-react';
import type { DragEvent, ReactNode } from 'react';
import { useRef, useState } from 'react';

import { confirm } from '@/components/confirm';
import { Button } from '@/components/ui';
import { cx, formatSize } from '@/lib/format';
import { ATTACHMENT_KINDS } from '@/lib/statuses';
import type { Application, Attachment, SharedProps } from '@/types';

/** The same limit both backends check; asking here first saves uploading a file only to have it refused. */
const MAX_BYTES = 20 * 1024 * 1024;

export default function Attachments({ application }: { application: Application }) {
    const attachments = application.attachments ?? [];
    const input = useRef<HTMLInputElement>(null);
    const [dragging, setDragging] = useState(false);
    const [uploading, setUploading] = useState(false);
    const [problems, setProblems] = useState<string[]>([]);

    /** Resolves to what was wrong with the file, or null once it is attached. */
    function attach(file: File): Promise<string | null> {
        if (file.size > MAX_BYTES) {
            return Promise.resolve('The file is larger than 20 MB.');
        }

        return new Promise((resolve) => {
            let problem: string | null = 'The file could not be attached.';

            router.post(
                `/applications/${application.id}/attachments`,
                { file },
                {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: () => {
                        problem = null;
                    },
                    onError: (errors) => {
                        problem = errors.file ?? problem;
                    },
                    onFinish: () => resolve(problem),
                },
            );
        });
    }

    async function attachAll(files: File[]) {
        if (files.length === 0 || uploading) {
            return;
        }

        const found: string[] = [];

        setUploading(true);
        setProblems([]);

        // One at a time: a new visit cancels the one before it...
        for (const file of files) {
            const problem = await attach(file);

            if (problem) {
                found.push(`${file.name}: ${problem}`);
            }
        }

        setProblems(found);
        setUploading(false);
    }

    function drop(event: DragEvent) {
        event.preventDefault();
        setDragging(false);
        void attachAll([...event.dataTransfer.files]);
    }

    return (
        <section
            aria-label="Files"
            onDragOver={(event) => {
                if (event.dataTransfer.types.includes('Files')) {
                    event.preventDefault();
                    setDragging(true);
                }
            }}
            onDragLeave={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
                    setDragging(false);
                }
            }}
            onDrop={drop}
            className={cx('rounded-sheet', dragging && 'outline-2 outline-offset-8 outline-accent outline-dashed')}
        >
            <div className="mb-3 flex items-center justify-between gap-3">
                <h2 className="display text-xl text-ink">Files</h2>
                <Button size="sm" disabled={uploading} onClick={() => input.current?.click()}>
                    <Plus className="size-3.5" />
                    {uploading ? 'Attaching…' : 'Attach files'}
                </Button>
                <input
                    ref={input}
                    type="file"
                    multiple
                    hidden
                    aria-label="Files to attach"
                    onChange={(event) => {
                        void attachAll([...(event.target.files ?? [])]);
                        event.target.value = '';
                    }}
                />
            </div>

            {problems.length > 0 && (
                <div role="alert" className="mb-3 space-y-1 text-sm text-rose-600 dark:text-rose-400">
                    {problems.map((problem) => (
                        <p key={problem} className="break-words">
                            {problem}
                        </p>
                    ))}
                </div>
            )}

            {attachments.length === 0 ? (
                <p className="border-y border-line py-6 text-sm leading-relaxed text-muted">
                    Nothing attached yet. Keep the CV you sent, your cover letter or their assignment here: drop files
                    on this section, up to 20 MB each.
                </p>
            ) : (
                <ul className="border-t border-line">
                    {attachments.map((attachment) => (
                        <Row key={attachment.id} attachment={attachment} />
                    ))}
                </ul>
            )}
        </section>
    );
}

function Row({ attachment }: { attachment: Attachment }) {
    const url = `/attachments/${attachment.id}`;

    function remove() {
        void confirm({
            title: `Remove ${attachment.name}?`,
            body: 'The file is deleted from the tracker. This cannot be undone.',
            action: 'Remove',
        }).then((confirmed) => {
            if (confirmed) {
                router.delete(url, { preserveScroll: true });
            }
        });
    }

    return (
        <li className="flex items-center gap-3 border-b border-line py-2.5">
            <FileText className="size-4 shrink-0 text-muted" aria-hidden />
            <div className="min-w-0 flex-1">
                <FileLink
                    url={url}
                    className="block max-w-full truncate text-left text-sm font-semibold text-ink hover:text-accent hover:underline"
                >
                    {attachment.name}
                </FileLink>
                <div className="flex items-center gap-1 text-xs text-muted">
                    <select
                        aria-label={`What ${attachment.name} is`}
                        value={attachment.kind}
                        onChange={(event) => router.put(url, { kind: event.target.value }, { preserveScroll: true })}
                        className="-ml-1 cursor-pointer rounded-control bg-transparent px-1 py-0.5 hover:bg-subtle hover:text-ink"
                    >
                        {ATTACHMENT_KINDS.map((kind) => (
                            <option key={kind.key} value={kind.key}>
                                {kind.label}
                            </option>
                        ))}
                    </select>
                    <span className="text-faint tabular-nums">{formatSize(attachment.size)}</span>
                </div>
            </div>
            <FileLink
                url={`${url}?download=true`}
                label={`Download ${attachment.name}`}
                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
            >
                <Download className="size-4" />
            </FileLink>
            <button
                type="button"
                aria-label={`Remove ${attachment.name}`}
                onClick={remove}
                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-rose-600"
            >
                <Trash2 className="size-4" />
            </button>
        </li>
    );
}

interface FileLinkProps {
    url: string;
    label?: string;
    className: string;
    children: ReactNode;
}

/** The server sends the file at its address; in the browser the backend hands it over to be opened or saved. */
function FileLink({ url, label, className, children }: FileLinkProps) {
    const { storage } = usePage<SharedProps>().props;

    if (storage === 'browser') {
        return (
            <button type="button" aria-label={label} onClick={() => router.get(url)} className={className}>
                {children}
            </button>
        );
    }

    return (
        <a href={url} target="_blank" rel="noreferrer noopener" aria-label={label} className={className}>
            {children}
        </a>
    );
}
