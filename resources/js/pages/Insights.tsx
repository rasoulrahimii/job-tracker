import { Link, usePage } from '@inertiajs/react';
import { BarChart3 } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card, EmptyState } from '@/components/ui';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import { cx, formatDate, relativeDay } from '@/lib/format';
import { categoryDot, eventKindMeta, statusMeta } from '@/lib/statuses';
import type { Activity, SharedProps } from '@/types';

interface Count {
    key: string;
    label: string;
    count: number;
}

interface CategoryStats {
    id: number | null;
    name: string;
    color: string;
    total: number;
    active: number;
    interviewed: number;
    offers: number;
    rejected: number;
}

interface Props {
    totals: {
        total: number;
        sent: number;
        active: number;
        heard_back: number;
        interviewed: number;
        offers: number;
        rejected: number;
        no_response: number;
    };
    funnel: Count[];
    statuses: Count[];
    months: Count[];
    categories: CategoryStats[];
    work_modes: Count[];
    sources: Count[];
    recent: Activity[];
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

function percent(part: number, whole: number): string {
    return whole === 0 ? '0%' : `${Math.round((part / whole) * 100)}%`;
}

export default function Insights({ totals, funnel, statuses, months, categories, work_modes, sources, recent }: Props) {
    const { today } = usePage<SharedProps>().props;

    if (totals.total === 0) {
        return (
            <div className="mx-auto max-w-7xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
                <PageHeader title="Insights" />
                <Card>
                    <EmptyState icon={<BarChart3 className="size-6" />} title="Nothing to chart yet">
                        Once you have a few applications, this page shows your response rate, where applications stall,
                        and how each category is doing.
                    </EmptyState>
                </Card>
            </div>
        );
    }

    const peak = Math.max(1, ...months.map((month) => month.count));
    const shownStatuses = statuses.filter((status) => status.count > 0);

    return (
        <div className="mx-auto max-w-7xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <PageHeader title="Insights" subtitle="How your search is going, across every category." />

            <div className="grid grid-cols-2 gap-3 lg:grid-cols-5">
                <Stat label="Applications" value={totals.total} hint={`${totals.active} still active`} />
                <Stat
                    label="Heard back"
                    value={percent(totals.heard_back, totals.sent)}
                    hint={`${totals.heard_back} of ${totals.sent} sent`}
                />
                <Stat
                    label="Got interviews"
                    value={percent(totals.interviewed, totals.sent)}
                    hint={`${totals.interviewed} applications`}
                />
                <Stat label="Offers" value={totals.offers} hint={percent(totals.offers, totals.sent) + ' of sent'} />
                <Stat
                    label="No response"
                    value={percent(totals.no_response, totals.sent)}
                    hint={`${totals.no_response} went quiet`}
                />
            </div>

            <div className="grid gap-5 lg:grid-cols-2">
                <Card className="p-5">
                    <Title>Funnel</Title>
                    <ul className="space-y-3">
                        {funnel.map((step) => (
                            <li key={step.key}>
                                <div className="mb-1 flex items-baseline justify-between text-sm">
                                    <span className="text-ink">{step.label}</span>
                                    <span className="text-muted tabular-nums">
                                        {step.count}{' '}
                                        <span className="text-faint">· {percent(step.count, funnel[0].count)}</span>
                                    </span>
                                </div>
                                <div className="h-2.5 overflow-hidden rounded-full bg-subtle">
                                    <div
                                        className="h-full rounded-full bg-accent"
                                        style={{
                                            width: `${funnel[0].count === 0 ? 0 : Math.max(step.count > 0 ? 1.5 : 0, (step.count / funnel[0].count) * 100)}%`,
                                        }}
                                    />
                                </div>
                            </li>
                        ))}
                    </ul>
                </Card>

                <Card className="p-5">
                    <Title>Where applications stand</Title>
                    <div className="flex h-3 overflow-hidden rounded-full bg-subtle">
                        {shownStatuses.map((status) => (
                            <div
                                key={status.key}
                                title={`${status.label}: ${status.count}`}
                                className={cx('h-full', statusMeta(status.key).bar)}
                                style={{ width: `${(status.count / totals.total) * 100}%` }}
                            />
                        ))}
                    </div>
                    <ul className="mt-4 grid grid-cols-2 gap-x-6 gap-y-2">
                        {shownStatuses.map((status) => (
                            <li key={status.key}>
                                <Link
                                    href={`/?status=${status.key}`}
                                    className="flex items-center gap-2 rounded-md text-sm hover:text-accent"
                                >
                                    <span className={cx('size-2 rounded-full', statusMeta(status.key).dot)} />
                                    <span className="flex-1 text-ink">{status.label}</span>
                                    <span className="text-muted tabular-nums">{status.count}</span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                </Card>
            </div>

            {months.length > 0 && (
                <Card className="p-5">
                    <Title>Applications per month</Title>
                    <div className="scrollbar-thin overflow-x-auto overflow-y-hidden">
                        <div className="flex h-44 min-w-max items-end gap-2 pt-5">
                            {months.map((month, index) => {
                                const [year, number] = month.key.split('-');
                                const previousYear = months[index - 1]?.key.split('-')[0];

                                if (month.label === 'gap') {
                                    return (
                                        <div
                                            key={month.key}
                                            className="flex h-full w-9 flex-col items-center justify-end gap-1.5"
                                            title="Quiet months"
                                        >
                                            <span className="text-faint">⋯</span>
                                            <span className="text-[11px] leading-none text-transparent">·</span>
                                        </div>
                                    );
                                }

                                return (
                                    <div
                                        key={month.key}
                                        className="flex h-full w-9 flex-col items-center justify-end gap-1.5"
                                    >
                                        <span className="text-[11px] text-muted tabular-nums">{month.count || ''}</span>
                                        <div
                                            title={`${MONTHS[Number(number) - 1]} ${year}: ${month.count}`}
                                            className={cx(
                                                'w-full rounded-t-md',
                                                month.count > 0 ? 'bg-accent' : 'bg-line',
                                            )}
                                            style={{
                                                height:
                                                    month.count > 0
                                                        ? `${Math.max(4, (month.count / peak) * 100)}%`
                                                        : '2px',
                                            }}
                                        />
                                        <span className="text-[11px] leading-none text-faint">
                                            {MONTHS[Number(number) - 1]}
                                            {year !== previousYear && (
                                                <span className="block pt-0.5 text-[10px]">{year}</span>
                                            )}
                                        </span>
                                    </div>
                                );
                            })}
                        </div>
                    </div>
                </Card>
            )}

            <Card className="overflow-hidden">
                <div className="px-5 pt-5">
                    <Title>By category</Title>
                </div>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-y border-line text-xs font-medium text-faint">
                                <th className="px-5 py-2 font-medium">Category</th>
                                <th className="px-3 py-2 text-right font-medium">Applications</th>
                                <th className="px-3 py-2 text-right font-medium">Active</th>
                                <th className="px-3 py-2 text-right font-medium">Interviews</th>
                                <th className="px-3 py-2 text-right font-medium">Offers</th>
                                <th className="px-5 py-2 text-right font-medium">Rejected</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {categories.map((category) => (
                                <tr key={category.id ?? 'none'}>
                                    <td className="px-5 py-2.5">
                                        <span className="inline-flex items-center gap-2 font-medium text-ink">
                                            <span className={cx('size-2 rounded-full', categoryDot(category.color))} />
                                            {category.id ? (
                                                <Link href={`/?category=${category.id}`} className="hover:text-accent">
                                                    {category.name}
                                                </Link>
                                            ) : (
                                                category.name
                                            )}
                                        </span>
                                    </td>
                                    <td className="px-3 py-2.5 text-right tabular-nums">{category.total}</td>
                                    <td className="px-3 py-2.5 text-right tabular-nums">{category.active}</td>
                                    <td className="px-3 py-2.5 text-right tabular-nums">
                                        {category.interviewed}{' '}
                                        <span className="text-faint">
                                            · {percent(category.interviewed, category.total)}
                                        </span>
                                    </td>
                                    <td className="px-3 py-2.5 text-right tabular-nums">{category.offers}</td>
                                    <td className="px-5 py-2.5 text-right tabular-nums">{category.rejected}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </Card>

            <div className="grid gap-5 lg:grid-cols-3">
                <Card className="p-5">
                    <Title>Work mode</Title>
                    <Bars items={work_modes.filter((item) => item.count > 0)} />
                </Card>
                <Card className="p-5">
                    <Title>Where you found them</Title>
                    {sources.length > 0 ? (
                        <Bars items={sources} />
                    ) : (
                        <p className="text-sm text-muted">No sources recorded.</p>
                    )}
                </Card>
                <Card className="p-5">
                    <Title>Recent activity</Title>
                    {recent.length === 0 ? (
                        <p className="text-sm text-muted">Timeline entries will show up here.</p>
                    ) : (
                        <ul className="-mx-2 space-y-0.5">
                            {recent.map((event) => {
                                const kind = eventKindMeta(event.kind);

                                return (
                                    <li key={event.id}>
                                        <Link
                                            href={`/applications/${event.application_id}`}
                                            className="flex items-center gap-2.5 rounded-lg px-2 py-1.5 hover:bg-subtle"
                                        >
                                            <span
                                                className={cx(
                                                    'flex size-6 shrink-0 items-center justify-center rounded-full',
                                                    kind.tone,
                                                )}
                                            >
                                                <kind.icon className="size-3.5" />
                                            </span>
                                            <span className="min-w-0 flex-1 truncate text-sm">
                                                <span className="font-medium text-ink">{event.company_name}</span>{' '}
                                                <span className="text-muted">{event.title ?? kind.label}</span>
                                            </span>
                                            <span
                                                className="shrink-0 text-xs text-faint"
                                                title={formatDate(event.happened_on, today)}
                                            >
                                                {relativeDay(event.happened_on, today)}
                                            </span>
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </Card>
            </div>
        </div>
    );
}

Insights.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Title({ children }: { children: ReactNode }) {
    return <h2 className="mb-4 text-sm font-semibold text-ink">{children}</h2>;
}

function Stat({ label, value, hint }: { label: string; value: number | string; hint: string }) {
    return (
        <Card className="p-4">
            <div className="text-xs font-medium text-faint">{label}</div>
            <div className="mt-1 text-2xl font-semibold tracking-tight text-ink tabular-nums">{value}</div>
            <div className="mt-0.5 text-xs text-muted">{hint}</div>
        </Card>
    );
}

function Bars({ items }: { items: Count[] }) {
    const peak = Math.max(1, ...items.map((item) => item.count));

    return (
        <ul className="space-y-2.5">
            {items.map((item) => (
                <li key={item.key}>
                    <div className="mb-1 flex items-baseline justify-between gap-3 text-sm">
                        <span className="truncate text-ink">{item.label}</span>
                        <span className="text-muted tabular-nums">{item.count}</span>
                    </div>
                    <div className="h-1.5 overflow-hidden rounded-full bg-subtle">
                        <div
                            className="h-full rounded-full bg-accent/80"
                            style={{ width: `${(item.count / peak) * 100}%` }}
                        />
                    </div>
                </li>
            ))}
        </ul>
    );
}
