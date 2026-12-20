import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    BellRing,
    Banknote,
    CalendarDays,
    Check,
    Compass,
    ExternalLink,
    Globe,
    MapPin,
    MoreHorizontal,
    Pencil,
    Plane,
    Star,
    Tag,
    Trash2,
    Wifi,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useState } from 'react';

import { confirm } from '@/components/confirm';
import { StatusMenu, updateStatus } from '@/components/status';
import Timeline from '@/components/Timeline';
import { Avatar, Button, buttonClass, Card, MenuItem, Popover, Textarea } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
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
        <div className="mx-auto max-w-7xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <Link href="/" className="inline-flex items-center gap-1.5 text-sm text-muted hover:text-ink">
                <ArrowLeft className="size-4" />
                Applications
            </Link>

            <Card className="p-5 sm:p-6">
                <div className="flex flex-wrap items-start gap-4">
                    <Avatar name={application.company_name} size="lg" />
                    <div className="min-w-0 flex-1">
                        <h1 className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">
                            {application.company_name}
                        </h1>
                        <div className="mt-0.5 space-y-0.5 text-[15px] text-muted">
                            {positions.map((position) => (
                                <p key={position}>{position}</p>
                            ))}
                        </div>
                    </div>
                    <div className="flex items-center gap-1.5">
                        <StatusMenu
                            size="lg"
                            align="right"
                            value={application.status}
                            onChange={(status) => updateStatus(application.id, status)}
                        />
                        <button
                            type="button"
                            aria-label={application.starred ? 'Remove star' : 'Star'}
                            aria-pressed={application.starred}
                            onClick={() => patch(application, { starred: !application.starred })}
                            className={cx(
                                'rounded-lg p-2 hover:bg-subtle',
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
                                    className="rounded-lg p-2 text-muted hover:bg-subtle hover:text-ink"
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
                                            body: 'Its notes and timeline are deleted too. This cannot be undone.',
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
                </div>

                {(jobLinks.length > 0 || application.company_website) && (
                    <div className="mt-4 flex flex-wrap gap-2">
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

                <dl className="mt-5 grid gap-x-6 gap-y-4 border-t border-line pt-5 sm:grid-cols-2 lg:grid-cols-4">
                    <Fact icon={<CalendarDays className="size-4" />} label="Applied">
                        {application.applied_on ? (
                            <>
                                {formatDate(application.applied_on, today)}
                                <span className="text-faint"> · {relativeDay(application.applied_on, today)}</span>
                            </>
                        ) : (
                            <span className="text-faint">Not yet</span>
                        )}
                    </Fact>
                    <Fact icon={<MapPin className="size-4" />} label="Location">
                        {application.location ?? <span className="text-faint">—</span>}
                    </Fact>
                    <Fact icon={<Wifi className="size-4" />} label="Work mode">
                        {mode ?? <span className="text-faint">—</span>}
                    </Fact>
                    <Fact icon={<Banknote className="size-4" />} label="Salary">
                        {application.salary ? (
                            <span className="prose-plain">{application.salary}</span>
                        ) : (
                            <span className="text-faint">—</span>
                        )}
                    </Fact>
                    <Fact icon={<Tag className="size-4" />} label="Category">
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
                                className="-ml-1 max-w-full cursor-pointer rounded-md bg-transparent px-1 py-0.5 text-sm text-ink hover:bg-subtle focus:ring-2 focus:ring-accent focus:outline-none"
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
                    <Fact
                        icon={<BellRing className={cx('size-4', followUpDue && 'text-amber-500')} />}
                        label="Follow up"
                    >
                        <span className="inline-flex items-center gap-1.5">
                            <input
                                type="date"
                                aria-label="Follow up on"
                                value={application.follow_up_on ?? ''}
                                onChange={(event) => patch(application, { follow_up_on: event.target.value || null })}
                                className="-ml-1 cursor-pointer rounded-md bg-transparent px-1 py-0.5 text-sm text-ink hover:bg-subtle focus:ring-2 focus:ring-accent focus:outline-none"
                            />
                            {application.follow_up_on && (
                                <span
                                    className={cx(
                                        'text-xs',
                                        followUpDue ? 'font-medium text-amber-600 dark:text-amber-400' : 'text-faint',
                                    )}
                                >
                                    {relativeDay(application.follow_up_on, today)}
                                </span>
                            )}
                        </span>
                    </Fact>
                    <Fact icon={<Plane className="size-4" />} label="Visa sponsorship">
                        {application.visa_sponsorship ?? <span className="text-faint">—</span>}
                    </Fact>
                    <Fact icon={<Compass className="size-4" />} label="Found via">
                        {application.source ? (
                            <Linkified text={application.source} />
                        ) : (
                            <span className="text-faint">—</span>
                        )}
                    </Fact>
                </dl>
            </Card>

            <div className="grid gap-5 lg:grid-cols-5">
                <Card className="lg:col-span-3">
                    <div className="flex gap-1 border-b border-line px-3 pt-2" role="tablist">
                        {TEXT_TABS.map((item) => (
                            <button
                                key={item.key}
                                type="button"
                                role="tab"
                                aria-selected={tab === item.key}
                                onClick={() => setTab(item.key)}
                                className={cx(
                                    '-mb-px flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-sm font-medium transition-colors',
                                    tab === item.key
                                        ? 'border-accent text-ink'
                                        : 'border-transparent text-muted hover:text-ink',
                                )}
                            >
                                {item.label}
                                {application[item.key] && <span className="size-1.5 rounded-full bg-accent" />}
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

                <div className="lg:col-span-2">
                    <Timeline application={application} today={today} />
                </div>
            </div>
        </div>
    );
}

Show.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Fact({ icon, label, children }: { icon: ReactNode; label: string; children: ReactNode }) {
    return (
        <div className="min-w-0">
            <dt className="flex items-center gap-1.5 text-xs font-medium text-faint">
                {icon}
                {label}
            </dt>
            <dd className="mt-1 text-sm break-words text-ink">{children}</dd>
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
            <div className="flex flex-col items-center gap-3 px-5 py-12 text-center">
                <p className="max-w-sm text-sm text-muted">{empty}</p>
                <Button variant="secondary" size="sm" onClick={() => setEditing(true)}>
                    <Pencil className="size-3.5" />
                    Write
                </Button>
            </div>
        );
    }

    return (
        <div className="group relative p-4 sm:p-5">
            <button
                type="button"
                onClick={() => setEditing(true)}
                className={cx(
                    buttonClass('secondary', 'sm'),
                    'absolute top-3 right-3 opacity-0 transition-opacity group-hover:opacity-100 focus:opacity-100',
                )}
            >
                <Pencil className="size-3.5" />
                Edit
            </button>
            <div className={cx('relative', long && !expanded && 'max-h-[32rem] overflow-hidden')}>
                <p className="prose-plain text-sm text-ink">{value}</p>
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
    );
}
