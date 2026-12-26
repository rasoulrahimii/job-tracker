import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowUpDown,
    ChevronLeft,
    ChevronRight,
    ExternalLink,
    FolderInput,
    Plus,
    Search,
    Sparkles,
    Star,
    Trash2,
    Upload,
    X,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';

import { confirm } from '@/components/confirm';
import { StatusMenu, updateStatus } from '@/components/status';
import { EXITS, TRACK } from '@/components/track';
import { Button, buttonClass, Card, EmptyState, Kbd, MenuItem, Popover, Select } from '@/components/ui';
import AppLayout, { Page, PageHeader } from '@/layouts/AppLayout';
import { cx, firstLine, formatDate, lines, plural, relativeDay } from '@/lib/format';
import { categoryDot, eventKindMeta, statusMeta, STATUSES, WORK_MODES, workModeLabel } from '@/lib/statuses';
import type { Activity, ApplicationSummary, Category, Filters, Paginated, SharedProps } from '@/types';

interface Props {
    applications: Paginated<ApplicationSummary>;
    filters: Filters;
    counts: Record<string, number>;
    follow_ups: ApplicationSummary[];
    upcoming: Activity[];
}

type FilterPatch = Partial<Record<keyof Filters, string | number | boolean | null>>;

const SORTS = [
    { key: null, label: 'Newest first' },
    { key: 'oldest', label: 'Oldest first' },
    { key: 'updated', label: 'Recently updated' },
    { key: 'company', label: 'Company A–Z' },
];

function visit(filters: Filters, patch: FilterPatch) {
    const next = { ...filters, ...patch };
    const query: Record<string, string> = {};

    for (const [key, value] of Object.entries(next)) {
        if (value !== null && value !== '' && value !== false) {
            query[key] = String(value);
        }
    }

    router.get('/', query, { preserveState: true, preserveScroll: true, replace: true });
}

