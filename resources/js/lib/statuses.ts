import type { LucideIcon } from 'lucide-react';
import {
    Bookmark,
    CalendarClock,
    CircleSlash,
    ClipboardList,
    FileCheck2,
    Flag,
    Ghost,
    Gift,
    Handshake,
    LogOut,
    MessageSquare,
    MessagesSquare,
    PartyPopper,
    PhoneCall,
    RefreshCw,
    Send,
    StickyNote,
    Trophy,
    UserRoundSearch,
    XCircle,
} from 'lucide-react';

export type StatusKey =
    | 'saved'
    | 'applied'
    | 'screening'
    | 'assessment'
    | 'interviewing'
    | 'offer'
    | 'accepted'
    | 'rejected'
    | 'withdrawn'
    | 'no_response';

export interface StatusMeta {
    key: StatusKey;
    label: string;
    hint: string;
    icon: LucideIcon;
    group: 'active' | 'closed';
    badge: string;
    dot: string;
    bar: string;
}

export const STATUSES: StatusMeta[] = [
    {
        key: 'saved',
        label: 'Saved',
        hint: 'Interesting, not applied yet',
        icon: Bookmark,
        group: 'active',
        badge: 'bg-zinc-100 text-zinc-700 ring-zinc-500/20 dark:bg-zinc-400/10 dark:text-zinc-300 dark:ring-zinc-400/20',
        dot: 'bg-zinc-400',
        bar: 'bg-zinc-400',
    },
    {
        key: 'applied',
        label: 'Applied',
        hint: 'Application sent, waiting to hear back',
        icon: Send,
        group: 'active',
        badge: 'bg-blue-50 text-blue-700 ring-blue-600/20 dark:bg-blue-400/10 dark:text-blue-300 dark:ring-blue-400/25',
        dot: 'bg-blue-500',
        bar: 'bg-blue-500',
    },
    {
        key: 'screening',
        label: 'Screening',
        hint: 'Recruiter or HR conversation',
        icon: PhoneCall,
        group: 'active',
        badge: 'bg-cyan-50 text-cyan-700 ring-cyan-600/20 dark:bg-cyan-400/10 dark:text-cyan-300 dark:ring-cyan-400/25',
        dot: 'bg-cyan-500',
        bar: 'bg-cyan-500',
    },
    {
        key: 'assessment',
        label: 'Assessment',
        hint: 'Take-home assignment or test',
        icon: ClipboardList,
        group: 'active',
        badge: 'bg-amber-50 text-amber-800 ring-amber-600/25 dark:bg-amber-400/10 dark:text-amber-300 dark:ring-amber-400/25',
        dot: 'bg-amber-500',
        bar: 'bg-amber-500',
    },
    {
        key: 'interviewing',
        label: 'Interviewing',
        hint: 'Technical or team interviews',
        icon: MessagesSquare,
        group: 'active',
        badge: 'bg-violet-50 text-violet-700 ring-violet-600/20 dark:bg-violet-400/10 dark:text-violet-300 dark:ring-violet-400/25',
        dot: 'bg-violet-500',
        bar: 'bg-violet-500',
    },
    {
        key: 'offer',
        label: 'Offer',
        hint: 'Offer received, deciding',
        icon: Gift,
        group: 'active',
        badge: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20 dark:bg-emerald-400/10 dark:text-emerald-300 dark:ring-emerald-400/25',
        dot: 'bg-emerald-500',
        bar: 'bg-emerald-500',
    },
    {
        key: 'accepted',
        label: 'Accepted',
        hint: 'You took the offer',
        icon: Trophy,
        group: 'closed',
        badge: 'bg-green-100 text-green-800 ring-green-600/25 dark:bg-green-400/15 dark:text-green-300 dark:ring-green-400/30',
        dot: 'bg-green-600',
        bar: 'bg-green-600',
    },
    {
        key: 'rejected',
        label: 'Rejected',
        hint: 'They said no',
        icon: XCircle,
        group: 'closed',
        badge: 'bg-rose-50 text-rose-700 ring-rose-600/20 dark:bg-rose-400/10 dark:text-rose-300 dark:ring-rose-400/25',
        dot: 'bg-rose-500',
        bar: 'bg-rose-500',
    },
    {
        key: 'withdrawn',
        label: 'Withdrawn',
        hint: 'You stepped out or declined',
        icon: LogOut,
        group: 'closed',
        badge: 'bg-orange-50 text-orange-800 ring-orange-600/20 dark:bg-orange-400/10 dark:text-orange-300 dark:ring-orange-400/25',
        dot: 'bg-orange-500',
        bar: 'bg-orange-500',
    },
    {
        key: 'no_response',
        label: 'No response',
        hint: 'Never heard back',
        icon: Ghost,
        group: 'closed',
        badge: 'bg-stone-100 text-stone-600 ring-stone-500/20 dark:bg-stone-400/10 dark:text-stone-400 dark:ring-stone-400/20',
        dot: 'bg-stone-400',
        bar: 'bg-stone-400',
    },
];

export const STATUS_BY_KEY = Object.fromEntries(STATUSES.map((status) => [status.key, status])) as Record<
    StatusKey,
    StatusMeta
>;

export function statusMeta(key: string): StatusMeta {
    return STATUS_BY_KEY[key as StatusKey] ?? STATUS_BY_KEY.applied;
}

export type EventKind =
    | 'note'
    | 'applied'
    | 'contact'
    | 'screening'
    | 'assignment'
    | 'technical_interview'
    | 'interview'
    | 'final_interview'
    | 'offer'
    | 'rejection'
    | 'follow_up'
    | 'status_change'
    | 'outcome';

