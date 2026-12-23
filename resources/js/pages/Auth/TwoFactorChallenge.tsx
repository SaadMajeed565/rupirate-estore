import { Head, Link, useForm } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';

export default function TwoFactorChallenge() {
    const form = useForm({ code: '' });
    return (
        <StoreLayout>
            <Head title="Two-factor authentication" />
            <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <div className="mx-auto max-w-md rounded-[2px] border border-[var(--color-line)] bg-surface p-8 sm:p-10">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        One more step
                    </p>
                    <h1 className="mt-3 font-serif text-4xl tracking-tight">Enter your code</h1>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Open your authenticator app and enter the current code, or use one of your recovery codes.
                    </p>
                    <form
                        className="mt-8 space-y-5"
                        onSubmit={(e) => {
                            e.preventDefault();
                            form.post('/two-factor-challenge');
                        }}
                    >
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Code</span>
                            <input
                                required
                                autoComplete="one-time-code"
                                value={form.data.code}
                                onChange={(e) => form.setData('code', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 tracking-[0.3em] focus:border-[var(--color-moss)]"
                            />
                            {form.errors.code && <p className="mt-2 text-xs text-danger">{form.errors.code}</p>}
                        </label>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="w-full rounded-[2px] bg-[var(--color-ink)] px-5 py-3 text-sm font-medium text-white disabled:opacity-60"
                        >
                            Verify and sign in
                        </button>
                    </form>
                    <Link
                        href="/login"
                        className="mt-6 inline-block text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                    >
                        Back to sign in
                    </Link>
                </div>
            </div>
        </StoreLayout>
    );
}
