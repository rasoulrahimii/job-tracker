import { Link, router, usePage } from '@inertiajs/react';
import { Check, ChevronLeft, ExternalLink, Globe, MoreHorizontal, Pencil, Star, Trash2 } from 'lucide-react';
import type { ReactNode } from 'react';
import { useState } from 'react';

import Attachments from '@/components/Attachments';
import { confirm } from '@/components/confirm';
import DatePicker from '@/components/DatePicker';
import { updateStatus } from '@/components/status';
import Timeline from '@/components/Timeline';
import { StageLine } from '@/components/track';
import { Button, buttonClass, Card, MenuItem, Popover, Textarea } from '@/components/ui';
import AppLayout, { Page } from '@/layouts/AppLayout';
import { cx, formatDate, hostname, isUrl, lines, relativeDay } from '@/lib/format';
import { categoryDot, workModeLabel } from '@/lib/statuses';
import type { Application, Category, SharedProps } from '@/types';

interface Props {
    application: Application;
    categories: Category[];
}

type TextField = 'notes' | 'cover_letter' | 'job_description';

const TEXT_TABS: Array<{ key: TextField; label: string; empty: string; placeholder: string }> = [
    {
        key: 'notes',
        label: 'Notes',
        empty: 'No notes yet. Keep application answers, contacts and impressions here.',
        placeholder: 'Application questions and your answers, contacts, impressions…',
    },
    {
        key: 'cover_letter',
        label: 'Cover letter',
        empty: 'No cover letter saved.',
        placeholder: 'Paste the cover letter you sent.',
    },
    {
        key: 'job_description',
        label: 'Job posting',
        empty: 'No copy of the job posting. Postings disappear, so paste the text here to keep it searchable.',
        placeholder: 'Paste the full job description.',
    },
];

function patch(
    application: Application,
    data: Record<string, string | number | boolean | null>,
    onSuccess?: () => void,
) {
    router.patch(`/applications/${application.id}/details`, data, {
        preserveScroll: true,
        preserveState: true,
        onSuccess,
    });
}

