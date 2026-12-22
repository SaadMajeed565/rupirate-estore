import { Head, router, useForm } from '@inertiajs/react';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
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
        <AdminLayout title="Tier prices" active="extensions-tier-prices">
            <Head title="Admin Tier Prices" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Add a quantity tier</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Tiers apply after group pricing and before catalog rules, when the cart quantity reaches the
                    minimum. Scope a tier to a customer group, a company, both, or everyone.
                </p>
                <form
                    className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        router.post('/admin/extensions/tier-prices', {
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
                        }, { preserveScroll: true });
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
                            onChange={(e) =>
                                form.setData('company_id', e.target.value ? Number(e.target.value) : null)
                            }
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

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">All tiers</h2>
                </div>
                <ul>
                    {tiers.map((tier) => (
                        <li
                            key={tier.id}
                            className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0"
                        >
                            <span>
                                <span className="font-medium">{tier.product_name}</span>
                                <span className="text-[var(--color-muted)]">
                                    {' '}
                                    · {tier.min_quantity}+ units ·{' '}
                                    {tier.price_cents != null
                                        ? formatMoney(tier.price_cents)
                                        : `${(tier.percent_basis_points ?? 0) / 100}% off`}
                                    {tier.group_name ? ` · group ${tier.group_name}` : ''}
                                    {tier.company_name ? ` · ${tier.company_name}` : ''}
                                    {!tier.group_name && !tier.company_name ? ' · everyone' : ''}
                                </span>
                            </span>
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
                        </li>
                    ))}
                    {tiers.length === 0 && (
                        <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No tier prices yet.</li>
                    )}
                </ul>
            </div>
        </AdminLayout>
    );
}
