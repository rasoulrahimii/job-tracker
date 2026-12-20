import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowUpDown,
    BellRing,
    CalendarClock,
    ChevronLeft,
    ChevronRight,
    ExternalLink,
    FolderInput,
    Inbox,
    MapPin,
    MessagesSquare,
    Plus,
    Search,
    SearchX,
    Sparkles,
    Star,
    Trash2,
    Upload,
    X,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useMemo, useRef, useState } from 'react';

import { confirm } from '@/components/confirm';
import { StatusMenu, updateStatus } from '@/components/status';
import { Avatar, Button, buttonClass, Card, EmptyState, Kbd, MenuItem, Popover, Select } from '@/components/ui';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import { cx, firstLine, formatDate, lines, plural, relativeDay } from '@/lib/format';
import { categoryDot, eventKindMeta, STATUSES, WORK_MODES, workModeLabel } from '@/lib/statuses';
import type { Activity, ApplicationSummary, Filters, Paginated, SharedProps } from '@/types';

interface Props {
    applications: Paginated<ApplicationSummary>;
    filters: Filters;
    counts: Record<string, number>;
    follow_ups: ApplicationSummary[];
    upcoming: Activity[];
}

type FilterPatch = Partial<Record<keyof Filters, string | number | boolean | null>>;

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
    const filtering = Boolean(
        filters.q || filters.category || filters.status || filters.work_mode || filters.starred || filters.sort,
    );
    const category = categories.find((item) => item.id === filters.category);

    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            const target = event.target as HTMLElement;
            const typing = target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT';

            if ((event.key === '/' && !typing) || (event.key === 'k' && (event.metaKey || event.ctrlKey))) {
                event.preventDefault();
                searchInput.current?.focus();
                searchInput.current?.select();
            }
        };

        document.addEventListener('keydown', onKey);

        return () => document.removeEventListener('keydown', onKey);
    }, []);

    useEffect(() => {
        setSelected(new Set());
    }, [applications]);

    function onSearch(value: string) {
        setSearch(value);
        window.clearTimeout(debounce.current);
        debounce.current = window.setTimeout(() => visit(filters, { q: value.trim() || null }), 220);
    }

    function clearFilters() {
        setSearch('');
        router.get('/', {}, { preserveState: true, replace: true });
    }

    const tabs = useMemo(
        () => [
            { key: null as string | null, label: 'All', count: counts.all ?? 0, dot: '' },
            { key: 'active', label: 'Active', count: counts.active ?? 0, dot: '' },
            ...STATUSES.filter((status) => (counts[status.key] ?? 0) > 0 || filters.status === status.key).map(
                (status) => ({
                    key: status.key as string | null,
                    label: status.label,
                    count: counts[status.key] ?? 0,
                    dot: status.dot,
                }),
            ),
        ],
        [counts, filters.status],
    );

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
                body: 'Their timelines are deleted too. This cannot be undone.',
            }))
        ) {
            return;
        }

        router.post('/applications/bulk', { ids: [...selected], action, ...extra }, { preserveScroll: true });
    }

    return (
        <div className="mx-auto max-w-7xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <PageHeader
                title={category ? category.name : 'Applications'}
                subtitle={
                    !hasAny
                        ? 'Every job you apply to, in one place.'
                        : filtering
                          ? `${plural(applications.total, 'application')} ${applications.total === 1 ? 'matches' : 'match'}`
                          : `${plural(counts.all ?? 0, 'application')} · ${counts.active ?? 0} active`
                }
                actions={
                    <span className="hidden sm:block">
                        <Link href="/applications/create" className={buttonClass('primary')}>
                            <Plus className="size-4" />
                            New application
                        </Link>
                    </span>
                }
            />

            {(follow_ups.length > 0 || upcoming.length > 0) && !filtering && (
                <div className="grid gap-3 md:grid-cols-2">
                    {upcoming.length > 0 && (
                        <Reminders
                            icon={<CalendarClock className="size-4" />}
                            title="Coming up"
                            tone="text-violet-600 dark:text-violet-300"
                        >
                            {upcoming.map((event) => (
                                <ReminderLink
                                    key={event.id}
                                    href={`/applications/${event.application_id}`}
                                    primary={event.company_name}
                                    secondary={event.title ?? eventKindMeta(event.kind).label}
                                    when={`${formatDate(event.happened_on, today)} · ${relativeDay(event.happened_on, today)}`}
                                />
                            ))}
                        </Reminders>
                    )}
                    {follow_ups.length > 0 && (
                        <Reminders
                            icon={<BellRing className="size-4" />}
                            title="Follow up"
                            tone="text-amber-600 dark:text-amber-300"
                        >
                            {follow_ups.map((application) => (
                                <ReminderLink
                                    key={application.id}
                                    href={`/applications/${application.id}`}
                                    primary={application.company_name}
                                    secondary={firstLine(application.position)}
                                    when={relativeDay(application.follow_up_on, today)}
                                />
                            ))}
                        </Reminders>
                    )}
                </div>
            )}

            {hasAny && (
                <div className="space-y-3">
                    <div className="flex flex-wrap items-center gap-2">
                        <div className="relative min-w-56 flex-1">
                            <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-faint" />
                            <input
                                ref={searchInput}
                                type="search"
                                value={search}
                                onChange={(event) => onSearch(event.target.value)}
                                placeholder="Search companies, roles, notes, job postings, interviews…"
                                aria-label="Search applications"
                                className="h-10 w-full rounded-xl bg-surface pr-14 pl-9 text-sm text-ink shadow-card ring-1 ring-line placeholder:text-faint focus:ring-2 focus:ring-accent focus:outline-none [&::-webkit-search-cancel-button]:hidden"
                            />
                            <span className="pointer-events-none absolute top-1/2 right-3 hidden -translate-y-1/2 sm:block">
                                {search ? null : <Kbd>/</Kbd>}
                            </span>
                            {search && (
                                <button
                                    type="button"
                                    aria-label="Clear search"
                                    onClick={() => onSearch('')}
                                    className="absolute top-1/2 right-2.5 -translate-y-1/2 rounded-md p-1 text-faint hover:bg-subtle hover:text-ink"
                                >
                                    <X className="size-4" />
                                </button>
                            )}
                        </div>

                        {categories.length > 0 && (
                            <Select
                                aria-label="Category"
                                variant="filter"
                                width="w-52"
                                value={filters.category ?? ''}
                                onChange={(event) => visit(filters, { category: event.target.value || null })}
                            >
                                <option value="">All categories</option>
                                {categories.map((item) => (
                                    <option key={item.id} value={item.id}>
                                        {item.name}
                                    </option>
                                ))}
                            </Select>
                        )}

                        <Select
                            aria-label="Work mode"
                            variant="filter"
                            width="w-44"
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
                            title="Only starred"
                            onClick={() => visit(filters, { starred: filters.starred ? null : true })}
                            className={cx(
                                'flex size-10 items-center justify-center rounded-xl bg-surface shadow-card ring-1 ring-line transition-colors',
                                filters.starred ? 'text-amber-500' : 'text-faint hover:text-ink',
                            )}
                        >
                            <Star className={cx('size-4', filters.starred && 'fill-current')} />
                        </button>

                        <Popover
                            align="right"
                            trigger={({ toggle: open }) => (
                                <button
                                    type="button"
                                    onClick={open}
                                    title="Sort"
                                    aria-label="Sort"
                                    className="flex size-10 items-center justify-center rounded-xl bg-surface text-muted shadow-card ring-1 ring-line hover:text-ink"
                                >
                                    <ArrowUpDown className="size-4" />
                                </button>
                            )}
                        >
                            {(close) => (
                                <>
                                    {[
                                        { key: null, label: 'Newest first' },
                                        { key: 'oldest', label: 'Oldest first' },
                                        { key: 'updated', label: 'Recently updated' },
                                        { key: 'company', label: 'Company A–Z' },
                                    ].map((option) => (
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
                    </div>

                    <div
                        className="scrollbar-thin -mx-4 flex gap-1.5 overflow-x-auto px-4 pb-1 sm:mx-0 sm:flex-wrap sm:px-0"
                        role="tablist"
                        aria-label="Status"
                    >
                        {tabs.map((tab) => {
                            const active = (filters.status ?? null) === tab.key;

                            return (
                                <button
                                    key={tab.label}
                                    type="button"
                                    role="tab"
                                    aria-selected={active}
                                    onClick={() => visit(filters, { status: tab.key })}
                                    className={cx(
                                        'inline-flex shrink-0 items-center gap-1.5 rounded-full px-3 py-1.5 text-[13px] font-medium transition-colors',
                                        active
                                            ? 'bg-ink text-canvas'
                                            : 'bg-surface text-muted ring-1 ring-line hover:text-ink',
                                    )}
                                >
                                    {tab.dot && <span className={cx('size-1.5 rounded-full', tab.dot)} />}
                                    {tab.label}
                                    <span className={cx('tabular-nums', active ? 'opacity-70' : 'text-faint')}>
                                        {tab.count}
                                    </span>
                                </button>
                            );
                        })}
                        {filtering && (
                            <button
                                type="button"
                                onClick={clearFilters}
                                className="inline-flex shrink-0 items-center gap-1 rounded-full px-2.5 py-1.5 text-[13px] font-medium text-accent hover:bg-accent-soft"
                            >
                                <X className="size-3.5" />
                                Clear filters
                            </button>
                        )}
                    </div>
                </div>
            )}

            {!hasAny ? (
                <Card>
                    <EmptyState
                        icon={<Inbox className="size-6" />}
                        title="No applications yet"
                        action={
                            <div className="flex flex-wrap justify-center gap-2">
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
                            ? 'Add applications one by one, or bring in your spreadsheet. Everything you enter stays in this browser: nothing is uploaded, and there is no account.'
                            : 'Add applications one by one, or bring your existing spreadsheet in with the importer.'}
                    </EmptyState>
                </Card>
            ) : rows.length === 0 ? (
                <Card>
                    <EmptyState
                        icon={<SearchX className="size-6" />}
                        title="Nothing matches"
                        action={
                            <Button variant="secondary" onClick={clearFilters}>
                                Clear filters
                            </Button>
                        }
                    >
                        Try fewer words or a different filter. Search looks through companies, roles, notes, cover
                        letters, job postings and timeline entries.
                    </EmptyState>
                </Card>
            ) : (
                <Card className="overflow-hidden">
                    <div className="hidden md:block">
                        <table className="w-full table-fixed text-left text-sm">
                            <thead>
                                <tr className="border-b border-line text-xs font-medium text-faint">
                                    <th className="w-10 py-2.5 pl-4">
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
                                    <th className="py-2.5 pr-3 font-medium">Company &amp; role</th>
                                    <th className="w-36 px-3 py-2.5 font-medium">Status</th>
                                    <th className="w-28 px-3 py-2.5 font-medium">Applied</th>
                                    <th className="hidden w-44 px-3 py-2.5 font-medium lg:table-cell">Where</th>
                                    <th className="hidden w-48 px-3 py-2.5 font-medium xl:table-cell">Salary</th>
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
                            <li key={row.id} className="flex items-start gap-3 px-4 py-3">
                                <Avatar name={row.company_name} />
                                <Link href={`/applications/${row.id}`} className="min-w-0 flex-1">
                                    <span className="block truncate font-medium text-ink">{row.company_name}</span>
                                    <span className="block truncate text-sm text-muted">{firstLine(row.position)}</span>
                                    <span className="mt-1 block text-xs text-faint">
                                        {row.applied_on
                                            ? `Applied ${relativeDay(row.applied_on, today)}`
                                            : 'Not applied yet'}
                                        {row.interviews > 0 && ` · ${plural(row.interviews, 'interview')}`}
                                    </span>
                                </Link>
                                <StatusMenu
                                    value={row.status}
                                    align="right"
                                    onChange={(status) => updateStatus(row.id, status)}
                                />
                            </li>
                        ))}
                    </ul>

                    {applications.last_page > 1 && (
                        <div className="flex items-center justify-between border-t border-line px-4 py-3 text-sm text-muted">
                            <span>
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
                <div className="fixed inset-x-0 bottom-5 z-40 flex justify-center px-4 lg:pl-60">
                    <div className="flex animate-slide items-center gap-1 rounded-2xl bg-surface p-1.5 pl-4 shadow-pop ring-1 ring-line-strong">
                        <span className="mr-2 text-sm font-medium text-ink">{selected.size} selected</span>
                        <Popover
                            className="bottom-full mt-0 mb-2 w-52"
                            trigger={({ toggle: open }) => (
                                <Button size="sm" variant="ghost" onClick={open}>
                                    Set status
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
                            className="ml-1 rounded-lg p-1.5 text-faint hover:bg-subtle hover:text-ink"
                        >
                            <X className="size-4" />
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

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
            className={cx('group cursor-pointer transition-colors hover:bg-subtle/60', selected && 'bg-accent-soft/50')}
        >
            <td className="py-3 pl-4 align-middle" onClick={(event) => event.stopPropagation()}>
                <input
                    type="checkbox"
                    aria-label={`Select ${row.company_name}`}
                    checked={selected}
                    onChange={onToggle}
                    className="size-4 rounded border-line-strong accent-accent"
                />
            </td>
            <td className="py-3 pr-3">
                <div className="flex items-center gap-3">
                    <Avatar name={row.company_name} />
                    <div className="min-w-0">
                        <div className="flex items-center gap-1.5">
                            {showCategory && categoryColor && (
                                <span className={cx('size-1.5 shrink-0 rounded-full', categoryDot(categoryColor))} />
                            )}
                            <Link
                                href={`/applications/${row.id}`}
                                onClick={(event) => event.stopPropagation()}
                                className="truncate font-medium text-ink group-hover:text-accent"
                            >
                                {row.company_name}
                            </Link>
                            {row.interviews > 0 && (
                                <span
                                    title={plural(row.interviews, 'interview')}
                                    className="inline-flex shrink-0 items-center gap-0.5 rounded-full bg-violet-50 px-1.5 py-px text-[11px] font-medium text-violet-700 dark:bg-violet-400/10 dark:text-violet-300"
                                >
                                    <MessagesSquare className="size-3" />
                                    {row.interviews}
                                </span>
                            )}
                        </div>
                        <div className="truncate text-[13px] text-muted">
                            {positions[0] ?? '—'}
                            {positions.length > 1 && <span className="text-faint"> +{positions.length - 1} more</span>}
                        </div>
                    </div>
                </div>
            </td>
            <td className="px-3 py-3" onClick={(event) => event.stopPropagation()}>
                <StatusMenu value={row.status} onChange={(status) => updateStatus(row.id, status)} />
            </td>
            <td className="px-3 py-3 whitespace-nowrap">
                <div className="text-ink">{formatDate(row.applied_on, today)}</div>
                <div className="text-xs text-faint">{relativeDay(row.applied_on, today)}</div>
            </td>
            <td className="hidden px-3 py-3 lg:table-cell">
                <div className="flex items-center gap-1 truncate text-muted">
                    {row.location && <MapPin className="size-3.5 shrink-0 text-faint" />}
                    <span className="truncate">{firstLine(row.location) || mode || '—'}</span>
                </div>
                {row.location && mode && <div className="text-xs text-faint">{mode}</div>}
            </td>
            <td className="hidden px-3 py-3 xl:table-cell">
                <span className="line-clamp-2 text-[13px] text-muted">{row.salary ?? '—'}</span>
            </td>
            <td className="py-3 pr-4" onClick={(event) => event.stopPropagation()}>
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
                            'rounded-md p-1.5 transition-colors',
                            row.starred
                                ? 'text-amber-500'
                                : 'text-faint opacity-0 group-hover:opacity-100 hover:text-amber-500 focus:opacity-100',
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
                            className="rounded-md p-1.5 text-faint hover:bg-subtle hover:text-ink"
                        >
                            <ExternalLink className="size-4" />
                        </a>
                    )}
                </div>
            </td>
        </tr>
    );
}

function Reminders({
    icon,
    title,
    tone,
    children,
}: {
    icon: ReactNode;
    title: string;
    tone: string;
    children: ReactNode;
}) {
    return (
        <Card className="p-4">
            <h2 className={cx('mb-2 flex items-center gap-2 text-sm font-semibold', tone)}>
                {icon}
                {title}
            </h2>
            <ul className="-mx-2">{children}</ul>
        </Card>
    );
}

function ReminderLink({
    href,
    primary,
    secondary,
    when,
}: {
    href: string;
    primary: string;
    secondary: string;
    when: string;
}) {
    return (
        <li>
            <Link href={href} className="flex items-baseline gap-2 rounded-lg px-2 py-1.5 text-sm hover:bg-subtle">
                <span className="shrink-0 font-medium text-ink">{primary}</span>
                <span className="min-w-0 flex-1 truncate text-muted">{secondary}</span>
                <span className="shrink-0 text-xs text-faint">{when}</span>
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
