import { Head, Link } from '@inertiajs/react';
import AccountLayout from '../../layouts/AccountLayout';
import { formatDateShort } from '../../lib/date';
import { formatMoney } from '../../lib/money';

type Order = {
    id: number;
    number: string;
    total_cents: number;
    status: string;
    payment_status: string;
    created_at?: string;
};
type AttentionCard = { kind: string; title: string; detail: string; date?: string | null; href: string; cta: string };
type Props = {
    account: { name: string; email: string; role: string };
    orders: Order[];
    stats: { orderCount: number };
    attention?: AttentionCard[];
};

export default function AccountDashboard({ account, orders, stats, attention = [] }: Props) {
    const firstName = account.name.split(' ')[0] || account.name;
    return (
        <AccountLayout title={`Hello, ${firstName}`} active="dashboard">
            <Head title="My account" />
            {attention.length > 0 && (
                <section aria-label="Needs your attention" className="mb-8">
                    <h2 className="text-xs font-medium tracking-[0.18em] text-[var(--color-muted)] uppercase">
                        Needs your attention
                    </h2>
                    <div className="mt-3 grid gap-4 md:grid-cols-2">
                        {attention.map((card) => (
                            <div
                                key={card.kind}
                                className="rounded-[2px] border border-[var(--color-line)] bg-surface p-5"
                            >
                                <p className="flex items-center gap-2 font-medium text-[var(--color-ink)]">
                                    <span
                                        aria-hidden="true"
                                        className="inline-block h-2 w-2 shrink-0 rounded-full bg-[var(--color-clay)]"
                                    />
                                    {card.title}
                                </p>
                                <p className="mt-2 text-sm text-[var(--color-muted)]">
                                    {card.detail}
                                    {card.date ? ` (${formatDateShort(card.date)})` : ''}
                                </p>
                                <Link
                                    href={card.href}
                                    className="mt-3 inline-block text-sm font-medium text-[var(--color-moss)] underline underline-offset-4"
                                >
                                    {card.cta}
                                </Link>
                            </div>
                        ))}
                    </div>
                </section>
            )}
            <div className="grid gap-6 md:grid-cols-3">
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                    <p className="text-xs tracking-[0.18em] text-[var(--color-muted)] uppercase">Total orders</p>
                    <p className="mt-3 font-serif text-4xl tracking-tight">{stats.orderCount}</p>
                </div>
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                    <p className="text-xs tracking-[0.18em] text-[var(--color-muted)] uppercase">Profile</p>
                    <p className="mt-3 text-lg font-medium">{account.name}</p>
                    <p className="mt-1 text-sm text-[var(--color-muted)] capitalize">{account.role} account</p>
                    <Link
                        href="/account/settings?tab=profile"
                        className="mt-4 inline-block text-sm font-medium text-[var(--color-moss)] underline underline-offset-4"
                    >
                        View profile
                    </Link>
                </div>
                <div className="rounded-[2px] border border-[var(--color-line)] bg-surface p-6">
                    <p className="text-xs tracking-[0.18em] text-[var(--color-muted)] uppercase">Quick action</p>
                    <Link
                        href="/products"
                        className="mt-4 inline-flex rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                    >
                        Continue shopping
                    </Link>
                </div>
            </div>

            <div className="mt-8 rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                    <div>
                        <h2 className="font-serif text-2xl tracking-tight">Recent orders</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">Your latest purchases.</p>
                    </div>
                    <Link
                        href="/account/orders"
                        className="text-sm font-medium text-[var(--color-moss)] underline underline-offset-4"
                    >
                        View all
                    </Link>
                </div>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-paper text-[var(--color-muted)]">
                            <tr>
                                <th className="px-6 py-3 font-medium">Order</th>
                                <th className="px-6 py-3 font-medium">Total</th>
                                <th className="px-6 py-3 font-medium">Payment</th>
                                <th className="px-6 py-3 font-medium">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {orders.length === 0 ? (
                                <tr>
                                    <td colSpan={4} className="px-6 py-12 text-center text-[var(--color-muted)]">
                                        No orders yet.
                                    </td>
                                </tr>
                            ) : (
                                orders.map((o) => (
                                    <tr key={o.id} className="border-t border-[var(--color-line)]">
                                        <td className="px-6 py-4 font-medium text-[var(--color-ink)]">
                                            <Link
                                                href={`/account/orders/${o.id}`}
                                                className="underline underline-offset-4 hover:text-[var(--color-moss)]"
                                            >
                                                {o.number}
                                            </Link>
                                        </td>
                                        <td className="px-6 py-4 text-[var(--color-muted)]">
                                            {formatMoney(o.total_cents)}
                                        </td>
                                        <td className="px-6 py-4 capitalize text-[var(--color-muted)]">
                                            {o.payment_status}
                                        </td>
                                        <td className="px-6 py-4">
                                            <span className="rounded-full bg-sand px-2.5 py-1 text-xs capitalize text-[var(--color-muted)]">
                                                {o.status}
                                            </span>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
            </div>

            {account.role === 'admin' && (
                <div className="mt-6 rounded-[2px] border border-success-line bg-success-soft p-6">
                    <p className="text-xs tracking-[0.18em] text-[var(--color-moss)] uppercase">Admin access</p>
                    <div className="mt-2 flex items-center justify-between gap-4">
                        <p className="text-sm text-[var(--color-muted)]">
                            You can manage the store from the admin panel.
                        </p>
                        <Link
                            href="/admin"
                            className="rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                        >
                            Open admin
                        </Link>
                    </div>
                </div>
            )}
        </AccountLayout>
    );
}
