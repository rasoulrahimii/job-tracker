import { router, useForm } from '@inertiajs/react';
import { ChevronDown, Pencil, Plus, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';
import { useMemo, useState } from 'react';

import { confirm } from '@/components/confirm';
import { Button, Field, Input, Modal, Select, Textarea } from '@/components/ui';
import { cx, formatDate, plural, relativeDay } from '@/lib/format';
import type { EventKind } from '@/lib/statuses';
import { EVENT_KINDS, eventKindMeta } from '@/lib/statuses';
import type { Application, TimelineEvent } from '@/types';

const QUICK_KINDS: EventKind[] = ['note', 'screening', 'technical_interview', 'assignment', 'offer', 'rejection'];
const INTERVIEW_KINDS = ['screening', 'technical_interview', 'interview', 'final_interview'];

interface Entry {
    key: string;
    kind: string;
    title: string | null;
    body: string | null;
    happened_on: string | null;
    event?: TimelineEvent;
}

export default function Timeline({ application, today }: { application: Application; today: string }) {
    const events = useMemo(() => application.timeline_events ?? [], [application.timeline_events]);
    const [composing, setComposing] = useState<EventKind | null>(null);
    const [editing, setEditing] = useState<TimelineEvent | null>(null);

    const entries = useMemo(() => {
        const list: Entry[] = events.map((event) => ({ ...event, key: `event-${event.id}`, event }));

        if (
            application.applied_on &&
            !events.some((event) => event.kind === 'applied' && event.happened_on === application.applied_on)
        ) {
            list.push({
                key: 'applied',
                kind: 'applied',
                title: null,
                body: null,
                happened_on: application.applied_on,
            });
        }

        return list.sort((a, b) => {
            if (a.happened_on !== b.happened_on) {
                if (!a.happened_on) {
                    return -1;
                }

                if (!b.happened_on) {
                    return 1;
                }

                return a.happened_on < b.happened_on ? 1 : -1;
            }

            return (b.event?.id ?? 0) - (a.event?.id ?? 0);
        });
    }, [events, application.applied_on]);

    const interviews = events.filter((event) => INTERVIEW_KINDS.includes(event.kind)).length;
    const assignments = events.filter((event) => event.kind === 'assignment').length;

    return (
        <section aria-label="Timeline">
            <div className="mb-3 flex items-baseline justify-between gap-3">
                <h2 className="text-sm font-semibold text-ink">Timeline</h2>
                <span className="text-xs text-faint">
                    {[
                        interviews > 0 && plural(interviews, 'interview'),
                        assignments > 0 && plural(assignments, 'assignment'),
                    ]
                        .filter(Boolean)
                        .join(' · ') || 'Interviews, assignments and notes'}
                </span>
            </div>

            <div className="mb-5 flex flex-wrap gap-1.5">
                {QUICK_KINDS.map((key) => {
                    const kind = eventKindMeta(key);

                    return (
                        <button
                            key={key}
                            type="button"
                            onClick={() => setComposing(key)}
                            className="inline-flex items-center gap-1.5 rounded-full bg-surface px-2.5 py-1.5 text-[13px] font-medium text-muted ring-1 ring-line transition-colors hover:text-ink hover:ring-line-strong"
                        >
                            <kind.icon className="size-3.5" />
                            {kind.label}
                        </button>
                    );
                })}
                <button
                    type="button"
                    onClick={() => setComposing('interview')}
                    className="inline-flex items-center gap-1 rounded-full px-2.5 py-1.5 text-[13px] font-medium text-accent hover:bg-accent-soft"
                >
                    <Plus className="size-3.5" />
                    Other
                </button>
            </div>

            {entries.length === 0 ? (
                <p className="rounded-xl border border-dashed border-line-strong px-4 py-8 text-center text-sm text-muted">
                    Nothing here yet. Log interviews, assignments and what you discussed as they happen.
                </p>
            ) : (
                <ol className="relative space-y-5 before:absolute before:top-2 before:bottom-2 before:left-[15px] before:w-px before:bg-line">
                    {entries.map((entry) => (
                        <TimelineEntry
                            key={entry.key}
                            entry={entry}
                            today={today}
                            onEdit={entry.event ? () => setEditing(entry.event ?? null) : undefined}
                        />
                    ))}
                </ol>
            )}

            <Modal
                open={composing !== null || editing !== null}
                onClose={() => {
                    setComposing(null);
                    setEditing(null);
                }}
                title={editing ? 'Edit timeline entry' : 'Add to timeline'}
                description={application.company_name}
            >
                {(composing !== null || editing !== null) && (
                    <EventForm
                        key={editing?.id ?? composing ?? 'new'}
                        applicationId={application.id}
                        event={editing}
                        kind={composing ?? 'note'}
                        today={today}
                        onDone={() => {
                            setComposing(null);
                            setEditing(null);
                        }}
                    />
                )}
            </Modal>
        </section>
    );
}

function TimelineEntry({ entry, today, onEdit }: { entry: Entry; today: string; onEdit?: () => void }) {
    const kind = eventKindMeta(entry.kind);
    const [expanded, setExpanded] = useState(false);
    const long = (entry.body?.length ?? 0) > 600;
    const upcoming = entry.happened_on !== null && entry.happened_on > today;

    return (
        <li className="group relative flex gap-3">
            <span
                className={cx(
                    'relative z-10 flex size-8 shrink-0 items-center justify-center rounded-full ring-4 ring-canvas',
                    kind.tone,
                )}
            >
                <kind.icon className="size-4" />
            </span>
            <div className="min-w-0 flex-1 pt-0.5">
                <div className="flex flex-wrap items-baseline gap-x-2">
                    <span className="text-sm font-medium text-ink">{entry.title ?? kind.label}</span>
                    {entry.title && entry.kind !== 'status_change' && (
                        <span className="text-xs text-faint">{kind.label}</span>
                    )}
                    {upcoming && (
                        <span className="rounded-full bg-violet-100 px-1.5 py-px text-[11px] font-medium text-violet-700 dark:bg-violet-400/15 dark:text-violet-300">
                            Upcoming
                        </span>
                    )}
                    {onEdit && (
                        <span className="ml-auto flex gap-0.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
                            <button
                                type="button"
                                aria-label="Edit entry"
                                onClick={onEdit}
                                className="rounded-md p-1 text-faint hover:bg-subtle hover:text-ink"
                            >
                                <Pencil className="size-3.5" />
                            </button>
                            <button
                                type="button"
                                aria-label="Delete entry"
                                onClick={() => {
                                    const event = entry.event;

                                    void confirm({
                                        title: 'Remove this entry from the timeline?',
                                        action: 'Remove',
                                    }).then((confirmed) => {
                                        if (confirmed && event) {
                                            router.delete(`/events/${event.id}`, { preserveScroll: true });
                                        }
                                    });
                                }}
                                className="rounded-md p-1 text-faint hover:bg-subtle hover:text-rose-600"
                            >
                                <Trash2 className="size-3.5" />
                            </button>
                        </span>
                    )}
                </div>
                <div className="text-xs text-faint">
                    {entry.happened_on
                        ? `${formatDate(entry.happened_on, today)} · ${relativeDay(entry.happened_on, today)}`
                        : 'No date'}
                </div>
                {entry.body && (
                    <div className="mt-2 rounded-xl bg-surface px-3.5 py-2.5 text-sm text-ink ring-1 ring-line">
                        <p className={cx('prose-plain', long && !expanded && 'line-clamp-6')}>{entry.body}</p>
                        {long && (
                            <button
                                type="button"
                                onClick={() => setExpanded((value) => !value)}
                                className="mt-1.5 inline-flex items-center gap-1 text-xs font-medium text-accent"
                            >
                                {expanded ? 'Show less' : 'Show all'}
                                <ChevronDown
                                    className={cx('size-3.5 transition-transform', expanded && 'rotate-180')}
                                />
                            </button>
                        )}
                    </div>
                )}
            </div>
        </li>
    );
}

interface EventFormProps {
    applicationId: number;
    event: TimelineEvent | null;
    kind: EventKind;
    today: string;
    onDone: () => void;
}

function EventForm({ applicationId, event, kind, today, onDone }: EventFormProps) {
    const form = useForm({
        kind: event?.kind ?? kind,
        title: event?.title ?? '',
        body: event?.body ?? '',
        happened_on: event ? (event.happened_on ?? '') : today,
    });
    const { data, setData, errors, processing } = form;
    const meta = eventKindMeta(data.kind);

    function submit(submitted: FormEvent) {
        submitted.preventDefault();

        const options = { preserveScroll: true, onSuccess: onDone };

        if (event) {
            form.put(`/events/${event.id}`, options);
        } else {
            form.post(`/applications/${applicationId}/events`, options);
        }
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid gap-4 sm:grid-cols-2">
                <Field label="What happened" error={errors.kind}>
                    <Select value={data.kind} onChange={(changed) => setData('kind', changed.target.value)}>
                        {EVENT_KINDS.filter((item) => item.selectable).map((item) => (
                            <option key={item.key} value={item.key}>
                                {item.label}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field label="When" hint="Future dates show as upcoming" error={errors.happened_on}>
                    <Input
                        type="date"
                        value={data.happened_on}
                        onChange={(changed) => setData('happened_on', changed.target.value)}
                    />
                </Field>
            </div>
            <Field label="Title" hint="Optional" error={errors.title}>
                <Input
                    value={data.title}
                    onChange={(changed) => setData('title', changed.target.value)}
                    placeholder={`e.g. ${meta.label} with the team lead`}
                />
            </Field>
            <Field label="Details" error={errors.body}>
                <Textarea
                    autoFocus
                    rows={7}
                    value={data.body}
                    onChange={(changed) => setData('body', changed.target.value)}
                    placeholder={meta.placeholder}
                />
            </Field>
            <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={onDone}>
                    Cancel
                </Button>
                <Button type="submit" variant="primary" disabled={processing}>
                    {event ? 'Save' : 'Add to timeline'}
                </Button>
            </div>
        </form>
    );
}
