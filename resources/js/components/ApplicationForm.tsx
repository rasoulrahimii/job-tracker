import { Link, useForm } from '@inertiajs/react';
import { ChevronDown } from 'lucide-react';
import type { FormEvent, ReactNode } from 'react';
import { useState } from 'react';

import { Button, buttonClass, Card, Field, Input, Select, Textarea } from '@/components/ui';
import { cx } from '@/lib/format';
import { STATUSES, WORK_MODES } from '@/lib/statuses';
import type { Application, Category } from '@/types';

interface Props {
    application?: Application;
    categories: Category[];
    defaults?: { category_id: number | null; status: string; applied_on: string };
}

export default function ApplicationForm({ application, categories, defaults }: Props) {
    const form = useForm({
        company_name: application?.company_name ?? '',
        position: application?.position ?? '',
        status: application?.status ?? defaults?.status ?? 'applied',
        category_id: String(application?.category_id ?? defaults?.category_id ?? ''),
        applied_on: application ? (application.applied_on ?? '') : (defaults?.applied_on ?? ''),
        follow_up_on: application?.follow_up_on ?? '',
        location: application?.location ?? '',
        work_mode: application?.work_mode ?? '',
        salary: application?.salary ?? '',
        visa_sponsorship: application?.visa_sponsorship ?? '',
        job_url: application?.job_url ?? '',
        company_website: application?.company_website ?? '',
        source: application?.source ?? '',
        notes: application?.notes ?? '',
        cover_letter: application?.cover_letter ?? '',
        job_description: application?.job_description ?? '',
    });

    const { data, setData, errors, processing } = form;
    const cancelHref = application ? `/applications/${application.id}` : '/';

    function submit(event: FormEvent) {
        event.preventDefault();

        if (application) {
            form.put(`/applications/${application.id}`);
        } else {
            form.post('/applications');
        }
    }

    return (
        <form onSubmit={submit} className="space-y-5">
            <Card className="p-5">
                <SectionTitle title="The role" hint="Only the company and position are required." />
                <div className="grid gap-4 sm:grid-cols-2">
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
                    <Field label="Job posting link" error={errors.job_url} className="sm:col-span-2">
                        <Input
                            value={data.job_url}
                            onChange={(event) => setData('job_url', event.target.value)}
                            placeholder="https://…"
                            inputMode="url"
                        />
                    </Field>
                    <Field label="Status" error={errors.status}>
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
                        <Input
                            type="date"
                            value={data.applied_on}
                            onChange={(event) => setData('applied_on', event.target.value)}
                        />
                    </Field>
                    <Field label="Follow up on" hint="Optional reminder" error={errors.follow_up_on}>
                        <Input
                            type="date"
                            value={data.follow_up_on}
                            onChange={(event) => setData('follow_up_on', event.target.value)}
                        />
                    </Field>
                </div>
            </Card>

            <Card className="p-5">
                <SectionTitle title="Details" />
                <div className="grid gap-4 sm:grid-cols-2">
                    <Field label="Location" error={errors.location}>
                        <Input
                            value={data.location}
                            onChange={(event) => setData('location', event.target.value)}
                            placeholder="Porto, Portugal"
                        />
                    </Field>
                    <Field label="Work mode" error={errors.work_mode}>
                        <Select value={data.work_mode} onChange={(event) => setData('work_mode', event.target.value)}>
                            <option value="">Not specified</option>
                            {WORK_MODES.map((mode) => (
                                <option key={mode.key} value={mode.key}>
                                    {mode.label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Salary" hint="Range, or what you asked for" error={errors.salary}>
                        <Input
                            value={data.salary}
                            onChange={(event) => setData('salary', event.target.value)}
                            placeholder="€70k–90k · I said 80k"
                        />
                    </Field>
                    <Field label="Visa sponsorship" error={errors.visa_sponsorship}>
                        <Input
                            value={data.visa_sponsorship}
                            onChange={(event) => setData('visa_sponsorship', event.target.value)}
                            placeholder="Yes, no, maybe…"
                        />
                    </Field>
                    <Field label="Company website" error={errors.company_website}>
                        <Input
                            value={data.company_website}
                            onChange={(event) => setData('company_website', event.target.value)}
                            placeholder="https://…"
                            inputMode="url"
                        />
                    </Field>
                    <Field label="Where you found it" error={errors.source}>
                        <Input
                            value={data.source}
                            onChange={(event) => setData('source', event.target.value)}
                            placeholder="LinkedIn, a referral, a job board link…"
                        />
                    </Field>
                </div>
            </Card>

            <Collapsible title="Notes" filled={data.notes !== ''} defaultOpen>
                <Textarea
                    rows={5}
                    value={data.notes}
                    onChange={(event) => setData('notes', event.target.value)}
                    placeholder="Application questions and your answers, contacts, impressions…"
                />
                <FieldError message={errors.notes} />
            </Collapsible>

            <Collapsible title="Cover letter" filled={data.cover_letter !== ''}>
                <Textarea
                    rows={8}
                    value={data.cover_letter}
                    onChange={(event) => setData('cover_letter', event.target.value)}
                    placeholder="Paste the cover letter you sent."
                />
                <FieldError message={errors.cover_letter} />
            </Collapsible>

            <Collapsible title="Job posting" filled={data.job_description !== ''}>
                <Textarea
                    rows={10}
                    value={data.job_description}
                    onChange={(event) => setData('job_description', event.target.value)}
                    placeholder="Paste the full job description. Postings disappear; this keeps a copy you can search."
                />
                <FieldError message={errors.job_description} />
            </Collapsible>

            <div className="sticky bottom-0 -mx-4 flex items-center justify-end gap-2 border-t border-line bg-canvas/90 px-4 py-3 backdrop-blur sm:-mx-6 sm:px-6">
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

function SectionTitle({ title, hint }: { title: string; hint?: string }) {
    return (
        <div className="mb-4 flex items-baseline justify-between gap-3">
            <h2 className="text-sm font-semibold text-ink">{title}</h2>
            {hint && <span className="text-xs text-faint">{hint}</span>}
        </div>
    );
}

function FieldError({ message }: { message?: string }) {
    return message ? <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">{message}</p> : null;
}

interface CollapsibleProps {
    title: string;
    filled: boolean;
    defaultOpen?: boolean;
    children: ReactNode;
}

function Collapsible({ title, filled, defaultOpen = false, children }: CollapsibleProps) {
    const [open, setOpen] = useState(defaultOpen || filled);

    return (
        <Card>
            <button
                type="button"
                onClick={() => setOpen((value) => !value)}
                aria-expanded={open}
                className="flex w-full items-center justify-between gap-3 px-5 py-3.5 text-left"
            >
                <span className="text-sm font-semibold text-ink">{title}</span>
                <span className="flex items-center gap-2 text-xs text-faint">
                    {!open && (filled ? 'Filled in' : 'Empty')}
                    <ChevronDown className={cx('size-4 transition-transform', open && 'rotate-180')} />
                </span>
            </button>
            {open && <div className="px-5 pb-5">{children}</div>}
        </Card>
    );
}
