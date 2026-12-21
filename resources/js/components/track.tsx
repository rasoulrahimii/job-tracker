import { cx } from '@/lib/format';
import type { StatusKey } from '@/lib/statuses';
import { statusMeta } from '@/lib/statuses';

/** The stops an application passes on its way to a job, in order. The other statuses are ways off the line. */
export const TRACK: StatusKey[] = ['saved', 'applied', 'screening', 'assessment', 'interviewing', 'offer', 'accepted'];

export const EXITS: StatusKey[] = ['rejected', 'withdrawn', 'no_response'];

export function stopIndex(status: string): number {
    return TRACK.indexOf(status as StatusKey);
}

/** How far along an application is, as seven ticks: the ones behind it filled, its own in its status colour. */
export function StageTrack({ status, className }: { status: string; className?: string }) {
    const reached = stopIndex(status);
    const meta = statusMeta(status);

    return (
        <span aria-hidden className={cx('inline-flex items-center gap-[3px]', className)}>
            {TRACK.map((stop, index) => (
                <span
                    key={stop}
                    className={cx(
                        'h-[5px] rounded-full',
                        index === reached ? cx('w-3.5', meta.dot) : 'w-2',
                        index < reached && 'bg-ink/70',
                        (index > reached || reached === -1) && 'bg-line-strong/70',
                    )}
                />
            ))}
        </span>
    );
}

interface StageLineProps {
    status: string;
    onChange: (status: string) => void;
}

/** The full line for one application: every stop named, the current one highlighted, and each a button. */
export function StageLine({ status, onChange }: StageLineProps) {
    const reached = stopIndex(status);

    return (
        <div
            className="scrollbar-thin -mx-4 overflow-x-auto px-4 pb-1 sm:mx-0 sm:px-0"
            role="radiogroup"
            aria-label="Stage"
        >
            <div className="flex min-w-[46rem] items-stretch">
                <div className="flex flex-1">
                    {TRACK.map((key, index) => {
                        const meta = statusMeta(key);
                        const current = index === reached;
                        const last = index === TRACK.length - 1;

                        return (
                            <button
                                key={key}
                                type="button"
                                role="radio"
                                aria-checked={current}
                                title={meta.hint}
                                onClick={() => !current && onChange(key)}
                                className={cx('group block rounded-control text-left', last ? 'shrink-0' : 'flex-1')}
                            >
                                <span className="relative block h-3.5">
                                    {!last && (
                                        <span
                                            className={cx(
                                                'absolute top-1/2 right-0 left-0 -translate-y-1/2',
                                                index < reached ? 'h-0.5 bg-ink' : 'h-px bg-line-strong',
                                            )}
                                        />
                                    )}
                                    <span
                                        className={cx(
                                            'absolute top-1/2 left-0 -translate-y-1/2 rounded-full ring-4 ring-canvas transition-transform group-hover:scale-125',
                                            current
                                                ? cx('size-3.5', meta.dot)
                                                : index < reached
                                                  ? 'size-2.5 bg-ink'
                                                  : 'size-2.5 border-2 border-line-strong bg-canvas',
                                        )}
                                    />
                                </span>
                                <span
                                    className={cx(
                                        'mt-2 block pr-3 text-[13px] whitespace-nowrap',
                                        current
                                            ? 'font-semibold text-ink'
                                            : index < reached
                                              ? 'font-medium text-ink'
                                              : 'font-medium text-faint group-hover:text-ink',
                                    )}
                                >
                                    <span className={cx(current && 'mark')}>{meta.label}</span>
                                </span>
                            </button>
                        );
                    })}
                </div>

                <div className="ml-6 flex gap-5 border-l border-line pl-6">
                    {EXITS.map((key) => {
                        const meta = statusMeta(key);
                        const current = status === key;

                        return (
                            <button
                                key={key}
                                type="button"
                                role="radio"
                                aria-checked={current}
                                title={meta.hint}
                                onClick={() => !current && onChange(key)}
                                className="group block shrink-0 rounded-control text-left"
                            >
                                <span className="relative block h-3.5">
                                    <span
                                        className={cx(
                                            'absolute top-1/2 left-0 -translate-y-1/2 rounded-full transition-transform group-hover:scale-125',
                                            current
                                                ? cx('size-3.5', meta.dot)
                                                : 'size-2.5 border-2 border-line-strong bg-canvas',
                                        )}
                                    />
                                </span>
                                <span
                                    className={cx(
                                        'mt-2 block text-[13px] whitespace-nowrap',
                                        current
                                            ? 'font-semibold text-ink'
                                            : 'font-medium text-faint group-hover:text-ink',
                                    )}
                                >
                                    <span className={cx(current && 'mark')}>{meta.label}</span>
                                </span>
                            </button>
                        );
                    })}
                </div>
            </div>
        </div>
    );
}
