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
        <div className="flex min-h-screen items-center bg-canvas px-6 text-ink">
            <main className="mx-auto w-full max-w-md">
                <p className="text-sm font-semibold text-muted tabular-nums">Error {error.status}</p>
                <h1 className="display mt-2 text-[2.5rem]">{TITLES[error.status] ?? 'Something went wrong'}</h1>
                <p className="mt-3 text-[15px] leading-relaxed text-muted">{error.message}</p>
                <Link
                    href="/"
                    className="mt-7 inline-flex h-9 items-center rounded-control bg-ink px-3.5 text-sm font-semibold text-canvas hover:bg-ink/85"
                >
                    Back to applications
                </Link>
            </main>
        </div>
    );
}
