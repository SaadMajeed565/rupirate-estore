import { Head, Link, useForm } from '@inertiajs/react';
import SocialButtons from '../../components/SocialButtons';
import StoreLayout from '../../layouts/StoreLayout';

export default function Register({ socialProviders = [] }: { socialProviders?: string[] }) {
    const form = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/register');
    }

    return (
        <StoreLayout>
            <Head title="Create account" />
            <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <div className="mx-auto max-w-md rounded-[2px] border border-[var(--color-line)] bg-white p-8 sm:p-10">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        Get started
                    </p>
                    <h1 className="mt-3 font-serif text-4xl tracking-tight">Create account</h1>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Join for a smoother checkout and order tracking.
                    </p>

                    <form onSubmit={submit} className="mt-8 space-y-5">
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Full name</span>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                            />
                            {form.errors.name && <p className="mt-2 text-xs text-[#b45443]">{form.errors.name}</p>}
                        </label>
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Email</span>
                            <input
                                type="email"
                                value={form.data.email}
                                onChange={(e) => form.setData('email', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                            />
                            {form.errors.email && <p className="mt-2 text-xs text-[#b45443]">{form.errors.email}</p>}
                        </label>
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Password</span>
                            <input
                                type="password"
                                autoComplete="new-password"
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                            />
                            <span className="mt-1.5 block text-xs text-[var(--color-muted)]">
                                At least 8 characters.
                            </span>
                            {form.errors.password && (
                                <p className="mt-2 text-xs text-[#b45443]">{form.errors.password}</p>
                            )}
                        </label>
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Confirm password</span>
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
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex w-full items-center justify-center rounded-full bg-[var(--color-moss)] px-6 py-3.5 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:opacity-60"
                        >
                            Create account
                        </button>
                    </form>
                    <SocialButtons providers={socialProviders} />

                    <p className="mt-6 text-sm text-[var(--color-muted)]">
                        Already have an account?{' '}
                        <Link href="/login" className="text-[var(--color-moss)] underline underline-offset-4">
                            Sign in
                        </Link>
                    </p>
                </div>
            </div>
        </StoreLayout>
    );
}
