import { Head, useForm } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';

export default function ConfirmPassword() {
    const form = useForm({ password: '' });
    return (
        <StoreLayout>
            <Head title="Confirm your password" />
            <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <div className="mx-auto max-w-md rounded-[2px] border border-[var(--color-line)] bg-surface p-8 sm:p-10">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        Secure area
                    </p>
                    <h1 className="mt-3 font-serif text-4xl tracking-tight">Confirm your password</h1>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Please confirm your password before continuing.
                    </p>
                    <form
                        className="mt-8 space-y-5"
                        onSubmit={(e) => {
                            e.preventDefault();
                            form.post('/confirm-password');
                        }}
                    >
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Password</span>
                            <input
                                required
                                type="password"
                                autoComplete="current-password"
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 focus:border-[var(--color-moss)]"
                            />
                            {form.errors.password && <p className="mt-2 text-xs text-danger">{form.errors.password}</p>}
                        </label>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="w-full rounded-[2px] bg-[var(--color-ink)] px-5 py-3 text-sm font-medium text-white disabled:opacity-60"
                        >
                            Confirm
                        </button>
                    </form>
                </div>
            </div>
        </StoreLayout>
    );
}
