import type { ShippingQuote } from '../../types';
import {
    cardClass,
    errorClass,
    SectionHeader,
    type CheckoutErrors,
    type CheckoutForm,
    type MoneyFn,
    type SectionState,
} from './CheckoutShared';

export function DeliverySection({
    form,
    errors,
    state,
    needsShipping,
    quotes,
    freeShippingRule,
    money,
}: {
    form: CheckoutForm;
    errors: CheckoutErrors;
    state: SectionState;
    needsShipping: boolean;
    quotes: ShippingQuote[];
    freeShippingRule: boolean;
    money: MoneyFn;
}) {
    return (
        <section id="checkout-delivery" className={cardClass} aria-label="Delivery method">
            <SectionHeader
                step={2}
                title="Delivery"
                state={state}
                hint={needsShipping ? 'Rates for your delivery address.' : 'No delivery needed for this order.'}
            />
            {needsShipping ? (
                <div className="mt-5 space-y-3" role="radiogroup" aria-label="Delivery methods">
                    {quotes.map((quote) => {
                        const selected = form.data.shipping_method === quote.code;
                        return (
                            <label
                                key={quote.code}
                                className={`flex cursor-pointer items-start gap-3 rounded-[2px] border p-4 text-sm transition ${
                                    selected
                                        ? 'border-[var(--color-moss)] bg-success-soft'
                                        : 'border-[var(--color-line)] hover:border-[var(--color-moss)]/60'
                                }`}
                            >
                                <input
                                    type="radio"
                                    name="shipping_method"
                                    checked={selected}
                                    onChange={() => form.setData('shipping_method', quote.code)}
                                    className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                                />
                                <span className="flex w-full items-start justify-between gap-4">
                                    <span>
                                        <span className="flex flex-wrap items-center gap-2 font-medium text-[var(--color-ink)]">
                                            {quote.title}
                                            {selected && (
                                                <span className="inline-flex items-center gap-1.5 text-xs font-medium text-[var(--color-moss)]">
                                                    <span
                                                        className="h-2 w-2 rounded-full bg-[var(--color-moss)]"
                                                        aria-hidden="true"
                                                    />
                                                    Selected
                                                </span>
                                            )}
                                        </span>
                                        {quote.description && (
                                            <span className="mt-1 block text-[var(--color-muted)]">
                                                {quote.description}
                                            </span>
                                        )}
                                    </span>
                                    <span className="shrink-0 font-medium">
                                        {freeShippingRule || quote.amount_cents === 0
                                            ? 'Free'
                                            : money(quote.amount_cents)}
                                    </span>
                                </span>
                            </label>
                        );
                    })}
                    {quotes.length === 0 && (
                        <p className="flex items-center gap-2 text-sm text-danger-dark">
                            <span className="h-2 w-2 rounded-full bg-danger" aria-hidden="true" />
                            No delivery method is available for this address yet. Check the address above or contact
                            support.
                        </p>
                    )}
                    {errors.shipping_method && <p className={errorClass}>{errors.shipping_method}</p>}
                </div>
            ) : (
                <p className="mt-4 text-sm leading-7 text-[var(--color-muted)]">
                    Your items are delivered instantly after payment — downloads and bookings appear in your account and
                    by email.
                </p>
            )}
        </section>
    );
}
