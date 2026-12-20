import { useEffect, useState } from 'react';

import { Button, Modal } from '@/components/ui';

interface ConfirmOptions {
    title: string;
    body?: string;
    action?: string;
    danger?: boolean;
}

interface Request extends ConfirmOptions {
    resolve: (confirmed: boolean) => void;
}

let ask: ((request: Request) => void) | null = null;

/** Ask the person to confirm something destructive. Resolves to whether they agreed. */
export function confirm(options: ConfirmOptions): Promise<boolean> {
    return new Promise((resolve) => {
        if (ask) {
            ask({ ...options, resolve });
        } else {
            resolve(window.confirm(options.title));
        }
    });
}

export function ConfirmHost() {
    const [request, setRequest] = useState<Request | null>(null);

    useEffect(() => {
        ask = setRequest;

        return () => {
            ask = null;
        };
    }, []);

    function answer(confirmed: boolean) {
        request?.resolve(confirmed);
        setRequest(null);
    }

    return (
        <Modal open={request !== null} onClose={() => answer(false)} title={request?.title ?? ''} width="max-w-md">
            {request?.body && <p className="text-sm text-muted">{request.body}</p>}
            <div className="mt-5 flex justify-end gap-2">
                <Button variant="ghost" onClick={() => answer(false)}>
                    Cancel
                </Button>
                <Button
                    autoFocus
                    variant={request?.danger === false ? 'primary' : 'danger'}
                    onClick={() => answer(true)}
                >
                    {request?.action ?? 'Delete'}
                </Button>
            </div>
        </Modal>
    );
}
