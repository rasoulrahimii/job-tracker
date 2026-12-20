import { router } from '@inertiajs/react';
import { Check, ChevronDown } from 'lucide-react';

import { MenuItem, Popover } from '@/components/ui';
import { cx } from '@/lib/format';
import { STATUSES, statusMeta } from '@/lib/statuses';

export function StatusBadge({ status, className }: { status: string; className?: string }) {
    const meta = statusMeta(status);

    return (
        <span
            className={cx(
                'inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap ring-1 ring-inset',
                meta.badge,
                className,
            )}
        >
            <span className={cx('size-1.5 rounded-full', meta.dot)} />
            {meta.label}
        </span>
    );
}

interface StatusMenuProps {
    value: string;
    onChange: (status: string) => void;
    align?: 'left' | 'right';
    size?: 'sm' | 'lg';
}

export function StatusMenu({ value, onChange, align = 'left', size = 'sm' }: StatusMenuProps) {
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
                        'inline-flex items-center gap-1.5 rounded-full font-medium whitespace-nowrap ring-1 transition-shadow ring-inset hover:shadow-sm',
                        size === 'lg' ? 'px-3 py-1.5 text-sm' : 'px-2 py-0.5 text-xs',
                        current.badge,
                    )}
                >
                    <span className={cx('rounded-full', size === 'lg' ? 'size-2' : 'size-1.5', current.dot)} />
                    {current.label}
                    <ChevronDown className={cx('opacity-60', size === 'lg' ? 'size-4' : 'size-3')} />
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
                                {status.key === value && <Check className="size-4 text-accent" />}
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
