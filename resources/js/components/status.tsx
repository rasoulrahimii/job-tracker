import { router } from '@inertiajs/react';
import { Check, ChevronDown } from 'lucide-react';

import { StageTrack } from '@/components/track';
import { MenuItem, Popover } from '@/components/ui';
import { cx } from '@/lib/format';
import { STATUSES, statusMeta } from '@/lib/statuses';

export function StatusBadge({ status, className }: { status: string; className?: string }) {
    const meta = statusMeta(status);

    return (
        <span className={cx('inline-flex items-center gap-1.5 text-[13px] font-medium whitespace-nowrap', className)}>
            <span className={cx('size-2 rounded-full', meta.dot)} />
            {meta.label}
        </span>
    );
}

interface StatusMenuProps {
    value: string;
    onChange: (status: string) => void;
    align?: 'left' | 'right';
    size?: 'sm' | 'lg';
    /** Draw the seven-tick track above the label. */
    track?: boolean;
}

export function StatusMenu({ value, onChange, align = 'left', size = 'sm', track = false }: StatusMenuProps) {
    const current = statusMeta(value);

    return (
        <Popover
            align={align}
            className="w-64"
            trigger={({ toggle, open }) => (
                <button
                    type="button"
                    aria-haspopup="listbox"
                    aria-expanded={open}
                    aria-label={`Status: ${current.label}. Change status`}
                    onClick={(event) => {
                        event.stopPropagation();
                        toggle();
                    }}
                    className={cx(
                        'group/status -mx-2 inline-flex flex-col items-start gap-1 rounded-control px-2 text-left transition-colors hover:bg-subtle',
                        size === 'lg' ? 'py-1.5' : 'py-1',
                        open && 'bg-subtle',
                    )}
                >
                    {track && <StageTrack status={value} />}
                    <span
                        className={cx(
                            'inline-flex items-center gap-1.5 font-semibold whitespace-nowrap text-ink',
                            size === 'lg' ? 'text-[15px]' : 'text-[13px]',
                        )}
                    >
                        {!track && (
                            <span className={cx('rounded-full', size === 'lg' ? 'size-2.5' : 'size-2', current.dot)} />
                        )}
                        {current.label}
                        <ChevronDown
                            className={cx(
                                'text-faint transition-opacity group-hover/status:opacity-100',
                                size === 'lg' ? 'size-4' : 'size-3.5 opacity-0',
                                open && 'opacity-100',
                            )}
                        />
                    </span>
                </button>
            )}
        >
            {(close) => (
                <div role="listbox" aria-label="Status" onClick={(event) => event.stopPropagation()}>
                    {STATUSES.map((status, index) => (
                        <div key={status.key}>
                            {index > 0 && STATUSES[index - 1].group !== status.group && (
                                <div className="my-1 border-t border-line" />
                            )}
                            <MenuItem
                                role="option"
                                aria-selected={status.key === value}
                                active={status.key === value}
                                onClick={() => {
                                    close();

                                    if (status.key !== value) {
                                        onChange(status.key);
                                    }
                                }}
                            >
                                <span className={cx('size-2 shrink-0 rounded-full', status.dot)} />
                                <span className="flex-1">
                                    <span className="block leading-tight">{status.label}</span>
                                    <span className="block text-xs font-normal text-faint">{status.hint}</span>
                                </span>
                                {status.key === value && <Check className="size-4 text-ink" />}
                            </MenuItem>
                        </div>
                    ))}
                </div>
            )}
        </Popover>
    );
}

export function updateStatus(applicationId: number, status: string): void {
    router.put(`/applications/${applicationId}/status`, { status }, { preserveScroll: true, preserveState: true });
}
