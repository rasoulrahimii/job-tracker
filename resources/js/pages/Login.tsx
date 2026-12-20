import { useForm } from '@inertiajs/react';
import { BriefcaseBusiness, Fingerprint } from 'lucide-react';
import type { FormEvent } from 'react';
import { useEffect, useState } from 'react';

import { Button, Field, Input } from '@/components/ui';
import { passkeyError, passkeysSupported, signInWithPasskey } from '@/lib/passkeys';

interface Props {
    name: string;
    has_passkeys: boolean;
}

export default function Login({ name, has_passkeys }: Props) {
    const form = useForm({ username: '', password: '', remember: true });
    const [passkeys, setPasskeys] = useState(false);
    const [waiting, setWaiting] = useState(false);
    const [passkeyMessage, setPasskeyMessage] = useState<string | null>(null);

    useEffect(() => setPasskeys(has_passkeys && passkeysSupported()), [has_passkeys]);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    }

    async function usePasskey() {
        setWaiting(true);
        setPasskeyMessage(null);

        try {
            window.location.assign(await signInWithPasskey());
        } catch (error) {
            setPasskeyMessage(passkeyError(error));
            setWaiting(false);
        }
    }

    return (
        <div className="flex min-h-screen items-center justify-center bg-canvas px-4 py-10">
            <div className="w-full max-w-sm">
                <div className="mb-6 flex flex-col items-center gap-3 text-center">
                    <span className="flex size-12 items-center justify-center rounded-2xl bg-accent text-white shadow-sm">
                        <BriefcaseBusiness className="size-6" />
                    </span>
                    <div>
                        <h1 className="text-xl font-semibold tracking-tight text-ink">{name}</h1>
                        <p className="mt-0.5 text-sm text-muted">Sign in to see your applications.</p>
                    </div>
                </div>

                <div className="rounded-2xl bg-surface p-6 shadow-card ring-1 ring-line">
                    {passkeys && (
                        <>
                            <Button variant="primary" className="h-10 w-full" onClick={usePasskey} disabled={waiting}>
                                <Fingerprint className="size-4" />
                                {waiting ? 'Waiting for your device…' : 'Sign in with fingerprint or passkey'}
                            </Button>
                            {passkeyMessage && (
                                <p role="alert" className="mt-2 text-center text-xs text-rose-600 dark:text-rose-400">
                                    {passkeyMessage}
                                </p>
                            )}
                            <div className="my-5 flex items-center gap-3 text-xs text-faint">
                                <span className="h-px flex-1 bg-line" />
                                or use your password
                                <span className="h-px flex-1 bg-line" />
                            </div>
                        </>
                    )}

                    <form onSubmit={submit} className="space-y-4">
                        <Field label="Username" error={form.errors.username}>
                            <Input
                                autoFocus={!passkeys}
                                autoComplete="username"
                                autoCapitalize="none"
                                value={form.data.username}
                                onChange={(event) => form.setData('username', event.target.value)}
                                required
                            />
                        </Field>
                        <Field label="Password" error={form.errors.password}>
                            <Input
                                type="password"
                                autoComplete="current-password"
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                required
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-sm text-muted">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(event) => form.setData('remember', event.target.checked)}
                                className="size-4 rounded border-line-strong accent-accent"
                            />
                            Keep me signed in on this device
                        </label>
                        <Button
                            type="submit"
                            variant={passkeys ? 'secondary' : 'primary'}
                            className="h-10 w-full"
                            disabled={form.processing}
                        >
                            Sign in
                        </Button>
                    </form>
                </div>
            </div>
        </div>
    );
}
