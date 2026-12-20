import { router, useForm } from '@inertiajs/react';
import { FileSpreadsheet, Upload, X } from 'lucide-react';
import type { DragEvent, FormEvent, ReactNode } from 'react';
import { useRef, useState } from 'react';

import { Button, Card, Field, Input, Select } from '@/components/ui';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import { cx, plural } from '@/lib/format';
import { STATUSES } from '@/lib/statuses';
import type { Category } from '@/types';

interface Column {
    header: string;
    guess: string;
    samples: string[];
}

interface Props {
    file: { name: string; rows: number; columns: Column[] } | null;
    targets: Array<{ key: string; label: string }>;
    categories: Category[];
}

export default function Import({ file, targets, categories }: Props) {
    return (
        <div className="mx-auto max-w-5xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <PageHeader
                title="Import"
                subtitle="Bring applications in from a spreadsheet. Each sheet or tab becomes one import, usually into its own category."
            />
            {file ? (
                <Mapping key={file.name + file.rows} file={file} targets={targets} categories={categories} />
            ) : (
                <UploadStep />
            )}
        </div>
    );
}

Import.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function UploadStep() {
    const form = useForm<{ file: File | null }>({ file: null });
    const input = useRef<HTMLInputElement>(null);
    const [over, setOver] = useState(false);

    function upload(file: File | undefined) {
        if (!file) {
            return;
        }

        form.transform(() => ({ file }));
        form.post('/import/file', { forceFormData: true });
    }

    function onDrop(event: DragEvent) {
        event.preventDefault();
        setOver(false);
        upload(event.dataTransfer.files[0]);
    }

    return (
        <div className="grid gap-5 lg:grid-cols-5">
            <Card className="p-5 lg:col-span-3">
                <button
                    type="button"
                    onClick={() => input.current?.click()}
                    onDragOver={(event) => {
                        event.preventDefault();
                        setOver(true);
                    }}
                    onDragLeave={() => setOver(false)}
                    onDrop={onDrop}
                    disabled={form.processing}
                    className={cx(
                        'flex w-full flex-col items-center gap-3 rounded-xl border-2 border-dashed px-6 py-14 text-center transition-colors',
                        over
                            ? 'border-accent bg-accent-soft'
                            : 'border-line-strong hover:border-accent hover:bg-subtle/60',
                    )}
                >
                    <span className="flex size-12 items-center justify-center rounded-2xl bg-accent-soft text-accent-ink">
                        <Upload className="size-6" />
                    </span>
                    <span className="text-base font-semibold text-ink">
                        {form.processing ? 'Reading the file…' : 'Drop a CSV file here, or click to choose'}
                    </span>
                    <span className="max-w-sm text-sm text-muted">
                        The first row must hold the column names. You choose what each column means in the next step.
                    </span>
                </button>
                <input
                    ref={input}
                    type="file"
                    accept=".csv,.tsv,.txt,text/csv"
                    className="sr-only"
                    onChange={(event) => upload(event.target.files?.[0])}
                />
                {form.errors.file && (
                    <p role="alert" className="mt-3 text-sm text-rose-600 dark:text-rose-400">
                        {form.errors.file}
                    </p>
                )}
            </Card>

            <Card className="p-5 lg:col-span-2">
                <h2 className="text-sm font-semibold text-ink">Getting a CSV file</h2>
                <dl className="mt-3 space-y-3 text-sm">
                    <div>
                        <dt className="font-medium text-ink">Google Sheets</dt>
                        <dd className="text-muted">
                            File → Download → Comma-separated values (.csv). It exports the tab you have open, so repeat
                            it for each tab.
                        </dd>
                    </div>
                    <div>
                        <dt className="font-medium text-ink">Excel or Numbers</dt>
                        <dd className="text-muted">Save As or Export → CSV UTF-8.</dd>
                    </div>
                    <div>
                        <dt className="font-medium text-ink">What gets understood</dt>
                        <dd className="text-muted">
                            Long text with line breaks, several dates in one cell, most date formats, and results such
                            as “Rejected on Oct 12”, which set the status and add a timeline entry.
                        </dd>
                    </div>
                </dl>
            </Card>
        </div>
    );
}

