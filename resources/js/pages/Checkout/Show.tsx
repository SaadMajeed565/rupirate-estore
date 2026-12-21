import { Head, Link, useForm } from '@inertiajs/react';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';

type Item = { id: number; name: string; quantity: number; unit_price_cents: number; line_total_cents: number };
type SavedAddress = {
    id: number;
    name: string;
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
    couponCode?: string;
    totalCents: number;
    savedAddress?: SavedAddress | null;
    account?: { name: string; email: string; phone?: string | null } | null;
    currency?: string;
    freeShippingOverCents?: number;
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
    couponCode = '',
    totalCents,
    savedAddress = null,
    account = null,
    currency = 'USD',
    freeShippingOverCents = 7500,
}: Props) {
    const form = useForm({
        name: account?.name ?? '',
        email: account?.email ?? '',
        phone: account?.phone ?? savedAddress?.phone ?? '',
        use_saved_address: Boolean(savedAddress),
        line1: '',
        line2: '',
        city: '',
        state: '',
        postal_code: '',
        country: 'US',
        save_address: false,
    });

    const showNewAddress = !savedAddress || !form.data.use_saved_address;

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

                        <div className="mt-10 border-t border-[var(--color-line)] pt-8">
                            <h2 className="font-serif text-2xl">Payment method</h2>
                            <p className="mt-2 text-sm leading-7 text-[var(--color-muted)]">Choose how you want to pay.</p>
                            <div className="mt-5 space-y-3">
                                {stripeAvailable && (
                                    <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] p-4 text-sm">
                                        <input type="radio" name="payment_method" checked={form.data.payment_method === 'stripe'} onChange={() => form.setData('payment_method', 'stripe')} className="mt-1" />
                                        <div>
                                            <p className="font-medium text-[var(--color-ink)]">Pay with Stripe</p>
                                            <p className="mt-1 text-[var(--color-muted)]">Secure card/checkout via Stripe.</p>
                                        </div>
                                    </label>
                                )}
                                {manualPaymentAvailable && (
                                    <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-[var(--color-line)] p-4 text-sm">
                                        <input type="radio" name="payment_method" checked={form.data.payment_method === 'manual'} onChange={() => form.setData('payment_method', 'manual')} className="mt-1" />
                                        <div>
                                            <p className="font-medium text-[var(--color-ink)]">Manual payment / Cash on delivery</p>
                                            <p className="mt-1 text-[var(--color-muted)]">{manualPaymentInstructions || 'Pay manually using the store instructions.'}</p>
                                        </div>
                                    </label>
                                )}
                                {!stripeAvailable && !manualPaymentAvailable && (
                                    <p className="text-sm text-[#b45443]">No payment methods are currently available. Please contact support.</p>
                                )}
                            </div>
                        </div>

                        <div className="mt-8 border-t border-[var(--color-line)] pt-6">
                            <h2 className="font-serif text-2xl">Shipping address</h2>

                            {savedAddress && (
                                <div className="mt-5 grid gap-3">
                                    <label
                                        className={`flex cursor-pointer items-start gap-3 rounded-[2px] border px-4 py-4 text-sm transition ${
                                            form.data.use_saved_address
                                                ? 'border-[var(--color-moss)] bg-[#f3f8f6]'
                                                : 'border-[var(--color-line)] bg-white hover:border-[var(--color-moss)]/60'
                                        }`}
                                    >
                                        <input
                                            type="radio"
                                            name="shipping_choice"
                                            className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                                            checked={form.data.use_saved_address}
                                            onChange={() => form.setData('use_saved_address', true)}
                                        />
                                        <span className="min-w-0">
                                            <span className="block font-medium text-[var(--color-ink)]">
                                                Use my profile address
                                            </span>
                                            <span className="mt-1 block text-[var(--color-muted)]">
                                                {savedAddress.name}
                                            </span>
                                            <span className="block text-[var(--color-muted)]">
                                                {formatAddressLine(savedAddress)}
                                            </span>
                                            {savedAddress.phone && (
                                                <span className="block text-[var(--color-muted)]">
                                                    {savedAddress.phone}
                                                </span>
                                            )}
                                        </span>
                                    </label>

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
                                            onChange={() => form.setData('use_saved_address', false)}
                                        />
                                        <span>
                                            <span className="block font-medium text-[var(--color-ink)]">
                                                Ship to a new address
                                            </span>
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
                                        <p className="mt-1 text-[var(--color-muted)]">Qty {item.quantity}</p>
                                    </div>
                                    <p>{formatMoney(item.line_total_cents, currency)}</p>
                                </div>
                            ))}
                        </div>
                        <div className="mt-6 space-y-4 border-t border-[var(--color-line)] pt-5 text-sm">
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Subtotal</span>
                                <span>{formatMoney(subtotalCents, currency)}</span>
                            </div>
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Shipping</span>
                                <span>{shippingCents === 0 ? 'Free' : formatMoney(shippingCents, currency)}</span>
                            </div>
                            {discountCents > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Discount {couponCode ? `(${couponCode})` : ''}</span>
                                    <span>-{formatMoney(discountCents, currency)}</span>
                                </div>
                            )}
                            <div className="flex justify-between border-t border-[var(--color-line)] pt-4 text-base font-medium">
                                <span>Total</span>
                                <span>{formatMoney(totalCents, currency)}</span>
                            </div>
                        </div>
                        <p className="mt-6 text-xs leading-6 text-[var(--color-muted)]">
                            Free shipping on orders over {formatMoney(freeShippingOverCents, currency)}. Payments are
                            handled by Stripe and card details never touch your server.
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
