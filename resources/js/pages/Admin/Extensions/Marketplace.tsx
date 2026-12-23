import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { marketplaceTabs } from '../../../components/admin/hubs';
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

const card = 'rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5';

const sectionTitles: Record<string, string> = {
    sellers: 'Sellers',
    approvals: 'Product approvals',
    payouts: 'Payouts',
    settings: 'Marketplace settings',
};

export default function AdminMarketplace({
    section,
    settings,
    sellers,
    pendingProducts,
    categories,
    payouts,
    ledger,
}: {
    section: string;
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
        <AdminLayout title={sectionTitles[section] ?? 'Marketplace'} active={`marketplace-${section}`}>
            <Head title={sectionTitles[section] ?? 'Marketplace'} />
            <AdminTabs tabs={marketplaceTabs} active={section} label="Marketplace sections" />
            {section === 'settings' && (
                <>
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
                                    form.setData(
                                        'commission_basis_points',
                                        Math.round(Number(e.target.value || 0) * 100),
                                    )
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
                </>
            )}

            {section === 'sellers' && (
                <>
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                        <div className="border-b border-[var(--color-line)] px-6 py-5">
                            <h2 className="font-serif text-2xl tracking-tight">Sellers</h2>
                        </div>
                        <DataGrid
                            id="admin-extensions-marketplace-sellers"
                            rows={sellers}
                            rowId={(seller) => seller.id}
                            pageSize={15}
                            searchText={(seller) =>
                                `${seller.store_name} ${seller.slug} ${seller.owner_email ?? ''} ${seller.email ?? ''} ${seller.status}`
                            }
                            searchPlaceholder="Search sellers..."
                            emptyTitle="No sellers yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'sellers.csv',
                                            sellers.filter((seller) => ids.includes(seller.id)),
                                            [
                                                { label: 'Store', value: (seller) => seller.store_name },
                                                { label: 'Slug', value: (seller) => seller.slug },
                                                {
                                                    label: 'Email',
                                                    value: (seller) => seller.owner_email ?? seller.email ?? '',
                                                },
                                                { label: 'Status', value: (seller) => seller.status },
                                                { label: 'Products', value: (seller) => seller.product_count },
                                                {
                                                    label: 'Balance',
                                                    value: (seller) => (seller.balance_cents / 100).toFixed(2),
                                                },
                                                {
                                                    label: 'Lifetime earned',
                                                    value: (seller) => (seller.lifetime_earned_cents / 100).toFixed(2),
                                                },
                                                {
                                                    label: 'Lifetime paid',
                                                    value: (seller) => (seller.lifetime_paid_cents / 100).toFixed(2),
                                                },
                                                {
                                                    label: 'Commission %',
                                                    value: (seller) =>
                                                        seller.commission_basis_points != null
                                                            ? seller.commission_basis_points / 100
                                                            : '',
                                                },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'seller',
                                    label: 'Seller',
                                    sortValue: (seller) => seller.store_name,
                                    render: (seller) => (
                                        <span>
                                            <span className="font-medium">{seller.store_name}</span>{' '}
                                            <span className="text-[var(--color-muted)]">
                                                /sellers/{seller.slug} · {seller.owner_email ?? seller.email ?? ''}
                                            </span>
                                        </span>
                                    ),
                                },
                                {
                                    key: 'status',
                                    label: 'Status',
                                    sortValue: (seller) => seller.status,
                                    render: (seller) => seller.status,
                                },
                                {
                                    key: 'products',
                                    label: 'Products',
                                    hideOnMobile: true,
                                    sortValue: (seller) => seller.product_count,
                                    render: (seller) => (
                                        <span className="text-[var(--color-muted)]">
                                            {seller.product_count}
                                            {seller.rating_count > 0 &&
                                                ` · ★ ${seller.rating_average.toFixed(1)} (${seller.rating_count})`}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'balance',
                                    label: 'Balance',
                                    hideOnMobile: true,
                                    sortValue: (seller) => seller.balance_cents,
                                    render: (seller) => (
                                        <span className="text-[var(--color-muted)]">
                                            {formatMoney(seller.balance_cents)} · earned{' '}
                                            {formatMoney(seller.lifetime_earned_cents)} · paid{' '}
                                            {formatMoney(seller.lifetime_paid_cents)}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'actions',
                                    label: 'Actions',
                                    align: 'right',
                                    render: (seller) => (
                                        <span className="flex flex-wrap items-center justify-end gap-2">
                                            {seller.status !== 'approved' && (
                                                <button
                                                    className={primaryButtonClass}
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/extensions/marketplace/sellers/${seller.id}`,
                                                            {
                                                                action: 'approve',
                                                            },
                                                        )
                                                    }
                                                >
                                                    Approve
                                                </button>
                                            )}
                                            {seller.status === 'approved' && (
                                                <button
                                                    className={secondaryButtonClass}
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/extensions/marketplace/sellers/${seller.id}`,
                                                            {
                                                                action: 'suspend',
                                                            },
                                                        )
                                                    }
                                                >
                                                    Suspend
                                                </button>
                                            )}
                                            {seller.status !== 'rejected' && (
                                                <button
                                                    className={secondaryButtonClass}
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/extensions/marketplace/sellers/${seller.id}`,
                                                            {
                                                                action: 'reject',
                                                            },
                                                        )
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
                                                        router.post(
                                                            `/admin/extensions/marketplace/sellers/${seller.id}`,
                                                            {
                                                                action: 'commission',
                                                                clear_commission: true,
                                                            },
                                                        )
                                                    }
                                                >
                                                    Clear rate
                                                </button>
                                            )}
                                        </span>
                                    ),
                                },
                            ]}
                        />
                    </div>
                </>
            )}
            {section === 'approvals' && (
                <>
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                        <div className="border-b border-[var(--color-line)] px-6 py-5">
                            <h2 className="font-serif text-2xl tracking-tight">Products awaiting approval</h2>
                        </div>
                        <DataGrid
                            id="admin-extensions-marketplace-pending-products"
                            rows={pendingProducts}
                            rowId={(product) => product.id}
                            pageSize={15}
                            searchText={(product) =>
                                `${product.name} ${product.seller_name ?? ''} ${product.approval_status}`
                            }
                            searchPlaceholder="Search pending products..."
                            emptyTitle="Nothing waiting"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'pending-products.csv',
                                            pendingProducts.filter((product) => ids.includes(product.id)),
                                            [
                                                { label: 'Product', value: (product) => product.name },
                                                { label: 'Seller', value: (product) => product.seller_name ?? 'house' },
                                                {
                                                    label: 'Price',
                                                    value: (product) => (product.price_cents / 100).toFixed(2),
                                                },
                                                { label: 'Stock', value: (product) => product.stock },
                                                {
                                                    label: 'Approval status',
                                                    value: (product) => product.approval_status,
                                                },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'product',
                                    label: 'Product',
                                    sortValue: (product) => product.name,
                                    render: (product) => <span className="font-medium">{product.name}</span>,
                                },
                                {
                                    key: 'seller',
                                    label: 'Seller',
                                    hideOnMobile: true,
                                    sortValue: (product) => product.seller_name ?? '',
                                    render: (product) => (
                                        <span className="text-[var(--color-muted)]">
                                            by {product.seller_name ?? 'house'}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'price',
                                    label: 'Price',
                                    sortValue: (product) => product.price_cents,
                                    render: (product) => formatMoney(product.price_cents),
                                },
                                {
                                    key: 'stock',
                                    label: 'Stock',
                                    hideOnMobile: true,
                                    sortValue: (product) => product.stock,
                                    render: (product) => (
                                        <span className="text-[var(--color-muted)]">{product.stock}</span>
                                    ),
                                },
                                {
                                    key: 'actions',
                                    label: 'Actions',
                                    align: 'right',
                                    render: (product) => (
                                        <span className="flex justify-end gap-2">
                                            <button
                                                className={primaryButtonClass}
                                                onClick={() =>
                                                    router.post(
                                                        `/admin/extensions/marketplace/products/${product.id}`,
                                                        {
                                                            action: 'approve',
                                                        },
                                                    )
                                                }
                                            >
                                                Approve
                                            </button>
                                            <button
                                                className={secondaryButtonClass}
                                                onClick={() =>
                                                    router.post(
                                                        `/admin/extensions/marketplace/products/${product.id}`,
                                                        {
                                                            action: 'reject',
                                                        },
                                                    )
                                                }
                                            >
                                                Reject
                                            </button>
                                        </span>
                                    ),
                                },
                            ]}
                        />
                    </div>
                </>
            )}
            {section === 'settings' && (
                <div className={`${card} mt-6`}>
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
            )}
            {section === 'payouts' && (
                <>
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                        <div className="border-b border-[var(--color-line)] px-6 py-5">
                            <h2 className="font-serif text-2xl tracking-tight">Payouts</h2>
                        </div>
                        <DataGrid
                            id="admin-extensions-marketplace-payouts"
                            rows={payouts}
                            rowId={(payout) => payout.id}
                            pageSize={10}
                            searchText={(payout) =>
                                `${payout.number} ${payout.seller_name ?? ''} ${payout.status} ${payout.method ?? ''} ${payout.reference ?? ''}`
                            }
                            searchPlaceholder="Search payouts..."
                            emptyTitle="No payouts yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'payouts.csv',
                                            payouts.filter((payout) => ids.includes(payout.id)),
                                            [
                                                { label: 'Payout', value: (payout) => payout.number },
                                                { label: 'Seller', value: (payout) => payout.seller_name ?? '' },
                                                {
                                                    label: 'Amount',
                                                    value: (payout) => (payout.amount_cents / 100).toFixed(2),
                                                },
                                                { label: 'Status', value: (payout) => payout.status },
                                                { label: 'Method', value: (payout) => payout.method ?? '' },
                                                { label: 'Reference', value: (payout) => payout.reference ?? '' },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'payout',
                                    label: 'Payout',
                                    sortValue: (payout) => payout.number,
                                    render: (payout) => (
                                        <span>
                                            <span className="font-medium">{payout.number}</span>{' '}
                                            <span className="text-[var(--color-muted)]">
                                                {payout.seller_name ?? ''}
                                            </span>
                                        </span>
                                    ),
                                },
                                {
                                    key: 'amount',
                                    label: 'Amount',
                                    sortValue: (payout) => payout.amount_cents,
                                    render: (payout) => formatMoney(payout.amount_cents),
                                },
                                {
                                    key: 'status',
                                    label: 'Status',
                                    hideOnMobile: true,
                                    sortValue: (payout) => payout.status,
                                    render: (payout) => (
                                        <span className="text-[var(--color-muted)]">
                                            {payout.status}
                                            {payout.method ? ` · ${payout.method}` : ''}
                                            {payout.reference ? ` · ${payout.reference}` : ''}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'actions',
                                    label: 'Actions',
                                    align: 'right',
                                    render: (payout) =>
                                        ['requested', 'approved'].includes(payout.status) ? (
                                            <span className="flex flex-wrap justify-end gap-2">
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
                                                        setReferences((prev) => ({
                                                            ...prev,
                                                            [payout.id]: e.target.value,
                                                        }))
                                                    }
                                                />
                                                <button
                                                    className={primaryButtonClass}
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/extensions/marketplace/payouts/${payout.id}`,
                                                            {
                                                                action: 'pay',
                                                                reference: references[payout.id] ?? '',
                                                            },
                                                        )
                                                    }
                                                >
                                                    Mark paid
                                                </button>
                                                <button
                                                    className={secondaryButtonClass}
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/extensions/marketplace/payouts/${payout.id}`,
                                                            {
                                                                action: 'reject',
                                                            },
                                                        )
                                                    }
                                                >
                                                    Reject
                                                </button>
                                            </span>
                                        ) : null,
                                },
                            ]}
                        />
                    </div>
                    <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                        <div className="border-b border-[var(--color-line)] px-6 py-5">
                            <h2 className="font-serif text-2xl tracking-tight">Commission ledger</h2>
                        </div>
                        <DataGrid
                            id="admin-extensions-marketplace-ledger"
                            rows={ledger}
                            rowId={(row) => row.id}
                            pageSize={15}
                            searchText={(row) => `${row.kind} ${row.seller_id} ${row.order_id ?? ''} ${row.note ?? ''}`}
                            searchPlaceholder="Search ledger..."
                            emptyTitle="No commission rows yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'commission-ledger.csv',
                                            ledger.filter((row) => ids.includes(row.id)),
                                            [
                                                { label: 'Kind', value: (row) => row.kind },
                                                { label: 'Seller', value: (row) => row.seller_id },
                                                { label: 'Order', value: (row) => row.order_id ?? '' },
                                                { label: 'Gross', value: (row) => (row.gross_cents / 100).toFixed(2) },
                                                {
                                                    label: 'Commission',
                                                    value: (row) => (row.commission_cents / 100).toFixed(2),
                                                },
                                                {
                                                    label: 'Amount',
                                                    value: (row) => (row.amount_cents / 100).toFixed(2),
                                                },
                                                {
                                                    label: 'Balance after',
                                                    value: (row) => (row.balance_after / 100).toFixed(2),
                                                },
                                                { label: 'Note', value: (row) => row.note ?? '' },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'kind',
                                    label: 'Kind',
                                    sortValue: (row) => row.kind,
                                    render: (row) => <span className="font-medium capitalize">{row.kind}</span>,
                                },
                                {
                                    key: 'seller',
                                    label: 'Seller',
                                    hideOnMobile: true,
                                    sortValue: (row) => row.seller_id,
                                    render: (row) => (
                                        <span className="text-[var(--color-muted)]">
                                            seller #{row.seller_id}
                                            {row.order_id ? ` · order #${row.order_id}` : ''}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'gross',
                                    label: 'Gross / commission',
                                    hideOnMobile: true,
                                    sortValue: (row) => row.gross_cents,
                                    render: (row) => (
                                        <span className="text-[var(--color-muted)]">
                                            gross {formatMoney(row.gross_cents)} · commission{' '}
                                            {formatMoney(row.commission_cents)}
                                            {row.note ? ` · ${row.note}` : ''}
                                        </span>
                                    ),
                                },
                                {
                                    key: 'amount',
                                    label: 'Amount',
                                    align: 'right',
                                    sortValue: (row) => row.amount_cents,
                                    render: (row) => (
                                        <span
                                            className={
                                                row.amount_cents >= 0 ? 'text-[var(--color-moss)]' : 'text-danger'
                                            }
                                        >
                                            {row.amount_cents >= 0 ? '+' : ''}
                                            {formatMoney(row.amount_cents)}
                                        </span>
                                    ),
                                },
                            ]}
                        />
                    </div>
                </>
            )}
        </AdminLayout>
    );
}
