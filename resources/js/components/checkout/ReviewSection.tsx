import type { CheckoutPaymentMethod, ShippingQuote } from '../../types';
import {
    cardClass,
    formatAddressLine,
    SectionHeader,
    type CheckoutForm,
    type CheckoutItem,
    type MoneyFn,
    type SavedAddress,
    type SectionState,
} from './CheckoutShared';

export function ReviewSection({
    form,
    state,
    items,
    needsShipping,
    selectedAddress,
    selectedQuote,
    shippingTotal,
    selectedPayment,
    savedCents,
    grandTotal,
    money,
}: {
    form: CheckoutForm;
    state: SectionState;
    items: CheckoutItem[];
    needsShipping: boolean;
    selectedAddress: SavedAddress | null | undefined;
    selectedQuote: ShippingQuote | undefined;
    shippingTotal: number;
    selectedPayment: CheckoutPaymentMethod | undefined;
    savedCents: number;
    grandTotal: number;
    money: MoneyFn;
}) {
    return (
        <section id="checkout-review" className={cardClass} aria-label="Review and place order">
            <SectionHeader
                step={4}
                title="Review & place order"
                state={state}
                hint="One last check before you confirm."
            />
            <dl className="mt-5 space-y-3 text-sm">
                <div className="flex flex-wrap justify-between gap-2">
                    <dt className="text-[var(--color-muted)]">Contact</dt>
                    <dd className="text-right">
                        {form.data.name || '—'}
                        {form.data.email ? ` · ${form.data.email}` : ''}
                    </dd>
                </div>
                <div className="flex flex-wrap justify-between gap-2">
                    <dt className="text-[var(--color-muted)]">Deliver to</dt>
                    <dd className="max-w-md text-right">
                        {!needsShipping
                            ? 'Instant delivery'
                            : form.data.use_saved_address && selectedAddress
                              ? formatAddressLine(selectedAddress)
                              : form.data.line1.trim() || form.data.city.trim()
                                ? [form.data.line1, form.data.city, form.data.postal_code, form.data.country]
                                      .filter(Boolean)
                                      .join(', ')
                                : '—'}
                    </dd>
                </div>
                <div className="flex flex-wrap justify-between gap-2">
                    <dt className="text-[var(--color-muted)]">Delivery</dt>
                    <dd className="text-right">
                        {!needsShipping
                            ? 'Free · instant'
                            : selectedQuote
                              ? `${selectedQuote.title} · ${shippingTotal === 0 ? 'Free' : money(shippingTotal)}`
                              : '—'}
                    </dd>
                </div>
                <div className="flex flex-wrap justify-between gap-2">
                    <dt className="text-[var(--color-muted)]">Payment</dt>
                    <dd className="text-right">{selectedPayment?.title ?? '—'}</dd>
                </div>
                {savedCents > 0 && (
                    <div className="flex flex-wrap justify-between gap-2 font-medium text-[var(--color-moss)]">
                        <dt>You saved</dt>
                        <dd>{money(savedCents)}</dd>
                    </div>
                )}
                <div className="flex flex-wrap justify-between gap-2 border-t border-[var(--color-line)] pt-3 text-base font-medium">
                    <dt>Total</dt>
                    <dd>{money(grandTotal)}</dd>
                </div>
            </dl>
            <button
                type="submit"
                disabled={form.processing || items.length === 0}
                className="mt-6 inline-flex min-h-12 w-full items-center justify-center rounded-full bg-[var(--color-moss)] px-7 text-sm font-medium text-white transition hover:bg-[var(--color-moss-dark)] disabled:opacity-60 sm:w-auto sm:min-w-56"
            >
                {form.processing ? 'Placing order...' : `Place order · ${money(grandTotal)}`}
            </button>
            {items.length === 0 && (
                <p className="mt-3 text-sm text-[var(--color-muted)]">
                    Your cart is empty. Add products before checkout.
                </p>
            )}
            <p className="mt-4 text-xs leading-6 text-[var(--color-muted)]">
                Secure checkout · 30-day returns · Card payments are handled by our payment provider, so your card
                details never touch this store. You'll get a confirmation by email.
            </p>
        </section>
    );
}

export function MobileCheckoutBar({
    grandTotal,
    money,
    processing,
    cookieConsent,
}: {
    grandTotal: number;
    money: MoneyFn;
    processing: boolean;
    cookieConsent: { set: boolean; analytics: boolean; marketing: boolean } | undefined;
}) {
    return (
        <div
            className={`fixed inset-x-0 z-30 border-t border-[var(--color-line)] bg-[var(--color-paper)]/97 px-5 py-3 backdrop-blur lg:hidden ${cookieConsent?.set ? 'bottom-0' : 'bottom-[104px] sm:bottom-[64px]'}`}
        >
            <div className="flex items-center gap-4">
                <div className="min-w-0">
                    <p className="text-[11px] tracking-[0.18em] text-[var(--color-muted)] uppercase">Total</p>
                    <p className="truncate text-base font-medium">{money(grandTotal)}</p>
                </div>
                <button
                    type="submit"
                    form="checkout-form"
                    disabled={processing}
                    className="ml-auto inline-flex min-h-11 flex-1 items-center justify-center rounded-full bg-[var(--color-moss)] px-6 text-sm font-medium text-white disabled:opacity-60"
                >
                    {processing ? 'Placing order...' : 'Place order'}
                </button>
            </div>
        </div>
    );
}
