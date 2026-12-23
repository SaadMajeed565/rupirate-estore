import { Head, useForm } from '@inertiajs/react';
import FormSection, { FormField, cardClass, inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Settings = {
    store_name: string;
    store_tagline: string;
    support_email: string;
    currency: string;
    stripe_publishable_key: string;
    stripe_secret_set: boolean;
    stripe_webhook_secret_set: boolean;
    tax_inclusive_prices: boolean;
    store_country: string;
    reservation_ttl_hours: number;
    offline_reservation_ttl_hours: number;
};

export default function AdminSettings({ settings }: { settings: Settings }) {
    const form = useForm({
        store_name: settings.store_name,
        store_tagline: settings.store_tagline,
        support_email: settings.support_email,
        currency: settings.currency,
        stripe_publishable_key: settings.stripe_publishable_key || '',
        stripe_secret_key: '',
        stripe_webhook_secret: '',
        tax_inclusive_prices: settings.tax_inclusive_prices ?? false,
        store_country: settings.store_country || 'US',
        reservation_ttl_hours: settings.reservation_ttl_hours ?? 48,
        offline_reservation_ttl_hours: settings.offline_reservation_ttl_hours ?? 168,
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/admin/settings', { preserveScroll: true });
    }

    return (
        <AdminLayout title="Settings" active="settings">
            <Head title="Store settings" />

            <form onSubmit={submit} className="max-w-4xl space-y-6">
                <FormSection
                    title="Store identity"
                    description="How your store presents itself across the storefront and emails."
                >
                    <div className="grid gap-5">
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField label="Store name" required error={form.errors.store_name}>
                                <input
                                    value={form.data.store_name}
                                    onChange={(e) => form.setData('store_name', e.target.value)}
                                    className={inputClass}
                                    placeholder="Atelier Store"
                                />
                            </FormField>
                            <FormField
                                label="Currency"
                                required
                                error={form.errors.currency}
                                hint="Three-letter ISO code, e.g. USD, EUR, GBP."
                            >
                                <input
                                    value={form.data.currency}
                                    onChange={(e) => form.setData('currency', e.target.value.toUpperCase())}
                                    maxLength={3}
                                    className={`${inputClass} font-mono uppercase`}
                                    placeholder="USD"
                                />
                            </FormField>
                        </div>
                        <FormField
                            label="Store tagline"
                            error={form.errors.store_tagline}
                            hint="Shown as supporting copy in the storefront."
                        >
                            <input
                                value={form.data.store_tagline}
                                onChange={(e) => form.setData('store_tagline', e.target.value)}
                                className={inputClass}
                                placeholder="Thoughtful goods for everyday living."
                            />
                        </FormField>
                        <FormField
                            label="Support email"
                            required
                            error={form.errors.support_email}
                            hint="Customers can reach your team at this address."
                        >
                            <input
                                type="email"
                                value={form.data.support_email}
                                onChange={(e) => form.setData('support_email', e.target.value)}
                                className={inputClass}
                                placeholder="hello@yourstore.com"
                            />
                        </FormField>
                    </div>
                </FormSection>

                <FormSection
                    title="Tax"
                    description="Prices are tax-exclusive unless tax-inclusive pricing is on. Tax categories and rates live under Configuration → Tax."
                >
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField
                            label="Store country"
                            error={form.errors.store_country}
                            hint="Used for tax estimates before a shipping address is known, e.g. US, PK, GB."
                        >
                            <input
                                value={form.data.store_country}
                                onChange={(e) => form.setData('store_country', e.target.value.toUpperCase())}
                                maxLength={80}
                                className={inputClass}
                                placeholder="US"
                            />
                        </FormField>
                        <label className="flex items-end gap-2 pb-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.tax_inclusive_prices}
                                onChange={(e) => form.setData('tax_inclusive_prices', e.target.checked)}
                            />
                            Prices include tax
                        </label>
                    </div>
                </FormSection>

                <FormSection
                    title="Inventory reservations"
                    description="How long unpaid orders hold stock before the reservation expires and the order is cancelled. Offline methods (bank transfer, cash on delivery) usually need longer because payment is confirmed manually."
                >
                    <div className="grid gap-5 sm:grid-cols-2">
                        <FormField label="Card / online TTL (hours)" error={form.errors.reservation_ttl_hours}>
                            <input
                                type="number"
                                min={1}
                                max={8760}
                                value={form.data.reservation_ttl_hours}
                                onChange={(e) => form.setData('reservation_ttl_hours', Number(e.target.value) || 48)}
                                className={inputClass}
                            />
                        </FormField>
                        <FormField label="Offline TTL (hours)" error={form.errors.offline_reservation_ttl_hours}>
                            <input
                                type="number"
                                min={1}
                                max={8760}
                                value={form.data.offline_reservation_ttl_hours}
                                onChange={(e) =>
                                    form.setData('offline_reservation_ttl_hours', Number(e.target.value) || 168)
                                }
                                className={inputClass}
                            />
                        </FormField>
                    </div>
                </FormSection>

                <FormSection
                    title="Payments"
                    description="Stripe keys for card checkout. Which methods customers can pick is set under Configuration → Payment methods; environment config is used as fallback for keys."
                >
                    <div className="grid gap-5">
                        <FormField
                            label="Stripe publishable key"
                            error={form.errors.stripe_publishable_key}
                            hint="Optional. Stored for future client-side Stripe integrations."
                        >
                            <input
                                value={form.data.stripe_publishable_key}
                                onChange={(e) => form.setData('stripe_publishable_key', e.target.value)}
                                className={inputClass}
                                placeholder="pk_test_..."
                            />
                        </FormField>
                        <div className="grid gap-5 sm:grid-cols-2">
                            <FormField
                                label="Stripe secret key"
                                error={form.errors.stripe_secret_key}
                                hint={
                                    settings.stripe_secret_set
                                        ? 'A key is already configured. Leave blank to keep it.'
                                        : 'Set your Stripe secret key (sk_...).'
                                }
                            >
                                <input
                                    type="password"
                                    value={form.data.stripe_secret_key}
                                    onChange={(e) => form.setData('stripe_secret_key', e.target.value)}
                                    className={inputClass}
                                    placeholder={settings.stripe_secret_set ? '•••••••• (configured)' : 'sk_test_...'}
                                />
                            </FormField>
                            <FormField
                                label="Stripe webhook secret"
                                error={form.errors.stripe_webhook_secret}
                                hint={
                                    settings.stripe_webhook_secret_set
                                        ? 'A webhook secret is already configured. Leave blank to keep it.'
                                        : 'Set your Stripe webhook signing secret (whsec_...).'
                                }
                            >
                                <input
                                    type="password"
                                    value={form.data.stripe_webhook_secret}
                                    onChange={(e) => form.setData('stripe_webhook_secret', e.target.value)}
                                    className={inputClass}
                                    placeholder={
                                        settings.stripe_webhook_secret_set ? '•••••••• (configured)' : 'whsec_...'
                                    }
                                />
                            </FormField>
                        </div>
                        <p className="text-xs leading-5 text-[var(--color-muted)]">
                            Stripe checkout uses the secret key saved here or the <code>STRIPE_SECRET</code> env
                            fallback. Webhook verification uses the Cashier provider config (
                            <code>STRIPE_WEBHOOK_SECRET</code> env).
                        </p>
                    </div>
                </FormSection>

                <div
                    className={`${cardClass} flex flex-col-reverse gap-3 p-5 sm:flex-row sm:items-center sm:justify-between`}
                >
                    <p className="text-xs leading-5 text-[var(--color-muted)]">
                        Changes take effect immediately across the storefront, cart, and checkout.
                    </p>
                    <div className="flex items-center gap-3">
                        {form.hasErrors && <p className="text-xs text-danger">Please fix the highlighted fields.</p>}
                        <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                            {form.processing ? 'Saving...' : 'Save settings'}
                        </button>
                    </div>
                </div>
            </form>
        </AdminLayout>
    );
}
