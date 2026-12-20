import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import ApplicationForm from '@/components/ApplicationForm';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import type { Category } from '@/types';

interface Props {
    categories: Category[];
    defaults: { category_id: number | null; status: string; applied_on: string };
}

export default function Create({ categories, defaults }: Props) {
    return (
        <div className="mx-auto max-w-3xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <Link href="/" className="inline-flex items-center gap-1.5 text-sm text-muted hover:text-ink">
                <ArrowLeft className="size-4" />
                Applications
            </Link>
            <PageHeader
                title="New application"
                subtitle="Add what you know now. You can fill in the rest as things move."
            />
            <ApplicationForm categories={categories} defaults={defaults} />
        </div>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
