import { Link, useForm } from '@inertiajs/react';
import { ChevronDown } from 'lucide-react';
import type { FormEvent, ReactNode } from 'react';
import { useMemo, useState } from 'react';

import DatePicker from '@/components/DatePicker';
import { Button, buttonClass, Card, Field, Input, Kbd, Select, Textarea } from '@/components/ui';
import { cx, firstLine, formatDate } from '@/lib/format';
import { statusMeta, STATUSES, WORK_MODES } from '@/lib/statuses';
import type { Application, Category } from '@/types';

/** An application already in the tracker, as much of it as is needed to say "you have applied here before". */
export interface KnownApplication {
    id: number;
    company_name: string;
    position: string;
    status: string;
    applied_on: string | null;
}

export type Prefill = Partial<
    Record<
        | 'company_name'
        | 'position'
        | 'job_url'
        | 'company_website'
        | 'location'
        | 'work_mode'
        | 'salary'
        | 'source'
        | 'job_description',
        string
    >
>;

interface Props {
    application?: Application;
    categories: Category[];
    defaults?: { category_id: number | null; status: string; applied_on: string };
    prefill?: Prefill;
    known?: KnownApplication[];
    today?: string;
}

function companyKey(name: string): string {
    return name
        .toLowerCase()
        .replace(/\(.*?\)/g, ' ')
        .replace(/\b(inc|ltd|llc|gmbh|bv|sa|ag|co|corp|company|limited)\b\.?/g, ' ')
        .replace(/[^\p{L}\p{N}]+/gu, '');
}

