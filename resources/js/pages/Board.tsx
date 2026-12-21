import { Link, router, usePage } from '@inertiajs/react';
import { Plus, Search } from 'lucide-react';
import type { DragEvent, ReactNode } from 'react';
import { useRef, useState } from 'react';

import { updateStatus } from '@/components/status';
import { Select } from '@/components/ui';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import { cx, firstLine, plural, relativeDay } from '@/lib/format';
import { statusMeta } from '@/lib/statuses';
import type { ApplicationSummary, Filters, SharedProps } from '@/types';

interface Column {
    status: string;
    total: number;
    applications: ApplicationSummary[];
}

interface Props {
    columns: Column[];
    filters: Filters;
}

export default function Board({ columns, filters }: Props) {
    const { today, sidebar } = usePage<SharedProps>().props;
    const categories = sidebar?.categories ?? [];
    const [search, setSearch] = useState(filters.q ?? '');
    const [dragging, setDragging] = useState<ApplicationSummary | null>(null);
    const [over, setOver] = useState<string | null>(null);
    const debounce = useRef<number | undefined>(undefined);

    function visit(patch: Partial<Record<'q' | 'category', string | null>>) {
        const next = { q: filters.q, category: filters.category ? String(filters.category) : null, ...patch };
        const query: Record<string, string> = {};

        for (const [key, value] of Object.entries(next)) {
            if (value) {
                query[key] = value;
            }
        }

        router.get('/board', query, { preserveState: true, preserveScroll: true, replace: true });
    }

    function onSearch(value: string) {
        setSearch(value);
        window.clearTimeout(debounce.current);
        debounce.current = window.setTimeout(() => visit({ q: value.trim() || null }), 220);
    }

    function onDrop(event: DragEvent, status: string) {
        event.preventDefault();
        setOver(null);

        if (dragging && dragging.status !== status) {
            updateStatus(dragging.id, status);
        }

        setDragging(null);
    }

    return (
        <div className="mx-auto flex h-[calc(100dvh-8rem)] max-w-[112rem] flex-col gap-6 px-4 pt-7 sm:px-6 lg:h-[calc(100dvh-3.5rem)] lg:px-8 lg:pt-10">
            <PageHeader
                title="Board"
                subtitle="Drag an application to another column to move it along."
                actions={
                    <>
                        <div className="relative w-56">
                            <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-faint" />
                            <input
                                type="search"
                                value={search}
                                onChange={(event) => onSearch(event.target.value)}
                                placeholder="Search"
                                aria-label="Search applications"
                                className="h-9 w-full rounded-control bg-surface pr-3 pl-9 text-sm text-ink ring-1 ring-line-strong ring-inset placeholder:text-faint focus:ring-2 focus:ring-accent focus:outline-none"
                            />
                        </div>
                        {categories.length > 0 && (
                            <Select
                                aria-label="Category"
                                variant="filter"
                                width="w-48"
                                value={filters.category ?? ''}
                                onChange={(event) => visit({ category: event.target.value || null })}
                            >
                                <option value="">Every search</option>
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                    </option>
                                ))}
                            </Select>
                        )}
                    </>
                }
            />

            <div className="scrollbar-thin -mx-4 flex min-h-0 flex-1 overflow-x-auto px-4 pb-2 sm:-mx-6 sm:px-6 lg:-mx-8 lg:px-8">
                {columns.map((column) => {
                    const meta = statusMeta(column.status);
                    const hidden = column.total - column.applications.length;
                    const target = over === column.status && dragging?.status !== column.status;

                    return (
                        <section
                            key={column.status}
                            aria-label={meta.label}
                            onDragOver={(event) => {
                                event.preventDefault();
                                setOver(column.status);
                            }}
                            onDragLeave={() => setOver((current) => (current === column.status ? null : current))}
                            onDrop={(event) => onDrop(event, column.status)}
                            className="flex w-64 shrink-0 flex-col"
                        >
                            <header className="pr-4">
                                <div className="flex items-baseline gap-2">
                                    <span
                                        className={cx(
                                            'display text-[1.75rem] tabular-nums',
                                            column.total === 0 ? 'text-faint' : 'text-ink',
                                        )}
                                    >
                                        {column.total}
                                    </span>
                                    <h2 className="text-sm font-semibold text-ink">{meta.label}</h2>
                                    <Link
                                        href={`/applications/create?status=${column.status}${filters.category ? `&category=${filters.category}` : ''}`}
                                        aria-label={`Add an application as ${meta.label}`}
                                        className="-my-1 ml-auto rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
                                    >
                                        <Plus className="size-4" />
                                    </Link>
                                </div>
                            </header>
                            <div className="relative mt-2 h-2.5">
                                <span className="absolute inset-x-0 top-1/2 h-px -translate-y-1/2 bg-line-strong" />
                                <span
                                    className={cx(
                                        'absolute top-0 left-0 size-2.5 rounded-full ring-4 ring-canvas',
                                        meta.dot,
                                    )}
                                />
                            </div>
                            <div
                                className={cx(
                                    'scrollbar-thin mt-3 mr-4 min-h-0 flex-1 space-y-2 overflow-y-auto rounded-sheet p-0.5 transition-colors',
                                    target && 'bg-marker-wash/40',
                                )}
                            >
                                {column.applications.map((application) => (
                                    <article
                                        key={application.id}
                                        draggable
                                        onDragStart={(event) => {
                                            event.dataTransfer.effectAllowed = 'move';
                                            event.dataTransfer.setData('text/plain', String(application.id));
                                            setDragging(application);
                                        }}
                                        onDragEnd={() => {
                                            setDragging(null);
                                            setOver(null);
                                        }}
                                        className={cx(
                                            'cursor-grab rounded-control bg-surface px-3 py-2.5 ring-1 ring-line transition-opacity hover:ring-line-strong active:cursor-grabbing',
                                            dragging?.id === application.id && 'opacity-40',
                                        )}
                                    >
                                        <Link
                                            href={`/applications/${application.id}`}
                                            draggable={false}
                                            className="block"
                                        >
                                            <span className="block truncate text-sm font-semibold text-ink">
                                                {application.company_name}
                                            </span>
                                            <span className="line-clamp-2 text-[13px] leading-snug text-muted">
                                                {firstLine(application.position)}
                                            </span>
                                        </Link>
                                        <div className="mt-1.5 flex items-center gap-2 text-xs text-faint">
                                            <span>
                                                {application.applied_on
                                                    ? relativeDay(application.applied_on, today)
                                                    : 'Not applied'}
                                            </span>
                                            {application.interviews > 0 && (
                                                <span className="ml-auto text-muted">
                                                    {plural(application.interviews, 'interview')}
                                                </span>
                                            )}
                                        </div>
                                    </article>
                                ))}
                                {column.applications.length === 0 && (
                                    <p className="px-1 py-3 text-[13px] leading-snug text-faint">{meta.hint}</p>
                                )}
                                {hidden > 0 && (
                                    <Link
                                        href={`/?status=${column.status}${filters.category ? `&category=${filters.category}` : ''}`}
                                        className="block rounded-control px-2 py-2 text-center text-xs font-semibold text-accent hover:bg-subtle"
                                    >
                                        See all {column.total} in the list
                                    </Link>
                                )}
                            </div>
                        </section>
                    );
                })}
            </div>
        </div>
    );
}

Board.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
