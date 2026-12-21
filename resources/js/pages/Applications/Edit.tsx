import { Link } from '@inertiajs/react';
import { ChevronLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import ApplicationForm from '@/components/ApplicationForm';
import AppLayout, { Page, PageHeader } from '@/layouts/AppLayout';
import { firstLine } from '@/lib/format';
import type { Application, Category } from '@/types';

interface Props {
    application: Application;
    categories: Category[];
}

export default function Edit({ application, categories }: Props) {
    return (
        <Page narrow>
            <Link
                href={`/applications/${application.id}`}
                className="-ml-1 inline-flex items-center gap-1 text-sm font-medium text-muted hover:text-ink"
            >
                <ChevronLeft className="size-4" />
                {application.company_name}
            </Link>
            <PageHeader title={`Edit ${application.company_name}`} subtitle={firstLine(application.position)} />
            <ApplicationForm application={application} categories={categories} />
        </Page>
    );
}

Edit.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
