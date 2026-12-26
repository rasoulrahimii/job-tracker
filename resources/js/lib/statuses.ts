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
        dot: 'bg-zinc-400',
        bar: 'bg-zinc-400',
    },
    {
        key: 'applied',
        label: 'Applied',
        hint: 'Application sent, waiting to hear back',
        icon: Send,
        group: 'active',
        dot: 'bg-blue-500',
        bar: 'bg-blue-500',
    },
    {
        key: 'screening',
        label: 'Screening',
        hint: 'Recruiter or HR conversation',
        icon: PhoneCall,
        group: 'active',
        dot: 'bg-cyan-500',
        bar: 'bg-cyan-500',
    },
    {
        key: 'assessment',
        label: 'Assessment',
        hint: 'Take-home assignment or test',
        icon: ClipboardList,
        group: 'active',
        dot: 'bg-amber-500',
        bar: 'bg-amber-500',
    },
    {
        key: 'interviewing',
        label: 'Interviewing',
        hint: 'Technical or team interviews',
        icon: MessagesSquare,
        group: 'active',
        dot: 'bg-violet-500',
        bar: 'bg-violet-500',
    },
    {
        key: 'offer',
        label: 'Offer',
        hint: 'Offer received, deciding',
        icon: Gift,
        group: 'active',
        dot: 'bg-emerald-500',
        bar: 'bg-emerald-500',
    },
    {
        key: 'accepted',
        label: 'Accepted',
        hint: 'You took the offer',
        icon: Trophy,
        group: 'closed',
        dot: 'bg-green-600',
        bar: 'bg-green-600',
    },
    {
        key: 'rejected',
        label: 'Rejected',
        hint: 'They said no',
        icon: XCircle,
        group: 'closed',
        dot: 'bg-rose-500',
        bar: 'bg-rose-500',
    },
    {
        key: 'withdrawn',
        label: 'Withdrawn',
        hint: 'You stepped out or declined',
        icon: LogOut,
        group: 'closed',
        dot: 'bg-orange-500',
        bar: 'bg-orange-500',
    },
    {
        key: 'no_response',
        label: 'No response',
        hint: 'Never heard back',
        icon: Ghost,
        group: 'closed',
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
    placeholder: string;
    selectable: boolean;
}

export const EVENT_KINDS: EventKindMeta[] = [
    {
        key: 'note',
        label: 'Note',
        icon: StickyNote,
        placeholder: 'Anything worth remembering…',
        selectable: true,
    },
    {
        key: 'contact',
        label: 'Recruiter contact',
        icon: UserRoundSearch,
        placeholder: 'Who reached out, and what did they say?',
        selectable: true,
    },
    {
        key: 'screening',
        label: 'HR / screening call',
        icon: PhoneCall,
        placeholder: 'Who did you talk to? What did you discuss? Salary expectations?',
        selectable: true,
    },
    {
        key: 'assignment',
        label: 'Assignment',
        icon: ClipboardList,
        placeholder: 'What was the assignment? Deadline? How did it go?',
        selectable: true,
    },
    {
        key: 'technical_interview',
        label: 'Technical interview',
        icon: MessagesSquare,
        placeholder: 'Interviewers, questions asked, what went well, what did not…',
        selectable: true,
    },
    {
        key: 'interview',
        label: 'Interview',
        icon: MessageSquare,
        placeholder: 'Who was there and what did you discuss?',
        selectable: true,
    },
    {
        key: 'final_interview',
        label: 'Final interview',
        icon: Handshake,
        placeholder: 'Who was there and what did you discuss?',
        selectable: true,
    },
    {
        key: 'offer',
        label: 'Offer',
        icon: PartyPopper,
        placeholder: 'Salary, benefits, start date, deadline to answer…',
        selectable: true,
    },
    {
        key: 'rejection',
        label: 'Rejection',
        icon: CircleSlash,
        placeholder: 'Any feedback they gave?',
        selectable: true,
    },
    {
        key: 'follow_up',
        label: 'Follow-up',
        icon: CalendarClock,
        placeholder: 'What did you send or ask?',
        selectable: true,
    },
    {
        key: 'applied',
        label: 'Applied',
        icon: FileCheck2,
        placeholder: 'How did you apply?',
        selectable: true,
    },
    {
        key: 'outcome',
        label: 'Outcome',
        icon: Flag,
        placeholder: 'How did it end?',
        selectable: true,
    },
    {
        key: 'status_change',
        label: 'Status changed',
        icon: RefreshCw,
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

export const ATTACHMENT_KINDS = [
    { key: 'cv', label: 'CV' },
    { key: 'cover_letter', label: 'Cover letter' },
    { key: 'assignment', label: 'Assignment' },
    { key: 'other', label: 'Other' },
];
