import { Link, router, usePage } from '@inertiajs/react';
import {
    BarChart3,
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
    Search,
    Settings,
    Sun,
    Upload,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';

import { CommandPalette } from '@/components/command';
import { ConfirmHost } from '@/components/confirm';
import { Button, buttonClass, Kbd, Popover } from '@/components/ui';
import { useBackupReminder } from '@/lib/backup';
import { cx, formatDate, plural } from '@/lib/format';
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
];

const THEMES: Array<{ key: Theme; label: string; icon: typeof Sun }> = [
    { key: 'light', label: 'Light', icon: Sun },
    { key: 'system', label: 'System', icon: Monitor },
    { key: 'dark', label: 'Dark', icon: Moon },
];

const MENU_LINK = 'flex w-full items-center gap-2.5 rounded-control px-2.5 py-2 text-sm text-ink hover:bg-subtle';

function isTyping(target: EventTarget | null): boolean {
    const element = target as HTMLElement | null;

    return (
        element !== null &&
        (element.tagName === 'INPUT' ||
            element.tagName === 'TEXTAREA' ||
            element.tagName === 'SELECT' ||
            element.isContentEditable)
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { name, auth, sidebar, storage, today } = page.props;
    const path = page.url.split('?')[0];
    const [palette, setPalette] = useState(false);
    const [theme, setTheme] = useTheme();
    const backup = useBackupReminder(storage === 'browser', sidebar?.total ?? 0, today);

    useEffect(() => setPalette(false), [page.url]);

    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'k' && (event.metaKey || event.ctrlKey)) {
                event.preventDefault();
                setPalette((open) => !open);

                return;
            }

            if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey || isTyping(event.target)) {
                return;
            }

            if (event.key === '/') {
                event.preventDefault();
                setPalette(true);
            } else if (event.key === 'n') {
                event.preventDefault();
                router.visit('/applications/create');
            }
        };

        document.addEventListener('keydown', onKey);

        return () => document.removeEventListener('keydown', onKey);
    }, []);

    return (
        <div className="min-h-screen bg-canvas text-ink">
            <header className="sticky top-0 z-30 border-b border-line bg-canvas/92 backdrop-blur">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-2 px-4 sm:px-6 lg:px-8">
                    <Link href="/" className="mr-3 flex items-center gap-2 rounded-control lg:mr-6">
                        <span aria-hidden className="h-[18px] w-2.5 -skew-x-12 rounded-[3px] bg-marker" />
                        <span className="display text-[19px] whitespace-nowrap text-ink">{name}</span>
                    </Link>

                    <nav aria-label="Main" className="hidden items-center gap-1 lg:flex">
                        {NAV.map((item) => {
                            const active = item.active(path);

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    className={cx(
                                        'rounded-control px-3 py-1.5 text-sm font-semibold transition-colors',
                                        active ? 'text-ink' : 'text-muted hover:text-ink',
                                    )}
                                >
                                    <span className={cx(active && 'mark')}>{item.label}</span>
                                    {item.href === '/' && sidebar && sidebar.total > 0 && (
                                        <span className="ml-2 font-medium text-faint tabular-nums">
                                            {sidebar.total}
                                        </span>
                                    )}
                                </Link>
                            );
                        })}
                    </nav>

                    <div className="ml-auto flex items-center gap-2">
                        <button
                            type="button"
                            onClick={() => setPalette(true)}
                            className="hidden h-9 w-56 items-center gap-2 rounded-control px-3 text-sm text-faint ring-1 ring-line transition-colors ring-inset hover:text-muted hover:ring-line-strong md:flex"
                        >
                            <Search className="size-4" aria-hidden />
                            <span className="flex-1 text-left">Search or jump to</span>
                            <Kbd>⌘K</Kbd>
                        </button>
                        <button
                            type="button"
                            aria-label="Search or jump to"
                            onClick={() => setPalette(true)}
                            className="rounded-control p-2 text-muted hover:bg-subtle hover:text-ink md:hidden"
                        >
                            <Search className="size-5" />
                        </button>

                        <Link href="/applications/create" className={buttonClass('primary')}>
                            <Plus className="size-4" />
                            <span className="hidden sm:inline">New application</span>
                            <span className="sm:hidden">New</span>
                        </Link>

                        <span className="hidden lg:block">
                            <Popover
                                align="right"
                                className="w-64 p-1.5"
                                trigger={({ toggle, open }) => (
                                    <button
                                        type="button"
                                        aria-label="Menu"
                                        aria-expanded={open}
                                        onClick={toggle}
                                        className={cx(
                                            'rounded-control p-2 text-muted hover:bg-subtle hover:text-ink',
                                            open && 'bg-subtle text-ink',
                                        )}
                                    >
                                        <Menu className="size-5" />
                                    </button>
                                )}
                            >
                                {(close) => (
                                    <div onClick={close}>
                                        <Link href="/import" className={MENU_LINK}>
                                            <Upload className="size-4 text-muted" />
                                            Import a spreadsheet
                                        </Link>
                                        <ExportLink storage={storage} className={MENU_LINK}>
                                            <Download className="size-4 text-muted" />
                                            Export as CSV
                                        </ExportLink>
                                        <Link href="/settings" className={MENU_LINK}>
                                            <Settings className="size-4 text-muted" />
                                            Settings
                                        </Link>
                                        <div className="my-1.5 border-t border-line" />
                                        <ThemeSwitch theme={theme} setTheme={setTheme} />
                                        {storage === 'browser' && (
                                            <Link
                                                href="/settings#data"
                                                className="mt-1.5 flex items-start gap-2.5 rounded-control px-2.5 py-2 text-xs leading-snug text-muted hover:bg-subtle hover:text-ink"
                                            >
                                                <HardDrive className="mt-px size-4 shrink-0" />
                                                Stored only in this browser. Keep a backup.
                                            </Link>
                                        )}
                                        {auth?.enabled && (
                                            <button
                                                type="button"
                                                onClick={() => router.post('/logout')}
                                                className={cx(MENU_LINK, 'mt-1')}
                                            >
                                                <LogOut className="size-4 text-muted" />
                                                <span className="truncate">
                                                    Sign out{auth.username ? ` (${auth.username})` : ''}
                                                </span>
                                            </button>
                                        )}
                                    </div>
                                )}
                            </Popover>
                        </span>
                    </div>
                </div>
            </header>

            {backup.due && (
                <div role="status" className="border-b border-line bg-marker-wash/45">
                    <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-4 gap-y-2 px-4 py-2.5 text-sm text-ink sm:px-6 lg:px-8">
                        <p className="min-w-0 flex-1">
                            <span className="font-semibold">
                                {plural(sidebar?.total ?? 0, 'application')} live only in this browser.
                            </span>{' '}
                            {backup.last
                                ? `The last backup was downloaded on ${formatDate(backup.last, today)}.`
                                : 'No backup has been downloaded yet.'}
                        </p>
                        <span className="flex gap-2">
                            <Button size="sm" variant="primary" onClick={backup.download}>
                                <Download className="size-3.5" />
                                Download a backup
                            </Button>
                            <Button size="sm" variant="ghost" onClick={backup.later}>
                                Not now
                            </Button>
                        </span>
                    </div>
                </div>
            )}

            <main className="pb-20 lg:pb-0">{children}</main>

            <nav
                aria-label="Main"
                className="fixed inset-x-0 bottom-0 z-30 grid grid-cols-4 border-t border-line bg-canvas/95 pb-[env(safe-area-inset-bottom)] backdrop-blur lg:hidden"
            >
                {NAV.map((item) => {
                    const active = item.active(path);

                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={active ? 'page' : undefined}
                            className={cx(
                                'flex flex-col items-center gap-0.5 py-2 text-[11px] font-semibold',
                                active ? 'text-ink' : 'text-faint',
                            )}
                        >
                            <item.icon className="size-5" />
                            <span className={cx(active && 'mark')}>{item.label}</span>
                        </Link>
                    );
                })}
                <button
                    type="button"
                    onClick={() => setPalette(true)}
                    className="flex flex-col items-center gap-0.5 py-2 text-[11px] font-semibold text-faint"
                >
                    <Menu className="size-5" />
                    More
                </button>
            </nav>

            <CommandPalette open={palette} onClose={() => setPalette(false)} setTheme={setTheme} />
            <Toast />
            <ConfirmHost />
        </div>
    );
}

