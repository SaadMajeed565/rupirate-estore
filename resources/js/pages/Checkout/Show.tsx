import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { AppliedRule, CheckoutPaymentMethod, SharedProps, ShippingQuote } from '../../types';

type Item = { id: number; name: string; variant_id?: number | null; variant_name?: string | null; quantity: number; unit_price_cents: number; line_total_cents: number };
type SavedAddress = {
    id: number;
    label?: string | null;
    name: string;
    is_default_shipping?: boolean;
    is_default_billing?: boolean;
    phone?: string | null;
    line1: string;
    line2?: string | null;
    city: string;
    state?: string | null;
    postal_code: string;
    country: string;
};
type Props = {
    items: Item[];
    subtotalCents: number;
    shippingCents: number;
    discountCents?: number;
    ruleDiscountCents?: number;
    appliedRules?: AppliedRule[];
    freeShippingRule?: boolean;
    couponCode?: string;
    giftCardCode?: string;
    giftCardCents?: number;
    totalCents: number;
    savedAddress?: SavedAddress | null;
    savedAddresses?: SavedAddress[];
    account?: { name: string; email: string; phone?: string | null } | null;
    currency?: string;
    taxCents?: number;
    taxInclusive?: boolean;
    needsShipping?: boolean;
    shippingMethods?: ShippingQuote[];
    defaultShippingMethod?: string | null;
    paymentMethods?: CheckoutPaymentMethod[];
    loyalty?: {
        enabled: boolean;
        balance: number;
        point_value_cents: number;
        min_redeem_points: number;
        max_redeem_percent: number;
        max_points: number;
        max_cents: number;
        earn_points_per_100_cents: number;
    } | null;
    company?: {
        id: number;
        name: string;
        role: string;
        credit_limit_cents: number;
        credit_available_cents: number;
        payment_terms_days: number;
        approval_threshold_cents?: number | null;
    } | null;
};

const inputClass =
    'w-full rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm text-[var(--color-ink)] outline-none transition focus:border-[var(--color-moss)]';

function formatAddressLine(a: SavedAddress): string {
    return [a.line1, a.line2, a.city, a.state, a.postal_code, a.country].filter(Boolean).join(', ');
}

