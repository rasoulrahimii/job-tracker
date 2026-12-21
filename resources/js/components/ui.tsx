import { ChevronDown, X } from 'lucide-react';
import type {
    ButtonHTMLAttributes,
    InputHTMLAttributes,
    ReactNode,
    SelectHTMLAttributes,
    TextareaHTMLAttributes,
} from 'react';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { cx } from '@/lib/format';

type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger';

const BUTTON_VARIANTS: Record<ButtonVariant, string> = {
    primary: 'bg-ink text-canvas hover:bg-ink/85',
    secondary: 'bg-surface text-ink ring-1 ring-inset ring-line-strong hover:bg-subtle',
    ghost: 'text-muted hover:bg-subtle hover:text-ink',
    danger: 'bg-rose-600 text-white hover:bg-rose-500',
};

export function buttonClass(variant: ButtonVariant = 'secondary', size: 'sm' | 'md' = 'md'): string {
    return cx(
        'inline-flex shrink-0 items-center justify-center gap-1.5 rounded-control font-semibold whitespace-nowrap transition-colors',
        'disabled:cursor-not-allowed disabled:opacity-50',
        size === 'sm' ? 'h-8 px-2.5 text-[13px]' : 'h-9 px-3.5 text-sm',
        BUTTON_VARIANTS[variant],
    );
}

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: ButtonVariant;
    size?: 'sm' | 'md';
}

export function Button({ variant = 'secondary', size = 'md', className, type = 'button', ...props }: ButtonProps) {
    return <button type={type} className={cx(buttonClass(variant, size), className)} {...props} />;
}

export const FIELD_CLASS =
    'block w-full rounded-control bg-surface px-3 text-sm text-ink ring-1 ring-inset ring-line-strong placeholder:text-faint ' +
    'transition-shadow focus:ring-2 focus:ring-accent focus:outline-none disabled:opacity-60';

export function Input({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input className={cx(FIELD_CLASS, 'h-9', className)} {...props} />;
}

export function Textarea({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea className={cx(FIELD_CLASS, 'py-2 leading-relaxed', className)} {...props} />;
}

interface SelectProps extends SelectHTMLAttributes<HTMLSelectElement> {
    /** `filter` is the quiet control used in toolbars; it sizes to `width` instead of filling its row. */
    variant?: 'field' | 'filter';
    width?: string;
}

export function Select({ className, variant = 'field', width, children, ...props }: SelectProps) {
    return (
        <span className={cx('relative block', variant === 'filter' && 'shrink-0', width)}>
            <select
                className={cx(
                    FIELD_CLASS,
                    'h-9 appearance-none pr-8',
                    variant === 'filter' && 'bg-transparent font-medium ring-line',
                    className,
                )}
                {...props}
            >
                {children}
            </select>
            <ChevronDown
                className="pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-faint"
                aria-hidden
            />
        </span>
    );
}

interface FieldProps {
    label: string;
    hint?: string;
    error?: string;
    className?: string;
    children: ReactNode;
}

export function Field({ label, hint, error, className, children }: FieldProps) {
    return (
        <label className={cx('block', className)}>
            <span className="mb-1.5 flex items-baseline justify-between gap-2">
                <span className="text-[13px] font-semibold text-ink">{label}</span>
                {hint && <span className="text-xs text-faint">{hint}</span>}
            </span>
            {children}
            {error && <span className="mt-1 block text-xs text-rose-600 dark:text-rose-400">{error}</span>}
        </label>
    );
}

/** A sheet of paper on the desk: the one container for grouped content. */
export function Card({ className, children }: { className?: string; children: ReactNode }) {
    return <div className={cx('rounded-sheet bg-surface ring-1 ring-line', className)}>{children}</div>;
}

export function Kbd({ children }: { children: ReactNode }) {
    return (
        <kbd className="inline-flex h-5 min-w-5 items-center justify-center rounded border border-line-strong px-1 font-sans text-[11px] font-medium text-muted">
            {children}
        </kbd>
    );
}

interface EmptyStateProps {
    title: string;
    children?: ReactNode;
    action?: ReactNode;
}

export function EmptyState({ title, children, action }: EmptyStateProps) {
    return (
        <div className="px-6 py-14 sm:px-10">
            <h2 className="display text-2xl text-ink sm:text-3xl">{title}</h2>
            {children && <p className="mt-2 max-w-xl text-[15px] leading-relaxed text-muted">{children}</p>}
            {action && <div className="mt-6">{action}</div>}
        </div>
    );
}

interface ModalProps {
    open: boolean;
    onClose: () => void;
    title: string;
    description?: string;
    children: ReactNode;
    width?: string;
}

export function Modal({ open, onClose, title, description, children, width = 'max-w-lg' }: ModalProps) {
    useEffect(() => {
        if (!open) {
            return;
        }

        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                onClose();
            }
        };

        document.addEventListener('keydown', onKey);
        document.body.style.overflow = 'hidden';

        return () => {
            document.removeEventListener('keydown', onKey);
            document.body.style.overflow = '';
        };
    }, [open, onClose]);

    if (!open || typeof document === 'undefined') {
        return null;
    }

    return createPortal(
        <div className="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto p-4 sm:p-8">
            <div className="fixed inset-0 bg-[#1a1f1c]/45" onClick={onClose} aria-hidden />
            <div
                role="dialog"
                aria-modal="true"
                aria-label={title}
                className={cx(
                    'relative my-auto w-full animate-slide rounded-sheet bg-surface shadow-pop ring-1 ring-line',
                    width,
                )}
            >
                <div className="flex items-start justify-between gap-4 px-5 pt-5">
                    <div>
                        <h2 className="display text-xl text-ink">{title}</h2>
                        {description && <p className="mt-1 text-sm text-muted">{description}</p>}
                    </div>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Close"
                        className="-m-1 rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
                    >
                        <X className="size-4" />
                    </button>
                </div>
                <div className="px-5 py-5">{children}</div>
            </div>
        </div>,
        document.body,
    );
}

