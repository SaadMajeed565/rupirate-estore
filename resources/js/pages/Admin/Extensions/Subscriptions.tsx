import { Head, router, useForm } from '@inertiajs/react';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';

type ProductOption = { id: number; name: string };
type Plan = { id: number; product_id: number; name: string; interval_unit: string; interval_count: number; trial_days: number; discount_basis_points: number; is_active: boolean };
type Subscription = { id: number; product_name: string; plan_name?: string | null; customer_name: string; customer_email: string; status: string; quantity: number; unit_price_cents: number; currency: string; payment_method_code?: string | null; next_billing_at?: string | null; failed_attempts: number; skip_next: boolean; last_order_id?: number | null };

export default function AdminSubscriptions({ products, plans, subscriptions, intervals }: { products: ProductOption[]; plans: Plan[]; subscriptions: Subscription[]; intervals: string[] }) {
    const form = useForm({ product_id: products[0]?.id ?? 0, name: '', interval_unit: 'month', interval_count: 1, trial_days: 0, discount_percent: 0 });
    const productName = (id: number) => products.find((p) => p.id === id)?.name ?? `#${id}`;

    return (
        <AdminLayout title="Subscriptions" active="extensions-subscriptions">
            <Head title="Admin Subscriptions" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Subscription plans</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">Plans appear as purchase options on the product page. Renewals create orders on schedule.</p>
                <form
                    className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post('/admin/extensions/plans', { preserveScroll: true });
                    }}
                >
                    <select value={form.data.product_id} onChange={(e) => form.setData('product_id', Number(e.target.value))} className={selectClass}>
                        {products.map((p) => (
                            <option key={p.id} value={p.id}>{p.name}</option>
                        ))}
                    </select>
                    <input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} placeholder="Plan name" className={inputClass} />
                    <select value={form.data.interval_unit} onChange={(e) => form.setData('interval_unit', e.target.value)} className={selectClass}>
                        {intervals.map((interval) => (
                            <option key={interval} value={interval}>{interval}</option>
                        ))}
                    </select>
                    <label className="text-xs text-[var(--color-muted)]">
                        Every N intervals
                        <input type="number" min={1} value={form.data.interval_count} onChange={(e) => form.setData('interval_count', Number(e.target.value))} className={inputClass} />
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Trial days
                        <input type="number" min={0} value={form.data.trial_days} onChange={(e) => form.setData('trial_days', Number(e.target.value))} className={inputClass} />
                    </label>
                    <label className="text-xs text-[var(--color-muted)]">
                        Discount %
                        <input type="number" min={0} max={100} value={form.data.discount_percent} onChange={(e) => form.setData('discount_percent', Number(e.target.value))} className={inputClass} />
                    </label>
                    <button type="submit" className={`${primaryButtonClass} col-span-2 lg:col-span-3`}>
                        Add plan
                    </button>
                </form>
                <ul className="mt-4">
                    {plans.map((plan) => (
                        <li key={plan.id} className="flex items-center justify-between gap-3 border-t border-[var(--color-line)] py-3 text-sm">
                            <span>
                                {productName(plan.product_id)} · {plan.name} · every {plan.interval_count > 1 ? `${plan.interval_count} ` : ''}{plan.interval_unit}
                                {plan.trial_days > 0 ? ` · ${plan.trial_days}-day trial` : ''}
                                {plan.discount_basis_points > 0 ? ` · ${plan.discount_basis_points / 100}% off` : ''}
                                {plan.is_active ? '' : ' · inactive'}
                            </span>
                            {plan.is_active && (
                                <button type="button" onClick={() => router.delete(`/admin/extensions/plans/${plan.id}`, { preserveScroll: true })} className="text-[var(--color-clay)]">
                                    Deactivate
                                </button>
                            )}
                        </li>
                    ))}
                </ul>
            </div>

            <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Customer subscriptions</h2>
                </div>
                <ul>
                    {subscriptions.map((subscription) => (
                        <li key={subscription.id} className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0">
                            <span>
                                {subscription.product_name} · {subscription.plan_name} · {subscription.customer_name} ({subscription.customer_email}) ·{' '}
                                {formatMoney(subscription.unit_price_cents * subscription.quantity, subscription.currency)} · {subscription.status}
                                {subscription.next_billing_at ? ` · next ${new Date(subscription.next_billing_at).toLocaleDateString()}` : ''}
                                {subscription.failed_attempts > 0 ? ` · ${subscription.failed_attempts} failed attempt(s)` : ''}
                                {subscription.skip_next ? ' · skipping next' : ''}
                            </span>
                            {subscription.status !== 'cancelled' && (
                                <button type="button" onClick={() => router.post(`/admin/extensions/subscriptions/${subscription.id}`, { status: 'cancelled' }, { preserveScroll: true })} className="text-[var(--color-clay)]">
                                    Cancel
                                </button>
                            )}
                        </li>
                    ))}
                    {subscriptions.length === 0 && <li className="px-6 py-8 text-sm text-[var(--color-muted)]">No subscriptions yet.</li>}
                </ul>
            </div>
        </AdminLayout>
    );
}
