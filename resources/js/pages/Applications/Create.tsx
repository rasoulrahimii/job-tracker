import { Link, usePage } from '@inertiajs/react';
import { ChevronLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import type { KnownApplication, Prefill } from '@/components/ApplicationForm';
import ApplicationForm from '@/components/ApplicationForm';
import AppLayout, { Page, PageHeader } from '@/layouts/AppLayout';
import type { Category, SharedProps } from '@/types';

interface Props {
    categories: Category[];
    defaults: { category_id: number | null; status: string; applied_on: string };
    known: KnownApplication[];
}

const PREFILLED: Array<keyof Prefill> = [
    'company_name',
    'position',
    'job_url',
    'company_website',
    'location',
    'work_mode',
    'salary',
    'source',
    'job_description',
];

/** What a "save this job" link put in the address, so the form opens with the posting already read. */
function prefillFrom(url: string): Prefill {
    const query = new URLSearchParams(url.split('?')[1] ?? '');
    const prefill: Prefill = {};

    for (const key of PREFILLED) {
        const value = query.get(key)?.trim();

        if (value) {
            prefill[key] = value;
        }
    }

    return prefill;
}

export default function Create({ categories, defaults, known }: Props) {
    const page = usePage<SharedProps>();
    const prefill = prefillFrom(page.url);
    const captured = Object.keys(prefill).length > 0;

    return (
        <Page narrow>
            <Link
                href="/"
                className="-ml-1 inline-flex items-center gap-1 text-sm font-medium text-muted hover:text-ink"
            >
                <ChevronLeft className="size-4" />
                Applications
            </Link>
            <PageHeader
                title="New application"
                subtitle={
                    captured
                        ? 'Read from the job posting. Check it over, then add it.'
                        : 'Only the company and position are needed. Fill in the rest as things move.'
                }
            />
            <ApplicationForm
                categories={categories}
                defaults={defaults}
                prefill={prefill}
                known={known}
                today={page.props.today}
            />
        </Page>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
