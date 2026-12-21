import { Head, useForm } from '@inertiajs/react';
import { useState } from 'react';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Settings = {
    store_name: string;
    store_tagline: string;
    support_email: string;
    currency: string;
    shipping_flat_cents: number;
    free_shipping_over_cents: number;
    stripe_enabled: boolean;
    manual_payment_enabled: boolean;
    stripe_publishable_key: string;
    stripe_secret_set: boolean;
    stripe_webhook_secret_set: boolean;
    manual_payment_instructions: string;
};

function centsToInput(cents: number): string {
    return (cents / 100).toFixed(2);
}

function parseCents(value: string): number {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? Math.max(0, Math.round(parsed * 100)) : 0;
}

export default function AdminSettings({ settings }: { settings: Settings }) {
    const form = useForm({
        store_name: settings.store_name,
        store_tagline: settings.store_tagline,
        support_email: settings.support_email,
        currency: settings.currency,
        shipping_flat_cents: settings.shipping_flat_cents,
        free_shipping_over_cents: settings.free_shipping_over_cents,
        stripe_enabled: settings.stripe_enabled,
        manual_payment_enabled: settings.manual_payment_enabled,
        stripe_publishable_key: settings.stripe_publishable_key || '',
        stripe_secret_key: '',
        stripe_webhook_secret: '',
        manual_payment_instructions: settings.manual_payment_instructions || '',
    });
    const [shippingInput, setShippingInput] = useState(centsToInput(settings.shipping_flat_cents));
    const [freeShippingInput, setFreeShippingInput] = useState(centsToInput(settings.free_shipping_over_cents));

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/admin/settings', { preserveScroll: true });
    }

    return (
        <AdminLayout title="Settings" active="settings">
            <Head title="Store settings" />

            <form onSubmit={submit} className="max-w-4xl space-y-6">
                <FormSection title="Store identity" description="How your store presents itself across the storefront and emails.">
                    <div className="grid gap-5">
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Store name" required error={form.errors.store_name}>
                                <input value={form.data.store_name} onChange={(e) => form.setData('store_name', e.target.value)} className={inputClass} placeholder="Atelier Store" />
                            </FormField>
                            <FormField label="Currency" required error={form.errors.currency} hint="Three-letter ISO code, e.g. USD, EUR, GBP.">
                                <input value={form.data.currency} onChange={(e) => form.setData('currency', e.target.value.toUpperCase())} maxLength={3} className={`${inputClass} font-mono uppercase`} placeholder="USD" />
                            </FormField>
                        </div>
                        <FormField label="Store tagline" error={form.errors.store_tagline} hint="Shown as supporting copy in the storefront.">
                            <input value={form.data.store_tagline} onChange={(e) => form.setData('store_tagline', e.target.value)} className={inputClass} placeholder="Thoughtful goods for everyday living." />
                        </FormField>
                        <FormField label="Support email" required error={form.errors.support_email} hint="Customers can reach your team at this address.">
                            <input type="email" value={form.data.support_email} onChange={(e) => form.setData('support_email', e.target.value)} className={inputClass} placeholder="hello@yourstore.com" />
                        </FormField>
                    </div>
                </FormSection>

                <FormSection title="Shipping" description="Applied to carts and orders at checkout.">
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Flat shipping rate" required error={form.errors.shipping_flat_cents} hint="Charged on orders below the free-shipping threshold.">
                            <input inputMode="decimal" value={shippingInput} onChange={(e) => { setShippingInput(e.target.value); form.setData('shipping_flat_cents', parseCents(e.target.value)); }} className={inputClass} placeholder="9.99" />
                        </FormField>
                        <FormField label="Free shipping threshold" required error={form.errors.free_shipping_over_cents} hint="Orders at or above this subtotal ship for free.">
                            <input inputMode="decimal" value={freeShippingInput} onChange={(e) => { setFreeShippingInput(e.target.value); form.setData('free_shipping_over_cents', parseCents(e.target.value)); }} className={inputClass} placeholder="75.00" />
                        </FormField>
                    </div>
                </FormSection>

                <FormSection title="Payments" description="Configure automatic Stripe checkout and/or manual payment. Keys saved here are used by checkout; environment config is used as fallback.">
                    <div className="grid gap-5">
                        <div className="flex flex-wrap gap-6">
                            <label className="flex items-center gap-3 text-sm text-[var(--color-ink)]">
                                <input type="checkbox" checked={form.data.stripe_enabled} onChange={(e) => form.setData('stripe_enabled', e.target.checked)} />
                                Enable Stripe (automatic)
                            </label>
                            <label className="flex items-center gap-3 text-sm text-[var(--color-ink)]">
                                <input type="checkbox" checked={form.data.manual_payment_enabled} onChange={(e) => form.setData('manual_payment_enabled', e.target.checked)} />
                                Enable manual payment (COD / bank transfer)
                            </label>
                        </div>

                        <FormField label="Stripe publishable key" error={form.errors.stripe_publishable_key} hint="Optional. Stored for future client-side Stripe integrations.">
                            <input value={form.data.stripe_publishable_key} onChange={(e) => form.setData('stripe_publishable_key', e.target.value)} className={inputClass} placeholder="pk_test_..." />
                        </FormField>
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Stripe secret key" error={form.errors.stripe_secret_key} hint={settings.stripe_secret_set ? 'A key is already configured. Leave blank to keep it.' : 'Set your Stripe secret key (sk_...).'}>
                                <input type="password" value={form.data.stripe_secret_key} onChange={(e) => form.setData('stripe_secret_key', e.target.value)} className={inputClass} placeholder={settings.stripe_secret_set ? '•••••••• (configured)' : 'sk_test_...'} />
                            </FormField>
                            <FormField label="Stripe webhook secret" error={form.errors.stripe_webhook_secret} hint={settings.stripe_webhook_secret_set ? 'A webhook secret is already configured. Leave blank to keep it.' : 'Set your Stripe webhook signing secret (whsec_...).'}>
                                <input type="password" value={form.data.stripe_webhook_secret} onChange={(e) => form.setData('stripe_webhook_secret', e.target.value)} className={inputClass} placeholder={settings.stripe_webhook_secret_set ? '•••••••• (configured)' : 'whsec_...'} />
                            </FormField>
                        </div>
                        <p className="text-xs leading-5 text-[var(--color-muted)]">
                            Stripe checkout uses the secret key saved here or the <code>STRIPE_SECRET</code> env fallback. Webhook verification uses the Cashier provider config (<code>STRIPE_WEBHOOK_SECRET</code> env).
                        </p>

                        <FormField label="Manual payment instructions" error={form.errors.manual_payment_instructions} hint="Shown to customers when they choose manual payment.">
                            <textarea value={form.data.manual_payment_instructions} onChange={(e) => form.setData('manual_payment_instructions', e.target.value)} className={inputClass} rows={3} placeholder="Pay on delivery or transfer to..." />
                        </FormField>
                    </div>
                </FormSection>

                <div className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}>
                    <p className="text-xs leading-5 text-[var(--color-muted)]">Changes take effect immediately across the storefront, cart, and checkout.</p>
                    <div className="flex items-center gap-3">
                        {form.hasErrors && <p className="text-xs text-[#b45443]">Please fix the highlighted fields.</p>}
                        <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                            {form.processing ? 'Saving...' : 'Save settings'}
                        </button>
                    </div>
                </div>
            </form>
        </AdminLayout>
    );
}
