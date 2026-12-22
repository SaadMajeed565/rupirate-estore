import { Link, router } from '@inertiajs/react';
import {
    cardClass,
    errorClass,
    SectionHeader,
    type CheckoutErrors,
    type CheckoutForm,
    type LoyaltyInfo,
    type MoneyFn,
} from './CheckoutShared';

export function SavingsSection({
    form,
    errors,
    savedCents,
    discountCents,
    couponCode,
    money,
    giftCardCents,
    giftCardCode,
    giftCode,
    setGiftCode,
    loyalty,
}: {
    form: CheckoutForm;
    errors: CheckoutErrors;
    savedCents: number;
    discountCents: number;
    couponCode: string;
    money: MoneyFn;
    giftCardCents: number;
    giftCardCode: string;
    giftCode: string;
    setGiftCode: (code: string) => void;
    loyalty: LoyaltyInfo | null;
}) {
    return (
        <section id="checkout-savings" className={cardClass} aria-label="Savings">
            <SectionHeader
                title="Savings"
                state={savedCents > 0 ? 'complete' : 'optional'}
                hint="Coupon, gift card, and loyalty points — all in one place."
            />
            <div className="mt-5 space-y-5">
                <div className="flex flex-wrap items-center justify-between gap-3 text-sm">
                    <div>
                        <p className="font-medium text-[var(--color-ink)]">Coupon</p>
                        <p className="mt-0.5 text-[var(--color-muted)]">
                            {discountCents > 0
                                ? `${couponCode} applied — you save ${money(discountCents)}.`
                                : 'No coupon applied to this order.'}
                        </p>
                    </div>
                    <Link href="/cart" className="text-[var(--color-moss)] underline underline-offset-4">
                        {discountCents > 0 ? 'Change in cart' : 'Add in cart'}
                    </Link>
                </div>

                <div className="border-t border-[var(--color-line)] pt-5">
                    <label className="text-sm font-medium text-[var(--color-ink)]" htmlFor="gift-card-code">
                        Gift card
                    </label>
                    {giftCardCents > 0 ? (
                        <div className="mt-2 flex flex-wrap items-center justify-between gap-3 text-sm">
                            <span className="inline-flex items-center gap-2">
                                <span className="h-2 w-2 rounded-full bg-[var(--color-moss)]" aria-hidden="true" />
                                {giftCardCode} applied — {money(giftCardCents)} off
                            </span>
                            <button
                                type="button"
                                onClick={() => router.post('/checkout/gift-card/remove')}
                                className="text-[var(--color-moss)] underline underline-offset-4"
                            >
                                Remove
                            </button>
                        </div>
                    ) : (
                        <div className="mt-2 flex gap-2">
                            <input
                                id="gift-card-code"
                                value={giftCode}
                                onChange={(e) => setGiftCode(e.target.value)}
                                placeholder="GIFT-XXXX-XXXX-XXXX-XXXX"
                                className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm focus:border-[var(--color-moss)]"
                            />
                            <button
                                type="button"
                                onClick={() => router.post('/checkout/gift-card', { code: giftCode })}
                                className="min-h-11 rounded-full border border-[var(--color-line)] px-5 text-sm hover:border-[var(--color-ink)]"
                            >
                                Apply
                            </button>
                        </div>
                    )}
                </div>

                {loyalty?.enabled && loyalty.balance > 0 && (
                    <div className="border-t border-[var(--color-line)] pt-5">
                        <label className="text-sm font-medium text-[var(--color-ink)]" htmlFor="loyalty-points">
                            Loyalty points
                        </label>
                        <p className="mt-1 text-xs leading-5 text-[var(--color-muted)]">
                            Balance {loyalty.balance} pts. Redeem from {loyalty.min_redeem_points} pts, up to{' '}
                            {loyalty.max_redeem_percent}% of this order ({loyalty.max_points} pts ={' '}
                            {money(loyalty.max_cents)}).
                        </p>
                        <div className="mt-2 flex gap-2">
                            <input
                                id="loyalty-points"
                                type="number"
                                min={0}
                                max={loyalty.max_points}
                                aria-invalid={Boolean(errors.loyalty_points)}
                                value={form.data.loyalty_points || ''}
                                onChange={(e) =>
                                    form.setData('loyalty_points', Math.max(0, Number(e.target.value) || 0))
                                }
                                placeholder="Points to redeem"
                                className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm focus:border-[var(--color-moss)]"
                            />
                            <button
                                type="button"
                                onClick={() => form.setData('loyalty_points', loyalty.max_points)}
                                className="min-h-11 rounded-full border border-[var(--color-line)] px-5 text-sm hover:border-[var(--color-ink)]"
                            >
                                Use max
                            </button>
                        </div>
                        {errors.loyalty_points && <p className={errorClass}>{errors.loyalty_points}</p>}
                    </div>
                )}
                {savedCents > 0 && (
                    <p className="rounded-[2px] bg-success-soft px-4 py-3 text-sm font-medium text-success">
                        You're saving {money(savedCents)} on this order.
                    </p>
                )}
            </div>
        </section>
    );
}
