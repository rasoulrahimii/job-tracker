export function cx(...parts: Array<string | false | null | undefined>): string {
    return parts.filter(Boolean).join(' ');
}

function parseDate(value: string): Date | null {
    const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);

    if (!match) {
        return null;
    }

    return new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

export function formatDate(value: string | null | undefined, today: string): string {
    if (!value) {
        return '—';
    }

    const date = parseDate(value);

    if (!date) {
        return value;
    }

    const sameYear = value.slice(0, 4) === today.slice(0, 4);

    return `${MONTHS[date.getMonth()]} ${date.getDate()}${sameYear ? '' : `, ${date.getFullYear()}`}`;
}

export function daysBetween(from: string, to: string): number | null {
    const start = parseDate(from);
    const end = parseDate(to);

    if (!start || !end) {
        return null;
    }

    return Math.round((end.getTime() - start.getTime()) / 86_400_000);
}

export function relativeDay(value: string | null | undefined, today: string): string {
    if (!value) {
        return '';
    }

    const days = daysBetween(value, today);

    if (days === null) {
        return '';
    }

    if (days === 0) {
        return 'today';
    }

    if (days === 1) {
        return 'yesterday';
    }

    if (days === -1) {
        return 'tomorrow';
    }

    if (days < 0) {
        return `in ${humanizeDays(-days)}`;
    }

    return `${humanizeDays(days)} ago`;
}

function humanizeDays(days: number): string {
    if (days < 14) {
        return `${days} days`;
    }

    if (days < 60) {
        return `${Math.round(days / 7)} weeks`;
    }

    if (days < 365) {
        return `${Math.round(days / 30)} months`;
    }

    const years = Math.round((days / 365) * 10) / 10;

    return `${years} ${years === 1 ? 'year' : 'years'}`;
}

export function firstLine(value: string | null | undefined): string {
    return (value ?? '').split('\n').find((line) => line.trim() !== '') ?? '';
}

export function lines(value: string | null | undefined): string[] {
    return (value ?? '')
        .split('\n')
        .map((line) => line.trim())
        .filter((line) => line !== '');
}

export function isUrl(value: string): boolean {
    return /^https?:\/\/\S+$/i.test(value.trim());
}

export function hostname(value: string): string {
    try {
        return new URL(value.trim()).hostname.replace(/^www\./, '');
    } catch {
        return value;
    }
}

export function initials(name: string): string {
    const words = name
        .replace(/\(.*?\)/g, ' ')
        .split(/[\s\-_.]+/)
        .filter(Boolean);

    if (words.length === 0) {
        return '?';
    }

    if (words.length === 1) {
        return words[0].slice(0, 2).toUpperCase();
    }

    return (words[0][0] + words[1][0]).toUpperCase();
}

const AVATAR_TONES = [
    'bg-indigo-100 text-indigo-700 dark:bg-indigo-400/15 dark:text-indigo-300',
    'bg-sky-100 text-sky-700 dark:bg-sky-400/15 dark:text-sky-300',
    'bg-emerald-100 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300',
    'bg-amber-100 text-amber-800 dark:bg-amber-400/15 dark:text-amber-300',
    'bg-rose-100 text-rose-700 dark:bg-rose-400/15 dark:text-rose-300',
    'bg-violet-100 text-violet-700 dark:bg-violet-400/15 dark:text-violet-300',
    'bg-teal-100 text-teal-700 dark:bg-teal-400/15 dark:text-teal-300',
    'bg-orange-100 text-orange-800 dark:bg-orange-400/15 dark:text-orange-300',
];

export function avatarTone(name: string): string {
    let hash = 0;

    for (const char of name) {
        hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
    }

    return AVATAR_TONES[hash % AVATAR_TONES.length];
}

export function plural(count: number, singular: string, pluralForm = `${singular}s`): string {
    return `${count} ${count === 1 ? singular : pluralForm}`;
}
