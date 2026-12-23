import { Head, Link, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import StatusBadge from '../../../components/admin/StatusBadge';
import { FormField, cardClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import { orderStatusTone, paymentStatusTone } from '../../../lib/status';
import type { Customer, CustomerGroup, Order } from '../../../types';

type Props = {
    customer: Customer;
    groups?: CustomerGroup[];
    orders: Order[];
    stats: { orderCount: number; totalSpentCents: number };
};

function initials(name: string): string {
    return name
        .split(' ')
        .map((part) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function capitalize(value: string): string {
    return value.charAt(0).toUpperCase() + value.slice(1);
}

export default function AdminCustomerShow({ customer, groups = [], orders, stats }: Props) {
    const form = useForm({
        role: customer.role,
        customer_group_id: customer.customer_group_id ?? (null as number | null),
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post(`/admin/customers/${customer.id}`, { preserveScroll: true });
    }

    return (
        <AdminLayout
            title={customer.name}
            active="customers"
            actions={
                <Link
                    href="/admin/customers"
                    className="inline-flex items-center rounded-full border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm text-[var(--color-ink)] transition hover:bg-paper"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        All customers
                    </span>
                </Link>
            }
        >
            <Head title={customer.name} />

            <div className="grid gap-6 xl:grid-cols-[0.8fr_1.2fr]">
                <div className="space-y-6">
                    <section className={`${cardClass} p-6`}>
                        <div className="flex items-center gap-4">
                            <span className="flex h-14 w-14 items-center justify-center rounded-full bg-[var(--color-moss)] font-serif text-xl text-white">
                                {initials(customer.name)}
                            </span>
                            <div className="min-w-0">
                                <h2 className="truncate font-serif text-2xl tracking-tight">{customer.name}</h2>
                                <p className="mt-1 truncate text-sm text-[var(--color-muted)]">{customer.email}</p>
                            </div>
                        </div>
                        <dl className="mt-6 space-y-4 border-t border-[var(--color-line)] pt-5 text-sm">
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">Role</dt>
                                <dd className="mt-1.5">
                                    <StatusBadge tone={customer.role === 'admin' ? 'moss' : 'slate'}>
                                        {customer.role}
                                    </StatusBadge>
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">Phone</dt>
                                <dd className="mt-1">{customer.phone || '—'}</dd>
                            </div>
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Joined
                                </dt>
                                <dd className="mt-1">{formatDate(customer.created_at)}</dd>
                            </div>
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Customer ID
                                </dt>
                                <dd className="mt-1">#{customer.id}</dd>
                            </div>
                        </dl>
                    </section>

                    <form onSubmit={submit} className={`${cardClass} p-6`}>
                        <h2 className="font-serif text-xl tracking-tight">Access level</h2>
                        <div className="mt-4 grid gap-4">
                            <FormField label="Role" error={form.errors.role}>
                                <select
                                    value={form.data.role}
                                    onChange={(e) => form.setData('role', e.target.value)}
                                    className={selectClass}
                                >
                                    <option value="customer">Customer</option>
                                    <option value="admin">Admin</option>
                                </select>
                            </FormField>
                            <FormField
                                label="Customer group"
                                hint="Group prices apply to this customer. Default group when unassigned."
                            >
                                <select
                                    value={form.data.customer_group_id ?? ''}
                                    onChange={(e) =>
                                        form.setData(
                                            'customer_group_id',
                                            e.target.value ? Number(e.target.value) : null,
                                        )
                                    }
                                    className={selectClass}
                                >
                                    <option value="">Default group</option>
                                    {groups.map((group) => (
                                        <option key={group.id} value={group.id}>
                                            {group.name}
                                            {group.is_default ? ' (default)' : ''}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                                {form.processing ? 'Saving...' : 'Update customer'}
                            </button>
                        </div>
                    </form>
                </div>

                <div className="space-y-6">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <div className={`${cardClass} p-5`}>
                            <p className="text-xs tracking-[0.16em] text-[var(--color-muted)] uppercase">
                                Orders placed
                            </p>
                            <p className="mt-3 font-serif text-4xl tracking-tight">{stats.orderCount}</p>
                        </div>
                        <div className={`${cardClass} p-5`}>
                            <p className="text-xs tracking-[0.16em] text-[var(--color-muted)] uppercase">
                                Lifetime spend
                            </p>
                            <p className="mt-3 font-serif text-4xl tracking-tight">
                                {formatMoney(stats.totalSpentCents, orders[0]?.currency ?? 'USD')}
                            </p>
                        </div>
                    </div>

                    <section className={cardClass}>
                        <div className="border-b border-[var(--color-line)] px-6 py-5">
                            <h2 className="font-serif text-2xl tracking-tight">Order history</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                Every order placed with {customer.email}.
                            </p>
                        </div>
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="bg-paper text-[var(--color-muted)]">
                                    <tr>
                                        <th className="px-6 py-3 font-medium">Order</th>
                                        <th className="px-4 py-3 font-medium">Total</th>
                                        <th className="px-4 py-3 font-medium">Payment</th>
                                        <th className="px-4 py-3 font-medium">Status</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {orders.length === 0 ? (
                                        <tr>
                                            <td
                                                colSpan={4}
                                                className="px-6 py-12 text-center text-sm text-[var(--color-muted)]"
                                            >
                                                This customer hasn’t placed any orders yet.
                                            </td>
                                        </tr>
                                    ) : (
                                        orders.map((order) => (
                                            <tr key={order.id} className="border-t border-[var(--color-line)]">
                                                <td className="px-6 py-4">
                                                    <Link
                                                        href={`/admin/orders/${order.id}`}
                                                        className="font-medium text-[var(--color-ink)] underline underline-offset-4 hover:text-[var(--color-moss)]"
                                                    >
                                                        {order.number}
                                                    </Link>
                                                    <p className="mt-1 text-xs text-[var(--color-muted)]">
                                                        {formatDate(order.created_at)}
                                                    </p>
                                                </td>
                                                <td className="px-4 py-4 text-[var(--color-muted)]">
                                                    {formatMoney(order.total_cents, order.currency ?? 'USD')}
                                                </td>
                                                <td className="px-4 py-4">
                                                    <StatusBadge tone={paymentStatusTone(order.payment_status)}>
                                                        {order.payment_status}
                                                    </StatusBadge>
                                                </td>
                                                <td className="px-4 py-4">
                                                    <StatusBadge tone={orderStatusTone(order.status)}>
                                                        {capitalize(order.status)}
                                                    </StatusBadge>
                                                </td>
                                            </tr>
                                        ))
                                    )}
                                </tbody>
                            </table>
                        </div>
                    </section>
                </div>
            </div>
        </AdminLayout>
    );
}
