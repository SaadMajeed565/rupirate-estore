import { Head, Link } from '@inertiajs/react';
import AccountLayout from '../../../layouts/AccountLayout';
import { formatMoney } from '../../../lib/money';

type Order = {
    id: number;
    number: string;
    total_cents: number;
    status: string;
    payment_status: string;
    created_at?: string;
};
export default function AccountOrders({
    account,
    orders,
}: {
    account: { name: string; email: string; role: string };
    orders: Order[];
}) {
    return (
        <AccountLayout title="My orders" active="orders">
            <Head title="My orders" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <h2 className="font-serif text-2xl tracking-tight">Order history</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">All orders placed with {account.email}.</p>
                </div>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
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
                                        You haven’t placed any orders yet.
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
                                            <span className="rounded-full bg-[#f3efe8] px-2.5 py-1 text-xs capitalize text-[var(--color-muted)]">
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
        </AccountLayout>
    );
}
