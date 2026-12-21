import { router, usePage } from '@inertiajs/react';
import type { LucideIcon } from 'lucide-react';
import {
    BarChart3,
    Columns3,
    CornerDownLeft,
    Download,
    FolderOpen,
    LayoutList,
    LogOut,
    Monitor,
    Moon,
    Plus,
    Search,
    Settings,
    Sun,
    Upload,
} from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { cx } from '@/lib/format';
import type { Theme } from '@/lib/theme';
import type { SharedProps } from '@/types';

interface Command {
    id: string;
    label: string;
    hint?: string;
    icon: LucideIcon;
    words?: string;
    run: () => void;
}

interface Props {
    open: boolean;
    onClose: () => void;
    setTheme: (theme: Theme) => void;
}

/** One box to get anywhere: type a place or an action, or type anything else to search the applications. */
export function CommandPalette({ open, onClose, setTheme }: Props) {
    const { auth, sidebar, storage } = usePage<SharedProps>().props;
    const [query, setQuery] = useState('');
    const [cursor, setCursor] = useState(0);
    const list = useRef<HTMLUListElement>(null);

    const commands = useMemo<Command[]>(() => {
        const go = (href: string) => () => router.visit(href);

        return [
            {
                id: 'new',
                label: 'New application',
                hint: 'N',
                icon: Plus,
                words: 'add create',
                run: go('/applications/create'),
            },
            { id: 'applications', label: 'Applications', icon: LayoutList, words: 'list home', run: go('/') },
            { id: 'board', label: 'Board', icon: Columns3, words: 'kanban columns', run: go('/board') },
            { id: 'insights', label: 'Insights', icon: BarChart3, words: 'stats numbers funnel', run: go('/insights') },
            ...(sidebar?.categories ?? []).map((category) => ({
                id: `category-${category.id}`,
                label: category.name,
                hint: 'Category',
                icon: FolderOpen,
                run: go(`/?category=${category.id}`),
            })),
            { id: 'import', label: 'Import a spreadsheet', icon: Upload, words: 'csv sheet', run: go('/import') },
            {
                id: 'export',
                label: 'Export as CSV',
                icon: Download,
                words: 'download spreadsheet',
                run: () => {
                    if (storage === 'browser') {
                        router.get('/export');
                    } else {
                        window.location.href = '/export';
                    }
                },
            },
            {
                id: 'settings',
                label: 'Settings',
                icon: Settings,
                words: 'categories backup data sign-in password',
                run: go('/settings'),
            },
            { id: 'light', label: 'Use the light theme', icon: Sun, words: 'appearance', run: () => setTheme('light') },
            { id: 'dark', label: 'Use the dark theme', icon: Moon, words: 'appearance', run: () => setTheme('dark') },
            {
                id: 'system',
                label: 'Match the system theme',
                icon: Monitor,
                words: 'appearance auto',
                run: () => setTheme('system'),
            },
            ...(auth?.enabled
                ? [{ id: 'logout', label: 'Sign out', icon: LogOut, run: () => router.post('/logout') }]
                : []),
        ];
    }, [auth?.enabled, sidebar?.categories, storage, setTheme]);

    const results = useMemo(() => {
        const text = query.trim();
        const words = text.toLowerCase().split(/\s+/).filter(Boolean);
        const matches = commands.filter((command) => {
            const haystack = `${command.label} ${command.words ?? ''}`.toLowerCase();

            return words.every((word) => haystack.includes(word));
        });

        if (text === '') {
            return matches;
        }

        return [
            {
                id: 'search',
                label: `Search applications for “${text}”`,
                icon: Search,
                run: () => router.get('/', { q: text }),
            },
            ...matches,
        ];
    }, [commands, query]);

    useEffect(() => {
        if (open) {
            setQuery('');
            setCursor(0);
        }
    }, [open]);

    useEffect(() => {
        list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
    }, [cursor]);

    if (!open || typeof document === 'undefined') {
        return null;
    }

    function run(command: Command | undefined) {
        if (command) {
            onClose();
            command.run();
        }
    }

    return createPortal(
        <div className="fixed inset-0 z-50 flex items-start justify-center p-3 sm:p-6 sm:pt-[12vh]">
            <div className="fixed inset-0 bg-[#1a1f1c]/45" onClick={onClose} aria-hidden />
            <div
                role="dialog"
                aria-modal="true"
                aria-label="Search or jump to"
                className="relative w-full max-w-xl animate-pop overflow-hidden rounded-sheet bg-surface shadow-pop ring-1 ring-line"
            >
                <div className="flex items-center gap-3 border-b border-line px-4">
                    <Search className="size-4 shrink-0 text-faint" aria-hidden />
                    <input
                        autoFocus
                        value={query}
                        onChange={(event) => {
                            setQuery(event.target.value);
                            setCursor(0);
                        }}
                        onKeyDown={(event) => {
                            if (event.key === 'ArrowDown') {
                                event.preventDefault();
                                setCursor((current) => Math.min(current + 1, results.length - 1));
                            } else if (event.key === 'ArrowUp') {
                                event.preventDefault();
                                setCursor((current) => Math.max(current - 1, 0));
                            } else if (event.key === 'Enter') {
                                event.preventDefault();
                                run(results[cursor]);
                            } else if (event.key === 'Escape') {
                                event.preventDefault();
                                onClose();
                            }
                        }}
                        placeholder="Search applications, or jump to a page"
                        aria-label="Search applications, or jump to a page"
                        aria-controls="command-results"
                        className="h-13 w-full bg-transparent text-[15px] text-ink placeholder:text-faint focus:outline-none"
                    />
                </div>
                <ul
                    ref={list}
                    id="command-results"
                    role="listbox"
                    className="scrollbar-thin max-h-[min(24rem,60vh)] overflow-y-auto p-1.5"
                >
                    {results.map((command, index) => (
                        <li key={command.id} role="option" aria-selected={index === cursor}>
                            <button
                                type="button"
                                tabIndex={-1}
                                onMouseMove={() => setCursor(index)}
                                onClick={() => run(command)}
                                className={cx(
                                    'flex w-full items-center gap-3 rounded-control px-2.5 py-2 text-left text-sm text-ink',
                                    index === cursor && 'bg-subtle',
                                )}
                            >
                                <command.icon className="size-4 shrink-0 text-muted" aria-hidden />
                                <span className="min-w-0 flex-1 truncate">{command.label}</span>
                                {command.hint && <span className="text-xs text-faint">{command.hint}</span>}
                                {index === cursor && <CornerDownLeft className="size-3.5 text-faint" aria-hidden />}
                            </button>
                        </li>
                    ))}
                </ul>
            </div>
        </div>,
        document.body,
    );
}