export interface EventKindMeta {
    key: EventKind;
    label: string;
    icon: LucideIcon;
    tone: string;
    placeholder: string;
    selectable: boolean;
}

export const EVENT_KINDS: EventKindMeta[] = [
    {
        key: 'note',
        label: 'Note',
        icon: StickyNote,
        tone: 'bg-zinc-100 text-zinc-600 dark:bg-zinc-400/10 dark:text-zinc-300',
        placeholder: 'Anything worth remembering…',
        selectable: true,
    },
    {
        key: 'contact',
        label: 'Recruiter contact',
        icon: UserRoundSearch,
        tone: 'bg-sky-100 text-sky-700 dark:bg-sky-400/10 dark:text-sky-300',
        placeholder: 'Who reached out, and what did they say?',
        selectable: true,
    },
    {
        key: 'screening',
        label: 'HR / screening call',
        icon: PhoneCall,
        tone: 'bg-cyan-100 text-cyan-700 dark:bg-cyan-400/10 dark:text-cyan-300',
        placeholder: 'Who did you talk to? What did you discuss? Salary expectations?',
        selectable: true,
    },
    {
        key: 'assignment',
        label: 'Assignment',
        icon: ClipboardList,
        tone: 'bg-amber-100 text-amber-800 dark:bg-amber-400/10 dark:text-amber-300',
        placeholder: 'What was the assignment? Deadline? How did it go?',
        selectable: true,
    },
    {
        key: 'technical_interview',
        label: 'Technical interview',
        icon: MessagesSquare,
        tone: 'bg-violet-100 text-violet-700 dark:bg-violet-400/10 dark:text-violet-300',
        placeholder: 'Interviewers, questions asked, what went well, what did not…',
        selectable: true,
    },
    {
        key: 'interview',
        label: 'Interview',
        icon: MessageSquare,
        tone: 'bg-violet-100 text-violet-700 dark:bg-violet-400/10 dark:text-violet-300',
        placeholder: 'Who was there and what did you discuss?',
        selectable: true,
    },
    {
        key: 'final_interview',
        label: 'Final interview',
        icon: Handshake,
        tone: 'bg-fuchsia-100 text-fuchsia-700 dark:bg-fuchsia-400/10 dark:text-fuchsia-300',
        placeholder: 'Who was there and what did you discuss?',
        selectable: true,
    },
    {
        key: 'offer',
        label: 'Offer',
        icon: PartyPopper,
        tone: 'bg-emerald-100 text-emerald-700 dark:bg-emerald-400/10 dark:text-emerald-300',
        placeholder: 'Salary, benefits, start date, deadline to answer…',
        selectable: true,
    },
    {
        key: 'rejection',
        label: 'Rejection',
        icon: CircleSlash,
        tone: 'bg-rose-100 text-rose-700 dark:bg-rose-400/10 dark:text-rose-300',
        placeholder: 'Any feedback they gave?',
        selectable: true,
    },
    {
        key: 'follow_up',
        label: 'Follow-up',
        icon: CalendarClock,
        tone: 'bg-indigo-100 text-indigo-700 dark:bg-indigo-400/10 dark:text-indigo-300',
        placeholder: 'What did you send or ask?',
        selectable: true,
    },
    {
        key: 'applied',
        label: 'Applied',
        icon: FileCheck2,
        tone: 'bg-blue-100 text-blue-700 dark:bg-blue-400/10 dark:text-blue-300',
        placeholder: 'How did you apply?',
        selectable: true,
    },
    {
        key: 'outcome',
        label: 'Outcome',
        icon: Flag,
        tone: 'bg-stone-100 text-stone-700 dark:bg-stone-400/10 dark:text-stone-300',
        placeholder: 'How did it end?',
        selectable: true,
    },
    {
        key: 'status_change',
        label: 'Status changed',
        icon: RefreshCw,
        tone: 'bg-zinc-100 text-zinc-500 dark:bg-zinc-400/10 dark:text-zinc-400',
        placeholder: '',
        selectable: false,
    },
];

export const EVENT_KIND_BY_KEY = Object.fromEntries(EVENT_KINDS.map((kind) => [kind.key, kind])) as Record<
    EventKind,
    EventKindMeta
>;

export function eventKindMeta(key: string): EventKindMeta {
    return EVENT_KIND_BY_KEY[key as EventKind] ?? EVENT_KIND_BY_KEY.note;
}

export const WORK_MODES = [
    { key: 'remote', label: 'Remote' },
    { key: 'hybrid', label: 'Hybrid' },
    { key: 'onsite', label: 'On-site' },
] as const;

export function workModeLabel(key: string | null | undefined): string | null {
    return WORK_MODES.find((mode) => mode.key === key)?.label ?? null;
}

export const CATEGORY_COLORS = [
    'indigo',
    'sky',
    'emerald',
    'amber',
    'rose',
    'violet',
    'teal',
    'orange',
    'zinc',
] as const;

export const CATEGORY_DOT: Record<string, string> = {
    indigo: 'bg-indigo-500',
    sky: 'bg-sky-500',
    emerald: 'bg-emerald-500',
    amber: 'bg-amber-500',
    rose: 'bg-rose-500',
    violet: 'bg-violet-500',
    teal: 'bg-teal-500',
    orange: 'bg-orange-500',
    zinc: 'bg-zinc-400',
};

export function categoryDot(color: string | null | undefined): string {
    return CATEGORY_DOT[color ?? 'zinc'] ?? CATEGORY_DOT.zinc;
}
