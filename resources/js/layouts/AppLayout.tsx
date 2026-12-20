import { Link, router, usePage } from '@inertiajs/react';
import {
    BarChart3,
    BriefcaseBusiness,
    Check,
    Columns3,
    Download,
    HardDrive,
    LayoutList,
    LogOut,
    Menu,
    Monitor,
    Moon,
    Plus,
    Settings,
    Sun,
    Upload,
    X,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';

import { ConfirmHost } from '@/components/confirm';
import { buttonClass } from '@/components/ui';
import { cx } from '@/lib/format';
import { categoryDot } from '@/lib/statuses';
import type { Theme } from '@/lib/theme';
import { useTheme } from '@/lib/theme';
import type { SharedProps } from '@/types';

interface NavItem {
    href: string;
    label: string;
    icon: typeof LayoutList;
    active: (path: string) => boolean;
}

const NAV: NavItem[] = [
    {
        href: '/',
        label: 'Applications',
        icon: LayoutList,
        active: (path) => path === '/' || path.startsWith('/applications'),
    },
    { href: '/board', label: 'Board', icon: Columns3, active: (path) => path.startsWith('/board') },
    { href: '/insights', label: 'Insights', icon: BarChart3, active: (path) => path.startsWith('/insights') },
    { href: '/import', label: 'Import', icon: Upload, active: (path) => path.startsWith('/import') },
    { href: '/settings', label: 'Settings', icon: Settings, active: (path) => path.startsWith('/settings') },
];

const THEMES: Array<{ key: Theme; label: string; icon: typeof Sun }> = [
    { key: 'light', label: 'Light', icon: Sun },
    { key: 'system', label: 'System', icon: Monitor },
    { key: 'dark', label: 'Dark', icon: Moon },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { name, auth, sidebar, storage } = page.props;
    const path = page.url.split('?')[0];
    const query = page.url.split('?')[1] ?? '';
    const activeCategory = path === '/' ? new URLSearchParams(query).get('category') : null;
    const [open, setOpen] = useState(false);
    const [theme, setTheme] = useTheme();

    useEffect(() => setOpen(false), [page.url]);

    const sidebarContent = (
        <div className="flex h-full flex-col">
            <div className="flex h-14 items-center gap-2.5 px-4">
                <span className="flex size-8 items-center justify-center rounded-lg bg-accent text-white shadow-sm">
                    <BriefcaseBusiness className="size-4.5" />
                </span>
                <span className="truncate text-[15px] font-semibold tracking-tight text-ink">{name}</span>
            </div>

            <div className="px-3 pb-2">
                <Link href="/applications/create" className={cx(buttonClass('primary'), 'w-full')}>
                    <Plus className="size-4" />
                    New application
                </Link>
            </div>

            <nav className="scrollbar-thin flex-1 overflow-y-auto px-3 py-2">
                <ul className="space-y-0.5">
                    {NAV.map((item) => {
                        const active = item.active(path);

                        return (
                            <li key={item.href}>
                                <Link
                                    href={item.href}
                                    className={cx(
                                        'flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm font-medium transition-colors',
                                        active
                                            ? 'bg-accent-soft text-accent-ink'
                                            : 'text-muted hover:bg-subtle hover:text-ink',
                                    )}
                                >
                                    <item.icon className="size-4 shrink-0" />
                                    {item.label}
                                    {item.href === '/' && sidebar && (
                                        <span className="ml-auto text-xs font-normal tabular-nums opacity-70">
                                            {sidebar.total}
                                        </span>
                                    )}
                                </Link>
                            </li>
                        );
                    })}
                </ul>

                {sidebar && sidebar.categories.length > 0 && (
                    <>
                        <div className="mt-6 mb-1.5 flex items-center justify-between px-2.5">
                            <span className="text-[11px] font-semibold tracking-wider text-faint uppercase">
                                Categories
                            </span>
                            <Link href="/settings#categories" className="text-xs text-faint hover:text-ink">
                                Edit
                            </Link>
                        </div>
                        <ul className="space-y-0.5">
                            {sidebar.categories.map((category) => {
                                const active = activeCategory === String(category.id);

                                return (
                                    <li key={category.id}>
                                        <Link
                                            href={`/?category=${category.id}`}
                                            className={cx(
                                                'flex items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm transition-colors',
                                                active
                                                    ? 'bg-subtle font-medium text-ink'
                                                    : 'text-muted hover:bg-subtle hover:text-ink',
                                            )}
                                        >
                                            <span
                                                className={cx(
                                                    'size-2 shrink-0 rounded-full',
                                                    categoryDot(category.color),
                                                )}
                                            />
                                            <span className="truncate">{category.name}</span>
                                            <span className="ml-auto text-xs tabular-nums opacity-70">
                                                {category.job_applications_count}
                                            </span>
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </>
                )}
            </nav>

            <div className="space-y-2 border-t border-line p-3">
                {storage === 'browser' && (
                    <Link
                        href="/settings#data"
                        className="flex items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-xs text-faint hover:bg-subtle hover:text-ink"
                    >
                        <HardDrive className="size-4" />
                        Stored only in this browser
                    </Link>
                )}
                <ExportLink
                    storage={storage}
                    className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm text-muted hover:bg-subtle hover:text-ink"
                >
                    <Download className="size-4" />
                    Export CSV
                </ExportLink>
                <div
                    className="flex items-center gap-1 rounded-lg bg-subtle p-0.5"
                    role="radiogroup"
                    aria-label="Theme"
                >
                    {THEMES.map((option) => (
                        <button
                            key={option.key}
                            type="button"
                            role="radio"
                            aria-checked={theme === option.key}
                            title={`${option.label} theme`}
                            onClick={() => setTheme(option.key)}
                            className={cx(
                                'flex h-7 flex-1 items-center justify-center rounded-md transition-colors',
                                theme === option.key ? 'bg-surface text-ink shadow-sm' : 'text-faint hover:text-ink',
                            )}
                        >
                            <option.icon className="size-3.5" />
                        </button>
                    ))}
                </div>
                {auth?.enabled && (
                    <button
                        type="button"
                        onClick={() => router.post('/logout')}
                        className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm text-muted hover:bg-subtle hover:text-ink"
                    >
                        <LogOut className="size-4" />
                        <span className="truncate">Sign out{auth.username ? ` (${auth.username})` : ''}</span>
                    </button>
                )}
            </div>
        </div>
    );

    return (
        <div className="min-h-screen bg-canvas text-ink">
            <aside className="fixed inset-y-0 left-0 z-30 hidden w-60 border-r border-line bg-surface lg:block">
                {sidebarContent}
            </aside>

            <header className="sticky top-0 z-30 flex h-14 items-center gap-3 border-b border-line bg-surface/90 px-4 backdrop-blur lg:hidden">
                <button
                    type="button"
                    aria-label="Open menu"
                    onClick={() => setOpen(true)}
                    className="-ml-1 rounded-md p-1.5 text-muted hover:bg-subtle"
                >
                    <Menu className="size-5" />
                </button>
                <span className="text-[15px] font-semibold tracking-tight">{name}</span>
                <Link href="/applications/create" className={cx(buttonClass('primary', 'sm'), 'ml-auto')}>
                    <Plus className="size-4" />
                    New
                </Link>
            </header>

            {open && (
                <div className="fixed inset-0 z-40 lg:hidden">
                    <div className="absolute inset-0 bg-black/40" onClick={() => setOpen(false)} aria-hidden />
                    <aside className="absolute inset-y-0 left-0 w-64 animate-slide bg-surface shadow-pop">
                        <button
                            type="button"
                            aria-label="Close menu"
                            onClick={() => setOpen(false)}
                            className="absolute top-3.5 right-3 rounded-md p-1 text-faint hover:bg-subtle"
                        >
                            <X className="size-4" />
                        </button>
                        {sidebarContent}
                    </aside>
                </div>
            )}

            <main className="lg:pl-60">{children}</main>

            <Toast />
            <ConfirmHost />
        </div>
    );
}

function Toast() {
    const { flash } = usePage();
    const message = typeof flash?.toast === 'string' ? flash.toast : null;
    const [visible, setVisible] = useState<string | null>(null);
    const timer = useRef<number | undefined>(undefined);

    // Moving to another page must not cancel the countdown, or the message would stay up for good...
    useEffect(() => {
        if (!message) {
            return;
        }

        setVisible(message);
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => setVisible(null), 3500);
    }, [message, flash]);

    useEffect(() => () => window.clearTimeout(timer.current), []);

    if (!visible) {
        return null;
    }

    return (
        <div className="pointer-events-none fixed inset-x-0 bottom-5 z-50 flex justify-center px-4">
            <div
                role="status"
                className="pointer-events-auto flex animate-slide items-center gap-2 rounded-full bg-ink px-4 py-2 text-sm font-medium text-canvas shadow-pop"
            >
                <Check className="size-4 text-emerald-400" />
                {visible}
            </div>
        </div>
    );
}

interface ExportLinkProps {
    storage: SharedProps['storage'] | undefined;
    className: string;
    children: ReactNode;
}

/** The server sends the CSV as a file; in the browser the backend hands it over to be saved. */
export function ExportLink({ storage, className, children }: ExportLinkProps) {
    if (storage === 'browser') {
        return (
            <button type="button" onClick={() => router.get('/export')} className={className}>
                {children}
            </button>
        );
    }

    return (
        <a href="/export" className={className}>
            {children}
        </a>
    );
}

interface PageHeaderProps {
    title: string;
    subtitle?: ReactNode;
    actions?: ReactNode;
}

export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
    return (
        <div className="flex flex-wrap items-end justify-between gap-3">
            <div className="min-w-0">
                <h1 className="truncate text-xl font-semibold tracking-tight text-ink sm:text-2xl">{title}</h1>
                {subtitle && <p className="mt-0.5 text-sm text-muted">{subtitle}</p>}
            </div>
            {actions && <div className="flex items-center gap-2">{actions}</div>}
        </div>
    );
}
