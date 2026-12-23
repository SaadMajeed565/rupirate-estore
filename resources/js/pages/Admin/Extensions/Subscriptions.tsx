import { Head, router, useForm } from '@inertiajs/react';
import { formatDateShort } from '../../../lib/date';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { subscriptionsTabs } from '../../../components/admin/hubs';
import { formatMoney } from '../../../lib/money';

type ProductOption = { id: number; name: string };
type Plan = {
    id: number;
    product_id: number;
    name: string;
    interval_unit: string;
    interval_count: number;
    trial_days: number;
    discount_basis_points: number;
    is_active: boolean;
};
type Subscription = {
    id: number;
    product_name: string;
    plan_name?: string | null;
    customer_name: string;
    customer_email: string;
    status: string;
    quantity: number;
    unit_price_cents: number;
    currency: string;
    payment_method_code?: string | null;
    next_billing_at?: string | null;
    failed_attempts: number;
    skip_next: boolean;
    last_order_id?: number | null;
};

export default function AdminSubscriptions({
    tab,
    products,
    plans,
    subscriptions,
    intervals,
}: {
    tab: string;
    products: ProductOption[];
    plans: Plan[];
    subscriptions: Subscription[];
    intervals: string[];
}) {
    const form = useForm({
        product_id: products[0]?.id ?? 0,
        name: '',
        interval_unit: 'month',
        interval_count: 1,
        trial_days: 0,
        discount_percent: 0,
    });
    const productName = (id: number) => products.find((p) => p.id === id)?.name ?? `#${id}`;

    return (
        <AdminLayout title="Subscriptions" active="subscriptions">
            <Head title="Admin Subscriptions" />
            <AdminTabs tabs={subscriptionsTabs} active={tab} label="Subscriptions sections" />
            {tab === 'plans' && (
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Subscription plans</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            Plans appear as purchase options on the product page. Renewals create orders on schedule.
                        </p>
                        <form
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
                            onSubmit={(e) => {
                                e.preventDefault();
                                form.post('/admin/extensions/plans', { preserveScroll: true });
                            }}
                        >
                            <select
                                value={form.data.product_id}
                                onChange={(e) => form.setData('product_id', Number(e.target.value))}
                                className={selectClass}
                            >
                                {products.map((p) => (
                                    <option key={p.id} value={p.id}>
                                        {p.name}
                                    </option>
                                ))}
                            </select>
                            <input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                placeholder="Plan name"
                                className={inputClass}
                            />
                            <select
                                value={form.data.interval_unit}
                                onChange={(e) => form.setData('interval_unit', e.target.value)}
                                className={selectClass}
                            >
                                {intervals.map((interval) => (
                                    <option key={interval} value={interval}>
                                        {interval}
                                    </option>
                                ))}
                            </select>
                            <label className="text-xs text-[var(--color-muted)]">
                                Every N intervals
                                <input
                                    type="number"
                                    min={1}
                                    value={form.data.interval_count}
                                    onChange={(e) => form.setData('interval_count', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </label>
                            <label className="text-xs text-[var(--color-muted)]">
                                Trial days
                                <input
                                    type="number"
                                    min={0}
                                    value={form.data.trial_days}
                                    onChange={(e) => form.setData('trial_days', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </label>
                            <label className="text-xs text-[var(--color-muted)]">
                                Discount %
                                <input
                                    type="number"
                                    min={0}
                                    max={100}
                                    value={form.data.discount_percent}
                                    onChange={(e) => form.setData('discount_percent', Number(e.target.value))}
                                    className={inputClass}
                                />
                            </label>
                            <button type="submit" className={`${primaryButtonClass} sm:col-span-2 lg:col-span-3`}>
                                Add plan
                            </button>
                        </form>
                    </div>
                    <DataGrid
                        id="admin-extensions-subscription-plans"
                        rows={plans}
                        rowId={(plan) => plan.id}
                        pageSize={15}
                        searchText={(plan) => `${productName(plan.product_id)} ${plan.name} ${plan.interval_unit}`}
                        searchPlaceholder="Search plans..."
                        emptyTitle="No plans yet"
                        massActions={[
                            {
                                value: 'export',
                                label: 'Export selected CSV',
                                run: (ids) =>
                                    exportSelectionCsv(
                                        'subscription-plans.csv',
                                        plans.filter((plan) => ids.includes(plan.id)),
                                        [
                                            { label: 'Product', value: (plan) => productName(plan.product_id) },
                                            { label: 'Plan', value: (plan) => plan.name },
                                            {
                                                label: 'Interval',
                                                value: (plan) => `every ${plan.interval_count} ${plan.interval_unit}`,
                                            },
                                            { label: 'Trial days', value: (plan) => plan.trial_days },
                                            { label: 'Discount %', value: (plan) => plan.discount_basis_points / 100 },
                                            { label: 'Active', value: (plan) => (plan.is_active ? 'yes' : 'no') },
                                        ],
                                    ),
                            },
                        ]}
                        columns={[
                            {
                                key: 'product',
                                label: 'Product',
                                sortValue: (plan) => productName(plan.product_id),
                                render: (plan) => productName(plan.product_id),
                            },
                            { key: 'plan', label: 'Plan', sortValue: (plan) => plan.name, render: (plan) => plan.name },
                            {
                                key: 'interval',
                                label: 'Interval',
                                sortValue: (plan) => `${plan.interval_unit} ${plan.interval_count}`,
                                render: (plan) =>
                                    `every ${plan.interval_count > 1 ? `${plan.interval_count} ` : ''}${plan.interval_unit}`,
                            },
                            {
                                key: 'terms',
                                label: 'Terms',
                                hideOnMobile: true,
                                sortValue: (plan) => plan.trial_days,
                                render: (plan) => (
                                    <span className="text-[var(--color-muted)]">
                                        {[
                                            plan.trial_days > 0 ? `${plan.trial_days}-day trial` : null,
                                            plan.discount_basis_points > 0
                                                ? `${plan.discount_basis_points / 100}% off`
                                                : null,
                                        ]
                                            .filter(Boolean)
                                            .join(' · ') || '—'}
                                    </span>
                                ),
                            },
                            {
                                key: 'status',
                                label: 'Status',
                                hideOnMobile: true,
                                sortValue: (plan) => (plan.is_active ? 'active' : 'inactive'),
                                render: (plan) => (
                                    <span className="text-[var(--color-muted)]">
                                        {plan.is_active ? 'Active' : 'Inactive'}
                                    </span>
                                ),
                            },
                            {
                                key: 'actions',
                                label: 'Actions',
                                align: 'right',
                                render: (plan) =>
                                    plan.is_active ? (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.delete(`/admin/extensions/plans/${plan.id}`, {
                                                    preserveScroll: true,
                                                })
                                            }
                                            className="text-[var(--color-clay)]"
                                        >
                                            Deactivate
                                        </button>
                                    ) : null,
                            },
                        ]}
                    />
                </div>
            )}
            {tab === 'subscribers' && (
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Customer subscriptions</h2>
                    </div>
                    <DataGrid
                        id="admin-extensions-subscriptions"
                        rows={subscriptions}
                        rowId={(subscription) => subscription.id}
                        pageSize={15}
                        searchText={(sub) =>
                            `${sub.product_name} ${sub.plan_name ?? ''} ${sub.customer_name} ${sub.customer_email} ${sub.status}`
                        }
                        searchPlaceholder="Search subscriptions..."
                        emptyTitle="No subscriptions yet"
                        massActions={[
                            {
                                value: 'export',
                                label: 'Export selected CSV',
                                run: (ids) =>
                                    exportSelectionCsv(
                                        'subscriptions.csv',
                                        subscriptions.filter((sub) => ids.includes(sub.id)),
                                        [
                                            { label: 'Product', value: (sub) => sub.product_name },
                                            { label: 'Plan', value: (sub) => sub.plan_name ?? '' },
                                            { label: 'Customer', value: (sub) => sub.customer_name },
                                            { label: 'Email', value: (sub) => sub.customer_email },
                                            {
                                                label: 'Amount',
                                                value: (sub) =>
                                                    ((sub.unit_price_cents * sub.quantity) / 100).toFixed(2),
                                            },
                                            { label: 'Currency', value: (sub) => sub.currency },
                                            { label: 'Status', value: (sub) => sub.status },
                                            { label: 'Next billing', value: (sub) => sub.next_billing_at ?? '' },
                                            { label: 'Failed attempts', value: (sub) => sub.failed_attempts },
                                        ],
                                    ),
                            },
                        ]}
                        columns={[
                            {
                                key: 'product',
                                label: 'Product',
                                sortValue: (sub) => sub.product_name,
                                render: (sub) => sub.product_name,
                            },
                            {
                                key: 'plan',
                                label: 'Plan',
                                hideOnMobile: true,
                                sortValue: (sub) => sub.plan_name ?? '',
                                render: (sub) => (
                                    <span className="text-[var(--color-muted)]">{sub.plan_name ?? '—'}</span>
                                ),
                            },
                            {
                                key: 'customer',
                                label: 'Customer',
                                hideOnMobile: true,
                                sortValue: (sub) => sub.customer_name,
                                render: (sub) => (
                                    <span>
                                        {sub.customer_name}{' '}
                                        <span className="text-[var(--color-muted)]">({sub.customer_email})</span>
                                    </span>
                                ),
                            },
                            {
                                key: 'amount',
                                label: 'Amount',
                                sortValue: (sub) => sub.unit_price_cents * sub.quantity,
                                render: (sub) => formatMoney(sub.unit_price_cents * sub.quantity, sub.currency),
                            },
                            {
                                key: 'status',
                                label: 'Status',
                                sortValue: (sub) => sub.status,
                                render: (sub) => sub.status,
                            },
                            {
                                key: 'next',
                                label: 'Next billing',
                                hideOnMobile: true,
                                sortValue: (sub) => sub.next_billing_at ?? '',
                                render: (sub) => (
                                    <span className="text-[var(--color-muted)]">
                                        {formatDateShort(sub.next_billing_at)}
                                        {sub.failed_attempts > 0 ? ` · ${sub.failed_attempts} failed attempt(s)` : ''}
                                        {sub.skip_next ? ' · skipping next' : ''}
                                    </span>
                                ),
                            },
                            {
                                key: 'actions',
                                label: 'Actions',
                                align: 'right',
                                render: (subscription) =>
                                    subscription.status !== 'cancelled' ? (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(
                                                    `/admin/extensions/subscriptions/${subscription.id}`,
                                                    { status: 'cancelled' },
                                                    { preserveScroll: true },
                                                )
                                            }
                                            className="text-[var(--color-clay)]"
                                        >
                                            Cancel
                                        </button>
                                    ) : null,
                            },
                        ]}
                    />
                </div>
            )}
        </AdminLayout>
    );
}
