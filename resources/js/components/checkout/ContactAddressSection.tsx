import {
    cardClass,
    errorClass,
    formatAddressLine,
    inputClass,
    SectionHeader,
    type CheckoutAccount,
    type CheckoutErrors,
    type CheckoutForm,
    type SavedAddress,
    type SectionState,
} from './CheckoutShared';

export function ContactAddressSection({
    form,
    errors,
    state,
    account,
    needsShipping,
    addressOptions,
    showNewAddress,
    savedAddress,
}: {
    form: CheckoutForm;
    errors: CheckoutErrors;
    state: SectionState;
    account: CheckoutAccount | null;
    needsShipping: boolean;
    addressOptions: SavedAddress[];
    showNewAddress: boolean;
    savedAddress: SavedAddress | null;
}) {
    return (
        <section id="checkout-contact" className={cardClass} aria-label="Contact and address">
            <SectionHeader
                step={1}
                title="Contact & address"
                state={state}
                hint={
                    account
                        ? 'Prefilled from your profile — edit anything that changed.'
                        : 'Where we send your receipt and your order.'
                }
            />
            <div className="mt-6 grid gap-5 sm:grid-cols-2">
                <label className="block text-sm">
                    <span className="mb-2 block text-[var(--color-muted)]">Full name</span>
                    <input
                        id="checkout-name"
                        autoComplete="name"
                        aria-invalid={Boolean(errors.name)}
                        value={form.data.name}
                        onChange={(e) => form.setData('name', e.target.value)}
                        className={inputClass}
                        placeholder="Your name"
                    />
                    {errors.name && <p className={errorClass}>{errors.name}</p>}
                </label>
                <label className="block text-sm">
                    <span className="mb-2 block text-[var(--color-muted)]">Email</span>
                    <input
                        id="checkout-email"
                        type="email"
                        autoComplete="email"
                        aria-invalid={Boolean(errors.email)}
                        value={form.data.email}
                        onChange={(e) => form.setData('email', e.target.value)}
                        className={inputClass}
                        placeholder="you@example.com"
                    />
                    {errors.email && <p className={errorClass}>{errors.email}</p>}
                </label>
                <label className="block text-sm sm:col-span-2">
                    <span className="mb-2 block text-[var(--color-muted)]">Phone (optional)</span>
                    <input
                        id="checkout-phone"
                        autoComplete="tel"
                        aria-invalid={Boolean(errors.phone)}
                        value={form.data.phone}
                        onChange={(e) => form.setData('phone', e.target.value)}
                        className={inputClass}
                        placeholder="Used for delivery updates"
                    />
                    {errors.phone && <p className={errorClass}>{errors.phone}</p>}
                </label>
            </div>

            {!needsShipping && (
                <p className="mt-6 rounded-[2px] bg-success-soft px-4 py-3 text-sm text-success">
                    Nothing in this order needs shipping — delivery is instant, with no delivery charge.
                </p>
            )}
            {needsShipping && (
                <div className="mt-8 border-t border-[var(--color-line)] pt-6">
                    <h3 className="font-serif text-xl">Delivery address</h3>
                    {addressOptions.length > 0 && (
                        <>
                            <p className="mt-1 text-sm text-[var(--color-muted)]">Choose where this order goes.</p>
                            <div className="mt-4 grid gap-3" role="radiogroup" aria-label="Saved addresses">
                                {addressOptions.map((option) => {
                                    const selected = form.data.use_saved_address && form.data.address_id === option.id;
                                    return (
                                        <label
                                            key={option.id}
                                            className={`flex cursor-pointer items-start gap-3 rounded-[2px] border px-4 py-4 text-sm transition ${
                                                selected
                                                    ? 'border-[var(--color-moss)] bg-success-soft'
                                                    : 'border-[var(--color-line)] bg-surface hover:border-[var(--color-moss)]/60'
                                            }`}
                                        >
                                            <input
                                                type="radio"
                                                name="shipping_choice"
                                                className="mt-1 h-4 w-4 accent-[var(--color-moss)]"
                                                checked={selected}
                                                onChange={() => {
                                                    form.setData('use_saved_address', true);
                                                    form.setData('address_id', option.id);
                                                }}
                                            />
                                            <span className="min-w-0 flex-1">
                                                <span className="flex flex-wrap items-center gap-2">
                                                    <span className="font-medium text-[var(--color-ink)]">
                                                        {option.label || option.name}
                                                    </span>
                                                    {option.is_default_shipping && (
                                                        <span className="rounded-full border border-[var(--color-line)] bg-surface px-2 py-0.5 text-[11px] font-medium text-[var(--color-muted)]">
                                                            Default
                                                        </span>
                                                    )}
                                                    {selected && (
                                                        <span className="inline-flex items-center gap-1.5 text-xs font-medium text-[var(--color-moss)]">
                                                            <span
                                                                className="h-2 w-2 rounded-full bg-[var(--color-moss)]"
                                                                aria-hidden="true"
                                                            />
                                                            Deliver here
                                                        </span>
                                                    )}
                                                </span>
                                                <span className="mt-1 block text-[var(--color-muted)]">
                                                    {option.name}
                                                </span>
                                                <span className="block text-[var(--color-muted)]">
                                                    {formatAddressLine(option)}
                                                </span>
                                                {option.phone && (
                                                    <span className="block text-[var(--color-muted)]">
                                                        {option.phone}
                                                    </span>
                                                )}
                                            </span>
                                        </label>
                                    );
                                })}
                                <label
                                    className={`flex cursor-pointer items-start gap-3 rounded-[2px] border px-4 py-4 text-sm transition ${
                                        !form.data.use_saved_address
                                            ? 'border-[var(--color-moss)] bg-success-soft'
                                            : 'border-[var(--color-line)] bg-surface hover:border-[var(--color-moss)]/60'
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
                                        <span className="block font-medium text-[var(--color-ink)]">
                                            Ship to a new address
                                        </span>
                                        <span className="mt-1 block text-xs text-[var(--color-muted)]">
                                            Enter a different delivery address for this order.
                                        </span>
                                    </span>
                                </label>
                            </div>
                            {errors.use_saved_address && <p className={errorClass}>{errors.use_saved_address}</p>}
                            {errors.address_id && <p className={errorClass}>{errors.address_id}</p>}
                        </>
                    )}
                    {account && !savedAddress && (
                        <p className="mt-4 rounded-[2px] bg-paper px-4 py-3 text-xs leading-5 text-[var(--color-muted)]">
                            You don't have a saved delivery address yet. Enter one below and save it to your profile for
                            next time.
                        </p>
                    )}
                    {showNewAddress && (
                        <div className="mt-5 grid gap-5 sm:grid-cols-2">
                            <label className="block text-sm sm:col-span-2">
                                <span className="mb-2 block text-[var(--color-muted)]">Address line 1</span>
                                <input
                                    id="checkout-line1"
                                    autoComplete="address-line1"
                                    aria-invalid={Boolean(errors.line1)}
                                    value={form.data.line1}
                                    onChange={(e) => form.setData('line1', e.target.value)}
                                    className={inputClass}
                                    placeholder="Street address"
                                />
                                {errors.line1 && <p className={errorClass}>{errors.line1}</p>}
                            </label>
                            <label className="block text-sm sm:col-span-2">
                                <span className="mb-2 block text-[var(--color-muted)]">Address line 2 (optional)</span>
                                <input
                                    id="checkout-line2"
                                    autoComplete="address-line2"
                                    aria-invalid={Boolean(errors.line2)}
                                    value={form.data.line2}
                                    onChange={(e) => form.setData('line2', e.target.value)}
                                    className={inputClass}
                                    placeholder="Apartment, suite, unit"
                                />
                                {errors.line2 && <p className={errorClass}>{errors.line2}</p>}
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">City</span>
                                <input
                                    id="checkout-city"
                                    autoComplete="address-level2"
                                    aria-invalid={Boolean(errors.city)}
                                    value={form.data.city}
                                    onChange={(e) => form.setData('city', e.target.value)}
                                    className={inputClass}
                                    placeholder="City"
                                />
                                {errors.city && <p className={errorClass}>{errors.city}</p>}
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">State / region</span>
                                <input
                                    id="checkout-state"
                                    autoComplete="address-level1"
                                    aria-invalid={Boolean(errors.state)}
                                    value={form.data.state}
                                    onChange={(e) => form.setData('state', e.target.value)}
                                    className={inputClass}
                                    placeholder="State or region"
                                />
                                {errors.state && <p className={errorClass}>{errors.state}</p>}
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Postal code</span>
                                <input
                                    id="checkout-postal-code"
                                    autoComplete="postal-code"
                                    aria-invalid={Boolean(errors.postal_code)}
                                    value={form.data.postal_code}
                                    onChange={(e) => form.setData('postal_code', e.target.value)}
                                    className={inputClass}
                                    placeholder="Postal code"
                                />
                                {errors.postal_code && <p className={errorClass}>{errors.postal_code}</p>}
                            </label>
                            <label className="block text-sm">
                                <span className="mb-2 block text-[var(--color-muted)]">Country</span>
                                <input
                                    id="checkout-country"
                                    autoComplete="country"
                                    aria-invalid={Boolean(errors.country)}
                                    value={form.data.country}
                                    onChange={(e) => form.setData('country', e.target.value)}
                                    className={inputClass}
                                    placeholder="US"
                                />
                                {errors.country && <p className={errorClass}>{errors.country}</p>}
                            </label>
                            {account && (
                                <label className="flex cursor-pointer items-start gap-3 rounded-[2px] border border-dashed border-[var(--color-line)] bg-paper px-4 py-3 text-sm sm:col-span-2">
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
                                            Use it as your delivery address for future orders.
                                        </span>
                                    </span>
                                </label>
                            )}
                        </div>
                    )}
                </div>
            )}
        </section>
    );
}
