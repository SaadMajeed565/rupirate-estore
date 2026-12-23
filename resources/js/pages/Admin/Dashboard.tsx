import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowRight, Plus } from 'lucide-react';
import BarChart from '../../components/admin/BarChart';
import StatusBadge from '../../components/admin/StatusBadge';
import { primaryButtonClass, secondaryButtonClass } from '../../components/admin/FormField';
import AdminLayout from '../../layouts/AdminLayout';
import { formatDateShort } from '../../lib/date';
import { formatMoney } from '../../lib/money';
import { orderStatusTone, paymentStatusTone } from '../../lib/status';
import type { Category, Customer, Order, Product, SharedProps } from '../../types';

type Stats = {
    productCount: number;
    categoryCount: number;
    orderCount: number;
    customerCount: number;
    revenueCents: number;
    pendingOrders: number;
    lowStockCount: number;
};

type Props = {
    recentOrders: Order[];
    lowStockProducts: Product[];
    categories: Category[];
    recentCustomers: Customer[];
    stats: Stats;
    salesSeries: [string, number][];
    unreadNotifications: number;
    attention: Record<string, number>;
};

function capitalize(value: string): string {
    return value.charAt(0).toUpperCase() + value.slice(1);
}

function StatCard({
    label,
    value,
    note,
    accent,
}: {
    label: string;
    value: string | number;
    note: string;
    accent?: 'clay' | 'amber' | 'moss';
}) {
    const accentClass =
        accent === 'clay'
            ? 'text-danger'
            : accent === 'amber'
              ? 'text-warning'
              : accent === 'moss'
                ? 'text-[var(--color-moss)]'
                : 'text-[var(--color-ink)]';

    return (
        <div className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
            <p className="text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">{label}</p>
            <p className={`mt-4 font-serif text-4xl tracking-tight ${accentClass}`}>{value}</p>
            <p className="mt-2 text-sm text-[var(--color-muted)]">{note}</p>
        </div>
    );
}

