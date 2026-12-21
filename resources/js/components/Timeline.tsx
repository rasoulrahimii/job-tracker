import { router, useForm } from '@inertiajs/react';
import { ChevronDown, Pencil, Plus, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';
import { useMemo, useState } from 'react';

import { confirm } from '@/components/confirm';
import DatePicker from '@/components/DatePicker';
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
                <h2 className="display text-xl text-ink">Timeline</h2>
                <span className="text-[13px] text-muted">
                    {[
                        interviews > 0 && plural(interviews, 'interview'),
                        assignments > 0 && plural(assignments, 'assignment'),
                    ]
                        .filter(Boolean)
                        .join(', ') || 'Interviews, assignments and notes'}
                </span>
            </div>

            <div className="mb-6 flex flex-wrap gap-1.5">
                {QUICK_KINDS.map((key) => {
                    const kind = eventKindMeta(key);

                    return (
                        <button
                            key={key}
                            type="button"
                            onClick={() => setComposing(key)}
                            className="inline-flex h-8 items-center gap-1.5 rounded-control px-2.5 text-[13px] font-medium text-ink ring-1 ring-line-strong transition-colors ring-inset hover:bg-subtle"
                        >
                            <kind.icon className="size-3.5 text-muted" />
                            {kind.label}
                        </button>
                    );
                })}
                <button
                    type="button"
                    onClick={() => setComposing('interview')}
                    className="inline-flex h-8 items-center gap-1 rounded-control px-2.5 text-[13px] font-medium text-muted hover:bg-subtle hover:text-ink"
                >
                    <Plus className="size-3.5" />
                    Something else
                </button>
            </div>

            {entries.length === 0 ? (
                <p className="border-y border-line py-6 text-sm leading-relaxed text-muted">
                    Nothing logged yet. Add interviews, assignments and what was said as they happen.
                </p>
            ) : (
                <ol className="border-t border-line">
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
        <li className="group flex gap-4 border-b border-line py-3.5">
            <div className="w-16 shrink-0">
                <div className="text-sm font-semibold text-ink tabular-nums">
                    <span className={cx(upcoming && 'mark')}>
                        {entry.happened_on ? formatDate(entry.happened_on, today) : 'No date'}
                    </span>
                </div>
                {entry.happened_on && (
                    <div className="mt-0.5 text-xs text-faint">{relativeDay(entry.happened_on, today)}</div>
                )}
            </div>
            <div className="min-w-0 flex-1">
                <div className="flex items-start gap-2">
                    <div className="min-w-0 flex-1">
                        <div className="text-sm font-semibold text-ink">{entry.title ?? kind.label}</div>
                        {entry.title && entry.kind !== 'status_change' && (
                            <div className="mt-0.5 flex items-center gap-1.5 text-xs text-muted">
                                <kind.icon className="size-3.5" />
                                {kind.label}
                            </div>
                        )}
                    </div>
                    {onEdit && (
                        <span className="-my-1 flex gap-0.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
                            <button
                                type="button"
                                aria-label="Edit entry"
                                onClick={onEdit}
                                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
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
                                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-rose-600"
                            >
                                <Trash2 className="size-3.5" />
                            </button>
                        </span>
                    )}
                </div>
                {entry.body && (
                    <div className="mt-2 text-sm text-ink">
                        <p className={cx('prose-plain', long && !expanded && 'line-clamp-6')}>{entry.body}</p>
                        {long && (
                            <button
                                type="button"
                                onClick={() => setExpanded((value) => !value)}
                                className="mt-1.5 inline-flex items-center gap-1 text-xs font-semibold text-accent"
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
                    <DatePicker
                        label="When"
                        value={data.happened_on}
                        onChange={(date) => setData('happened_on', date)}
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
