import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { AppliedRule } from '../../types';
import type { CheckoutItem, MoneyFn } from './CheckoutShared';

type SummaryLinesProps = {
    items: CheckoutItem[];
    money: MoneyFn;
    subtotalCents: number;
    needsShipping: boolean;
    shippingTotal: number;
    appliedRules: AppliedRule[];
    discountCents: number;
    couponCode: string;
    loyaltyCents: number;
    loyaltyPoints: number;
    giftCardCents: number;
    giftCardCode: string;
    taxCents: number;
    taxInclusive: boolean;
    savedCents: number;
    grandTotal: number;
};

export function OrderSummaryLines({
    items,
    money,
    subtotalCents,
    needsShipping,
    shippingTotal,
    appliedRules,
    discountCents,
    couponCode,
    loyaltyCents,
    loyaltyPoints,
    giftCardCents,
    giftCardCode,
    taxCents,
    taxInclusive,
    savedCents,
    grandTotal,
}: SummaryLinesProps) {
    return (
        <>
            <div className="space-y-4">
                {items.map((item) => (
                    <div key={item.id} className="flex items-start justify-between gap-4 text-sm">
                        <div className="min-w-0">
                            <p className="text-[var(--color-ink)]">{item.name}</p>
                            {item.variant_name && (
                                <p className="mt-0.5 text-[var(--color-muted)]">{item.variant_name}</p>
                            )}
                            <p className="mt-1 text-[var(--color-muted)]">Qty {item.quantity}</p>
                        </div>
                        <p className="shrink-0">{money(item.line_total_cents)}</p>
                    </div>
                ))}
            </div>
            <div className="mt-6 space-y-3 border-t border-[var(--color-line)] pt-5 text-sm">
                <div className="flex justify-between">
                    <span className="text-[var(--color-muted)]">Subtotal</span>
                    <span>{money(subtotalCents)}</span>
                </div>
                <div className="flex justify-between">
                    <span className="text-[var(--color-muted)]">Delivery</span>
                    <span>{!needsShipping || shippingTotal === 0 ? 'Free' : money(shippingTotal)}</span>
                </div>
                {appliedRules.map((rule) => (
                    <div key={rule.rule_id} className="flex justify-between gap-4 text-[var(--color-moss)]">
                        <span>
                            {rule.name}
                            {rule.free_shipping ? ' (free delivery)' : ''}
                        </span>
                        <span className="shrink-0">
                            {rule.discount_cents > 0 ? `-${money(rule.discount_cents)}` : 'Free delivery'}
                        </span>
                    </div>
                ))}
                {discountCents > 0 && (
                    <div className="flex justify-between gap-4 text-[var(--color-moss)]">
                        <span>Coupon {couponCode ? `(${couponCode})` : ''}</span>
                        <span className="shrink-0">-{money(discountCents)}</span>
                    </div>
                )}
                {loyaltyCents > 0 && (
                    <div className="flex justify-between gap-4 text-[var(--color-moss)]">
                        <span>Loyalty points ({loyaltyPoints} pts)</span>
                        <span className="shrink-0">-{money(loyaltyCents)}</span>
                    </div>
                )}
                {giftCardCents > 0 && (
                    <div className="flex justify-between gap-4 text-[var(--color-moss)]">
                        <span>Gift card ({giftCardCode})</span>
                        <span className="shrink-0">-{money(giftCardCents)}</span>
                    </div>
                )}
                {taxCents > 0 && (
                    <div className="flex justify-between">
                        <span className="text-[var(--color-muted)]">
                            {taxInclusive ? 'Tax (included)' : 'Estimated tax'}
                        </span>
                        <span>{money(taxCents)}</span>
                    </div>
                )}
                {savedCents > 0 && (
                    <div className="flex justify-between font-medium text-[var(--color-moss)]">
                        <span>You saved</span>
                        <span>{money(savedCents)}</span>
                    </div>
                )}
                <div className="flex justify-between border-t border-[var(--color-line)] pt-4 text-base font-medium">
                    <span>Total</span>
                    <span>{money(grandTotal)}</span>
                </div>
            </div>
        </>
    );
}

export function MobileOrderSummary({
    itemCount,
    grandTotal,
    money,
    summaryOpen,
    onToggle,
    children,
}: {
    itemCount: number;
    grandTotal: number;
    money: MoneyFn;
    summaryOpen: boolean;
    onToggle: () => void;
    children: ReactNode;
}) {
    return (
        <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-sand lg:hidden">
            <button
                type="button"
                aria-expanded={summaryOpen}
                onClick={onToggle}
                className="flex min-h-12 w-full items-center justify-between gap-4 px-5 py-3 text-left text-sm"
            >
                <span className="font-medium">
                    Order summary · {itemCount} {itemCount === 1 ? 'item' : 'items'}
                </span>
                <span className="flex items-center gap-3">
                    <span className="font-medium">{money(grandTotal)}</span>
                    <span className="text-[var(--color-moss)] underline underline-offset-4">
                        {summaryOpen ? 'Hide' : 'Show'}
                    </span>
                </span>
            </button>
            {summaryOpen && <div className="border-t border-[var(--color-line)] px-5 py-5">{children}</div>}
        </div>
    );
}

export function OrderSummaryAside({ itemCount, children }: { itemCount: number; children: ReactNode }) {
    return (
        <aside
            className="sticky top-32 hidden rounded-[2px] border border-[var(--color-line)] bg-sand p-7 lg:block"
            aria-label="Order summary"
        >
            <h2 className="font-serif text-2xl">Order summary</h2>
            <p className="mt-1 text-sm text-[var(--color-muted)]">
                {itemCount} {itemCount === 1 ? 'item' : 'items'}
            </p>
            <div className="mt-6">{children}</div>
            <p className="mt-6 text-xs leading-6 text-[var(--color-muted)]">
                Secure checkout · 30-day returns · Prices include any discounts shown above.
            </p>
            <Link
                href="/cart"
                className="mt-4 inline-block text-sm text-[var(--color-moss)] underline underline-offset-4"
            >
                Return to cart
            </Link>
        </aside>
    );
}
