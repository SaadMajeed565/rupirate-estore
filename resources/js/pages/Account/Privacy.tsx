import { router, useForm } from '@inertiajs/react';
import { useState } from 'react';

type Props = {
    account: { name: string; email: string; role: string };
    deletionRequest: { id: number; status: string; reason?: string | null; created_at?: string } | null;
    cookieConsent: { set: boolean; analytics: boolean; marketing: boolean };
};

export function PrivacySection({ deletionRequest, cookieConsent }: Props) {
    const [analytics, setAnalytics] = useState(cookieConsent.analytics);
    const [marketing, setMarketing] = useState(cookieConsent.marketing);
    const form = useForm({ reason: '' });

    return (
        <>
            <div className="grid gap-6 lg:grid-cols-2">
                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                    <h2 className="font-serif text-2xl tracking-tight">Your data</h2>
                    <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                        Download a copy of your profile, orders, addresses, reviews, and wishlist as JSON.
                    </p>
                    <a
                        href="/account/privacy/export"
                        className="mt-5 inline-flex rounded-[2px] bg-[var(--color-ink)] px-5 py-2.5 text-sm text-white"
                    >
                        Download my data
                    </a>
                </section>

                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                    <h2 className="font-serif text-2xl tracking-tight">Cookie choices</h2>
                    <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                        Essential cookies keep your cart and sign-in working. Choose whether analytics and marketing
                        cookies may also run.
                    </p>
                    <div className="mt-4 space-y-3 text-sm">
                        <label className="flex items-center gap-2">
                            <input type="checkbox" checked disabled /> Essential (always on)
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={analytics}
                                onChange={(e) => setAnalytics(e.target.checked)}
                            />{' '}
                            Analytics
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={marketing}
                                onChange={(e) => setMarketing(e.target.checked)}
                            />{' '}
                            Marketing
                        </label>
                    </div>
                    <button
                        type="button"
                        onClick={() =>
                            router.post('/cookie-consent', {
                                analytics,
                                marketing,
                                redirect_to: '/account/settings?tab=privacy',
                            })
                        }
                        className="mt-5 rounded-[2px] bg-[var(--color-ink)] px-5 py-2.5 text-sm text-white"
                    >
                        Save cookie choices
                    </button>
                </section>

                <section className="rounded-[2px] border border-danger-line bg-surface p-6 lg:col-span-2">
                    <h2 className="font-serif text-2xl tracking-tight">Delete my account</h2>
                    {deletionRequest ? (
                        <p className="mt-2 text-sm leading-6 text-[var(--color-muted)]">
                            Your deletion request is <strong>{deletionRequest.status}</strong>. We will email you once
                            it has been reviewed. Order totals are kept for accounting with your personal details
                            removed.
                        </p>
                    ) : (
                        <>
                            <p className="mt-2 max-w-2xl text-sm leading-6 text-[var(--color-muted)]">
                                Ask us to erase your account. An admin reviews the request; once approved, your profile,
                                addresses, and order contact details are anonymized and you can no longer sign in. Order
                                totals stay on record for accounting.
                            </p>
                            <form
                                className="mt-4 max-w-xl"
                                onSubmit={(e) => {
                                    e.preventDefault();
                                    if (confirm('Send an account deletion request?'))
                                        form.post('/account/privacy/deletion-request');
                                }}
                            >
                                <textarea
                                    value={form.data.reason}
                                    onChange={(e) => form.setData('reason', e.target.value)}
                                    placeholder="Reason (optional)"
                                    className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm focus:border-[var(--color-moss)]"
                                    rows={3}
                                />
                                <button
                                    type="submit"
                                    disabled={form.processing}
                                    className="mt-3 rounded-[2px] border border-danger-line px-5 py-2.5 text-sm font-medium text-danger disabled:opacity-60"
                                >
                                    Request account deletion
                                </button>
                            </form>
                        </>
                    )}
                </section>
            </div>
        </>
    );
}
