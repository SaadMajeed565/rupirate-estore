import { Head, Link, useForm } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';

export default function ResetPassword({ token = '', email = '' }: { token?: string; email?: string }) {
    const form = useForm({ token, email, password: '', password_confirmation: '' });
    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/reset-password');
    }
    return (
        <StoreLayout>
            <Head title="Set new password" />
            <div className="mx-auto max-w-lg px-5 py-16 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">Account</p>
                <h1 className="mt-3 font-serif text-5xl tracking-tight">Choose a new password</h1>
                <form
                    onSubmit={submit}
                    className="mt-8 space-y-5 rounded-[2px] border border-[var(--color-line)] bg-white p-7"
                >
                    <label className="block text-sm">
                        <span className="mb-2 block text-[var(--color-muted)]">Email</span>
                        <input
                            type="email"
                            readOnly
                            autoComplete="username"
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            className="w-full rounded-[2px] border border-[var(--color-line)] bg-[#f7f5f1] px-4 py-3 text-[var(--color-muted)] outline-none"
                        />
                        {form.errors.email && <p className="mt-2 text-xs text-[#b45443]">{form.errors.email}</p>}
                    </label>
                    <label className="block text-sm">
                        <span className="mb-2 block text-[var(--color-muted)]">New password</span>
                        <input
                            type="password"
                            autoComplete="new-password"
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                        />
                        <span className="mt-1.5 block text-xs text-[var(--color-muted)]">At least 8 characters.</span>
                        {form.errors.password && <p className="mt-2 text-xs text-[#b45443]">{form.errors.password}</p>}
                    </label>
                    <label className="block text-sm">
                        <span className="mb-2 block text-[var(--color-muted)]">Confirm new password</span>
                        <input
                            type="password"
                            autoComplete="new-password"
                            value={form.data.password_confirmation}
                            onChange={(e) => form.setData('password_confirmation', e.target.value)}
                            className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                        />
                        {form.errors.password_confirmation && (
                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.password_confirmation}</p>
                        )}
                    </label>
                    <input type="hidden" name="token" value={form.data.token} />
                    <button
                        disabled={form.processing}
                        className="w-full rounded-full bg-[var(--color-moss)] px-6 py-3.5 text-sm font-medium text-white disabled:opacity-60"
                    >
                        Reset password
                    </button>
                </form>
                <p className="mt-6 text-sm text-[var(--color-muted)]">
                    <Link href="/login" className="text-[var(--color-moss)] underline underline-offset-4">
                        Back to sign in
                    </Link>
                </p>
            </div>
        </StoreLayout>
    );
}
