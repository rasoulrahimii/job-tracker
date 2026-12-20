import { Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const TITLES: Record<number, string> = {
    403: 'Not allowed',
    404: 'Page not found',
    419: 'Page expired',
    429: 'Too many requests',
    500: 'Something went wrong',
    503: 'Temporarily unavailable',
};

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-canvas px-6 text-ink">
            <main className="max-w-md text-center">
                <p className="text-sm font-semibold text-accent">{error.status}</p>
                <h1 className="mt-2 text-2xl font-semibold tracking-tight">
                    {TITLES[error.status] ?? 'Something went wrong'}
                </h1>
                <p className="mt-2 text-sm text-muted">{error.message}</p>
                <Link
                    href="/"
                    className="mt-6 inline-flex h-9 items-center rounded-lg bg-accent px-3.5 text-sm font-medium text-white hover:bg-accent-hover"
                >
                    Back to applications
                </Link>
            </main>
        </div>
    );
}
