import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { CheckoutErrorSummary, CheckoutProgress } from '../../components/checkout/CheckoutProgress';
import type {
    CheckoutAccount,
    CheckoutFormData,
    CheckoutItem,
    CheckoutStep,
    CompanyInfo,
    LoyaltyInfo,
    SavedAddress,
} from '../../components/checkout/CheckoutShared';
import { ContactAddressSection } from '../../components/checkout/ContactAddressSection';
import { DeliverySection } from '../../components/checkout/DeliverySection';
import { MobileOrderSummary, OrderSummaryAside, OrderSummaryLines } from '../../components/checkout/OrderSummary';
import { PaymentSection } from '../../components/checkout/PaymentSection';
import { MobileCheckoutBar, ReviewSection } from '../../components/checkout/ReviewSection';
import { SavingsSection } from '../../components/checkout/SavingsSection';
import StoreLayout from '../../layouts/StoreLayout';
import { formatMoney } from '../../lib/money';
import type { AppliedRule, CheckoutPaymentMethod, SharedProps, ShippingQuote } from '../../types';

type Props = {
    items: CheckoutItem[];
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
    account?: CheckoutAccount | null;
    currency?: string;
    taxCents?: number;
    taxInclusive?: boolean;
    needsShipping?: boolean;
    shippingMethods?: ShippingQuote[];
    defaultShippingMethod?: string | null;
    paymentMethods?: CheckoutPaymentMethod[];
    loyalty?: LoyaltyInfo | null;
    company?: CompanyInfo | null;
};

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
    const { exchangeRate, cookieConsent } = usePage<SharedProps>().props;
    const form = useForm<CheckoutFormData>({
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
    const [summaryOpen, setSummaryOpen] = useState(false);
    const selectedQuote = quotes.find((q) => q.code === form.data.shipping_method) ?? quotes[0];
    const shippingTotal = freeShippingRule ? 0 : needsShipping ? (selectedQuote?.amount_cents ?? shippingCents) : 0;
    void totalCents;
    const [giftCode, setGiftCode] = useState(giftCardCode);
    const loyaltyCents =
        loyalty && form.data.loyalty_points > 0
            ? Math.min(form.data.loyalty_points, loyalty.max_points) * loyalty.point_value_cents
            : 0;
    const grandTotal = Math.max(
        0,
        subtotalCents -
            ruleDiscountCents -
            discountCents -
            loyaltyCents -
            giftCardCents +
            shippingTotal +
            (taxInclusive ? 0 : taxCents),
    );
    const savedCents = ruleDiscountCents + discountCents + loyaltyCents + giftCardCents;
    const destination =
        form.data.use_saved_address && selectedAddress
            ? {
                  country: selectedAddress.country,
                  state: selectedAddress.state ?? '',
                  postal_code: selectedAddress.postal_code,
              }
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
        form.post('/checkout', {
            onError: () => {
                document.getElementById('checkout-errors')?.scrollIntoView({ behavior: 'smooth', block: 'center' });
            },
        });
    }

    const money = (cents: number) => formatMoney(cents, currency, exchangeRate);
    const errors = form.errors as Record<string, string | undefined>;
    const errorEntries = Object.entries(errors).filter(([, message]) => Boolean(message)) as [string, string][];
    const fieldSection: Record<string, string> = {
        name: 'checkout-contact',
        email: 'checkout-contact',
        phone: 'checkout-contact',
        use_saved_address: 'checkout-contact',
        address_id: 'checkout-contact',
        line1: 'checkout-contact',
        line2: 'checkout-contact',
        city: 'checkout-contact',
        state: 'checkout-contact',
        postal_code: 'checkout-contact',
        country: 'checkout-contact',
        shipping_method: 'checkout-delivery',
        payment_method: 'checkout-payment',
        loyalty_points: 'checkout-savings',
        purchase_order_number: 'checkout-payment',
    };
    const fieldLabel: Record<string, string> = {
        name: 'Full name',
        email: 'Email',
        phone: 'Phone',
        use_saved_address: 'Shipping address',
        address_id: 'Shipping address',
        line1: 'Address line 1',
        line2: 'Address line 2',
        city: 'City',
        state: 'State / region',
        postal_code: 'Postal code',
        country: 'Country',
        shipping_method: 'Delivery method',
        payment_method: 'Payment method',
        loyalty_points: 'Loyalty points',
        purchase_order_number: 'Purchase order number',
    };
    function jumpToField(field: string) {
        const section = document.getElementById(fieldSection[field] ?? 'checkout-contact');
        section?.scrollIntoView({ behavior: 'smooth', block: 'start' });
        const input = document.getElementById(`checkout-${field.replace(/_/g, '-')}`);
        if (input) window.setTimeout(() => input.focus({ preventScroll: true }), 350);
    }
    const sectionHasError = (id: string) => errorEntries.some(([field]) => fieldSection[field] === id);

    const contactComplete =
        form.data.name.trim() !== '' &&
        form.data.email.trim() !== '' &&
        (!needsShipping ||
            (form.data.use_saved_address && Boolean(selectedAddress)) ||
            (form.data.line1.trim() !== '' &&
                form.data.city.trim() !== '' &&
                form.data.postal_code.trim() !== '' &&
                form.data.country.trim() !== ''));
    const deliveryComplete = !needsShipping || Boolean(form.data.shipping_method);
    const paymentComplete = Boolean(form.data.payment_method);
    const steps: CheckoutStep[] = [
        {
            id: 'checkout-contact',
            label: 'Contact & address',
            state: sectionHasError('checkout-contact') ? 'attention' : contactComplete ? 'complete' : 'todo',
        },
        {
            id: 'checkout-delivery',
            label: 'Delivery',
            state: sectionHasError('checkout-delivery') ? 'attention' : deliveryComplete ? 'complete' : 'todo',
        },
        {
            id: 'checkout-payment',
            label: 'Payment',
            state: sectionHasError('checkout-payment') ? 'attention' : paymentComplete ? 'complete' : 'todo',
        },
        {
            id: 'checkout-review',
            label: 'Review',
            state: contactComplete && deliveryComplete && paymentComplete ? 'complete' : 'todo',
        },
    ];
    const selectedPayment = paymentMethods.find((m) => m.code === form.data.payment_method);
    const itemCount = items.reduce((sum, item) => sum + item.quantity, 0);

    const summaryLines = (
        <OrderSummaryLines
            items={items}
            money={money}
            subtotalCents={subtotalCents}
            needsShipping={needsShipping}
            shippingTotal={shippingTotal}
            appliedRules={appliedRules}
            discountCents={discountCents}
            couponCode={couponCode}
            loyaltyCents={loyaltyCents}
            loyaltyPoints={form.data.loyalty_points}
            giftCardCents={giftCardCents}
            giftCardCode={giftCardCode}
            taxCents={taxCents}
            taxInclusive={taxInclusive}
            savedCents={savedCents}
            grandTotal={grandTotal}
        />
    );

    return (
        <StoreLayout>
            <Head title="Checkout" />
            <div className="mx-auto max-w-7xl px-5 pt-10 pb-44 sm:px-8 lg:pb-12">
                <p className="text-xs font-medium tracking-[0.24em] text-[var(--color-muted)] uppercase">
                    Secure checkout
                </p>
                <h1 className="mt-3 font-serif text-5xl tracking-tight">Checkout</h1>
                <p className="mt-3 max-w-2xl text-sm leading-7 text-[var(--color-muted)]">
                    {account
                        ? `Signed in as ${account.email}. Your details are prefilled — check them, pick delivery and payment, then place your order.`
                        : 'Checking out as a guest — no account needed. '}
                    {!account && (
                        <>
                            Already have an account?{' '}
                            <Link
                                href="/login"
                                className="font-medium text-[var(--color-moss)] underline underline-offset-4"
                            >
                                Sign in
                            </Link>{' '}
                            for saved addresses and loyalty points.
                        </>
                    )}
                </p>

                <CheckoutProgress steps={steps} />

                <MobileOrderSummary
                    itemCount={itemCount}
                    grandTotal={grandTotal}
                    money={money}
                    summaryOpen={summaryOpen}
                    onToggle={() => setSummaryOpen((open) => !open)}
                >
                    {summaryLines}
                </MobileOrderSummary>

                <div className="mt-8 grid items-start gap-8 lg:grid-cols-[1.2fr_0.8fr]">
                    <form id="checkout-form" onSubmit={submit} className="space-y-6" noValidate>
                        <CheckoutErrorSummary
                            errorEntries={errorEntries}
                            fieldLabel={fieldLabel}
                            onJump={jumpToField}
                        />

                        <ContactAddressSection
                            form={form}
                            errors={errors}
                            state={steps[0].state}
                            account={account}
                            needsShipping={needsShipping}
                            addressOptions={addressOptions}
                            showNewAddress={showNewAddress}
                            savedAddress={savedAddress}
                        />

                        <DeliverySection
                            form={form}
                            errors={errors}
                            state={steps[1].state}
                            needsShipping={needsShipping}
                            quotes={quotes}
                            freeShippingRule={freeShippingRule}
                            money={money}
                        />

                        <SavingsSection
                            form={form}
                            errors={errors}
                            savedCents={savedCents}
                            discountCents={discountCents}
                            couponCode={couponCode}
                            money={money}
                            giftCardCents={giftCardCents}
                            giftCardCode={giftCardCode}
                            giftCode={giftCode}
                            setGiftCode={setGiftCode}
                            loyalty={loyalty}
                        />

                        <PaymentSection
                            form={form}
                            errors={errors}
                            state={steps[2].state}
                            company={company}
                            money={money}
                            paymentMethods={paymentMethods}
                        />

                        <ReviewSection
                            form={form}
                            state={steps[3].state}
                            items={items}
                            needsShipping={needsShipping}
                            selectedAddress={selectedAddress}
                            selectedQuote={selectedQuote}
                            shippingTotal={shippingTotal}
                            selectedPayment={selectedPayment}
                            savedCents={savedCents}
                            grandTotal={grandTotal}
                            money={money}
                        />
                    </form>

                    <OrderSummaryAside itemCount={itemCount}>{summaryLines}</OrderSummaryAside>
                </div>
            </div>
            {items.length > 0 && (
                <MobileCheckoutBar
                    grandTotal={grandTotal}
                    money={money}
                    processing={form.processing}
                    cookieConsent={cookieConsent}
                />
            )}
        </StoreLayout>
    );
}