export default function ApplicationForm({ application, categories, defaults, prefill, known, today }: Props) {
    const form = useForm({
        company_name: application?.company_name ?? prefill?.company_name ?? '',
        position: application?.position ?? prefill?.position ?? '',
        status: application?.status ?? defaults?.status ?? 'applied',
        category_id: String(application?.category_id ?? defaults?.category_id ?? ''),
        applied_on: application ? (application.applied_on ?? '') : (defaults?.applied_on ?? ''),
        follow_up_on: application?.follow_up_on ?? '',
        location: application?.location ?? prefill?.location ?? '',
        work_mode: application?.work_mode ?? prefill?.work_mode ?? '',
        salary: application?.salary ?? prefill?.salary ?? '',
        visa_sponsorship: application?.visa_sponsorship ?? '',
        job_url: application?.job_url ?? prefill?.job_url ?? '',
        company_website: application?.company_website ?? prefill?.company_website ?? '',
        source: application?.source ?? prefill?.source ?? '',
        notes: application?.notes ?? '',
        cover_letter: application?.cover_letter ?? '',
        job_description: application?.job_description ?? prefill?.job_description ?? '',
    });

    const { data, setData, errors, processing } = form;
    const cancelHref = application ? `/applications/${application.id}` : '/';
    const detailsFilled = Boolean(
        data.location || data.work_mode || data.salary || data.visa_sponsorship || data.company_website || data.source,
    );

    const earlier = useMemo(() => {
        const key = companyKey(data.company_name);

        if (application || !known || key.length < 2) {
            return [];
        }

        return known.filter((item) => companyKey(item.company_name) === key).slice(0, 3);
    }, [application, known, data.company_name]);

    function submit(event?: FormEvent) {
        event?.preventDefault();

        if (application) {
            form.put(`/applications/${application.id}`);
        } else {
            form.post('/applications');
        }
    }

    return (
        <form
            onSubmit={submit}
            onKeyDown={(event) => {
                if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                    submit();
                }
            }}
            className="space-y-5"
        >
            <Card className="p-5 sm:p-6">
                <div className="grid gap-x-4 gap-y-5 sm:grid-cols-2">
                    <Field label="Company" error={errors.company_name}>
                        <Input
                            autoFocus={!application}
                            value={data.company_name}
                            onChange={(event) => setData('company_name', event.target.value)}
                            placeholder="Acme Inc."
                            required
                        />
                    </Field>
                    <Field label="Position" error={errors.position}>
                        <Input
                            value={data.position}
                            onChange={(event) => setData('position', event.target.value)}
                            placeholder="Senior Backend Engineer"
                            required
                        />
                    </Field>

                    {earlier.length > 0 && (
                        <div role="status" className="text-sm leading-relaxed text-ink sm:col-span-2">
                            <span className="mark font-semibold">You have applied here before.</span>
                            <ul className="mt-2 space-y-1">
                                {earlier.map((item) => (
                                    <li key={item.id}>
                                        <Link href={`/applications/${item.id}`} className="font-semibold underline">
                                            {firstLine(item.position) || item.company_name}
                                        </Link>
                                        <span className="text-muted">
                                            , {statusMeta(item.status).label.toLowerCase()}
                                            {item.applied_on &&
                                                today &&
                                                `, applied ${formatDate(item.applied_on, today)}`}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}

                    <Field label="Job posting link" error={errors.job_url} className="sm:col-span-2">
                        <Input
                            value={data.job_url}
                            onChange={(event) => setData('job_url', event.target.value)}
                            placeholder="https://"
                            inputMode="url"
                        />
                    </Field>
                    <Field label="Stage" error={errors.status}>
                        <Select value={data.status} onChange={(event) => setData('status', event.target.value)}>
                            {STATUSES.map((status) => (
                                <option key={status.key} value={status.key}>
                                    {status.label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Category" error={errors.category_id}>
                        <Select
                            value={data.category_id}
                            onChange={(event) => setData('category_id', event.target.value)}
                        >
                            <option value="">No category</option>
                            {categories.map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Applied on" error={errors.applied_on}>
                        <DatePicker
                            label="Applied on"
                            value={data.applied_on}
                            onChange={(date) => setData('applied_on', date)}
                        />
                    </Field>
                    <Field label="Follow up on" hint="A reminder, if you want one" error={errors.follow_up_on}>
                        <DatePicker
                            label="Follow up on"
                            value={data.follow_up_on}
                            onChange={(date) => setData('follow_up_on', date)}
                        />
                    </Field>
                </div>
            </Card>

            <Card className="divide-y divide-line">
                <Collapsible
                    title="Details"
                    summary="Location, work mode, salary, visa, website, where you found it"
                    filled={detailsFilled}
                    defaultOpen={Boolean(application)}
                >
                    <div className="grid gap-x-4 gap-y-5 sm:grid-cols-2">
                        <Field label="Location" error={errors.location}>
                            <Input
                                value={data.location}
                                onChange={(event) => setData('location', event.target.value)}
                                placeholder="Berlin, Germany"
                            />
                        </Field>
                        <Field label="Work mode" error={errors.work_mode}>
                            <Select
                                value={data.work_mode}
                                onChange={(event) => setData('work_mode', event.target.value)}
                            >
                                <option value="">Not specified</option>
                                {WORK_MODES.map((mode) => (
                                    <option key={mode.key} value={mode.key}>
                                        {mode.label}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label="Salary" hint="The range, or what you asked for" error={errors.salary}>
                            <Input
                                value={data.salary}
                                onChange={(event) => setData('salary', event.target.value)}
                                placeholder="€70k–90k, I said 80k"
                            />
                        </Field>
                        <Field label="Visa sponsorship" error={errors.visa_sponsorship}>
                            <Input
                                value={data.visa_sponsorship}
                                onChange={(event) => setData('visa_sponsorship', event.target.value)}
                                placeholder="Yes, no, maybe"
                            />
                        </Field>
                        <Field label="Company website" error={errors.company_website}>
                            <Input
                                value={data.company_website}
                                onChange={(event) => setData('company_website', event.target.value)}
                                placeholder="https://"
                                inputMode="url"
                            />
                        </Field>
                        <Field label="Where you found it" error={errors.source}>
                            <Input
                                value={data.source}
                                onChange={(event) => setData('source', event.target.value)}
                                placeholder="A job board, a referral, a link"
                            />
                        </Field>
                    </div>
                </Collapsible>

                <Collapsible
                    title="Notes"
                    summary="Application questions and your answers, contacts, impressions"
                    filled={data.notes !== ''}
                >
                    <Textarea
                        rows={5}
                        aria-label="Notes"
                        value={data.notes}
                        onChange={(event) => setData('notes', event.target.value)}
                        placeholder="Application questions and your answers, contacts, impressions"
                    />
                    <FieldError message={errors.notes} />
                </Collapsible>

                <Collapsible title="Cover letter" summary="The letter you sent" filled={data.cover_letter !== ''}>
                    <Textarea
                        rows={8}
                        aria-label="Cover letter"
                        value={data.cover_letter}
                        onChange={(event) => setData('cover_letter', event.target.value)}
                        placeholder="Paste the cover letter you sent."
                    />
                    <FieldError message={errors.cover_letter} />
                </Collapsible>

                <Collapsible
                    title="Job posting"
                    summary="Postings disappear. Paste the text to keep a copy you can search"
                    filled={data.job_description !== ''}
                >
                    <Textarea
                        rows={10}
                        aria-label="Job posting"
                        value={data.job_description}
                        onChange={(event) => setData('job_description', event.target.value)}
                        placeholder="Paste the full job description."
                    />
                    <FieldError message={errors.job_description} />
                </Collapsible>
            </Card>

            <div className="sticky bottom-16 -mx-4 flex items-center justify-end gap-2 border-t border-line bg-canvas/92 px-4 py-3 backdrop-blur sm:-mx-6 sm:px-6 lg:bottom-0">
                <span className="mr-auto hidden items-center gap-1.5 text-xs text-faint sm:flex">
                    <Kbd>⌘</Kbd>
                    <Kbd>Enter</Kbd>
                    saves from any field
                </span>
                <Link href={cancelHref} className={buttonClass('ghost')}>
                    Cancel
                </Link>
                <Button type="submit" variant="primary" disabled={processing}>
                    {application ? 'Save changes' : 'Add application'}
                </Button>
            </div>
        </form>
    );
}

function FieldError({ message }: { message?: string }) {
    return message ? <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">{message}</p> : null;
}

interface CollapsibleProps {
    title: string;
    summary: string;
    filled: boolean;
    defaultOpen?: boolean;
    children: ReactNode;
}

function Collapsible({ title, summary, filled, defaultOpen = false, children }: CollapsibleProps) {
    const [open, setOpen] = useState(defaultOpen || filled);

    return (
        <div>
            <button
                type="button"
                onClick={() => setOpen((value) => !value)}
                aria-expanded={open}
                className="flex w-full items-baseline gap-3 px-5 py-4 text-left sm:px-6"
            >
                <span className="shrink-0 text-[15px] font-semibold text-ink">{title}</span>
                <span className="min-w-0 flex-1 truncate text-[13px] text-faint">
                    {!open && (filled ? 'Filled in' : summary)}
                </span>
                <ChevronDown
                    className={cx('size-4 shrink-0 self-center text-muted transition-transform', open && 'rotate-180')}
                />
            </button>
            {open && <div className="px-5 pb-5 sm:px-6 sm:pb-6">{children}</div>}
        </div>
    );
}
