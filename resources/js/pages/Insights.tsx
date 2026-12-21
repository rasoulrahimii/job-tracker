import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Card, EmptyState } from '@/components/ui';
import AppLayout, { Page, PageHeader } from '@/layouts/AppLayout';
import { cx, formatDate, plural, relativeDay } from '@/lib/format';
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
            <Page>
                <PageHeader title="Insights" />
                <Card>
                    <EmptyState title="Nothing to count yet">
                        Once you have a few applications, this page shows how many hear back, where they stall, and how
                        each category is doing.
                    </EmptyState>
                </Card>
            </Page>
        );
    }

    const peak = Math.max(1, ...months.map((month) => month.count));
    const shownStatuses = statuses.filter((status) => status.count > 0);

    return (
        <Page>
            <PageHeader title="Insights" />

            <p className="display max-w-3xl text-2xl leading-[1.2] text-ink sm:text-[2rem]">
                {totals.sent === 0 ? (
                    <>Nothing sent yet. {plural(totals.total, 'application')} saved for later.</>
                ) : (
                    <>
                        Of <Figure>{totals.sent}</Figure> {totals.sent === 1 ? 'application' : 'applications'} sent,{' '}
                        <Figure>{totals.heard_back}</Figure> heard back and <Figure>{totals.interviewed}</Figure>{' '}
                        reached an interview.
                    </>
                )}
            </p>

            <dl className="grid grid-cols-2 border-y border-line sm:grid-cols-3 lg:grid-cols-5 lg:divide-x lg:divide-line">
                <Stat label="Tracked" value={totals.total} hint={`${totals.active} still in play`} />
                <Stat
                    label="Heard back"
                    value={percent(totals.heard_back, totals.sent)}
                    hint={`${totals.heard_back} of ${totals.sent} sent`}
                />
                <Stat
                    label="Got interviews"
                    value={percent(totals.interviewed, totals.sent)}
                    hint={plural(totals.interviewed, 'application')}
                />
                <Stat label="Offers" value={totals.offers} hint={`${percent(totals.offers, totals.sent)} of sent`} />
                <Stat
                    label="No response"
                    value={percent(totals.no_response, totals.sent)}
                    hint={`${totals.no_response} went quiet`}
                />
            </dl>

            <div className="grid gap-x-12 gap-y-10 lg:grid-cols-2">
                <section>
                    <Title>How far they get</Title>
                    <ul className="space-y-3.5">
                        {funnel.map((step) => (
                            <li key={step.key}>
                                <div className="mb-1.5 flex items-baseline justify-between text-sm">
                                    <span className="font-medium text-ink">{step.label}</span>
                                    <span className="text-ink tabular-nums">
                                        {step.count}
                                        <span className="ml-2 inline-block w-10 text-right text-faint">
                                            {percent(step.count, funnel[0].count)}
                                        </span>
                                    </span>
                                </div>
                                <div className="h-2 bg-line">
                                    <div
                                        className="h-full bg-ink"
                                        style={{
                                            width: `${funnel[0].count === 0 ? 0 : Math.max(step.count > 0 ? 1.5 : 0, (step.count / funnel[0].count) * 100)}%`,
                                        }}
                                    />
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>

                <section>
                    <Title>Where they stand now</Title>
                    <div className="flex h-2 gap-px overflow-hidden">
                        {shownStatuses.map((status) => (
                            <div
                                key={status.key}
                                title={`${status.label}: ${status.count}`}
                                className={cx('h-full', statusMeta(status.key).bar)}
                                style={{ width: `${(status.count / totals.total) * 100}%` }}
                            />
                        ))}
                    </div>
                    <ul className="mt-4 grid grid-cols-2 gap-x-8">
                        {shownStatuses.map((status) => (
                            <li key={status.key} className="border-b border-line">
                                <Link
                                    href={`/?status=${status.key}`}
                                    className="group flex items-center gap-2 py-2 text-sm"
                                >
                                    <span className={cx('size-2 rounded-full', statusMeta(status.key).dot)} />
                                    <span className="flex-1 text-ink group-hover:underline">{status.label}</span>
                                    <span className="text-ink tabular-nums">{status.count}</span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>
            </div>

            {months.length > 0 && (
                <section>
                    <Title>Sent per month</Title>
                    <div className="scrollbar-thin overflow-x-auto overflow-y-hidden">
                        <div className="flex h-44 min-w-max items-end gap-1.5 pt-5">
                            {months.map((month, index) => {
                                const [year, number] = month.key.split('-');
                                const previousYear = months[index - 1]?.key.split('-')[0];

                                if (month.label === 'gap') {
                                    return (
                                        <div
                                            key={month.key}
                                            className="flex h-full w-10 flex-col items-center justify-end gap-1.5"
                                            title="Quiet months"
                                        >
                                            <span className="text-faint">⋯</span>
                                            <span className="text-[11px] leading-none text-transparent">.</span>
                                        </div>
                                    );
                                }

                                return (
                                    <div
                                        key={month.key}
                                        className="flex h-full w-10 flex-col items-center justify-end gap-1.5"
                                    >
                                        <span className="text-xs font-medium text-ink tabular-nums">
                                            {month.count || ''}
                                        </span>
                                        <div
                                            title={`${MONTHS[Number(number) - 1]} ${year}: ${month.count}`}
                                            className={cx('w-full', month.count > 0 ? 'bg-ink' : 'bg-line')}
                                            style={{
                                                height:
                                                    month.count > 0
                                                        ? `${Math.max(4, (month.count / peak) * 100)}%`
                                                        : '2px',
                                            }}
                                        />
                                        <span className="text-[11px] leading-none text-muted">
                                            {MONTHS[Number(number) - 1]}
                                            {year !== previousYear && (
                                                <span className="block pt-0.5 text-[10px] text-faint">{year}</span>
                                            )}
                                        </span>
                                    </div>
                                );
                            })}
                        </div>
                    </div>
                </section>
            )}

            <section>
                <Title>By category</Title>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-y border-line text-[13px] text-muted">
                                <th className="py-2.5 pr-3 font-medium">Category</th>
                                <th className="px-3 py-2.5 text-right font-medium">Tracked</th>
                                <th className="px-3 py-2.5 text-right font-medium">In play</th>
                                <th className="px-3 py-2.5 text-right font-medium">Interviews</th>
                                <th className="px-3 py-2.5 text-right font-medium">Offers</th>
                                <th className="py-2.5 pl-3 text-right font-medium">Rejected</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line border-b border-line">
                            {categories.map((category) => (
                                <tr key={category.id ?? 'none'}>
                                    <td className="py-3 pr-3">
                                        <span className="inline-flex items-center gap-2 font-semibold text-ink">
                                            <span className={cx('size-2 rounded-full', categoryDot(category.color))} />
                                            {category.id ? (
                                                <Link href={`/?category=${category.id}`} className="hover:underline">
                                                    {category.name}
                                                </Link>
                                            ) : (
                                                category.name
                                            )}
                                        </span>
                                    </td>
                                    <td className="px-3 py-3 text-right tabular-nums">{category.total}</td>
                                    <td className="px-3 py-3 text-right tabular-nums">{category.active}</td>
                                    <td className="px-3 py-3 text-right tabular-nums">
                                        {category.interviewed}
                                        <span className="ml-2 inline-block w-10 text-faint">
                                            {percent(category.interviewed, category.total)}
                                        </span>
                                    </td>
                                    <td className="px-3 py-3 text-right tabular-nums">{category.offers}</td>
                                    <td className="py-3 pl-3 text-right tabular-nums">{category.rejected}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </section>

            <div className="grid gap-x-12 gap-y-10 lg:grid-cols-3">
                <section>
                    <Title>Work mode</Title>
                    <Bars items={work_modes.filter((item) => item.count > 0)} />
                </section>
                <section>
                    <Title>Where you found them</Title>
                    {sources.length > 0 ? (
                        <Bars items={sources} />
                    ) : (
                        <p className="text-sm text-muted">No sources recorded.</p>
                    )}
                </section>
                <section>
                    <Title>Recent activity</Title>
                    {recent.length === 0 ? (
                        <p className="text-sm text-muted">Timeline entries show up here.</p>
                    ) : (
                        <ul className="divide-y divide-line border-y border-line">
                            {recent.map((event) => {
                                const kind = eventKindMeta(event.kind);

                                return (
                                    <li key={event.id}>
                                        <Link
                                            href={`/applications/${event.application_id}`}
                                            className="group flex items-baseline gap-2.5 py-2"
                                        >
                                            <span className="min-w-0 flex-1 truncate text-sm">
                                                <span className="font-semibold text-ink group-hover:underline">
                                                    {event.company_name}
                                                </span>{' '}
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
                </section>
            </div>
        </Page>
    );
}

Insights.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Figure({ children }: { children: ReactNode }) {
    return <span className="mark-inline tabular-nums">{children}</span>;
}

function Title({ children }: { children: ReactNode }) {
    return <h2 className="display mb-4 text-xl text-ink">{children}</h2>;
}

function Stat({ label, value, hint }: { label: string; value: number | string; hint: string }) {
    return (
        <div className="py-4 lg:px-5 lg:first:pl-0">
            <dt className="text-[13px] text-muted">{label}</dt>
            <dd className="display mt-1 text-[2rem] text-ink tabular-nums">{value}</dd>
            <dd className="mt-1 text-xs text-faint">{hint}</dd>
        </div>
    );
}

function Bars({ items }: { items: Count[] }) {
    const peak = Math.max(1, ...items.map((item) => item.count));

    return (
        <ul className="space-y-3">
            {items.map((item) => (
                <li key={item.key}>
                    <div className="mb-1 flex items-baseline justify-between gap-3 text-sm">
                        <span className="truncate text-ink">{item.label}</span>
                        <span className="text-ink tabular-nums">{item.count}</span>
                    </div>
                    <div className="h-1.5 bg-line">
                        <div className="h-full bg-ink" style={{ width: `${(item.count / peak) * 100}%` }} />
                    </div>
                </li>
            ))}
        </ul>
    );
}
