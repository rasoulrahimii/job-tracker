import { Link, router, usePage } from '@inertiajs/react';
import { MessagesSquare, Plus, Search } from 'lucide-react';
import type { DragEvent, ReactNode } from 'react';
import { useRef, useState } from 'react';

import { updateStatus } from '@/components/status';
import { Avatar, Select } from '@/components/ui';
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
        <div className="flex h-[calc(100vh-3.5rem)] flex-col gap-4 px-4 py-6 sm:px-6 lg:h-screen lg:py-8">
            <PageHeader title="Board" subtitle="Drag a card to another column to change its status." />

            <div className="flex flex-wrap items-center gap-2">
                <div className="relative min-w-56 flex-1 sm:max-w-sm">
                    <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-faint" />
                    <input
                        type="search"
                        value={search}
                        onChange={(event) => onSearch(event.target.value)}
                        placeholder="Search…"
                        aria-label="Search applications"
                        className="h-10 w-full rounded-xl bg-surface pr-3 pl-9 text-sm text-ink shadow-card ring-1 ring-line placeholder:text-faint focus:ring-2 focus:ring-accent focus:outline-none"
                    />
                </div>
                {categories.length > 0 && (
                    <Select
                        aria-label="Category"
                        variant="filter"
                        width="w-52"
                        value={filters.category ?? ''}
                        onChange={(event) => visit({ category: event.target.value || null })}
                    >
                        <option value="">All categories</option>
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.name}
                            </option>
                        ))}
                    </Select>
                )}
            </div>

            <div className="scrollbar-thin -mx-4 flex min-h-0 flex-1 gap-3 overflow-x-auto px-4 pb-2 sm:-mx-6 sm:px-6">
                {columns.map((column) => {
                    const meta = statusMeta(column.status);
                    const hidden = column.total - column.applications.length;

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
                            className={cx(
                                'flex w-64 shrink-0 flex-col rounded-2xl bg-subtle/70 ring-1 ring-line transition-shadow',
                                over === column.status && dragging?.status !== column.status && 'ring-2 ring-accent',
                            )}
                        >
                            <header className="flex items-center gap-2 px-3.5 pt-3 pb-2">
                                <span className={cx('size-2 rounded-full', meta.dot)} />
                                <h2 className="text-sm font-semibold text-ink">{meta.label}</h2>
                                <span className="text-xs text-faint tabular-nums">{column.total}</span>
                                <Link
                                    href={`/applications/create?status=${column.status}${filters.category ? `&category=${filters.category}` : ''}`}
                                    aria-label={`Add an application as ${meta.label}`}
                                    className="ml-auto rounded-md p-1 text-faint hover:bg-surface hover:text-ink"
                                >
                                    <Plus className="size-4" />
                                </Link>
                            </header>
                            <div className="scrollbar-thin min-h-0 flex-1 space-y-2 overflow-y-auto px-2 pb-2">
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
                                            'cursor-grab rounded-xl bg-surface p-3 shadow-card ring-1 ring-line transition-opacity active:cursor-grabbing',
                                            dragging?.id === application.id && 'opacity-40',
                                        )}
                                    >
                                        <Link
                                            href={`/applications/${application.id}`}
                                            draggable={false}
                                            className="flex items-start gap-2.5"
                                        >
                                            <Avatar name={application.company_name} size="sm" />
                                            <span className="min-w-0 flex-1">
                                                <span className="block truncate text-sm font-medium text-ink">
                                                    {application.company_name}
                                                </span>
                                                <span className="line-clamp-2 text-[13px] leading-snug text-muted">
                                                    {firstLine(application.position)}
                                                </span>
                                            </span>
                                        </Link>
                                        <div className="mt-2 flex items-center gap-2 text-xs text-faint">
                                            <span>
                                                {application.applied_on
                                                    ? relativeDay(application.applied_on, today)
                                                    : 'Not applied'}
                                            </span>
                                            {application.interviews > 0 && (
                                                <span
                                                    className="ml-auto inline-flex items-center gap-1 text-violet-600 dark:text-violet-300"
                                                    title={plural(application.interviews, 'interview')}
                                                >
                                                    <MessagesSquare className="size-3" />
                                                    {application.interviews}
                                                </span>
                                            )}
                                        </div>
                                    </article>
                                ))}
                                {column.applications.length === 0 && (
                                    <p className="px-2 py-6 text-center text-xs text-faint">{meta.hint}</p>
                                )}
                                {hidden > 0 && (
                                    <Link
                                        href={`/?status=${column.status}${filters.category ? `&category=${filters.category}` : ''}`}
                                        className="block rounded-lg px-2 py-2 text-center text-xs font-medium text-accent hover:bg-surface"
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