function ThemeSwitch({ theme, setTheme }: { theme: Theme; setTheme: (theme: Theme) => void }) {
    return (
        <div
            className="flex items-center gap-1 rounded-control bg-subtle p-0.5"
            role="radiogroup"
            aria-label="Theme"
            onClick={(event) => event.stopPropagation()}
        >
            {THEMES.map((option) => (
                <button
                    key={option.key}
                    type="button"
                    role="radio"
                    aria-checked={theme === option.key}
                    onClick={() => setTheme(option.key)}
                    className={cx(
                        'flex h-7 flex-1 items-center justify-center gap-1.5 rounded-[5px] text-xs font-medium transition-colors',
                        theme === option.key ? 'bg-surface text-ink ring-1 ring-line' : 'text-muted hover:text-ink',
                    )}
                >
                    <option.icon className="size-3.5" />
                    {option.label}
                </button>
            ))}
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
        <div className="pointer-events-none fixed inset-x-0 bottom-20 z-50 flex justify-center px-4 lg:bottom-6">
            <div
                role="status"
                className="pointer-events-auto flex animate-slide items-center gap-2 rounded-control bg-ink px-4 py-2.5 text-sm font-medium text-canvas shadow-pop"
            >
                <Check className="size-4 text-marker" />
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

/** The column every page sits in. */
export function Page({ narrow = false, children }: { narrow?: boolean; children: ReactNode }) {
    return (
        <div className={cx('mx-auto space-y-7 px-4 py-7 sm:px-6 lg:px-8 lg:py-10', narrow ? 'max-w-3xl' : 'max-w-6xl')}>
            {children}
        </div>
    );
}

interface PageHeaderProps {
    title: string;
    subtitle?: ReactNode;
    actions?: ReactNode;
}

export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
    return (
        <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
            <div className="min-w-0">
                <h1 className="display text-[2rem] text-ink sm:text-[2.75rem]">{title}</h1>
                {subtitle && <p className="mt-2 text-[15px] text-muted">{subtitle}</p>}
            </div>
            {actions && <div className="flex items-center gap-2">{actions}</div>}
        </div>
    );
}
