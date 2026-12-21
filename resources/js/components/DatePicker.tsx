import { usePage } from '@inertiajs/react';
import { CalendarDays, ChevronLeft, ChevronRight } from 'lucide-react';
import type { KeyboardEvent } from 'react';
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { Button, FIELD_CLASS } from '@/components/ui';
import { cx, formatDate } from '@/lib/format';
import type { SharedProps } from '@/types';

const WEEKDAYS = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];

interface Props {
    /** `YYYY-MM-DD`, or empty for no date. */
    value: string;
    onChange: (value: string) => void;
    label: string;
    /** `inline` is the borderless control used among an application's facts. */
    variant?: 'field' | 'inline';
}

function toDate(value: string): Date {
    const [year, month, day] = value.split('-').map(Number);

    return new Date(year, month - 1, day);
}

function toValue(date: Date): string {
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

function addDays(value: string, days: number): string {
    const date = toDate(value);
    date.setDate(date.getDate() + days);

    return toValue(date);
}

function addMonths(value: string, months: number): string {
    const date = toDate(value);
    const day = date.getDate();
    date.setDate(1);
    date.setMonth(date.getMonth() + months);
    date.setDate(Math.min(day, new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate()));

    return toValue(date);
}

export default function DatePicker({ value, onChange, label, variant = 'field' }: Props) {
    const { today } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(false);
    // The day the keyboard is on; the grid shows its month.
    const [cursor, setCursor] = useState(value || today);
    const [position, setPosition] = useState({ top: 0, left: 0 });
    const trigger = useRef<HTMLButtonElement>(null);
    const panel = useRef<HTMLDivElement>(null);
    const focusDay = useRef(false);

    const shown = value ? formatDate(value, today) : null;

    function show() {
        setCursor(value || today);
        focusDay.current = true;
        setOpen(true);
    }

    const close = useCallback(() => {
        setOpen(false);
        trigger.current?.focus();
    }, []);

    function pick(next: string) {
        onChange(next);
        close();
    }

    // Fixed to the viewport, so that a modal's scroll area does not clip it.
    const place = useCallback(() => {
        const anchor = trigger.current?.getBoundingClientRect();
        const size = panel.current;

        if (!anchor || !size) {
            return;
        }

        const below = anchor.bottom + 6;
        const fits = below + size.offsetHeight <= window.innerHeight - 8;

        setPosition({
            top: fits ? below : Math.max(8, anchor.top - size.offsetHeight - 6),
            left: Math.max(8, Math.min(anchor.left, window.innerWidth - size.offsetWidth - 8)),
        });
    }, []);

    useLayoutEffect(() => {
        if (open) {
            place();
        }
    }, [open, cursor, place]);

    useEffect(() => {
        if (!open) {
            return;
        }

        const onPointer = (event: MouseEvent) => {
            const target = event.target as Node;

            if (!panel.current?.contains(target) && !trigger.current?.contains(target)) {
                setOpen(false);
            }
        };

        document.addEventListener('mousedown', onPointer);
        window.addEventListener('resize', place);
        window.addEventListener('scroll', place, true);

        return () => {
            document.removeEventListener('mousedown', onPointer);
            window.removeEventListener('resize', place);
            window.removeEventListener('scroll', place, true);
        };
    }, [open, place]);

    useEffect(() => {
        if (open && focusDay.current) {
            focusDay.current = false;
            panel.current?.querySelector<HTMLButtonElement>(`[data-day="${cursor}"]`)?.focus();
        }
    }, [open, cursor]);

    function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
        if (event.key === 'Escape') {
            // Only the calendar closes, not the dialog it was opened from.
            event.stopPropagation();
            close();

            return;
        }

        if (!(event.target as HTMLElement).dataset.day) {
            return;
        }

        const moves: Record<string, () => string> = {
            ArrowLeft: () => addDays(cursor, -1),
            ArrowRight: () => addDays(cursor, 1),
            ArrowUp: () => addDays(cursor, -7),
            ArrowDown: () => addDays(cursor, 7),
            PageUp: () => addMonths(cursor, -1),
            PageDown: () => addMonths(cursor, 1),
        };
        const move = moves[event.key];

        if (move) {
            event.preventDefault();
            focusDay.current = true;
            setCursor(move());
        }
    }

    const month = toDate(cursor);
    const first = toValue(new Date(month.getFullYear(), month.getMonth(), 1));
    const start = addDays(first, -toDate(first).getDay());
    const days = Array.from({ length: 42 }, (_, index) => addDays(start, index));
    const title = month.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });

    return (
        <>
            <button
                ref={trigger}
                type="button"
                aria-label={`${label}: ${shown ?? 'no date'}`}
                aria-haspopup="dialog"
                aria-expanded={open}
                onClick={() => (open ? setOpen(false) : show())}
                className={
                    variant === 'field'
                        ? cx(
                              FIELD_CLASS,
                              'flex h-9 items-center justify-between gap-2 text-left aria-expanded:ring-2 aria-expanded:ring-accent',
                          )
                        : '-ml-1 inline-flex items-center gap-1.5 rounded-control px-1 py-0.5 text-[15px] text-ink hover:bg-subtle'
                }
            >
                <span className={cx(!shown && 'text-faint')}>{shown ?? 'Pick a date'}</span>
                <CalendarDays className="size-4 shrink-0 text-faint" aria-hidden />
            </button>
            {open &&
                createPortal(
                    <div
                        ref={panel}
                        role="dialog"
                        aria-label={label}
                        tabIndex={-1}
                        onKeyDown={onKeyDown}
                        onBlur={(event) => {
                            const next = event.relatedTarget;

                            if (next && next !== trigger.current && !event.currentTarget.contains(next)) {
                                setOpen(false);
                            }
                        }}
                        style={position}
                        className="fixed z-60 w-72 animate-pop rounded-sheet bg-surface p-3 shadow-pop ring-1 ring-line outline-none"
                    >
                        <div className="flex items-center justify-between">
                            <span className="display pl-2 text-lg text-ink" aria-live="polite">
                                {title}
                            </span>
                            <span className="flex">
                                {[-1, 1].map((step) => (
                                    <button
                                        key={step}
                                        type="button"
                                        aria-label={step < 0 ? 'Previous month' : 'Next month'}
                                        onClick={() => setCursor(addMonths(cursor, step))}
                                        className="rounded-control p-1.5 text-muted hover:bg-subtle hover:text-ink"
                                    >
                                        {step < 0 ? (
                                            <ChevronLeft className="size-4" />
                                        ) : (
                                            <ChevronRight className="size-4" />
                                        )}
                                    </button>
                                ))}
                            </span>
                        </div>
                        <div className="mt-2 grid grid-cols-7 justify-items-center gap-y-0.5">
                            {WEEKDAYS.map((weekday) => (
                                <span key={weekday} className="pb-1 text-xs font-semibold text-faint" aria-hidden>
                                    {weekday}
                                </span>
                            ))}
                            {days.map((day) => {
                                const selected = day === value;
                                const outside = day.slice(0, 7) !== cursor.slice(0, 7);

                                return (
                                    <button
                                        key={day}
                                        type="button"
                                        data-day={day}
                                        tabIndex={day === cursor ? 0 : -1}
                                        aria-label={toDate(day).toLocaleDateString('en-US', { dateStyle: 'long' })}
                                        aria-pressed={selected}
                                        aria-current={day === today ? 'date' : undefined}
                                        onClick={() => pick(day)}
                                        className={cx(
                                            'size-9 rounded-control text-sm tabular-nums transition-colors',
                                            selected
                                                ? 'bg-ink font-semibold text-canvas'
                                                : cx('hover:bg-subtle', outside ? 'text-faint' : 'text-ink'),
                                            day === today &&
                                                !selected &&
                                                'font-bold ring-1 ring-inset ring-line-strong',
                                        )}
                                    >
                                        {toDate(day).getDate()}
                                    </button>
                                );
                            })}
                        </div>
                        <div className="mt-2 flex justify-between border-t border-line pt-2">
                            <Button variant="ghost" size="sm" onClick={() => pick('')} disabled={!value}>
                                Clear
                            </Button>
                            <Button variant="ghost" size="sm" onClick={() => pick(today)}>
                                Today
                            </Button>
                        </div>
                    </div>,
                    document.body,
                )}
        </>
    );
}
