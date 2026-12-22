import { Head, router, useForm } from '@inertiajs/react';
import AccountLayout from '../../layouts/AccountLayout';

type Address = {
    id: number;
    name: string;
    phone?: string | null;
    line1: string;
    line2?: string | null;
    city: string;
    state?: string | null;
    postal_code: string;
    country: string;
};

type Props = {
    account: { name: string; email: string; role: string; phone?: string | null };
    address?: Address | null;
};

const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm text-[var(--color-ink)] outline-none transition focus:border-[var(--color-moss)]';

function Field({
    label,
    error,
    hint,
    required,
    className = '',
    children,
}: {
    label: string;
    error?: string;
    hint?: string;
    required?: boolean;
    className?: string;
    children: React.ReactNode;
}) {
    return (
        <label className={`block text-sm ${className}`}>
            <span className="mb-2 flex items-center gap-1 text-[var(--color-muted)]">
                {label}
                {required && <span className="text-[#b45443]">*</span>}
            </span>
            {children}
            {hint && <span className="mt-1.5 block text-xs text-[var(--color-muted)]">{hint}</span>}
            {error && <span className="mt-1.5 block text-xs text-[#b45443]">{error}</span>}
        </label>
    );
}

export default function AccountProfile({ account, address }: Props) {
    const form = useForm({
        name: account.name,
        phone: account.phone ?? '',
        line1: address?.line1 ?? '',
        line2: address?.line2 ?? '',
        city: address?.city ?? '',
        state: address?.state ?? '',
        postal_code: address?.postal_code ?? '',
        country: address?.country ?? 'US',
    });
    const passwordForm = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/account/profile', { preserveScroll: true });
    }

    return (
        <AccountLayout title="Profile" active="profile">
            <Head title="Profile" />
            <div className="grid gap-6 xl:grid-cols-[1.25fr_0.75fr]">
                <form onSubmit={submit} className="rounded-[2px] border border-[var(--color-line)] bg-white p-6 sm:p-7">
                    <div className="border-b border-[var(--color-line)] pb-5">
                        <h2 className="font-serif text-2xl tracking-tight">Profile & shipping address</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            Keep your contact details and default delivery address in one place. We'll use these at
                            checkout.
                        </p>
                    </div>

                    <div className="mt-6 grid gap-5 sm:grid-cols-2">
                        <Field label="Full name" required error={form.errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                className={inputClass}
                                placeholder="Your full name"
                            />
                        </Field>
                        <Field label="Email">
                            <input
                                value={account.email}
                                disabled
                                className={`${inputClass} bg-[#f7f5f1] text-[var(--color-muted)]`}
                            />
                        </Field>
                        <Field label="Phone" error={form.errors.phone} hint="Optional. Used for delivery updates.">
                            <input
                                value={form.data.phone}
                                onChange={(e) => form.setData('phone', e.target.value)}
                                className={inputClass}
                                placeholder="+1 555 000 0000"
                            />
                        </Field>
                    </div>

                    <div className="mt-8 border-t border-[var(--color-line)] pt-6">
                        <h3 className="font-serif text-xl tracking-tight">Shipping address</h3>
                        <p className="mt-1 text-xs leading-5 text-[var(--color-muted)]">
                            Saved as your default address. You can still ship to a different address at checkout.
                        </p>
                        <div className="mt-5 grid gap-5 sm:grid-cols-2">
                            <Field label="Address line 1" required error={form.errors.line1} className="sm:col-span-2">
                                <input
                                    value={form.data.line1}
                                    onChange={(e) => form.setData('line1', e.target.value)}
                                    className={inputClass}
                                    placeholder="Street address"
                                />
                            </Field>
                            <Field label="Address line 2" error={form.errors.line2} className="sm:col-span-2">
                                <input
                                    value={form.data.line2}
                                    onChange={(e) => form.setData('line2', e.target.value)}
                                    className={inputClass}
                                    placeholder="Apartment, suite, unit (optional)"
                                />
                            </Field>
                            <Field label="City" required error={form.errors.city}>
                                <input
                                    value={form.data.city}
                                    onChange={(e) => form.setData('city', e.target.value)}
                                    className={inputClass}
                                    placeholder="City"
                                />
                            </Field>
                            <Field label="State / region" error={form.errors.state}>
                                <input
                                    value={form.data.state}
                                    onChange={(e) => form.setData('state', e.target.value)}
                                    className={inputClass}
                                    placeholder="State or region"
                                />
                            </Field>
                            <Field label="Postal code" required error={form.errors.postal_code}>
                                <input
                                    value={form.data.postal_code}
                                    onChange={(e) => form.setData('postal_code', e.target.value)}
                                    className={inputClass}
                                    placeholder="Postal code"
                                />
                            </Field>
                            <Field label="Country" error={form.errors.country}>
                                <input
                                    value={form.data.country}
                                    onChange={(e) => form.setData('country', e.target.value)}
                                    className={inputClass}
                                    placeholder="US"
                                />
                            </Field>
                        </div>
                    </div>

                    <div className="mt-7 flex flex-wrap items-center gap-3">
                        <button
                            disabled={form.processing}
                            className="w-fit rounded-full bg-[var(--color-moss)] px-6 py-3 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:opacity-60"
                        >
                            {form.processing ? 'Saving...' : 'Save profile'}
                        </button>
                        {form.hasErrors && <p className="text-xs text-[#b45443]">Please fix the highlighted fields.</p>}
                    </div>
                </form>

                <div className="space-y-6">
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                        <h2 className="font-serif text-2xl tracking-tight">Account security</h2>
                        <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                            Update the password used to sign in to your account.
                        </p>
                        <form
                            onSubmit={(e) => {
                                e.preventDefault();
                                passwordForm.post('/account/password', {
                                    preserveScroll: true,
                                    onSuccess: () => passwordForm.reset(),
                                });
                            }}
                            className="mt-5 space-y-4"
                        >
                            <Field label="Current password" error={passwordForm.errors.current_password}>
                                <input
                                    type="password"
                                    autoComplete="current-password"
                                    value={passwordForm.data.current_password}
                                    onChange={(e) => passwordForm.setData('current_password', e.target.value)}
                                    className={inputClass}
                                    placeholder="Enter your current password"
                                />
                            </Field>
                            <Field
                                label="New password"
                                error={passwordForm.errors.password}
                                hint="At least 8 characters."
                            >
                                <input
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password}
                                    onChange={(e) => passwordForm.setData('password', e.target.value)}
                                    className={inputClass}
                                    placeholder="Enter a new password"
                                />
                            </Field>
                            <Field label="Confirm new password" error={passwordForm.errors.password_confirmation}>
                                <input
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password_confirmation}
                                    onChange={(e) => passwordForm.setData('password_confirmation', e.target.value)}
                                    className={inputClass}
                                    placeholder="Repeat your new password"
                                />
                            </Field>
                            <button
                                disabled={passwordForm.processing}
                                className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white disabled:opacity-60"
                            >
                                {passwordForm.processing ? 'Updating...' : 'Update password'}
                            </button>
                        </form>
                    </div>

                    <div className="rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                        <h2 className="font-serif text-xl tracking-tight">Signed in</h2>
                        <p className="mt-2 text-sm text-[var(--color-muted)]">{account.email}</p>
                        <div className="mt-5 border-t border-[var(--color-line)] pt-5">
                            <p className="text-sm font-medium text-[var(--color-ink)]">Sign out</p>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">End your session on this device.</p>
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="mt-4 inline-flex rounded-full border border-[#e7c9c3] px-5 py-2.5 text-sm text-[#b45443] transition hover:bg-[#fbf4f2]"
                            >
                                Sign out
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </AccountLayout>
    );
}