export default function CheckoutShow({
    items,
    subtotalCents,
    shippingCents,
    discountCents = 0,
    ruleDiscountCents = 0,
    appliedRules = [],
    freeShippingRule = false,
    couponCode = '',
    giftCardCode = '',
    giftCardCents = 0,
    totalCents,
    savedAddress = null,
    savedAddresses = [],
    account = null,
    currency = 'USD',
    taxCents = 0,
    taxInclusive = false,
    needsShipping = true,
    shippingMethods = [],
    defaultShippingMethod = null,
    paymentMethods = [],
    loyalty = null,
    company = null,
}: Props) {
    const { exchangeRate } = usePage<SharedProps>().props;
    const form = useForm({
        name: account?.name ?? '',
        email: account?.email ?? '',
        phone: account?.phone ?? savedAddress?.phone ?? '',
        use_saved_address: Boolean(savedAddress),
        address_id: savedAddress?.id ?? null,
        line1: '',
        line2: '',
        city: '',
        state: '',
        postal_code: '',
        country: 'US',
        save_address: false,
        payment_method: paymentMethods[0]?.code ?? '',
        shipping_method: defaultShippingMethod ?? shippingMethods[0]?.code ?? '',
        loyalty_points: 0,
        purchase_order_number: '',
    });

    const addressOptions = savedAddresses.length > 0 ? savedAddresses : savedAddress ? [savedAddress] : [];
    const selectedAddress = addressOptions.find((a) => a.id === form.data.address_id) ?? savedAddress;
    const showNewAddress = addressOptions.length === 0 || !form.data.use_saved_address;
    const [quotes, setQuotes] = useState<ShippingQuote[]>(shippingMethods);
    const selectedQuote = quotes.find((q) => q.code === form.data.shipping_method) ?? quotes[0];
    const shippingTotal = freeShippingRule ? 0 : needsShipping ? (selectedQuote?.amount_cents ?? shippingCents) : 0;
    void totalCents;
    const [giftCode, setGiftCode] = useState(giftCardCode);
    const loyaltyCents =
        loyalty && form.data.loyalty_points > 0
            ? Math.min(form.data.loyalty_points, loyalty.max_points) * loyalty.point_value_cents
            : 0;
    const grandTotal = Math.max(0, subtotalCents - ruleDiscountCents - discountCents - loyaltyCents - giftCardCents + shippingTotal + (taxInclusive ? 0 : taxCents));
    const destination = form.data.use_saved_address && selectedAddress
        ? { country: selectedAddress.country, state: selectedAddress.state ?? '', postal_code: selectedAddress.postal_code }
        : { country: form.data.country, state: form.data.state, postal_code: form.data.postal_code };
    const firstQuote = useRef(true);
    useEffect(() => {
        if (!needsShipping) return;
        if (firstQuote.current) {
            firstQuote.current = false;
            return;
        }
        const timer = setTimeout(async () => {
            const params = new URLSearchParams(destination);
            try {
                const response = await fetch(`/checkout/shipping-rates?${params.toString()}`, {
                    headers: { Accept: 'application/json' },
                });
                if (!response.ok) return;
                const data = (await response.json()) as { methods: ShippingQuote[] };
                setQuotes(data.methods);
                if (!data.methods.some((q) => q.code === form.data.shipping_method)) {
                    const cheapest = [...data.methods].sort((a, b) => a.amount_cents - b.amount_cents)[0];
                    form.setData('shipping_method', cheapest?.code ?? '');
                }
            } catch {
                // Rates are recomputed on the server at placement either way.
            }
        }, 500);
        return () => clearTimeout(timer);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [destination.country, destination.state, destination.postal_code, needsShipping]);

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/checkout');
    }

    return (
        <StoreLayout>
            <Head title="Checkout" />
            <div className="mx-auto max-w-7xl px-5 py-12 sm:px-8">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                    Secure checkout
                </p>
                <h1 className="mt-3 font-serif text-5xl tracking-tight">Checkout</h1>

                <div className="mt-10 grid gap-10 lg:grid-cols-[1.2fr_0.8fr]">
                    <form
                        onSubmit={submit}
                        className="rounded-[2px] border border-[var(--color-line)] bg-white p-7 sm:p-8"
                    >
                        <h2 className="font-serif text-2xl">Contact details</h2>
                        <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                            {account
                                ? 'Your contact details are prefilled from your profile.'
                                : 'Enter your details and delivery address to place your order.'}
                        </p>

                        <div className="mt-6 grid gap-5 sm:grid-cols-2">
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Full name</span>
                                <input
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    className={inputClass}
                                    placeholder="Your name"
                                />
                                {form.errors.name && <p className="mt-2 text-xs text-[#b45443]">{form.errors.name}</p>}
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Email</span>
                                <input
                                    type="email"
                                    value={form.data.email}
                                    onChange={(e) => form.setData('email', e.target.value)}
                                    className={inputClass}
                                    placeholder="you@example.com"
                                />
                                {form.errors.email && (
                                    <p className="mt-2 text-xs text-[#b45443]">{form.errors.email}</p>
                                )}
                            </label>
                            <label className="block text-sm sm:col-span-2">
                                <span className="mb-2 block text-[var(--color-muted)]">Phone</span>
                                <input
                                    value={form.data.phone}
                                    onChange={(e) => form.setData('phone', e.target.value)}
                                    className={inputClass}
                                    placeholder="Optional. Used for delivery updates."
                                />
                                {form.errors.phone && (
                                    <p className="mt-2 text-xs text-[#b45443]">{form.errors.phone}</p>
                                )}
                            </label>
                        </div>

                        {!needsShipping && (
                            <p className="mt-8 rounded-[2px] bg-[#f3f8f6] px-4 py-3 text-sm text-[#1f5f4f]">
                                Nothing in this order needs shipping — delivery is instant, with no shipping charge.
                            </p>
                        )}
                        {needsShipping && (
                        <div className="mt-8 border-t border-[var(--color-line)] pt-6">
                            <h2 className="font-serif text-2xl">Shipping address</h2>

                            {addressOptions.length > 0 && (
                                <div className="mt-5 grid gap-3">
                                    {addressOptions.map((option) => (
                                        <label
                                            key={option.id}
                                            className={`flex cursor-pointer items-start gap-3 rounded-[2px] border px-4 py-4 text-sm transition ${
                                                form.data.use_saved_address && form.data.address_id === option.id
                                                    ? 'border-[var(--color-moss)] bg-[#f3f8f6]'
                                                    : 'border-[var(--color-line)] bg-white hover:border-[var(--color-moss)]/60'
                                            }`}
                                        >
                                            <input
                                                type="radio"
                                                name="shipping_choice"
                                                className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                                                checked={form.data.use_saved_address && form.data.address_id === option.id}
                                                onChange={() => {
                                                    form.setData('use_saved_address', true);
                                                    form.setData('address_id', option.id);
                                                }}
                                            />
                                            <span className="min-w-0">
                                                <span className="block font-medium text-[var(--color-ink)]">
                                                    {option.label || option.name}
                                                    {option.is_default_shipping ? ' · Default shipping' : ''}
                                                </span>
                                                <span className="mt-1 block text-[var(--color-muted)]">{option.name}</span>
                                                <span className="block text-[var(--color-muted)]">{formatAddressLine(option)}</span>
                                                {option.phone && <span className="block text-[var(--color-muted)]">{option.phone}</span>}
                                            </span>
                                        </label>
                                    ))}

                                    <label
                                        className={`flex cursor-pointer items-start gap-3 rounded-[2px] border px-4 py-4 text-sm transition ${
                                            !form.data.use_saved_address
                                                ? 'border-[var(--color-moss)] bg-[#f3f8f6]'
                                                : 'border-[var(--color-line)] bg-white hover:border-[var(--color-moss)]/60'
                                        }`}
                                    >
                                        <input
                                            type="radio"
                                            name="shipping_choice"
                                            className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                                            checked={!form.data.use_saved_address}
                                            onChange={() => {
                                                form.setData('use_saved_address', false);
                                                form.setData('address_id', null);
                                            }}
                                        />
                                        <span>
                                            <span className="block font-medium text-[var(--color-ink)]">Ship to a new address</span>
                                            <span className="mt-1 block text-xs text-[var(--color-muted)]">
                                                Enter a different delivery address for this order.
                                            </span>
                                        </span>
                                    </label>
                                    {form.errors.use_saved_address && (
                                        <p className="text-xs text-[#b45443]">{form.errors.use_saved_address}</p>
                                    )}
                                </div>
                            )}

                            {account && !savedAddress && (
                                <p className="mt-4 rounded-[2px] bg-[#faf8f4] px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                                    You don't have a saved shipping address yet. Enter one below, and save it to your
                                    profile for next time.
                                </p>
                            )}

                            {showNewAddress && (
                                <div className="mt-5 grid gap-5 sm:grid-cols-2">
                                    <label className="block text-sm sm:col-span-2">
                                        <span className="mb-2 block text-[var(--color-muted)]">Address line 1</span>
                                        <input
                                            value={form.data.line1}
                                            onChange={(e) => form.setData('line1', e.target.value)}
                                            className={inputClass}
                                            placeholder="Street address"
                                        />
                                        {form.errors.line1 && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.line1}</p>
                                        )}
                                    </label>
                                    <label className="block text-sm sm:col-span-2">
                                        <span className="mb-2 block text-[var(--color-muted)]">Address line 2</span>
                                        <input
                                            value={form.data.line2}
                                            onChange={(e) => form.setData('line2', e.target.value)}
                                            className={inputClass}
                                            placeholder="Apartment, suite, unit (optional)"
                                        />
                                        {form.errors.line2 && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.line2}</p>
                                        )}
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-2 block text-[var(--color-muted)]">City</span>
                                        <input
                                            value={form.data.city}
                                            onChange={(e) => form.setData('city', e.target.value)}
                                            className={inputClass}
                                            placeholder="City"
                                        />
                                        {form.errors.city && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.city}</p>
                                        )}
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-2 block text-[var(--color-muted)]">State / region</span>
                                        <input
                                            value={form.data.state}
                                            onChange={(e) => form.setData('state', e.target.value)}
                                            className={inputClass}
                                            placeholder="State or region"
                                        />
                                        {form.errors.state && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.state}</p>
                                        )}
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-2 block text-[var(--color-muted)]">Postal code</span>
                                        <input
                                            value={form.data.postal_code}
                                            onChange={(e) => form.setData('postal_code', e.target.value)}
                                            className={inputClass}
                                            placeholder="Postal code"
                                        />
                                        {form.errors.postal_code && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.postal_code}</p>
                                        )}
                                    </label>
                                    <label className="block text-sm">
                                        <span className="mb-2 block text-[var(--color-muted)]">Country</span>
                                        <input
                                            value={form.data.country}
                                            onChange={(e) => form.setData('country', e.target.value)}
                                            className={inputClass}
                                            placeholder="US"
                                        />
                                        {form.errors.country && (
                                            <p className="mt-2 text-xs text-[#b45443]">{form.errors.country}</p>
                                        )}
                                    </label>
                                    {account && (
                                        <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-dashed border-[var(--color-line)] bg-[#faf8f4] px-4 py-3 text-sm sm:col-span-2">
                                            <input
                                                type="checkbox"
                                                className="mt-0.5 h-4 w-4 accent-[var(--color-moss)]"
                                                checked={form.data.save_address}
                                                onChange={(e) => form.setData('save_address', e.target.checked)}
                                            />
                                            <span>
                                                <span className="block font-medium text-[var(--color-ink)]">
                                                    Save this address to my profile
                                                </span>
                                                <span className="mt-0.5 block text-xs text-[var(--color-muted)]">
                                                    Replaces your profile shipping address for future orders.
                                                </span>
                                            </span>
                                        </label>
                                    )}
                                </div>
                            )}
                        </div>
                        )}

                        {needsShipping && (
                            <div className="mt-8 border-t border-[var(--color-line)] pt-6">
                                <h2 className="font-serif text-2xl">Shipping method</h2>
                                <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">Rates for your delivery address, confirmed when you place the order.</p>
                                <div className="mt-5 space-y-3">
                                    {quotes.map((quote) => (
                                        <label key={quote.code} className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] p-4 text-sm">
                                            <input type="radio" name="shipping_method" checked={form.data.shipping_method === quote.code} onChange={() => form.setData('shipping_method', quote.code)} className="mt-1" />
                                            <div className="flex w-full items-start justify-between gap-4">
                                                <div>
                                                    <p className="font-medium text-[var(--color-ink)]">{quote.title}</p>
                                                    {quote.description && <p className="mt-1 text-[var(--color-muted)]">{quote.description}</p>}
                                                </div>
                                                <p className="font-medium">{quote.amount_cents === 0 ? 'Free' : formatMoney(quote.amount_cents, currency, exchangeRate)}</p>
                                            </div>
                                        </label>
                                    ))}
                                    {quotes.length === 0 && (
                                        <p className="text-sm text-[#b45443]">No shipping method is available for this address yet. Check the address or contact support.</p>
                                    )}
                                </div>
                            </div>
                        )}

                        {company && (
                            <div className="mt-10 border-t border-[var(--color-line)] pt-8">
                                <h2 className="font-serif text-2xl">Company order</h2>
                                <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">
                                    Ordering for {company.name} as {company.role}.
                                    {company.credit_limit_cents > 0
                                        ? ` Credit available ${formatMoney(company.credit_available_cents, currency, exchangeRate)} on net ${company.payment_terms_days} day terms.`
                                        : ''}
                                    {company.approval_threshold_cents && company.role === 'buyer'
                                        ? ` Orders over ${formatMoney(company.approval_threshold_cents, currency, exchangeRate)} need an approver before processing.`
                                        : ''}
                                </p>
                                <label className="mt-4 block text-sm">
                                    <span className="mb-2 block text-[var(--color-muted)]">
                                        Purchase order number (optional)
                                    </span>
                                    <input
                                        value={form.data.purchase_order_number}
                                        onChange={(e) => form.setData('purchase_order_number', e.target.value)}
                                        className={inputClass}
                                        placeholder="PO-12345"
                                    />
                                </label>
                            </div>
                        )}

                        <div className="mt-10 border-t border-[var(--color-line)] pt-8">
                            <h2 className="font-serif text-2xl">Payment method</h2>
                            <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">Choose how you want to pay.</p>
                            <div className="mt-5 space-y-3">
                                {paymentMethods.map((method) => (
                                    <label key={method.code} className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] p-4 text-sm">
                                        <input type="radio" name="payment_method" checked={form.data.payment_method === method.code} onChange={() => form.setData('payment_method', method.code)} className="mt-1" />
                                        <div>
                                            <p className="font-medium text-[var(--color-ink)]">{method.title}</p>
                                            {method.description && <p className="mt-1 text-[var(--color-muted)]">{method.description}</p>}
                                            {form.data.payment_method === method.code && method.instructions && (
                                                <p className="mt-2 whitespace-pre-line text-[var(--color-muted)]">{method.instructions}</p>
                                            )}
                                        </div>
                                    </label>
                                ))}
                                {paymentMethods.length === 0 && (
                                    <p className="text-sm text-[#b45443]">No payment methods are currently available. Please contact support.</p>
                                )}
                            </div>
                        </div>

                        <button
                            type="submit"
                            disabled={form.processing || items.length === 0}
                            className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white disabled:opacity-60"
                        >
                            {form.processing ? 'Placing order...' : 'Place order'}
                        </button>
                        {items.length === 0 && (
                            <p className="mt-3 text-sm text-[var(--color-muted)]">
                                Your cart is empty. Add products before checkout.
                            </p>
                        )}
                    </form>

                    <div className="h-fit rounded-[2px] border border-[var(--color-line)] bg-[#f6f2eb] p-7">
                        <h2 className="font-serif text-2xl">Order summary</h2>
                        <div className="mt-6 space-y-4">
                            {items.map((item) => (
                                <div key={item.id} className="flex items-start justify-between gap-4 text-sm">
                                    <div>
                                        <p className="text-[var(--color-ink)]">{item.name}</p>
                                        {item.variant_name && <p className="mt-0.5 text-[var(--color-muted)]">{item.variant_name}</p>}
                                        <p className="mt-1 text-[var(--color-muted)]">Qty {item.quantity}</p>
                                    </div>
                                    <p>{formatMoney(item.line_total_cents, currency, exchangeRate)}</p>
                                </div>
                            ))}
                        </div>
                        <div className="mt-6 space-y-4 border-t border-[var(--color-line)] pt-5 text-sm">
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Subtotal</span>
                                <span>{formatMoney(subtotalCents, currency, exchangeRate)}</span>
                            </div>
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Shipping</span>
                                <span>{!needsShipping || shippingTotal === 0 ? 'Free' : formatMoney(shippingTotal, currency, exchangeRate)}</span>
                            </div>
                            {appliedRules.map((rule) => (
                                <div key={rule.rule_id} className="flex justify-between text-[var(--color-moss)]">
                                    <span>{rule.name}{rule.free_shipping ? ' (free shipping)' : ''}</span>
                                    <span>{rule.discount_cents > 0 ? `-${formatMoney(rule.discount_cents, currency, exchangeRate)}` : 'Free shipping'}</span>
                                </div>
                            ))}
                            {discountCents > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Discount {couponCode ? `(${couponCode})` : ''}</span>
                                    <span>-{formatMoney(discountCents, currency, exchangeRate)}</span>
                                </div>
                            )}
                            {loyaltyCents > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Loyalty points ({form.data.loyalty_points} pts)</span>
                                    <span>-{formatMoney(loyaltyCents, currency, exchangeRate)}</span>
                                </div>
                            )}
                            {giftCardCents > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Gift card ({giftCardCode})</span>
                                    <span>-{formatMoney(giftCardCents, currency, exchangeRate)}</span>
                                </div>
                            )}
                            {taxCents > 0 && (
                                <div className="flex justify-between">
                                    <span className="text-[var(--color-muted)]">
                                        {taxInclusive ? 'Tax (included)' : 'Estimated tax'}
                                    </span>
                                    <span>{formatMoney(taxCents, currency, exchangeRate)}</span>
                                </div>
                            )}
                            <div className="flex justify-between border-t border-[var(--color-line)] pt-4 text-base font-medium">
                                <span>Total</span>
                                <span>{formatMoney(grandTotal, currency, exchangeRate)}</span>
                            </div>
                        </div>
                        {loyalty?.enabled && loyalty.balance > 0 && (
                            <div className="mt-6 border-t border-[var(--color-line)] pt-5">
                                <label className="text-sm font-medium text-[var(--color-ink)]" htmlFor="loyalty-points">
                                    Loyalty points
                                </label>
                                <p className="mt-1 text-xs leading-5 text-[var(--color-muted)]">
                                    Balance {loyalty.balance} pts. Redeem from {loyalty.min_redeem_points} pts, up to{' '}
                                    {loyalty.max_redeem_percent}% of this order ({loyalty.max_points} pts ={' '}
                                    {formatMoney(loyalty.max_cents, currency, exchangeRate)}).
                                </p>
                                <div className="mt-2 flex gap-2">
                                    <input
                                        id="loyalty-points"
                                        type="number"
                                        min={0}
                                        max={loyalty.max_points}
                                        value={form.data.loyalty_points || ''}
                                        onChange={(e) =>
                                            form.setData('loyalty_points', Math.max(0, Number(e.target.value) || 0))
                                        }
                                        placeholder="Points to redeem"
                                        className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm"
                                    />
                                    <button
                                        type="button"
                                        onClick={() => form.setData('loyalty_points', loyalty.max_points)}
                                        className="rounded-full border border-[var(--color-line)] px-4 py-2.5 text-sm hover:border-[var(--color-ink)]"
                                    >
                                        Use max
                                    </button>
                                </div>
                            </div>
                        )}
                        <div className="mt-6 border-t border-[var(--color-line)] pt-5">
                            <label className="text-sm font-medium text-[var(--color-ink)]" htmlFor="gift-card-code">
                                Gift card
                            </label>
                            {giftCardCents > 0 ? (
                                <div className="mt-2 flex items-center justify-between gap-3 text-sm">
                                    <span>{giftCardCode} applied</span>
                                    <button type="button" onClick={() => router.post('/checkout/gift-card/remove')} className="text-[var(--color-moss)] underline underline-offset-4">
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
                                        className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2.5 text-sm"
                                    />
                                    <button
                                        type="button"
                                        onClick={() => router.post('/checkout/gift-card', { code: giftCode })}
                                        className="rounded-full border border-[var(--color-line)] px-4 py-2.5 text-sm hover:border-[var(--color-ink)]"
                                    >
                                        Apply
                                    </button>
                                </div>
                            )}
                        </div>
                        <p className="mt-6 text-xs leading-6 text-[var(--color-muted)]">
                            Shipping and payment are confirmed on the server when you place the order. Card
                            payments are handled by Stripe and card details never touch your server.
                        </p>
                        <Link
                            href="/cart"
                            className="mt-6 inline-block text-sm text-[var(--color-moss)] underline underline-offset-4"
                        >
                            Return to cart
                        </Link>
                    </div>
                </div>
            </div>
        </StoreLayout>
    );
}