export default function Index({ applications, filters, counts, follow_ups, upcoming }: Props) {
    const { today, sidebar, storage } = usePage<SharedProps>().props;
    const categories = sidebar?.categories ?? [];
    const [search, setSearch] = useState(filters.q ?? '');
    const [selected, setSelected] = useState<Set<number>>(new Set());
    const searchInput = useRef<HTMLInputElement>(null);
    const debounce = useRef<number | undefined>(undefined);

    const rows = applications.data;
    const hasAny = (sidebar?.total ?? 0) > 0;
    const narrowed = Boolean(filters.q || filters.status || filters.work_mode || filters.starred);
    const category = categories.find((item) => item.id === filters.category);

    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            const target = event.target as HTMLElement;
            const typing = target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT';

            if (event.key === '/' && !typing && searchInput.current) {
                event.preventDefault();
                searchInput.current.focus();
                searchInput.current.select();
            }
        };

        document.addEventListener('keydown', onKey);

        return () => document.removeEventListener('keydown', onKey);
    }, []);

    useEffect(() => {
        setSelected(new Set());
    }, [applications]);

    useEffect(() => {
        setSearch(filters.q ?? '');
    }, [filters.q]);

    function onSearch(value: string) {
        setSearch(value);
        window.clearTimeout(debounce.current);
        debounce.current = window.setTimeout(() => visit(filters, { q: value.trim() || null }), 220);
    }

    function clearFilters() {
        setSearch('');
        router.get('/', filters.category ? { category: String(filters.category) } : {}, {
            preserveState: true,
            replace: true,
        });
    }

    const allSelected = rows.length > 0 && rows.every((row) => selected.has(row.id));

    function toggle(id: number) {
        setSelected((current) => {
            const next = new Set(current);

            if (next.has(id)) {
                next.delete(id);
            } else {
                next.add(id);
            }

            return next;
        });
    }

    async function bulk(action: 'status' | 'category' | 'delete', extra: Record<string, string | number | null> = {}) {
        if (
            action === 'delete' &&
            !(await confirm({
                title: `Delete ${plural(selected.size, 'application')}?`,
                body: 'Their timelines and files are deleted too. This cannot be undone.',
            }))
        ) {
            return;
        }

        router.post('/applications/bulk', { ids: [...selected], action, ...extra }, { preserveScroll: true });
    }

    return (
        <Page>
            <PageHeader
                title={category ? category.name : 'Applications'}
                subtitle={
                    !hasAny
                        ? 'Every job you apply to, in one place.'
                        : narrowed
                          ? `${plural(applications.total, 'application')} ${applications.total === 1 ? 'matches' : 'match'}.`
                          : `${counts.all ?? 0} tracked, ${counts.active ?? 0} still in play.`
                }
            />

            {categories.length > 0 && hasAny && (
                <Scopes
                    categories={categories}
                    total={sidebar?.total ?? 0}
                    active={filters.category}
                    onPick={(id) => visit(filters, { category: id })}
                />
            )}

            {(follow_ups.length > 0 || upcoming.length > 0) && !narrowed && (
                <section aria-label="Needs you" className="grid gap-x-10 gap-y-5 md:grid-cols-2">
                    {upcoming.length > 0 && (
                        <Reminders title="Coming up">
                            {upcoming.map((event) => (
                                <Reminder
                                    key={event.id}
                                    href={`/applications/${event.application_id}`}
                                    when={formatDate(event.happened_on, today)}
                                    relative={relativeDay(event.happened_on, today)}
                                    primary={event.company_name}
                                    secondary={event.title ?? eventKindMeta(event.kind).label}
                                />
                            ))}
                        </Reminders>
                    )}
                    {follow_ups.length > 0 && (
                        <Reminders title="Follow up">
                            {follow_ups.map((application) => (
                                <Reminder
                                    key={application.id}
                                    href={`/applications/${application.id}`}
                                    when={formatDate(application.follow_up_on, today)}
                                    relative={relativeDay(application.follow_up_on, today)}
                                    primary={application.company_name}
                                    secondary={firstLine(application.position)}
                                />
                            ))}
                        </Reminders>
                    )}
                </section>
            )}

            {hasAny && (
                <Pipeline
                    counts={counts}
                    active={filters.status ?? null}
                    onPick={(status) => visit(filters, { status })}
                />
            )}

            {hasAny && (
                <div className="flex flex-wrap items-center gap-2">
                    <div className="relative min-w-56 flex-1">
                        <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-faint" />
                        <input
                            ref={searchInput}
                            type="search"
                            value={search}
                            onChange={(event) => onSearch(event.target.value)}
                            placeholder="Search companies, roles, notes, job postings, interviews"
                            aria-label="Search applications"
                            className="h-9 w-full rounded-control bg-surface pr-12 pl-9 text-sm text-ink ring-1 ring-line-strong ring-inset placeholder:text-faint focus:ring-2 focus:ring-accent focus:outline-none [&::-webkit-search-cancel-button]:hidden"
                        />
                        {search ? (
                            <button
                                type="button"
                                aria-label="Clear search"
                                onClick={() => onSearch('')}
                                className="absolute top-1/2 right-2 -translate-y-1/2 rounded-control p-1 text-faint hover:bg-subtle hover:text-ink"
                            >
                                <X className="size-4" />
                            </button>
                        ) : (
                            <span className="pointer-events-none absolute top-1/2 right-2.5 hidden -translate-y-1/2 sm:block">
                                <Kbd>/</Kbd>
                            </span>
                        )}
                    </div>

                    <Select
                        aria-label="Work mode"
                        variant="filter"
                        width="w-40"
                        value={filters.work_mode ?? ''}
                        onChange={(event) => visit(filters, { work_mode: event.target.value || null })}
                    >
                        <option value="">Any work mode</option>
                        {WORK_MODES.map((mode) => (
                            <option key={mode.key} value={mode.key}>
                                {mode.label}
                            </option>
                        ))}
                    </Select>

                    <button
                        type="button"
                        aria-pressed={Boolean(filters.starred)}
                        onClick={() => visit(filters, { starred: filters.starred ? null : true })}
                        className={cx(buttonClass('ghost'), filters.starred && 'bg-subtle text-ink')}
                    >
                        <Star className={cx('size-4', filters.starred && 'fill-amber-400 text-amber-500')} />
                        Starred
                    </button>

                    <Popover
                        align="right"
                        trigger={({ toggle: open }) => (
                            <button type="button" onClick={open} className={buttonClass('ghost')}>
                                <ArrowUpDown className="size-4" />
                                {SORTS.find((option) => option.key === (filters.sort ?? null))?.label ?? 'Sort'}
                            </button>
                        )}
                    >
                        {(close) => (
                            <>
                                {SORTS.map((option) => (
                                    <MenuItem
                                        key={option.label}
                                        active={(filters.sort ?? null) === option.key}
                                        onClick={() => {
                                            close();
                                            visit(filters, { sort: option.key });
                                        }}
                                    >
                                        {option.label}
                                    </MenuItem>
                                ))}
                            </>
                        )}
                    </Popover>

                    {narrowed && (
                        <button type="button" onClick={clearFilters} className={buttonClass('ghost')}>
                            <X className="size-4" />
                            Clear filters
                        </button>
                    )}
                </div>
            )}

            {!hasAny ? (
                <Card>
                    <EmptyState
                        title="Nothing tracked yet"
                        action={
                            <div className="flex flex-wrap gap-2">
                                <Link href="/applications/create" className={buttonClass('primary')}>
                                    <Plus className="size-4" />
                                    Add your first application
                                </Link>
                                <Link href="/import" className={buttonClass('secondary')}>
                                    <Upload className="size-4" />
                                    Import a spreadsheet
                                </Link>
                                {storage === 'browser' && (
                                    <Button variant="ghost" onClick={() => router.post('/demo')}>
                                        <Sparkles className="size-4" />
                                        Try it with sample data
                                    </Button>
                                )}
                            </div>
                        }
                    >
                        {storage === 'browser'
                            ? 'Add applications one by one, or bring in the spreadsheet you already keep. Everything you enter stays in this browser: nothing is uploaded, and there is no account.'
                            : 'Add applications one by one, or bring in the spreadsheet you already keep with the importer.'}
                    </EmptyState>
                </Card>
            ) : rows.length === 0 ? (
                <Card>
                    <EmptyState
                        title="Nothing matches"
                        action={
                            <Button variant="secondary" onClick={clearFilters}>
                                Clear filters
                            </Button>
                        }
                    >
                        Try fewer words or a different stage. Search looks through companies, roles, notes, cover
                        letters, job postings and timeline entries.
                    </EmptyState>
                </Card>
            ) : (
                <Card className="overflow-hidden">
                    <div className="hidden md:block">
                        <table className="w-full table-fixed text-left text-sm">
                            <thead>
                                <tr className="border-b border-line text-[13px] text-muted">
                                    <th className="w-11 py-2.5 pl-4">
                                        <input
                                            type="checkbox"
                                            aria-label="Select all on this page"
                                            checked={allSelected}
                                            onChange={() =>
                                                setSelected(
                                                    allSelected ? new Set() : new Set(rows.map((row) => row.id)),
                                                )
                                            }
                                            className="size-4 rounded border-line-strong accent-accent"
                                        />
                                    </th>
                                    <th className="py-2.5 pr-3 font-medium">Company and role</th>
                                    <th className="w-40 px-3 py-2.5 font-medium">Stage</th>
                                    <th className="w-32 px-3 py-2.5 font-medium">Applied</th>
                                    <th className="hidden w-44 px-3 py-2.5 font-medium lg:table-cell">Where</th>
                                    <th className="hidden w-44 px-3 py-2.5 font-medium xl:table-cell">Salary</th>
                                    <th className="w-20 py-2.5 pr-4" />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-line">
                                {rows.map((row) => (
                                    <Row
                                        key={row.id}
                                        row={row}
                                        today={today}
                                        selected={selected.has(row.id)}
                                        onToggle={() => toggle(row.id)}
                                        categoryColor={categories.find((item) => item.id === row.category_id)?.color}
                                        showCategory={!filters.category && categories.length > 0}
                                    />
                                ))}
                            </tbody>
                        </table>
                    </div>

                    <ul className="divide-y divide-line md:hidden">
                        {rows.map((row) => (
                            <li key={row.id} className="flex items-start gap-3 px-4 py-3.5">
                                <Link href={`/applications/${row.id}`} className="min-w-0 flex-1">
                                    <span className="block truncate text-[15px] font-semibold text-ink">
                                        {row.company_name}
                                    </span>
                                    <span className="block truncate text-sm text-muted">{firstLine(row.position)}</span>
                                    <span className="mt-1 block text-xs text-faint">
                                        {row.applied_on
                                            ? `Applied ${relativeDay(row.applied_on, today)}`
                                            : 'Not applied yet'}
                                        {row.interviews > 0 && `, ${plural(row.interviews, 'interview')}`}
                                    </span>
                                </Link>
                                <StatusMenu
                                    track
                                    value={row.status}
                                    align="right"
                                    onChange={(status) => updateStatus(row.id, status)}
                                />
                            </li>
                        ))}
                    </ul>

                    {applications.last_page > 1 && (
                        <div className="flex items-center justify-between border-t border-line px-4 py-3 text-sm text-muted">
                            <span className="tabular-nums">
                                {applications.from}–{applications.to} of {applications.total}
                            </span>
                            <span className="flex gap-2">
                                <PageLink href={applications.prev_page_url} label="Previous">
                                    <ChevronLeft className="size-4" />
                                    Previous
                                </PageLink>
                                <PageLink href={applications.next_page_url} label="Next">
                                    Next
                                    <ChevronRight className="size-4" />
                                </PageLink>
                            </span>
                        </div>
                    )}
                </Card>
            )}

            {selected.size > 0 && (
                <div className="fixed inset-x-0 bottom-20 z-40 flex justify-center px-4 lg:bottom-6">
                    <div className="flex animate-slide items-center gap-1 rounded-sheet bg-surface p-1.5 pl-4 shadow-pop ring-1 ring-line-strong">
                        <span className="mr-2 text-sm font-semibold text-ink tabular-nums">
                            {selected.size} selected
                        </span>
                        <Popover
                            className="bottom-full mt-0 mb-2 w-52"
                            trigger={({ toggle: open }) => (
                                <Button size="sm" variant="ghost" onClick={open}>
                                    Set stage
                                </Button>
                            )}
                        >
                            {(close) => (
                                <>
                                    {STATUSES.map((status) => (
                                        <MenuItem
                                            key={status.key}
                                            onClick={() => {
                                                close();
                                                void bulk('status', { status: status.key });
                                            }}
                                        >
                                            <span className={cx('size-2 rounded-full', status.dot)} />
                                            {status.label}
                                        </MenuItem>
                                    ))}
                                </>
                            )}
                        </Popover>
                        {categories.length > 0 && (
                            <Popover
                                className="bottom-full mt-0 mb-2 w-56"
                                trigger={({ toggle: open }) => (
                                    <Button size="sm" variant="ghost" onClick={open}>
                                        <FolderInput className="size-4" />
                                        Move to
                                    </Button>
                                )}
                            >
                                {(close) => (
                                    <>
                                        {categories.map((item) => (
                                            <MenuItem
                                                key={item.id}
                                                onClick={() => {
                                                    close();
                                                    void bulk('category', { category_id: item.id });
                                                }}
                                            >
                                                <span className={cx('size-2 rounded-full', categoryDot(item.color))} />
                                                <span className="truncate">{item.name}</span>
                                            </MenuItem>
                                        ))}
                                        <div className="my-1 border-t border-line" />
                                        <MenuItem
                                            onClick={() => {
                                                close();
                                                void bulk('category', { category_id: null });
                                            }}
                                        >
                                            No category
                                        </MenuItem>
                                    </>
                                )}
                            </Popover>
                        )}
                        <Button
                            size="sm"
                            variant="ghost"
                            className="text-rose-600 hover:text-rose-600 dark:text-rose-400"
                            onClick={() => void bulk('delete')}
                        >
                            <Trash2 className="size-4" />
                            Delete
                        </Button>
                        <button
                            type="button"
                            aria-label="Clear selection"
                            onClick={() => setSelected(new Set())}
                            className="ml-1 rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
                        >
                            <X className="size-4" />
                        </button>
                    </div>
                </div>
            )}
        </Page>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

interface ScopesProps {
    categories: Category[];
    total: number;
    active: number | null;
    onPick: (id: number | null) => void;
}

/** Categories are separate job searches, so they sit above everything else as the thing you are looking at. */
function Scopes({ categories, total, active, onPick }: ScopesProps) {
    const scopes = [
        { id: null as number | null, name: 'Every search', count: total, color: null as string | null },
        ...categories.map((item) => ({
            id: item.id as number | null,
            name: item.name,
            count: item.job_applications_count ?? 0,
            color: item.color as string | null,
        })),
    ];

    return (
        <div
            className="scrollbar-thin -mx-4 flex items-center gap-1 overflow-x-auto overflow-y-hidden border-b border-line px-4 sm:mx-0 sm:px-0"
            role="tablist"
            aria-label="Category"
        >
            {scopes.map((scope) => {
                const selected = (active ?? null) === scope.id;

                return (
                    <button
                        key={scope.id ?? 'all'}
                        type="button"
                        role="tab"
                        aria-selected={selected}
                        onClick={() => onPick(scope.id)}
                        className={cx(
                            '-mb-px inline-flex shrink-0 items-center gap-2 border-b-2 px-3 py-2.5 text-sm font-semibold transition-colors first:pl-0',
                            selected ? 'border-ink text-ink' : 'border-transparent text-muted hover:text-ink',
                        )}
                    >
                        {scope.color && <span className={cx('size-2 rounded-full', categoryDot(scope.color))} />}
                        {scope.name}
                        <span className="font-medium text-faint tabular-nums">{scope.count}</span>
                    </button>
                );
            })}
            <Link
                href="/settings#categories"
                className="ml-auto shrink-0 py-2.5 pl-4 text-[13px] text-faint hover:text-ink"
            >
                Edit categories
            </Link>
        </div>
    );
}

interface PipelineProps {
    counts: Record<string, number>;
    active: string | null;
    onPick: (status: string | null) => void;
}

/** The whole search as a line with stops. Each stop is also the filter for the applications waiting at it. */
function Pipeline({ counts, active, onPick }: PipelineProps) {
    return (
        <div
            className="scrollbar-thin -mx-4 overflow-x-auto px-4 pb-1 sm:mx-0 sm:px-0"
            role="tablist"
            aria-label="Stage"
        >
            <div className="flex min-w-[58rem] items-stretch">
                <div className="mr-6 flex border-r border-line pr-6">
                    <Stop
                        label="In play"
                        count={counts.active ?? 0}
                        selected={active === 'active'}
                        onClick={() => onPick(active === 'active' ? null : 'active')}
                    />
                </div>

                <div className="flex flex-1">
                    {TRACK.map((key, index) => (
                        <Stop
                            key={key}
                            label={statusMeta(key).label}
                            count={counts[key] ?? 0}
                            selected={active === key}
                            onClick={() => onPick(active === key ? null : key)}
                            line={index === TRACK.length - 1 ? 'end' : 'solid'}
                            dot={statusMeta(key).dot}
                            grow
                        />
                    ))}
                </div>

                <div className="ml-6 flex gap-5 border-l border-line pl-6">
                    {EXITS.map((key) => (
                        <Stop
                            key={key}
                            label={statusMeta(key).label}
                            count={counts[key] ?? 0}
                            selected={active === key}
                            onClick={() => onPick(active === key ? null : key)}
                            dot={statusMeta(key).dot}
                        />
                    ))}
                </div>
            </div>
        </div>
    );
}

interface StopProps {
    label: string;
    count: number;
    selected: boolean;
    onClick: () => void;
    line?: 'solid' | 'end';
    dot?: string;
    grow?: boolean;
}

function Stop({ label, count, selected, onClick, line, dot, grow }: StopProps) {
    return (
        <button
            type="button"
            role="tab"
            aria-selected={selected}
            onClick={onClick}
            className={cx('group block shrink-0 rounded-control text-left', grow && 'min-w-0 flex-1')}
        >
            <span
                className={cx(
                    'display block text-[1.75rem] tabular-nums transition-colors',
                    count === 0 && !selected ? 'text-faint' : 'text-ink',
                )}
            >
                <span className={cx(selected && 'mark')}>{count}</span>
            </span>
            <span className="relative mt-2 block h-2.5">
                {line && (
                    <span
                        className={cx(
                            'absolute top-1/2 left-0 h-px -translate-y-1/2 bg-line-strong',
                            line === 'end' ? 'w-0' : 'right-0',
                        )}
                    />
                )}
                {dot && <span className={cx('absolute top-0 left-0 size-2.5 rounded-full ring-4 ring-canvas', dot)} />}
            </span>
            <span
                className={cx(
                    'mt-1.5 block text-xs whitespace-nowrap transition-colors',
                    selected ? 'font-semibold text-ink' : 'font-medium text-muted group-hover:text-ink',
                )}
            >
                {label}
            </span>
        </button>
    );
}

interface RowProps {
    row: ApplicationSummary;
    today: string;
    selected: boolean;
    onToggle: () => void;
    categoryColor?: string;
    showCategory: boolean;
}

function Row({ row, today, selected, onToggle, categoryColor, showCategory }: RowProps) {
    const positions = lines(row.position);
    const jobUrl = lines(row.job_url)[0];
    const mode = workModeLabel(row.work_mode);

    return (
        <tr
            onClick={() => router.visit(`/applications/${row.id}`)}
            className={cx('group cursor-pointer transition-colors hover:bg-subtle/50', selected && 'bg-accent-soft/60')}
        >
            <td className="py-3.5 pl-4 align-middle" onClick={(event) => event.stopPropagation()}>
                <input
                    type="checkbox"
                    aria-label={`Select ${row.company_name}`}
                    checked={selected}
                    onChange={onToggle}
                    className="size-4 rounded border-line-strong accent-accent"
                />
            </td>
            <td className="py-3.5 pr-3">
                <div className="flex items-baseline gap-2">
                    <Link
                        href={`/applications/${row.id}`}
                        onClick={(event) => event.stopPropagation()}
                        className="truncate text-[15px] font-semibold text-ink"
                    >
                        {row.company_name}
                    </Link>
                    {showCategory && categoryColor && (
                        <span
                            className={cx(
                                'size-1.5 shrink-0 -translate-y-0.5 rounded-full',
                                categoryDot(categoryColor),
                            )}
                        />
                    )}
                    {row.interviews > 0 && (
                        <span className="shrink-0 text-xs text-muted">{plural(row.interviews, 'interview')}</span>
                    )}
                </div>
                <div className="truncate text-[13px] text-muted">
                    {positions[0] ?? '—'}
                    {positions.length > 1 && <span className="text-faint"> and {positions.length - 1} more</span>}
                </div>
            </td>
            <td className="px-3 py-3.5" onClick={(event) => event.stopPropagation()}>
                <StatusMenu track value={row.status} onChange={(status) => updateStatus(row.id, status)} />
            </td>
            <td className="px-3 py-3.5 whitespace-nowrap">
                <div className="text-ink tabular-nums">{formatDate(row.applied_on, today)}</div>
                <div className="text-xs text-faint">{relativeDay(row.applied_on, today)}</div>
            </td>
            <td className="hidden px-3 py-3.5 lg:table-cell">
                <div className="truncate text-ink">{firstLine(row.location) || mode || '—'}</div>
                {row.location && mode && <div className="text-xs text-faint">{mode}</div>}
            </td>
            <td className="hidden px-3 py-3.5 xl:table-cell">
                <span className="line-clamp-2 text-[13px] text-muted">{row.salary ?? '—'}</span>
            </td>
            <td className="py-3.5 pr-4" onClick={(event) => event.stopPropagation()}>
                <div className="flex items-center justify-end gap-0.5">
                    <button
                        type="button"
                        aria-label={row.starred ? 'Remove star' : 'Star'}
                        aria-pressed={row.starred}
                        onClick={() =>
                            router.patch(
                                `/applications/${row.id}/details`,
                                { starred: !row.starred },
                                { preserveScroll: true, preserveState: true },
                            )
                        }
                        className={cx(
                            'rounded-control p-1.5 transition-colors',
                            row.starred
                                ? 'text-amber-500'
                                : 'text-faint opacity-0 group-hover:opacity-100 hover:text-amber-500 focus-visible:opacity-100',
                        )}
                    >
                        <Star className={cx('size-4', row.starred && 'fill-current')} />
                    </button>
                    {jobUrl && /^https?:\/\//i.test(jobUrl) && (
                        <a
                            href={jobUrl}
                            target="_blank"
                            rel="noreferrer noopener"
                            aria-label="Open job posting"
                            title="Open job posting"
                            className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
                        >
                            <ExternalLink className="size-4" />
                        </a>
                    )}
                </div>
            </td>
        </tr>
    );
}

