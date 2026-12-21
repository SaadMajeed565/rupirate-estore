import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import AccountLayout from '../../../layouts/AccountLayout';
import { formatMoney } from '../../../lib/money';

type Order = {
    id: number;
    number: string;
    status: string;
    payment_status: string;
    subtotal_cents: number;
    shipping_cents: number;
    total_cents: number;
    shipping_address?: string | null;
    created_at?: string;
};
type Item = { id: number; product_name: string; quantity: number; unit_price_cents: number; line_total_cents: number };
export default function AccountOrderShow({ order, items }: { order: Order; items: Item[] }) {
    return (
        <AccountLayout title={`Order ${order.number}`} active="orders">
            <Head title={`Order ${order.number}`} />
            <div className="mb-4">
                <Link
                    href="/account/orders"
                    className="text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        Back to orders
                    </span>
                </Link>
            </div>
            <div className="grid gap-6 xl:grid-cols-[1.1fr_0.9fr]">
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Items</h2>
                    </div>
                    <div className="divide-y divide-[var(--color-line)]">
                        {items.map((item) => (
                            <div key={item.id} className="flex items-center justify-between px-6 py-4 text-sm">
                                <div>
                                    <p className="font-medium">{item.product_name}</p>
                                    <p className="mt-1 text-[var(--color-muted)]">
                                        Qty {item.quantity} × {formatMoney(item.unit_price_cents)}
                                    </p>
                                </div>
                                <p>{formatMoney(item.line_total_cents)}</p>
                            </div>
                        ))}
                    </div>
                    <div className="space-y-3 border-t border-[var(--color-line)] px-6 py-5 text-sm">
                        <div className="flex justify-between">
                            <span className="text-[var(--color-muted)]">Subtotal</span>
                            <span>{formatMoney(order.subtotal_cents)}</span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-[var(--color-muted)]">Shipping</span>
                            <span>{formatMoney(order.shipping_cents)}</span>
                        </div>
                        <div className="flex justify-between border-t border-[var(--color-line)] pt-3 font-medium">
                            <span>Total</span>
                            <span>{formatMoney(order.total_cents)}</span>
                        </div>
                    </div>
                </div>
                <div className="space-y-6">
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                        <h2 className="font-serif text-2xl tracking-tight">Order status</h2>
                        <div className="mt-4 space-y-3 text-sm">
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Order</span>
                                <span className="capitalize">{order.status}</span>
                            </div>
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Payment</span>
                                <span className="capitalize">{order.payment_status}</span>
                            </div>
                        </div>
                    </div>
                    <div className="rounded-[2px] border border-[var(--color-line)] bg-white p-6">
                        <h2 className="font-serif text-2xl tracking-tight">Shipping address</h2>
                        <p className="mt-4 whitespace-pre-line text-sm leading-7 text-[var(--color-muted)]">
                            {order.shipping_address || 'No address provided.'}
                        </p>
                    </div>
                </div>
            </div>
        </AccountLayout>
    );
}
