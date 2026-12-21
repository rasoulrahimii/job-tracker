import { router } from '@inertiajs/react';
import { useCallback, useEffect, useState } from 'react';

import { daysBetween } from '@/lib/format';

/**
 * In the browser-only build nobody else holds a copy of the data, so the tracker remembers when the last backup
 * was downloaded and asks again after a while. The note lives in localStorage: losing it only means being asked.
 */
const BACKED_UP = 'backup.downloaded-on';
const SNOOZED = 'backup.asked-on';

const REMIND_AFTER_DAYS = 14;
const SNOOZE_DAYS = 5;
const WORTH_KEEPING = 5;

function read(key: string): string | null {
    try {
        return localStorage.getItem(key);
    } catch {
        return null;
    }
}

function write(key: string, value: string): void {
    try {
        localStorage.setItem(key, value);
    } catch {
        // Private windows may refuse storage; the reminder then simply comes back...
    }
}

export function downloadBackup(today: string): void {
    write(BACKED_UP, today);
    router.get('/backup');
}

export function lastBackup(): string | null {
    return read(BACKED_UP);
}

interface Reminder {
    /** Whether to ask now. */
    due: boolean;
    /** The day of the last download, if there was one. */
    last: string | null;
    download: () => void;
    later: () => void;
}

export function useBackupReminder(enabled: boolean, applications: number, today: string): Reminder {
    const [last, setLast] = useState<string | null>(null);
    const [asked, setAsked] = useState<string | null>(null);
    const [ready, setReady] = useState(false);

    useEffect(() => {
        setLast(read(BACKED_UP));
        setAsked(read(SNOOZED));
        setReady(true);
    }, []);

    const stale = last === null || (daysBetween(last, today) ?? 0) >= REMIND_AFTER_DAYS;
    const snoozed = asked !== null && (daysBetween(asked, today) ?? SNOOZE_DAYS) < SNOOZE_DAYS;

    const download = useCallback(() => {
        setLast(today);
        downloadBackup(today);
    }, [today]);

    const later = useCallback(() => {
        write(SNOOZED, today);
        setAsked(today);
    }, [today]);

    return { due: enabled && ready && applications >= WORTH_KEEPING && stale && !snoozed, last, download, later };
}