export default function AdminDashboard({
    recentOrders,
    lowStockProducts,
    categories,
    recentCustomers,
    stats,
    salesSeries,
    unreadNotifications,
    attention,
}: Props) {
    const { name, baseCurrency: currency } = usePage<SharedProps>().props;

    return (
        <AdminLayout
            title="Dashboard"
            active="dashboard"
            actions={
                <>
                    <Link href="/admin/products/create" className={secondaryButtonClass}>
                        <span className="inline-flex items-center gap-1.5">
                            <Plus size={15} strokeWidth={1.9} />
                            New product
                        </span>
                    </Link>
                </>
            }
        >
            <Head title="Admin Dashboard" />

            {(() => {
                const queue = [
                    {
                        count: attention.pendingOrders ?? 0,
                        label: 'pending orders',
                        href: '/admin/orders',
                        cta: 'Review orders',
                    },
                    {
                        count: attention.returns ?? 0,
                        label: 'return requests',
                        href: '/admin/orders',
                        cta: 'Review returns',
                    },
                    {
                        count: attention.products ?? 0,
                        label: 'products awaiting approval',
                        href: '/admin/marketplace/approvals',
                        cta: 'Review products',
                    },
                    {
                        count: attention.sellerApplications ?? 0,
                        label: 'seller applications',
                        href: '/admin/marketplace/sellers',
                        cta: 'Review sellers',
                    },
                    {
                        count: attention.payouts ?? 0,
                        label: 'payout requests',
                        href: '/admin/marketplace/payouts',
                        cta: 'Review payouts',
                    },
                    {
                        count: attention.quotes ?? 0,
                        label: 'quote requests',
                        href: '/admin/quotes',
                        cta: 'Answer quotes',
                    },
                    {
                        count: attention.reviews ?? 0,
                        label: 'reviews awaiting moderation',
                        href: '/admin/reviews',
                        cta: 'Moderate reviews',
                    },
                    {
                        count: attention['deletion-requests'] ?? 0,
                        label: 'deletion requests',
                        href: '/admin/customers?tab=deletion-requests',
                        cta: 'Review requests',
                    },
                    {
                        count: attention.inventory ?? 0,
                        label: 'low-stock products',
                        href: '/admin/inventory?tab=stock',
                        cta: 'Check inventory',
                    },
                    {
                        count: unreadNotifications,
                        label: unreadNotifications === 1 ? 'unread notification' : 'unread notifications',
                        href: '/admin',
                        cta: 'Mark all read',
                        action: () => router.post('/admin/notifications/read-all', {}, { preserveScroll: true }),
                    },
                ].filter((item) => item.count > 0);
                if (queue.length === 0) return null;
                return (
                    <section
                        aria-label="Needs attention"
                        className="mb-8 rounded-[2px] border border-danger-line bg-danger-soft p-6"
                    >
                        <p className="text-xs tracking-[0.2em] text-danger uppercase">Needs attention</p>
                        <ul className="mt-4 divide-y divide-danger-line/60">
                            {queue.map((item) => (
                                <li
                                    key={item.label}
                                    className="flex flex-wrap items-center gap-3 py-3 first:pt-0 last:pb-0"
                                >
                                    <span aria-hidden="true" className="h-2 w-2 shrink-0 rounded-full bg-danger" />
                                    <p className="flex-1 text-sm text-[var(--color-ink)]">
                                        <span className="font-medium">{item.count}</span> {item.label}
                                    </p>
                                    {'action' in item && item.action ? (
                                        <button
                                            type="button"
                                            onClick={item.action}
                                            className="text-sm font-medium text-[var(--color-moss)] hover:underline"
                                        >
                                            {item.cta}
                                        </button>
                                    ) : (
                                        <Link
                                            href={item.href}
                                            className="text-sm font-medium text-[var(--color-moss)] hover:underline"
                                        >
                                            {item.cta}
                                        </Link>
                                    )}
                                </li>
                            ))}
                        </ul>
                    </section>
                );
            })()}

            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <StatCard
                    label="Revenue"
                    value={formatMoney(stats.revenueCents, currency)}
                    note="Total value of non-cancelled orders"
                    accent="moss"
                />
                <StatCard
                    label="Pending orders"
                    value={stats.pendingOrders}
                    note="Awaiting fulfilment or confirmation"
                    accent={stats.pendingOrders > 0 ? 'amber' : undefined}
                />
                <StatCard
                    label="Orders"
                    value={stats.orderCount}
                    note={`${stats.customerCount} registered customers`}
                />
                <StatCard
                    label="Low stock"
                    value={stats.lowStockCount}
                    note="Active products with 5 or fewer in stock"
                    accent={stats.lowStockCount > 0 ? 'clay' : 'moss'}
                />
            </div>

            <div className="mt-4 rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <p className="text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">
                            Revenue by day
                        </p>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">Last 14 days, non-cancelled orders</p>
                    </div>
                    <div className="flex gap-2">
                        {unreadNotifications > 0 && (
                            <button
                                type="button"
                                onClick={() =>
                                    router.post('/admin/notifications/read-all', {}, { preserveScroll: true })
                                }
                                className={secondaryButtonClass}
                            >
                                Mark notifications read ({unreadNotifications} unread)
                            </button>
                        )}
                        <Link href="/admin/reports" className={secondaryButtonClass}>
                            All reports
                        </Link>
                    </div>
                </div>
                <div className="mt-5">
                    <BarChart series={salesSeries} formatValue={(value) => formatMoney(value, currency)} />
                </div>
            </div>

            <div className="mt-8 grid gap-6 xl:grid-cols-[1.35fr_0.65fr]">
                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                        <div>
                            <h2 className="font-serif text-2xl tracking-tight">Recent orders</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                The latest checkouts across your store.
                            </p>
                        </div>
                        <Link
                            href="/admin/orders"
                            className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                        >
                            <span className="inline-flex items-center gap-1">
                                All orders <ArrowRight size={13} strokeWidth={1.8} />
                            </span>
                        </Link>
                    </div>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="bg-paper text-[var(--color-muted)]">
                                <tr>
                                    <th className="px-6 py-3 font-medium">Order</th>
                                    <th className="px-4 py-3 font-medium">Customer</th>
                                    <th className="px-4 py-3 font-medium">Total</th>
                                    <th className="px-4 py-3 font-medium">Payment</th>
                                    <th className="px-6 py-3 font-medium">Status</th>
                                </tr>
                            </thead>
                            <tbody>
                                {recentOrders.length === 0 ? (
                                    <tr>
                                        <td
                                            colSpan={5}
                                            className="px-6 py-12 text-center text-sm text-[var(--color-muted)]"
                                        >
                                            No orders yet. Completed checkouts will appear here.
                                        </td>
                                    </tr>
                                ) : (
                                    recentOrders.map((order) => (
                                        <tr key={order.id} className="border-t border-[var(--color-line)]">
                                            <td className="px-6 py-4">
                                                <Link
                                                    href={`/admin/orders/${order.id}`}
                                                    className="font-medium text-[var(--color-ink)] underline underline-offset-4 hover:text-[var(--color-moss)]"
                                                >
                                                    {order.number}
                                                </Link>
                                                <p className="mt-1 text-xs text-[var(--color-muted)]">
                                                    {formatDateShort(order.created_at)}
                                                </p>
                                            </td>
                                            <td className="px-4 py-4">
                                                <p className="text-[var(--color-ink)]">{order.customer_name}</p>
                                                <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                                    {order.customer_email}
                                                </p>
                                            </td>
                                            <td className="px-4 py-4 font-medium">
                                                {formatMoney(order.total_cents, order.currency ?? currency)}
                                            </td>
                                            <td className="px-4 py-4">
                                                <StatusBadge tone={paymentStatusTone(order.payment_status)}>
                                                    {order.payment_status}
                                                </StatusBadge>
                                            </td>
                                            <td className="px-6 py-4">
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

                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                        <div>
                            <h2 className="font-serif text-2xl tracking-tight">Low stock</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">Products that need restocking.</p>
                        </div>
                        <Link
                            href="/admin/products?status=low_stock"
                            className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                        >
                            <span className="inline-flex items-center gap-1">
                                View all <ArrowRight size={13} strokeWidth={1.8} />
                            </span>
                        </Link>
                    </div>
                    <div className="p-5">
                        {lowStockProducts.length === 0 ? (
                            <p className="rounded-[2px] bg-success-soft px-4 py-5 text-sm text-success">
                                Inventory looks healthy. No products are running low.
                            </p>
                        ) : (
                            <div className="space-y-3">
                                {lowStockProducts.map((product) => (
                                    <div
                                        key={product.id}
                                        className="flex items-center gap-3 rounded-[2px] border border-[var(--color-line)] px-4 py-3"
                                    >
                                        <div className="h-10 w-10 shrink-0 overflow-hidden rounded-[2px] bg-sand">
                                            {product.image_url ? (
                                                <img
                                                    src={product.image_url}
                                                    alt={product.name}
                                                    className="h-full w-full object-cover"
                                                />
                                            ) : (
                                                <span className="flex h-full w-full items-center justify-center font-serif text-lg text-[var(--color-muted)]">
                                                    {product.name.charAt(0)}
                                                </span>
                                            )}
                                        </div>
                                        <div className="min-w-0 flex-1">
                                            <Link
                                                href={`/admin/products/${product.slug}/edit`}
                                                className="block truncate text-sm font-medium text-[var(--color-ink)] hover:text-[var(--color-moss)]"
                                            >
                                                {product.name}
                                            </Link>
                                            <p className="mt-0.5 truncate text-xs text-[var(--color-muted)]">
                                                {product.category?.name ?? 'Uncategorized'} ·{' '}
                                                {formatMoney(product.price_cents, currency)}
                                            </p>
                                        </div>
                                        <StatusBadge tone={product.stock <= 0 ? 'clay' : 'amber'}>
                                            {product.stock <= 0 ? 'Out' : `${product.stock} left`}
                                        </StatusBadge>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>
                </section>
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                        <div>
                            <h2 className="font-serif text-2xl tracking-tight">New customers</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">Latest registered accounts.</p>
                        </div>
                        <Link
                            href="/admin/customers"
                            className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                        >
                            <span className="inline-flex items-center gap-1">
                                All customers <ArrowRight size={13} strokeWidth={1.8} />
                            </span>
                        </Link>
                    </div>
                    <div className="p-5">
                        {recentCustomers.length === 0 ? (
                            <p className="text-sm text-[var(--color-muted)]">No registered customers yet.</p>
                        ) : (
                            <div className="space-y-3">
                                {recentCustomers.map((customer) => (
                                    <div
                                        key={customer.id}
                                        className="flex items-center justify-between gap-3 rounded-[2px] border border-[var(--color-line)] px-4 py-3"
                                    >
                                        <div className="min-w-0">
                                            <Link
                                                href={`/admin/customers/${customer.id}`}
                                                className="block truncate text-sm font-medium text-[var(--color-ink)] hover:text-[var(--color-moss)]"
                                            >
                                                {customer.name}
                                            </Link>
                                            <p className="mt-0.5 truncate text-xs text-[var(--color-muted)]">
                                                {customer.email}
                                            </p>
                                        </div>
                                        <div className="flex shrink-0 items-center gap-2">
                                            <StatusBadge tone="slate" dot={false}>
                                                {customer.orders_count ?? 0} orders
                                            </StatusBadge>
                                            <StatusBadge tone={customer.role === 'admin' ? 'moss' : 'slate'}>
                                                {customer.role}
                                            </StatusBadge>
                                        </div>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>
                </section>

                <section className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                        <div>
                            <h2 className="font-serif text-2xl tracking-tight">Categories</h2>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">Collections visible in the store.</p>
                        </div>
                        <Link
                            href="/admin/categories"
                            className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                        >
                            <span className="inline-flex items-center gap-1">
                                Manage <ArrowRight size={13} strokeWidth={1.8} />
                            </span>
                        </Link>
                    </div>
                    <div className="p-5">
                        {categories.length === 0 ? (
                            <p className="text-sm text-[var(--color-muted)]">
                                No categories yet. Create categories to organize products.
                            </p>
                        ) : (
                            <div className="space-y-3">
                                {categories.map((category) => (
                                    <div
                                        key={category.id}
                                        className="flex items-center justify-between gap-3 rounded-[2px] border border-[var(--color-line)] px-4 py-3"
                                    >
                                        <div>
                                            <p className="text-sm font-medium">{category.name}</p>
                                            <p className="mt-0.5 text-xs text-[var(--color-muted)]">/{category.slug}</p>
                                        </div>
                                        <StatusBadge tone={category.is_active ? 'moss' : 'slate'} dot={false}>
                                            {category.products_count ?? 0} products
                                        </StatusBadge>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}
