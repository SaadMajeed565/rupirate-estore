import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import { inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';

type Settings = {
    enabled: boolean;
    commission_basis_points: number;
    product_approval_required: boolean;
    min_payout_cents: number;
};
type Seller = {
    id: number;
    store_name: string;
    slug: string;
    email?: string | null;
    owner_email?: string | null;
    status: string;
    commission_basis_points?: number | null;
    balance_cents: number;
    available_cents: number;
    lifetime_earned_cents: number;
    lifetime_paid_cents: number;
    product_count: number;
    rating_average: number;
    rating_count: number;
};
type PendingProduct = {
    id: number;
    name: string;
    price_cents: number;
    stock: number;
    seller_name?: string | null;
    approval_status: string;
};
type CategoryRate = { id: number; name: string; commission_basis_points?: number | null };
type Payout = {
    id: number;
    number: string;
    seller_name?: string | null;
    amount_cents: number;
    status: string;
    method?: string | null;
    reference?: string | null;
};
type LedgerRow = {
    id: number;
    seller_id: number;
    kind: string;
    order_id?: number | null;
    gross_cents: number;
    commission_cents: number;
    amount_cents: number;
    balance_after: number;
    note?: string | null;
};

const card = 'rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5';

export default function AdminMarketplace({
    settings,
    sellers,
    pendingProducts,
    categories,
    payouts,
    ledger,
}: {
    settings: Settings;
    sellers: Seller[];
    pendingProducts: PendingProduct[];
    categories: CategoryRate[];
    payouts: Payout[];
    ledger: LedgerRow[];
}) {
    const form = useForm({
        enabled: settings.enabled,
        commission_basis_points: settings.commission_basis_points,
        product_approval_required: settings.product_approval_required,
        min_payout_cents: settings.min_payout_cents,
    });
    const [sellerRates, setSellerRates] = useState<Record<number, string>>({});
    const [categoryRates, setCategoryRates] = useState<Record<number, string>>({});
    const [references, setReferences] = useState<Record<number, string>>({});

    return (
        <AdminLayout title="Marketplace" active="extensions-marketplace">
            <Head title="Marketplace" />
            <form
                className={`${card} grid gap-4 sm:grid-cols-2`}
                onSubmit={(e) => {
                    e.preventDefault();
                    form.post('/admin/extensions/marketplace/settings');
                }}
            >
                <h2 className="font-serif text-2xl tracking-tight sm:col-span-2">Settings</h2>
                <label className="flex items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        checked={form.data.enabled}
                        onChange={(e) => form.setData('enabled', e.target.checked)}
                    />
                    Seller applications open
                </label>
                <label className="flex items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        checked={form.data.product_approval_required}
                        onChange={(e) => form.setData('product_approval_required', e.target.checked)}
                    />
                    Seller products need approval
                </label>
                <label className="block text-sm">
                    <span className="mb-2 block text-[var(--color-muted)]">Global commission %</span>
                    <input
                        className={inputClass}
                        type="number"
                        min={0}
                        max={100}
                        step="0.01"
                        value={form.data.commission_basis_points / 100}
                        onChange={(e) =>
                            form.setData('commission_basis_points', Math.round(Number(e.target.value || 0) * 100))
                        }
                    />
                </label>
                <label className="block text-sm">
                    <span className="mb-2 block text-[var(--color-muted)]">Minimum payout</span>
                    <input
                        className={inputClass}
                        type="number"
                        min={0}
                        step="0.01"
                        value={form.data.min_payout_cents / 100}
                        onChange={(e) =>
                            form.setData('min_payout_cents', Math.round(Number(e.target.value || 0) * 100))
                        }
                    />
                </label>
                <button className={`${primaryButtonClass} justify-self-start`} disabled={form.processing}>
                    Save settings
                </button>
            </form>

            <div className={`${card} mt-6`}>
                <h2 className="font-serif text-2xl tracking-tight">Sellers</h2>
                <div className="mt-4 grid gap-4">
                    {sellers.map((seller) => (
                        <div key={seller.id} className="border border-[var(--color-line)] px-4 py-4 text-sm">
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <span>
                                    <span className="font-medium">{seller.store_name}</span>{' '}
                                    <span className="text-[var(--color-muted)]">
                                        /sellers/{seller.slug} · {seller.owner_email ?? seller.email ?? ''} ·{' '}
                                        {seller.status} · {seller.product_count} products
                                        {seller.rating_count > 0 &&
                                            ` · ★ ${seller.rating_average.toFixed(1)} (${seller.rating_count})`}
                                    </span>
                                </span>
                                <span className="text-[var(--color-muted)]">
                                    Balance {formatMoney(seller.balance_cents)} · earned{' '}
                                    {formatMoney(seller.lifetime_earned_cents)} · paid{' '}
                                    {formatMoney(seller.lifetime_paid_cents)}
                                </span>
                            </div>
                            <div className="mt-3 flex flex-wrap items-center gap-2">
                                {seller.status !== 'approved' && (
                                    <button
                                        className={primaryButtonClass}
                                        onClick={() =>
                                            router.post(`/admin/extensions/marketplace/sellers/${seller.id}`, {
                                                action: 'approve',
                                            })
                                        }
                                    >
                                        Approve
                                    </button>
                                )}
                                {seller.status === 'approved' && (
                                    <button
                                        className={secondaryButtonClass}
                                        onClick={() =>
                                            router.post(`/admin/extensions/marketplace/sellers/${seller.id}`, {
                                                action: 'suspend',
                                            })
                                        }
                                    >
                                        Suspend
                                    </button>
                                )}
                                {seller.status !== 'rejected' && (
                                    <button
                                        className={secondaryButtonClass}
                                        onClick={() =>
                                            router.post(`/admin/extensions/marketplace/sellers/${seller.id}`, {
                                                action: 'reject',
                                            })
                                        }
                                    >
                                        Reject
                                    </button>
                                )}
                                <input
                                    className={`${inputClass} max-w-36`}
                                    type="number"
                                    min={0}
                                    max={100}
                                    step="0.01"
                                    placeholder={
                                        seller.commission_basis_points != null
                                            ? `${seller.commission_basis_points / 100}%`
                                            : 'Rate % override'
                                    }
                                    value={sellerRates[seller.id] ?? ''}
                                    onChange={(e) =>
                                        setSellerRates((prev) => ({ ...prev, [seller.id]: e.target.value }))
                                    }
                                />
                                <button
                                    className={secondaryButtonClass}
                                    onClick={() =>
                                        router.post(`/admin/extensions/marketplace/sellers/${seller.id}`, {
                                            action: 'commission',
                                            commission_basis_points: Math.round(
                                                Number(sellerRates[seller.id] || 0) * 100,
                                            ),
                                        })
                                    }
                                >
                                    Set rate
                                </button>
                                {seller.commission_basis_points != null && (
                                    <button
                                        className={secondaryButtonClass}
                                        onClick={() =>
                                            router.post(`/admin/extensions/marketplace/sellers/${seller.id}`, {
                                                action: 'commission',
                                                clear_commission: true,
                                            })
                                        }
                                    >
                                        Clear rate
                                    </button>
                                )}
                            </div>
                        </div>
                    ))}
                    {sellers.length === 0 && <p className="text-sm text-[var(--color-muted)]">No sellers yet.</p>}
                </div>
            </div>

            <div className={`${card} mt-6`}>
                <h2 className="font-serif text-2xl tracking-tight">Products awaiting approval</h2>
                <ul className="mt-3 grid gap-2 text-sm">
                    {pendingProducts.map((product) => (
                        <li key={product.id} className="flex flex-wrap items-center justify-between gap-2">
                            <span>
                                <span className="font-medium">{product.name}</span>{' '}
                                <span className="text-[var(--color-muted)]">
                                    by {product.seller_name ?? 'house'} · {formatMoney(product.price_cents)} · stock{' '}
                                    {product.stock}
                                </span>
                            </span>
                            <span className="flex gap-2">
                                <button
                                    className={primaryButtonClass}
                                    onClick={() =>
                                        router.post(`/admin/extensions/marketplace/products/${product.id}`, {
                                            action: 'approve',
                                        })
                                    }
                                >
                                    Approve
                                </button>
                                <button
                                    className={secondaryButtonClass}
                                    onClick={() =>
                                        router.post(`/admin/extensions/marketplace/products/${product.id}`, {
                                            action: 'reject',
                                        })
                                    }
                                >
                                    Reject
                                </button>
                            </span>
                        </li>
                    ))}
                    {pendingProducts.length === 0 && (
                        <li className="text-[var(--color-muted)]">Nothing waiting.</li>
                    )}
                </ul>
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <div className={card}>
                    <h2 className="font-serif text-2xl tracking-tight">Category commissions</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Per-seller rate wins, then category, then global.
                    </p>
                    <ul className="mt-3 grid gap-2 text-sm">
                        {categories.map((category) => (
                            <li key={category.id} className="flex flex-wrap items-center justify-between gap-2">
                                <span>
                                    {category.name}{' '}
                                    <span className="text-[var(--color-muted)]">
                                        {category.commission_basis_points != null
                                            ? `${category.commission_basis_points / 100}%`
                                            : 'global rate'}
                                    </span>
                                </span>
                                <span className="flex gap-2">
                                    <input
                                        className={`${inputClass} max-w-28`}
                                        type="number"
                                        min={0}
                                        max={100}
                                        step="0.01"
                                        placeholder="%"
                                        value={categoryRates[category.id] ?? ''}
                                        onChange={(e) =>
                                            setCategoryRates((prev) => ({ ...prev, [category.id]: e.target.value }))
                                        }
                                    />
                                    <button
                                        className={secondaryButtonClass}
                                        onClick={() =>
                                            router.post('/admin/extensions/marketplace/category-commissions', {
                                                category_id: category.id,
                                                commission_basis_points: Math.round(
                                                    Number(categoryRates[category.id] || 0) * 100,
                                                ),
                                            })
                                        }
                                    >
                                        Set
                                    </button>
                                    {category.commission_basis_points != null && (
                                        <button
                                            className={secondaryButtonClass}
                                            onClick={() =>
                                                router.post('/admin/extensions/marketplace/category-commissions', {
                                                    category_id: category.id,
                                                    clear: true,
                                                })
                                            }
                                        >
                                            Clear
                                        </button>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                </div>
                <div className={card}>
                    <h2 className="font-serif text-2xl tracking-tight">Payouts</h2>
                    <div className="mt-3 grid gap-3 text-sm">
                        {payouts.map((payout) => (
                            <div key={payout.id} className="border border-[var(--color-line)] px-3 py-3">
                                <p>
                                    <span className="font-medium">{payout.number}</span>{' '}
                                    <span className="text-[var(--color-muted)]">
                                        {payout.seller_name ?? ''} · {formatMoney(payout.amount_cents)} ·{' '}
                                        {payout.status}
                                        {payout.method ? ` · ${payout.method}` : ''}
                                        {payout.reference ? ` · ${payout.reference}` : ''}
                                    </span>
                                </p>
                                {['requested', 'approved'].includes(payout.status) && (
                                    <div className="mt-2 flex flex-wrap gap-2">
                                        {payout.status === 'requested' && (
                                            <button
                                                className={secondaryButtonClass}
                                                onClick={() =>
                                                    router.post(
                                                        `/admin/extensions/marketplace/payouts/${payout.id}`,
                                                        { action: 'approve' },
                                                    )
                                                }
                                            >
                                                Approve
                                            </button>
                                        )}
                                        <input
                                            className={`${inputClass} max-w-44`}
                                            placeholder="Payment reference"
                                            value={references[payout.id] ?? ''}
                                            onChange={(e) =>
                                                setReferences((prev) => ({ ...prev, [payout.id]: e.target.value }))
                                            }
                                        />
                                        <button
                                            className={primaryButtonClass}
                                            onClick={() =>
                                                router.post(`/admin/extensions/marketplace/payouts/${payout.id}`, {
                                                    action: 'pay',
                                                    reference: references[payout.id] ?? '',
                                                })
                                            }
                                        >
                                            Mark paid
                                        </button>
                                        <button
                                            className={secondaryButtonClass}
                                            onClick={() =>
                                                router.post(`/admin/extensions/marketplace/payouts/${payout.id}`, {
                                                    action: 'reject',
                                                })
                                            }
                                        >
                                            Reject
                                        </button>
                                    </div>
                                )}
                            </div>
                        ))}
                        {payouts.length === 0 && <p className="text-[var(--color-muted)]">No payouts yet.</p>}
                    </div>
                </div>
            </div>

            <div className={`${card} mt-6`}>
                <h2 className="font-serif text-2xl tracking-tight">Commission ledger</h2>
                <ul className="mt-3 grid gap-2 text-sm">
                    {ledger.map((row) => (
                        <li key={row.id} className="flex flex-wrap justify-between gap-2">
                            <span>
                                <span className="font-medium capitalize">{row.kind}</span>{' '}
                                <span className="text-[var(--color-muted)]">
                                    seller #{row.seller_id}
                                    {row.order_id ? ` · order #${row.order_id}` : ''} · gross{' '}
                                    {formatMoney(row.gross_cents)} · commission {formatMoney(row.commission_cents)}
                                    {row.note ? ` · ${row.note}` : ''}
                                </span>
                            </span>
                            <span className={row.amount_cents >= 0 ? 'text-[var(--color-moss)]' : 'text-[#b45443]'}>
                                {row.amount_cents >= 0 ? '+' : ''}
                                {formatMoney(row.amount_cents)}
                            </span>
                        </li>
                    ))}
                    {ledger.length === 0 && <li className="text-[var(--color-muted)]">No commission rows yet.</li>}
                </ul>
            </div>
        </AdminLayout>
    );
}