interface PopoverProps {
    trigger: (props: { open: boolean; toggle: () => void }) => ReactNode;
    children: (close: () => void) => ReactNode;
    align?: 'left' | 'right';
    className?: string;
}

export function Popover({ trigger, children, align = 'left', className }: PopoverProps) {
    const [open, setOpen] = useState(false);
    const root = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) {
            return;
        }

        const onPointer = (event: MouseEvent) => {
            if (root.current && !root.current.contains(event.target as Node)) {
                setOpen(false);
            }
        };

        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                setOpen(false);
            }
        };

        document.addEventListener('mousedown', onPointer);
        document.addEventListener('keydown', onKey);

        return () => {
            document.removeEventListener('mousedown', onPointer);
            document.removeEventListener('keydown', onKey);
        };
    }, [open]);

    return (
        <div ref={root} className="relative inline-block">
            {trigger({ open, toggle: () => setOpen((value) => !value) })}
            {open && (
                <div
                    className={cx(
                        'absolute z-40 mt-1.5 min-w-48 animate-pop rounded-sheet bg-surface p-1 shadow-pop ring-1 ring-line',
                        align === 'right' ? 'right-0 origin-top-right' : 'left-0 origin-top-left',
                        className,
                    )}
                >
                    {children(() => setOpen(false))}
                </div>
            )}
        </div>
    );
}

interface MenuItemProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    active?: boolean;
    danger?: boolean;
}

export function MenuItem({ active, danger, className, children, ...props }: MenuItemProps) {
    return (
        <button
            type="button"
            className={cx(
                'flex w-full items-center gap-2 rounded-control px-2.5 py-1.5 text-left text-sm transition-colors',
                danger
                    ? 'text-rose-600 hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-400/10'
                    : 'text-ink hover:bg-subtle',
                active && 'bg-subtle font-semibold',
                className,
            )}
            {...props}
        >
            {children}
        </button>
    );
}
