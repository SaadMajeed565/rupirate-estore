import { Head, Link, useForm } from '@inertiajs/react';
import SocialButtons from '../../components/SocialButtons';
import StoreLayout from '../../layouts/StoreLayout';

export default function Login({ socialProviders = [] }: { socialProviders?: string[] }) {
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/login');
    }

    return (
        <StoreLayout>
            <Head title="Login" />
            <div className="mx-auto max-w-7xl px-5 py-14 sm:px-8">
                <div className="mx-auto max-w-md rounded-[2px] border border-[var(--color-line)] bg-white p-8 sm:p-10">
                    <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                        Welcome back
                    </p>
                    <h1 className="mt-3 font-serif text-4xl tracking-tight">Sign in</h1>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Access your orders, saved details, and checkout faster.
                    </p>

                    <form onSubmit={submit} className="mt-8 space-y-5">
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
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 outline-none focus:border-[var(--color-moss)]"
                            />
                            {form.errors.password && (
                                <p className="mt-2 text-xs text-[#b45443]">{form.errors.password}</p>
                            )}
                        </label>
                        <div className="flex items-center justify-between gap-4">
                            <label className="flex items-center gap-3 text-sm text-[var(--color-muted)]">
                                <input
                                    type="checkbox"
                                    checked={form.data.remember}
                                    onChange={(e) => form.setData('remember', e.target.checked)}
                                />
                                Remember me
                            </label>
                            <Link
                                href="/forgot-password"
                                className="text-sm text-[var(--color-moss)] underline underline-offset-4"
                            >
                                Forgot password?
                            </Link>
                        </div>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex w-full items-center justify-center rounded-full bg-[var(--color-moss)] px-6 py-3.5 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:opacity-60"
                        >
                            Sign in
                        </button>
                    </form>
                    <SocialButtons providers={socialProviders} />

                    <p className="mt-6 text-sm text-[var(--color-muted)]">
                        No account?{' '}
                        <Link href="/register" className="text-[var(--color-moss)] underline underline-offset-4">
                            Create one
                        </Link>
                    </p>
                </div>
            </div>
        </StoreLayout>
    );
}