function Reminders({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div>
            <h2 className="mb-1 text-sm font-semibold text-ink">{title}</h2>
            <ul className="divide-y divide-line border-y border-line">{children}</ul>
        </div>
    );
}

interface ReminderProps {
    href: string;
    when: string;
    relative: string;
    primary: string;
    secondary: string;
}

function Reminder({ href, when, relative, primary, secondary }: ReminderProps) {
    return (
        <li>
            <Link href={href} className="group flex items-baseline gap-3 py-2.5 text-sm">
                <span className="w-16 shrink-0 font-semibold text-ink tabular-nums">
                    <span className="mark">{when}</span>
                </span>
                <span className="shrink-0 font-semibold text-ink group-hover:underline">{primary}</span>
                <span className="min-w-0 flex-1 truncate text-muted">{secondary}</span>
                <span className="shrink-0 text-xs text-faint">{relative}</span>
            </Link>
        </li>
    );
}

function PageLink({ href, label, children }: { href: string | null; label: string; children: ReactNode }) {
    if (!href) {
        return (
            <span aria-disabled className={cx(buttonClass('secondary', 'sm'), 'opacity-40')}>
                {children}
            </span>
        );
    }

    return (
        <Link href={href} aria-label={label} className={buttonClass('secondary', 'sm')}>
            {children}
        </Link>
    );
}
