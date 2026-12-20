import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import ApplicationForm from '@/components/ApplicationForm';
import AppLayout, { PageHeader } from '@/layouts/AppLayout';
import { firstLine } from '@/lib/format';
import type { Application, Category } from '@/types';

interface Props {
    application: Application;
    categories: Category[];
}

export default function Edit({ application, categories }: Props) {
    return (
        <div className="mx-auto max-w-3xl space-y-5 px-4 py-6 sm:px-6 lg:py-8">
            <Link
                href={`/applications/${application.id}`}
                className="inline-flex items-center gap-1.5 text-sm text-muted hover:text-ink"
            >
                <ArrowLeft className="size-4" />
                {application.company_name}
            </Link>
            <PageHeader title={`Edit ${application.company_name}`} subtitle={firstLine(application.position)} />
            <ApplicationForm application={application} categories={categories} />
        </div>
    );
}

Edit.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