export default function Show({ application, categories }: Props) {
    const { today } = usePage<SharedProps>().props;
    const positions = lines(application.position);
    const jobLinks = lines(application.job_url);
    const mode = workModeLabel(application.work_mode);
    const followUpDue = application.follow_up_on !== null && application.follow_up_on <= today;
    const firstFilled = TEXT_TABS.find((tab) => application[tab.key])?.key ?? 'notes';
    const [tab, setTab] = useState<TextField>(firstFilled);

    return (
        <Page>
            <Link
                href="/"
                className="-ml-1 inline-flex items-center gap-1 text-sm font-medium text-muted hover:text-ink"
            >
                <ChevronLeft className="size-4" />
                Applications
            </Link>

            <header className="flex flex-wrap items-start justify-between gap-x-6 gap-y-4">
                <div className="min-w-0 flex-1">
                    <h1 className="display text-[2rem] text-ink sm:text-[2.75rem]">{application.company_name}</h1>
                    <div className="mt-2 space-y-0.5 text-[17px] text-muted">
                        {positions.map((position) => (
                            <p key={position}>{position}</p>
                        ))}
                    </div>
                </div>
                <div className="flex items-center gap-1.5">
                    <button
                        type="button"
                        aria-label={application.starred ? 'Remove star' : 'Star'}
                        aria-pressed={application.starred}
                        onClick={() => patch(application, { starred: !application.starred })}
                        className={cx(
                            'rounded-control p-2 hover:bg-subtle',
                            application.starred ? 'text-amber-500' : 'text-faint hover:text-ink',
                        )}
                    >
                        <Star className={cx('size-5', application.starred && 'fill-current')} />
                    </button>
                    <Link href={`/applications/${application.id}/edit`} className={buttonClass('secondary')}>
                        <Pencil className="size-4" />
                        Edit
                    </Link>
                    <Popover
                        align="right"
                        trigger={({ toggle }) => (
                            <button
                                type="button"
                                aria-label="More actions"
                                onClick={toggle}
                                className="rounded-control p-2 text-muted hover:bg-subtle hover:text-ink"
                            >
                                <MoreHorizontal className="size-5" />
                            </button>
                        )}
                    >
                        {(close) => (
                            <MenuItem
                                danger
                                onClick={() => {
                                    close();

                                    void confirm({
                                        title: `Delete the application to ${application.company_name}?`,
                                        body: 'Its notes, timeline and files are deleted too. This cannot be undone.',
                                    }).then((confirmed) => {
                                        if (confirmed) {
                                            router.delete(`/applications/${application.id}`);
                                        }
                                    });
                                }}
                            >
                                <Trash2 className="size-4" />
                                Delete application
                            </MenuItem>
                        )}
                    </Popover>
                </div>
            </header>

            <StageLine status={application.status} onChange={(status) => updateStatus(application.id, status)} />

            {(jobLinks.length > 0 || application.company_website) && (
                <div className="flex flex-wrap gap-2">
                    {jobLinks.map((link, index) =>
                        isUrl(link) ? (
                            <a
                                key={link}
                                href={link}
                                target="_blank"
                                rel="noreferrer noopener"
                                className={buttonClass('secondary', 'sm')}
                            >
                                <ExternalLink className="size-3.5" />
                                Job posting{jobLinks.length > 1 ? ` ${index + 1}` : ''}
                                <span className="font-normal text-faint">{hostname(link)}</span>
                            </a>
                        ) : (
                            <span key={link} className="text-sm text-muted">
                                {link}
                            </span>
                        ),
                    )}
                    {lines(application.company_website)
                        .filter(isUrl)
                        .map((link) => (
                            <a
                                key={link}
                                href={link}
                                target="_blank"
                                rel="noreferrer noopener"
                                className={buttonClass('secondary', 'sm')}
                            >
                                <Globe className="size-3.5" />
                                {hostname(link)}
                            </a>
                        ))}
                </div>
            )}

            <dl className="grid grid-cols-2 gap-x-8 border-t border-line lg:grid-cols-4">
                <Fact label="Applied">
                    {application.applied_on ? (
                        <>
                            {formatDate(application.applied_on, today)}
                            <span className="text-faint">, {relativeDay(application.applied_on, today)}</span>
                        </>
                    ) : (
                        <span className="text-faint">Not yet</span>
                    )}
                </Fact>
                <Fact label="Location">{application.location ?? <span className="text-faint">—</span>}</Fact>
                <Fact label="Work mode">{mode ?? <span className="text-faint">—</span>}</Fact>
                <Fact label="Salary">
                    {application.salary ? (
                        <span className="prose-plain">{application.salary}</span>
                    ) : (
                        <span className="text-faint">—</span>
                    )}
                </Fact>
                <Fact label="Category">
                    <span className="inline-flex items-center gap-1.5">
                        {application.category && (
                            <span className={cx('size-2 rounded-full', categoryDot(application.category.color))} />
                        )}
                        <select
                            aria-label="Category"
                            value={application.category_id ?? ''}
                            onChange={(event) =>
                                patch(application, {
                                    category_id: event.target.value ? Number(event.target.value) : null,
                                })
                            }
                            className="-ml-1 max-w-full cursor-pointer rounded-control bg-transparent px-1 py-0.5 text-[15px] text-ink hover:bg-subtle"
                        >
                            <option value="">No category</option>
                            {categories.map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </select>
                    </span>
                </Fact>
                <Fact label="Follow up">
                    <span className="inline-flex flex-wrap items-center gap-x-2">
                        <DatePicker
                            variant="inline"
                            label="Follow up on"
                            value={application.follow_up_on ?? ''}
                            onChange={(date) => patch(application, { follow_up_on: date || null })}
                        />
                        {application.follow_up_on && (
                            <span className={cx('text-xs', followUpDue ? 'font-semibold text-ink' : 'text-faint')}>
                                <span className={cx(followUpDue && 'mark')}>
                                    {relativeDay(application.follow_up_on, today)}
                                </span>
                            </span>
                        )}
                    </span>
                </Fact>
                <Fact label="Visa sponsorship">
                    {application.visa_sponsorship ?? <span className="text-faint">—</span>}
                </Fact>
                <Fact label="Found via">
                    {application.source ? (
                        <Linkified text={application.source} />
                    ) : (
                        <span className="text-faint">—</span>
                    )}
                </Fact>
            </dl>

            <div className="grid gap-x-10 gap-y-8 lg:grid-cols-5">
                <div className="min-w-0 space-y-8 self-start lg:col-span-3">
                    <Card>
                        <div className="flex gap-1 border-b border-line px-3 pt-1.5" role="tablist">
                            {TEXT_TABS.map((item) => (
                                <button
                                    key={item.key}
                                    type="button"
                                    role="tab"
                                    aria-selected={tab === item.key}
                                    onClick={() => setTab(item.key)}
                                    className={cx(
                                        '-mb-px flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-sm font-semibold transition-colors',
                                        tab === item.key
                                            ? 'border-ink text-ink'
                                            : 'border-transparent text-muted hover:text-ink',
                                    )}
                                >
                                    {item.label}
                                    {application[item.key] && <span className="size-1.5 rounded-full bg-ink/40" />}
                                </button>
                            ))}
                        </div>
                        {TEXT_TABS.filter((item) => item.key === tab).map((item) => (
                            <EditableText
                                key={`${application.id}-${item.key}`}
                                value={application[item.key]}
                                empty={item.empty}
                                placeholder={item.placeholder}
                                onSave={(value, done) => patch(application, { [item.key]: value || null }, done)}
                            />
                        ))}
                    </Card>
                    <Attachments application={application} />
                </div>

                <div className="lg:col-span-2">
                    <Timeline application={application} today={today} />
                </div>
            </div>
        </Page>
    );
}

Show.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Fact({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="min-w-0 border-b border-line py-3.5">
            <dt className="text-[13px] text-muted">{label}</dt>
            <dd className="mt-0.5 text-[15px] break-words text-ink">{children}</dd>
        </div>
    );
}

function Linkified({ text }: { text: string }) {
    return (
        <>
            {lines(text).map((line) =>
                isUrl(line) ? (
                    <a
                        key={line}
                        href={line}
                        target="_blank"
                        rel="noreferrer noopener"
                        className="block truncate text-accent hover:underline"
                    >
                        {hostname(line)}
                    </a>
                ) : (
                    <span key={line} className="block">
                        {line}
                    </span>
                ),
            )}
        </>
    );
}

interface EditableTextProps {
    value: string | null;
    empty: string;
    placeholder: string;
    onSave: (value: string, done: () => void) => void;
}

function EditableText({ value, empty, placeholder, onSave }: EditableTextProps) {
    const [editing, setEditing] = useState(false);
    const [draft, setDraft] = useState(value ?? '');
    const [expanded, setExpanded] = useState(false);
    const long = (value?.length ?? 0) > 2400;

    if (editing) {
        return (
            <div className="space-y-3 p-4 sm:p-5">
                <Textarea
                    autoFocus
                    rows={Math.min(24, Math.max(8, draft.split('\n').length + 2))}
                    value={draft}
                    placeholder={placeholder}
                    onChange={(event) => setDraft(event.target.value)}
                    onKeyDown={(event) => {
                        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                            onSave(draft, () => setEditing(false));
                        }
                    }}
                />
                <div className="flex items-center justify-end gap-2">
                    <span className="mr-auto text-xs text-faint">⌘/Ctrl + Enter to save</span>
                    <Button
                        variant="ghost"
                        onClick={() => {
                            setDraft(value ?? '');
                            setEditing(false);
                        }}
                    >
                        Cancel
                    </Button>
                    <Button variant="primary" onClick={() => onSave(draft, () => setEditing(false))}>
                        <Check className="size-4" />
                        Save
                    </Button>
                </div>
            </div>
        );
    }

    if (!value) {
        return (
            <div className="flex flex-col items-start gap-3 px-5 py-8">
                <p className="max-w-md text-sm leading-relaxed text-muted">{empty}</p>
                <Button variant="secondary" size="sm" onClick={() => setEditing(true)}>
                    <Pencil className="size-3.5" />
                    Write
                </Button>
            </div>
        );
    }

    return (
        <div className="group flex items-start gap-4 p-4 sm:p-5">
            <div className="min-w-0 flex-1">
                <div className={cx('relative', long && !expanded && 'max-h-[32rem] overflow-hidden')}>
                    <p className="prose-plain max-w-[72ch] text-[15px] text-ink">{value}</p>
                    {long && !expanded && (
                        <div className="pointer-events-none absolute inset-x-0 bottom-0 h-24 bg-gradient-to-t from-surface to-transparent" />
                    )}
                </div>
                {long && (
                    <Button
                        variant="secondary"
                        size="sm"
                        className="mt-3"
                        onClick={() => setExpanded((current) => !current)}
                    >
                        {expanded ? 'Show less' : 'Show everything'}
                    </Button>
                )}
            </div>
            <button
                type="button"
                onClick={() => setEditing(true)}
                className={cx(
                    buttonClass('secondary', 'sm'),
                    '-mt-1 shrink-0 opacity-0 transition-opacity group-hover:opacity-100 focus:opacity-100',
                )}
            >
                <Pencil className="size-3.5" />
                Edit
            </button>
        </div>
    );
}