interface MappingProps {
    file: NonNullable<Props['file']>;
    targets: Props['targets'];
    categories: Category[];
}

function Mapping({ file, targets, categories }: MappingProps) {
    const form = useForm({
        mapping: file.columns.map((column) => column.guess),
        category_id: '',
        new_category: file.name
            .replace(/\.[^.]+$/, '')
            .replace(/[-_]+/g, ' ')
            .trim(),
        default_status: 'applied',
        stale_after_days: '',
        day_first: false,
        skip_duplicates: true,
    });
    const { data, setData, errors, processing } = form;
    const [categoryMode, setCategoryMode] = useState<'new' | 'existing' | 'none'>('new');
    const hasCompany = data.mapping.includes('company_name');
    const imported = data.mapping.filter((target) => target !== 'skip').length;

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((current) => ({
            ...current,
            category_id: categoryMode === 'existing' ? current.category_id : '',
            new_category: categoryMode === 'new' ? current.new_category : '',
        }));
        form.post('/import');
    }

    return (
        <form onSubmit={submit} className="space-y-5">
            <Card className="flex flex-wrap items-center gap-3 p-4">
                <span className="flex size-10 items-center justify-center rounded-xl bg-accent-soft text-accent-ink">
                    <FileSpreadsheet className="size-5" />
                </span>
                <div className="min-w-0 flex-1">
                    <div className="truncate font-medium text-ink">{file.name}</div>
                    <div className="text-sm text-muted">
                        {plural(file.rows, 'row')} · {plural(file.columns.length, 'column')}, {imported} imported
                    </div>
                </div>
                <Button variant="ghost" onClick={() => router.delete('/import/file')}>
                    <X className="size-4" />
                    Use another file
                </Button>
            </Card>

            <Card className="overflow-hidden">
                <div className="border-b border-line px-5 py-4">
                    <h2 className="text-sm font-semibold text-ink">1. Check what each column means</h2>
                    <p className="mt-0.5 text-sm text-muted">
                        These are guessed from the column names. Change any that are wrong.
                    </p>
                </div>
                <ul className="divide-y divide-line">
                    {file.columns.map((column, index) => (
                        <li
                            key={`${column.header}-${index}`}
                            className="grid gap-2 px-5 py-3 sm:grid-cols-[minmax(0,1fr)_16rem] sm:items-center sm:gap-6"
                        >
                            <div className="min-w-0">
                                <div className="font-medium text-ink">{column.header || `Column ${index + 1}`}</div>
                                <div className="truncate text-[13px] text-faint">
                                    {column.samples.length > 0 ? column.samples.join('  ·  ') : 'Empty in every row'}
                                </div>
                            </div>
                            <Select
                                aria-label={`Import “${column.header}” as`}
                                value={data.mapping[index]}
                                onChange={(event) =>
                                    setData(
                                        'mapping',
                                        data.mapping.map((target, position) =>
                                            position === index ? event.target.value : target,
                                        ),
                                    )
                                }
                                className={cx(data.mapping[index] === 'skip' && 'text-faint')}
                            >
                                {targets.map((target) => (
                                    <option key={target.key} value={target.key}>
                                        {target.label}
                                    </option>
                                ))}
                            </Select>
                        </li>
                    ))}
                </ul>
                {(errors.mapping || !hasCompany) && (
                    <p
                        role="alert"
                        className="border-t border-line bg-amber-50 px-5 py-3 text-sm text-amber-800 dark:bg-amber-400/10 dark:text-amber-300"
                    >
                        {errors.mapping ?? 'Choose which column holds the company name.'}
                    </p>
                )}
            </Card>

            <Card className="p-5">
                <h2 className="text-sm font-semibold text-ink">2. Choose where they go</h2>
                <div className="mt-4 grid gap-5 sm:grid-cols-2">
                    <fieldset>
                        <legend className="mb-1.5 text-[13px] font-medium text-ink">Category</legend>
                        <div className="space-y-2">
                            <Choice
                                checked={categoryMode === 'new'}
                                onChange={() => setCategoryMode('new')}
                                label="A new category"
                            >
                                <Input
                                    value={data.new_category}
                                    onChange={(event) => setData('new_category', event.target.value)}
                                    placeholder="e.g. Remote roles 2026"
                                />
                            </Choice>
                            {categories.length > 0 && (
                                <Choice
                                    checked={categoryMode === 'existing'}
                                    onChange={() => setCategoryMode('existing')}
                                    label="An existing category"
                                >
                                    <Select
                                        value={data.category_id}
                                        onChange={(event) => setData('category_id', event.target.value)}
                                    >
                                        <option value="">Choose…</option>
                                        {categories.map((category) => (
                                            <option key={category.id} value={category.id}>
                                                {category.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Choice>
                            )}
                            <Choice
                                checked={categoryMode === 'none'}
                                onChange={() => setCategoryMode('none')}
                                label="No category"
                            />
                        </div>
                        {(errors.new_category || errors.category_id) && (
                            <p className="mt-1 text-xs text-rose-600">{errors.new_category ?? errors.category_id}</p>
                        )}
                    </fieldset>

                    <div className="space-y-4">
                        <Field label="Status when the sheet doesn't say" error={errors.default_status}>
                            <Select
                                value={data.default_status}
                                onChange={(event) => setData('default_status', event.target.value)}
                            >
                                {STATUSES.map((status) => (
                                    <option key={status.key} value={status.key}>
                                        {status.label}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field
                            label="Mark as “No response” after"
                            hint="Days without news; empty to skip"
                            error={errors.stale_after_days}
                        >
                            <Input
                                type="number"
                                min={1}
                                max={3650}
                                inputMode="numeric"
                                value={data.stale_after_days}
                                onChange={(event) => setData('stale_after_days', event.target.value)}
                                placeholder="e.g. 60"
                            />
                        </Field>
                        <label className="flex items-start gap-2 text-sm text-muted">
                            <input
                                type="checkbox"
                                checked={data.skip_duplicates}
                                onChange={(event) => setData('skip_duplicates', event.target.checked)}
                                className="mt-0.5 size-4 rounded accent-accent"
                            />
                            <span>
                                Skip applications that are already in the tracker (same company, position and date)
                            </span>
                        </label>
                        <label className="flex items-start gap-2 text-sm text-muted">
                            <input
                                type="checkbox"
                                checked={data.day_first}
                                onChange={(event) => setData('day_first', event.target.checked)}
                                className="mt-0.5 size-4 rounded accent-accent"
                            />
                            <span>Dates like 3/4/2025 mean 3 April (day first), not March 4</span>
                        </label>
                    </div>
                </div>
            </Card>

            <div className="flex justify-end">
                <Button type="submit" variant="primary" disabled={processing || !hasCompany}>
                    {processing ? 'Importing…' : `Import ${plural(file.rows, 'row')}`}
                </Button>
            </div>
        </form>
    );
}

function Choice({
    checked,
    onChange,
    label,
    children,
}: {
    checked: boolean;
    onChange: () => void;
    label: string;
    children?: ReactNode;
}) {
    return (
        <div
            className={cx(
                'rounded-xl p-3 ring-1 transition-colors',
                checked ? 'bg-accent-soft/50 ring-accent' : 'ring-line',
            )}
        >
            <label className="flex items-center gap-2 text-sm font-medium text-ink">
                <input
                    type="radio"
                    name="category-mode"
                    checked={checked}
                    onChange={onChange}
                    className="size-4 accent-accent"
                />
                {label}
            </label>
            {checked && children && <div className="mt-2.5">{children}</div>}
        </div>
    );
}
