import { Head, Link, router, useForm } from '@inertiajs/react';
import { Minus, Plus, Trash2 } from 'lucide-react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';

type Item = {
    id: number;
    product_id: number;
    slug?: string | null;
    name: string;
    quantity: number;
    unit_price_cents: number;
    line_total_cents: number;
    image_url?: string | null;
};

type Props = {
    items: Item[];
    subtotalCents: number;
    discountCents?: number;
    shippingCents?: number;
    totalCents?: number;
    couponCode?: string;
    currency?: string;
    freeShippingOverCents?: number;
};

export default function CartIndex({
    items,
    subtotalCents,
    discountCents = 0,
    shippingCents = 0,
    totalCents,
    couponCode = '',
    currency = 'USD',
    freeShippingOverCents = 7500,
}: Props) {
    const couponForm = useForm({ code: couponCode || '' });
    function updateQty(id: number, quantity: number) {
        router.patch(`/cart/${id}`, { quantity }, { preserveScroll: true });
    }
    function applyCoupon(e: React.FormEvent) {
        e.preventDefault();
        couponForm.post('/cart/coupon', { preserveScroll: true });
    }
    const total = totalCents ?? subtotalCents - discountCents + shippingCents;

    return (
        <StoreLayout>
            <Head title="Cart" />
            <div className="mx-auto max-w-7xl px-5 py-12 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">Your bag</p>
                <h1 className="mt-3 font-serif text-5xl tracking-tight">Cart</h1>

                {items.length === 0 ? (
                    <div className="mt-12 rounded-[2px] border border-dashed border-[var(--color-line)] bg-white px-8 py-16 text-center">
                        <p className="font-serif text-3xl tracking-tight">Your cart is empty.</p>
                        <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                            The best things usually start with one good find.
                        </p>
                        <Link
                            href="/products"
                            className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white"
                        >
                            Start shopping
                        </Link>
                    </div>
                ) : (
                    <div className="mt-10 grid gap-10 lg:grid-cols-[1.5fr_0.8fr]">
                        <div className="space-y-6">
                            {items.map((item) => (
                                <div key={item.id} className="flex gap-5 border-b border-[var(--color-line)] pb-6">
                                    <div className="h-28 w-24 overflow-hidden rounded-[2px] bg-[#ece7df]">
                                        {item.image_url && (
                                            <img
                                                src={item.image_url}
                                                alt={item.name}
                                                className="h-full w-full object-cover"
                                            />
                                        )}
                                    </div>
                                    <div className="flex flex-1 items-start justify-between gap-4">
                                        <div>
                                            <Link
                                                href={
                                                    item.slug
                                                        ? `/products/${item.slug}`
                                                        : `/products/${item.product_id}`
                                                }
                                                className="font-medium hover:text-[var(--color-moss)]"
                                            >
                                                {item.name}
                                            </Link>
                                            <p className="mt-1 text-sm text-[var(--color-muted)]">
                                                {formatMoney(item.unit_price_cents, currency)} each
                                            </p>
                                            <div className="mt-3 flex items-center gap-2">
                                                <button
                                                    type="button"
                                                    aria-label="Decrease quantity"
                                                    onClick={() => updateQty(item.id, Math.max(1, item.quantity - 1))}
                                                    className="flex h-8 w-8 items-center justify-center rounded-full border border-[var(--color-line)] transition hover:border-[var(--color-ink)]"
                                                >
                                                    <Minus size={14} strokeWidth={1.8} />
                                                </button>
                                                <span className="w-8 text-center text-sm">{item.quantity}</span>
                                                <button
                                                    type="button"
                                                    aria-label="Increase quantity"
                                                    onClick={() => updateQty(item.id, item.quantity + 1)}
                                                    className="flex h-8 w-8 items-center justify-center rounded-full border border-[var(--color-line)] transition hover:border-[var(--color-ink)]"
                                                >
                                                    <Plus size={14} strokeWidth={1.8} />
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => router.delete(`/cart/${item.id}`)}
                                                    className="ml-3 inline-flex items-center gap-1 text-xs text-[var(--color-muted)] underline underline-offset-4 hover:text-[var(--color-ink)]"
                                                >
                                                    <Trash2 size={13} strokeWidth={1.7} />
                                                    Remove
                                                </button>
                                            </div>
                                        </div>
                                        <p className="text-sm font-medium">
                                            {formatMoney(item.line_total_cents, currency)}
                                        </p>
                                    </div>
                                </div>
                            ))}
                        </div>
                        <div className="h-fit rounded-[2px] border border-[var(--color-line)] bg-white p-7">
                            <h2 className="font-serif text-2xl">Order summary</h2>
                            <div className="mt-6 space-y-3 text-sm">
                                <div className="flex items-center justify-between">
                                    <span className="text-[var(--color-muted)]">Subtotal</span>
                                    <span>{formatMoney(subtotalCents, currency)}</span>
                                </div>
                                <div className="flex items-center justify-between">
                                    <span className="text-[var(--color-muted)]">Shipping</span>
                                    <span className="text-[var(--color-muted)]">
                                        {shippingCents === 0 ? 'Free' : formatMoney(shippingCents, currency)}
                                    </span>
                                </div>
                                {discountCents > 0 && (
                                    <div className="flex items-center justify-between text-[var(--color-moss)]">
                                        <span>Discount ({couponCode})</span>
                                        <span>-{formatMoney(discountCents, currency)}</span>
                                    </div>
                                )}
                            </div>
                            <div className="mt-5 flex items-center justify-between border-t border-[var(--color-line)] pt-5 font-medium">
                                <span>Total</span>
                                <span>{formatMoney(total, currency)}</span>
                            </div>

                            <div className="mt-6 border-t border-[var(--color-line)] pt-5">
                                <p className="text-sm font-medium">Coupon code</p>
                                <form onSubmit={applyCoupon} className="mt-3 flex gap-2">
                                    <input
                                        value={couponForm.data.code}
                                        onChange={(e) => couponForm.setData('code', e.target.value.toUpperCase())}
                                        placeholder="SAVE10"
                                        className="w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-2.5 text-sm"
                                    />
                                    <button className="rounded-full border border-[var(--color-line)] px-4 py-2.5 text-sm">
                                        Apply
                                    </button>
                                </form>
                                {couponCode && (
                                    <button
                                        onClick={() => router.post('/cart/coupon/remove')}
                                        className="mt-2 text-xs text-[var(--color-muted)] underline underline-offset-4"
                                    >
                                        Remove coupon
                                    </button>
                                )}
                            </div>

                            <p className="mt-5 text-xs leading-6 text-[var(--color-muted)]">
                                Shipping and taxes calculated at checkout. Free shipping over{' '}
                                {formatMoney(freeShippingOverCents, currency)}.
                            </p>
                            <Link
                                href="/checkout"
                                className="mt-6 inline-flex w-full items-center justify-center rounded-full bg-[var(--color-moss)] px-6 py-3.5 text-sm font-medium text-white"
                            >
                                Proceed to checkout
                            </Link>
                            <Link
                                href="/products"
                                className="mt-3 inline-flex w-full items-center justify-center rounded-full border border-[var(--color-line)] px-6 py-3 text-sm text-[var(--color-ink)]"
                            >
                                Continue shopping
                            </Link>
                        </div>
                    </div>
                )}
            </div>
        </StoreLayout>
    );
}
