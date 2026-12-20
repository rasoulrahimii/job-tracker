function toBuffer(value: string): ArrayBuffer {
    const base64 = value.replace(/-/g, '+').replace(/_/g, '/');
    const binary = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, '='));
    const bytes = new Uint8Array(binary.length);

    for (let index = 0; index < binary.length; index += 1) {
        bytes[index] = binary.charCodeAt(index);
    }

    return bytes.buffer;
}

function fromBuffer(buffer: ArrayBuffer | null): string {
    if (!buffer) {
        throw new Error('This browser did not return the passkey data needed to finish.');
    }

    let binary = '';

    for (const byte of new Uint8Array(buffer)) {
        binary += String.fromCharCode(byte);
    }

    return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function csrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

async function post<T>(url: string, body: Record<string, unknown> = {}): Promise<T> {
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-XSRF-TOKEN': csrfToken(),
        },
        body: JSON.stringify(body),
    });

    const payload = (await response.json().catch(() => ({}))) as { message?: string };

    if (!response.ok) {
        throw new Error(payload.message ?? 'Something went wrong. Please try again.');
    }

    return payload as T;
}

interface RegistrationOptions {
    challenge: string;
    rp: { id: string; name: string };
    user: { id: string; name: string };
    algorithms: number[];
    credentials: string[];
}

interface LoginOptions {
    challenge: string;
    rp_id: string;
    credentials: string[];
}

export function passkeysSupported(): boolean {
    return typeof window !== 'undefined' && window.isSecureContext && typeof window.PublicKeyCredential !== 'undefined';
}

/** Turn the browser's terse WebAuthn errors into something a person can act on. */
export function passkeyError(error: unknown): string {
    if (error instanceof DOMException) {
        if (error.name === 'NotAllowedError') {
            return 'The passkey prompt was cancelled or timed out.';
        }

        if (error.name === 'InvalidStateError') {
            return 'This device already has a passkey for this tracker.';
        }

        if (error.name === 'SecurityError') {
            return 'Passkeys only work at the address set as APP_URL (for example http://localhost:8000, not an IP address).';
        }
    }

    return error instanceof Error ? error.message : 'Something went wrong. Please try again.';
}

export async function registerPasskey(name: string): Promise<void> {
    const options = await post<RegistrationOptions>('/passkeys/challenge');

    const credential = (await navigator.credentials.create({
        publicKey: {
            challenge: toBuffer(options.challenge),
            rp: options.rp,
            user: { id: toBuffer(options.user.id), name: options.user.name, displayName: options.user.name },
            pubKeyCredParams: options.algorithms.map((alg) => ({ type: 'public-key' as const, alg })),
            authenticatorSelection: { residentKey: 'preferred', userVerification: 'required' },
            excludeCredentials: options.credentials.map((id) => ({ type: 'public-key' as const, id: toBuffer(id) })),
            attestation: 'none',
            timeout: 60_000,
        },
    })) as PublicKeyCredential | null;

    if (!credential) {
        throw new Error('No passkey was created.');
    }

    const response = credential.response as AuthenticatorAttestationResponse;

    await post('/passkeys', {
        name,
        client_data: fromBuffer(response.clientDataJSON),
        authenticator_data: fromBuffer(response.getAuthenticatorData()),
        public_key: fromBuffer(response.getPublicKey()),
        algorithm: response.getPublicKeyAlgorithm(),
    });
}

export async function signInWithPasskey(): Promise<string> {
    const options = await post<LoginOptions>('/passkeys/challenge');

    const credential = (await navigator.credentials.get({
        publicKey: {
            challenge: toBuffer(options.challenge),
            rpId: options.rp_id,
            allowCredentials: options.credentials.map((id) => ({ type: 'public-key' as const, id: toBuffer(id) })),
            userVerification: 'required',
            timeout: 60_000,
        },
    })) as PublicKeyCredential | null;

    if (!credential) {
        throw new Error('No passkey was used.');
    }

    const response = credential.response as AuthenticatorAssertionResponse;

    const result = await post<{ redirect: string }>('/login/passkey', {
        credential_id: credential.id,
        client_data: fromBuffer(response.clientDataJSON),
        authenticator_data: fromBuffer(response.authenticatorData),
        signature: fromBuffer(response.signature),
    });

    return result.redirect;
}
