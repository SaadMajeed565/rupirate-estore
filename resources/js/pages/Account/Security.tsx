import { Head, useForm } from '@inertiajs/react';
import AccountLayout from '../../layouts/AccountLayout';

type Props = {
    account: { name: string; email: string; role: string };
    twoFactor: { enrolled: boolean; confirmed: boolean; hasPassword: boolean; provider?: string | null };
    enrollment: { otpauthUri?: string; recoveryCodes?: string[] } | null;
};

const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm outline-none focus:border-[var(--color-moss)]';

export default function Security({ twoFactor, enrollment }: Props) {
    const beginForm = useForm({ password: '' });
    const confirmForm = useForm({ code: '' });
    const disableForm = useForm({ password: '' });
    const regenerateForm = useForm({ password: '' });

    return (
        <AccountLayout title="Security" active="security">
            <Head title="Security" />
            <section className="max-w-2xl rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                <h2 className="font-serif text-2xl tracking-tight">Two-factor authentication</h2>
                <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                    {twoFactor.confirmed
                        ? 'Two-factor authentication is on. Signing in asks for a code from your authenticator app.'
                        : twoFactor.enrolled
                          ? 'Setup started but not confirmed yet. Enter a code from your authenticator app to finish.'
                          : 'Add a second step at sign-in with an authenticator app (TOTP).'}
                </p>

                {!twoFactor.hasPassword && (
                    <p className="mt-4 rounded-[2px] bg-[#f3efe7] px-4 py-3 text-sm text-[var(--color-muted)]">
                        You sign in with {twoFactor.provider ?? 'a social provider'}, so there is no store password to
                        confirm. Set a password from your profile first if you want two-factor authentication here.
                    </p>
                )}

                {enrollment?.otpauthUri && (
                    <div className="mt-5 rounded-[2px] bg-[#fbf8f3] p-4 text-sm">
                        <p className="font-medium">Add this to your authenticator app</p>
                        <p className="mt-2 break-all font-mono text-xs leading-5">{enrollment.otpauthUri}</p>
                        <p className="mt-2 text-[var(--color-muted)]">
                            Most apps accept the link directly, or type the secret from it by hand.
                        </p>
                    </div>
                )}
                {enrollment?.recoveryCodes && enrollment.recoveryCodes.length > 0 && (
                    <div className="mt-5 rounded-[2px] bg-[#fbf8f3] p-4 text-sm">
                        <p className="font-medium">Recovery codes — save these now, they are shown once</p>
                        <ul className="mt-3 grid grid-cols-2 gap-2 font-mono text-xs">
                            {enrollment.recoveryCodes.map((code) => (
                                <li key={code}>{code}</li>
                            ))}
                        </ul>
                    </div>
                )}

                {twoFactor.hasPassword && !twoFactor.confirmed && (
                    <form
                        className="mt-6 space-y-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            beginForm.post('/account/security/two-factor');
                        }}
                    >
                        <label className="block text-sm">
                            <span className="mb-1.5 block text-[var(--color-muted)]">
                                Confirm your password to {twoFactor.enrolled ? 'restart setup' : 'start setup'}
                            </span>
                            <input
                                type="password"
                                required
                                value={beginForm.data.password}
                                onChange={(e) => beginForm.setData('password', e.target.value)}
                                className={inputClass}
                            />
                            {beginForm.errors.password && (
                                <p className="mt-1 text-xs text-[#b45443]">{beginForm.errors.password}</p>
                            )}
                        </label>
                        <button
                            type="submit"
                            disabled={beginForm.processing}
                            className="rounded-[2px] bg-[var(--color-ink)] px-5 py-2.5 text-sm text-white disabled:opacity-60"
                        >
                            {twoFactor.enrolled ? 'Restart setup' : 'Set up two-factor'}
                        </button>
                    </form>
                )}

                {twoFactor.enrolled && !twoFactor.confirmed && (
                    <form
                        className="mt-6 space-y-4 border-t border-[var(--color-line)] pt-6"
                        onSubmit={(e) => {
                            e.preventDefault();
                            confirmForm.post('/account/security/two-factor/confirm');
                        }}
                    >
                        <label className="block text-sm">
                            <span className="mb-1.5 block text-[var(--color-muted)]">
                                Code from your authenticator app
                            </span>
                            <input
                                required
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                value={confirmForm.data.code}
                                onChange={(e) => confirmForm.setData('code', e.target.value)}
                                className={inputClass}
                            />
                            {confirmForm.errors.code && (
                                <p className="mt-1 text-xs text-[#b45443]">{confirmForm.errors.code}</p>
                            )}
                        </label>
                        <button
                            type="submit"
                            disabled={confirmForm.processing}
                            className="rounded-[2px] bg-[var(--color-ink)] px-5 py-2.5 text-sm text-white disabled:opacity-60"
                        >
                            Confirm and turn on
                        </button>
                    </form>
                )}

                {twoFactor.confirmed && (
                    <div className="mt-6 grid gap-6 border-t border-[var(--color-line)] pt-6 sm:grid-cols-2">
                        <form
                            className="space-y-3"
                            onSubmit={(e) => {
                                e.preventDefault();
                                regenerateForm.post('/account/security/two-factor/recovery-codes');
                            }}
                        >
                            <label className="block text-sm">
                                <span className="mb-1.5 block text-[var(--color-muted)]">
                                    Password to regenerate recovery codes
                                </span>
                                <input
                                    type="password"
                                    required
                                    value={regenerateForm.data.password}
                                    onChange={(e) => regenerateForm.setData('password', e.target.value)}
                                    className={inputClass}
                                />
                                {regenerateForm.errors.password && (
                                    <p className="mt-1 text-xs text-[#b45443]">{regenerateForm.errors.password}</p>
                                )}
                            </label>
                            <button
                                type="submit"
                                disabled={regenerateForm.processing}
                                className="rounded-[2px] border border-[var(--color-line)] px-4 py-2 text-sm disabled:opacity-60"
                            >
                                Regenerate recovery codes
                            </button>
                        </form>
                        <form
                            className="space-y-3"
                            onSubmit={(e) => {
                                e.preventDefault();
                                if (confirm('Turn off two-factor authentication?'))
                                    disableForm.post('/account/security/two-factor/disable');
                            }}
                        >
                            <label className="block text-sm">
                                <span className="mb-1.5 block text-[var(--color-muted)]">Password to turn it off</span>
                                <input
                                    type="password"
                                    required
                                    value={disableForm.data.password}
                                    onChange={(e) => disableForm.setData('password', e.target.value)}
                                    className={inputClass}
                                />
                                {disableForm.errors.password && (
                                    <p className="mt-1 text-xs text-[#b45443]">{disableForm.errors.password}</p>
                                )}
                            </label>
                            <button
                                type="submit"
                                disabled={disableForm.processing}
                                className="rounded-[2px] border border-[#e5c9c2] px-4 py-2 text-sm font-medium text-[#b45443] disabled:opacity-60"
                            >
                                Turn off two-factor
                            </button>
                        </form>
                    </div>
                )}
            </section>
        </AccountLayout>
    );
}
