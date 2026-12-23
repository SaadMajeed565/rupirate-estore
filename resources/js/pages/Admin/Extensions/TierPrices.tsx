import { Head, router, useForm } from '@inertiajs/react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { promotionsTabs } from '../../../components/admin/hubs';
import { formatMoney } from '../../../lib/money';

type ProductOption = { id: number; name: string; price_cents: number };
type Tier = {
    id: number;
    product_name?: string | null;
    group_name?: string | null;
    company_name?: string | null;
    min_quantity: number;
    price_cents?: number | null;
    percent_basis_points?: number | null;
    is_active: boolean;
};
type Named = { id: number; name: string };

export default function AdminTierPrices({
    products,
    tiers,
    groups,
    companies,
}: {
    products: ProductOption[];
    tiers: Tier[];
    groups: Named[];
    companies: Named[];
}) {
    const form = useForm({
        product_id: products[0]?.id ?? 0,
        min_quantity: 10,
        mode: 'percent',
        price: '',
        percent_off: '10',
        customer_group_id: null as number | null,
        company_id: null as number | null,
    });

    return (
        <AdminLayout title="Promotions & pricing" active="promotions">
            <AdminTabs tabs={promotionsTabs} active="tier-prices" label="Promotions & pricing" />
            <Head title="Admin Tier Prices" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Add a quantity tier</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Tiers apply after group pricing and before catalog rules, when the cart quantity reaches the
                    minimum. Scope a tier to a customer group, a company, both, or everyone.
                </p>
                <form
                    className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        router.post(
                            '/admin/extensions/tier-prices',
                            {
                                product_id: form.data.product_id,
                                min_quantity: form.data.min_quantity,
                                price_cents:
                                    form.data.mode === 'fixed' && form.data.price
                                        ? Math.round(Number(form.data.price) * 100)
                                        : null,
                                percent_off:
                                    form.data.mode === 'percent' && form.data.percent_off
                                        ? Number(form.data.percent_off)
                                        : null,
                                customer_group_id: form.data.customer_group_id,
                                company_id: form.data.company_id,
                            },
                            { preserveScroll: true },
                        );
                    }}
                >
                    <label className="text-xs text-[var(--color-muted)]">
                        Product
                        <select
                            value={form.data.product_id}
                            onChange={(e) => form.setData('product_id', Number(e.target.value))}
                            className={selectClass}
                        >
                            {products.map((product) => (
                                <option key={product.id} value={product.id}>
                                    {product.name} ({formatMoney(product.price_cents)})
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Minimum quantity
                        <input
                            type="number"
                            min={1}
                            value={form.data.min_quantity}
                            onChange={(e) => form.setData('min_quantity', Number(e.target.value))}
                            className={inputClass}
                        />
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Pricing
                        <select
                            value={form.data.mode}
                            onChange={(e) => form.setData('mode', e.target.value)}
                            className={selectClass}
                        >
                            <option value="percent">Percent off</option>
                            <option value="fixed">Fixed unit price</option>
                        </select>
                    </label>
                    {form.data.mode === 'percent' ? (
                        <label className="text-xs text-[var(--color-muted)]">
                            Percent off
                            <input
                                type="number"
                                min={0}
                                max={100}
                                value={form.data.percent_off}
                                onChange={(e) => form.setData('percent_off', e.target.value)}
                                className={inputClass}
                            />
                        </label>
                    ) : (
                        <label className="text-xs text-[var(--color-muted)]">
                            Unit price
                            <input
                                type="number"
                                min={0}
                                step="0.01"
                                value={form.data.price}
                                onChange={(e) => form.setData('price', e.target.value)}
                                className={inputClass}
                            />
                        </label>
                    )}
                    <label className="text-xs text-[var(--color-muted)]">
                        Customer group (optional)
                        <select
                            value={form.data.customer_group_id ?? ''}
                            onChange={(e) =>
                                form.setData('customer_group_id', e.target.value ? Number(e.target.value) : null)
                            }
                            className={selectClass}
                        >
                            <option value="">All groups</option>
                            {groups.map((group) => (
                                <option key={group.id} value={group.id}>
                                    {group.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Company (optional)
                        <select
                            value={form.data.company_id ?? ''}
                            onChange={(e) => form.setData('company_id', e.target.value ? Number(e.target.value) : null)}
                            className={selectClass}
                        >
                            <option value="">All companies</option>
                            {companies.map((company) => (
                                <option key={company.id} value={company.id}>
                                    {company.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <button type="submit" className={`${primaryButtonClass} col-span-2 lg:col-span-3`}>
                        Add tier price
                    </button>
                </form>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">All tiers</h2>
                </div>
                <DataGrid
                    id="admin-extensions-tier-prices"
                    rows={tiers}
                    rowId={(tier) => tier.id}
                    pageSize={15}
                    searchText={(tier) =>
                        `${tier.product_name ?? ''} ${tier.group_name ?? ''} ${tier.company_name ?? ''}`
                    }
                    searchPlaceholder="Search tier prices..."
                    emptyTitle="No tier prices yet"
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'tier-prices.csv',
                                    tiers.filter((tier) => ids.includes(tier.id)),
                                    [
                                        { label: 'Product', value: (tier) => tier.product_name ?? '' },
                                        { label: 'Min quantity', value: (tier) => tier.min_quantity },
                                        {
                                            label: 'Price',
                                            value: (tier) =>
                                                tier.price_cents != null ? (tier.price_cents / 100).toFixed(2) : '',
                                        },
                                        {
                                            label: 'Percent off',
                                            value: (tier) =>
                                                tier.percent_basis_points != null
                                                    ? tier.percent_basis_points / 100
                                                    : '',
                                        },
                                        { label: 'Group', value: (tier) => tier.group_name ?? '' },
                                        { label: 'Company', value: (tier) => tier.company_name ?? '' },
                                        { label: 'Active', value: (tier) => (tier.is_active ? 'yes' : 'no') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'product',
                            label: 'Product',
                            sortValue: (tier) => tier.product_name ?? '',
                            render: (tier) => <span className="font-medium">{tier.product_name}</span>,
                        },
                        {
                            key: 'min',
                            label: 'Minimum',
                            sortValue: (tier) => tier.min_quantity,
                            render: (tier) => `${tier.min_quantity}+ units`,
                        },
                        {
                            key: 'price',
                            label: 'Tier price',
                            sortValue: (tier) => tier.price_cents ?? tier.percent_basis_points ?? 0,
                            render: (tier) =>
                                tier.price_cents != null
                                    ? formatMoney(tier.price_cents)
                                    : `${(tier.percent_basis_points ?? 0) / 100}% off`,
                        },
                        {
                            key: 'scope',
                            label: 'Scope',
                            hideOnMobile: true,
                            sortValue: (tier) => tier.group_name ?? tier.company_name ?? '',
                            render: (tier) => (
                                <span className="text-[var(--color-muted)]">
                                    {[tier.group_name ? `group ${tier.group_name}` : null, tier.company_name ?? null]
                                        .filter(Boolean)
                                        .join(' · ') || 'everyone'}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (tier) => (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.delete(`/admin/extensions/tier-prices/${tier.id}`, {
                                            preserveScroll: true,
                                        })
                                    }
                                    className="text-[var(--color-clay)] underline underline-offset-4"
                                >
                                    Remove
                                </button>
                            ),
                        },
                    ]}
                />
            </div>
        </AdminLayout>
    );
}
