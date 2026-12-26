import { Link, router, useForm, usePage } from '@inertiajs/react';
import {
    ArchiveRestore,
    Bookmark,
    Check,
    Download,
    Fingerprint,
    HardDrive,
    KeyRound,
    LockOpen,
    Pencil,
    Plus,
    ShieldCheck,
    Trash2,
    Upload,
} from 'lucide-react';
import type { FormEvent, ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';

import { confirm } from '@/components/confirm';
import { Button, buttonClass, Card, Field, Input, Modal } from '@/components/ui';
import AppLayout, { ExportLink, Page, PageHeader } from '@/layouts/AppLayout';
import { downloadBackup } from '@/lib/backup';
import { bookmarklet, captureTarget } from '@/lib/capture';
import { cx, plural } from '@/lib/format';
import { passkeyError, passkeysSupported, registerPasskey } from '@/lib/passkeys';
import { CATEGORY_COLORS, categoryDot } from '@/lib/statuses';
import type { Category, SharedProps } from '@/types';

interface Passkey {
    id: number;
    name: string;
    last_used_at: string | null;
    created_at: string;
}

interface Stored {
    applications: number;
    events: number;
    attachments: number;
    categories: number;
}

interface Props {
    categories: Category[];
    account: { username: string | null; passkey_origin: string | null };
    passkeys: Passkey[];
    /** Only sent by the in-browser backend. */
    stored?: Stored;
}

export default function Settings({ categories, account, passkeys, stored }: Props) {
    const { storage } = usePage<SharedProps>().props;

    return (
        <Page narrow>
            <PageHeader title="Settings" />

            <Section
                id="categories"
                title="Categories"
                description="Group applications by job search, market or anything else. Deleting a category keeps its applications."
            >
                <Categories categories={categories} />
            </Section>

            <Section
                id="capture"
                title="Save a job from its posting"
                description="A bookmark that reads the job posting you are looking at and opens a new application with the company, position, location, salary and posting text filled in."
            >
                <Capture storage={storage} />
            </Section>

            {storage === 'server' && (
                <Section
                    id="sign-in"
                    title="Sign-in"
                    description="Optional. Without it, anyone who can open this address sees your applications, which is fine on your own computer."
                >
                    {account.username ? (
                        <Account username={account.username} origin={account.passkey_origin} passkeys={passkeys} />
                    ) : (
                        <EnableSignIn />
                    )}
                </Section>
            )}

            {storage === 'browser' ? (
                <BrowserData stored={stored} />
            ) : (
                <Section
                    id="data"
                    title="Your data"
                    description="Everything lives in one database file on the machine running this tracker."
                >
                    <Card className="flex flex-wrap items-center gap-2 p-4">
                        <ExportLink storage={storage} className={buttonClass('secondary')}>
                            <Download className="size-4" />
                            Export everything as CSV
                        </ExportLink>
                        <Link href="/import" className={buttonClass('secondary')}>
                            <Upload className="size-4" />
                            Import a spreadsheet
                        </Link>
                    </Card>
                </Section>
            )}
        </Page>
    );
}

Settings.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Capture({ storage }: { storage: SharedProps['storage'] }) {
    const link = useRef<HTMLAnchorElement>(null);
    const [clicked, setClicked] = useState(false);

    // React refuses to render a javascript: address, so the bookmark's code is set on the element directly...
    useEffect(() => {
        link.current?.setAttribute('href', bookmarklet(captureTarget(storage)));
    }, [storage]);

    return (
        <Card className="p-4 sm:p-5">
            <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
                <a
                    ref={link}
                    href="#capture"
                    draggable
                    onClick={(event) => {
                        event.preventDefault();
                        setClicked(true);
                    }}
                    className="inline-flex h-9 cursor-grab items-center gap-2 rounded-control border-2 border-dashed border-ink px-3.5 text-sm font-semibold text-ink active:cursor-grabbing"
                >
                    <Bookmark className="size-4" />
                    Save to Job Tracker
                </a>
                <p className="min-w-0 flex-1 text-sm text-muted">
                    <span className={cx(clicked && 'mark-inline font-semibold text-ink')}>
                        Drag this to your bookmarks bar.
                    </span>{' '}
                    Then click it on any job posting.
                </p>
            </div>
            <p className="mt-4 border-t border-line pt-4 text-[13px] leading-relaxed text-muted">
                Job boards that describe postings in the standard way fill in most of the form. Elsewhere it makes its
                best guess from the page’s heading, title and text; select text first to keep only that. What it reads
                goes to this tracker’s address and nowhere else, and nothing is saved until you check the form and add
                it. The bookmark keeps the code it was made with, so drag it here again after an update.
            </p>
        </Card>
    );
}

/** In the browser-only build the data is this visitor's alone, and so is the job of keeping a copy. */
function BrowserData({ stored }: { stored?: Stored }) {
    const { today } = usePage<SharedProps>().props;
    const restore = useForm<{ file: File | null }>({ file: null });
    const input = useRef<HTMLInputElement>(null);
    const [kept, setKept] = useState<boolean | null>(null);

    useEffect(() => {
        void navigator.storage?.persisted?.().then(setKept);
    }, []);

    function chosen(file: File | undefined) {
        if (!file) {
            return;
        }

        void confirm({
            title: 'Replace everything with this backup?',
            body: `What is in this browser now is replaced by the contents of ${file.name}.`,
            action: 'Restore',
        }).then((confirmed) => {
            if (confirmed) {
                restore.transform(() => ({ file }));
                restore.post('/backup');
            }

            if (input.current) {
                input.current.value = '';
            }
        });
    }

    function erase() {
        void confirm({
            title: 'Erase everything from this browser?',
            body: 'Every application, timeline, file and category is deleted. Download a backup first if you might want them back.',
            action: 'Erase everything',
        }).then((confirmed) => {
            if (confirmed) {
                router.delete('/data');
            }
        });
    }

    return (
        <Section
            id="data"
            title="Your data"
            description="Everything is stored in this browser, on this device. Nothing is uploaded and there is no account, so nobody else can see it, and nobody can recover it for you."
        >
            <Card className="divide-y divide-line">
                <div className="flex flex-wrap items-center gap-3 p-4">
                    <span className="flex size-10 items-center justify-center rounded-control bg-subtle text-ink">
                        <HardDrive className="size-5" />
                    </span>
                    <div className="min-w-0 flex-1">
                        <div className="font-semibold text-ink">
                            {plural(stored?.applications ?? 0, 'application')},{' '}
                            {plural(stored?.events ?? 0, 'timeline entry', 'timeline entries')} and{' '}
                            {plural(stored?.attachments ?? 0, 'file')}
                        </div>
                        <div className="text-sm text-muted">
                            {kept === false
                                ? 'This browser may clear the data if it runs low on space or you clear site data. Keep a backup.'
                                : 'Clearing this site’s data, or using another browser or device, starts from empty. Keep a backup.'}
                        </div>
                    </div>
                </div>
                <div className="flex flex-wrap items-center gap-2 p-4">
                    <Button variant="primary" onClick={() => downloadBackup(today)}>
                        <Download className="size-4" />
                        Download a backup
                    </Button>
                    <Button onClick={() => input.current?.click()} disabled={restore.processing}>
                        <ArchiveRestore className="size-4" />
                        Restore a backup
                    </Button>
                    <input
                        ref={input}
                        type="file"
                        accept=".json,application/json"
                        className="sr-only"
                        aria-label="Backup file"
                        onChange={(event) => chosen(event.target.files?.[0])}
                    />
                    <ExportLink storage="browser" className={buttonClass('secondary')}>
                        <Download className="size-4" />
                        Export as CSV
                    </ExportLink>
                    <Link href="/import" className={buttonClass('secondary')}>
                        <Upload className="size-4" />
                        Import a spreadsheet
                    </Link>
                    <Button
                        variant="ghost"
                        className="ml-auto text-rose-600 hover:text-rose-600 dark:text-rose-400"
                        onClick={erase}
                    >
                        <Trash2 className="size-4" />
                        Erase everything
                    </Button>
                </div>
                {restore.errors.file && (
                    <p role="alert" className="px-4 py-3 text-sm text-rose-600 dark:text-rose-400">
                        {restore.errors.file}
                    </p>
                )}
            </Card>
        </Section>
    );
}

function Section({
    id,
    title,
    description,
    children,
}: {
    id: string;
    title: string;
    description: string;
    children: ReactNode;
}) {
    return (
        <section id={id} className="scroll-mt-6 space-y-3">
            <div>
                <h2 className="display text-xl text-ink">{title}</h2>
                <p className="mt-0.5 text-sm text-muted">{description}</p>
            </div>
            {children}
        </section>
    );
}

function ColorPicker({ value, onChange }: { value: string; onChange: (color: string) => void }) {
    return (
        <div className="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Color">
            {CATEGORY_COLORS.map((color) => (
                <button
                    key={color}
                    type="button"
                    role="radio"
                    aria-checked={value === color}
                    aria-label={color}
                    onClick={() => onChange(color)}
                    className={cx(
                        'flex size-6 items-center justify-center rounded-full text-white ring-offset-2 ring-offset-surface transition-shadow',
                        categoryDot(color),
                        value === color && 'ring-2 ring-ink',
                    )}
                >
                    {value === color && <Check className="size-3.5" />}
                </button>
            ))}
        </div>
    );
}

function Categories({ categories }: { categories: Category[] }) {
    const [editing, setEditing] = useState<Category | null>(null);
    const create = useForm({ name: '', color: CATEGORY_COLORS[categories.length % CATEGORY_COLORS.length] as string });

    function add(event: FormEvent) {
        event.preventDefault();
        create.post('/categories', {
            preserveScroll: true,
            onSuccess: () =>
                create.setData({ name: '', color: CATEGORY_COLORS[(categories.length + 1) % CATEGORY_COLORS.length] }),
        });
    }

    return (
        <Card className="overflow-hidden">
            {categories.length > 0 && (
                <ul className="divide-y divide-line">
                    {categories.map((category) => (
                        <li key={category.id} className="flex items-center gap-3 px-4 py-3">
                            <span className={cx('size-2.5 shrink-0 rounded-full', categoryDot(category.color))} />
                            <div className="min-w-0 flex-1">
                                <Link
                                    href={`/?category=${category.id}`}
                                    className="font-medium text-ink hover:underline"
                                >
                                    {category.name}
                                </Link>
                                <div className="text-xs text-faint">
                                    {plural(category.job_applications_count ?? 0, 'application')}
                                    {category.description ? ` · ${category.description}` : ''}
                                </div>
                            </div>
                            <button
                                type="button"
                                aria-label={`Edit ${category.name}`}
                                onClick={() => setEditing(category)}
                                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-ink"
                            >
                                <Pencil className="size-4" />
                            </button>
                            <button
                                type="button"
                                aria-label={`Delete ${category.name}`}
                                onClick={() => {
                                    void confirm({
                                        title: `Delete the category “${category.name}”?`,
                                        body: 'Its applications are kept, without a category.',
                                    }).then((confirmed) => {
                                        if (confirmed) {
                                            router.delete(`/categories/${category.id}`, { preserveScroll: true });
                                        }
                                    });
                                }}
                                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-rose-600"
                            >
                                <Trash2 className="size-4" />
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            <form
                onSubmit={add}
                className={cx(
                    'flex flex-wrap items-start gap-3 p-4',
                    categories.length > 0 && 'border-t border-line bg-subtle/40',
                )}
            >
                <div className="min-w-48 flex-1">
                    <Input
                        aria-label="New category name"
                        value={create.data.name}
                        onChange={(event) => create.setData('name', event.target.value)}
                        placeholder="New category, e.g. Remote roles 2026"
                        required
                    />
                    {create.errors.name && (
                        <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">{create.errors.name}</p>
                    )}
                </div>
                <div className="flex h-9 items-center">
                    <ColorPicker value={create.data.color} onChange={(color) => create.setData('color', color)} />
                </div>
                <Button type="submit" variant="primary" disabled={create.processing}>
                    <Plus className="size-4" />
                    Add
                </Button>
            </form>

            <Modal open={editing !== null} onClose={() => setEditing(null)} title="Edit category">
                {editing && <CategoryForm key={editing.id} category={editing} onDone={() => setEditing(null)} />}
            </Modal>
        </Card>
    );
}

function CategoryForm({ category, onDone }: { category: Category; onDone: () => void }) {
    const form = useForm({ name: category.name, color: category.color, description: category.description ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`/categories/${category.id}`, { preserveScroll: true, onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <Field label="Name" error={form.errors.name}>
                <Input
                    autoFocus
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    required
                />
            </Field>
            <Field label="Description" hint="Optional" error={form.errors.description}>
                <Input
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                />
            </Field>
            <div>
                <span className="mb-1.5 block text-[13px] font-medium text-ink">Color</span>
                <ColorPicker value={form.data.color} onChange={(color) => form.setData('color', color)} />
            </div>
            <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={onDone}>
                    Cancel
                </Button>
                <Button type="submit" variant="primary" disabled={form.processing}>
                    Save
                </Button>
            </div>
        </form>
    );
}

function EnableSignIn() {
    const form = useForm({ username: '', password: '', password_confirmation: '' });
    const [open, setOpen] = useState(false);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/account', { preserveScroll: true, onSuccess: () => setOpen(false) });
    }

    return (
        <Card className="p-4">
            <div className="flex flex-wrap items-center gap-3">
                <span className="flex size-10 items-center justify-center rounded-control bg-subtle text-muted">
                    <LockOpen className="size-5" />
                </span>
                <div className="min-w-0 flex-1">
                    <div className="font-medium text-ink">Sign-in is off</div>
                    <div className="text-sm text-muted">
                        Set a username and password to lock the tracker. You can add fingerprint sign-in afterwards.
                    </div>
                </div>
                <Button variant="primary" onClick={() => setOpen(true)}>
                    <KeyRound className="size-4" />
                    Set a password
                </Button>
            </div>

            <Modal
                open={open}
                onClose={() => setOpen(false)}
                title="Turn on sign-in"
                description="From now on, this tracker asks for these details."
            >
                <form onSubmit={submit} className="space-y-4">
                    <Field label="Username" error={form.errors.username}>
                        <Input
                            autoFocus
                            autoComplete="username"
                            autoCapitalize="none"
                            value={form.data.username}
                            onChange={(event) => form.setData('username', event.target.value)}
                            required
                        />
                    </Field>
                    <Field label="Password" hint="At least 8 characters" error={form.errors.password}>
                        <Input
                            type="password"
                            autoComplete="new-password"
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            required
                        />
                    </Field>
                    <Field label="Repeat password" error={form.errors.password_confirmation}>
                        <Input
                            type="password"
                            autoComplete="new-password"
                            value={form.data.password_confirmation}
                            onChange={(event) => form.setData('password_confirmation', event.target.value)}
                            required
                        />
                    </Field>
                    <p className="text-xs text-faint">
                        There is no password reset by email. If you forget it, see “Locked out” in the README.
                    </p>
                    <div className="flex justify-end gap-2">
                        <Button variant="ghost" onClick={() => setOpen(false)}>
                            Cancel
                        </Button>
                        <Button type="submit" variant="primary" disabled={form.processing}>
                            Turn on sign-in
                        </Button>
                    </div>
                </form>
            </Modal>
        </Card>
    );
}

function Account({ username, origin, passkeys }: { username: string; origin: string | null; passkeys: Passkey[] }) {
    const [dialog, setDialog] = useState<'edit' | 'disable' | null>(null);

    return (
        <div className="space-y-3">
            <Card className="p-4">
                <div className="flex flex-wrap items-center gap-3">
                    <span className="flex size-10 items-center justify-center rounded-control bg-subtle text-ink">
                        <ShieldCheck className="size-5" />
                    </span>
                    <div className="min-w-0 flex-1">
                        <div className="font-medium text-ink">Sign-in is on</div>
                        <div className="text-sm text-muted">
                            Signed in as <span className="font-medium text-ink">{username}</span>
                        </div>
                    </div>
                    <Button onClick={() => setDialog('edit')}>Change username or password</Button>
                    <Button
                        variant="ghost"
                        className="text-rose-600 hover:text-rose-600 dark:text-rose-400"
                        onClick={() => setDialog('disable')}
                    >
                        Turn off
                    </Button>
                </div>
            </Card>

            <Passkeys passkeys={passkeys} origin={origin} />

            <Modal open={dialog === 'edit'} onClose={() => setDialog(null)} title="Change username or password">
                {dialog === 'edit' && <EditAccount username={username} onDone={() => setDialog(null)} />}
            </Modal>
            <Modal
                open={dialog === 'disable'}
                onClose={() => setDialog(null)}
                title="Turn off sign-in"
                description="The tracker becomes open to anyone who can reach it. Your passkeys are removed."
            >
                {dialog === 'disable' && <DisableSignIn onDone={() => setDialog(null)} />}
            </Modal>
        </div>
    );
}

function EditAccount({ username, onDone }: { username: string; onDone: () => void }) {
    const form = useForm({ username, current_password: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/account', { preserveScroll: true, onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <Field label="Username" error={form.errors.username}>
                <Input
                    autoComplete="username"
                    autoCapitalize="none"
                    value={form.data.username}
                    onChange={(event) => form.setData('username', event.target.value)}
                    required
                />
            </Field>
            <Field label="New password" hint="Leave empty to keep the current one" error={form.errors.password}>
                <Input
                    type="password"
                    autoComplete="new-password"
                    value={form.data.password}
                    onChange={(event) => form.setData('password', event.target.value)}
                />
            </Field>
            {form.data.password !== '' && (
                <Field label="Repeat new password" error={form.errors.password_confirmation}>
                    <Input
                        type="password"
                        autoComplete="new-password"
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                    />
                </Field>
            )}
            <Field label="Current password" hint="To confirm it's you" error={form.errors.current_password}>
                <Input
                    autoFocus
                    type="password"
                    autoComplete="current-password"
                    value={form.data.current_password}
                    onChange={(event) => form.setData('current_password', event.target.value)}
                    required
                />
            </Field>
            <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={onDone}>
                    Cancel
                </Button>
                <Button type="submit" variant="primary" disabled={form.processing}>
                    Save
                </Button>
            </div>
        </form>
    );
}

function DisableSignIn({ onDone }: { onDone: () => void }) {
    const form = useForm({ current_password: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.delete('/account', { preserveScroll: true, onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <Field label="Current password" error={form.errors.current_password}>
                <Input
                    autoFocus
                    type="password"
                    autoComplete="current-password"
                    value={form.data.current_password}
                    onChange={(event) => form.setData('current_password', event.target.value)}
                    required
                />
            </Field>
            <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={onDone}>
                    Cancel
                </Button>
                <Button type="submit" variant="danger" disabled={form.processing}>
                    Turn off sign-in
                </Button>
            </div>
        </form>
    );
}

function Passkeys({ passkeys, origin }: { passkeys: Passkey[]; origin: string | null }) {
    const [supported, setSupported] = useState(true);
    const [adding, setAdding] = useState(false);
    const [name, setName] = useState('');
    const [busy, setBusy] = useState(false);
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        setSupported(passkeysSupported());
        setName(/Mac/i.test(navigator.userAgent) ? 'Touch ID on this Mac' : 'This device');
    }, []);

    const wrongAddress = typeof window !== 'undefined' && origin !== null && window.location.origin !== origin;

    async function add(event: FormEvent) {
        event.preventDefault();
        setBusy(true);
        setMessage(null);

        try {
            await registerPasskey(name.trim() || 'Passkey');
            setAdding(false);
            router.reload();
        } catch (error) {
            setMessage(passkeyError(error));
        } finally {
            setBusy(false);
        }
    }

    return (
        <Card className="overflow-hidden">
            <div className="flex flex-wrap items-center gap-3 p-4">
                <span className="flex size-10 items-center justify-center rounded-control bg-subtle text-ink">
                    <Fingerprint className="size-5" />
                </span>
                <div className="min-w-0 flex-1">
                    <div className="font-medium text-ink">Fingerprint and passkeys</div>
                    <div className="text-sm text-muted">
                        Sign in with Touch ID, Face ID, Windows Hello or a security key instead of typing your password.
                    </div>
                </div>
                <Button variant="primary" onClick={() => setAdding(true)} disabled={!supported || wrongAddress}>
                    <Plus className="size-4" />
                    Add this device
                </Button>
            </div>

            {(!supported || wrongAddress) && (
                <p className="border-t border-line bg-marker-wash/50 px-4 py-3 text-sm text-ink">
                    {wrongAddress
                        ? `Passkeys are tied to ${origin}. Open the tracker at that address to add or use one, or change APP_URL.`
                        : 'This browser can’t use passkeys here. They need HTTPS, or http://localhost.'}
                </p>
            )}

            {passkeys.length > 0 && (
                <ul className="divide-y divide-line border-t border-line">
                    {passkeys.map((passkey) => (
                        <li key={passkey.id} className="flex items-center gap-3 px-4 py-3">
                            <KeyRound className="size-4 text-faint" />
                            <div className="min-w-0 flex-1">
                                <div className="text-sm font-medium text-ink">{passkey.name}</div>
                                <div className="text-xs text-faint">
                                    Added {passkey.created_at.slice(0, 10)}
                                    {passkey.last_used_at
                                        ? ` · last used ${passkey.last_used_at.slice(0, 10)}`
                                        : ' · never used'}
                                </div>
                            </div>
                            <button
                                type="button"
                                aria-label={`Remove ${passkey.name}`}
                                onClick={() => {
                                    void confirm({
                                        title: `Remove “${passkey.name}”?`,
                                        body: 'It will no longer sign you in.',
                                        action: 'Remove',
                                    }).then((confirmed) => {
                                        if (confirmed) {
                                            router.delete(`/passkeys/${passkey.id}`, { preserveScroll: true });
                                        }
                                    });
                                }}
                                className="rounded-control p-1.5 text-faint hover:bg-subtle hover:text-rose-600"
                            >
                                <Trash2 className="size-4" />
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            <Modal
                open={adding}
                onClose={() => setAdding(false)}
                title="Add this device"
                description="Your browser will ask for your fingerprint, face or device PIN."
            >
                <form onSubmit={add} className="space-y-4">
                    <Field label="Name" hint="So you can tell your devices apart">
                        <Input
                            autoFocus
                            value={name}
                            onChange={(event) => setName(event.target.value)}
                            maxLength={60}
                        />
                    </Field>
                    {message && (
                        <p role="alert" className="text-sm text-rose-600 dark:text-rose-400">
                            {message}
                        </p>
                    )}
                    <div className="flex justify-end gap-2">
                        <Button variant="ghost" onClick={() => setAdding(false)}>
                            Cancel
                        </Button>
                        <Button type="submit" variant="primary" disabled={busy}>
                            <Fingerprint className="size-4" />
                            {busy ? 'Waiting for your device…' : 'Continue'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </Card>
    );
}
