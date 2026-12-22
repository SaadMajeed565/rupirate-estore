import { Head, Link, useForm } from '@inertiajs/react';
import { inputClass, primaryButtonClass } from '../../components/admin/FormField';
import StoreLayout from '../../layouts/StoreLayout';

type Seller = {
    id: number;
    store_name: string;
    slug: string;
    description?: string | null;
    email?: string | null;
    phone?: string | null;
    status: string;
} | null;

export default function SellerApply({
    enabled,
    commissionBasisPoints,
    seller,
}: {
    enabled: boolean;
    commissionBasisPoints: number;
    seller: Seller;
}) {
    const form = useForm({
        store_name: seller?.store_name ?? '',
        description: seller?.description ?? '',
        email: seller?.email ?? '',
        phone: seller?.phone ?? '',
        payout_email: '',
    });

    return (
        <StoreLayout>
            <Head title="Sell on Rupirate" />
            <section className="mx-auto max-w-3xl px-5 py-12 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">Marketplace</p>
                <h1 className="mt-4 font-serif text-5xl tracking-tight">Sell on Rupirate</h1>
                <p className="mt-4 text-base leading-8 text-[var(--color-muted)]">
                    Open your own storefront inside Rupirate E-Store. You keep your product earnings minus a{' '}
                    {(commissionBasisPoints / 100).toFixed(commissionBasisPoints % 100 === 0 ? 0 : 2)}% commission
                    (category or account rates may differ). Payouts are requested from your seller dashboard.
                </p>

                {seller && seller.status !== 'rejected' ? (
                    <div className="mt-8 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-6">
                        <p className="text-sm text-[var(--color-muted)]">Your store</p>
                        <p className="mt-1 font-serif text-3xl tracking-tight">{seller.store_name}</p>
                        <p className="mt-2 text-sm text-[var(--color-muted)]">
                            Status: <span className="font-medium text-[var(--color-ink)]">{seller.status}</span>
                            {seller.status === 'pending' && ' — the store team is reviewing your application.'}
                            {seller.status === 'suspended' &&
                                ' — your products are hidden until the store team re-approves your account.'}
                        </p>
                        {seller.status === 'approved' && (
                            <Link href="/seller" className={`${primaryButtonClass} mt-5`}>
                                Open seller dashboard
                            </Link>
                        )}
                    </div>
                ) : !enabled ? (
                    <p className="mt-8 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-6 text-sm text-[var(--color-muted)]">
                        Seller applications are currently closed.
                    </p>
                ) : (
                    <form
                        className="mt-8 grid gap-4 rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-6"
                        onSubmit={(e) => {
                            e.preventDefault();
                            form.post('/seller/apply');
                        }}
                    >
                        {seller?.status === 'rejected' && (
                            <p className="text-sm text-danger">
                                Your previous application was not approved. Update it and resubmit.
                            </p>
                        )}
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Store name</span>
                            <input
                                className={inputClass}
                                value={form.data.store_name}
                                onChange={(e) => form.setData('store_name', e.target.value)}
                                required
                            />
                        </label>
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">About your store</span>
                            <textarea
                                className={inputClass}
                                rows={4}
                                value={form.data.description}
                                onChange={(e) => form.setData('description', e.target.value)}
                            />
                        </label>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Contact email</span>
                                <input
                                    className={inputClass}
                                    type="email"
                                    value={form.data.email}
                                    onChange={(e) => form.setData('email', e.target.value)}
                                />
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Phone</span>
                                <input
                                    className={inputClass}
                                    value={form.data.phone}
                                    onChange={(e) => form.setData('phone', e.target.value)}
                                />
                            </label>
                        </div>
                        <label className="block text-sm">
                            <span className="mb-2 block text-[var(--color-muted)]">Payout email</span>
                            <input
                                className={inputClass}
                                type="email"
                                value={form.data.payout_email}
                                onChange={(e) => form.setData('payout_email', e.target.value)}
                            />
                        </label>
                        <button className={primaryButtonClass} disabled={form.processing}>
                            {seller?.status === 'rejected' ? 'Resubmit application' : 'Apply to sell'}
                        </button>
                    </form>
                )}
            </section>
        </StoreLayout>
    );
}
